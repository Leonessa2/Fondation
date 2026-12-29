//! Comptes des joueurs : inscription, confirmation par mail, connexion, déconnexion,
//! mot de passe oublié.
//!
//! Principes :
//! - le mot de passe n'est jamais stocké : seulement son empreinte argon2 ;
//! - les jetons (session, liens de mail) sont tirés au hasard (256 bits) et seule leur
//!   empreinte SHA-256 est en base ;
//! - les réponses ne disent jamais si une adresse email a déjà un compte.

use std::sync::OnceLock;
use std::time::Duration;

use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::Argon2;
use axum::extract::{FromRequestParts, State};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use ts_rs::TS;
use uuid::Uuid;

use crate::courrier::{mail_confirmation, mail_deja_inscrit, mail_mot_de_passe, Mail};
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::securite::IpClient;

/// Durée d'une session : 30 jours.
const DUREE_SESSION_S: i64 = 30 * 24 * 3600;
/// Le lien de confirmation vaut 48 heures.
const DUREE_CONFIRMATION_S: i64 = 48 * 3600;
/// Le lien « nouveau mot de passe » vaut 1 heure.
const DUREE_MOT_DE_PASSE_S: i64 = 3600;

const MDP_MIN: usize = 10;
pub(crate) const MDP_MAX: usize = 200;

