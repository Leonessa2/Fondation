//! Les prêts des Traders (D985). Le Trader met une offre (montant, taux jamais nul, durée) : le montant quitte sa base.
//! Un colon de la même planète la prend en entier ; le prêt vit dans sa base ([`moteur::prets`]) et ce qu'il rembourse
//! s'y cumule (`versements_traders`). [`enregistrer`](crate::bases::enregistrer) le recopie dans `prets_traders`, et
//! [`payer`] le verse au prêteur quand sa base se charge : chaque TX n'est payé qu'une fois.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::actions::Refus;
use moteur::etat::EtatBase;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{enregistrer, ma_base, regle, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Une offre de prêt d'un Trader, telle que la voit un colon de la planète.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct OffrePret {
    #[ts(type = "number")]
    pub id: i64,
    pub preteur: String,
    #[ts(type = "number")]
    pub montant_tx: i64,
    pub taux_pct: f64,
    pub jours: i32,
    /// L'offre est celle du joueur.
    pub mienne: bool,
}

/// Un prêt qu'un Trader a accordé, vu par lui.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PretAccorde {
    pub emprunteur: String,
    #[ts(type = "number")]
    pub montant_tx: i64,
    pub taux_pct: f64,
    pub jours: i32,
    #[ts(type = "number")]
    pub verse_tx: i64,
}

/// `GET /api/prets` : les offres de la planète et, pour un Trader, les prêts qu'il a accordés.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Prets {
    pub offres: Vec<OffrePret>,
    pub accordes: Vec<PretAccorde>,
}

/// Mettre une offre (Trader).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeOffre {
    #[ts(type = "number")]
    pub montant_tx: i64,
    pub taux_pct: f64,
    pub jours: u32,
}

/// Prendre ou retirer une offre.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandePret {
    #[ts(type = "number")]
    pub offre: i64,
}

