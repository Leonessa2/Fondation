//! D952 (cadre D948) : le pillage des trains par les autres planètes. Un colon voit, depuis la carte d'une autre
//! planète, les trains chargés d'une course ; une flotte armée en escale part couper la route de l'un d'eux. Le moteur
//! cherche la rencontre et joue le combat au départ (`moteur::pillages`) ; le serveur tient ce qui lie les bases : la
//! course (pillée à l'heure de la rencontre si la motrice tombe, puis le colis passe « pillé » dans
//! `courses::avancer`), les munitions que les tourelles du train ont tirées, et la trace de chaque attaque.

use std::collections::BTreeMap;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use moteur::donnees::donnees_de;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Un train en route sur une autre planète, tel qu'on le voit de sa carte : pas ce qu'il porte, seulement son poids.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TrainVu {
    pub course: String,
    pub logistic: String,
    pub de: String,
    pub vers: String,
    #[ts(type = "[number, number]")]
    pub point_de: [f64; 2],
    #[ts(type = "[number, number]")]
    pub point_vers: [f64; 2],
    /// Il part chargé de `de`, il arrive à `vers`.
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    pub tourelles: usize,
    pub poids_kg: f64,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct TrainsVus {
    #[ts(type = "number")]
    pub maintenant: i64,
    pub trains: Vec<TrainVu>,
}

/// Envoyer une flotte en escale piller le train d'une course.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandePillage {
    pub flotte: usize,
    pub course: String,
}

/// `GET /api/trains/{planete}` — les trains chargés d'une course sur une autre planète que la sienne.
pub async fn trains(
    State(etat): State<Etat>,
    connecte: Connecte,
    Path(planete): Path<String>,
) -> Resultat<Json<TrainsVus>> {
    let maintenant = maintenant_ms().div_euclid(1000);
    let vide = || {
        Json(TrainsVus {
            maintenant,
            trains: Vec::new(),
        })
    };
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Ok(vide());
    }
    let mut connexion = etat.base.acquire().await?;
    let ma_planete: String = sqlx::query_scalar("select planete from bases where compte_id = $1")
        .bind(connecte.compte_id)
        .fetch_optional(&mut *connexion)
        .await?
        .ok_or(ErreurApi::Introuvable)?;
    if ma_planete == planete {
        return Ok(vide());
    }
    type Ligne = (Uuid, String, String, String, i64, i64, String, f64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select c.id, b.nom, c.gare_depart, c.gare_arrivee, c.charge_le, c.arrivee, b.etat::text, k.poids_kg \
         from courses c join bases b on b.id = c.transporteur join colis k on k.id = c.colis \
         where c.planete = $1 and c.etat = 'prise' and c.pille_le is null and c.arrivee > $2 \
         order by c.arrivee",
    )
    .bind(&planete)
    .bind(maintenant)
    .fetch_all(&mut *connexion)
    .await?;
    let ici = donnees_de(&planete);
    let mut trains = Vec::new();
    for (id, logistic, de, vers, depart, arrivee, texte, poids_kg) in lignes {
        let (Some(point_de), Some(point_vers)) = (
            moteur::fret::point(ici, &de),
            moteur::fret::point(ici, &vers),
        ) else {
            continue;
        };
        let tourelles = lire_etat(&texte)
            .ok()
            .and_then(|b| b.train.map(|t| t.tourelles.len()))
            .unwrap_or(0);
        trains.push(TrainVu {
            course: id.to_string(),
            logistic,
            de,
            vers,
            point_de,
            point_vers,
            depart,
            arrivee,
            tourelles,
            poids_kg,
        });
    }
    Ok(Json(TrainsVus { maintenant, trains }))
}

