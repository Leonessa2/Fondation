//! D2049 : la modération, ouverte aussi en production, à part des outils d'essai. Les comptes de `COMPTES_MODERATION` lisent les
//! messages signalés (D1444), en retirent un, privent un colon de parole, suspendent son compte ou changent son pseudo. Ils ne
//! touchent à rien d'autre dans la partie, et ne peuvent rien contre un autre modérateur. Chaque geste reste écrit.

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::colons::Signalement;
use crate::comptes::{limiter, verifier_pseudo, Connecte, HEURE};
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::surveillance::PaireSuspecte;

/// Au-delà, c'est pour toujours.
const JOURS_MAX: i32 = 36_500;

/// Un colon privé de parole ou suspendu en ce moment.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Sanctionne {
    pub pseudo: String,
    /// Jusqu'à quand il se tait, et jusqu'à quand son compte est suspendu (secondes).
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muet: Option<i64>,
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspendu: Option<i64>,
}

/// Un geste de modération passé.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct GestePasse {
    #[ts(type = "number")]
    pub instant: i64,
    pub pseudo: String,
    pub par: String,
    pub geste: String,
    pub detail: String,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct PageModeration {
    pub signalements: Vec<Signalement>,
    pub sanctionnes: Vec<Sanctionne>,
    pub gestes: Vec<GestePasse>,
    /// D2055 : les comptes liés et les échanges suspects.
    pub paires: Vec<PaireSuspecte>,
    /// D2056 : il peut jouer comme un joueur.
    pub depanne: bool,
}

#[derive(Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GesteModeration {
    /// Un message signalé est lu : il quitte la liste.
    Classer {
        #[ts(type = "number")]
        message: i64,
    },
    /// Le message signalé disparaît du tchat, et quitte la liste.
    Retirer {
        #[ts(type = "number")]
        message: i64,
    },
    /// Le colon ne parle plus pendant ces jours (0 : il parle de nouveau).
    Taire { pseudo: String, jours: i32 },
    /// Son compte est fermé pendant ces jours (0 : il rouvre).
    Suspendre { pseudo: String, jours: i32 },
    /// D2055 : deux comptes regardés, rien à leur reprocher : la paire se tait trente jours.
    Innocenter { a: String, b: String },
    /// Un pseudo à changer.
    Renommer { pseudo: String, nouveau: String },
}

fn autoriser(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    if etat.config.modere(&connecte.email) {
        Ok(())
    } else {
        Err(ErreurApi::Introuvable)
    }
}