fn limiter(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    let cle = format!("prets:{}", connecte.compte_id);
    if etat.limites.autoriser(&cle, 20, Duration::from_secs(60)) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

pub async fn lister(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Prets>> {
    let mut c = etat.base.acquire().await?;
    let moi: Option<(Uuid, String)> =
        sqlx::query_as("select id, planete from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *c)
            .await?;
    let (id, planete) = moi.ok_or(ErreurApi::Introuvable)?;
    let offres: Vec<(i64, Uuid, String, i64, f64, i32)> = sqlx::query_as(
        "select o.id, o.preteur, b.nom, o.montant_tx, o.taux_pct, o.jours from offres_pret o \
         join bases b on b.id = o.preteur where o.planete = $1 order by o.taux_pct, o.id",
    )
    .bind(&planete)
    .fetch_all(&mut *c)
    .await?;
    let accordes: Vec<(String, i64, f64, i32, i64)> = sqlx::query_as(
        "select b.nom, p.montant_tx, p.taux_pct, p.jours, p.verse_tx from prets_traders p \
         join bases b on b.id = p.emprunteur where p.preteur = $1 order by p.cree_le desc limit 50",
    )
    .bind(id)
    .fetch_all(&mut *c)
    .await?;
    Ok(Json(Prets {
        offres: offres
            .into_iter()
            .map(|(o, preteur, nom, montant_tx, taux_pct, jours)| OffrePret {
                id: o,
                preteur: nom,
                montant_tx,
                taux_pct,
                jours,
                mienne: preteur == id,
            })
            .collect(),
        accordes: accordes
            .into_iter()
            .map(
                |(emprunteur, montant_tx, taux_pct, jours, verse_tx)| PretAccorde {
                    emprunteur,
                    montant_tx,
                    taux_pct,
                    jours,
                    verse_tx,
                },
            )
            .collect(),
    }))
}

/// `POST /api/prets/offrir` : un Trader met une offre ; le montant quitte sa base.
pub async fn offrir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeOffre>,
) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moi.etat.donnees();
    if !moi.etat.installe(moteur::types::IdBatiment::Bourse) {
        return Err(regle(Refus::PasInstalle));
    }
    let ouvertes: i64 = sqlx::query_scalar("select count(*) from offres_pret where preteur = $1")
        .bind(moi.id)
        .fetch_one(&mut *transaction)
        .await?;
    if ouvertes as usize >= d.capitale.prets.trader_offres_max {
        return Err(regle(Refus::PlusDePlace));
    }
    moteur::prets::preter(
        d,
        &mut moi.etat,
        demande.montant_tx,
        demande.taux_pct,
        demande.jours,
    )
    .map_err(regle)?;
    // D996 : à l'historique de la Bourse.
    moteur::bourse::noter(
        d,
        &mut moi.etat,
        moteur::bourse::GesteBourse {
            taux_pct: Some(demande.taux_pct),
            jours: Some(demande.jours),
            ..moteur::bourse::GesteBourse::simple(
                moi.instant,
                moteur::bourse::GenreGeste::PretOffert,
                demande.montant_tx,
            )
        },
    );
    sqlx::query(
        "insert into offres_pret (preteur, planete, montant_tx, taux_pct, jours) values ($1, $2, $3, $4, $5)",
    )
    .bind(moi.id)
    .bind(&moi.planete)
    .bind(demande.montant_tx)
    .bind(demande.taux_pct)
    .bind(demande.jours as i32)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/prets/retirer` : le Trader reprend une offre que personne n'a prise.
pub async fn retirer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandePret>,
) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let montant: Option<i64> = sqlx::query_scalar(
        "delete from offres_pret where id = $1 and preteur = $2 returning montant_tx",
    )
    .bind(demande.offre)
    .bind(moi.id)
    .fetch_optional(&mut *transaction)
    .await?;
    let montant = montant.ok_or_else(|| regle(Refus::AnnoncePartie))?;
    moi.etat.tx += montant;
    let d = moi.etat.donnees();
    moteur::bourse::noter(
        d,
        &mut moi.etat,
        moteur::bourse::GesteBourse::simple(
            moi.instant,
            moteur::bourse::GenreGeste::PretRetire,
            montant,
        ),
    );
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/prets/emprunter` : un colon de la planète prend une offre en entier.
pub async fn emprunter(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandePret>,
) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let prise: Option<(Uuid, i64, f64, i32)> = sqlx::query_as(
        "delete from offres_pret where id = $1 and planete = $2 and preteur <> $3 \
         returning preteur, montant_tx, taux_pct, jours",
    )
    .bind(demande.offre)
    .bind(&moi.planete)
    .bind(moi.id)
    .fetch_optional(&mut *transaction)
    .await?;
    let (preteur, montant, taux, jours) = prise.ok_or_else(|| regle(Refus::AnnoncePartie))?;
    let nom: String = sqlx::query_scalar("select nom from bases where id = $1")
        .bind(preteur)
        .fetch_one(&mut *transaction)
        .await?;
    moteur::prets::emprunter_trader(
        &mut moi.etat,
        &nom,
        demande.offre,
        montant,
        taux,
        jours.max(1) as u32,
        moi.instant,
    );
    sqlx::query(
        "insert into prets_traders (offre, preteur, emprunteur, montant_tx, taux_pct, jours) \
         values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(demande.offre)
    .bind(preteur)
    .bind(moi.id)
    .bind(montant)
    .bind(taux)
    .bind(jours)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// Recopie ce que la base a remboursé à ses Traders (cumulé, donc rejouable sans double compte).
pub(crate) async fn noter_versements(
    c: &mut sqlx::PgConnection,
    id: Uuid,
    base: &EtatBase,
) -> Resultat<()> {
    for v in &base.versements_traders {
        sqlx::query(
            "update prets_traders set verse_tx = greatest(verse_tx, $3) where offre = $1 and emprunteur = $2",
        )
        .bind(v.offre)
        .bind(id)
        .bind(v.tx)
        .execute(&mut *c)
        .await?;
    }
    Ok(())
}

/// Verse au prêteur ce que ses emprunteurs ont remboursé depuis la dernière fois.
pub(crate) async fn payer(
    c: &mut sqlx::PgConnection,
    id: Uuid,
    etat: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let du: Option<i64> = sqlx::query_scalar(
        "with avant as (select offre, paye_tx from prets_traders where preteur = $1 and verse_tx > paye_tx for update) \
         update prets_traders p set paye_tx = p.verse_tx from avant \
         where p.offre = avant.offre returning p.verse_tx - avant.paye_tx",
    )
    .bind(id)
    .fetch_all(&mut *c)
    .await
    .map(|v: Vec<i64>| Some(v.into_iter().sum()))?;
    let tx = du.unwrap_or(0);
    if tx > 0 {
        etat.tx += tx;
        let d = etat.donnees();
        moteur::bourse::noter(
            d,
            etat,
            moteur::bourse::GesteBourse::simple(
                instant,
                moteur::bourse::GenreGeste::Remboursement,
                tx,
            ),
        );
        moteur::journal::noter(
            etat,
            instant,
            moteur::journal::Evenement::RemboursementsRecus { tx },
        );
    }
    Ok(())
}
