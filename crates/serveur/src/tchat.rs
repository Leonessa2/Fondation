//! Le tchat planétaire du Canal Radio (BIBLE §15, D17, D806 ; maquette « CanalRadio ») : les colons d'une
//! planète se parlent sur sa fréquence. Les 50 derniers messages, gardés 7 jours. L'Ambassade de la
//! planète peut rendre un colon muet un temps (BIBLE §12.3 : « mute temporaire en écriture sur le canal
//! public de la planète ; les bannissements restent à l'admin »). Réservé aux citoyens (prise en main
//! finie), comme le Parlement. Les Superviseurs y donnent aussi l'alerte à toute la planète quand un pillard
//! d'une autre planète roule vers une colonie (D605, D809, Q-EXO4).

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
/// Les durées de sourdine que l'Ambassade peut donner, en heures (0 : la lever).
const SOURDINES_H: [u32; 4] = [0, 1, 6, 24];

/// Un message du tchat.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct MessageTchat {
    #[ts(type = "number")]
    pub id: i64,
    /// La base qui parle (pour la sourdine) et le pseudo de son colon.
    pub base: String,
    pub pseudo: String,
    /// L'heure d'envoi (secondes).
    #[ts(type = "number")]
    pub instant: i64,
    pub texte: String,
    pub moi: bool,
}

/// Une alerte d'un Superviseur à toute la planète (D809) : un pillard en route vers une colonie.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct AlertePlanete {
    #[ts(type = "number")]
    pub id: i64,
    /// L'heure de l'alerte et celle de l'arrivée du pillard (secondes).
    #[ts(type = "number")]
    pub instant: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// Le rang du Superviseur sur la carte.
    pub superviseur: u32,
    pub pillard: String,
    /// La planète du pillard.
    pub origine: String,
    pub vehicules: u32,
    pub cible: String,
    /// La colonie visée est celle du joueur (il a déjà l'alerte dans son journal, D808).
    pub chez_moi: bool,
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
}

/// Le Superviseur hors service qui coupe le joueur de la fréquence de la planète (D817).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct HorsService {
    pub superviseur: u32,
    /// La fin de sa panne : il se répare ensuite (secondes).
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jusqu_a: Option<i64>,
}

/// Le tchat de la planète du joueur.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TchatPlanete {
    pub planete: String,
    /// Du plus ancien au plus récent.
    pub messages: Vec<MessageTchat>,
    /// Le joueur est muet jusqu'à cette heure (secondes).
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muet_jusqu_a: Option<i64>,
    /// Le joueur est ambassadeur ou suppléant : il peut rendre un colon muet.
    pub moderateur: bool,
    pub longueur_max: usize,
    pub sourdines_h: Vec<u32>,
    /// Les alertes des Superviseurs du dernier jour, de la plus ancienne à la plus récente (D809).
    pub alertes: Vec<AlertePlanete>,
    /// Les nouvelles de PNN du dernier jour, de la plus ancienne à la plus récente (D817).
    pub nouvelles: Vec<NouvellePnn>,
    /// Un Superviseur à 0 % couvre la base : plus d'infos ni de tchat (D817).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hors_service: Option<HorsService>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeMessage {
    pub texte: String,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeSourdine {
    pub base: String,
    pub heures: u32,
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

/// Le joueur est-il ambassadeur ou suppléant de sa planète ?
async fn au_pouvoir(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base_id: Uuid,
) -> Resultat<bool> {
    let d = moteur::donnees::donnees_de(planete);
    let mandat = moteur::ambassade::mandat(d, crate::bases::maintenant_ms().div_euclid(1000));
    Ok(sqlx::query_scalar(
        "select exists (select 1 from ambassade_mandats where planete = $1 and mandat = $2 \
                        and (ambassadeur_id = $3 or suppleant_id = $3))",
    )
    .bind(planete)
    .bind(mandat)
    .bind(base_id)
    .fetch_one(&mut *connexion)
    .await?)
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
    );
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, extract(epoch from paru_le)::bigint, genre, pillard, origine, superviseur, cible          from nouvelles where planete = $1 and paru_le <= now() and paru_le > now() - interval '1 day'          order by paru_le desc limit 20",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut liste = Vec::new();
    for (id, instant, genre, pillard, origine, superviseur, cible) in lignes.into_iter().rev() {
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
        });
    }
    Ok(liste)
}

