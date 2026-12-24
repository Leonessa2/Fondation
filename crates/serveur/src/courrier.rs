//! Envoi des mails (confirmation d'inscription, mot de passe oublié) par l'API Brevo.
//!
//! Sans clé Brevo (PC du développeur, tests), les mails ne partent pas : ils sont gardés
//! en mémoire (tests) ou écrits dans le journal (essais locaux).

use std::sync::Mutex;
use std::time::Duration;

use serde_json::json;

use crate::config::Config;

/// Un mail prêt à partir.
#[derive(Debug, Clone)]
pub struct Mail {
    pub destinataire: String,
    pub sujet: String,
    pub texte: String,
    pub html: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ErreurCourrier {
    #[error("Brevo ne répond pas : {0}")]
    Reseau(String),
    #[error("Brevo a refusé le mail (code {0})")]
    Refuse(u16),
}

pub enum Courrier {
    /// Vrai envoi par Brevo.
    Brevo {
        client: reqwest::Client,
        cle: String,
        expediteur: String,
        expediteur_nom: String,
    },
    /// Essais locaux : le mail est écrit dans le journal du serveur.
    Journal,
    /// Tests automatiques : les mails sont gardés ici pour être relus par le test.
    Memoire(Mutex<Vec<Mail>>),
}

impl Courrier {
    pub fn depuis_config(config: &Config) -> Courrier {
        match &config.brevo_cle {
            Some(cle) => Courrier::Brevo {
                client: reqwest::Client::builder()
                    .timeout(Duration::from_secs(10))
                    .build()
                    .expect("client HTTP"),
                cle: cle.clone(),
                expediteur: config.mail_expediteur.clone(),
                expediteur_nom: config.mail_expediteur_nom.clone(),
            },
            None => Courrier::Journal,
        }
    }

    pub fn memoire() -> Courrier {
        Courrier::Memoire(Mutex::new(Vec::new()))
    }

    /// Les mails « envoyés » pendant un test.
    pub fn mails_en_memoire(&self) -> Vec<Mail> {
        match self {
            Courrier::Memoire(mails) => mails.lock().unwrap_or_else(|e| e.into_inner()).clone(),
            _ => Vec::new(),
        }
    }

