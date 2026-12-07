//! Les raids entre colons de planètes différentes (BIBLE §11.2 ter, D35, D673, D685). Le moteur fait
//! le combat et ses effets ; le serveur tient ce qui lie plusieurs bases : les raids en route, les
//! « trains » (la fenêtre avant l'arrivée des forces de sécurité, le pillage plafonné pour tout le
//! raid), la sécurisation d'une base tombée, le délai par assaillant et les primes sur la tête des
//! pillards. Un raid se joue quand l'assaillant ou sa cible ouvre le jeu, à l'heure de son arrivée.

use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::etat::{EtatBase, TUTO_LIBRE};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Envoyer une flotte en escale raider une colonie de la planète (D685).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeRaid {
    pub flotte: usize,
    /// Le nom de la base visée.
    pub base: String,
}

/// Une colonie d'une autre planète, vue de sa surface (D685).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Colonie {
    pub nom: String,
    #[ts(type = "[number, number]")]
    pub point: [f64; 2],
    /// Pourquoi on ne peut pas la raider maintenant : « tutoriel » (elle s'installe), « protegee »
    /// (pas encore Major, D687), « securisee » (tombée à 0 %, D35). Aucune : on peut.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub abri: Option<String>,
    /// Jusqu'à quand dure l'abri (heure du jeu, secondes).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub jusqu_a: Option<i64>,
    /// Ce que rapporterait de la raider : la part de la prime que la planète du joueur a mise sur la
    /// tête de ce colon (D673), en TX.
    pub prime_tx: f64,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Colonies {
    pub colonies: Vec<Colonie>,
}

/// Un pillard d'une autre planète recherché par celle du joueur (D673).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Pillard {
    /// Le nom de sa base.
    pub nom: String,
    /// Sa planète.
    pub planete: String,
    /// La prime qui reste sur sa tête, en TX.
    pub prime_tx: f64,
    /// Son dernier raid chez nous, et la fin de l'avis.
    #[ts(type = "number")]
    pub pose: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Pillards {
    pub pillards: Vec<Pillard>,
}

/// Les chiffres des raids (les mêmes sur toutes les planètes).
fn regles() -> &'static moteur::donnees::ReglesRaid {
    &moteur::donnees::donnees().flottes.combat.raid
}

/// Pourquoi une base est à l'abri des raids à cet instant, et jusqu'à quand (D685).
async fn abri(
    connexion: &mut sqlx::PgConnection,
    base: Uuid,
    etat: &EtatBase,
    instant: i64,
) -> Resultat<Option<(String, Option<i64>)>> {
    if etat.tutoriel < TUTO_LIBRE {
        return Ok(Some(("tutoriel".into(), None)));
    }
    // À l'abri jusqu'au grade Major (D687, Jonathan : « Major »).
    if moteur::vue::grade(etat) != moteur::vue::Grade::Major {
        return Ok(Some(("protegee".into(), None)));
    }
    let securisee: Option<i64> = sqlx::query_scalar(
        "select max(securisee_jusqu) from trains where cible = $1 and securisee_jusqu > $2",
    )
    .bind(base)
    .bind(instant)
    .fetch_one(&mut *connexion)
    .await?;
    Ok(securisee.map(|fin| ("securisee".to_string(), Some(fin))))
}

/// Ce que rapporte de raider ce colon : la part de la prime que la planète `planete` a mise sur sa
/// tête (D673).
async fn prime_sur(
    connexion: &mut sqlx::PgConnection,
    pillard: Uuid,
    planete: &str,
    instant: i64,
) -> Resultat<f64> {
    let r = regles();
    let primes: Vec<(f64, i64)> = sqlx::query_as(
        "select prime_tx, pose from primes where pillard = $1 and planete = $2 and not payee",
    )
    .bind(pillard)
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let total: f64 = primes
        .iter()
        .map(|&(p, pose)| moteur::raids::prime_restante(r, p, pose, instant))
        .sum();
    Ok(total * r.prime_raid_pct / 100.0)
}

