//! Les alertes sur l'appareil du joueur, jeu fermé (D1444) : une attaque annoncée, une flotte arrivée, rien d'autre ;
//! coupées tant qu'il ne les a pas demandées sur cet appareil.
//!
//! L'envoi passe par le service du navigateur (Google, Mozilla, Apple, Microsoft). Il ne porte **aucun texte** : il
//! réveille l'appareil, qui demande alors au serveur, avec sa session, ce qu'il y a à dire (`GET /api/alertes`). Ces
//! services ne voient donc ni pseudo ni contenu. L'envoi est signé par la clé du serveur (VAPID, RFC 8292).

use std::time::Duration;

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};
use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use base64::Engine;
use moteur::donnees::donnees_de;
use moteur::etat::{EtatBase, TUTO_LIBRE};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{lire_etat, maintenant_ms, Horloge};
use crate::comptes::{empreinte_session, limiter, Connecte, Fait, FAIT, HEURE};
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les seuls services d'envoi acceptés : le serveur n'appelle jamais une autre adresse donnée par un navigateur.
const SERVICES: [&str; 5] = [
    "fcm.googleapis.com",
    "updates.push.services.mozilla.com",
    ".push.services.mozilla.com",
    ".push.apple.com",
    ".notify.windows.com",
];
/// Les appareils d'un même compte, au plus.
const APPAREILS_MAX: i64 = 10;
/// Une flotte arrivée depuis plus longtemps ne s'annonce plus (serveur arrêté, alerte demandée après coup).
const FLOTTE_S: i64 = 15 * 60;
/// Un colis arrivé en gare depuis plus longtemps ne s'annonce plus.
const COLIS_S: i64 = 3600;

/// La machine d'une adresse d'envoi permise : « https », sans port ni identifiant.
fn service(adresse: &str) -> Option<&str> {
    let reste = adresse.strip_prefix("https://")?;
    let (hote, chemin) = reste.split_once('/')?;
    let connu = SERVICES
        .iter()
        .any(|s| hote == *s || (s.starts_with('.') && hote.ends_with(s)));
    let propre = hote
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    (connu && propre && !chemin.is_empty() && adresse.len() <= 1000).then_some(hote)
}

/// La clé du serveur, tirée au premier besoin.
async fn cle(base: &sqlx::PgPool) -> Resultat<EcdsaKeyPair> {
    let panne = |quoi: &str| {
        tracing::error!("alertes : {quoi}");
        ErreurApi::Interne
    };
    let gardee: Option<Vec<u8>> = sqlx::query_scalar("select pkcs8 from alertes_cle")
        .fetch_optional(base)
        .await?;
    let pkcs8 = match gardee {
        Some(octets) => octets,
        None => {
            let neuve = EcdsaKeyPair::generate_pkcs8(
                &ECDSA_P256_SHA256_FIXED_SIGNING,
                &SystemRandom::new(),
            )
            .map_err(|_| panne("clé impossible à tirer"))?;
            // Deux demandes à la fois : la première clé écrite reste.
            sqlx::query("insert into alertes_cle (pkcs8) values ($1) on conflict do nothing")
                .bind(neuve.as_ref())
                .execute(base)
                .await?;
            sqlx::query_scalar("select pkcs8 from alertes_cle")
                .fetch_one(base)
                .await?
        }
    };
    EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &pkcs8)
        .map_err(|_| panne("clé illisible"))
}

/// Ce qu'une attaque ou une flotte a à dire, déjà en mots : l'appareil n'a que ça à afficher.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct AlerteAppareil {
    /// La même alerte relue ne s'affiche qu'une fois.
    pub cle: String,
    pub titre: String,
    pub texte: String,
    pub chemin: String,
}

