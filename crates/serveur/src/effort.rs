//! L'Effort de Guerre (BIBLE §13, D699), première version : les drapeaux de la semaine, qui lient
//! plusieurs bases et plusieurs planètes. Le moteur dit les règles (`moteur::effort`) ; le serveur tient
//! la table `drapeaux` : il donne son drapeau à chaque colon Major, le fait prendre par un raid réussi,
//! le dépose à la base quand la flotte qui le porte rentre, et le rend à son colon si elle tombe.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::Json;
use moteur::effort::{self, Drapeau, Porteuse};
use moteur::etat::EtatBase;
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{lire_etat, maintenant_ms};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// La semaine de l'Effort de Guerre en cours (temps réel, comme le Parlement).
pub(crate) fn semaine_reelle() -> i64 {
    effort::semaine(maintenant_ms().div_euclid(1000))
}

/// Donne son drapeau de la semaine au colon Major qui ne l'a pas encore reçu.
pub(crate) async fn donner(
    connexion: &mut sqlx::PgConnection,
    base: Uuid,
    planete: &str,
    etat: &EtatBase,
    semaine: i64,
) -> Resultat<()> {
    if moteur::vue::grade(etat) != moteur::vue::Grade::Major {
        return Ok(());
    }
    sqlx::query(
        "insert into drapeaux (semaine, colon, origine, detenteur) values ($1, $2, $3, $2) \
         on conflict do nothing",
    )
    .bind(semaine)
    .bind(base)
    .bind(planete)
    .execute(&mut *connexion)
    .await?;
    Ok(())
}

/// Les drapeaux de la semaine que détient une base : (colon, nom du colon, origine, flotte).
async fn detenus(
    connexion: &mut sqlx::PgConnection,
    base: Uuid,
    semaine: i64,
) -> Resultat<Vec<(Uuid, String, String, Option<i32>)>> {
    Ok(sqlx::query_as(
        "select d.colon, b.nom, d.origine, d.flotte from drapeaux d join bases b on b.id = d.colon \
         where d.semaine = $1 and d.detenteur = $2 order by b.nom",
    )
    .bind(semaine)
    .bind(base)
    .fetch_all(&mut *connexion)
    .await?)
}

/// Un raid réussi de la flotte `n` de `a` contre `c` (D699) : il prend un drapeau, s'il y en a un à
/// prendre ; il passe dans la soute de la flotte. Le journal des deux bases le dit.
pub(crate) async fn prendre(
    connexion: &mut sqlx::PgConnection,
    (a, nom_a, planete_a, etat_a): (Uuid, &str, &str, &mut EtatBase),
    (c, nom_c, planete_c, etat_c): (Uuid, &str, &str, &mut EtatBase),
    n: usize,
    instant: i64,
) -> Resultat<()> {
    let semaine = semaine_reelle();
    donner(connexion, a, planete_a, etat_a, semaine).await?;
    donner(connexion, c, planete_c, etat_c, semaine).await?;
    let chez = detenus(connexion, c, semaine).await?;
    let a_moi = detenus(connexion, a, semaine).await?;
    let vers = |l: &[(Uuid, String, String, Option<i32>)]| -> Vec<Drapeau> {
        l.iter()
            .map(|(_, nom, origine, _)| Drapeau {
                colon: nom.clone(),
                origine: origine.clone(),
            })
            .collect()
    };
    // Seuls ceux qui sont à la base de la colonie se prennent (pas ceux encore dans ses soutes).
    let a_la_base: Vec<_> = chez.iter().filter(|d| d.3.is_none()).cloned().collect();
    let Some(i) = effort::a_prendre(&vers(&a_la_base), nom_a, nom_c, &vers(&a_moi)) else {
        return Ok(());
    };
    let (colon, nom_colon, _, _) = &a_la_base[i];
    sqlx::query(
        "update drapeaux set detenteur = $3, flotte = $4, pris_le = now() \
         where semaine = $1 and colon = $2",
    )
    .bind(semaine)
    .bind(colon)
    .bind(a)
    .bind(i32::try_from(n).unwrap_or(i32::MAX))
    .execute(&mut *connexion)
    .await?;
    moteur::journal::noter(
        etat_a,
        instant,
        moteur::journal::Evenement::DrapeauPris {
            flotte: n,
            colon: nom_colon.clone(),
            cible: nom_c.to_string(),
        },
    );
    moteur::journal::noter(
        etat_c,
        instant,
        moteur::journal::Evenement::DrapeauVole {
            par: nom_a.to_string(),
            colon: nom_colon.clone(),
        },
    );
    Ok(())
}

