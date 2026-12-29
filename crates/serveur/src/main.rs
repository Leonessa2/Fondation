//! Démarrage du serveur de Fondation.
//!
//! `fondation`        → lance le serveur.
//! `fondation sante`  → demande au serveur local s'il va bien (code de sortie 0 = oui).
//!                      Sert de contrôle de santé à Docker / Coolify : l'image ne contient
//!                      ni `curl` ni `wget`.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::ExitCode;
use std::time::Duration;

use serveur::config::{Config, VERSION};
use serveur::courrier::Courrier;
use serveur::etat::Etat;
use sqlx::postgres::PgPoolOptions;

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("sante") {
        return controle_de_sante();
    }
    // D1152 : `fondation manifeste-cartes <dossier> [sous-dossier]` écrit le manifeste à poser avec les cartes hébergées.
    if std::env::args().nth(1).as_deref() == Some("manifeste-cartes") {
        let Some(dossier) = std::env::args().nth(2) else {
            eprintln!("usage : fondation manifeste-cartes <dossier> [sous-dossier]");
            return ExitCode::FAILURE;
        };
        let sous_dossier = std::env::args().nth(3).unwrap_or_else(|| "k421".into());
        println!(
            "{}",
            serveur::cartes::manifeste_a_poser(std::path::Path::new(&dossier), &sous_dossier)
        );
        return ExitCode::SUCCESS;
    }
    let execution = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("démarrage de tokio");
    match execution.block_on(servir()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("ARRÊT : {message}");
            ExitCode::FAILURE
        }
    }
}

async fn servir() -> Result<(), String> {
    tracing_subscriber::fmt()
        // Pas de codes de couleur : le journal se lit dans Coolify, pas dans un terminal.
        .with_ansi(false)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    let config = Config::depuis_env()?;
    tracing::info!(
        "Fondation {VERSION} — environnement {} — moteur {}",
        config.environnement.nom(),
        moteur::VERSION
    );

    // Au démarrage du VPS, la base peut mettre quelques secondes de plus que le serveur :
    // on réessaie pendant une minute avant d'abandonner.
    let mut essai = 1;
    let base = loop {
        let tentative = PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(Duration::from_secs(10))
            .connect(&config.database_url)
            .await;
        match tentative {
            Ok(base) => break base,
            Err(erreur) if essai < 12 => {
                tracing::warn!("base pas encore joignable (essai {essai}/12) : {erreur}");
                essai += 1;
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
            Err(erreur) => return Err(format!("connexion à la base impossible : {erreur}")),
        }
    };
    serveur::MIGRATIONS
        .run(&base)
        .await
        .map_err(|e| format!("mise à jour du schéma de la base impossible : {e}"))?;

    let courrier = Courrier::depuis_config(&config);
    if matches!(courrier, Courrier::Journal) {
        tracing::warn!("pas de clé Brevo : les mails sont écrits dans ce journal, pas envoyés");
    }
    let adresse = config.adresse;
    let horloge_planetes_s = config.horloge_planetes_s;
    let etat = Etat::new(base.clone(), config, courrier);

    // D1194 (Q-K293) : l'horloge des planètes : front, trains d'État, couvées et hordes avancent même sans colon connecté.
    if horloge_planetes_s > 0 {
        let pool = base.clone();
        tokio::spawn(async move {
            let mut horloge = tokio::time::interval(Duration::from_secs(horloge_planetes_s));
            loop {
                horloge.tick().await;
                match serveur::bases::avancer_planetes(&pool).await {
                    Ok(faites) => tracing::debug!("horloge des planètes : {faites:?}"),
                    Err(erreur) => tracing::error!("horloge des planètes : {erreur:?}"),
                }
            }
        });
    }

    // D1827 : les attaques sur les structures de l'État se jouent à leur heure, même si personne n'ouvre le jeu.
    if horloge_planetes_s > 0 {
        let pool = base.clone();
        tokio::spawn(async move {
            let mut horloge = tokio::time::interval(Duration::from_secs(15));
            horloge.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                horloge.tick().await;
                // D1844 : les salves de missiles frappent à leur heure.
                if let Err(erreur) = serveur::tirs::avancer(&pool).await {
                    tracing::error!("salves en attente illisibles : {erreur:?}");
                }
                if let Err(erreur) = serveur::attaques::avancer(&pool).await {
                    tracing::error!("attaques en attente illisibles : {erreur:?}");
                }
                // D1850 : la cloche de la Bourse, tous les quarts d'heure.
                if let Err(erreur) = serveur::marche::avancer(&pool).await {
                    tracing::error!("marché : {erreur:?}");
                }
                // D1829 : l'opération de la semaine s'ouvre, se gagne et se clôt.
                if let Err(erreur) = serveur::operations::horloge(&pool).await {
                    tracing::error!("opération de la semaine non tenue : {erreur:?}");
                }
            }
        });
    }

    // D1861 : les contrats d'entretien, chaque minute.
    if horloge_planetes_s > 0 {
        let pool = base.clone();
        tokio::spawn(async move {
            let mut horloge = tokio::time::interval(Duration::from_secs(60));
            horloge.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                horloge.tick().await;
                if let Err(erreur) = serveur::entretiens::avancer(&pool).await {
                    tracing::error!("entretiens : {erreur:?}");
                }
                // D1865 : les placements arrivés à leur fin.
                if let Err(erreur) = serveur::placements::avancer(&pool).await {
                    tracing::error!("placements : {erreur:?}");
                }
                // D1866 : les colis arrivés en gare, dits à qui les attend.
                if let Err(erreur) = serveur::courses::prevenir(&pool).await {
                    tracing::error!("colis arrivés : {erreur:?}");
                }
            }
        });
    }

    // D1444 : les alertes sur les appareils, chaque minute, pour les seuls comptes qui les ont demandées.
    let pour_alertes = etat.clone();
    tokio::spawn(async move {
        let client = serveur::alertes::client();
        let mut horloge = tokio::time::interval(Duration::from_secs(60));
        horloge.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            horloge.tick().await;
            if let Err(erreur) = serveur::alertes::tournee(&pour_alertes, &client).await {
                tracing::error!("alertes : {erreur:?}");
            }
        }
    });

    // Ménage toutes les heures (sessions et liens expirés, comptes jamais confirmés), et la photo du
    // jour des classements.
    tokio::spawn(async move {
        let mut horloge = tokio::time::interval(Duration::from_secs(3600));
        loop {
            horloge.tick().await;
            if let Err(erreur) = serveur::comptes::menage(&base).await {
                tracing::error!("ménage : {erreur}");
            }
            // Le ménage du tchat planétaire (D806).
            if let Err(erreur) = serveur::tchat::menage(&base).await {
                tracing::error!("ménage du tchat : {erreur}");
            }
            // Les signalements de plus de 90 jours, les alertes de plus de deux jours (D1444).
            if let Err(erreur) = serveur::colons::menage(&base).await {
                tracing::error!("ménage des signalements : {erreur}");
            }
            if let Err(erreur) = serveur::alertes::menage(&base).await {
                tracing::error!("ménage des alertes : {erreur}");
            }
            // D2055 : traces, échanges et accès de plus de trente jours.
            if let Err(erreur) = serveur::surveillance::menage(&base).await {
                tracing::error!("ménage de la surveillance : {erreur}");
            }
            // Les vers surgis il y a plus de deux jours (D828).
            if let Err(erreur) = serveur::vers::menage(&base).await {
                tracing::error!("ménage des vers : {erreur}");
            }
            // D1747 : les dépôts restés sans réponse rentrent chez leur donneur.
            if let Err(erreur) = serveur::depots::menage(&base).await {
                tracing::error!("dépôts sans réponse : {erreur:?}");
            }
            // La photo du jour des classements de la Capitale (D803).
            if let Err(erreur) = serveur::classements::photographier(&base).await {
                tracing::error!("photo des classements : {erreur:?}");
            }
            // D2053 : une nouvelle saison, toutes les quatre semaines.
            if let Err(erreur) = serveur::classements::ouvrir_la_saison(&base).await {
                tracing::error!("saison des classements : {erreur:?}");
            }
        }
    });

    let ecoute = tokio::net::TcpListener::bind(adresse)
        .await
        .map_err(|e| format!("impossible d'écouter sur {adresse} : {e}"))?;
    tracing::info!("à l'écoute sur {adresse}");
    axum::serve(
        ecoute,
        serveur::application(etat).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(signal_d_arret())
    .await
    .map_err(|e| format!("le serveur s'est arrêté sur une erreur : {e}"))
}

