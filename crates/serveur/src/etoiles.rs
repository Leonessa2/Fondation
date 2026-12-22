//! D1549, D1550 : les épreuves de ligue de la semaine, à la Capitale, en plus de la guerre des drapeaux (`effort.rs`) et sur la
//! même semaine. Le moteur fabrique et juge les épreuves (`moteur::epreuves_ligue`) ; le serveur tient les étoiles de chaque
//! colon (`etoiles_ligue`), celles de sa planète, et verse à la clôture la somme de chaque Trésor.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::Json;
use moteur::effort;
use moteur::etat::EtatBase;
use moteur::types::Ligue;
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::maintenant_ms;
use crate::comptes::Connecte;
use crate::effort::semaine_reelle;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les colons montrés pour chaque ligue de la planète du joueur.
const COLONS: usize = 5;

/// Le nom d'une ligue dans la base de données (celui de ses données).
fn nom_ligue(ligue: Ligue) -> String {
    serde_json::to_value(ligue)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Après une action : les étoiles que le colon a cette semaine à l'épreuve de sa ligue.
pub(crate) async fn relever(
    connexion: &mut sqlx::PgConnection,
    base: Uuid,
    planete: &str,
    etat: &EtatBase,
    instant: i64,
) -> Resultat<()> {
    let Some(s) = moteur::epreuves_ligue::en_cours(etat, instant) else {
        return Ok(());
    };
    sqlx::query(
        "insert into etoiles_ligue (semaine, base, planete, ligue, etoiles) values ($1, $2, $3, $4, $5) \
         on conflict (semaine, base) do update set planete = $3, ligue = $4, etoiles = $5, gagnees_le = now() \
         where (etoiles_ligue.planete, etoiles_ligue.ligue, etoiles_ligue.etoiles) \
           is distinct from ($3, $4, $5)",
    )
    .bind(semaine_reelle())
    .bind(base)
    .bind(planete)
    .bind(nom_ligue(s.ligue))
    .bind(i32::try_from(s.etoiles).unwrap_or(i32::MAX))
    .execute(&mut *connexion)
    .await?;
    Ok(())
}

/// La semaine close juste avant, versée une seule fois au Trésor public de chaque planète, selon son rang.
pub(crate) async fn verser_gains(connexion: &mut sqlx::PgConnection) -> Resultat<()> {
    let semaine = semaine_reelle() - 1;
    let deja: bool =
        sqlx::query_scalar("select exists (select 1 from gains_epreuves where semaine = $1)")
            .bind(semaine)
            .fetch_one(&mut *connexion)
            .await?;
    if deja {
        return Ok(());
    }
    let liste = totaux(&camps(connexion, semaine).await?);
    for (planete, tx) in effort::gains(&moteur::donnees::donnees().epreuves_ligue.gains_tx, &liste)
    {
        let versee = sqlx::query(
            "insert into gains_epreuves (semaine, planete, tx) values ($1, $2, $3) on conflict do nothing",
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

/// Les étoiles d'une planète pour une semaine : celles des meilleurs colons de chaque ligue.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct CampEtoiles {
    pub planete: String,
    pub etoiles: u32,
    #[ts(type = "Partial<Record<import(\"./Ligue\").Ligue, number>>")]
    pub par_ligue: BTreeMap<String, u32>,
}

/// Un colon de la planète du joueur et ses étoiles de la semaine.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ColonEtoiles {
    pub nom: String,
    pub ligue: Ligue,
    pub etoiles: u32,
    pub moi: bool,
}

/// Une semaine close : les étoiles de chaque planète, et la gagnante.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct SemaineEtoiles {
    #[ts(type = "number")]
    pub semaine: i64,
    pub camps: Vec<CampEtoiles>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gagnante: Option<String>,
    /// Ce que le Trésor de la planète du joueur en a reçu.
    #[ts(type = "number")]
    pub gain_tx: i64,
}

/// La page des épreuves de ligue : la semaine en cours, ses planètes, les colons de celle du joueur et les semaines closes.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PageEtoiles {
    pub planete: String,
    #[ts(type = "number")]
    pub semaine: i64,
    /// La clôture de la semaine et l'instant de la réponse (secondes, temps réel).
    #[ts(type = "number")]
    pub cloture: i64,
    #[ts(type = "number")]
    pub maintenant: i64,
    pub camps: Vec<CampEtoiles>,
    /// Les meilleurs de chaque ligue, sur la planète du joueur.
    pub colons: Vec<ColonEtoiles>,
    /// Les semaines closes, la plus récente d'abord (5 au plus).
    pub semaines: Vec<SemaineEtoiles>,
}