/// La flotte `n` de la base est tombée (D699) : les drapeaux qu'elle portait rentrent chez leurs
/// colons. Rend leur nombre.
pub(crate) async fn rendre(
    connexion: &mut sqlx::PgConnection,
    base: Uuid,
    n: usize,
) -> Resultat<u32> {
    let rendus = sqlx::query(
        "update drapeaux set detenteur = colon, flotte = null, pris_le = null \
         where detenteur = $1 and flotte = $2",
    )
    .bind(base)
    .bind(i32::try_from(n).unwrap_or(i32::MAX))
    .execute(&mut *connexion)
    .await?;
    Ok(u32::try_from(rendus.rows_affected()).unwrap_or(u32::MAX))
}

/// Les flottes de la base qui portent des drapeaux (D699) : rentrées, elles les déposent ; tombées
/// (ou parties), elles les perdent. Le journal le dit.
pub(crate) async fn deposer(
    connexion: &mut sqlx::PgConnection,
    base: Uuid,
    etat: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let flottes: Vec<i32> = sqlx::query_scalar(
        "select distinct flotte from drapeaux where detenteur = $1 and flotte is not null",
    )
    .bind(base)
    .fetch_all(&mut *connexion)
    .await?;
    for fl in flottes {
        let n = usize::try_from(fl).unwrap_or(usize::MAX);
        match effort::porteuse(etat.donnees(), etat, n) {
            Porteuse::EnChemin => {}
            Porteuse::Rentree => {
                let poses = sqlx::query(
                    "update drapeaux set flotte = null where detenteur = $1 and flotte = $2",
                )
                .bind(base)
                .bind(fl)
                .execute(&mut *connexion)
                .await?;
                let n_drapeaux = u32::try_from(poses.rows_affected()).unwrap_or(u32::MAX);
                moteur::journal::noter(
                    etat,
                    instant,
                    moteur::journal::Evenement::DrapeauxDeposes {
                        flotte: n,
                        n: n_drapeaux,
                    },
                );
            }
            Porteuse::Tombee | Porteuse::Partie => {
                let perdus = rendre(connexion, base, n).await?;
                moteur::journal::noter(
                    etat,
                    instant,
                    moteur::journal::Evenement::DrapeauxPerdus {
                        flotte: n,
                        n: perdus,
                    },
                );
            }
        }
    }
    Ok(())
}

/// D1422 : la semaine close juste avant, versée une seule fois au Trésor public de chaque planète, selon son rang.
pub(crate) async fn verser_gains(connexion: &mut sqlx::PgConnection) -> Resultat<()> {
    let semaine = semaine_reelle() - 1;
    let deja: bool =
        sqlx::query_scalar("select exists (select 1 from gains_drapeaux where semaine = $1)")
            .bind(semaine)
            .fetch_one(&mut *connexion)
            .await?;
    if deja {
        return Ok(());
    }
    let sc = scores(connexion, semaine).await?;
    let liste: Vec<(String, u32)> = camps(&sc, &BTreeMap::new())
        .into_iter()
        .map(|c| (c.planete, c.drapeaux))
        .collect();
    for (planete, tx) in effort::gains(&moteur::donnees::donnees().capitale.effort.gains_tx, &liste)
    {
        let versee = sqlx::query(
            "insert into gains_drapeaux (semaine, planete, tx) values ($1, $2, $3) on conflict do nothing",
        )
        .bind(semaine)
        .bind(&planete)
        .bind(tx)
        .execute(&mut *connexion)
        .await?;
        if versee.rows_affected() == 1 {
            crate::bases::mouvement_tresor(&mut *connexion, &planete, tx).await?;
        }
    }
    Ok(())
}

