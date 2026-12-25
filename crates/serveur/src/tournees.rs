//! D1859 : le carnet de l'État et les tournées du train, côté serveur. Tout se calcule dans `moteur::tournees` ; le serveur sait
//! les vrais besoins de l'État (ses stocks, l'état de ses Superviseurs, l'exotique des Métropoles), prend ses marchandises au
//! départ et verse le péage.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::tournees::{self, GesteTournee};
use serde::Deserialize;
use ts_rs::TS;

use crate::bases::{enregistrer, ma_base, regle, MaBase, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Faire partir le train en tournée : ses gestes, dans l'ordre.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeDepartTournee {
    pub gestes: Vec<GesteTournee>,
}

/// Remet le carnet de ce Logistic à jour avec les besoins de l'État à cette heure. Rend les Superviseurs sans ligne ouverte.
async fn completer(c: &mut sqlx::PgConnection, moi: &mut MaBase) -> Resultat<Vec<usize>> {
    let d = donnees_de(&moi.planete);
    let lignes = crate::lignes::lire(&mut *c, d, &moi.planete, moi.instant).await?;
    let coupes: Vec<usize> = (0..lignes.ouvertes.len())
        .filter(|&k| lignes.ouvertes[k] == 0)
        .collect();
    let reseau = crate::trains_etat::lire(&mut *c, &moi.planete, moi.instant, true).await?;
    let besoins = tournees::besoins(
        d,
        &reseau,
        &lignes.pct,
        &moi.etat.stocks_exotiques,
        moi.instant,
    );
    tournees::completer(d, &mut moi.etat, &besoins, &coupes, moi.instant);
    Ok(coupes)
}

fn limiter(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    let cle = format!("tournees:{}", connecte.compte_id);
    if etat.limites.autoriser(&cle, 60, Duration::from_secs(60)) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

/// `POST /api/tournees/carnet` — le Logistic ouvre sa Gare : son carnet de demandes, à jour.
pub async fn carnet(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let avant = moi.etat.carnet_fret.clone();
    completer(&mut transaction, &mut moi).await?;
    if moi.etat.carnet_fret != avant {
        enregistrer(&mut transaction, moi.id, &moi.etat).await?;
        transaction.commit().await?;
    }
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/tournees/partir` — le train part en tournée. Une demande dont le besoin vient de disparaître n'est plus au
/// carnet : la tournée est refusée, et l'écran le relit.
pub async fn partir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeDepartTournee>,
) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = donnees_de(&moi.planete);
    let coupes = completer(&mut transaction, &mut moi).await?;
    let plan =
        tournees::partir(d, &mut moi.etat, &demande.gestes, &coupes, moi.instant).map_err(regle)?;
    crate::lignes::verser_peage(
        &mut transaction,
        d,
        &moi.planete,
        &plan.peages,
        plan.peage_tx,
    )
    .await?;
    if let Some(tournee) = &moi.etat.tournee {
        let (mut reseau, mut garde) =
            crate::trains_etat::lire_pour_ecrire(&mut transaction, &moi.planete, moi.instant)
                .await?;
        let lignes = tournees::charger(&mut reseau, &moi.id.to_string(), tournee);
        crate::trains_etat::ecrire_changes(&mut transaction, &moi.planete, &reseau, &mut garde)
            .await?;
        crate::trains_etat::inscrire(&mut transaction, &moi.planete, &lignes).await?;
        let partis = tournees::exotiques(d, tournee);
        crate::bases::ajouter_ventes_exotiques(&mut transaction, d, &partis, moi.instant).await?;
    }
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}
