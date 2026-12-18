//! D1180 : les colonies abandonnées (`moteur::abandon`). Un colon attaque une colonie abandonnée de sa planète avec une
//! flotte armée arrêtée dessus : le combat des raids, sans train ni forces de sécurité ; à 0 %, elle est détruite,
//! pillée (et ses débris, D1188) et retirée de la planète. Son colon la réinstalle à son retour, à l'emplacement libre
//! qu'il choisit (D1188).

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::donnees::donnees_de;

use moteur::donnees::Point;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, ma_base, maintenant_ms, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Ce que le colon demande : attaquer la colonie `base` (son nom) avec sa flotte `flotte`, arrêtée dessus.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeAbandonnee {
    pub base: String,
    pub flotte: usize,
}

/// Les emplacements libres de la planète (D292), lus dans la transaction.
async fn libres(c: &mut sqlx::PgConnection, planete: &str) -> Resultat<Vec<u32>> {
    let pris: Vec<i64> = sqlx::query_scalar(
        "select coalesce((etat->>'emplacement')::bigint, 0) from bases where planete = $1",
    )
    .bind(planete)
    .fetch_all(&mut *c)
    .await?;
    let pris: Vec<u32> = pris
        .into_iter()
        .filter_map(|l| u32::try_from(l).ok())
        .collect();
    Ok(donnees_de(planete)
        .carte
        .emplacements
        .iter()
        .map(|e| e.lieu)
        .filter(|l| !pris.contains(l))
        .collect())
}

/// D1188 : un emplacement libre où réinstaller sa colonie.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct EmplacementLibre {
    pub lieu: u32,
    /// Son rang d'installation (D292).
    pub ordre: u32,
    pub point: Point,
    /// La Métropole de rattachement (1 à 3).
    pub metropole: u8,
    /// Ses deux gisements (roches), celui de volume puis le rare (aucun en attendant la nouvelle carte, D1107).
    pub gisements: Vec<String>,
    /// Sa distance à sa Métropole (u, 1 u = 100 m), à vol d'oiseau.
    pub distance_u: f64,
}

/// `GET /api/abandonnee/emplacements` — D1188 (Jonathan, 18/12, Q-K280 : « à l'emplacement que le colon choisit ») : les
/// emplacements libres de sa planète, pour y réinstaller sa colonie détruite.
pub async fn emplacements(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<Vec<EmplacementLibre>>> {
    let planete: String = sqlx::query_scalar("select planete from bases where compte_id = $1")
        .bind(connecte.compte_id)
        .fetch_optional(&etat.base)
        .await?
        .ok_or(ErreurApi::Introuvable)?;
    let mut connexion = etat.base.acquire().await?;
    let libres = libres(&mut connexion, &planete).await?;
    let d = donnees_de(&planete);
    let mut liste: Vec<EmplacementLibre> = d
        .carte
        .emplacements
        .iter()
        .filter(|e| libres.contains(&e.lieu))
        .map(|e| EmplacementLibre {
            lieu: e.lieu,
            ordre: e.ordre,
            point: e.point,
            metropole: e.metropole,
            gisements: d.gisements_de(e.lieu),
            distance_u: d
                .metropole
                .villes
                .get(usize::from(e.metropole).saturating_sub(1))
                .and_then(|v| d.carte.villes.get(&v.id))
                .map_or(0.0, |v| moteur::trajets::distance(e.point, *v).round()),
        })
        .collect();
    liste.sort_by_key(|e| e.ordre);
    Ok(Json(liste))
}

/// Ce que le colon demande : réinstaller sa colonie détruite à l'emplacement `emplacement`.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeReinstallation {
    pub emplacement: u32,
}

/// `POST /api/abandonnee/reinstaller` — D1188 : réinstaller sa colonie détruite à l'emplacement libre qu'il choisit ; elle
/// repart réparée, avec tout ce qu'elle avait sauf ce qui a été pillé.
pub async fn reinstaller(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeReinstallation>,
) -> Resultat<Json<ReponseBase>> {
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    if moi.etat.detruite_le.is_none() {
        return Err(ErreurApi::Regle("pas_detruite".into()));
    }
    // Les bases de la planète, verrouillées : deux colons ne prennent pas la même place.
    sqlx::query("select 1 from bases where planete = $1 for update")
        .bind(&moi.planete)
        .execute(&mut *transaction)
        .await?;
    if !libres(&mut transaction, &moi.planete)
        .await?
        .contains(&demande.emplacement)
    {
        return Err(ErreurApi::Regle("emplacement_pris".into()));
    }
    moteur::abandon::reinstaller(&mut moi.etat, demande.emplacement, moi.instant);
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/abandonnee/attaquer` — attaquer une colonie abandonnée de sa planète.
pub async fn attaquer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeAbandonnee>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("abandonnee:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 20, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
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
    // Seulement une colonie de sa propre planète.
    let cible = lignes
        .iter()
        .find(|l| l.2 == demande.base && l.1 != connecte.compte_id && l.3 == moi.3)
        .ok_or(ErreurApi::Invalide("base"))?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    base.vu_le = instant;
    let instant_cible = Horloge {
        decalage_s: cible.5,
        vitesse: cible.6,
        vitesse_depuis: cible.7,
    }
    .heure(maintenant_ms());
    let mut colonie = lire_etat(&cible.4)?;
    moteur::temps::avancer_avec(colonie.donnees(), &mut colonie, instant_cible);
    let d = donnees_de(&moi.3);
    if !moteur::abandon::abandonnee(d, &colonie, instant_cible) {
        return Err(ErreurApi::Regle("pas_abandonnee".into()));
    }
    let point = colonie.position(d);
    let flotte = base
        .flottes
        .get(demande.flotte)
        .filter(|f| f.trajet.is_none() && f.saut.is_none() && f.est_a(d, point))
        .ok_or(ErreurApi::Regle("pas_sur_place".into()))?;
    if moteur::combat::combattants(d, flotte).is_empty() {
        return Err(ErreurApi::Regle("sans_arme".into()));
    }
    // Le combat des raids (D685), sans train ni forces de sécurité : rien ne plafonne le pillage que la soute.
    let mut combat = moteur::raids::jouer(
        d,
        flotte,
        demande.flotte,
        &colonie,
        f64::INFINITY,
        instant,
        &[],
        0.0,
    );
    if let Some(issue) = combat.raid.as_mut() {
        issue.attaquant = moi.2.clone();
        issue.cible = cible.2.clone();
    }
    moteur::raids::subir(d, &mut colonie, &combat);
    moteur::abandon::mener(
        d,
        &mut base,
        demande.flotte,
        &combat,
        &cible.2,
        colonie.niveau_base(),
    );
    let tombee = combat
        .raid
        .as_ref()
        .is_some_and(|i| i.tombee && !combat.flotte_detruite);
    if tombee {
        moteur::abandon::detruire(&mut colonie, instant_cible);
    }
    enregistrer(&mut transaction, cible.0, &colonie).await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}
