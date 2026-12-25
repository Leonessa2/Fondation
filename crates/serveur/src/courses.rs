//! Les courses (D950, cadre D948). L'expéditeur porte son colis à la gare la plus proche (un cargo de son Quai) et
//! paie d'avance selon l'urgence ; il choisit la gare d'arrivée, qui peut retirer (modifiable jusqu'au bout) et à qui
//! la confier (n'importe quel Logistic, un Logistic précis, ou directement le service public). Un Logistic la prend
//! si son train peut la livrer dans le délai ; passé le temps de prise, le service public s'en charge. Arrivé, le
//! colis attend que quelqu'un qui en a le droit le fasse chercher ; au bout du délai, il part à la seconde main.
//!
//! Le temps avance paresseusement ([`avancer`], au début de chaque route) ; chaque changement de course est fait par
//! une mise à jour conditionnée à l'état attendu, et chaque changement de colis passe par
//! [`crate::colis::transition`], dont la base de données garde l'historique.

use std::collections::BTreeMap;
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::actions::Refus;
use moteur::donnees::Donnees;
use moteur::etat::EtatBase;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, ma_base, maintenant_ms, mouvement_tresor, regle, Horloge, ReponseBase,
};
use crate::colis::{transition, Transition};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Une course telle que la voit un colon : jamais le contenu du colis.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct CourseVue {
    pub id: String,
    /// Le code du colis (le début de son identifiant).
    pub colis: String,
    pub poids_kg: f64,
    pub urgence: String,
    #[ts(type = "number")]
    pub prix_tx: i64,
    pub gare_depart: String,
    pub gare_arrivee: String,
    pub etat: String,
    pub expediteur: Option<String>,
    pub transporteur: Option<String>,
    pub reserve_a: Option<String>,
    pub service_public: bool,
    /// Qui peut retirer : `moi` (l'expéditeur), `colon`, `planete`, `ligue`.
    pub retrait: String,
    pub retrait_colon: Option<String>,
    pub retrait_ligue: Option<String>,
    #[ts(type = "number")]
    pub depose_le: i64,
    #[ts(type = "number | null")]
    pub limite_prise: Option<i64>,
    #[ts(type = "number | null")]
    pub charge_le: Option<i64>,
    #[ts(type = "number | null")]
    pub limite_livraison: Option<i64>,
    #[ts(type = "number | null")]
    pub arrivee: Option<i64>,
    #[ts(type = "number | null")]
    pub limite_retrait: Option<i64>,
    pub de_moi: bool,
    pub par_moi: bool,
    /// Il peut la faire chercher (arrivée et laissée à lui, ou annulée et à lui).
    pub pour_moi: bool,
    pub paye: bool,
    /// D953 : le péage payé par le Logistic qui l'a prise.
    #[ts(type = "number")]
    pub peage_tx: i64,
    /// D953 : pour une course à prendre, ce que je paierais de péage (aucun : pas de route, ligne coupée).
    #[ts(type = "number | null")]
    pub peage_estime: Option<i64>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Courses {
    #[ts(type = "number")]
    pub maintenant: i64,
    /// La gare la plus proche de sa base.
    pub gare: Option<String>,
    /// Toutes les gares de la planète.
    pub gares: Vec<String>,
    pub courses: Vec<CourseVue>,
    /// Les colons de la planète (pour « qui peut retirer »).
    pub colons: Vec<String>,
    /// Les Logistic de la planète (pour réserver une course).
    pub logisticiens: Vec<String>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeExpedier {
    pub colis: String,
    pub urgence: String,
    pub gare_arrivee: String,
    pub retrait: String,
    #[serde(default)]
    #[ts(optional)]
    pub retrait_colon: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub retrait_ligue: Option<String>,
    /// Le nom de la base d'un Logistic à qui la réserver.
    #[serde(default)]
    #[ts(optional)]
    pub reserve_a: Option<String>,
    #[serde(default)]
    pub service_public: bool,
    /// D959 : la flotte, à la base, qui porte le colis à la gare.
    pub flotte: usize,
}

/// D959 : une course portée par une flotte attend en dépôt, à cette heure-là, que la flotte l'ait déposée.
pub(crate) const PAS_ENCORE: i64 = 4_000_000_000_000_000;

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeCourse {
    pub course: String,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeRetrait {
    pub course: String,
    pub retrait: String,
    #[serde(default)]
    #[ts(optional)]
    pub retrait_colon: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub retrait_ligue: Option<String>,
}

fn limite_courses(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    let cle = format!("courses:{}", connecte.compte_id);
    if etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

fn identifiant(texte: &str) -> Resultat<Uuid> {
    Uuid::parse_str(texte).map_err(|_| ErreurApi::Invalide("course"))
}

fn heures(h: f64) -> i64 {
    (h * 3600.0).round() as i64
}

fn ligue_de(etat: &EtatBase) -> Option<String> {
    etat.ligue
        .and_then(|l| serde_json::to_value(l).ok())
        .and_then(|v| v.as_str().map(str::to_string))
}

/// Fait avancer les courses de la planète jusqu'à `instant`, dans l'ordre : dépôts arrivés en gare, courses que
/// personne n'a prises, livraisons par le train, par le service public, colis jamais retirés.
pub(crate) async fn avancer(
    c: &mut sqlx::PgConnection,
    d: &Donnees,
    planete: &str,
    instant: i64,
) -> Resultat<()> {
    let r = &d.ligues.courses;
    let mut tresor = 0;
    // 0. D959 : les flottes des expéditeurs ont-elles déposé leur colis ? Leur base, avancée jusqu'à maintenant (sans
    //    l'enregistrer), le dit ; déposé, la course prend l'heure du dépôt ; perdu en route, elle est perdue.
    type Portee = (Uuid, Uuid, Option<Uuid>);
    let portees: Vec<Portee> = sqlx::query_as(
        "select id, colis, expediteur from courses \
         where planete = $1 and etat = 'depot' and flotte is not null and depose_le >= $2 for update",
    )
    .bind(planete)
    .bind(PAS_ENCORE)
    .fetch_all(&mut *c)
    .await?;
    for (id, colis, expediteur) in portees {
        let texte: Option<String> = match expediteur {
            Some(e) => {
                sqlx::query_scalar("select etat::text from bases where id = $1")
                    .bind(e)
                    .fetch_optional(&mut *c)
                    .await?
            }
            None => None,
        };
        let Some(mut base) = texte.and_then(|t| lire_etat(&t).ok()) else {
            continue;
        };
        moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
        let cle = colis.to_string();
        let Some(depot) = base.colis_deposes.iter().find(|x| x.colis == cle) else {
            continue;
        };
        if depot.perdu {
            // D960 : pillé en route, la course est pillée (pas de remboursement) ; perdu, elle est perdue (rendue).
            let (etat_course, etat_colis, evenement) = if depot.pille {
                ("pillee", "pille", "pille")
            } else {
                ("perdue", "perdu", "perdu_en_route")
            };
            let voleur: Option<Uuid> = if depot.pille {
                sqlx::query_scalar(
                    "select attaquant from pillages where course = $1 and pille order by id desc limit 1",
                )
                .bind(id)
                .fetch_optional(&mut *c)
                .await?
                .flatten()
            } else {
                expediteur
            };
            let fait = sqlx::query("update courses set etat = $2 where id = $1 and etat = 'depot'")
                .bind(id)
                .bind(etat_course)
                .execute(&mut *c)
                .await?;
            if fait.rows_affected() == 1 {
                let t = Transition {
                    colis,
                    depuis: &["vers_gare"],
                    vers: etat_colis,
                    lieu: "route",
                    evenement,
                    acteur: voleur,
                    instant: depot.instant,
                    detail: "",
                };
                transition(&mut *c, &t, Refus::ColisAbsent).await?;
            }
        } else {
            sqlx::query("update courses set depose_le = $2 where id = $1 and etat = 'depot'")
                .bind(id)
                .bind(depot.instant)
                .execute(&mut *c)
                .await?;
        }
    }
    // 1. Le cargo (ou la flotte, D959) de l'expéditeur a déposé le colis à la gare.
    type Depot = (Uuid, Uuid, i64, bool, String, String, String);
    let depots: Vec<Depot> = sqlx::query_as(
        "select id, colis, depose_le, service_public, urgence, gare_depart, gare_arrivee from courses \
         where planete = $1 and etat = 'depot' and depose_le <= $2 for update",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *c)
    .await?;
    for (id, colis, depose_le, public, urgence, de, vers) in depots {
        let prise = r.urgence(&urgence).map_or(0, |u| heures(u.prise_h));
        if public {
            let arrivee = depose_le + moteur::fret::duree_relais_s(d, &de, &vers);
            let fait = sqlx::query(
                "update courses set etat = 'public', arrivee = $2 where id = $1 and etat = 'depot'",
            )
            .bind(id)
            .bind(arrivee)
            .execute(&mut *c)
            .await?;
            if fait.rows_affected() == 1 {
                let t = Transition {
                    colis,
                    depuis: &["vers_gare"],
                    vers: "en_course",
                    lieu: "service_public",
                    evenement: "confie_service_public",
                    acteur: None,
                    instant: depose_le,
                    detail: &de,
                };
                transition(&mut *c, &t, Refus::ColisAbsent).await?;
                let prix: i64 = sqlx::query_scalar("select prix_tx from courses where id = $1")
                    .bind(id)
                    .fetch_one(&mut *c)
                    .await?;
                tresor += prix;
            }
        } else {
            let fait = sqlx::query(
                "update courses set etat = 'ouverte', limite_prise = $2 where id = $1 and etat = 'depot'",
            )
            .bind(id)
            .bind(depose_le + prise)
            .execute(&mut *c)
            .await?;
            if fait.rows_affected() == 1 {
                let t = Transition {
                    colis,
                    depuis: &["vers_gare"],
                    vers: "en_gare",
                    lieu: &de,
                    evenement: "en_gare_depart",
                    acteur: None,
                    instant: depose_le,
                    detail: "",
                };
                transition(&mut *c, &t, Refus::ColisAbsent).await?;
            }
        }
    }
    // 2. Personne ne l'a prise à temps : le service public la porte, son prix va au Trésor.
    type Echue = (Uuid, Uuid, i64, i64, String, String);
    let echues: Vec<Echue> = sqlx::query_as(
        "select id, colis, limite_prise, prix_tx, gare_depart, gare_arrivee from courses \
         where planete = $1 and etat = 'ouverte' and limite_prise <= $2 for update",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *c)
    .await?;
    for (id, colis, limite, prix, de, vers) in echues {
        let arrivee = limite + moteur::fret::duree_relais_s(d, &de, &vers);
        let fait = sqlx::query(
            "update courses set etat = 'public', arrivee = $2 where id = $1 and etat = 'ouverte'",
        )
        .bind(id)
        .bind(arrivee)
        .execute(&mut *c)
        .await?;
        if fait.rows_affected() == 1 {
            let t = Transition {
                colis,
                depuis: &["en_gare"],
                vers: "en_course",
                lieu: "service_public",
                evenement: "repris_service_public",
                acteur: None,
                instant: limite,
                detail: "",
            };
            transition(&mut *c, &t, Refus::ColisAbsent).await?;
            tresor += prix;
        }
    }
    // 3a. D952 : une flotte d'une autre planète a fait tomber la motrice : le colis est pris. L'expéditeur n'est pas
    //     remboursé, le Logistic n'est pas payé (le voleur a déjà son butin, sur sa flotte).
    let pillees: Vec<(Uuid, Uuid, i64, Option<Uuid>)> = sqlx::query_as(
        "select id, colis, pille_le, pille_par from courses \
         where planete = $1 and etat = 'prise' and pille_le <= $2 for update",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *c)
    .await?;
    for (id, colis, pille_le, voleur) in pillees {
        let fait =
            sqlx::query("update courses set etat = 'pillee' where id = $1 and etat = 'prise'")
                .bind(id)
                .execute(&mut *c)
                .await?;
        if fait.rows_affected() == 1 {
            let t = Transition {
                colis,
                depuis: &["en_course"],
                vers: "pille",
                lieu: "train",
                evenement: "pille",
                acteur: voleur,
                instant: pille_le,
                detail: "",
            };
            transition(&mut *c, &t, Refus::ColisAbsent).await?;
        }
    }
    // 3. Le train l'a livrée. S'il est en retard sur le délai (ce qui ne devrait pas arriver), le service public
    //    finit la course et le Logistic n'est pas payé.
    type Prise = (Uuid, Uuid, i64, i64, Option<Uuid>, i64, String, String);
    let prises: Vec<Prise> = sqlx::query_as(
        "select id, colis, arrivee, limite_livraison, transporteur, prix_tx, gare_depart, gare_arrivee \
         from courses where planete = $1 and etat = 'prise' and pille_le is null \
         and (arrivee <= $2 or limite_livraison <= $2) for update",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *c)
    .await?;
    for (id, colis, arrivee, limite, transporteur, prix, de, vers) in prises {
        if arrivee <= limite {
            if arrivee > instant {
                continue;
            }
            let fait = sqlx::query(
                "update courses set etat = 'arrivee', limite_retrait = $2 where id = $1 and etat = 'prise'",
            )
            .bind(id)
            .bind(arrivee + heures(r.retrait_h))
            .execute(&mut *c)
            .await?;
            if fait.rows_affected() == 1 {
                let t = Transition {
                    colis,
                    depuis: &["en_course"],
                    vers: "en_gare",
                    lieu: &vers,
                    evenement: "livre_en_gare",
                    acteur: transporteur,
                    instant: arrivee,
                    detail: "",
                };
                transition(&mut *c, &t, Refus::ColisAbsent).await?;
            }
        } else {
            let relais = limite + moteur::fret::duree_relais_s(d, &de, &vers);
            let fait = sqlx::query(
                "update courses set etat = 'public', arrivee = $2 where id = $1 and etat = 'prise'",
            )
            .bind(id)
            .bind(relais)
            .execute(&mut *c)
            .await?;
            if fait.rows_affected() == 1 {
                let t = Transition {
                    colis,
                    depuis: &["en_course"],
                    vers: "en_course",
                    lieu: "service_public",
                    evenement: "retard_service_public",
                    acteur: transporteur,
                    instant: limite,
                    detail: "",
                };
                transition(&mut *c, &t, Refus::ColisAbsent).await?;
                tresor += prix;
            }
        }
    }
    // 4. Le service public l'a livrée.
    let publiques: Vec<(Uuid, Uuid, i64, String)> = sqlx::query_as(
        "select id, colis, arrivee, gare_arrivee from courses \
         where planete = $1 and etat = 'public' and arrivee <= $2 for update",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *c)
    .await?;
    for (id, colis, arrivee, vers) in publiques {
        let fait = sqlx::query(
            "update courses set etat = 'arrivee', limite_retrait = $2 where id = $1 and etat = 'public'",
        )
        .bind(id)
        .bind(arrivee + heures(r.retrait_h))
        .execute(&mut *c)
        .await?;
        if fait.rows_affected() == 1 {
            let t = Transition {
                colis,
                depuis: &["en_course"],
                vers: "en_gare",
                lieu: &vers,
                evenement: "livre_en_gare",
                acteur: None,
                instant: arrivee,
                detail: "service_public",
            };
            transition(&mut *c, &t, Refus::ColisAbsent).await?;
        }
    }
    // 5. Personne ne l'a retiré : il part à la seconde main de la Métropole, sans remboursement.
    let oublies: Vec<(Uuid, Uuid, i64)> = sqlx::query_as(
        "select id, colis, limite_retrait from courses \
         where planete = $1 and etat in ('arrivee', 'annulee') and limite_retrait <= $2 for update",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *c)
    .await?;
    for (id, colis, limite) in oublies {
        let fait = sqlx::query(
            "update courses set etat = 'seconde_main' where id = $1 and etat in ('arrivee', 'annulee')",
        )
        .bind(id)
        .execute(&mut *c)
        .await?;
        if fait.rows_affected() == 1 {
            let t = Transition {
                colis,
                depuis: &["en_gare"],
                vers: "seconde_main",
                lieu: "metropole",
                evenement: "seconde_main",
                acteur: None,
                instant: limite,
                detail: "",
            };
            transition(&mut *c, &t, Refus::ColisAbsent).await?;
        }
    }
    if tresor > 0 {
        mouvement_tresor(&mut *c, planete, tresor).await?;
    }
    Ok(())
}

/// D1866 : chaque minute, les courses de chaque planète avancent, et le colon précis qui attend un colis arrivé en gare
/// (celui qu'on a nommé, ou l'expéditeur) le lit à son journal, une fois. Rend le nombre de colons prévenus.
pub async fn prevenir(base: &sqlx::PgPool) -> Resultat<usize> {
    let planetes: Vec<String> = sqlx::query_scalar(
        "select distinct planete from courses where etat in ('depot', 'ouverte', 'prise', 'public', 'arrivee')",
    )
    .fetch_all(base)
    .await?;
    for planete in planetes {
        let mut transaction = base.begin().await?;
        let instant = maintenant_ms().div_euclid(1000);
        let d = moteur::donnees::donnees_de(&planete);
        avancer(&mut transaction, d, &planete, instant).await?;
        transaction.commit().await?;
    }
    let arrivees: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "select id, case retrait when 'moi' then expediteur else retrait_colon end from courses \
         where etat = 'arrivee' and not prevenu \
         and case retrait when 'moi' then expediteur when 'colon' then retrait_colon end is not null",
    )
    .fetch_all(base)
    .await?;
    let mut faits = 0;
    for (course, colon) in arrivees {
        match un_avis(base, course, colon).await {
            Ok(true) => faits += 1,
            Ok(false) => {}
            Err(erreur) => tracing::error!("avis du colis {course} : {erreur:?}"),
        }
    }
    Ok(faits)
}

async fn un_avis(base: &sqlx::PgPool, course: Uuid, colon: Uuid) -> Resultat<bool> {
    let mut transaction = base.begin().await?;
    // La base d'abord, la course ensuite, comme un retrait.
    let texte: Option<String> =
        sqlx::query_scalar("select etat::text from bases where id = $1 for update")
            .bind(colon)
            .fetch_optional(&mut *transaction)
            .await?;
    let Some(texte) = texte else {
        return Ok(false);
    };
    let arrivee: Option<(String, i64, i64, Option<String>)> = sqlx::query_as(
        "update courses k set prevenu = true where id = $1 and etat = 'arrivee' and not prevenu \
         returning gare_arrivee, arrivee, limite_retrait, \
         (select nom from bases where id = k.expediteur and id <> $2)",
    )
    .bind(course)
    .bind(colon)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some((gare, arrivee, limite, de)) = arrivee else {
        return Ok(false);
    };
    let mut etat = lire_etat(&texte)?;
    let quoi = moteur::journal::Evenement::ColisArrive { gare, limite, de };
    moteur::journal::noter(&mut etat, arrivee, quoi);
    enregistrer(&mut transaction, colon, &etat).await?;
    transaction.commit().await?;
    Ok(true)
}

/// Le prix des courses que ce Logistic a livrées dans les règles, versé à sa prochaine action (dans la transaction
/// qui enregistre sa base). Ne dépend que de l'heure d'arrivée : rien d'autre à faire avancer d'abord.
pub(crate) async fn payer(
    c: &mut sqlx::PgConnection,
    base_id: Uuid,
    etat: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let prix: Vec<i64> = sqlx::query_scalar(
        "update courses set paye = true where transporteur = $1 and not paye \
         and etat in ('prise', 'arrivee', 'retiree', 'seconde_main') and pille_le is null \
         and arrivee <= $2 and arrivee <= limite_livraison returning prix_tx",
    )
    .bind(base_id)
    .bind(instant)
    .fetch_all(&mut *c)
    .await?;
    etat.tx += prix.iter().sum::<i64>();
    moteur::transactions::relever(etat, instant, "course", None);
    // D1748 : Pile à l'heure, toutes les courses qu'il a livrées à temps, recomptées quand une nouvelle est payée.
    let mesure = moteur::badges::MesureBadge::CoursesLivrees;
    if !prix.is_empty() && moteur::badges::attendu(etat.donnees(), etat, mesure) {
        let livrees: i64 = sqlx::query_scalar(
            "select count(*) from courses where transporteur = $1 and paye \
             and etat in ('prise', 'arrivee', 'retiree', 'seconde_main') and pille_le is null \
             and arrivee <= limite_livraison",
        )
        .bind(base_id)
        .fetch_one(&mut *c)
        .await?;
        moteur::badges::au_total(etat.donnees(), etat, mesure, livrees as f64, instant);
    }
    // D959 : une course perdue en route (la flotte de l'expéditeur est tombée) lui rend son prix.
    let rendus: Vec<i64> = sqlx::query_scalar(
        "update courses set paye = true where expediteur = $1 and etat = 'perdue' and not paye returning prix_tx",
    )
    .bind(base_id)
    .fetch_all(&mut *c)
    .await?;
    etat.tx += rendus.iter().sum::<i64>();
    moteur::transactions::relever(etat, instant, "course_rendue", None);
    Ok(())
}

/// L'heure de jeu, la planète et l'état de la base d'un colon, sans la verrouiller (pour les lectures).
pub(crate) async fn ma_lecture(
    c: &mut sqlx::PgConnection,
    compte_id: Uuid,
) -> Resultat<(Uuid, String, i64, EtatBase)> {
    let moi: Option<(Uuid, String, String, i64, i16, i64)> = sqlx::query_as(
        "select id, planete, etat::text, decalage_s, vitesse, vitesse_depuis from bases where compte_id = $1",
    )
    .bind(compte_id)
    .fetch_optional(&mut *c)
    .await?;
    let (id, planete, texte, decalage_s, vitesse, vitesse_depuis) =
        moi.ok_or(ErreurApi::Introuvable)?;
    let instant = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    }
    .heure(maintenant_ms());
    Ok((id, planete, instant, lire_etat(&texte)?))
}

/// Une base de la planète par son nom, s'il y en a une.
async fn base_nommee(
    c: &mut sqlx::PgConnection,
    planete: &str,
    nom: &str,
) -> Resultat<Option<(Uuid, String)>> {
    Ok(sqlx::query_as(
        "select id, etat::text from bases where planete = $1 and lower(nom) = lower($2)",
    )
    .bind(planete)
    .bind(nom.trim())
    .fetch_optional(&mut *c)
    .await?)
}

/// Qui peut retirer, vérifié : (genre, colon, ligue).
async fn qui_retire(
    c: &mut sqlx::PgConnection,
    d: &Donnees,
    planete: &str,
    retrait: &str,
    colon: Option<&str>,
    ligue: Option<&str>,
) -> Resultat<(String, Option<Uuid>, Option<String>)> {
    match retrait {
        "moi" | "planete" => Ok((retrait.to_string(), None, None)),
        "colon" => {
            let (id, _) = base_nommee(c, planete, colon.unwrap_or_default())
                .await?
                .ok_or_else(|| regle(Refus::DestinataireInconnu))?;
            Ok(("colon".to_string(), Some(id), None))
        }
        "ligue" => {
            let l = ligue.unwrap_or_default();
            let connue = d.ligues.ligues.iter().any(|f| {
                serde_json::to_value(f.id)
                    .ok()
                    .and_then(|v| v.as_str().map(|s| s == l))
                    .unwrap_or(false)
            });
            if !connue {
                return Err(regle(Refus::DemandeInvalide));
            }
            Ok(("ligue".to_string(), None, Some(l.to_string())))
        }
        _ => Err(regle(Refus::DemandeInvalide)),
    }
}

/// `GET /api/courses` — ses courses, celles à prendre, celles qu'il porte et celles qu'il peut faire chercher.
pub async fn courses(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Courses>> {
    let mut transaction = etat.base.begin().await?;
    let (moi, planete, instant, base) = ma_lecture(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&planete);
    avancer(&mut transaction, d, &planete, instant).await?;
    let ligue = ligue_de(&base);
    // sqlx lit 16 colonnes au plus : les instants viennent groupés dans un texte.
    type Ligne = (
        Uuid,
        Uuid,
        f64,
        String,
        i64,
        String,
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        bool,
        String,
        Option<String>,
        Option<String>,
        String,
    );
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select k.id, k.colis, c.poids_kg, k.urgence, k.prix_tx, k.gare_depart, k.gare_arrivee, k.etat, \
         e.nom, t.nom, r.nom, k.service_public, k.retrait, rc.nom, k.retrait_ligue, \
         concat_ws(' ', k.depose_le, coalesce(k.limite_prise::text, '-'), coalesce(k.charge_le::text, '-'), \
         coalesce(k.limite_livraison::text, '-'), coalesce(k.arrivee::text, '-'), \
         coalesce(k.limite_retrait::text, '-'), \
         (k.expediteur = $2)::text, (k.transporteur = $2)::text, k.paye::text, k.peage_tx) \
         from courses k join colis c on c.id = k.colis \
         left join bases e on e.id = k.expediteur left join bases t on t.id = k.transporteur \
         left join bases r on r.id = k.reserve_a left join bases rc on rc.id = k.retrait_colon \
         where k.planete = $1 and ( \
           (k.expediteur = $2 and (k.etat not in ('retiree', 'seconde_main') or k.cree_le > now() - interval '3 days')) \
           or (k.transporteur = $2 and (not k.paye or k.cree_le > now() - interval '1 day')) \
           or (k.etat = 'ouverte' and k.limite_prise > $3 and (k.reserve_a is null or k.reserve_a = $2)) \
           or (k.etat = 'arrivee' and (k.retrait = 'planete' or (k.retrait = 'colon' and k.retrait_colon = $2) \
               or (k.retrait = 'ligue' and k.retrait_ligue = $4)))) \
         order by k.cree_le desc limit 200",
    )
    .bind(&planete)
    .bind(moi)
    .bind(instant)
    .bind(&ligue)
    .fetch_all(&mut *transaction)
    .await?;
    let mon_nom = base_nom(&mut transaction, moi).await?;
    let mut vues = Vec::with_capacity(lignes.len());
    for l in lignes {
        let champs: Vec<&str> = l.15.split(' ').collect();
        let n = |i: usize| champs.get(i).and_then(|s| s.parse::<i64>().ok());
        let vrai = |i: usize| champs.get(i).is_some_and(|s| *s == "true");
        let de_moi = vrai(6);
        let pour_moi = match l.7.as_str() {
            "arrivee" => match l.12.as_str() {
                "moi" => de_moi,
                "planete" => true,
                "colon" => l.13.as_deref() == Some(mon_nom.as_str()),
                "ligue" => l.14.is_some() && l.14 == ligue,
                _ => false,
            },
            "annulee" => de_moi,
            _ => false,
        };
        vues.push(CourseVue {
            id: l.0.to_string(),
            colis: l.1.to_string()[..6].to_uppercase(),
            poids_kg: l.2,
            urgence: l.3,
            prix_tx: l.4,
            gare_depart: l.5,
            gare_arrivee: l.6,
            etat: l.7,
            expediteur: l.8,
            transporteur: l.9,
            reserve_a: l.10,
            service_public: l.11,
            retrait: l.12,
            retrait_colon: l.13,
            retrait_ligue: l.14,
            depose_le: n(0).unwrap_or_default(),
            limite_prise: n(1),
            charge_le: n(2),
            limite_livraison: n(3),
            arrivee: n(4),
            limite_retrait: n(5),
            de_moi,
            par_moi: vrai(7),
            pour_moi,
            paye: vrai(8),
            peage_tx: n(9).unwrap_or(0),
            peage_estime: None,
        });
    }
    // D953 : un Logistic voit le péage qu'il paierait pour chaque course à prendre (aucun : ligne coupée).
    if base.ligue == Some(moteur::types::Ligue::Logistic)
        && vues.iter().any(|v| v.etat == "ouverte")
    {
        let rl = &d.ligues.lignes;
        let etat_lignes = crate::lignes::lire(&mut transaction, d, &planete, instant).await?;
        let abonne = base.abonnement_lignes > instant;
        for v in vues.iter_mut().filter(|v| v.etat == "ouverte") {
            v.peage_estime = moteur::lignes::route(d, rl, &v.gare_depart, &v.gare_arrivee, &|k| {
                etat_lignes.places(k) > 0
            })
            .map(|route| moteur::lignes::peage(rl, &route, abonne, v.de_moi));
        }
    }
    let colons: Vec<String> = sqlx::query_scalar(
        "select nom from bases where planete = $1 and id <> $2 order by lower(nom) limit 500",
    )
    .bind(&planete)
    .bind(moi)
    .fetch_all(&mut *transaction)
    .await?;
    let logisticiens: Vec<String> = sqlx::query_scalar(
        "select nom from bases where planete = $1 and id <> $2 and etat->>'ligue' = 'logistic' \
         order by lower(nom) limit 500",
    )
    .bind(&planete)
    .bind(moi)
    .fetch_all(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(Json(Courses {
        maintenant: instant,
        gare: moteur::fret::gare_proche(d, base.position(d)),
        gares: moteur::superviseurs::structures(d)
            .into_iter()
            .map(|(id, _)| id)
            .collect(),
        courses: vues,
        colons,
        logisticiens,
    }))
}

async fn base_nom(c: &mut sqlx::PgConnection, id: Uuid) -> Resultat<String> {
    Ok(sqlx::query_scalar("select nom from bases where id = $1")
        .bind(id)
        .fetch_one(&mut *c)
        .await?)
}

/// `POST /api/courses/expedier` — porter un colis prêt à la gare et le mettre en course, payée d'avance.
pub async fn expedier(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeExpedier>,
) -> Resultat<Json<ReponseBase>> {
    limite_courses(&etat, &connecte)?;
    let colis = Uuid::parse_str(&demande.colis).map_err(|_| ErreurApi::Invalide("colis"))?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    avancer(&mut transaction, d, &moi.planete, moi.instant).await?;
    let urgence = d
        .ligues
        .courses
        .urgence(&demande.urgence)
        .ok_or_else(|| regle(Refus::DemandeInvalide))?;
    let gares = moteur::superviseurs::structures(d);
    if !gares.iter().any(|(id, _)| *id == demande.gare_arrivee) {
        return Err(regle(Refus::DemandeInvalide));
    }
    let (retrait, retrait_colon, retrait_ligue) = qui_retire(
        &mut transaction,
        d,
        &moi.planete,
        &demande.retrait,
        demande.retrait_colon.as_deref(),
        demande.retrait_ligue.as_deref(),
    )
    .await?;
    let reserve_a = match demande
        .reserve_a
        .as_deref()
        .filter(|n| !n.trim().is_empty())
    {
        None => None,
        Some(_) if demande.service_public => return Err(regle(Refus::DemandeInvalide)),
        Some(nom) => {
            let (id, texte) = base_nommee(&mut transaction, &moi.planete, nom)
                .await?
                .ok_or_else(|| regle(Refus::DestinataireInconnu))?;
            if lire_etat(&texte)?.ligue != Some(moteur::types::Ligue::Logistic) {
                return Err(regle(Refus::DestinataireInconnu));
            }
            Some(id)
        }
    };
    let pret: Option<f64> = sqlx::query_scalar(
        "select poids_kg from colis where id = $1 and proprietaire = $2 and etat = 'pret' and lieu = 'base' \
         for update",
    )
    .bind(colis)
    .bind(moi.id)
    .fetch_optional(&mut *transaction)
    .await?;
    let poids = pret.ok_or_else(|| regle(Refus::ColisAbsent))?;
    // D959 : une flotte de la base porte le colis ; l'heure du dépôt sera celle de son arrivée.
    let (gare_depart, _) = moteur::fret::porter_colis_flotte(
        d,
        &mut moi.etat,
        demande.flotte,
        &colis.to_string(),
        poids,
        urgence.prix_tx,
        moi.instant,
    )
    .map_err(regle)?;
    let en_gare = PAS_ENCORE;
    if gare_depart == demande.gare_arrivee {
        return Err(regle(Refus::DemandeInvalide));
    }
    sqlx::query(
        "insert into courses (colis, planete, expediteur, urgence, prix_tx, gare_depart, gare_arrivee, retrait, \
         retrait_colon, retrait_ligue, reserve_a, service_public, etat, depose_le, flotte) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'depot', $13, $14)",
    )
    .bind(colis)
    .bind(&moi.planete)
    .bind(moi.id)
    .bind(&urgence.id)
    .bind(urgence.prix_tx)
    .bind(&gare_depart)
    .bind(&demande.gare_arrivee)
    .bind(&retrait)
    .bind(retrait_colon)
    .bind(&retrait_ligue)
    .bind(reserve_a)
    .bind(demande.service_public)
    .bind(en_gare)
    .bind(i32::try_from(demande.flotte).unwrap_or(0))
    .execute(&mut *transaction)
    .await?;
    let t = Transition {
        colis,
        depuis: &["pret"],
        vers: "vers_gare",
        lieu: "route",
        evenement: "porte_a_la_gare",
        acteur: Some(moi.id),
        instant: moi.instant,
        detail: &gare_depart,
    };
    transition(&mut transaction, &t, Refus::ColisAbsent).await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/courses/retrait` — l'expéditeur change qui peut retirer, jusqu'au dernier moment.
pub async fn changer_retrait(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeRetrait>,
) -> Resultat<Json<ReponseBase>> {
    limite_courses(&etat, &connecte)?;
    let course = identifiant(&demande.course)?;
    let mut transaction = etat.base.begin().await?;
    let moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    avancer(&mut transaction, d, &moi.planete, moi.instant).await?;
    let (retrait, retrait_colon, retrait_ligue) = qui_retire(
        &mut transaction,
        d,
        &moi.planete,
        &demande.retrait,
        demande.retrait_colon.as_deref(),
        demande.retrait_ligue.as_deref(),
    )
    .await?;
    let colis: Option<(Uuid, String, String)> = sqlx::query_as(
        "update courses k set retrait = $3, retrait_colon = $4, retrait_ligue = $5 from colis c \
         where k.id = $1 and k.expediteur = $2 and c.id = k.colis \
         and k.etat in ('depot', 'ouverte', 'prise', 'public', 'arrivee') returning c.id, c.etat, c.lieu",
    )
    .bind(course)
    .bind(moi.id)
    .bind(&retrait)
    .bind(retrait_colon)
    .bind(&retrait_ligue)
    .fetch_optional(&mut *transaction)
    .await?;
    let (colis, etat_colis, lieu) = colis.ok_or_else(|| regle(Refus::CoursePrise))?;
    let detail = match (&retrait_colon, &retrait_ligue) {
        (Some(id), _) => format!("colon {}", base_nom(&mut transaction, *id).await?),
        (_, Some(l)) => format!("ligue {l}"),
        _ => retrait.clone(),
    };
    let t = Transition {
        colis,
        depuis: &[etat_colis.as_str()],
        vers: &etat_colis,
        lieu: &lieu,
        evenement: "retrait_change",
        acteur: Some(moi.id),
        instant: moi.instant,
        detail: &detail,
    };
    transition(&mut transaction, &t, Refus::ColisAbsent).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/courses/annuler` — l'expéditeur reprend une course que personne n'a encore prise : le prix lui revient,
/// le colis reste à la gare de départ, où il le fait chercher.
pub async fn annuler(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeCourse>,
) -> Resultat<Json<ReponseBase>> {
    limite_courses(&etat, &connecte)?;
    let course = identifiant(&demande.course)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    avancer(&mut transaction, d, &moi.planete, moi.instant).await?;
    let annulee: Option<(Uuid, i64, String)> = sqlx::query_as(
        "update courses set etat = 'annulee', limite_retrait = $3 \
         where id = $1 and expediteur = $2 and etat = 'ouverte' returning colis, prix_tx, gare_depart",
    )
    .bind(course)
    .bind(moi.id)
    .bind(moi.instant + heures(d.ligues.courses.retrait_h))
    .fetch_optional(&mut *transaction)
    .await?;
    let (colis, prix, gare) = annulee.ok_or_else(|| regle(Refus::CoursePrise))?;
    moi.etat.tx += prix;
    moteur::transactions::relever(&mut moi.etat, moi.instant, "course_rendue", None);
    let t = Transition {
        colis,
        depuis: &["en_gare"],
        vers: "en_gare",
        lieu: &gare,
        evenement: "course_annulee",
        acteur: Some(moi.id),
        instant: moi.instant,
        detail: "",
    };
    transition(&mut transaction, &t, Refus::ColisAbsent).await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/courses/prendre` — un Logistic prend une course : son train va charger le colis et doit le livrer
/// dans le délai de l'urgence. Il est payé à sa prochaine action après l'arrivée.
pub async fn prendre(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeCourse>,
) -> Resultat<Json<ReponseBase>> {
    limite_courses(&etat, &connecte)?;
    let course = identifiant(&demande.course)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    avancer(&mut transaction, d, &moi.planete, moi.instant).await?;
    // D953 : une prise à la fois par planète, pour les lignes.
    crate::lignes::verrouiller(&mut transaction, &moi.planete).await?;
    type Ouverte = (Uuid, String, String, String, f64, Option<Uuid>);
    let ouverte: Option<Ouverte> = sqlx::query_as(
        "select k.colis, k.urgence, k.gare_depart, k.gare_arrivee, c.poids_kg, k.expediteur from courses k \
         join colis c on c.id = k.colis where k.id = $1 and k.planete = $2 and k.etat = 'ouverte' \
         and k.limite_prise > $3 and (k.reserve_a is null or k.reserve_a = $4) for update of k",
    )
    .bind(course)
    .bind(&moi.planete)
    .bind(moi.instant)
    .bind(moi.id)
    .fetch_optional(&mut *transaction)
    .await?;
    let (colis, urgence, de, vers, poids, expediteur) =
        ouverte.ok_or_else(|| regle(Refus::CoursePrise))?;
    let delai = d
        .ligues
        .courses
        .urgence(&urgence)
        .map_or(0, |u| heures(u.livraison_h));
    // D953 : la route par les Superviseurs qui ont une ligne ouverte ; s'ils sont pleins, le train attend en gare.
    let rl = &d.ligues.lignes;
    let lignes = crate::lignes::lire(&mut transaction, d, &moi.planete, moi.instant).await?;
    let route = moteur::lignes::route(d, rl, &de, &vers, &|k| lignes.places(k) > 0)
        .ok_or_else(|| regle(Refus::LigneCoupee))?;
    let (prevu, duree) =
        moteur::fret::prevoir(d, &moi.etat, &de, &vers, poids, moi.instant).map_err(regle)?;
    let occupees = crate::lignes::occupees(&mut transaction, &moi.planete, moi.instant).await?;
    let pas_avant =
        moteur::lignes::premier_depart(prevu, duree, &route, &occupees, &|k| lignes.places(k));
    // Le péage de chaque Superviseur traversé (D955 : à sa région) ; rien pour un abonné, moins pour son propre colis.
    let abonne = moi.etat.abonnement_lignes > moi.instant;
    let peage = moteur::lignes::peage(rl, &route, abonne, expediteur == Some(moi.id));
    if moi.etat.tx < peage {
        return Err(regle(Refus::TxInsuffisants));
    }
    let (charge, arrivee) = moteur::fret::charger_colis(
        d,
        &mut moi.etat,
        &de,
        &vers,
        poids,
        delai,
        pas_avant,
        moi.instant,
    )
    .map_err(regle)?;
    moi.etat.tx -= peage;
    moteur::transactions::relever(&mut moi.etat, moi.instant, "peage", None);
    // D955 : le péage va aux chantiers de la Gare des régions traversées.
    crate::lignes::verser_peage(&mut transaction, d, &moi.planete, &route, peage).await?;
    let route_db: Vec<i32> = route
        .iter()
        .filter_map(|&k| i32::try_from(k).ok())
        .collect();
    let fait = sqlx::query(
        "update courses set etat = 'prise', transporteur = $2, charge_le = $3, limite_livraison = $4, \
         arrivee = $5, route = $6, peage_tx = $7 where id = $1 and etat = 'ouverte'",
    )
    .bind(course)
    .bind(moi.id)
    .bind(charge)
    .bind(charge + delai)
    .bind(arrivee)
    .bind(&route_db)
    .bind(peage)
    .execute(&mut *transaction)
    .await?;
    if fait.rows_affected() != 1 {
        return Err(regle(Refus::CoursePrise));
    }
    let t = Transition {
        colis,
        depuis: &["en_gare"],
        vers: "en_course",
        lieu: "train",
        evenement: "pris_par_train",
        acteur: Some(moi.id),
        instant: moi.instant,
        detail: "",
    };
    transition(&mut transaction, &t, Refus::ColisAbsent).await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/courses/retirer` — faire chercher un colis arrivé (ou annulé) : un cargo du Quai rapporte son contenu.
pub async fn retirer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeCourse>,
) -> Resultat<Json<ReponseBase>> {
    limite_courses(&etat, &connecte)?;
    let course = identifiant(&demande.course)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    avancer(&mut transaction, d, &moi.planete, moi.instant).await?;
    type Ligne = (
        Uuid,
        String,
        String,
        Option<Uuid>,
        Option<Uuid>,
        Option<String>,
        String,
        String,
    );
    let ligne: Option<Ligne> = sqlx::query_as(
        "select k.colis, k.etat, k.retrait, k.expediteur, k.retrait_colon, k.retrait_ligue, c.lieu, \
         c.contenu::text from courses k join colis c on c.id = k.colis \
         where k.id = $1 and k.planete = $2 for update of k",
    )
    .bind(course)
    .bind(&moi.planete)
    .fetch_optional(&mut *transaction)
    .await?;
    let (colis, etat_course, retrait, expediteur, colon, ligue, gare, contenu) =
        ligne.ok_or_else(|| regle(Refus::RetraitInterdit))?;
    let a_moi = expediteur == Some(moi.id);
    let permis = match etat_course.as_str() {
        "arrivee" => match retrait.as_str() {
            "moi" => a_moi,
            "planete" => true,
            "colon" => colon == Some(moi.id),
            "ligue" => ligue.is_some() && ligue == ligue_de(&moi.etat),
            _ => false,
        },
        "annulee" => a_moi,
        _ => false,
    };
    if !permis {
        return Err(regle(Refus::RetraitInterdit));
    }
    let contenu: BTreeMap<String, f64> =
        serde_json::from_str(&contenu).map_err(|_| ErreurApi::Invalide("colis"))?;
    moteur::fret::retirer_colis(d, &mut moi.etat, &gare, &contenu, moi.instant).map_err(regle)?;
    let fait = sqlx::query(
        "update courses set etat = 'retiree', retire_par = $2 where id = $1 and etat in ('arrivee', 'annulee')",
    )
    .bind(course)
    .bind(moi.id)
    .execute(&mut *transaction)
    .await?;
    if fait.rows_affected() != 1 {
        return Err(regle(Refus::RetraitInterdit));
    }
    let t = Transition {
        colis,
        depuis: &["en_gare"],
        vers: "livre",
        lieu: "base",
        evenement: "retire",
        acteur: Some(moi.id),
        instant: moi.instant,
        detail: "",
    };
    transition(&mut transaction, &t, Refus::ColisAbsent).await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}