// ---------------------------------------------------------------------------------------
// Ce qui voyage entre l'interface et le serveur (types TypeScript générés par ts-rs).
// ---------------------------------------------------------------------------------------

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeInscription {
    pub email: String,
    pub pseudo: String,
    pub mot_de_passe: String,
    #[ts(optional)]
    pub code_invitation: Option<String>,
    /// La planète où s'installer (D684) : teide, aliare ou celean ; absente, la moins peuplée.
    #[ts(optional)]
    pub planete: Option<String>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeConnexion {
    pub email: String,
    pub mot_de_passe: String,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeJeton {
    pub jeton: String,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeEmail {
    pub email: String,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeNouveauMotDePasse {
    pub jeton: String,
    pub mot_de_passe: String,
}

/// Le joueur connecté, tel que l'interface le voit.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Moi {
    pub pseudo: String,
    pub email: String,
    /// Le compte de Preda (`COMPTES_ADMIN`, hors production) : il voit les outils de suivi réservés (camp de marché
    /// noir, couvées).
    pub admin: bool,
    /// D1405 : les planètes dont il mène le Gouvernement (`COMPTES_GOUVERNEMENT`) : il en voit la page.
    pub gouvernement: Vec<String>,
    /// D2049 : il modère (`COMPTES_MODERATION`) : il en voit la page.
    pub moderation: bool,
    /// D2056 : le pseudo de qui joue à sa place, pour le débloquer.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depanne_par: Option<String>,
}

impl Moi {
    pub(crate) fn de(etat: &Etat, pseudo: String, email: String) -> Self {
        let admin = etat.config.comptes_admin.contains(&email.to_lowercase());
        let gouvernement = etat.config.planetes_gouvernees(&email);
        let moderation = etat.config.modere(&email);
        Self {
            pseudo,
            email,
            admin,
            gouvernement,
            moderation,
            depanne_par: None,
        }
    }

    /// D2056 : à qui dépanne, l'adresse du joueur ne se montre pas.
    pub(crate) fn du(etat: &Etat, connecte: Connecte) -> Self {
        match connecte.par {
            None => Self::de(etat, connecte.pseudo, connecte.email),
            Some((_, par)) => Self {
                depanne_par: Some(par),
                ..Self::de(etat, connecte.pseudo, String::new())
            },
        }
    }
}

/// Réponse d'une action réussie qui n'a rien d'autre à dire.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Fait {
    pub ok: bool,
}

pub(crate) const FAIT: Fait = Fait { ok: true };

// ---------------------------------------------------------------------------------------
// Vérifications de forme.
// ---------------------------------------------------------------------------------------

fn normaliser_email(brut: &str) -> Resultat<String> {
    let email = brut.trim().to_lowercase();
    let valide = email.len() <= 254
        && !email.chars().any(|c| c.is_whitespace() || c.is_control())
        && matches!(email.split_once('@'), Some((nom, domaine))
            if !nom.is_empty() && !domaine.contains('@') && domaine.contains('.')
                && !domaine.starts_with('.') && !domaine.ends_with('.'));
    if valide {
        Ok(email)
    } else {
        Err(ErreurApi::Invalide("email_invalide"))
    }
}

pub(crate) fn verifier_pseudo(brut: &str) -> Resultat<String> {
    let pseudo = brut.trim().to_string();
    let longueur = pseudo.chars().count();
    let valide = (3..=20).contains(&longueur)
        && pseudo
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-');
    if valide {
        Ok(pseudo)
    } else {
        Err(ErreurApi::Invalide("pseudo_invalide"))
    }
}

fn verifier_mot_de_passe(mdp: &str) -> Resultat<()> {
    if mdp.chars().count() < MDP_MIN {
        Err(ErreurApi::Invalide("mot_de_passe_trop_court"))
    } else if mdp.len() > MDP_MAX {
        Err(ErreurApi::Invalide("mot_de_passe_trop_long"))
    } else {
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------
// Mots de passe (argon2) et jetons.
// ---------------------------------------------------------------------------------------

async fn hacher_mot_de_passe(etat: &Etat, mdp: String) -> Resultat<String> {
    let _place = etat
        .guichet_mots_de_passe
        .acquire()
        .await
        .map_err(|_| ErreurApi::Interne)?;
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(mdp.as_bytes())
            .map(|h| h.to_string())
    })
    .await
    .map_err(|_| ErreurApi::Interne)?
    .map_err(|e| {
        tracing::error!("argon2 : {e}");
        ErreurApi::Interne
    })
}

pub(crate) async fn verifier_empreinte(
    etat: &Etat,
    mdp: String,
    empreinte: String,
) -> Resultat<bool> {
    let _place = etat
        .guichet_mots_de_passe
        .acquire()
        .await
        .map_err(|_| ErreurApi::Interne)?;
    tokio::task::spawn_blocking(move || match PasswordHash::new(&empreinte) {
        Ok(h) => Argon2::default()
            .verify_password(mdp.as_bytes(), &h)
            .is_ok(),
        Err(_) => false,
    })
    .await
    .map_err(|_| ErreurApi::Interne)
}

/// Empreinte bidon, vérifiée quand l'email n'existe pas : la réponse met le même temps
/// qu'un vrai refus, on ne peut donc pas deviner quelles adresses ont un compte.
fn empreinte_bidon() -> &'static str {
    static EMPREINTE: OnceLock<String> = OnceLock::new();
    EMPREINTE.get_or_init(|| {
        Argon2::default()
            .hash_password(b"aucun-compte-ne-porte-ce-mot-de-passe")
            .map(|h| h.to_string())
            .unwrap_or_default()
    })
}

fn en_hexa(octets: &[u8]) -> String {
    octets.iter().map(|o| format!("{o:02x}")).collect()
}

fn empreinte_jeton(jeton: &str) -> Vec<u8> {
    Sha256::digest(jeton.as_bytes()).to_vec()
}

/// Tire un jeton au hasard : renvoie (le jeton en clair pour le joueur, son empreinte pour la base).
pub(crate) fn nouveau_jeton() -> Resultat<(String, Vec<u8>)> {
    let mut octets = [0u8; 32];
    getrandom::fill(&mut octets).map_err(|e| {
        tracing::error!("générateur aléatoire : {e}");
        ErreurApi::Interne
    })?;
    let jeton = en_hexa(&octets);
    let empreinte = empreinte_jeton(&jeton);
    Ok((jeton, empreinte))
}

async fn creer_jeton_email(
    base: &PgPool,
    compte_id: Uuid,
    usage: &'static str,
    duree_s: i64,
) -> Resultat<String> {
    let (jeton, empreinte) = nouveau_jeton()?;
    sqlx::query(
        "insert into jetons_email (jeton_hash, compte_id, usage, expire_le) \
         values ($1, $2, $3, now() + make_interval(secs => $4))",
    )
    .bind(empreinte)
    .bind(compte_id)
    .bind(usage)
    .bind(duree_s as f64)
    .execute(base)
    .await?;
    Ok(jeton)
}

// ---------------------------------------------------------------------------------------
// Sessions et cookie.
// ---------------------------------------------------------------------------------------

fn nom_cookie(etat: &Etat) -> &'static str {
    // Le préfixe « __Host- » interdit au navigateur d'accepter ce cookie hors https.
    if etat.config.securise() {
        "__Host-fondation"
    } else {
        "fondation"
    }
}