/// Le tchat de la planète, vu par le joueur.
async fn lire(etat: &Etat, base_id: Uuid, planete: &str) -> Resultat<TchatPlanete> {
    let mut connexion = etat.base.acquire().await?;
    let lignes: Vec<(i64, Uuid, String, i64, String)> = sqlx::query_as(
        "select t.id, t.base_id, c.pseudo, extract(epoch from t.envoye_le)::bigint, t.texte \
         from tchat t join bases b on b.id = t.base_id join comptes c on c.id = b.compte_id \
         where t.planete = $1 order by t.id desc limit 50",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let muet_jusqu_a: Option<i64> = sqlx::query_scalar(
        "select extract(epoch from jusqu_a)::bigint from tchat_muets \
         where planete = $1 and base_id = $2 and jusqu_a > now()",
    )
    .bind(planete)
    .bind(base_id)
    .fetch_optional(&mut *connexion)
    .await?;
    let moderateur = au_pouvoir(&mut connexion, planete, base_id).await?;
    // D817 : un Superviseur à 0 % couvre la base : ni tchat ni infos de la planète.
    let hors_service = crate::superviseurs::coupure(&mut connexion, base_id)
        .await?
        .map(|(rang, jusqu_a)| HorsService {
            superviseur: u32::try_from(rang).unwrap_or(0),
            jusqu_a,
        });
    let coupe = hors_service.is_some();
    let nouvelles = if coupe {
        Vec::new()
    } else {
        nouvelles(&mut connexion, planete).await?
    };
    type LigneAlerte = (i64, i64, i64, i32, String, String, i32, String, bool);
    let alertes: Vec<LigneAlerte> = sqlx::query_as(
        "select id, extract(epoch from envoye_le)::bigint, extract(epoch from arrivee_le)::bigint, \
                superviseur, pillard, origine, vehicules, cible, coalesce(cible_id = $2, false) \
         from alertes_planete where planete = $1 and envoye_le > now() - interval '1 day' \
         order by id desc limit 20",
    )
    .bind(planete)
    .bind(base_id)
    .fetch_all(&mut *connexion)
    .await?;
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
        muet_jusqu_a,
        moderateur,
        longueur_max: LONGUEUR_MAX,
        sourdines_h: SOURDINES_H.to_vec(),
        alertes: alertes
            .into_iter()
            .filter(|_| !coupe)
            .rev()
            .map(
                |(
                    id,
                    instant,
                    arrivee,
                    superviseur,
                    pillard,
                    origine,
                    vehicules,
                    cible,
                    chez_moi,
                )| {
                    AlertePlanete {
                        id,
                        instant,
                        arrivee,
                        superviseur: u32::try_from(superviseur).unwrap_or(0),
                        pillard,
                        origine,
                        vehicules: u32::try_from(vehicules).unwrap_or(0),
                        cible,
                        chez_moi,
                    }
                },
            )
            .collect(),
        nouvelles,
        hors_service,
    })
}