/// `GET /api/colonies/{planete}` — les colonies d'une autre planète, sur sa surface (D685).
pub async fn colonies(
    State(etat): State<Etat>,
    connecte: Connecte,
    Path(planete): Path<String>,
) -> Resultat<Json<Colonies>> {
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Ok(Json(Colonies {
            colonies: Vec::new(),
        }));
    }
    let mut connexion = etat.base.acquire().await?;
    let ma_planete: String = sqlx::query_scalar("select planete from bases where compte_id = $1")
        .bind(connecte.compte_id)
        .fetch_optional(&mut *connexion)
        .await?
        .ok_or(ErreurApi::Introuvable)?;
    type Ligne = (Uuid, Uuid, String, String);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, etat::text \
         from bases where planete = $1 and compte_id <> $2 order by cree_le",
    )
    .bind(&planete)
    .bind(connecte.compte_id)
    .fetch_all(&mut *connexion)
    .await?;
    let ici = donnees_de(&planete);
    let instant = maintenant_ms().div_euclid(1000);
    let mut colonies = Vec::new();
    for (id, compte, nom, texte) in lignes {
        let Ok(base) = lire_etat(&texte) else {
            continue;
        };
        let abri = abri(&mut connexion, id, &base, instant).await?;
        let prime_tx = prime_sur(&mut connexion, compte, &ma_planete, instant).await?;
        colonies.push(Colonie {
            nom,
            point: base.position(ici),
            jusqu_a: abri.as_ref().and_then(|a| a.1),
            abri: abri.map(|a| a.0),
            prime_tx,
        });
    }
    Ok(Json(Colonies { colonies }))
}