/// Les étoiles de chaque planète ouverte aux colons, pour une semaine.
async fn camps(connexion: &mut sqlx::PgConnection, semaine: i64) -> Resultat<Vec<CampEtoiles>> {
    let meilleurs = moteur::donnees::donnees().epreuves_ligue.meilleurs;
    let lignes: Vec<(String, String, i64)> = sqlx::query_as(
        "select planete, ligue, sum(etoiles) from ( \
           select planete, ligue, etoiles, \
             row_number() over (partition by planete, ligue order by etoiles desc) as rang \
           from etoiles_ligue where semaine = $1) e \
         where rang <= $2 group by planete, ligue",
    )
    .bind(semaine)
    .bind(i64::try_from(meilleurs).unwrap_or(i64::MAX))
    .fetch_all(&mut *connexion)
    .await?;
    Ok(moteur::donnees::PLANETES_OUVERTES
        .iter()
        .map(|p| {
            let par_ligue: BTreeMap<String, u32> = lignes
                .iter()
                .filter(|l| l.0 == *p)
                .map(|l| (l.1.clone(), u32::try_from(l.2).unwrap_or(u32::MAX)))
                .collect();
            CampEtoiles {
                planete: (*p).to_string(),
                etoiles: par_ligue.values().sum(),
                par_ligue,
            }
        })
        .collect())
}

fn totaux(camps: &[CampEtoiles]) -> Vec<(String, u32)> {
    camps
        .iter()
        .map(|c| (c.planete.clone(), c.etoiles))
        .collect()
}

/// `GET /api/epreuves/ligue` — les épreuves de ligue de la semaine (D1549).
pub async fn lire(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<PageEtoiles>> {
    let maintenant = maintenant_ms().div_euclid(1000);
    let semaine = effort::semaine(maintenant);
    let mut transaction = etat.base.begin().await?;
    let moi: Option<(Uuid, String)> =
        sqlx::query_as("select id, planete from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *transaction)
            .await?;
    let (base_id, planete) = moi.ok_or(ErreurApi::Introuvable)?;
    let lignes: Vec<(Uuid, String, String, i32)> = sqlx::query_as(
        "select base, nom, ligue, etoiles from ( \
           select e.base, b.nom, e.ligue, e.etoiles, \
             row_number() over (partition by e.ligue order by e.etoiles desc, e.gagnees_le) as rang \
           from etoiles_ligue e join bases b on b.id = e.base \
           where e.semaine = $1 and e.planete = $2 and e.etoiles > 0) x \
         where rang <= $3 or base = $4 order by ligue, rang",
    )
    .bind(semaine)
    .bind(&planete)
    .bind(COLONS as i64)
    .bind(base_id)
    .fetch_all(&mut *transaction)
    .await?;
    let colons = lignes
        .into_iter()
        .filter_map(|(id, nom, ligue, etoiles)| {
            Some(ColonEtoiles {
                nom,
                ligue: serde_json::from_value(serde_json::Value::String(ligue)).ok()?,
                etoiles: u32::try_from(etoiles).unwrap_or(0),
                moi: id == base_id,
            })
        })
        .collect();
    verser_gains(&mut transaction).await?;
    let mut semaines = Vec::new();
    for s in (semaine - 5..semaine).rev() {
        let c = camps(&mut transaction, s).await?;
        let liste = totaux(&c);
        if liste.iter().all(|x| x.1 == 0) {
            continue;
        }
        semaines.push(SemaineEtoiles {
            semaine: s,
            gagnante: effort::gagnante(&liste),
            gain_tx: sqlx::query_scalar(
                "select tx from gains_epreuves where semaine = $1 and planete = $2",
            )
            .bind(s)
            .bind(&planete)
            .fetch_optional(&mut *transaction)
            .await?
            .unwrap_or(0),
            camps: c,
        });
    }
    let page = PageEtoiles {
        semaine,
        cloture: effort::cloture(maintenant),
        maintenant,
        camps: camps(&mut transaction, semaine).await?,
        colons,
        semaines,
        planete,
    };
    transaction.commit().await?;
    Ok(Json(page))
}