/// D2056 : l'accès de dépannage a son propre cookie, à côté de la session.
fn nom_depannage(etat: &Etat) -> &'static str {
    if etat.config.securise() {
        "__Host-fondation-depannage"
    } else {
        "fondation-depannage"
    }
}

pub(crate) fn a_un_depannage(etat: &Etat, en_tetes: &HeaderMap) -> bool {
    lire_cookie(en_tetes, nom_depannage(etat)).is_some()
}

pub(crate) fn cookie_depannage(etat: &Etat, jeton: &str, duree_s: i64) -> HeaderValue {
    cookie(etat, nom_depannage(etat), jeton, duree_s)
}

pub(crate) fn cookie_session(etat: &Etat, jeton: &str, duree_s: i64) -> HeaderValue {
    cookie(etat, nom_cookie(etat), jeton, duree_s)
}

fn cookie(etat: &Etat, nom: &str, jeton: &str, duree_s: i64) -> HeaderValue {
    let securise = if etat.config.securise() {
        "; Secure"
    } else {
        ""
    };
    let texte =
        format!("{nom}={jeton}; Path=/; HttpOnly; SameSite=Lax; Max-Age={duree_s}{securise}");
    HeaderValue::from_str(&texte).expect("cookie valide")
}

fn lire_cookie(en_tetes: &HeaderMap, nom: &str) -> Option<String> {
    en_tetes
        .get_all(COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|morceau| morceau.trim().split_once('='))
        .find(|(n, _)| *n == nom)
        .map(|(_, valeur)| valeur.to_string())
        .filter(|v| v.len() == 64 && v.chars().all(|c| c.is_ascii_hexdigit()))
}

async fn ouvrir_session(etat: &Etat, compte_id: Uuid) -> Resultat<HeaderValue> {
    let (jeton, empreinte) = nouveau_jeton()?;
    // D2049 : un compte suspendu n'ouvre pas de session.
    let ouverte = sqlx::query(
        "insert into sessions (jeton_hash, compte_id, expire_le) \
         select $1, id, now() + make_interval(secs => $3) from comptes \
         where id = $2 and coalesce(suspendu_jusqu_a, now()) <= now()",
    )
    .bind(empreinte)
    .bind(compte_id)
    .bind(DUREE_SESSION_S as f64)
    .execute(&etat.base)
    .await?;
    if ouverte.rows_affected() == 0 {
        return Err(ErreurApi::Refuse("compte_suspendu"));
    }
    Ok(cookie_session(etat, &jeton, DUREE_SESSION_S))
}

/// Un joueur connecté. Mettre `Connecte` dans les paramètres d'un guichet suffit à exiger
/// la connexion : sans session valide, la réponse est 401.
pub struct Connecte {
    pub compte_id: Uuid,
    pub pseudo: String,
    pub email: String,
    /// D2056 : qui joue à sa place (compte et pseudo), pour le débloquer.
    pub par: Option<(Uuid, String)>,
}

impl FromRequestParts<Etat> for Connecte {
    type Rejection = ErreurApi;

    async fn from_request_parts(parts: &mut Parts, etat: &Etat) -> Result<Self, Self::Rejection> {
        chercher_connecte(etat, &parts.headers)
            .await?
            .ok_or(ErreurApi::NonConnecte("non_connecte"))
    }
}