/// `GET /api/pillards` — les pillards d'autres planètes recherchés par celle du joueur (D673).
pub async fn pillards(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Pillards>> {
    let r = regles();
    type Ligne = (String, String, f64, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select b.nom, b.planete, p.prime_tx, p.pose from primes p \
         join bases b on b.compte_id = p.pillard \
         where not p.payee \
           and p.planete = (select planete from bases where compte_id = $1) \
         order by p.pose desc",
    )
    .bind(connecte.compte_id)
    .fetch_all(&etat.base)
    .await?;
    let instant = maintenant_ms().div_euclid(1000);
    let mut pillards: Vec<Pillard> = Vec::new();
    for (nom, planete, prime_tx, pose) in lignes {
        let reste = moteur::raids::prime_restante(r, prime_tx, pose, instant);
        if reste <= 0.0 {
            continue;
        }
        match pillards.iter_mut().find(|p| p.nom == nom) {
            Some(p) => p.prime_tx += reste,
            None => pillards.push(Pillard {
                nom,
                planete,
                prime_tx: reste,
                pose,
                fin: pose + r.prime_duree_s,
            }),
        }
    }
    Ok(Json(Pillards { pillards }))
}

/// `POST /api/raid` — une flotte en escale part raider une colonie de la planète (D685) : les deux
/// bases sont verrouillées dans l'ordre de leur identifiant.
pub async fn raider(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeRaid>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("raid:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or nom = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(&demande.base)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let cible = lignes
        .iter()
        .find(|l| l.2 == demande.base && l.1 != connecte.compte_id && l.3 != moi.3)
        .ok_or(ErreurApi::Invalide("base"))?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    // Il faut être Major pour raider (BIBLE §4.2, D687).
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    let base_cible = lire_etat(&cible.4)?;
    if let Some((raison, _)) = abri(&mut transaction, cible.0, &base_cible, instant).await? {
        return Err(ErreurApi::Regle(format!("raid_{raison}")));
    }
    // Le délai par assaillant (D35), sauf pendant la fenêtre d'un train en cours.
    let r = regles();
    let dernier: Option<i64> = sqlx::query_scalar(
        "select max(arrivee) from raids where attaquant = $1 and cible = $2 and resolu",
    )
    .bind(moi.0)
    .bind(cible.0)
    .fetch_one(&mut *transaction)
    .await?;
    let train_ouvert: bool = sqlx::query_scalar(
        "select exists(select 1 from trains where cible = $1 and debut + $3 >= $2)",
    )
    .bind(cible.0)
    .bind(instant)
    .bind(r.fenetre_s)
    .fetch_one(&mut *transaction)
    .await?;
    if dernier.is_some_and(|t| instant - t < r.delai_s) && !train_ouvert {
        return Err(ErreurApi::Regle("raid_trop_tot".into()));
    }
    let ici = donnees_de(&cible.3);
    let point = base_cible.position(ici);
    let d = base.donnees();
    let arrivee = moteur::raids::partir(
        d,
        ici,
        &mut base,
        demande.flotte,
        &cible.0.to_string(),
        &cible.2,
        point,
        instant,
    )
    .map_err(regle)?;
    sqlx::query(
        "insert into raids (attaquant, flotte, cible, depart, arrivee) values ($1, $2, $3, $4, $5)",
    )
    .bind(moi.0)
    .bind(i32::try_from(demande.flotte).unwrap_or(0))
    .bind(cible.0)
    .bind(instant)
    .bind(arrivee)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Joue les raids arrivés où ce colon est l'assaillant ou la cible. Une panne ne bloque pas le jeu :
/// elle est notée, le raid attendra la visite suivante.
pub(crate) async fn resoudre(etat: &Etat, compte_id: Uuid) {
    let dus: Result<Vec<i64>, sqlx::Error> = sqlx::query_scalar(
        "select r.id from raids r \
         join bases a on a.id = r.attaquant join bases c on c.id = r.cible \
         where not r.resolu and (a.compte_id = $1 or c.compte_id = $1) \
         order by r.arrivee",
    )
    .bind(compte_id)
    .fetch_all(&etat.base)
    .await;
    let dus = match dus {
        Ok(dus) => dus,
        Err(erreur) => {
            tracing::error!("raids en attente illisibles : {erreur}");
            return;
        }
    };
    for id in dus {
        if let Err(erreur) = resoudre_un(etat, id).await {
            tracing::error!("raid {id} non joué : {erreur}");
        }
    }
}

/// Le raid est joué (ou n'aura pas lieu).
async fn fini(connexion: &mut sqlx::PgConnection, id: i64) -> Resultat<()> {
    sqlx::query("update raids set resolu = true where id = $1")
        .bind(id)
        .execute(connexion)
        .await?;
    Ok(())
}

/// Joue un raid s'il est arrivé (à l'heure de l'assaillant).
async fn resoudre_un(etat: &Etat, id: i64) -> Resultat<()> {
    let r = regles();
    let mut transaction = etat.base.begin().await?;
    let raid: Option<(Uuid, i32, Uuid, i64, bool)> = sqlx::query_as(
        "select attaquant, flotte, cible, arrivee, resolu from raids where id = $1 for update",
    )
    .bind(id)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some((attaquant, flotte, cible, arrivee, false)) = raid else {
        return Ok(());
    };
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where id = $1 or id = $2 order by id for update",
    )
    .bind(attaquant)
    .bind(cible)
    .fetch_all(&mut *transaction)
    .await?;
    let (Some(a), Some(c)) = (
        lignes.iter().find(|l| l.0 == attaquant),
        lignes.iter().find(|l| l.0 == cible),
    ) else {
        return Ok(());
    };
    let horloge = Horloge {
        decalage_s: a.5,
        vitesse: a.6,
        vitesse_depuis: a.7,
    };
    if horloge.heure(maintenant_ms()) < arrivee {
        return Ok(());
    }
    let n = usize::try_from(flotte).unwrap_or(usize::MAX);
    let mut base_a = lire_etat(&a.4)?;
    if base_a.calcule_le < arrivee {
        moteur::temps::avancer_avec(base_a.donnees(), &mut base_a, arrivee);
    }
    let mut base_c = lire_etat(&c.4)?;
    if base_c.calcule_le < arrivee {
        moteur::temps::avancer_avec(base_c.donnees(), &mut base_c, arrivee);
    }
    // La flotte n'est plus en route vers cette base (rentrée, tombée) : le raid n'a pas lieu.
    let en_route = base_a
        .flottes
        .get(n)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| s.raid.as_ref())
        .is_some_and(|raid| raid.base == cible.to_string());
    if !en_route {
        fini(&mut transaction, id).await?;
        transaction.commit().await?;
        return Ok(());
    }
    let train: Option<(i64, f64, f64, Option<i64>)> = sqlx::query_as(
        "select debut, plafond_kg, pille_kg, securisee_jusqu from trains \
         where cible = $1 and debut <= $2 order by debut desc limit 1 for update",
    )
    .bind(cible)
    .bind(arrivee)
    .fetch_optional(&mut *transaction)
    .await?;
    if train.is_some_and(|t| t.3.is_some_and(|fin| fin > arrivee)) {
        // Les forces de sécurité ont sécurisé la base : la flotte revient sans combattre.
        moteur::raids::annuler(&mut base_a, n, arrivee);
        enregistrer(&mut transaction, a.0, &base_a).await?;
        fini(&mut transaction, id).await?;
        transaction.commit().await?;
        return Ok(());
    }
    let ici = donnees_de(&c.3);
    let (debut, plafond, deja) = match train {
        Some((debut, plafond, deja, _)) if arrivee <= debut + r.fenetre_s => (debut, plafond, deja),
        _ => {
            // Un nouveau train : le pillage de tout le raid est plafonné (D35).
            let plafond =
                moteur::raids::minerai_stocke_kg(ici, &base_c) * r.plafond_pillage_pct / 100.0;
            sqlx::query(
                "insert into trains (cible, debut, plafond_kg) values ($1, $2, $3) \
                 on conflict (cible, debut) do nothing",
            )
            .bind(cible)
            .bind(arrivee)
            .bind(plafond)
            .execute(&mut *transaction)
            .await?;
            (arrivee, plafond, 0.0)
        }
    };
    let mut combat =
        moteur::raids::jouer(ici, &base_a.flottes[n], n, &base_c, plafond - deja, arrivee);
    let Some(issue) = combat.raid.as_mut() else {
        return Ok(());
    };
    issue.attaquant.clone_from(&a.2);
    issue.cible.clone_from(&c.2);
    let kg = moteur::raids::kg_pille(ici, &issue.pille);
    let touche = issue.base_apres_pct < issue.base_avant_pct - 1e-9 || kg > 0.0;
    // La monnaie de sa pièce (D673) : la cible était un pillard recherché par la planète de
    // l'assaillant ; une part de la prime lui revient, et l'avis est levé.
    if touche && !combat.flotte_detruite {
        let primes: Vec<(i64, f64, i64)> = sqlx::query_as(
            "select id, prime_tx, pose from primes \
             where pillard = $1 and planete = $2 and not payee for update",
        )
        .bind(c.1)
        .bind(&a.3)
        .fetch_all(&mut *transaction)
        .await?;
        let total: f64 = primes
            .iter()
            .map(|&(_, p, pose)| moteur::raids::prime_restante(r, p, pose, arrivee))
            .sum::<f64>()
            * r.prime_raid_pct
            / 100.0;
        if total >= 1.0 {
            issue.prime_tx = total.round() as i64;
            let ids: Vec<i64> = primes.iter().map(|p| p.0).collect();
            sqlx::query("update primes set payee = true where id = any($1)")
                .bind(&ids)
                .execute(&mut *transaction)
                .await?;
        }
    }
    let tombee = issue.tombee;
    moteur::raids::subir(ici, &mut base_c, &combat);
    moteur::raids::mener(base_a.donnees(), &mut base_a, n, &combat);
    sqlx::query(
        "update trains set pille_kg = pille_kg + $3, \
         securisee_jusqu = case when $4 then $2 + $5 else securisee_jusqu end \
         where cible = $1 and debut = $2",
    )
    .bind(cible)
    .bind(debut)
    .bind(kg)
    .bind(tombee)
    .bind(r.fenetre_s + r.securisee_s)
    .execute(&mut *transaction)
    .await?;
    if touche {
        // Une prime sur la tête du pillard, chez la planète qu'il a raidée (D673).
        sqlx::query(
            "insert into primes (pillard, planete, prime_tx, pose) values ($1, $2, $3, $4)",
        )
        .bind(a.1)
        .bind(&c.3)
        .bind(moteur::raids::prime(r, kg))
        .bind(arrivee)
        .execute(&mut *transaction)
        .await?;
    }
    sqlx::query("update raids set resolu = true, pille_kg = $2, tombee = $3 where id = $1")
        .bind(id)
        .bind(kg)
        .bind(tombee)
        .execute(&mut *transaction)
        .await?;
    enregistrer(&mut transaction, a.0, &base_a).await?;
    enregistrer(&mut transaction, c.0, &base_c).await?;
    transaction.commit().await?;
    Ok(())
}