/// `POST /api/piller-train` — une flotte en escale part piller un train. Les deux bases sont verrouillées dans l'ordre
/// de leur identifiant, puis la course ; tout se fait dans une transaction, ou rien.
pub async fn piller(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandePillage>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("pillage:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let course = Uuid::parse_str(&demande.course).map_err(|_| ErreurApi::Invalide("course"))?;
    let mut transaction = etat.base.begin().await?;
    let transporteur: Option<Uuid> =
        sqlx::query_scalar("select transporteur from courses where id = $1")
            .bind(course)
            .fetch_optional(&mut *transaction)
            .await?
            .flatten();
    let transporteur = transporteur.ok_or(ErreurApi::Regle("course_prise".into()))?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or id = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(transporteur)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let logistic = lignes
        .iter()
        .find(|l| l.0 == transporteur && l.0 != moi.0)
        .ok_or(ErreurApi::Invalide("course"))?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    // La course, verrouillée et relue : toujours dans le train, pas encore pillée, pas encore arrivée.
    type LigneCourse = (String, Uuid, String, String, Option<i64>, Option<i64>);
    let (planete, colis, de, vers, depart, arrivee): LigneCourse = sqlx::query_as(
        "select planete, colis, gare_depart, gare_arrivee, charge_le, arrivee from courses \
         where id = $1 and etat = 'prise' and pille_le is null and transporteur = $2 for update",
    )
    .bind(course)
    .bind(transporteur)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Regle("course_prise".into()))?;
    let (Some(depart), Some(arrivee)) = (depart, arrivee) else {
        return Err(ErreurApi::Regle("course_prise".into()));
    };
    if arrivee <= instant || planete == moi.3 || logistic.3 != planete {
        return Err(ErreurApi::Regle("course_prise".into()));
    }
    let ici = donnees_de(&planete);
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    // Il faut être Major pour piller, comme pour raider (BIBLE §4.2, D687).
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    let mut base_logistic = lire_etat(&logistic.4)?;
    moteur::temps::avancer_avec(base_logistic.donnees(), &mut base_logistic, instant);
    let train = base_logistic
        .train
        .as_ref()
        .ok_or(ErreurApi::Regle("course_prise".into()))?;
    let (Some(point_de), Some(point_vers)) = (
        moteur::fret::point(ici, &de),
        moteur::fret::point(ici, &vers),
    ) else {
        return Err(ErreurApi::Invalide("course"));
    };
    let en_route = moteur::pillages::TrainEnRoute {
        de: point_de,
        vers: point_vers,
        depart,
        arrivee,
        tourelles: train.tourelles.clone(),
        munitions: train.munitions.clone(),
    };
    let texte: String = sqlx::query_scalar("select contenu::text from colis where id = $1")
        .bind(colis)
        .fetch_one(&mut *transaction)
        .await?;
    let contenu: BTreeMap<String, f64> =
        serde_json::from_str(&texte).map_err(|_| ErreurApi::Invalide("colis"))?;
    let d = base.donnees();
    let issue = moteur::pillages::partir(
        d,
        ici,
        &mut base,
        demande.flotte,
        &course.to_string(),
        &logistic.2,
        &en_route,
        &contenu,
        instant,
    )
    .map_err(regle)?;
    // Les tourelles du train ont tiré leurs munitions.
    if let Some(t) = base_logistic.train.as_mut() {
        t.munitions = issue.munitions.clone();
    }
    if issue.pille {
        let fait = sqlx::query(
            "update courses set pille_le = $2, pille_par = $3 \
             where id = $1 and etat = 'prise' and pille_le is null",
        )
        .bind(course)
        .bind(issue.rencontre)
        .bind(moi.0)
        .execute(&mut *transaction)
        .await?;
        if fait.rows_affected() != 1 {
            return Err(ErreurApi::Regle("course_prise".into()));
        }
    }
    let butin_kg = base
        .flottes
        .get(demande.flotte)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| s.pillage.as_ref())
        .map_or(0.0, |p| moteur::raids::kg_pille(base.donnees(), &p.butin));
    sqlx::query(
        "insert into pillages (course, attaquant, flotte, logistic, depart, rencontre, pille, butin_kg) \
         values ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(course)
    .bind(moi.0)
    .bind(i32::try_from(demande.flotte).unwrap_or(0))
    .bind(transporteur)
    .bind(instant)
    .bind(issue.rencontre)
    .bind(issue.pille)
    .bind(butin_kg)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, logistic.0, &base_logistic).await?;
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