/// L'empreinte de la session de la demande (D1444 : un appareil abonné aux alertes suit sa session).
pub(crate) fn empreinte_session(etat: &Etat, en_tetes: &HeaderMap) -> Option<Vec<u8>> {
    lire_cookie(en_tetes, nom_cookie(etat)).map(|jeton| empreinte_jeton(&jeton))
}

/// Le joueur connecté d'après le cookie de la demande, ou `None` si personne n'est connecté.
pub async fn chercher_connecte(etat: &Etat, en_tetes: &HeaderMap) -> Resultat<Option<Connecte>> {
    let Some(jeton) = lire_cookie(en_tetes, nom_cookie(etat)) else {
        return Ok(None);
    };
    let ligne: Option<(Uuid, String, String)> = sqlx::query_as(
        "select c.id, c.pseudo, c.email from sessions s join comptes c on c.id = s.compte_id \
         where s.jeton_hash = $1 and s.expire_le > now()",
    )
    .bind(empreinte_jeton(&jeton))
    .fetch_optional(&etat.base)
    .await?;
    let Some((compte_id, pseudo, email)) = ligne else {
        return Ok(None);
    };
    if let Some(jeton) = lire_cookie(en_tetes, nom_depannage(etat)) {
        if etat.config.depanne(&email) {
            let joueur: Option<(Uuid, String, String)> = sqlx::query_as(
                "select c.id, c.pseudo, c.email from acces_depannage a join comptes c on c.id = a.compte_id \
                 where a.jeton_hash = $1 and a.par = $2 and a.expire_le > now()",
            )
            .bind(empreinte_jeton(&jeton))
            .bind(compte_id)
            .fetch_optional(&etat.base)
            .await?;
            if let Some((joueur, son_pseudo, son_email)) = joueur {
                return Ok(Some(Connecte {
                    compte_id: joueur,
                    pseudo: son_pseudo,
                    email: son_email,
                    par: Some((compte_id, pseudo)),
                }));
            }
        }
    }
    Ok(Some(Connecte {
        compte_id,
        pseudo,
        email,
        par: None,
    }))
}

// ---------------------------------------------------------------------------------------
// Limites d'abus et envoi des mails.
// ---------------------------------------------------------------------------------------