/// La victoire de la planète à l'Effort de Guerre (D800), tant que ses bonus durent : la gagnante de la
/// semaine close juste avant.
pub(crate) async fn victoire(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Option<effort::Victoire>> {
    let d = moteur::donnees::donnees();
    let Some(v) = effort::victoire_a(d, maintenant_ms().div_euclid(1000)) else {
        return Ok(None);
    };
    let sc = scores(connexion, v.semaine).await?;
    let liste: Vec<(String, u32)> = camps(&sc, &BTreeMap::new())
        .into_iter()
        .map(|c| (c.planete, c.drapeaux))
        .collect();
    Ok((effort::gagnante(&liste).as_deref() == Some(planete)).then_some(v))
}

/// Écrit la victoire dans la base avant une action (D800) ; la première fois, le Canal Radio l'annonce.
pub(crate) async fn ecrire_victoire(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    etat: &mut EtatBase,
) -> Resultat<()> {
    let Some(v) = victoire(connexion, planete).await? else {
        return Ok(());
    };
    if etat.victoire.map(|w| w.semaine) != Some(v.semaine) {
        moteur::journal::noter(
            etat,
            v.debut.max(etat.calcule_le),
            moteur::journal::Evenement::Victoire { semaine: v.semaine },
        );
    }
    etat.victoire = Some(v);
    Ok(())
}

/// Le score d'une planète pour une semaine (D699).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct CampEffort {
    pub planete: String,
    /// Les drapeaux que ses colons détiennent à leur base.
    pub drapeaux: u32,
    /// Les Flag Points de ses colons, toutes semaines closes : un par drapeau d'un autre colon gardé
    /// jusqu'à la clôture.
    pub flag_points: u32,
}

/// Un drapeau en transit dans une soute (D699).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct DrapeauTransit {
    /// La base dont la flotte l'emporte, et sa planète.
    pub porteur: String,
    pub planete_porteur: String,
    /// Le colon à qui il appartient, et sa planète.
    pub colon: String,
    pub origine: String,
    /// En route vers sa base (D805) : le départ et l'arrivée de l'étape (saut de retour ou trajet).
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depart: Option<i64>,
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrivee: Option<i64>,
    /// En escale dans cette Métropole d'une autre planète : elle attend l'ordre de rentrer.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escale: Option<String>,
}

/// Un drapeau que détient le joueur, d'un autre colon (D699).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct DrapeauTenu {
    pub colon: String,
    pub origine: String,
    /// Le numéro de la flotte qui le ramène, s'il est encore en chemin.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flotte: Option<i32>,
}

/// Où est le drapeau du joueur (D699) : chez qui, et la flotte qui l'emporte s'il est en chemin.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct MonDrapeau {
    pub chez: String,
    pub a_moi: bool,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flotte: Option<i32>,
}

/// Un porte-drapeau de la planète du joueur : ses drapeaux à la base.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PorteDrapeau {
    pub nom: String,
    pub drapeaux: u32,
}

/// Une semaine close : les drapeaux de chaque planète, et la gagnante.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct SemaineEffort {
    #[ts(type = "number")]
    pub semaine: i64,
    pub camps: Vec<CampEffort>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gagnante: Option<String>,
    /// D1422 : ce que le Trésor de la planète du joueur en a reçu.
    #[ts(type = "number")]
    pub gain_tx: i64,
}