/// `GET /api/tchat` — les derniers messages de la planète du joueur.
pub async fn tchat(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<TchatPlanete>> {
    let (base_id, planete) = citoyen(&etat, &connecte).await?;
    Ok(Json(lire(&etat, base_id, &planete).await?))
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
    let muet: bool = sqlx::query_scalar(
        "select exists (select 1 from tchat_muets where planete = $1 and base_id = $2 \
                        and jusqu_a > now())",
    )
    .bind(&planete)
    .bind(base_id)
    .fetch_one(&mut *transaction)
    .await?;
    if muet {
        return Err(ErreurApi::Regle("muet".into()));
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
    sqlx::query("insert into tchat (planete, base_id, texte) values ($1, $2, $3)")
        .bind(&planete)
        .bind(base_id)
        .bind(&texte)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Json(lire(&etat, base_id, &planete).await?))
}

/// `POST /api/tchat/sourdine` — l'Ambassade rend un colon de la planète muet un temps (0 : levée).
pub async fn sourdine(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeSourdine>,
) -> Resultat<Json<TchatPlanete>> {
    if !SOURDINES_H.contains(&demande.heures) {
        return Err(ErreurApi::Invalide("heures"));
    }
    let cible = Uuid::parse_str(&demande.base).map_err(|_| ErreurApi::Invalide("base"))?;
    let (base_id, planete) = citoyen(&etat, &connecte).await?;
    if cible == base_id {
        return Err(ErreurApi::Invalide("base"));
    }
    let mut transaction = etat.base.begin().await?;
    crate::bases::elire(&mut transaction, &planete).await?;
    if !au_pouvoir(&mut transaction, &planete, base_id).await? {
        return Err(ErreurApi::Regle("pas_ambassadeur".into()));
    }
    let voisin: bool =
        sqlx::query_scalar("select exists (select 1 from bases where id = $1 and planete = $2)")
            .bind(cible)
            .bind(&planete)
            .fetch_one(&mut *transaction)
            .await?;
    if !voisin {
        return Err(ErreurApi::Invalide("base"));
    }
    if demande.heures == 0 {
        sqlx::query("delete from tchat_muets where planete = $1 and base_id = $2")
            .bind(&planete)
            .bind(cible)
            .execute(&mut *transaction)
            .await?;
    } else {
        sqlx::query(
            "insert into tchat_muets (planete, base_id, jusqu_a, par) \
             values ($1, $2, now() + make_interval(hours => $3), $4) \
             on conflict (planete, base_id) do update set jusqu_a = excluded.jusqu_a, \
             par = excluded.par",
        )
        .bind(&planete)
        .bind(cible)
        .bind(i32::try_from(demande.heures).unwrap_or(24))
        .bind(base_id)
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(Json(lire(&etat, base_id, &planete).await?))
}

/// Le pillard que l'alerte annonce (D809).
pub struct Signalement<'a> {
    pub planete: &'a str,
    pub superviseur: usize,
    pub pillard: &'a str,
    pub origine: &'a str,
    pub vehicules: usize,
    pub cible_id: Uuid,
    pub cible: &'a str,
    /// Le temps avant son arrivée, en secondes.
    pub dans_s: i64,
}

/// Un Superviseur donne l'alerte à toute la planète (D605, D809, Q-EXO4).
pub async fn alerter(connexion: &mut sqlx::PgConnection, s: &Signalement<'_>) -> Resultat<()> {
    sqlx::query(
        "insert into alertes_planete \
         (planete, superviseur, pillard, origine, vehicules, cible_id, cible, arrivee_le) \
         values ($1, $2, $3, $4, $5, $6, $7, now() + make_interval(secs => $8))",
    )
    .bind(s.planete)
    .bind(i32::try_from(s.superviseur).unwrap_or(0))
    .bind(s.pillard)
    .bind(s.origine)
    .bind(i32::try_from(s.vehicules).unwrap_or(0))
    .bind(s.cible_id)
    .bind(s.cible)
    .bind(s.dans_s.max(0) as f64)
    .execute(&mut *connexion)
    .await?;
    Ok(())
}

/// Le ménage du tchat : les messages de plus de 7 jours et les sourdines finies partent.
pub async fn menage(base: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("delete from tchat where envoye_le < now() - interval '7 days'")
        .execute(base)
        .await?;
    sqlx::query("delete from tchat_muets where jusqu_a < now()")
        .execute(base)
        .await?;
    sqlx::query("delete from alertes_planete where envoye_le < now() - interval '7 days'")
        .execute(base)
        .await?;
    sqlx::query("delete from nouvelles where paru_le < now() - interval '7 days'")
        .execute(base)
        .await?;
    sqlx::query("delete from sabotages where resolu and arrivee_le < now() - interval '30 days'")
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