pub(crate) fn limiter(etat: &Etat, cle: String, maximum: u32, fenetre: Duration) -> Resultat<()> {
    if etat.limites.autoriser(&cle, maximum, fenetre) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

pub(crate) const MINUTE: Duration = Duration::from_secs(60);
pub(crate) const HEURE: Duration = Duration::from_secs(3600);

pub(crate) async fn envoyer(etat: &Etat, mail: Mail) -> Resultat<()> {
    etat.courrier.envoyer(mail).await.map_err(|e| {
        tracing::error!("envoi de mail : {e}");
        ErreurApi::Indisponible("mail_indisponible")
    })
}

fn code_invitation_correct(attendu: &str, recu: Option<&str>) -> bool {
    // Comparaison à temps constant sur les empreintes.
    let a = Sha256::digest(attendu.trim().as_bytes());
    let b = Sha256::digest(recu.unwrap_or("").trim().as_bytes());
    a.iter()
        .zip(b.iter())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}

// ---------------------------------------------------------------------------------------
// Les guichets.
// ---------------------------------------------------------------------------------------

/// `POST /api/inscription` — crée le compte (non confirmé) et envoie le mail de confirmation.
pub async fn inscription(
    State(etat): State<Etat>,
    IpClient(ip): IpClient,
    Json(demande): Json<DemandeInscription>,
) -> Resultat<Json<Fait>> {
    limiter(&etat, format!("inscription:ip:{ip}"), 10, HEURE)?;
    let email = normaliser_email(&demande.email)?;
    let pseudo = verifier_pseudo(&demande.pseudo)?;
    verifier_mot_de_passe(&demande.mot_de_passe)?;
    let planete = demande.planete.filter(|p| !p.is_empty());
    if planete
        .as_deref()
        .is_some_and(|p| !moteur::donnees::PLANETES_OUVERTES.contains(&p))
    {
        return Err(ErreurApi::Invalide("planete"));
    }
    // D1141 : une planète pleine n'accueille plus ; toutes pleines, le serveur est complet.
    let accueillantes = crate::peuplement::accueillantes(&etat.base).await?;
    if accueillantes.is_empty() {
        return Err(ErreurApi::Refuse("serveur_complet"));
    }
    if planete
        .as_deref()
        .is_some_and(|p| !accueillantes.iter().any(|a| a == p))
    {
        return Err(ErreurApi::Refuse("planete_pleine"));
    }
    if let Some(attendu) = &etat.config.code_invitation {
        if !code_invitation_correct(attendu, demande.code_invitation.as_deref()) {
            return Err(ErreurApi::Refuse("code_invitation_incorrect"));
        }
    }
    limiter(&etat, format!("inscription:email:{email}"), 3, HEURE)?;
    // Calculée dans tous les cas : la réponse met le même temps que l'adresse soit connue ou non.
    let empreinte = hacher_mot_de_passe(&etat, demande.mot_de_passe.clone()).await?;

    let existant: Option<(Uuid, String, bool)> = sqlx::query_as(
        "select id, pseudo, email_confirme_le is not null from comptes where email = $1",
    )
    .bind(&email)
    .fetch_optional(&etat.base)
    .await?;
    if let Some((compte_id, pseudo_existant, confirme)) = existant {
        // L'adresse a déjà un compte : on répond comme pour une inscription normale,
        // et c'est le mail qui explique la situation à son propriétaire.
        let mail = if confirme {
            mail_deja_inscrit(&etat.config, &email)
        } else {
            let jeton =
                creer_jeton_email(&etat.base, compte_id, "confirmation", DUREE_CONFIRMATION_S)
                    .await?;
            mail_confirmation(&etat.config, &email, &pseudo_existant, &jeton)
        };
        envoyer(&etat, mail).await?;
        return Ok(Json(FAIT));
    }

    let cree: Result<(Uuid,), sqlx::Error> = sqlx::query_as(
        "insert into comptes (email, pseudo, mdp_hash, planete) values ($1, $2, $3, $4) returning id",
    )
    .bind(&email)
    .bind(&pseudo)
    .bind(&empreinte)
    .bind(&planete)
    .fetch_one(&etat.base)
    .await;
    let compte_id = match cree {
        Ok((id,)) => id,
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => match e.constraint() {
            Some("comptes_pseudo_unique") => {
                corriger_adresse(&etat, &pseudo, demande.mot_de_passe, &email)
                    .await?
                    .ok_or(ErreurApi::Conflit("pseudo_pris"))?
            }
            // Deux inscriptions simultanées avec la même adresse : la première a gagné.
            _ => return Err(ErreurApi::Conflit("reessayer")),
        },
        Err(e) => return Err(e.into()),
    };
    let jeton =
        creer_jeton_email(&etat.base, compte_id, "confirmation", DUREE_CONFIRMATION_S).await?;
    envoyer(
        &etat,
        mail_confirmation(&etat.config, &email, &pseudo, &jeton),
    )
    .await?;
    Ok(Json(FAIT))
}

/// D1459 : une adresse mal tapée à l'inscription. Le même pseudo et le même mot de passe, sur un compte jamais confirmé :
/// il change d'adresse, et les liens partis vers l'ancienne ne valent plus rien. Rien d'autre ne libère un pseudo pris.
async fn corriger_adresse(
    etat: &Etat,
    pseudo: &str,
    mot_de_passe: String,
    email: &str,
) -> Resultat<Option<Uuid>> {
    let attente: Option<(Uuid, String)> = sqlx::query_as(
        "select id, mdp_hash from comptes where lower(pseudo) = lower($1) and email_confirme_le is null",
    )
    .bind(pseudo)
    .fetch_optional(&etat.base)
    .await?;
    let Some((compte_id, empreinte)) = attente else {
        return Ok(None);
    };
    if !verifier_empreinte(etat, mot_de_passe, empreinte).await? {
        return Ok(None);
    }
    let mut transaction = etat.base.begin().await?;
    let change =
        sqlx::query("update comptes set email = $2 where id = $1 and email_confirme_le is null")
            .bind(compte_id)
            .bind(email)
            .execute(&mut *transaction)
            .await?;
    if change.rows_affected() == 0 {
        return Ok(None);
    }
    sqlx::query("delete from jetons_email where compte_id = $1 and utilise_le is null")
        .bind(compte_id)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Some(compte_id))
}