/// Attend la demande d'arrêt (Ctrl+C, ou SIGTERM envoyé par Docker) pour finir proprement
/// les demandes en cours.
async fn signal_d_arret() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terme = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terme = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terme => {},
    }
    tracing::info!("arrêt demandé : fin des demandes en cours");
}

/// `fondation sante` : appelle `GET /api/sante` sur le serveur local.
fn controle_de_sante() -> ExitCode {
    let port = std::env::var("ADRESSE_ECOUTE")
        .ok()
        .and_then(|a| a.trim().parse::<SocketAddr>().ok())
        .map(|a| a.port())
        .unwrap_or(8080);
    let adresse = SocketAddr::from(([127, 0, 0, 1], port));
    let reponse = (|| -> std::io::Result<String> {
        let delai = Duration::from_secs(3);
        let mut flux = TcpStream::connect_timeout(&adresse, delai)?;
        flux.set_read_timeout(Some(delai))?;
        flux.set_write_timeout(Some(delai))?;
        flux.write_all(b"GET /api/sante HTTP/1.0\r\nHost: localhost\r\n\r\n")?;
        let mut debut = [0u8; 32];
        let lus = flux.read(&mut debut)?;
        Ok(String::from_utf8_lossy(&debut[..lus]).into_owned())
    })();
    match reponse {
        Ok(ligne) if ligne.starts_with("HTTP/1.0 200") || ligne.starts_with("HTTP/1.1 200") => {
            ExitCode::SUCCESS
        }
        Ok(ligne) => {
            eprintln!(
                "santé : réponse inattendue : {}",
                ligne.lines().next().unwrap_or("")
            );
            ExitCode::FAILURE
        }
        Err(erreur) => {
            eprintln!("santé : {erreur}");
            ExitCode::FAILURE
        }
    }
}
