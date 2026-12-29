//! Le serveur de Fondation.
//!
//! Un seul programme sert l'API (`/api/...`) et les fichiers de l'interface (tout le reste).
//! Le serveur est l'arbitre : le navigateur affiche et demande, il ne décide jamais rien.

pub mod abandon;
pub mod admin;
pub mod alertes;
pub mod attaques;
pub mod bases;
pub mod cartes;
pub mod chantiers_etat;
pub mod classements;
pub mod colis;
pub mod colons;
pub mod comptes;
pub mod config;
pub mod contremesures;
pub mod courrier;
pub mod courses;
pub mod depannage_compte;
pub mod depannages;
pub mod depots;
pub mod effort;
pub mod entretiens;
pub mod epreuves;
pub mod erreurs;
pub mod essaims;
pub mod etat;
mod etats_lus;
pub mod etoiles;
pub mod exode;
pub mod exterminations;
pub mod fret;
pub mod front;
pub mod gestion_etat;
pub mod hordes;
pub mod infrastructures;
pub mod lignes;
pub mod limite;
pub mod loterie;
pub mod marche;
pub mod metiers;
pub mod moderation;
pub mod operations;
pub mod ordres;
pub mod peuplement;
pub mod pillages;
pub mod placements;
pub mod prets;
pub mod prologue;
pub mod raids;
pub mod rapports;
pub mod registre_etat;
pub mod reglages;
pub mod remise;
pub mod securite;
pub mod soutiens;
pub mod superviseurs;
pub mod suppression;
pub mod surveillance;
pub mod tchat;
pub mod tirs;
pub mod tournees;
pub mod toxine;
pub mod trains_etat;
pub mod veille;
pub mod vers;

use std::time::Duration;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use tower_http::services::ServeDir;
use tower_http::timeout::TimeoutLayer;
use ts_rs::TS;

use crate::erreurs::ErreurApi;
use crate::etat::Etat;

/// Le schéma de la base, intégré au programme et appliqué à chaque démarrage.
pub static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

/// Ce que l'interface a besoin de savoir avant toute connexion.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Infos {
    /// Version du serveur (empreinte du dépôt + date de construction).
    pub version: String,
    /// Version du moteur de règles côté serveur.
    pub moteur: String,
    /// `local`, `test` ou `prod`.
    pub environnement: String,
    /// Vrai si l'inscription demande un code d'invitation.
    pub invitation_requise: bool,
}

fn infos_du_serveur(etat: &Etat) -> Infos {
    Infos {
        version: config::VERSION.to_string(),
        moteur: moteur::VERSION.to_string(),
        environnement: etat.config.environnement.nom().to_string(),
        invitation_requise: etat.config.code_invitation.is_some(),
    }
}