/// `POST /api/confirmation` — valide le lien reçu par mail et connecte le joueur.
pub async fn confirmation(
    State(etat): State<Etat>,
    IpClient(ip): IpClient,
    Json(demande): Json<DemandeJeton>,
) -> Resultat<Response> {
    limiter(&etat, format!("jeton:ip:{ip}"), 30, 10 * MINUTE)?;
    let mut transaction = etat.base.begin().await?;
    let jeton: Option<(Uuid,)> = sqlx::query_as(
        "update jetons_email set utilise_le = now() \
         where jeton_hash = $1 and usage = 'confirmation' and utilise_le is null and expire_le > now() \
         returning compte_id",
    )
    .bind(empreinte_jeton(demande.jeton.trim()))
    .fetch_optional(&mut *transaction)
    .await?;
    let (compte_id,) = jeton.ok_or(ErreurApi::Invalide("lien_invalide"))?;
    let (pseudo, email): (String, String) = sqlx::query_as(
        "update comptes set email_confirme_le = coalesce(email_confirme_le, now()) \
         where id = $1 returning pseudo, email",
    )
    .bind(compte_id)
    .fetch_one(&mut *transaction)
    .await?;
    transaction.commit().await?;

    let cookie = ouvrir_session(&etat, compte_id).await?;
    Ok(([(SET_COOKIE, cookie)], Json(Moi::de(&etat, pseudo, email))).into_response())
}

/// `POST /api/confirmation/renvoi` — renvoie le mail de confirmation.
pub async fn renvoi_confirmation(
    State(etat): State<Etat>,
    IpClient(ip): IpClient,
    Json(demande): Json<DemandeEmail>,
) -> Resultat<Json<Fait>> {
    limiter(&etat, format!("renvoi:ip:{ip}"), 10, HEURE)?;
    let email = normaliser_email(&demande.email)?;
    limiter(&etat, format!("renvoi:email:{email}"), 3, HEURE)?;
    let compte: Option<(Uuid, String)> = sqlx::query_as(
        "select id, pseudo from comptes where email = $1 and email_confirme_le is null",
    )
    .bind(&email)
    .fetch_optional(&etat.base)
    .await?;
    if let Some((compte_id, pseudo)) = compte {
        let jeton =
            creer_jeton_email(&etat.base, compte_id, "confirmation", DUREE_CONFIRMATION_S).await?;
        envoyer(
            &etat,
            mail_confirmation(&etat.config, &email, &pseudo, &jeton),
        )
        .await?;
    }
    Ok(Json(FAIT))
}

