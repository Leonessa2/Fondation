//! Le vrai serveur, pour `simuler --vrai` : la même application que `fondation`, avec deux adresses en plus. `/banc/mail/{email}`
//! rend le jeton du dernier mail envoyé à cette adresse ; `/banc/tic/{s}` joue les tâches de fond de cette cadence (15, 60, 600
//! ou 3600 s, comme `main.rs`), car l'heure est celle du banc (`crates/simulateur/heure.c`), pas celle du PC.
//! Jamais dans l'image du jeu : un exemple n'est construit que sur demande.

use std::net::SocketAddr;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::Router;
use serveur::config::Config;
use serveur::courrier::Courrier;
use serveur::etat::Etat;
use sqlx::postgres::PgPoolOptions;

async fn mail(State(etat): State<Etat>, Path(email): Path<String>) -> Result<String, StatusCode> {
    let mails = etat.courrier.mails_en_memoire();
    let mail = mails
        .iter()
        .rev()
        .find(|m| m.destinataire == email)
        .ok_or(StatusCode::NOT_FOUND)?;
    let (_, fin) = mail
        .texte
        .split_once("jeton=")
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(fin.chars().take_while(char::is_ascii_hexdigit).collect())
}

async fn tic(State(etat): State<Etat>, Path(s): Path<u32>) -> String {
    let base = &etat.base;
    let mut erreurs = Vec::new();
    macro_rules! tache {
        ($nom:literal, $faire:expr) => {
            if let Err(e) = $faire.await {
                tracing::error!("{} : {e:?}", $nom);
                erreurs.push(format!("{} : {e:?}", $nom));
            }
        };
    }
    match s {
        15 => {
            tache!("tirs", serveur::tirs::avancer(base));
            tache!("attaques", serveur::attaques::avancer(base));
            tache!("marché", serveur::marche::avancer(base));
            tache!("opération", serveur::operations::horloge(base));
        }
        60 => {
            tache!("entretiens", serveur::entretiens::avancer(base));
            tache!("placements", serveur::placements::avancer(base));
            tache!("colis", serveur::courses::prevenir(base));
        }
        600 => tache!("planètes", serveur::bases::avancer_planetes(base)),
        _ => {
            tache!("comptes", serveur::comptes::menage(base));
            tache!("vers", serveur::vers::menage(base));
            tache!("dépôts", serveur::depots::menage(base));
            tache!("classements", serveur::classements::photographier(base));
        }
    }
    erreurs.join("\n")
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_env_filter("warn,sqlx=error")
        .init();
    let adresse = std::env::var("BANC_BASE").expect("BANC_BASE : l'adresse de la base jetable");
    let base = PgPoolOptions::new()
        .max_connections(10)
        .connect(&adresse)
        .await
        .expect("base");
    serveur::MIGRATIONS.run(&base).await.expect("migrations");
    // Les règles du jeu en ligne : les pillards ne sont pas toujours repérés, Tiki a ses heures.
    // `BANC_URL` : l'adresse à ouvrir dans un navigateur pour regarder les écrans.
    let ordinaire = Config::pour_tests();
    let config = Config {
        url_publique: std::env::var("BANC_URL").unwrap_or(ordinaire.url_publique),
        comptes_admin: std::env::var("BANC_ADMIN").into_iter().collect(),
        reperage_pct: None,
        tiki_toujours_ouvert: false,
        ..Config::pour_tests()
    };
    let etat = Etat::new(base, config, Courrier::Memoire(Default::default()));
    let app = Router::new()
        .route("/banc/mail/{email}", get(mail))
        .route("/banc/tic/{s}", post(tic))
        .with_state(etat.clone())
        .fallback_service(serveur::application(etat));
    let port = std::env::var("BANC_PORT").unwrap_or_else(|_| "8099".into());
    let hote = std::env::var("BANC_HOTE").unwrap_or_else(|_| "127.0.0.1".into());
    let ecoute = tokio::net::TcpListener::bind(format!("{hote}:{port}"))
        .await
        .expect("port");
    axum::serve(
        ecoute,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("serveur");
}