/// `GET /api/moderation`
pub async fn lire(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<PageModeration>> {
    autoriser(&etat, &connecte)?;
    Ok(Json(page(&etat, &connecte).await?))
}

async fn page(etat: &Etat, connecte: &Connecte) -> Resultat<PageModeration> {
    let mut c = etat.base.acquire().await?;
    let sanctionnes: Vec<(String, Option<i64>, Option<i64>)> = sqlx::query_as(
        "select pseudo, \
         case when muet_jusqu_a > now() then extract(epoch from muet_jusqu_a)::bigint end, \
         case when suspendu_jusqu_a > now() then extract(epoch from suspendu_jusqu_a)::bigint end \
         from comptes where muet_jusqu_a > now() or suspendu_jusqu_a > now() order by lower(pseudo)",
    )
    .fetch_all(&mut *c)
    .await?;
    let gestes: Vec<(i64, String, String, String, String)> = sqlx::query_as(
        "select extract(epoch from m.fait_le)::bigint, c.pseudo, coalesce(p.pseudo, ''), m.geste, m.detail \
         from moderation m join comptes c on c.id = m.compte_id left join comptes p on p.id = m.par \
         order by m.id desc limit 50",
    )
    .fetch_all(&mut *c)
    .await?;
    Ok(PageModeration {
        signalements: crate::colons::ouverts(&mut c).await?,
        paires: crate::surveillance::paires(&mut c).await?,
        depanne: etat.config.depanne(&connecte.email),
        sanctionnes: sanctionnes
            .into_iter()
            .map(|(pseudo, muet, suspendu)| Sanctionne {
                pseudo,
                muet,
                suspendu,
            })
            .collect(),
        gestes: gestes
            .into_iter()
            .map(|(instant, pseudo, par, geste, detail)| GestePasse {
                instant,
                pseudo,
                par,
                geste,
                detail,
            })
            .collect(),
    })
}

/// Le compte visé, verrouillé ; jamais celui d'un modérateur.
pub(crate) async fn vise(c: &mut sqlx::PgConnection, etat: &Etat, pseudo: &str) -> Resultat<Uuid> {
    let (id, email): (Uuid, String) =
        sqlx::query_as("select id, email from comptes where lower(pseudo) = lower($1) for update")
            .bind(pseudo.trim())
            .fetch_optional(&mut *c)
            .await?
            .ok_or(ErreurApi::Invalide("colon_inconnu"))?;
    if etat.config.modere(&email) || etat.config.depanne(&email) {
        return Err(ErreurApi::Refuse("moderateur"));
    }
    Ok(id)
}

fn jours(n: i32) -> Resultat<i32> {
    if (0..=JOURS_MAX).contains(&n) {
        Ok(n)
    } else {
        Err(ErreurApi::Invalide("jours"))
    }
}

/// `POST /api/moderation` — un geste, puis la page à jour.
pub async fn agir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(geste): Json<GesteModeration>,
) -> Resultat<Json<PageModeration>> {
    autoriser(&etat, &connecte)?;
    limiter(
        &etat,
        format!("moderation:{}", connecte.compte_id),
        300,
        HEURE,
    )?;
    let mut t = etat.base.begin().await?;
    let note: Option<(Uuid, &str, String)> = match geste {
        GesteModeration::Classer { message } => {
            crate::colons::classer(&mut t, message).await?;
            None
        }
        GesteModeration::Retirer { message } => {
            let qui: Option<(Uuid, String)> =
                sqlx::query_as("select vise, texte from signalements where message = $1 limit 1")
                    .bind(message)
                    .fetch_optional(&mut *t)
                    .await?;
            let (id, texte) = qui.ok_or(ErreurApi::Introuvable)?;
            sqlx::query("delete from tchat where id = $1")
                .bind(message)
                .execute(&mut *t)
                .await?;
            crate::colons::classer(&mut t, message).await?;
            Some((id, "retirer", texte))
        }
        GesteModeration::Taire { pseudo, jours: n } => {
            let id = vise(&mut t, &etat, &pseudo).await?;
            sqlx::query(
                "update comptes set muet_jusqu_a = case when $2 > 0 then now() + make_interval(days => $2) end where id = $1",
            )
            .bind(id)
            .bind(jours(n)?)
            .execute(&mut *t)
            .await?;
            Some((id, "taire", n.to_string()))
        }
        GesteModeration::Suspendre { pseudo, jours: n } => {
            let id = vise(&mut t, &etat, &pseudo).await?;
            sqlx::query(
                "update comptes set suspendu_jusqu_a = case when $2 > 0 then now() + make_interval(days => $2) end where id = $1",
            )
            .bind(id)
            .bind(jours(n)?)
            .execute(&mut *t)
            .await?;
            // Partout où il est connecté, il ne l'est plus.
            if n > 0 {
                sqlx::query("delete from sessions where compte_id = $1")
                    .bind(id)
                    .execute(&mut *t)
                    .await?;
            }
            Some((id, "suspendre", n.to_string()))
        }
        GesteModeration::Innocenter { a, b } => {
            let fait = sqlx::query(
                "insert into paires_vues (a, b) select least(x.id, y.id), greatest(x.id, y.id) from comptes x, comptes y \
                 where lower(x.pseudo) = lower($1) and lower(y.pseudo) = lower($2) and x.id <> y.id \
                 on conflict (a, b) do update set vue_le = now()",
            )
            .bind(a.trim())
            .bind(b.trim())
            .execute(&mut *t)
            .await?;
            if fait.rows_affected() == 0 {
                return Err(ErreurApi::Invalide("colon_inconnu"));
            }
            None
        }
        GesteModeration::Renommer { pseudo, nouveau } => {
            let id = vise(&mut t, &etat, &pseudo).await?;
            let nouveau = verifier_pseudo(&nouveau)?;
            let ancien = renommer(&mut t, id, &nouveau).await?;
            Some((id, "renommer", format!("{ancien} → {nouveau}")))
        }
    };
    if let Some((id, geste, detail)) = note {
        sqlx::query(
            "insert into moderation (compte_id, par, geste, detail) values ($1, $2, $3, $4)",
        )
        .bind(id)
        .bind(connecte.compte_id)
        .bind(geste)
        .bind(detail)
        .execute(&mut *t)
        .await?;
    }
    t.commit().await?;
    Ok(Json(page(&etat, &connecte).await?))
}

/// Le nouveau pseudo, et la base qui portait l'ancien dans son nom. Rend l'ancien.
async fn renommer(c: &mut sqlx::PgConnection, id: Uuid, nouveau: &str) -> Resultat<String> {
    let ancien: String = sqlx::query_scalar("select pseudo from comptes where id = $1")
        .bind(id)
        .fetch_one(&mut *c)
        .await?;
    sqlx::query("update comptes set pseudo = $2 where id = $1")
        .bind(id)
        .bind(nouveau)
        .execute(&mut *c)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(d) if d.is_unique_violation() => {
                ErreurApi::Conflit("pseudo_pris")
            }
            _ => e.into(),
        })?;
    let (avant, apres) = (
        crate::bases::nom_de_base(&ancien),
        crate::bases::nom_de_base(nouveau),
    );
    for requete in [
        "update bases set nom = $2 where nom = $1",
        "update nouvelles set pillard = $2 where pillard = $1",
        "update nouvelles set defenseur = $2 where defenseur = $1",
        "update gestes_operation set contre = $2 where contre = $1",
    ] {
        sqlx::query(requete)
            .bind(&avant)
            .bind(&apres)
            .execute(&mut *c)
            .await?;
    }
    Ok(ancien)
}