/// Comment le navigateur se présente (D2055).
pub(crate) fn navigateur(en_tetes: &HeaderMap) -> &str {
    en_tetes
        .get(axum::http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
}

/// `POST /api/connexion`
pub async fn connexion(
    State(etat): State<Etat>,
    IpClient(ip): IpClient,
    en_tetes: HeaderMap,
    Json(demande): Json<DemandeConnexion>,
) -> Resultat<Response> {
    limiter(&etat, format!("connexion:ip:{ip}"), 30, 10 * MINUTE)?;
    let refus = ErreurApi::NonConnecte("identifiants_incorrects");
    let Ok(email) = normaliser_email(&demande.email) else {
        return Err(refus);
    };
    if demande.mot_de_passe.len() > MDP_MAX {
        return Err(refus);
    }
    // Par visiteur : huit erreurs de quelqu'un d'autre ne ferment pas la porte au vrai joueur. La limite large, tous
    // visiteurs réunis, arrête une recherche du mot de passe menée depuis beaucoup d'adresses.
    limiter(
        &etat,
        format!("connexion:email:{email}:{ip}"),
        8,
        15 * MINUTE,
    )?;
    limiter(&etat, format!("connexion:email:{email}"), 300, HEURE)?;

    let compte: Option<(Uuid, String, String, bool)> = sqlx::query_as(
        "select id, pseudo, mdp_hash, email_confirme_le is not null from comptes where email = $1",
    )
    .bind(&email)
    .fetch_optional(&etat.base)
    .await?;
    let Some((compte_id, pseudo, empreinte, confirme)) = compte else {
        verifier_empreinte(&etat, demande.mot_de_passe, empreinte_bidon().to_string()).await?;
        return Err(refus);
    };
    if !verifier_empreinte(&etat, demande.mot_de_passe, empreinte).await? {
        return Err(refus);
    }
    if !confirme {
        // Le mot de passe est bon : on peut dire sans risque que l'adresse reste à confirmer.
        return Err(ErreurApi::Refuse("email_non_confirme"));
    }
    let cookie = ouvrir_session(&etat, compte_id).await?;
    crate::surveillance::tracer(&etat, compte_id, &ip, navigateur(&en_tetes)).await;
    Ok(([(SET_COOKIE, cookie)], Json(Moi::de(&etat, pseudo, email))).into_response())
}

/// `POST /api/deconnexion` — ferme la session en cours (sans erreur si elle n'existe plus).
pub async fn deconnexion(State(etat): State<Etat>, en_tetes: HeaderMap) -> Resultat<Response> {
    if let Some(jeton) = lire_cookie(&en_tetes, nom_cookie(&etat)) {
        sqlx::query("delete from sessions where jeton_hash = $1")
            .bind(empreinte_jeton(&jeton))
            .execute(&etat.base)
            .await?;
    }
    let cookie = cookie_session(&etat, "", 0);
    Ok(([(SET_COOKIE, cookie)], Json(FAIT)).into_response())
}

/// `GET /api/moi` — qui suis-je ? (401 si personne n'est connecté)
pub async fn moi(State(etat): State<Etat>, connecte: Connecte) -> Json<Moi> {
    Json(Moi::du(&etat, connecte))
}

/// `POST /api/mot-de-passe/oubli` — envoie le lien pour choisir un nouveau mot de passe.
pub async fn mot_de_passe_oublie(
    State(etat): State<Etat>,
    IpClient(ip): IpClient,
    Json(demande): Json<DemandeEmail>,
) -> Resultat<Json<Fait>> {
    limiter(&etat, format!("oubli:ip:{ip}"), 10, HEURE)?;
    let email = normaliser_email(&demande.email)?;
    limiter(&etat, format!("oubli:email:{email}"), 3, HEURE)?;
    let compte: Option<(Uuid, String)> =
        sqlx::query_as("select id, pseudo from comptes where email = $1")
            .bind(&email)
            .fetch_optional(&etat.base)
            .await?;
    if let Some((compte_id, pseudo)) = compte {
        let jeton =
            creer_jeton_email(&etat.base, compte_id, "mot_de_passe", DUREE_MOT_DE_PASSE_S).await?;
        envoyer(
            &etat,
            mail_mot_de_passe(&etat.config, &email, &pseudo, &jeton),
        )
        .await?;
    }
    Ok(Json(FAIT))
}

/// `POST /api/mot-de-passe/nouveau` — enregistre le nouveau mot de passe (lien reçu par mail).
pub async fn nouveau_mot_de_passe(
    State(etat): State<Etat>,
    IpClient(ip): IpClient,
    Json(demande): Json<DemandeNouveauMotDePasse>,
) -> Resultat<Json<Fait>> {
    limiter(&etat, format!("jeton:ip:{ip}"), 30, 10 * MINUTE)?;
    verifier_mot_de_passe(&demande.mot_de_passe)?;
    let empreinte_lien = empreinte_jeton(demande.jeton.trim());
    // On vérifie le lien avant le calcul coûteux, on ne le consomme qu'après.
    let valide: Option<(Uuid,)> = sqlx::query_as(
        "select compte_id from jetons_email \
         where jeton_hash = $1 and usage = 'mot_de_passe' and utilise_le is null and expire_le > now()",
    )
    .bind(&empreinte_lien)
    .fetch_optional(&etat.base)
    .await?;
    if valide.is_none() {
        return Err(ErreurApi::Invalide("lien_invalide"));
    }
    let empreinte = hacher_mot_de_passe(&etat, demande.mot_de_passe).await?;

    let mut transaction = etat.base.begin().await?;
    let jeton: Option<(Uuid,)> = sqlx::query_as(
        "update jetons_email set utilise_le = now() \
         where jeton_hash = $1 and usage = 'mot_de_passe' and utilise_le is null and expire_le > now() \
         returning compte_id",
    )
    .bind(&empreinte_lien)
    .fetch_optional(&mut *transaction)
    .await?;
    let (compte_id,) = jeton.ok_or(ErreurApi::Invalide("lien_invalide"))?;
    // Recevoir ce lien prouve que l'adresse est bien celle du joueur : elle est confirmée au passage.
    sqlx::query(
        "update comptes set mdp_hash = $2, email_confirme_le = coalesce(email_confirme_le, now()) \
         where id = $1",
    )
    .bind(compte_id)
    .bind(&empreinte)
    .execute(&mut *transaction)
    .await?;
    // Toutes les sessions ouvertes sont fermées : un intrus éventuel est mis dehors.
    sqlx::query("delete from sessions where compte_id = $1")
        .bind(compte_id)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Json(FAIT))
}