/// La page de l'Effort de Guerre (D699, maquette « Capitale · Effort de Guerre »).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct EffortGuerre {
    pub planete: String,
    #[ts(type = "number")]
    pub semaine: i64,
    /// La clôture de la semaine et l'instant de la réponse (secondes, temps réel).
    #[ts(type = "number")]
    pub cloture: i64,
    #[ts(type = "number")]
    pub maintenant: i64,
    pub camps: Vec<CampEffort>,
    pub transit: Vec<DrapeauTransit>,
    /// Le joueur a le grade qu'il faut pour avoir un drapeau (Major).
    pub a_le_grade: bool,
    /// Où est son drapeau : chez lui, ou chez qui (et en chemin ou non). Absent : pas de drapeau.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mon_drapeau: Option<MonDrapeau>,
    /// Les drapeaux d'autres colons qu'il détient.
    pub tenus: Vec<DrapeauTenu>,
    pub flag_points: u32,
    pub porte_drapeaux: Vec<PorteDrapeau>,
    /// Les semaines closes, la plus récente d'abord (5 au plus).
    pub semaines: Vec<SemaineEffort>,
    /// La victoire de la planète du joueur, tant que ses bonus durent (D800).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub victoire: Option<effort::Victoire>,
}

/// Les drapeaux d'une semaine détenus à la base, par planète du détenteur.
async fn scores(
    connexion: &mut sqlx::PgConnection,
    semaine: i64,
) -> Resultat<BTreeMap<String, u32>> {
    let lignes: Vec<(String, i64)> = sqlx::query_as(
        "select b.planete, count(*) from drapeaux d join bases b on b.id = d.detenteur \
         where d.semaine = $1 and d.flotte is null group by b.planete",
    )
    .bind(semaine)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|(p, n)| (p, u32::try_from(n).unwrap_or(u32::MAX)))
        .collect())
}

fn camps(scores: &BTreeMap<String, u32>, points: &BTreeMap<String, u32>) -> Vec<CampEffort> {
    moteur::donnees::PLANETES_OUVERTES
        .iter()
        .map(|p| CampEffort {
            planete: (*p).to_string(),
            drapeaux: scores.get(*p).copied().unwrap_or(0),
            flag_points: points.get(*p).copied().unwrap_or(0),
        })
        .collect()
}

