//! D2050 : sur une planète perdue (D847), la partie continue ailleurs. `POST /api/exode` évacue la colonie vers une planète
//! encore debout qui a de la place : le joueur garde ses biens (`moteur::exode`).

use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use sqlx::PgConnection;
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{enregistrer, ma_base, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::suppression::{perdre_les_colis_portes, rendre_les_flottes, rendre_les_hordes, Echec};

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeExode {
    pub planete: String,
}

pub async fn partir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeExode>,
) -> Resultat<Json<ReponseBase>> {
    // Les combats dont l'heure est venue se jouent d'abord.
    crate::raids::resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    let c = &mut *transaction;
    let (id, ancienne): (Uuid, String) =
        sqlx::query_as("select id, planete from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *c)
            .await?
            .ok_or(ErreurApi::Introuvable)?;
    if crate::essaims::perdue(&mut *c, &ancienne).await?.is_none() {
        return Err(ErreurApi::Regle("planete_debout".into()));
    }
    // Les flottes des autres d'abord : les raids se verrouillent avant les bases, comme partout.
    let instant = match rendre_les_flottes(&mut *c, id).await {
        Ok(Some(instant)) => instant,
        Ok(None) => return Err(ErreurApi::Conflit("reessayer")),
        Err(Echec::Sql(e)) => return Err(e.into()),
        Err(Echec::Api(e)) => return Err(e),
    };
    quitter(&mut *c, id, connecte.compte_id, instant)
        .await
        .map_err(|e| match e {
            Echec::Sql(e) => e.into(),
            Echec::Api(e) => e,
        })?;
    crate::peuplement::verrouiller_places(&mut *c).await?;
    if !crate::peuplement::ouvertes(&mut *c)
        .await?
        .contains(&demande.planete)
    {
        return Err(ErreurApi::Refuse("planete_pleine"));
    }
    let lieu = crate::peuplement::prendre_place(&mut *c, &demande.planete, None)
        .await?
        .ok_or(ErreurApi::Refuse("planete_pleine"))?;
    let mut moi = ma_base(&mut *c, connecte.compte_id).await?;
    // Ce qu'il vendait au Comptoir de l'ancienne planète repart avec lui.
    let invendus: Vec<(String, f64)> = sqlx::query_as(
        "delete from comptoir_annonces where base_id = $1 returning objet, quantite",
    )
    .bind(id)
    .fetch_all(&mut *c)
    .await?;
    for (objet, quantite) in invendus {
        moi.etat.ajouter(&objet, quantite);
    }
    moteur::exode::partir(&mut moi.etat, &demande.planete, lieu, moi.instant);
    for requete in [
        "update bases set planete = $2 where id = $1",
        "update offres_pret set planete = $2 where preteur = $1",
        "update comptes set planete = $2 where id = (select compte_id from bases where id = $1)",
    ] {
        sqlx::query(requete)
            .bind(id)
            .bind(&demande.planete)
            .execute(&mut *c)
            .await?;
    }
    enregistrer(&mut *c, id, &moi.etat).await?;
    transaction.commit().await?;
    moi.planete = demande.planete;
    Ok(moi.reponse(&etat, &connecte))
}

/// Ce que ses flottes faisaient au loin, et ce qui venait vers sa base : tout s'arrête.
async fn quitter(
    c: &mut PgConnection,
    id: Uuid,
    compte_id: Uuid,
    instant: i64,
) -> Result<(), Echec> {
    rendre_les_hordes(&mut *c, compte_id, instant).await?;
    perdre_les_colis_portes(&mut *c, id, instant).await?;
    for requete in [
        "delete from interceptions where intercepteur = $1 and not resolu",
        "delete from raids where (attaquant = $1 or cible = $1) and not resolu",
        "delete from sabotages where attaquant = $1 and not resolu",
        "delete from tirs where not resolu and (tireur = $1 or cible = $1::text)",
        "delete from couvertures where couvreur = $1 or cible = $1",
        "delete from soutiens where couvreur = $1",
        "delete from trains where cible = $1",
    ] {
        sqlx::query(requete).bind(id).execute(&mut *c).await?;
    }
    Ok(())
}
