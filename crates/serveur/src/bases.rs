//! La base du joueur : lecture, actions, classement.
//!
//! Le serveur est l'arbitre. Chaque action est une transaction : on verrouille la base du joueur,
//! le moteur la fait avancer jusqu'à « maintenant » et applique l'action, on enregistre.
//! Une lecture ne réécrit rien : la production se calcule à la demande (PLAN-RUST §0.4).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::extract::{Query, State};
use axum::Json;
use moteur::actions::{self, Action};
use moteur::etat::EtatBase;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::comptes::Connecte;
use crate::config::Environnement;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Ce que le serveur renvoie après une lecture ou une action sur la base.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ReponseBase {
    pub nom: String,
    pub planete: String,
    /// L'état enregistré ; l'interface le fait avancer elle-même avec le moteur (WebAssembly).
    pub etat: EtatBase,
    /// L'heure du serveur (secondes), pour que l'interface cale son horloge dessus.
    #[ts(type = "number")]
    pub maintenant: i64,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct LigneClassement {
    pub rang: u32,
    pub pseudo: String,
    #[ts(type = "number")]
    pub points: i64,
    pub moi: bool,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Classement {
    /// Les 50 premiers, et le joueur.
    pub lignes: Vec<LigneClassement>,
    /// Nombre de colons classés.
    pub total: u32,
    /// Matricule du joueur : son numéro d'arrivée (D540).
    pub matricule: u32,
    /// Instant de son arrivée (secondes).
    #[ts(type = "number")]
    pub arrivee: i64,
}

fn maintenant() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn lire_etat(texte: &str) -> Resultat<EtatBase> {
    serde_json::from_str(texte).map_err(|erreur| {
        tracing::error!("état de base illisible : {erreur}");
        ErreurApi::Interne
    })
}

fn ecrire_etat(etat: &EtatBase) -> Resultat<String> {
    serde_json::to_string(etat).map_err(|erreur| {
        tracing::error!("état de base non enregistrable : {erreur}");
        ErreurApi::Interne
    })
}

/// Crée la base du joueur s'il n'en a pas encore (D317 : tout au niveau 0, prêt à tourner).
async fn creer_si_absente(etat: &Etat, connecte: &Connecte, instant: i64) -> Resultat<()> {
    let neuve = EtatBase::arrivee(instant);
    sqlx::query(
        "insert into bases (compte_id, nom, etat, points) values ($1, $2, $3::jsonb, $4) \
         on conflict (compte_id) do nothing",
    )
    .bind(connecte.compte_id)
    .bind(format!("Avant-poste de {}", connecte.pseudo))
    .bind(ecrire_etat(&neuve)?)
    .bind(moteur::vue::points(&neuve))
    .execute(&etat.base)
    .await?;
    Ok(())
}

/// `GET /api/base` — la base du joueur connecté (créée à la première visite).
pub async fn lire(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<ReponseBase>> {
    let instant = maintenant();
    let requete = "select nom, planete, etat::text from bases where compte_id = $1";
    let mut ligne: Option<(String, String, String)> = sqlx::query_as(requete)
        .bind(connecte.compte_id)
        .fetch_optional(&etat.base)
        .await?;
    if ligne.is_none() {
        creer_si_absente(&etat, &connecte, instant).await?;
        ligne = sqlx::query_as(requete)
            .bind(connecte.compte_id)
            .fetch_optional(&etat.base)
            .await?;
    }
    let (nom, planete, texte) = ligne.ok_or(ErreurApi::Interne)?;
    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: lire_etat(&texte)?,
        maintenant: instant,
    }))
}

/// `POST /api/base/action` — une action du joueur sur sa base.
pub async fn agir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(action): Json<Action>,
) -> Resultat<Json<ReponseBase>> {
    // Garde-fou : un joueur (ou un script) ne peut pas marteler le serveur.
    let cle = format!("action:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 240, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let instant = maintenant();
    let mut transaction = etat.base.begin().await?;
    let ligne: Option<(Uuid, String, String, String)> = sqlx::query_as(
        "select id, nom, planete, etat::text from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?;
    let (id, nom, planete, texte) = ligne.ok_or(ErreurApi::Introuvable)?;
    let mut base = lire_etat(&texte)?;

    actions::jouer(&mut base, &action, instant).map_err(|refus| ErreurApi::Regle(refus.code()))?;

    sqlx::query("update bases set etat = $2::jsonb, points = $3, modifie_le = now() where id = $1")
        .bind(id)
        .bind(ecrire_etat(&base)?)
        .bind(moteur::vue::points(&base))
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;

    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: base,
        maintenant: instant,
    }))
}

/// D'où recommencer : de l'arrivée, ou de la moitié de la prise en main.
#[derive(Deserialize)]
pub struct Depuis {
    #[serde(default)]
    mi_parcours: bool,
}

/// `POST /api/base/recommencer` — remet la base du joueur à l'arrivée (D528). Outil de
/// développement : il n'existe pas en production, où l'adresse répond « introuvable ».
/// Avec `?mi_parcours=true`, la base reprend à la moitié de la prise en main (D541).
pub async fn recommencer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Query(depuis): Query<Depuis>,
) -> Resultat<Json<ReponseBase>> {
    if etat.config.environnement == Environnement::Prod {
        return Err(ErreurApi::Introuvable);
    }
    let instant = maintenant();
    creer_si_absente(&etat, &connecte, instant).await?;
    let neuve = if depuis.mi_parcours {
        actions::mi_parcours(instant).map_err(|refus| ErreurApi::Regle(refus.code()))?
    } else {
        EtatBase::arrivee(instant)
    };
    let ligne: Option<(String, String)> = sqlx::query_as(
        "update bases set etat = $2::jsonb, points = $3, modifie_le = now() \n         where compte_id = $1 returning nom, planete",
    )
    .bind(connecte.compte_id)
    .bind(ecrire_etat(&neuve)?)
    .bind(moteur::vue::points(&neuve))
    .fetch_optional(&etat.base)
    .await?;
    let (nom, planete) = ligne.ok_or(ErreurApi::Introuvable)?;
    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: neuve,
        maintenant: instant,
    }))
}

/// `GET /api/classement` — les 50 premières bases, et le rang du joueur connecté.
pub async fn classement(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<Classement>> {
    let lignes: Vec<(i64, Uuid, String, i64)> = sqlx::query_as(
        "select rang, compte_id, pseudo, points from ( \
           select rank() over (order by b.points desc) as rang, b.compte_id, c.pseudo, b.points, b.cree_le \
           from bases b join comptes c on c.id = b.compte_id \
         ) t where rang <= 50 or compte_id = $1 order by rang, cree_le",
    )
    .bind(connecte.compte_id)
    .fetch_all(&etat.base)
    .await?;
    let (total, matricule, arrivee): (i64, i64, i64) = sqlx::query_as(
        "select count(*), count(*) filter (where b.cree_le <= moi.cree_le), \
           coalesce(extract(epoch from min(moi.cree_le))::bigint, $2) \
         from bases b left join bases moi on moi.compte_id = $1",
    )
    .bind(connecte.compte_id)
    .bind(maintenant())
    .fetch_one(&etat.base)
    .await?;
    Ok(Json(Classement {
        total: total as u32,
        matricule: matricule as u32,
        arrivee,
        lignes: lignes
            .into_iter()
            .map(|(rang, compte_id, pseudo, points)| LigneClassement {
                rang: rang as u32,
                pseudo,
                points,
                moi: compte_id == connecte.compte_id,
            })
            .collect(),
    }))
}
