//! D1814 (Preda, 23/12) : le dépannage, côté serveur : un Logistic voit les flottes de sa planète qui l'appellent, et les répare
//! et les ravitaille sur place. Les règles sont dans `moteur::depannages`.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::depannages::{besoins, BesoinsDepannage, Depannage};
use moteur::donnees::Point;
use moteur::types::Ligue;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::raids::LigneBase;

/// La flotte d'un voisin qui appelle un Logistic.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct AppelDepannage {
    /// Le nom de la base à qui elle est, et son numéro là-bas.
    pub base: String,
    pub flotte: usize,
    #[ts(type = "[number, number]")]
    pub point: Point,
    pub vehicules: usize,
    pub besoins: BesoinsDepannage,
}

/// Les flottes de la planète qui appellent un Logistic.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ReponseAppels {
    pub appels: Vec<AppelDepannage>,
}

/// `GET /api/depannages` — les flottes de la planète qui appellent un Logistic ; vide pour les autres ligues.
pub async fn appels(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<ReponseAppels>> {
    let mut connexion = etat.base.acquire().await?;
    let mut appels = Vec::new();
    let planete: Option<String> = sqlx::query_scalar(
        "select planete from bases where compte_id = $1 and etat->>'ligue' = 'logistic'",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *connexion)
    .await?;
    let Some(planete) = planete else {
        return Ok(Json(ReponseAppels { appels }));
    };
    let mut colonies = crate::etats_lus::colonies(&mut connexion, Some(&planete)).await?;
    colonies.retain(|c| {
        c.compte_id != connecte.compte_id && c.etat.flottes.iter().any(|f| f.depannage)
    });
    colonies.sort_by(|a, b| a.nom.cmp(&b.nom));
    for c in colonies {
        let nom = c.nom;
        let mut base = moteur::etat::EtatBase::clone(&c.etat);
        let instant = Horloge {
            decalage_s: c.decalage_s,
            vitesse: c.vitesse,
            vitesse_depuis: c.vitesse_depuis,
        }
        .heure(maintenant_ms());
        let d = base.donnees();
        moteur::temps::avancer_avec(d, &mut base, instant);
        for (numero, f) in base.flottes.iter().enumerate() {
            if f.depannage && f.trajet.is_none() && f.saut.is_none() && !f.vaisseaux.is_empty() {
                appels.push(AppelDepannage {
                    base: nom.clone(),
                    flotte: numero,
                    point: f.position,
                    vehicules: f.vaisseaux.len(),
                    besoins: besoins(d, f),
                });
            }
        }
    }
    Ok(Json(ReponseAppels { appels }))
}

/// Dépanner avec une flotte la flotte d'un voisin.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeDepannage {
    pub flotte: usize,
    /// Le nom de la base du voisin, et le numéro de sa flotte.
    pub base: String,
    pub cible: usize,
}

/// La base du Logistic après le dépannage, et ce qu'il a donné.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ReponseDepannage {
    pub base: ReponseBase,
    pub fait: Depannage,
}

/// `POST /api/depanner` — D1814 : la flotte du Logistic répare et ravitaille celle du voisin, arrêtée au même endroit ; le
/// voisin paie.
pub async fn depanner(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeDepannage>,
) -> Resultat<Json<ReponseDepannage>> {
    let cle = format!("depanner:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    crate::raids::resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    let lignes: Vec<LigneBase> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or nom = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(&demande.base)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let voisin = lignes
        .iter()
        .find(|l| l.2 == demande.base && l.1 != connecte.compte_id && l.3 == moi.3)
        .ok_or(ErreurApi::Invalide("base"))?;
    let horloge = |l: &LigneBase| Horloge {
        decalage_s: l.5,
        vitesse: l.6,
        vitesse_depuis: l.7,
    };
    let maintenant = maintenant_ms();
    let instant = horloge(moi).heure(maintenant);
    let mut base = lire_etat(&moi.4)?;
    let d = base.donnees();
    moteur::temps::avancer_avec(d, &mut base, instant);
    if !moteur::metiers::est(&base, Ligue::Logistic) {
        return Err(ErreurApi::Regle("ligue_requise".into()));
    }
    let mut autre = lire_etat(&voisin.4)?;
    let chez_lui = horloge(voisin).heure(maintenant);
    moteur::temps::avancer_avec(d, &mut autre, chez_lui);
    let fait = moteur::depannages::depanner(
        d,
        (&mut base, demande.flotte, &moi.2),
        (&mut autre, demande.cible, &voisin.2),
        instant,
    )
    .map_err(regle)?;
    // D1829 : la flotte réparée se bat pour l'opération de la semaine.
    let reel = maintenant.div_euclid(1000);
    if let Some(o) = crate::operations::engage(&mut transaction, voisin.0, reel).await? {
        let geste = (moteur::operations::Geste::Repare, fait.points);
        crate::operations::compter(
            &mut transaction,
            &o,
            (moi.0, &moi.3, &mut base),
            geste,
            Some(&voisin.2),
            reel,
        )
        .await?;
    }
    enregistrer(&mut transaction, voisin.0, &autre).await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseDepannage {
        base: ReponseBase {
            nom: moi.2.clone(),
            planete: moi.3.clone(),
            etat: base,
            maintenant: instant,
            vitesse: horloge(moi).vitesse(),
            temps_reglable: temps_reglable(&etat, &connecte),
        },
        fait,
    }))
}
