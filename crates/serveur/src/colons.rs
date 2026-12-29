//! Un autre colon, vu par les joueurs (D1444) : la part publique de son dossier, et le signalement d'un de ses messages.

use axum::extract::{Path, State};
use axum::Json;
use moteur::capitale::HautFait;
use moteur::faits::FaitsArmes;
use moteur::types::Ligue;
use moteur::vue::Grade;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bases::{citoyen, lire_etat};
use crate::comptes::{limiter, Connecte, Fait, FAIT, HEURE};
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Ce que tout colon peut lire d'un autre : rien d'autre ne sort du serveur (ni TX, ni base, ni casier).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct DossierPublic {
    pub pseudo: String,
    pub grade: Grade,
    pub ligue: Option<Ligue>,
    pub faits: FaitsArmes,
    /// D1740 : ses derniers badges (six au plus, Q-D1), et combien il en a.
    pub badges: Vec<BadgePublic>,
    pub badges_total: usize,
}

/// Un badge d'un autre colon. Un badge caché que le lecteur n'a pas lui-même se tait : « mystere » (Q-BAD3).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct BadgePublic {
    pub id: String,
    pub niveau: u8,
}

/// Les badges montrés dans le dossier public (Q-D1).
const BADGES_MONTRES: usize = 6;

fn badges_publics(siens: &[HautFait], miens: &[HautFait]) -> Vec<BadgePublic> {
    let fiches = &moteur::donnees::donnees().capitale.hauts_faits;
    siens
        .iter()
        .rev()
        .take(BADGES_MONTRES)
        .map(|h| {
            let cache = fiches.iter().any(|f| f.id == h.id && f.cache);
            let tu = cache && !miens.iter().any(|m| m.id == h.id);
            BadgePublic {
                id: if tu { "mystere".into() } else { h.id.clone() },
                niveau: h.niveau,
            }
        })
        .collect()
}

/// `GET /api/colons/{pseudo}` — le dossier public d'un colon.
pub async fn dossier(
    State(etat): State<Etat>,
    connecte: Connecte,
    Path(pseudo): Path<String>,
) -> Resultat<Json<DossierPublic>> {
    limiter(&etat, format!("colon:{}", connecte.compte_id), 300, HEURE)?;
    let (pseudo, texte): (String, String) = sqlx::query_as(
        "select c.pseudo, b.etat::text from comptes c join bases b on b.compte_id = c.id \
         where lower(c.pseudo) = lower($1)",
    )
    .bind(&pseudo)
    .fetch_optional(&etat.base)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let mut base = lire_etat(&texte)?;
    moteur::faits::reprendre(&mut base);
    let miens: Option<String> = sqlx::query_scalar(
        "select coalesce(etat->'hauts_faits', '[]'::jsonb)::text from bases where compte_id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&etat.base)
    .await?;
    let miens = lire_badges(miens.as_deref().unwrap_or("[]"))?;
    Ok(Json(DossierPublic {
        badges: badges_publics(&base.hauts_faits, &miens),
        badges_total: base.hauts_faits.len(),
        pseudo,
        grade: moteur::vue::grade(&base),
        ligue: base.ligue,
        faits: base.faits_armes.unwrap_or_default(),
    }))
}

fn lire_badges(texte: &str) -> Resultat<Vec<HautFait>> {
    serde_json::from_str(texte).map_err(|e| {
        tracing::error!("badges illisibles : {e}");
        ErreurApi::Interne
    })
}

/// D1740 : un colon et ses badges, pour le panneau d'essai.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ColonBadges {
    pub pseudo: String,
    pub planete: String,
    pub badges: Vec<HautFait>,
}

/// D1740 : tous les colons du serveur qui ont une base, par pseudo.
pub(crate) async fn avec_badges(connexion: &mut sqlx::PgConnection) -> Resultat<Vec<ColonBadges>> {
    let lignes: Vec<(String, String, String)> = sqlx::query_as(
        "select c.pseudo, b.planete, coalesce(b.etat->'hauts_faits', '[]'::jsonb)::text \
         from comptes c join bases b on b.compte_id = c.id order by lower(c.pseudo)",
    )
    .fetch_all(&mut *connexion)
    .await?;
    lignes
        .into_iter()
        .map(|(pseudo, planete, badges)| {
            Ok(ColonBadges {
                pseudo,
                planete,
                badges: lire_badges(&badges)?,
            })
        })
        .collect()
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeSignalement {
    /// Le message du tchat ; son texte est relu par le serveur, jamais donné par le joueur.
    #[ts(type = "number")]
    pub message: i64,
}

/// `POST /api/signaler` — signale un message que le joueur a pu lire (sa planète ou sa ligue) ; deux fois compte une.
pub async fn signaler(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeSignalement>,
) -> Resultat<Json<Fait>> {
    limiter(&etat, format!("signaler:{}", connecte.compte_id), 20, HEURE)?;
    let (base_id, planete) = citoyen(&etat, &connecte).await?;
    let faites = sqlx::query(
        "insert into signalements (auteur, vise, message, planete, texte, envoye_le) \
         select $1, b.compte_id, t.id, t.planete, t.texte, t.envoye_le \
         from tchat t join bases b on b.id = t.base_id \
         where t.id = $2 and b.compte_id <> $1 \
           and (t.pour = $4 or (t.pour is null \
                and ((t.ligue is null and t.planete = $3) \
                     or t.ligue = (select etat->>'ligue' from bases where id = $4)))) \
         on conflict (auteur, message) do update set texte = excluded.texte",
    )
    .bind(connecte.compte_id)
    .bind(demande.message)
    .bind(&planete)
    .bind(base_id)
    .execute(&etat.base)
    .await?
    .rows_affected();
    if faites == 0 {
        return Err(ErreurApi::Introuvable);
    }
    Ok(Json(FAIT))
}

/// Un message signalé, pas encore classé, tel que le panneau admin le montre.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Signalement {
    /// Le message du tchat.
    #[ts(type = "number")]
    pub message: i64,
    pub vise: String,
    pub planete: String,
    pub texte: String,
    #[ts(type = "number")]
    pub envoye_le: i64,
    /// Qui l'a signalé.
    pub auteurs: Vec<String>,
}

/// Les messages signalés à lire, le plus récent d'abord.
pub(crate) async fn ouverts(connexion: &mut sqlx::PgConnection) -> Resultat<Vec<Signalement>> {
    type Ligne = (i64, String, String, String, i64, Vec<String>);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select s.message, v.pseudo, s.planete, s.texte, extract(epoch from s.envoye_le)::bigint, \
         array_agg(a.pseudo order by s.signale_le) \
         from signalements s join comptes v on v.id = s.vise join comptes a on a.id = s.auteur \
         where s.classe_le is null \
         group by s.message, v.pseudo, s.planete, s.texte, s.envoye_le \
         order by max(s.signale_le) desc limit 100",
    )
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .map(
            |(message, vise, planete, texte, envoye_le, auteurs)| Signalement {
                message,
                vise,
                planete,
                texte,
                envoye_le,
                auteurs,
            },
        )
        .collect())
}

/// Classe un message signalé : il quitte la liste.
pub(crate) async fn classer(connexion: &mut sqlx::PgConnection, message: i64) -> Resultat<()> {
    sqlx::query(
        "update signalements set classe_le = now() where message = $1 and classe_le is null",
    )
    .bind(message)
    .execute(&mut *connexion)
    .await?;
    Ok(())
}

/// Les signalements s'effacent au bout de 90 jours.
pub async fn menage(base: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("delete from signalements where signale_le < now() - interval '90 days'")
        .execute(base)
        .await?;
    Ok(())
}
