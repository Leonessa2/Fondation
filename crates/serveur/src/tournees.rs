//! D1859 : le carnet de l'État et les tournées du train, côté serveur. Tout se calcule dans `moteur::tournees` ; le serveur sait
//! les vrais besoins de l'État (ses stocks, l'état de ses Superviseurs, l'exotique des Métropoles), prend ses marchandises au
//! départ et verse le péage.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::tournees::{self, GesteTournee};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bases::{enregistrer, ma_base, regle, MaBase, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::raids::LigneBase;
use moteur::actions::Refus;

/// Faire partir le train en tournée : ses gestes, dans l'ordre.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeDepartTournee {
    pub gestes: Vec<GesteTournee>,
    /// D1862 : l'escorte choisie, au prix affiché.
    #[serde(default)]
    #[ts(optional)]
    pub escorte: Option<ChoixEscorte>,
}

/// D1862 : la flotte d'un Support, et la part de la paie qu'il demande.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct ChoixEscorte {
    pub base: String,
    pub flotte: usize,
    pub part_pct: f64,
}

/// D1862 : une flotte offerte pour escorter un train.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct OffreEscorte {
    pub base: String,
    pub flotte: usize,
    pub part_pct: f64,
    /// Ses véhicules armés, et leur état moyen.
    pub vehicules: usize,
    pub etat_pct: f64,
}

/// `GET /api/escortes` — les escortes offertes sur la planète, pour un Logistic.
pub async fn escortes(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<Vec<OffreEscorte>>> {
    let mut c = etat.base.acquire().await?;
    let mut offres = Vec::new();
    let Some(moi) = crate::etats_lus::du_joueur(&mut c, connecte.compte_id).await? else {
        return Ok(Json(offres));
    };
    if moi.etat.ligue != Some(moteur::types::Ligue::Logistic) {
        return Ok(Json(offres));
    }
    let d = donnees_de(&moi.planete);
    for s in crate::etats_lus::colonies(&mut c, Some(&moi.planete)).await? {
        // Un état lu sans avancer l'heure suffit : la flotte est à la base, et le départ revérifie tout.
        for (flotte, f) in s.etat.flottes.iter().enumerate() {
            let Some(e) = f.escorte.as_ref().filter(|e| e.fin.is_none()) else {
                continue;
            };
            if s.id == moi.id || moteur::escortes::prete(d, &s.etat, f).is_err() {
                continue;
            }
            let armes = moteur::combat::combattants(d, f);
            let etats: f64 = armes
                .iter()
                .map(|&i| 100.0 - f.vaisseaux[i].degats_pct)
                .sum();
            offres.push(OffreEscorte {
                base: s.nom.clone(),
                flotte,
                part_pct: e.part_pct,
                vehicules: armes.len(),
                etat_pct: etats / armes.len().max(1) as f64,
            });
        }
    }
    offres.sort_by(|a, b| {
        a.part_pct
            .total_cmp(&b.part_pct)
            .then(b.vehicules.cmp(&a.vehicules))
    });
    Ok(Json(offres))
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
    // D1862 : sa base et celle de l'escorte, toujours verrouillées dans le même ordre.
    let lignes: Vec<LigneBase> = match &demande.escorte {
        Some(e) => sqlx::query_as(
            "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
                 from bases where compte_id = $1 or nom = $2 order by id for update",
        )
        .bind(connecte.compte_id)
        .bind(&e.base)
        .fetch_all(&mut *transaction)
        .await?,
        None => Vec::new(),
    };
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
    if let Some(choix) = &demande.escorte {
        let ligne = lignes
            .iter()
            .find(|l| l.2 == choix.base && l.0 != moi.id && l.3 == moi.planete)
            .ok_or_else(|| regle(Refus::EscortePartie))?;
        let mut support = crate::bases::lire_etat(&ligne.4)?;
        moteur::temps::avancer_avec(d, &mut support, moi.instant);
        let tournee = moi
            .etat
            .tournee
            .as_mut()
            .ok_or_else(|| regle(Refus::DemandeInvalide))?;
        moteur::escortes::accompagner(
            d,
            (tournee, &moi.nom),
            (&mut support, &ligne.0.to_string(), &ligne.2),
            (choix.flotte, choix.part_pct),
        )
        .map_err(regle)?;
        enregistrer(&mut transaction, ligne.0, &support).await?;
    }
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
