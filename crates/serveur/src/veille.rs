//! D1837, D1838 (Preda, 24/12) : ce que voient les radars d'une planète, pour la carte. Un Raider le voit autour de ses flottes
//! qui portent un détecteur de radar, chez les autres ; un Support, dont la colonie a un bâtiment Radar, le voit pour toute sa
//! planète, avec les plateformes de surveillance de tous ses Supports. Chacun ne reçoit que ce que son appareil lui montre.

use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use moteur::donnees::{donnees_de, Point};
use moteur::routes::Regards;
use moteur::superviseurs::EtatSuperviseur;
use moteur::types::{IdBatiment, Ligue};
use moteur::veille::{a_portee, cases, detecteur, lieu_sur, plages};
use serde::Serialize;
use ts_rs::TS;

use crate::bases::{lire_etat, maintenant_ms, Horloge};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Une flotte en route avance entre deux lectures de la carte : ce qu'on lui montre va un peu plus loin que sa portée.
const MARGE_U: f64 = 100.0;

/// D1837 : une de mes flottes qui porte un détecteur sur cette planète.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct DetecteurPose {
    pub flotte: usize,
    pub portee_u: f64,
    /// La flotte vole : elle se cache moins bien qu'au sol.
    pub vole: bool,
}

/// D1838 : une plateforme de surveillance d'un Support de la planète.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PosteVeille {
    #[ts(type = "[number, number]")]
    pub point: Point,
    pub rayon_u: f64,
    #[ts(type = "number")]
    pub fin: i64,
    /// Le nom de la colonie qui l'a posée.
    pub base: String,
}

/// D1837, D1838 : ce que voient les Superviseurs d'une planète, case de 1 km par case de 1 km (480 × 300, ligne par ligne), en
/// plages : une valeur (la chance d'y être repéré, en % ; 0 : personne ne voit ; 255 : hors de portée), puis combien de cases de
/// suite la portent. Vide : ce colon n'a pas l'appareil qu'il faut ici.
#[derive(Serialize, TS, Default)]
#[ts(export)]
pub struct Veille {
    /// Pour une flotte au sol.
    pub sol: Vec<u32>,
    /// Pour une flotte qui vole.
    pub air: Vec<u32>,
    pub detecteurs: Vec<DetecteurPose>,
    pub postes: Vec<PosteVeille>,
    /// La chance (%) de chaque Superviseur de repérer une flotte qu'il voit, par rang ; aucune : hors de portée ou hors service.
    pub chances: Vec<Option<f64>>,
}

/// `GET /api/veille/{planete}` — ce que ce colon voit des radars de cette planète.
pub async fn veille(
    State(etat): State<Etat>,
    connecte: Connecte,
    Path(planete): Path<String>,
) -> Resultat<Json<Veille>> {
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Err(ErreurApi::Invalide("planete"));
    }
    let cle = format!("veille:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut connexion = etat.base.acquire().await?;
    let moi: (String, String, i64, i16, i64) = sqlx::query_as(
        "select planete, etat::text, decalage_s, vitesse, vitesse_depuis from bases where compte_id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *connexion)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let base = lire_etat(&moi.1)?;
    let instant = Horloge {
        decalage_s: moi.2,
        vitesse: moi.3,
        vitesse_depuis: moi.4,
    }
    .heure(maintenant_ms());
    let ici = donnees_de(&planete);
    let d = base.donnees();
    let mut centres: Vec<(Point, f64)> = Vec::new();
    let mut detecteurs = Vec::new();
    let chez_moi = moi.0 == planete;
    if chez_moi {
        if !moteur::metiers::est(&base, Ligue::Support) || !base.connecte(IdBatiment::Radar) {
            return Ok(Json(Veille::default()));
        }
    } else {
        for (numero, flotte) in base.flottes.iter().enumerate() {
            let Some((appareil, lieu)) =
                detecteur(d, &base, flotte).zip(lieu_sur(d, ici, flotte, instant))
            else {
                continue;
            };
            centres.push((lieu, appareil.portee_u + MARGE_U));
            detecteurs.push(DetecteurPose {
                flotte: numero,
                portee_u: appareil.portee_u,
                vole: flotte.vole(d),
            });
        }
        if detecteurs.is_empty() {
            return Ok(Json(Veille::default()));
        }
    }
    let etats = crate::superviseurs::etats(&mut connexion, &planete, instant).await?;
    let radar = crate::superviseurs::regles_radar(&mut connexion, &planete).await?;
    let postes = if chez_moi {
        postes(&mut connexion, &planete, instant).await?
    } else {
        Vec::new()
    };
    drop(connexion);
    // La grille fouille toute la carte : hors du fil des autres demandes.
    let vue = tokio::task::spawn_blocking(move || {
        let dans = |p: Point| chez_moi || a_portee(&centres, p);
        let grille = |vole: bool| {
            let regards = Regards {
                ici,
                radar: &radar,
                etats: &etats,
                vole,
                instant,
            };
            plages(&cases(&regards, &dans))
        };
        let chances = ici
            .carte
            .superviseurs
            .iter()
            .enumerate()
            .map(|(rang, &p)| {
                let debout = !etats.get(rang).is_some_and(EtatSuperviseur::hors_service);
                (debout && dans(p)).then(|| radar.chance_de(rang))
            })
            .collect();
        (grille(false), grille(true), chances)
    })
    .await
    .map_err(|_| ErreurApi::Invalide("veille"))?;
    Ok(Json(Veille {
        sol: vue.0,
        air: vue.1,
        detecteurs,
        postes,
        chances: vue.2,
    }))
}

/// D1838 : les plateformes encore debout de tous les Supports de la planète.
async fn postes(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<Vec<PosteVeille>> {
    let lignes: Vec<(String, String)> = sqlx::query_as(
        "select nom, (etat->'plateformes')::text from bases \
         where planete = $1 and etat ? 'plateformes' and etat->>'ligue' = 'support'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let d = donnees_de(planete);
    Ok(lignes
        .into_iter()
        .filter_map(|(nom, texte)| {
            serde_json::from_str::<Vec<moteur::metiers::Plateforme>>(&texte)
                .ok()
                .map(|liste| (nom, liste))
        })
        .flat_map(|(nom, liste)| {
            liste
                .into_iter()
                .filter(|p| p.fin > instant)
                .map(move |p| PosteVeille {
                    point: p.point,
                    rayon_u: moteur::metiers::rayon_plateforme_u(d, &p),
                    fin: p.fin,
                    base: nom.clone(),
                })
        })
        .collect())
}
