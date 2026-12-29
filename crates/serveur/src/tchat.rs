//! Le tchat planétaire du Canal Radio (BIBLE §15, D17, D806 ; maquette « CanalRadio ») : les colons d'une
//! planète se parlent sur sa fréquence. Les 50 derniers messages, gardés 7 jours. Pas de
//! sourdine de l'Ambassade : la politique passe par les votes (Preda, D806) ; les bannissements restent à
//! l'admin. Réservé aux citoyens (prise en main
//! finie), comme le Parlement. PNN y annonce les raids une fois qu'ils ont eu lieu (D826 : plus d'alerte
//! donnée à l'avance).
//! D967 : une seconde fréquence, celle de la ligue du joueur, commune à toutes les planètes.

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::citoyen;
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// La longueur d'un message, en caractères.
const LONGUEUR_MAX: usize = 200;
/// Le temps entre deux messages d'un même colon, en secondes.
const PAUSE_S: f64 = 3.0;
/// Un message du tchat.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct MessageTchat {
    #[ts(type = "number")]
    pub id: i64,
    /// La base qui parle et le pseudo de son colon.
    pub base: String,
    pub pseudo: String,
    /// L'heure d'envoi (secondes).
    #[ts(type = "number")]
    pub instant: i64,
    pub texte: String,
    pub moi: bool,
}

/// Une nouvelle de PNN (Preda Network News, D817) : une attaque venue d'une autre planète.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct NouvellePnn {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub instant: i64,
    /// « sabotage » (un Superviseur) ou « raid » (une colonie).
    pub genre: String,
    pub pillard: String,
    pub origine: String,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superviseur: Option<u32>,
    /// Pour un sabotage : l'état où il a laissé le Superviseur, en %.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etat_pct: Option<u32>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cible: Option<String>,
    /// D1827 : ceux qui ont arrêté l'attaque (genre « defense »).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub defenseur: Option<String>,
}

/// Le Superviseur hors service qui coupe le joueur de la fréquence de la planète (D817).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct HorsService {
    pub superviseur: u32,
    /// D1127 : infesté par l'Essaim, il attend qu'une flotte le désinfecte.
    pub infeste: bool,
}

/// Le tchat de la planète du joueur.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TchatPlanete {
    pub planete: String,
    /// Du plus ancien au plus récent.
    pub messages: Vec<MessageTchat>,
    pub longueur_max: usize,
    /// Les nouvelles de PNN du dernier jour, de la plus ancienne à la plus récente (D817).
    pub nouvelles: Vec<NouvellePnn>,
    /// Un Superviseur à 0 % couvre la base : plus d'infos ni de tchat (D817).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hors_service: Option<HorsService>,
    /// Les vers des sables qui ont surgi le dernier jour près de la base (D828), sentis à la base même :
    /// pas besoin du Superviseur.
    pub vers: Vec<crate::vers::VerSignale>,
    /// D967 : la ligue du joueur (aucune : pas de fréquence de ligue) et ses 50 derniers messages, toutes planètes.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ligue: Option<String>,
    pub messages_ligue: Vec<MessageTchat>,
    /// D2051 : ses 100 derniers messages privés, envoyés et reçus.
    pub messages_prives: Vec<MessagePrive>,
}

/// D2051 : un message d'un colon à un autre ; `pseudo` est l'autre, qu'il l'ait écrit ou reçu.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct MessagePrive {
    #[ts(type = "number")]
    pub id: i64,
    pub pseudo: String,
    #[ts(type = "number")]
    pub instant: i64,
    pub texte: String,
    pub moi: bool,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeMessage {
    pub texte: String,
    /// D967 : vrai, le message part sur la fréquence de la ligue ; sinon, sur celle de la planète.
    #[serde(default)]
    #[ts(optional)]
    pub ligue: Option<bool>,
    /// D2051 : le message ne va qu'à ce colon (son pseudo).
    #[serde(default)]
    #[ts(optional)]
    pub a: Option<String>,
}