/// `GET /api/effort` — la course aux drapeaux de la semaine (D699).
pub async fn effort(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<EffortGuerre>> {
    let maintenant = maintenant_ms().div_euclid(1000);
    let semaine = effort::semaine(maintenant);
    let mut transaction = etat.base.begin().await?;
    let moi: Option<(Uuid, String)> =
        sqlx::query_as("select id, planete from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *transaction)
            .await?;
    let (base_id, planete) = moi.ok_or(ErreurApi::Introuvable)?;
    // Chaque colon Major reçoit son drapeau de la semaine.
    let mut majors = crate::etats_lus::colonies(&mut transaction, None).await?;
    majors.retain(|c| moteur::vue::grade(&c.etat) == moteur::vue::Grade::Major);
    let a_le_grade = majors.iter().any(|c| c.id == base_id);
    sqlx::query(
        "insert into drapeaux (semaine, colon, origine, detenteur) \
         select $1, colon, origine, colon from unnest($2::uuid[], $3::text[]) as t(colon, origine) \
         where not exists (select 1 from drapeaux d where d.semaine = $1 and d.colon = t.colon) \
         on conflict do nothing",
    )
    .bind(semaine)
    .bind(majors.iter().map(|c| c.id).collect::<Vec<_>>())
    .bind(
        majors
            .iter()
            .map(|c| c.planete.as_str())
            .collect::<Vec<_>>(),
    )
    .execute(&mut *transaction)
    .await?;
    // Les Flag Points : les drapeaux d'autres colons détenus à la base à la clôture des semaines passées.
    let fp: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "select b.id, b.planete, count(*) from drapeaux d join bases b on b.id = d.detenteur \
         where d.semaine < $1 and d.flotte is null and d.colon <> d.detenteur group by b.id, b.planete",
    )
    .bind(semaine)
    .fetch_all(&mut *transaction)
    .await?;
    let mut points_planete: BTreeMap<String, u32> = BTreeMap::new();
    let mut flag_points = 0;
    for (id, p, n) in fp {
        let n = u32::try_from(n).unwrap_or(u32::MAX);
        *points_planete.entry(p).or_insert(0) += n;
        if id == base_id {
            flag_points = n;
        }
    }
    let actuels = scores(&mut transaction, semaine).await?;
    let transit: Vec<(String, String, String, String, String, Option<i32>)> = sqlx::query_as(
        "select p.nom, p.planete, c.nom, d.origine, p.etat::text, d.flotte from drapeaux d \
         join bases p on p.id = d.detenteur join bases c on c.id = d.colon \
         where d.semaine = $1 and d.flotte is not null order by d.pris_le",
    )
    .bind(semaine)
    .fetch_all(&mut *transaction)
    .await?;
    let mien: Option<(String, Uuid, Option<i32>)> = sqlx::query_as(
        "select b.nom, b.id, d.flotte from drapeaux d join bases b on b.id = d.detenteur \
         where d.semaine = $1 and d.colon = $2",
    )
    .bind(semaine)
    .bind(base_id)
    .fetch_optional(&mut *transaction)
    .await?;
    let tenus = detenus(&mut transaction, base_id, semaine)
        .await?
        .into_iter()
        .filter(|d| d.0 != base_id)
        .map(|(_, colon, origine, flotte)| DrapeauTenu {
            colon,
            origine,
            flotte,
        })
        .collect();
    let porteurs: Vec<(String, i64)> = sqlx::query_as(
        "select b.nom, count(*) from drapeaux d join bases b on b.id = d.detenteur \
         where d.semaine = $1 and d.flotte is null and b.planete = $2 \
         group by b.nom order by count(*) desc, b.nom limit 10",
    )
    .bind(semaine)
    .bind(&planete)
    .fetch_all(&mut *transaction)
    .await?;
    verser_gains(&mut transaction).await?;
    let mut semaines = Vec::new();
    for s in (semaine - 5..semaine).rev() {
        let sc = scores(&mut transaction, s).await?;
        if sc.is_empty() {
            continue;
        }
        let c = camps(&sc, &BTreeMap::new());
        let liste: Vec<(String, u32)> = c.iter().map(|k| (k.planete.clone(), k.drapeaux)).collect();
        semaines.push(SemaineEffort {
            semaine: s,
            gagnante: effort::gagnante(&liste),
            gain_tx: sqlx::query_scalar(
                "select tx from gains_drapeaux where semaine = $1 and planete = $2",
            )
            .bind(s)
            .bind(&planete)
            .fetch_optional(&mut *transaction)
            .await?
            .unwrap_or(0),
            camps: c,
        });
    }
    let victoire = victoire(&mut transaction, &planete).await?;
    transaction.commit().await?;
    Ok(Json(EffortGuerre {
        planete,
        semaine,
        cloture: effort::cloture(maintenant),
        maintenant,
        camps: camps(&actuels, &points_planete),
        transit: transit
            .into_iter()
            .map(|(porteur, planete_porteur, colon, origine, etat, flotte)| {
                // D805 : où en est la flotte porteuse.
                let n = flotte.and_then(|n| usize::try_from(n).ok());
                let retour = match (lire_etat(&etat), n) {
                    (Ok(e), Some(n)) => effort::retour(&e, n, maintenant),
                    _ => effort::Retour::Arretee,
                };
                let (depart, arrivee, escale) = match retour {
                    effort::Retour::EnRoute { depart, arrivee } => {
                        (Some(depart), Some(arrivee), None)
                    }
                    effort::Retour::Escale { ville } => (None, None, Some(ville)),
                    effort::Retour::Arretee => (None, None, None),
                };
                DrapeauTransit {
                    porteur,
                    planete_porteur,
                    colon,
                    origine,
                    depart,
                    arrivee,
                    escale,
                }
            })
            .collect(),
        a_le_grade,
        mon_drapeau: mien.map(|(chez, id, flotte)| MonDrapeau {
            chez,
            a_moi: id == base_id,
            flotte,
        }),
        tenus,
        flag_points,
        porte_drapeaux: porteurs
            .into_iter()
            .map(|(nom, n)| PorteDrapeau {
                nom,
                drapeaux: u32::try_from(n).unwrap_or(u32::MAX),
            })
            .collect(),
        semaines,
        victoire,
    }))
}
