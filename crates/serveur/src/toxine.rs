//! D1588 : la quête de la toxine (`moteur::toxine`). `GET /api/toxine` : ce que fera la dose du moment (le nid, sa horde, les
//! chances de la base) ; verser la dose est l'action `Livrer` d'une flotte arrêtée au nid, et `lancer` fait alors partir la
//! horde, prise au vrai stock de la couvée (D1320, table `hordes`). Tant que dure le répit, `hordes::avancer` ne laisse plus
//! ce nid frapper son bastion (D1545).

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::actions::Refus;
use moteur::donnees::donnees_de;
use moteur::etat::{EtatBase, TUTO_LIBRE};
use moteur::toxine::{self, ApercuToxine, EmpecheToxine};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::ma_base;
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::hordes::{partir, vivantes, Depart, Vivante};

/// La dose du moment, versée maintenant.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export)]
pub struct VueToxine {
    /// Rien : le nid n'a aucune unité prête, ou la prise en main n'est pas finie.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub apercu: Option<ApercuToxine>,
    /// Pourquoi elle ne se verse pas maintenant (rien : elle se verse).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub empeche: Option<EmpecheToxine>,
    /// La quête finie : quand la dose suivante peut être versée.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub libre_le: Option<i64>,
}

/// Les nids réveillés de la planète qui laissent encore leur bastion tranquille.
pub(crate) async fn en_repit(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<Vec<i32>> {
    let d = donnees_de(planete);
    let lignes: Vec<(i32, i64)> = sqlx::query_as(
        "select ruche, depart from hordes where planete = $1 and toxine is not null",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .filter(|&(_, depart)| toxine::en_repit(d, depart, instant))
        .map(|(ruche, _)| ruche)
        .collect())
}

/// Ce nid, et les unités qu'il a prêtes.
async fn unites_pretes(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    ruche: usize,
) -> Resultat<Option<(Vivante, usize)>> {
    let nids = vivantes(&mut *connexion, planete).await?;
    Ok(nids
        .into_iter()
        .find(|n| usize::try_from(n.ruche) == Ok(ruche))
        .and_then(|n| {
            let dispo = n.stock.as_ref()?.unites.floor().max(0.0) as usize;
            Some((n, dispo))
        }))
}

/// `GET /api/toxine`. Rien ne change : la base est lue telle qu'elle est.
pub async fn lire(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<VueToxine>> {
    let cle = format!("toxine:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 60, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    let ma = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = donnees_de(&ma.planete);
    let dose = toxine::du_moment(d, &ma.etat).and_then(|m| m.toxine.as_ref());
    let vue = match dose.filter(|_| ma.etat.tutoriel >= TUTO_LIBRE) {
        None => VueToxine::default(),
        Some(dose) => {
            let dispo = match toxine::nid(d, &ma.etat, dose, ma.instant) {
                Some(ruche) => unites_pretes(&mut transaction, &ma.planete, ruche)
                    .await?
                    .map_or(0, |(_, n)| n),
                None => 0,
            };
            let empeche = toxine::empeche(d, &ma.etat, dose, ma.instant);
            VueToxine {
                apercu: toxine::apercu(d, &ma.etat, ma.instant, dispo),
                empeche,
                libre_le: toxine::libre_le(d, &ma.etat)
                    .filter(|_| empeche == Some(EmpecheToxine::Repos)),
            }
        }
    };
    // Lire ne fait rien avancer : le passage du monde fait par `ma_base` est abandonné.
    transaction.rollback().await?;
    Ok(Json(vue))
}

/// La dose que cette action vient de verser : la horde du nid part, et devient celle qui vient sur la base.
pub(crate) async fn lancer(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let Some(versee) = base.toxine.versee.take() else {
        return Ok(());
    };
    let d = donnees_de(planete);
    let vide = || ErreurApi::Regle(Refus::NidVide.code());
    let dose = d
        .mission(&versee.mission)
        .and_then(|m| m.toxine.as_ref())
        .ok_or_else(vide)?;
    let (nid, dispo) = unites_pretes(&mut *connexion, planete, versee.ruche)
        .await?
        .ok_or_else(vide)?;
    let horde = toxine::reveiller(d, base, dose, versee.ruche, instant, dispo).ok_or_else(vide)?;
    let mut stock = nid.stock.ok_or_else(vide)?;
    let cible = format!("base:{compte_id}");
    let depart = Depart {
        ruche: nid.ruche,
        cible: &cible,
        aerienne: horde.aerienne,
        unites: &horde.unites,
        chemin: &horde.chemin,
        arrivee: horde.arrivee,
    };
    let id = partir(&mut *connexion, planete, depart, &mut stock, instant).await?;
    let soulage = toxine::bastion_presse(d, base, versee.ruche);
    sqlx::query(
        "update hordes set toxine = $2, soulage = $3, reveillee_par = $4, depart = $5, remise = true \
         where id = $1",
    )
    .bind(id)
    .bind(&versee.mission)
    .bind(soulage.and_then(|b| i32::try_from(b).ok()))
    .bind(compte_id)
    .bind(horde.depart)
    .execute(&mut *connexion)
    .await?;
    toxine::annoncer(d, base, &versee, &horde);
    Ok(())
}