    pub async fn envoyer(&self, mail: Mail) -> Result<(), ErreurCourrier> {
        match self {
            Courrier::Brevo {
                client,
                cle,
                expediteur,
                expediteur_nom,
            } => {
                let corps = json!({
                    "sender": { "name": expediteur_nom, "email": expediteur },
                    "to": [{ "email": mail.destinataire }],
                    "subject": mail.sujet,
                    "textContent": mail.texte,
                    "htmlContent": mail.html,
                });
                let reponse = client
                    .post("https://api.brevo.com/v3/smtp/email")
                    .header("api-key", cle)
                    .header("accept", "application/json")
                    .json(&corps)
                    .send()
                    .await
                    .map_err(|e| ErreurCourrier::Reseau(e.without_url().to_string()))?;
                if reponse.status().is_success() {
                    Ok(())
                } else {
                    Err(ErreurCourrier::Refuse(reponse.status().as_u16()))
                }
            }
            Courrier::Journal => {
                tracing::info!(
                    "MAIL NON ENVOYÉ (pas de clé Brevo) — sujet : {} —\n{}",
                    mail.sujet,
                    mail.texte
                );
                Ok(())
            }
            Courrier::Memoire(mails) => {
                mails.lock().unwrap_or_else(|e| e.into_inner()).push(mail);
                Ok(())
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Les textes des mails (seuls textes « joueur » écrits côté serveur).
// ---------------------------------------------------------------------------------------

fn echapper_html(texte: &str) -> String {
    texte
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Habillage commun : fond bleu nuit, bouton cyan (charte docs/INTERFACE.md).
fn gabarit(titre: &str, paragraphes: &[&str], bouton: Option<(&str, &str)>, pied: &str) -> String {
    let mut corps = String::new();
    for p in paragraphes {
        corps.push_str(&format!(
            "<p style=\"margin:0 0 14px;color:#e8f3ff;font-size:15px;line-height:1.5\">{p}</p>"
        ));
    }
    if let Some((libelle, lien)) = bouton {
        corps.push_str(&format!(
            "<p style=\"margin:22px 0\"><a href=\"{lien}\" style=\"display:inline-block;background:#43d1ff;\
             color:#03101c;text-decoration:none;font-weight:bold;padding:12px 22px;border-radius:4px;\
             letter-spacing:1px\">{libelle}</a></p>\
             <p style=\"margin:0 0 14px;color:#8fb0d3;font-size:12px;line-height:1.5\">Si le bouton ne marche pas, \
             copie cette adresse dans ton navigateur :<br><span style=\"color:#43d1ff;word-break:break-all\">{lien}</span></p>"
        ));
    }
    format!(
        "<!doctype html><html lang=\"fr\"><body style=\"margin:0;padding:24px;background:#02060e;\
         font-family:Arial,Helvetica,sans-serif\"><div style=\"max-width:520px;margin:0 auto;\
         background:#040a16;border:1px solid #1d3552;padding:28px\">\
         <p style=\"margin:0 0 4px;color:#43d1ff;font-size:12px;letter-spacing:4px\">FONDATION</p>\
         <h1 style=\"margin:0 0 18px;color:#e8f3ff;font-size:20px\">{titre}</h1>{corps}\
         <p style=\"margin:18px 0 0;color:#5c7a9c;font-size:12px;line-height:1.5\">{pied}</p></div></body></html>"
    )
}

pub fn mail_confirmation(config: &Config, destinataire: &str, pseudo: &str, jeton: &str) -> Mail {
    let lien = format!("{}/confirmer?jeton={jeton}", config.url_publique);
    let pseudo_html = echapper_html(pseudo);
    Mail {
        destinataire: destinataire.to_string(),
        sujet: "Fondation — confirme ton adresse".into(),
        texte: format!(
            "Bienvenue, {pseudo}.\n\nPour activer ton compte Fondation, ouvre ce lien (valable 48 heures) :\n{lien}\n\n\
             Si tu n'as pas demandé ce compte, ignore ce message : rien ne sera créé."
        ),
        html: gabarit(
            "Confirme ton adresse",
            &[
                &format!("Bienvenue, <strong>{pseudo_html}</strong>."),
                "Il reste une étape pour activer ton compte : confirmer que cette adresse est bien la tienne.",
            ],
            Some(("CONFIRMER MON ADRESSE", &lien)),
            "Lien valable 48 heures. Si tu n'as pas demandé ce compte, ignore ce message : rien ne sera créé.",
        ),
    }
}

pub fn mail_deja_inscrit(config: &Config, destinataire: &str) -> Mail {
    let lien = format!("{}/connexion", config.url_publique);
    Mail {
        destinataire: destinataire.to_string(),
        sujet: "Fondation — tu as déjà un compte".into(),
        texte: format!(
            "Quelqu'un (toi, sans doute) vient d'essayer de créer un compte Fondation avec cette adresse, \
             mais elle a déjà un compte.\n\nPour te connecter : {lien}\n\
             Mot de passe perdu ? Utilise « Mot de passe oublié » sur la page de connexion.\n\n\
             Si ce n'était pas toi, tu n'as rien à faire."
        ),
        html: gabarit(
            "Tu as déjà un compte",
            &[
                "Quelqu'un (toi, sans doute) vient d'essayer de créer un compte avec cette adresse, mais elle a déjà un compte.",
                "Mot de passe perdu ? Utilise « Mot de passe oublié » sur la page de connexion.",
            ],
            Some(("ME CONNECTER", &lien)),
            "Si ce n'était pas toi, tu n'as rien à faire.",
        ),
    }
}

/// D1714 : le compte vient d'être supprimé (aucun lien : il n'y a plus rien à ouvrir).
pub fn mail_compte_supprime(destinataire: &str, pseudo: &str) -> Mail {
    let pseudo_html = echapper_html(pseudo);
    Mail {
        destinataire: destinataire.to_string(),
        sujet: "Fondation — ton compte est supprimé".into(),
        texte: format!(
            "Au revoir, {pseudo}.\n\nTon compte Fondation et ta base sont supprimés, comme tu l'as demandé. \
             Cette adresse n'est plus enregistrée.\n\n\
             Si ce n'était pas toi, quelqu'un connaît ton mot de passe : change-le partout où tu l'utilises."
        ),
        html: gabarit(
            "Ton compte est supprimé",
            &[
                &format!("Au revoir, <strong>{pseudo_html}</strong>."),
                "Ton compte Fondation et ta base sont supprimés, comme tu l'as demandé. Cette adresse n'est plus enregistrée.",
            ],
            None,
            "Si ce n'était pas toi, quelqu'un connaît ton mot de passe : change-le partout où tu l'utilises.",
        ),
    }
}

pub fn mail_mot_de_passe(config: &Config, destinataire: &str, pseudo: &str, jeton: &str) -> Mail {
    let lien = format!("{}/nouveau-mot-de-passe?jeton={jeton}", config.url_publique);
    let pseudo_html = echapper_html(pseudo);
    Mail {
        destinataire: destinataire.to_string(),
        sujet: "Fondation — choisir un nouveau mot de passe".into(),
        texte: format!(
            "Bonjour {pseudo}.\n\nPour choisir un nouveau mot de passe, ouvre ce lien (valable 1 heure) :\n{lien}\n\n\
             Si tu n'as rien demandé, ignore ce message : ton mot de passe ne change pas."
        ),
        html: gabarit(
            "Nouveau mot de passe",
            &[
                &format!("Bonjour <strong>{pseudo_html}</strong>."),
                "Tu as demandé à choisir un nouveau mot de passe.",
            ],
            Some(("CHOISIR UN NOUVEAU MOT DE PASSE", &lien)),
            "Lien valable 1 heure. Si tu n'as rien demandé, ignore ce message : ton mot de passe ne change pas.",
        ),
    }
}