/// D967 : le nom d'une ligue tel qu'il est rangé en base (« raider »…).
fn nom_ligue(ligue: moteur::types::Ligue) -> String {
    serde_json::to_value(ligue)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// D967 : la ligue d'une base, lue dans son état.
async fn ligue_de(connexion: &mut sqlx::PgConnection, base_id: Uuid) -> Resultat<Option<String>> {
    let base = crate::etats_lus::de_la_base(connexion, base_id).await?;
    Ok(base.etat.ligue.map(nom_ligue))
}

/// Le texte d'un message : sans espaces au bord, les retours à la ligne et caractères de contrôle
/// changés en espaces ; vide ou trop long, refusé.
pub fn nettoyer(texte: &str) -> Option<String> {
    let propre: String = texte
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let propre = propre.trim();
    let n = propre.chars().count();
    (n > 0 && n <= LONGUEUR_MAX).then(|| propre.to_string())
}

/// Les nouvelles de PNN parues le dernier jour sur cette planète (D817), avec l'état où un sabotage a
/// laissé son Superviseur.
async fn nouvelles(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<NouvellePnn>> {
    type Ligne = (
        i64,
        i64,
        String,
        String,
        String,
        Option<i32>,
        Option<String>,
        Option<String>,
    );
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, extract(epoch from paru_le)::bigint, genre, pillard, origine, superviseur, cible, defenseur          from nouvelles where planete = $1 and paru_le <= now() and paru_le > now() - interval '1 day'          order by paru_le desc limit 20",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut liste = Vec::new();
    for (id, instant, genre, pillard, origine, superviseur, cible, defenseur) in
        lignes.into_iter().rev()
    {
        let superviseur = superviseur.and_then(|s| u32::try_from(s).ok());
        let etat_pct = match superviseur {
            Some(rang) => crate::superviseurs::etats(connexion, planete, instant)
                .await?
                .get(rang as usize)
                .map(|e| e.pct.round() as u32),
            None => None,
        };
        liste.push(NouvellePnn {
            id,
            instant,
            genre,
            pillard,
            origine,
            superviseur,
            etat_pct,
            cible,
            defenseur,
        });
    }
    Ok(liste)
}

/// Le tchat de la planète, vu par le joueur.
async fn lire(
    etat: &Etat,
    base_id: Uuid,
    planete: &str,
    connecte: &Connecte,
) -> Resultat<TchatPlanete> {
    let mut connexion = etat.base.acquire().await?;
    let lignes: Vec<(i64, Uuid, String, i64, String)> = sqlx::query_as(
        "select t.id, t.base_id, c.pseudo, extract(epoch from t.envoye_le)::bigint, t.texte \
         from tchat t join bases b on b.id = t.base_id join comptes c on c.id = b.compte_id \
         where t.planete = $1 and t.ligue is null and t.pour is null order by t.id desc limit 50",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    // D817 : un Superviseur à 0 % couvre la base : ni tchat ni infos de la planète.
    let hors_service = crate::superviseurs::coupure(&mut connexion, base_id)
        .await?
        .map(|(rang, infeste)| HorsService {
            superviseur: u32::try_from(rang).unwrap_or(0),
            infeste,
        });
    let coupe = hors_service.is_some();
    let (point, ligue) = {
        let e = crate::etats_lus::de_la_base(&mut connexion, base_id)
            .await?
            .etat;
        (
            e.position(moteur::donnees::donnees_de(planete)),
            e.ligue.map(nom_ligue),
        )
    };
    // D967 : la fréquence de la ligue, toutes planètes ; coupée elle aussi par un Superviseur à 0 %.
    let lignes_ligue: Vec<(i64, Uuid, String, i64, String)> = match &ligue {
        Some(l) if !coupe => {
            sqlx::query_as(
                "select t.id, t.base_id, c.pseudo, extract(epoch from t.envoye_le)::bigint, t.texte \
                 from tchat t join bases b on b.id = t.base_id join comptes c on c.id = b.compte_id \
                 where t.ligue = $1 order by t.id desc limit 50",
            )
            .bind(l)
            .fetch_all(&mut *connexion)
            .await?
        }
        _ => Vec::new(),
    };
    let prives: Vec<(i64, String, i64, String, bool)> = sqlx::query_as(
        "select t.id, c.pseudo, extract(epoch from t.envoye_le)::bigint, t.texte, t.base_id = $1 \
         from tchat t \
         join bases b on b.id = case when t.base_id = $1 then t.pour else t.base_id end \
         join comptes c on c.id = b.compte_id \
         where t.pour is not null and (t.base_id = $1 or t.pour = $1) and not $2 order by t.id desc limit 100",
    )
    .bind(base_id)
    // D2056 : qui joue à sa place ne lit pas ses messages privés.
    .bind(connecte.par.is_some())
    .fetch_all(&mut *connexion)
    .await?;
    let vers = crate::vers::signales(&mut connexion, planete, base_id, point).await?;
    let nouvelles = if coupe {
        Vec::new()
    } else {
        nouvelles(&mut connexion, planete).await?
    };
    Ok(TchatPlanete {
        planete: planete.to_string(),
        messages: lignes
            .into_iter()
            .filter(|_| !coupe)
            .rev()
            .map(|(id, base, pseudo, instant, texte)| MessageTchat {
                id,
                base: base.to_string(),
                pseudo,
                instant,
                texte,
                moi: base == base_id,
            })
            .collect(),
        longueur_max: LONGUEUR_MAX,
        nouvelles,
        hors_service,
        vers,
        ligue,
        messages_prives: prives
            .into_iter()
            .rev()
            .map(|(id, pseudo, instant, texte, moi)| MessagePrive {
                id,
                pseudo,
                instant,
                texte,
                moi,
            })
            .collect(),
        messages_ligue: lignes_ligue
            .into_iter()
            .rev()
            .map(|(id, base, pseudo, instant, texte)| MessageTchat {
                id,
                base: base.to_string(),
                pseudo,
                instant,
                texte,
                moi: base == base_id,
            })
            .collect(),
    })
}

/// `GET /api/tchat` — les derniers messages de la planète du joueur.
pub async fn tchat(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<TchatPlanete>> {
    let (base_id, planete) = citoyen(&etat, &connecte).await?;
    Ok(Json(lire(&etat, base_id, &planete, &connecte).await?))
}

/// `POST /api/tchat` — parler sur la fréquence de la planète.
pub async fn parler(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeMessage>,
) -> Resultat<Json<TchatPlanete>> {
    let texte = nettoyer(&demande.texte).ok_or(ErreurApi::Invalide("texte"))?;
    let (base_id, planete) = citoyen(&etat, &connecte).await?;
    let mut transaction = etat.base.begin().await?;
    // D2049 : un modérateur l'a privé de parole.
    let muet: bool = sqlx::query_scalar(
        "select coalesce(muet_jusqu_a > now(), false) from comptes where id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_one(&mut *transaction)
    .await?;
    if muet {
        return Err(ErreurApi::Regle("prive_de_parole".into()));
    }
    // D817 : un Superviseur à 0 % couvre la base : la fréquence est coupée.
    if crate::superviseurs::coupure(&mut transaction, base_id)
        .await?
        .is_some()
    {
        return Err(ErreurApi::Regle("hors_service".into()));
    }
    let depuis: Option<f64> = sqlx::query_scalar(
        "select extract(epoch from now() - max(envoye_le))::float8 from tchat where base_id = $1",
    )
    .bind(base_id)
    .fetch_one(&mut *transaction)
    .await?;
    if depuis.is_some_and(|s| s < PAUSE_S) {
        return Err(ErreurApi::Regle("trop_vite".into()));
    }
    // D967 : sur la fréquence de la ligue, il faut en avoir une.
    let ligue = if demande.ligue == Some(true) {
        Some(
            ligue_de(&mut transaction, base_id)
                .await?
                .ok_or_else(|| ErreurApi::Regle("sans_ligue".into()))?,
        )
    } else {
        None
    };
    // D2051 : à un seul colon, de n'importe quelle planète, sa prise en main finie.
    let pour: Option<Uuid> = match demande.a.as_deref() {
        None => None,
        Some(pseudo) => Some(
            sqlx::query_scalar(
                "select b.id from bases b join comptes c on c.id = b.compte_id \
                 where lower(c.pseudo) = lower($1) and b.id <> $2 and (b.etat->>'tutoriel')::int >= $3",
            )
            .bind(pseudo.trim())
            .bind(base_id)
            .bind(i32::from(moteur::etat::TUTO_LIBRE))
            .fetch_optional(&mut *transaction)
            .await?
            .ok_or_else(|| ErreurApi::Regle("colon_inconnu".into()))?,
        ),
    };
    let ligue = ligue.filter(|_| pour.is_none());
    sqlx::query(
        "insert into tchat (planete, base_id, texte, ligue, pour) values ($1, $2, $3, $4, $5)",
    )
    .bind(&planete)
    .bind(base_id)
    .bind(&texte)
    .bind(ligue)
    .bind(pour)
    .execute(&mut *transaction)
    .await?;
    // D990 : le compteur du haut fait Blabla.
    sqlx::query("update bases set messages_tchat = messages_tchat + 1 where id = $1")
        .bind(base_id)
        .execute(&mut *transaction)
        .await?;
    // D1749 : les phrases et la longueur qui valent un badge.
    let badges = moteur::badges::au_canal_radio(&texte);
    if !badges.is_empty() {
        crate::bases::changer_badges(&mut transaction, base_id, |etat, instant| {
            let d = etat.donnees();
            let donnes = badges
                .iter()
                .filter(|id| moteur::capitale::accorder(d, etat, id, instant));
            donnes.count() > 0
        })
        .await?;
    }
    transaction.commit().await?;
    Ok(Json(lire(&etat, base_id, &planete, &connecte).await?))
}

/// Le ménage du tchat : les messages de plus de 7 jours partent.
pub async fn menage(base: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("delete from tchat where envoye_le < now() - interval '7 days'")
        .execute(base)
        .await?;
    sqlx::query("delete from nouvelles where paru_le < now() - interval '7 days'")
        .execute(base)
        .await?;
    sqlx::query("delete from sabotages where resolu and arrivee_le < now() - interval '90 days'")
        .execute(base)
        .await?;
    // D1160 : les soins des Superviseurs, oubliés comme leurs coups.
    sqlx::query("delete from soins_structures where instant < extract(epoch from now() - interval '90 days')::bigint")
        .execute(base)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_message_est_nettoye() {
        assert_eq!(
            nettoyer("  salut\nles colons  ").as_deref(),
            Some("salut les colons")
        );
        assert_eq!(nettoyer("   "), None);
        assert_eq!(
            nettoyer(&"é".repeat(LONGUEUR_MAX)).map(|s| s.chars().count()),
            Some(200)
        );
        assert_eq!(nettoyer(&"é".repeat(LONGUEUR_MAX + 1)), None);
    }
}
