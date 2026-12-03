//! Les erreurs renvoyées par l'API.
//!
//! Le serveur renvoie un **code** court (`{"erreur": "pseudo_pris"}`) ; la phrase affichée
//! au joueur vit dans l'interface (`client/src/textes/fr.json`).

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum ErreurApi {
    /// La demande est mal formée ou une valeur est refusée (400).
    #[error("demande invalide : {0}")]
    Invalide(&'static str),
    /// Il faut être connecté (401).
    #[error("non connecté : {0}")]
    NonConnecte(&'static str),
    /// Interdit dans cette situation (403).
    #[error("refusé : {0}")]
    Refuse(&'static str),
    /// La ressource existe déjà (409).
    #[error("conflit : {0}")]
    Conflit(&'static str),
    /// Trop de demandes depuis cette adresse ou pour ce compte (429).
    #[error("trop de demandes")]
    TropDeDemandes,
    /// Un service extérieur ne répond pas (503).
    #[error("service indisponible : {0}")]
    Indisponible(&'static str),
    /// Une règle du jeu refuse l'action (422) ; le code vient du moteur (`moteur::actions::Refus`).
    #[error("action refusée : {0}")]
    Regle(String),
    /// Rien à cette adresse (404).
    #[error("introuvable")]
    Introuvable,
    /// Panne côté serveur ; le détail est dans le journal, jamais envoyé au joueur (500).
    #[error("erreur interne")]
    Interne,
}

impl ErreurApi {
    fn statut_et_code(&self) -> (StatusCode, &'static str) {
        match self {
            ErreurApi::Invalide(code) => (StatusCode::BAD_REQUEST, code),
            ErreurApi::NonConnecte(code) => (StatusCode::UNAUTHORIZED, code),
            ErreurApi::Refuse(code) => (StatusCode::FORBIDDEN, code),
            ErreurApi::Conflit(code) => (StatusCode::CONFLICT, code),
            ErreurApi::TropDeDemandes => (StatusCode::TOO_MANY_REQUESTS, "trop_de_demandes"),
            ErreurApi::Indisponible(code) => (StatusCode::SERVICE_UNAVAILABLE, code),
            ErreurApi::Regle(_) => (StatusCode::UNPROCESSABLE_ENTITY, "action_refusee"),
            ErreurApi::Introuvable => (StatusCode::NOT_FOUND, "introuvable"),
            ErreurApi::Interne => (StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne"),
        }
    }
}

impl IntoResponse for ErreurApi {
    fn into_response(self) -> Response {
        if let ErreurApi::Regle(code) = &self {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "erreur": code })),
            )
                .into_response();
        }
        let (statut, code) = self.statut_et_code();
        (statut, Json(json!({ "erreur": code }))).into_response()
    }
}

impl From<sqlx::Error> for ErreurApi {
    fn from(erreur: sqlx::Error) -> Self {
        tracing::error!("base de données : {erreur}");
        ErreurApi::Interne
    }
}

pub type Resultat<T> = Result<T, ErreurApi>;