/// Ménage périodique : sessions et liens expirés, comptes jamais confirmés après 7 jours
/// (leur pseudo et leur adresse redeviennent libres).
pub async fn menage(base: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("delete from sessions where expire_le < now()")
        .execute(base)
        .await?;
    sqlx::query("delete from jetons_email where expire_le < now() - interval '1 day'")
        .execute(base)
        .await?;
    sqlx::query(
        "delete from comptes where email_confirme_le is null and cree_le < now() - interval '7 days'",
    )
    .execute(base)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails() {
        assert_eq!(
            normaliser_email("  Jean@Exemple.FR ").unwrap(),
            "jean@exemple.fr"
        );
        for faux in [
            "",
            "jean",
            "jean@",
            "@exemple.fr",
            "jean@exemple",
            "je an@exemple.fr",
            "a@b@c.fr",
            "jean@.fr",
        ] {
            assert!(
                normaliser_email(faux).is_err(),
                "{faux} devrait être refusé"
            );
        }
    }

    #[test]
    fn pseudos() {
        assert_eq!(verifier_pseudo(" Vasco ").unwrap(), "Vasco");
        assert!(verifier_pseudo("Éloïse_42").is_ok());
        for faux in [
            "ab",
            "un pseudo",
            "trop_long_pour_un_pseudo_de_jeu",
            "<script>",
            "a@b",
        ] {
            assert!(verifier_pseudo(faux).is_err(), "{faux} devrait être refusé");
        }
    }

    #[test]
    fn mots_de_passe() {
        assert!(verifier_mot_de_passe("neufcarac").is_err());
        assert!(verifier_mot_de_passe("dix-caract").is_ok());
        assert!(verifier_mot_de_passe(&"x".repeat(201)).is_err());
    }

    #[test]
    fn jetons() {
        let (jeton, empreinte) = nouveau_jeton().unwrap();
        assert_eq!(jeton.len(), 64);
        assert_eq!(empreinte, empreinte_jeton(&jeton));
        let (autre, _) = nouveau_jeton().unwrap();
        assert_ne!(jeton, autre);
    }

    #[test]
    fn code_invitation() {
        assert!(code_invitation_correct("HELIA", Some(" HELIA ")));
        assert!(!code_invitation_correct("HELIA", Some("helia2")));
        assert!(!code_invitation_correct("HELIA", None));
    }
}