fn en_mots(cle: String, genre: &str, valeur: i64, instant: i64) -> AlerteAppareil {
    let (titre, texte, chemin) = if genre == "colis" {
        let heures = (valeur - instant).max(0) / 3600;
        (
            "Colis en gare",
            format!("Un colis t’attend, encore {heures} h."),
            "/b/chantier?onglet=colis".to_string(),
        )
    } else if genre == "flotte" {
        (
            "Flotte arrivée",
            format!("La flotte {valeur} est au bout de son trajet."),
            format!("/flotte/{valeur}"),
        )
    } else if genre == "groupe" {
        // D2032 : un petit groupe de l'Essaim sur la route d'une flotte.
        (
            "Essaim en vue",
            format!("Un groupe de l’Essaim est sur la route de la flotte {valeur}."),
            "/planete".to_string(),
        )
    } else {
        let minutes = (valeur - instant).max(0) / 60;
        let dans = match minutes {
            0 => "d’un instant à l’autre".to_string(),
            m if m < 60 => format!("dans {m} min"),
            m => format!("dans {} h {:02}", m / 60, m % 60),
        };
        (
            "Attaque annoncée",
            match genre {
                "raid" => format!("Un pillard arrive sur ta base {dans}."),
                "missiles" => format!("Des missiles arrivent sur ta base {dans}."),
                _ => format!("Une horde de l’Essaim arrive sur ta base {dans}."),
            },
            "/b/perimetre".to_string(),
        )
    };
    AlerteAppareil {
        cle,
        titre: titre.to_string(),
        texte,
        chemin,
    }
}

