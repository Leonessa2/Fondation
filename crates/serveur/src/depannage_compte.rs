//! D2056 : jouer comme un joueur, pour le débloquer. Réservé aux comptes de `COMPTES_DEPANNAGE` (et d'administration, hors
//! production). L'accès dure une heure et se pose par-dessus la session de celui qui dépanne : sans elle, il ne vaut rien. Il ne
//! sert qu'à la partie : ni compte, ni messages privés, ni radio, ni rien qui touche un autre colon. Chaque accès reste écrit.

use axum::extract::{Request, State};
use axum::http::header::SET_COOKIE;
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use ts_rs::TS;

use crate::comptes::{
    a_un_depannage, cookie_depannage, limiter, nouveau_jeton, Connecte, FAIT, HEURE,
};
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

const DUREE_S: i64 = 3600;

/// Ce qu'on peut écrire en jouant comme un autre : sa partie, et reprendre ce qui est à lui.
const PERMIS: [&str; 14] = [
    "/base/action",
    "/demi-tour",
    "/interet/recuperer",
    "/butin/recuperer",
    "/depot/refuser",
    "/comptoir/retirer",
    "/prets/retirer",
    "/fret/annuler",
    "/fret/retirer",
    "/courses/annuler",
    "/courses/retirer",
    "/colis/deballer",
    "/prologue",
    "/depannage-compte/quitter",
];

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeDepannageCompte {
    pub pseudo: String,
}

/// `POST /api/depannage-compte` : la partie de ce colon s'ouvre.
pub async fn entrer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeDepannageCompte>,
) -> Resultat<Response> {
    if connecte.par.is_some() || !etat.config.depanne(&connecte.email) {
        return Err(ErreurApi::Introuvable);
    }
    limiter(
        &etat,
        format!("depannage:{}", connecte.compte_id),
        30,
        HEURE,
    )?;
    let mut t = etat.base.begin().await?;
    let id = crate::moderation::vise(&mut t, &etat, &demande.pseudo).await?;
    let (jeton, empreinte) = nouveau_jeton()?;
    sqlx::query("delete from acces_depannage where par = $1")
        .bind(connecte.compte_id)
        .execute(&mut *t)
        .await?;
    sqlx::query(
        "insert into acces_depannage (jeton_hash, compte_id, par, expire_le) \
         values ($1, $2, $3, now() + make_interval(secs => $4))",
    )
    .bind(empreinte)
    .bind(id)
    .bind(connecte.compte_id)
    .bind(DUREE_S as f64)
    .execute(&mut *t)
    .await?;
    sqlx::query("insert into moderation (compte_id, par, geste) values ($1, $2, 'depanner')")
        .bind(id)
        .bind(connecte.compte_id)
        .execute(&mut *t)
        .await?;
    t.commit().await?;
    let cookie = cookie_depannage(&etat, &jeton, DUREE_S);
    Ok(([(SET_COOKIE, cookie)], Json(FAIT)).into_response())
}

/// `POST /api/depannage-compte/quitter` : chacun retrouve sa partie.
pub async fn quitter(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Response> {
    if let Some((par, _)) = connecte.par {
        sqlx::query("delete from acces_depannage where par = $1")
            .bind(par)
            .execute(&etat.base)
            .await?;
    }
    let cookie = cookie_depannage(&etat, "", 0);
    Ok(([(SET_COOKIE, cookie)], Json(FAIT)).into_response())
}

/// En jouant comme un autre, tout ce qui n'est pas dans la liste se refuse.
pub async fn garder(State(etat): State<Etat>, requete: Request, suite: Next) -> Response {
    let chemin = requete.uri().path();
    let lecture = matches!(*requete.method(), Method::GET | Method::HEAD);
    let permis = if lecture {
        !matches!(chemin, "/alertes" | "/alertes/cle")
    } else {
        PERMIS.contains(&chemin)
    };
    if !permis && a_un_depannage(&etat, requete.headers()) {
        return ErreurApi::Refuse("depannage").into_response();
    }
    suite.run(requete).await
}