/// La page de l'interface, pour toute adresse qui n'est pas un fichier : c'est elle qui gère ses écrans. Une image de partage
/// se donne par son adresse entière, que seul le serveur connaît (`PUBLIC_URL`).
async fn page_du_jeu(State(etat): State<Etat>) -> Response {
    match tokio::fs::read_to_string(etat.config.dossier_client.join("index.html")).await {
        Ok(page) => Html(page.replace("__ADRESSE__", &etat.config.url_publique)).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn infos(State(etat): State<Etat>) -> Json<Infos> {
    Json(infos_du_serveur(&etat))
}

/// Tout ce que l'interface demande à son ouverture, en une seule fois.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Session {
    pub infos: Infos,
    /// Le joueur connecté, ou `null` si personne ne l'est.
    pub moi: Option<comptes::Moi>,
}

/// `GET /api/session` — infos du serveur + joueur connecté (jamais d'erreur 401 ici).
async fn session(
    State(etat): State<Etat>,
    securite::IpClient(ip): securite::IpClient,
    en_tetes: HeaderMap,
) -> Result<Json<Session>, ErreurApi> {
    let connecte = comptes::chercher_connecte(&etat, &en_tetes).await?;
    // D2055 : d'où il joue ; jamais quand un administrateur joue à sa place.
    if let Some(c) = connecte.as_ref().filter(|c| c.par.is_none()) {
        surveillance::tracer(&etat, c.compte_id, &ip, comptes::navigateur(&en_tetes)).await;
    }
    let moi = connecte.map(|connecte| comptes::Moi::du(&etat, connecte));
    Ok(Json(Session {
        infos: infos_du_serveur(&etat),
        moi,
    }))
}

/// `GET /api/sante` — utilisé par Coolify pour savoir si le serveur est en état de servir.
async fn sante(State(etat): State<Etat>) -> Response {
    match sqlx::query("select 1").execute(&etat.base).await {
        Ok(_) => {
            Json(serde_json::json!({ "ok": true, "version": config::VERSION })).into_response()
        }
        Err(erreur) => {
            tracing::error!("santé : la base ne répond pas : {erreur}");
            ErreurApi::Indisponible("base_indisponible").into_response()
        }
    }
}

async fn api_inconnue() -> ErreurApi {
    ErreurApi::Introuvable
}

/// Assemble le serveur : l'API sous `/api`, l'interface partout ailleurs.
pub fn application(etat: Etat) -> Router {
    // D847 : les routes de jeu qui écrivent, refusées aux colons d'une planète perdue.
    let jeu = Router::new()
        .route("/base/recommencer", post(bases::recommencer))
        .route("/base/vitesse", post(bases::vitesse))
        .route("/raid", post(raids::raider))
        .route("/raid/risque", post(metiers::risque_route))
        .route("/tirer", post(tirs::tirer))
        .route("/cibles/{planete}", get(contremesures::cibles))
        .route("/depannages", get(depannages::appels))
        .route("/depanner", post(depannages::depanner))
        .route("/piller-train", post(pillages::piller))
        .route("/intercepter-pilleur", post(pillages::intercepter))
        .route("/lignes/abonner", post(lignes::abonner))
        .route("/tournees/carnet", post(tournees::carnet))
        .route("/escortes", get(tournees::escortes))
        .route("/placements", get(placements::lire))
        .route("/placements/placer", post(placements::placer))
        .route("/placements/reprendre", post(placements::reprendre))
        .route("/entretiens", get(entretiens::lire))
        .route("/entretiens/signer", post(entretiens::signer))
        .route("/entretiens/rompre", post(entretiens::rompre))
        .route("/exterminations/prendre", post(exterminations::prendre))
        .route("/tournees/partir", post(tournees::partir))
        .route("/saboter", post(superviseurs::saboter))
        .route("/intercepter", post(raids::intercepter))
        .route("/couvrir", post(raids::couvrir))
        .route("/soutenir", post(soutiens::soutenir))
        .route("/desinfecter", post(soutiens::desinfecter))
        .route("/demi-tour", post(raids::demi_tour))
        .route("/interet/recuperer", post(bases::recuperer_interet))
        .route("/butin/recuperer", post(bases::recuperer_butin))
        .route("/animation/haut-fait", post(bases::decerner))
        .route("/cadeau/offrir", post(bases::offrir_cadeau))
        .route("/depot/deposer", post(depots::deposer))
        .route("/depot/refuser", post(depots::refuser))
        .route("/loterie/ticket", post(loterie::jouer))
        .route("/prets/offrir", post(prets::offrir))
        .route("/prets/retirer", post(prets::retirer))
        .route("/prets/emprunter", post(prets::emprunter))
        .route("/comptoir/vendre", post(bases::vendre_comptoir))
        .route("/comptoir/acheter", post(bases::acheter_comptoir))
        .route("/comptoir/retirer", post(bases::retirer_comptoir))
        .route("/station/acheter", post(bases::acheter_station))
        .route("/colis/emballer", post(colis::emballer))
        .route("/colis/deballer", post(colis::deballer))
        .route("/courses/expedier", post(courses::expedier))
        .route("/courses/retrait", post(courses::changer_retrait))
        .route("/courses/annuler", post(courses::annuler))
        .route("/courses/prendre", post(courses::prendre))
        .route("/courses/retirer", post(courses::retirer))
        .route("/fret/envoyer", post(fret::envoyer))
        .route("/fret/annuler", post(fret::annuler))
        .route("/fret/prendre", post(fret::prendre))
        .route("/fret/retirer", post(fret::retirer))
        .route("/recyclage/ceder", post(bases::ceder_recyclage))
        .route("/tchat", get(tchat::tchat).post(tchat::parler))
        .route("/parlement/voter", post(bases::voter))
        .route_layer(middleware::from_fn_with_state(
            etat.clone(),
            essaims::refuser_si_perdue,
        ));
    let api = Router::new()
        .route("/sante", get(sante))
        .route("/infos", get(infos))
        .route("/session", get(session))
        .route("/inscription", post(comptes::inscription))
        .route("/peuplement", get(peuplement::peuplement))
        .route("/confirmation", post(comptes::confirmation))
        .route("/confirmation/renvoi", post(comptes::renvoi_confirmation))
        .route("/connexion", post(comptes::connexion))
        .route("/deconnexion", post(comptes::deconnexion))
        .route("/moi", get(comptes::moi))
        // D1714 : supprimer son compte, même quand la planète est perdue.
        .route("/compte/supprimer", post(suppression::supprimer))
        // D1436 : les réglages de confort suivent le compte.
        .route("/reglages", get(reglages::lire).post(reglages::garder))
        // D1444 : les alertes sur l'appareil, le dossier public d'un colon, signaler un message.
        .route("/alertes", get(alertes::lire).post(alertes::regler))
        .route("/alertes/cle", get(alertes::cle_publique))
        .route("/colons/{pseudo}", get(colons::dossier))
        .route("/signaler", post(colons::signaler))
        // D1352 : le prologue (fiche de sortie, planète) avant la création de la base.
        .route("/prologue", get(prologue::lire).post(prologue::signer))
        .route("/mot-de-passe/oubli", post(comptes::mot_de_passe_oublie))
        .route("/mot-de-passe/nouveau", post(comptes::nouveau_mot_de_passe))
        .route("/base", get(bases::lire))
        .route("/base/action", post(bases::agir))
        .route("/classement", get(bases::classement))
        .route("/voisins", get(bases::voisins))
        .route("/colonies/{planete}", get(raids::colonies))
        .route("/trains/{planete}", get(pillages::trains))
        .route("/pilleurs-trains", get(pillages::pilleurs))
        .route("/lignes", get(lignes::lignes))
        .route("/pillards", get(raids::pillards))
        .route("/superviseurs/{planete}", get(superviseurs::superviseurs))
        .route("/veille/{planete}", get(veille::veille))
        .route(
            "/infrastructures/{planete}",
            get(infrastructures::infrastructures),
        )
        .route("/menaces", get(raids::menaces))
        .route("/loterie", get(loterie::voir))
        .route("/prets", get(prets::lister))
        .route("/bourse/courbes", get(marche::courbes))
        .route("/comptoir", get(bases::comptoir))
        .route("/fret", get(fret::fret))
        .route("/colis", get(colis::mes_colis))
        .route("/courses", get(courses::courses))
        .route("/parlement", get(bases::parlement))
        .route("/decrets", get(bases::decrets))
        .route("/effort", get(effort::effort))
        .route("/classements", get(classements::classements))
        // D1529 : les records des épreuves de l’Ordre.
        .route("/epreuves/records", get(epreuves::lire))
        .route("/epreuves/ligue", get(etoiles::lire))
        .route("/operation", get(operations::lire))
        .route("/toxine", get(toxine::lire))
        .route("/chantiers", get(bases::chantiers))
        .route("/front", get(front::front_planete))
        .route("/capitale/usines", get(front::usines))
        .route("/capitale/registre", get(registre_etat::registre))
        .route("/rapports", get(rapports::ensemble))
        .route("/rapports/{planete}", get(rapports::rapport))
        .route("/ordres/{planete}", get(ordres::lire).post(ordres::poser))
        .route("/exode", post(exode::partir))
        // D2049 : ouverte aussi en production, aux comptes de `COMPTES_MODERATION`.
        .route("/moderation", get(moderation::lire).post(moderation::agir))
        .route("/depannage-compte", post(depannage_compte::entrer))
        .route("/depannage-compte/quitter", post(depannage_compte::quitter))
        .route("/abandonnee/attaquer", post(abandon::attaquer))
        .route("/abandonnee/emplacements", get(abandon::emplacements))
        .route("/abandonnee/reinstaller", post(abandon::reinstaller))
        .route("/chantiers-etat/{planete}", get(chantiers_etat::chantiers))
        .route("/admin", get(admin::panneau).post(admin::commander))
        .route("/etat/bastions/{rang}", post(gestion_etat::gerer_bastion))
        .route("/etat/structures/{id}", post(gestion_etat::gerer_structure))
        .route("/etat/couvees/{ruche}", post(gestion_etat::gerer_couvee))
        .merge(jeu)
        .fallback(api_inconnue)
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(middleware::from_fn_with_state(
            etat.clone(),
            depannage_compte::garder,
        ))
        .layer(middleware::from_fn_with_state(
            etat.clone(),
            securite::verifier_origine,
        ));

    // Toute adresse inconnue renvoie la page de l'interface : c'est elle qui gère ses écrans.
    let dossier = etat.config.dossier_client.clone();
    // Les fichiers sont compressés une fois pour toutes à la construction (.br, .gz) :
    // le serveur envoie la copie déjà prête, sans travail à chaque visite.
    // D2041 : la page, elle, passe par `page_du_jeu`, qui y met l'adresse du site (image d'un lien partagé).
    let interface = ServeDir::new(&dossier)
        .append_index_html_on_directories(false)
        .precompressed_br()
        .precompressed_gzip()
        .fallback(get(page_du_jeu).with_state(etat.clone()));

    Router::new()
        .nest("/api", api)
        // D1118 : les cartes rendues au K421, servies seulement si `CARTES_DOSSIER` est posé.
        .route("/cartes/manifeste.json", get(cartes::manifeste))
        .route("/cartes/{planete}/{*chemin}", get(cartes::tuile))
        .fallback_service(interface)
        .layer(middleware::from_fn_with_state(
            etat.clone(),
            securite::en_tetes,
        ))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::GATEWAY_TIMEOUT,
            Duration::from_secs(20),
        ))
        .with_state(etat)
}