/// `GET /api/alertes` — les alertes du dernier quart d'heure, pour l'appareil qu'on vient de réveiller.
pub async fn lire(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<Vec<AlerteAppareil>>> {
    let lignes: Vec<(String, String, i64)> = sqlx::query_as(
        "select cle, genre, valeur from alertes_envoyees \
         where compte_id = $1 and cree_le > now() - interval '15 minutes' order by cree_le",
    )
    .bind(connecte.compte_id)
    .fetch_all(&etat.base)
    .await?;
    let instant = maintenant_ms().div_euclid(1000);
    Ok(Json(
        lignes
            .into_iter()
            .map(|(cle, genre, valeur)| en_mots(cle, &genre, valeur, instant))
            .collect(),
    ))
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct CleAlertes {
    /// La clé publique du serveur (base64 pour les adresses), que le navigateur attache à l'abonnement.
    pub cle: String,
}

/// `GET /api/alertes/cle` — la clé publique du serveur.
pub async fn cle_publique(
    State(etat): State<Etat>,
    _connecte: Connecte,
) -> Resultat<Json<CleAlertes>> {
    let cle = cle(&etat.base).await?;
    Ok(Json(CleAlertes {
        cle: B64.encode(cle.public_key().as_ref()),
    }))
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeAlertes {
    /// L'adresse d'envoi que le navigateur a donnée à cet appareil.
    pub adresse: String,
    /// Vrai : l'appareil les reçoit ; faux : plus rien.
    pub actif: bool,
}

/// `POST /api/alertes` — cet appareil veut les alertes, ou n'en veut plus.
pub async fn regler(
    State(etat): State<Etat>,
    connecte: Connecte,
    en_tetes: HeaderMap,
    Json(demande): Json<DemandeAlertes>,
) -> Resultat<Json<Fait>> {
    limiter(&etat, format!("alertes:{}", connecte.compte_id), 60, HEURE)?;
    if !demande.actif {
        sqlx::query("delete from alertes_appareils where adresse = $1 and compte_id = $2")
            .bind(&demande.adresse)
            .bind(connecte.compte_id)
            .execute(&etat.base)
            .await?;
        return Ok(Json(FAIT));
    }
    if service(&demande.adresse).is_none() {
        return Err(ErreurApi::Invalide("adresse"));
    }
    let session =
        empreinte_session(&etat, &en_tetes).ok_or(ErreurApi::NonConnecte("non_connecte"))?;
    let mut transaction = etat.base.begin().await?;
    // L'appareil a pu servir à un autre compte : il suit celui qui est connecté.
    sqlx::query(
        "insert into alertes_appareils (adresse, session, compte_id) values ($1, $2, $3) \
         on conflict (adresse) do update set session = excluded.session, compte_id = excluded.compte_id, cree_le = now()",
    )
    .bind(&demande.adresse)
    .bind(session)
    .bind(connecte.compte_id)
    .execute(&mut *transaction)
    .await?;
    sqlx::query(
        "delete from alertes_appareils where compte_id = $1 and adresse not in \
         (select adresse from alertes_appareils where compte_id = $1 order by cree_le desc limit $2)",
    )
    .bind(connecte.compte_id)
    .bind(APPAREILS_MAX)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(Json(FAIT))
}

/// Une alerte à annoncer : sa clé, son genre, sa valeur.
type Annonce = (String, &'static str, i64);

/// Les flottes arrivées depuis peu et la vague de la base, à l'heure du jeu `heure`.
fn de_la_base(base: &EtatBase, heure: i64, instant: i64, annonce_s: i64) -> Vec<Annonce> {
    let mut annonces = Vec::new();
    for (n, flotte) in base.flottes.iter().enumerate() {
        let arrivees = [
            flotte.trajet.as_ref().map(|t| t.arrivee),
            flotte.saut.as_ref().map(|s| s.arrivee),
        ];
        for arrivee in arrivees.into_iter().flatten() {
            if arrivee <= heure && arrivee > heure - FLOTTE_S {
                let numero = i64::try_from(n + 1).unwrap_or(1);
                annonces.push((format!("flotte:{numero}:{arrivee}"), "flotte", numero));
            }
        }
    }
    // D1866 : un colis arrivé en gare.
    for m in &base.journal {
        if let moteur::journal::Evenement::ColisArrive { limite, .. } = &m.quoi {
            if m.instant > heure - COLIS_S && *limite > heure {
                annonces.push((
                    format!("colis:{}:{limite}", m.instant),
                    "colis",
                    instant + limite - heure,
                ));
            }
        }
    }
    if let Some(v) = &base.vague {
        if v.arrivee > heure && v.arrivee - heure <= annonce_s {
            annonces.push((
                format!("vague:{}", v.arrivee),
                "vague",
                instant + v.arrivee - heure,
            ));
        }
    }
    annonces
}

/// Ce qu'il y a à annoncer à un compte, et qui ne l'a pas encore été : noté en base, une fois pour toutes.
async fn relever(etat: &Etat, compte_id: Uuid) -> Resultat<usize> {
    type Ligne = (String, String, i64, i16, i64);
    let Some((planete, texte, decalage_s, vitesse, vitesse_depuis)): Option<Ligne> =
        sqlx::query_as(
            "select planete, etat::text, decalage_s, vitesse, vitesse_depuis from bases where compte_id = $1",
        )
        .bind(compte_id)
        .fetch_optional(&etat.base)
        .await?
    else {
        return Ok(0);
    };
    let base = lire_etat(&texte)?;
    // Pendant la prise en main, l'attaque est une leçon : pas d'alerte.
    if base.tutoriel < TUTO_LIBRE {
        return Ok(0);
    }
    let reel_ms = maintenant_ms();
    let instant = reel_ms.div_euclid(1000);
    let heure = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    }
    .heure(reel_ms);
    let annonce_s = donnees_de(&planete).flottes.combat.defense.annonce_s;
    let mut annonces = de_la_base(&base, heure, instant, annonce_s);
    // Une horde en marche vers cette base, qu'aucune visite du colon n'a encore changée en vague.
    let hordes: Vec<i64> = sqlx::query_scalar(
        "select arrivee from hordes where planete = $1 and cible = $2 and arrivee > $3 and arrivee <= $4 \
         and jsonb_array_length(unites) > 0",
    )
    .bind(&planete)
    .bind(format!("base:{compte_id}"))
    .bind(heure)
    .bind(heure + annonce_s)
    .fetch_all(&etat.base)
    .await?;
    for arrivee in hordes {
        annonces.push((
            format!("vague:{arrivee}"),
            "vague",
            instant + arrivee - heure,
        ));
    }
    // D2032 : un petit groupe de l'Essaim sur la route d'une de ses flottes, maintenant ou dans la minute.
    if base.flottes.iter().any(|f| f.trajet.is_some()) {
        let mut base = base.clone();
        base.hordes = crate::hordes::dehors(&etat.base, &planete, heure).await?;
        let d = donnees_de(&planete);
        for t in [heure, heure + 60] {
            for r in moteur::maraudes::reperees(d, &base, t) {
                let numero = i64::try_from(r.flotte + 1).unwrap_or(1);
                if r.contact.is_some() {
                    annonces.push((format!("groupe:{}:{numero}", r.horde), "groupe", numero));
                }
            }
        }
    }
    // Un pillard : seulement s'il est repéré, comme sur la carte du colon.
    for m in crate::raids::menaces_de(etat, compte_id).await? {
        if m.mienne && m.demi_tour.is_none() {
            annonces.push((format!("raid:{}", m.id), "raid", m.arrivee));
        }
    }
    // D1844 : une salve de missiles qui vient sur sa colonie, une fois en vue.
    for m in crate::tirs::vus(etat, compte_id).await? {
        if m.mienne {
            annonces.push((format!("missiles:{}", m.id), "missiles", m.arrivee));
        }
    }
    let mut neuves = 0;
    for (cle, genre, valeur) in annonces {
        neuves += sqlx::query(
            "insert into alertes_envoyees (compte_id, cle, genre, valeur) values ($1, $2, $3, $4) \
             on conflict do nothing",
        )
        .bind(compte_id)
        .bind(cle)
        .bind(genre)
        .bind(valeur)
        .execute(&etat.base)
        .await?
        .rows_affected();
    }
    Ok(usize::try_from(neuves).unwrap_or(0))
}

/// L'en-tête qui signe l'envoi : pour qui, jusqu'à quand, par qui.
fn signature(cle: &EcdsaKeyPair, hote: &str, site: &str, instant: i64) -> Option<String> {
    let corps = format!(
        "{}.{}",
        B64.encode(r#"{"typ":"JWT","alg":"ES256"}"#),
        B64.encode(
            serde_json::json!({
                "aud": format!("https://{hote}"), "exp": instant + 12 * 3600, "sub": site
            })
            .to_string()
        )
    );
    let signe = cle.sign(&SystemRandom::new(), corps.as_bytes()).ok()?;
    Some(format!(
        "vapid t={corps}.{}, k={}",
        B64.encode(signe.as_ref()),
        B64.encode(cle.public_key().as_ref())
    ))
}

/// Une tournée : chaque compte abonné est relevé, et ses appareils réveillés s'il y a du neuf. Rend les envois faits.
pub async fn tournee(etat: &Etat, client: &reqwest::Client) -> Resultat<usize> {
    let comptes: Vec<Uuid> = sqlx::query_scalar("select distinct compte_id from alertes_appareils")
        .fetch_all(&etat.base)
        .await?;
    if comptes.is_empty() {
        return Ok(0);
    }
    let cle = cle(&etat.base).await?;
    let mut envois = 0;
    for compte_id in comptes {
        // Une base illisible n'empêche pas les autres d'être prévenues.
        match relever(etat, compte_id).await {
            Ok(0) => continue,
            Ok(_) => {}
            Err(erreur) => {
                tracing::error!("alertes d'un compte : {erreur:?}");
                continue;
            }
        }
        let appareils: Vec<String> = sqlx::query_scalar(
            "select a.adresse from alertes_appareils a join sessions s on s.jeton_hash = a.session \
             where a.compte_id = $1 and s.expire_le > now()",
        )
        .bind(compte_id)
        .fetch_all(&etat.base)
        .await?;
        for adresse in appareils {
            let instant = maintenant_ms().div_euclid(1000);
            let Some(auth) = service(&adresse)
                .and_then(|hote| signature(&cle, hote, &etat.config.url_publique, instant))
            else {
                continue;
            };
            let reponse = client
                .post(&adresse)
                .header("Authorization", auth)
                .header("TTL", "900")
                .header("Urgency", "high")
                .header("Content-Length", "0")
                .send()
                .await;
            match reponse {
                Ok(r) if r.status().is_success() => envois += 1,
                // L'appareil n'existe plus (jeu désinstallé, permission retirée).
                Ok(r) if [404, 410].contains(&r.status().as_u16()) => {
                    sqlx::query("delete from alertes_appareils where adresse = $1")
                        .bind(&adresse)
                        .execute(&etat.base)
                        .await?;
                }
                Ok(r) => tracing::warn!("alerte refusée par le service : {}", r.status()),
                Err(erreur) => tracing::warn!("alerte non envoyée : {}", erreur.without_url()),
            }
        }
    }
    Ok(envois)
}

/// Le client d'envoi : il ne suit aucune redirection, pour ne jamais sortir des services permis.
pub fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("client HTTP")
}

/// Les alertes annoncées s'oublient au bout de deux jours.
pub async fn menage(base: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("delete from alertes_envoyees where cree_le < now() - interval '2 days'")
        .execute(base)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seulement_les_services_des_navigateurs() {
        for bon in [
            "https://fcm.googleapis.com/fcm/send/abc",
            "https://updates.push.services.mozilla.com/wpush/v2/abc",
            "https://web.push.apple.com/abc",
            "https://db5p.notify.windows.com/w/?token=abc",
        ] {
            assert!(service(bon).is_some(), "{bon}");
        }
        for mauvais in [
            "http://fcm.googleapis.com/fcm/send/abc",
            "https://fcm.googleapis.com.exemple.fr/abc",
            "https://exemple.fr/fcm.googleapis.com/abc",
            "https://moi@fcm.googleapis.com/abc",
            "https://fcm.googleapis.com:8080/abc",
            "https://localhost/abc",
            "https://xpush.apple.com/abc",
            "https://web.push.apple.com/",
        ] {
            assert!(service(mauvais).is_none(), "{mauvais}");
        }
    }

    #[test]
    fn la_signature_se_verifie() {
        use aws_lc_rs::signature::{UnparsedPublicKey, ECDSA_P256_SHA256_FIXED};
        let pkcs8 =
            EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &SystemRandom::new())
                .unwrap();
        let cle =
            EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref()).unwrap();
        let auth = signature(&cle, "fcm.googleapis.com", "https://exemple.fr", 1000).unwrap();
        let (jeton, publique) = auth
            .strip_prefix("vapid t=")
            .and_then(|r| r.split_once(", k="))
            .unwrap();
        let (corps, signe) = jeton.rsplit_once('.').unwrap();
        let publique = B64.decode(publique).unwrap();
        assert_eq!(publique.len(), 65, "point non compressé");
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, publique)
            .verify(corps.as_bytes(), &B64.decode(signe).unwrap())
            .unwrap();
        let dit = B64.decode(corps.split_once('.').unwrap().1).unwrap();
        let dit: serde_json::Value = serde_json::from_slice(&dit).unwrap();
        assert_eq!(dit["aud"], "https://fcm.googleapis.com");
        assert_eq!(dit["exp"], 1000 + 12 * 3600);
    }

    #[test]
    fn une_attaque_en_mots() {
        let a = en_mots("vague:1".into(), "vague", 1000 + 3 * 3600 + 5 * 60, 1000);
        assert!(a.texte.ends_with("dans 3 h 05."), "{}", a.texte);
        let f = en_mots("flotte:2:9".into(), "flotte", 2, 1000);
        assert_eq!(f.chemin, "/flotte/2");
    }
}
