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
    /// Vide si l’emprunteur a supprimé son compte (D1714).
    pub emprunteur: String,
    #[ts(type = "number")]
    pub montant_tx: i64,
    pub taux_pct: f64,
    pub jours: i32,
    #[ts(type = "number")]
    pub verse_tx: i64,
    /// D1447 : ce que l'assurance a rendu, l'emprunteur devenu inactif.
    #[ts(type = "number")]
    pub assure_tx: i64,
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
    let accordes: Vec<(String, i64, f64, i32, i64, i64)> = sqlx::query_as(
        "select coalesce(b.nom, ''), p.montant_tx, p.taux_pct, p.jours, p.verse_tx, p.assure_tx from prets_traders p \
         left join bases b on b.id = p.emprunteur where p.preteur = $1 order by p.cree_le desc limit 50",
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
                |(emprunteur, montant_tx, taux_pct, jours, verse_tx, assure_tx)| PretAccorde {
                    emprunteur,
                    montant_tx,
                    taux_pct,
                    jours,
                    verse_tx,
                    assure_tx,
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
    let d = moi.etat.donnees();
    // D1447 : la prime d'assurance revient avec l'offre que personne n'a prise.
    moi.etat.tx += montant + moteur::prets::prime_assurance(d, montant);
    moteur::transactions::relever(&mut moi.etat, moi.instant, "pret", None);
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
    // D1447 : le prêt part, sa prime d'assurance va au Trésor.
    let prime = moteur::prets::prime_assurance(moi.etat.donnees(), montant);
    crate::bases::mouvement_tresor(&mut transaction, &moi.planete, prime).await?;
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
    // D2055 : un prêt se rembourse : il se montre entre deux comptes liés, sans compter comme un don.
    crate::surveillance::noter(
        &mut transaction,
        crate::surveillance::Passage {
            de: preteur,
            vers: moi.id,
            canal: "pret",
            objet: "",
            quantite: 0.0,
            valeur_tx: montant as f64,
            contre_tx: montant as f64,
        },
    )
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
        // D1447 : ce que l'assurance a déjà rendu au Trader revient d'abord au Trésor ; le reste va au Trader.
        let au_tresor: Option<i64> = sqlx::query_scalar(
            "with avant as (select offre, repris_tx from prets_traders \
             where offre = $1 and emprunteur = $2 and verse_tx + repris_tx < $3 for update) \
             update prets_traders p set repris_tx = least(p.assure_tx, $3 - p.verse_tx), \
             verse_tx = greatest(p.verse_tx, $3 - p.assure_tx) \
             from avant where p.offre = avant.offre returning p.repris_tx - avant.repris_tx",
        )
        .bind(v.offre)
        .bind(id)
        .bind(v.tx)
        .fetch_optional(&mut *c)
        .await?;
        if let Some(tx) = au_tresor.filter(|&tx| tx > 0) {
            crate::bases::mouvement_tresor(&mut *c, &base.planete, tx).await?;
        }
    }
    Ok(())
}

/// Un prêt encore à découvert : offre, montant, versé, déjà rendu, puis la base de son emprunteur (état et horloge), et
/// s'il a supprimé son compte (D1714) depuis assez longtemps.
type Decouvert = (
    i64,
    i64,
    i64,
    i64,
    Option<String>,
    Option<i64>,
    Option<i16>,
    Option<i64>,
    bool,
);

/// D1447 : pour les prêts de ce Trader dont l'emprunteur est inactif (colonie abandonnée), le Trésor de la planète rend le
/// capital qui manque, dans la limite de sa caisse (le reste aux gestes suivants).
async fn assurer(
    c: &mut sqlx::PgConnection,
    id: Uuid,
    etat: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let prets: Vec<Decouvert> = sqlx::query_as(
        "select p.offre, p.montant_tx, p.verse_tx, p.assure_tx, b.etat::text, b.decalage_s, b.vitesse, b.vitesse_depuis, \
         coalesce(p.parti_le <= now() - make_interval(secs => $2), false) \
         from prets_traders p left join bases b on b.id = p.emprunteur \
         where p.preteur = $1 and p.verse_tx + p.assure_tx < p.montant_tx for update of p",
    )
    .bind(id)
    .bind(etat.donnees().metropole.peuplement.abandon_s as f64)
    .fetch_all(&mut *c)
    .await?;
    let mut recu = 0;
    for (offre, montant, verse, deja, texte, decalage_s, vitesse, vitesse_depuis, parti) in prets {
        // D1714 : parti pour de bon, il est couvert au bout du même délai qu'une colonie abandonnée.
        let inactif = match (texte, decalage_s, vitesse, vitesse_depuis) {
            (Some(texte), Some(decalage_s), Some(vitesse), Some(vitesse_depuis)) => {
                let Ok(emprunteur) = serde_json::from_str::<EtatBase>(&texte) else {
                    continue;
                };
                let heure = crate::bases::Horloge {
                    decalage_s,
                    vitesse,
                    vitesse_depuis,
                }
                .heure(crate::bases::maintenant_ms());
                moteur::abandon::inactif(emprunteur.donnees(), &emprunteur, heure)
            }
            _ => parti,
        };
        if !inactif {
            continue;
        }
        let caisse: i64 = sqlx::query_scalar("select tx from tresor where planete = $1 for update")
            .bind(&etat.planete)
            .fetch_optional(&mut *c)
            .await?
            .unwrap_or(0);
        let tx = moteur::prets::indemnite(montant, verse, deja, caisse);
        if tx <= 0 {
            continue;
        }
        sqlx::query("update prets_traders set assure_tx = assure_tx + $2 where offre = $1")
            .bind(offre)
            .bind(tx)
            .execute(&mut *c)
            .await?;
        crate::bases::mouvement_tresor(&mut *c, &etat.planete, -tx).await?;
        recu += tx;
    }
    if recu > 0 {
        etat.tx += recu;
        moteur::transactions::relever(etat, instant, "pret", None);
        moteur::journal::noter(
            etat,
            instant,
            moteur::journal::Evenement::AssurancePret { tx: recu },
        );
    }
    Ok(())
}

/// Verse au prêteur ce que ses emprunteurs ont remboursé depuis la dernière fois, et ce que l'assurance lui rend (D1447).
pub(crate) async fn payer(
    c: &mut sqlx::PgConnection,
    id: Uuid,
    etat: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    assurer(&mut *c, id, etat, instant).await?;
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
        moteur::transactions::relever(etat, instant, "pret", None);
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
