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

use moteur::actions::Refus;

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
    /// D1862 : les véhicules qui escortent un train en tournée.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub escorte: Option<usize>,
    pub poids_kg: f64,
    /// D1165 (lot T8) : sur sa propre planète, les objets qu'un train d'État porte (vide ailleurs : on n'en voit que le
    /// poids).
    pub objets: Vec<String>,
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

/// `GET /api/trains/{planete}` — les trains chargés d'une course sur une autre planète que la sienne. D1165 (lot T8,
/// D1164) : sur la sienne, les trains d'État qui passent dans le champ de détection de sa base ou de ses véhicules.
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
    let (ma_planete, texte_base): (String, String) =
        sqlx::query_as("select planete, etat::text from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *connexion)
            .await?
            .ok_or(ErreurApi::Introuvable)?;
    // D1311 (Preda, 19/12 : « tout vaisseau, de Métropole, du Gouvernement, des joueurs, doit être visible dans le rayon
    // de détection d'une colonie ou d'une flotte du joueur ») : sur sa planète, tout ce qui roule ou vole, s'il est en vue.
    let chez_moi = ma_planete == planete;
    let base = lire_etat(&texte_base)?;
    let ici = donnees_de(&planete);
    let en_vue = |tv: &TrainVu| -> bool {
        !chez_moi
            || moteur::trains_etat::en_vue(ici, &base, point_maintenant(tv, maintenant), maintenant)
    };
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
            escorte: None,
            poids_kg,
            objets: Vec::new(),
        });
    }
    // D958, D1155 : les trains d'État chargés, sur le tronçon qu'ils roulent. D1165 : sur sa planète, ceux en vue (et ce
    // qu'ils portent).
    let reseau = crate::trains_etat::lire(&mut connexion, &planete, maintenant, false).await?;
    if chez_moi {
        trains.extend(trains_d_etat(ici, &reseau, maintenant, |point| {
            moteur::trains_etat::en_vue(ici, &base, point, maintenant)
        }));
    } else {
        trains.extend(
            trains_d_etat(ici, &reseau, maintenant, |_| true)
                .into_iter()
                .filter(|t| t.poids_kg > 0.0)
                .map(|t| TrainVu {
                    objets: Vec::new(),
                    ..t
                }),
        );
    }
    // D960 : les convois des colons : une flotte qui porte un colis à la gare, en route.
    type Convoi = (Uuid, Uuid, i32, String, String);
    let convois: Vec<Convoi> = sqlx::query_as(
        "select k.id, k.colis, k.flotte, b.nom, b.etat::text from courses k join bases b on b.id = k.expediteur \
         where k.planete = $1 and k.etat = 'depot' and k.flotte is not null and k.depose_le >= $2",
    )
    .bind(&planete)
    .bind(crate::courses::PAS_ENCORE)
    .fetch_all(&mut *connexion)
    .await?;
    for (id, colis, flotte, nom, texte) in convois {
        let Ok(base) = lire_etat(&texte) else {
            continue;
        };
        let Some((route, f, c)) = route_convoi(&base, flotte, &colis.to_string(), maintenant)
        else {
            continue;
        };
        trains.push(TrainVu {
            course: format!("{CONVOI}{id}"),
            logistic: nom,
            de: String::new(),
            vers: c.gare.clone(),
            point_de: route.de,
            point_vers: route.vers,
            depart: route.depart,
            arrivee: route.arrivee,
            tourelles: moteur::combat::combattants(base.donnees(), f).len(),
            escorte: None,
            poids_kg: c.poids_kg,
            objets: Vec::new(),
        });
    }
    if chez_moi {
        trains.extend(vaisseaux_d_ici(ici, &reseau, maintenant));
    }
    // D1859 : les trains des Logistics en tournée ; le sien se voit toujours.
    let mut le_mien = None;
    for c in crate::etats_lus::colonies(&mut connexion, Some(&planete)).await? {
        let a_moi = c.compte_id == connecte.compte_id;
        if chez_moi && !a_moi {
            trains.extend(vaisseaux_d_un_colon(ici, &c.nom, &c.etat, maintenant));
        }
        let vu = train_en_tournee(ici, c.id, &c.nom, &c.etat, maintenant);
        if a_moi {
            le_mien = vu;
        } else {
            trains.extend(vu);
        }
    }
    // Les colis des convois et les trains déjà comptés gardent leur fiche ; tout est filtré à la détection.
    trains.retain(|tv| tv.course.starts_with(CAPITALE) && chez_moi || en_vue(tv));
    trains.extend(le_mien);
    Ok(Json(TrainsVus { maintenant, trains }))
}

/// D1859 : le train d'un Logistic en tournée, sur le tronçon qu'il roule chargé.
fn train_en_tournee(
    ici: &moteur::donnees::Donnees,
    id: Uuid,
    nom: &str,
    base: &moteur::etat::EtatBase,
    maintenant: i64,
) -> Option<TrainVu> {
    let (de, vers, depart, arrivee, contenu) = base.tournee.as_ref()?.troncon(maintenant)?;
    Some(TrainVu {
        course: format!("{TOURNEE}{id}"),
        logistic: nom.to_string(),
        de: de.to_string(),
        vers: vers.to_string(),
        point_de: moteur::fret::point(ici, de)?,
        point_vers: moteur::fret::point(ici, vers)?,
        depart,
        arrivee,
        tourelles: base.train.as_ref().map_or(0, |t| t.tourelles.len()),
        escorte: base
            .tournee
            .as_ref()
            .and_then(|t| t.escorte.as_ref())
            .map(|e| e.vehicules),
        poids_kg: contenu.iter().map(|(o, q)| q * ici.poids_kg(o)).sum(),
        objets: Vec::new(),
    })
}

/// D1859 : le préfixe du train d'un Logistic en tournée, suivi de sa base.
const TOURNEE: &str = "tournee:";

/// D1311 : où est un vaisseau à cet instant, sur sa ligne droite.
fn point_maintenant(tv: &TrainVu, t: i64) -> [f64; 2] {
    let part = ((t - tv.depart) as f64 / (tv.arrivee - tv.depart).max(1) as f64).clamp(0.0, 1.0);
    [
        tv.point_de[0] + (tv.point_vers[0] - tv.point_de[0]) * part,
        tv.point_de[1] + (tv.point_vers[1] - tv.point_de[1]) * part,
    ]
}

/// D1311 : les vaisseaux de l'État de la planète en route : les convois routiers des Métropoles (D1305) et les flottes de
/// Réparateurs (D1169).
fn vaisseaux_d_ici(
    ici: &moteur::donnees::Donnees,
    reseau: &moteur::trains_etat::ReseauEtat,
    maintenant: i64,
) -> Vec<TrainVu> {
    let point = |id: &str| moteur::logistique::point(ici, &moteur::trains_etat::structure(id));
    let mut vus = Vec::new();
    for e in &reseau.envois {
        let Some(fin) = e.livre_le.filter(|f| *f > maintenant) else {
            continue;
        };
        // Vers la Métropole (de sa gare), ou d'elle vers sa gare.
        let (de, vers, ville) = match (&e.ville, &e.relais) {
            (Some(v), _) if e.lieu == e.vers => (e.lieu.clone(), v.clone(), v.clone()),
            (_, Some(g)) => (e.lieu.clone(), g.clone(), e.lieu.clone()),
            _ => continue,
        };
        let (Some(p_de), Some(p_vers)) = (point(&de), point(&vers)) else {
            continue;
        };
        let p_ville = point(&ville).unwrap_or(p_vers);
        let gare = if de == ville { &vers } else { &de };
        let duree = moteur::logistique::duree_etape(
            ici,
            &ici.front.logistique,
            &moteur::trains_etat::structure(gare),
            moteur::logistique::LIVRER,
            p_ville,
        );
        vus.push(TrainVu {
            course: format!("{VILLE}{}", e.id),
            logistic: ville.clone(),
            de: moteur::trains_etat::structure(&de),
            vers: moteur::trains_etat::structure(&vers),
            point_de: p_de,
            point_vers: p_vers,
            depart: fin - duree,
            arrivee: fin,
            tourelles: 0,
            escorte: None,
            poids_kg: e.contenu.iter().map(|(o, q)| q * ici.poids_kg(o)).sum(),
            objets: e.contenu.keys().cloned().collect(),
        });
    }
    let capitale = point(moteur::superviseurs::CAPITALE);
    for f in &reseau.reparateurs {
        let (Some(p_cap), Some(p_cible)) = (capitale, point(&f.cible)) else {
            continue;
        };
        let (de, vers, depart, arrivee) = match (f.repart_le, f.rentre_le) {
            (Some(r), Some(fin)) if maintenant >= r => (p_cible, p_cap, r, fin),
            _ if maintenant < f.arrive_le => (p_cap, p_cible, f.part_le, f.arrive_le),
            _ => continue,
        };
        if arrivee <= maintenant {
            continue;
        }
        vus.push(TrainVu {
            course: format!("{REPARATEURS}{}", f.id),
            logistic: String::new(),
            de: moteur::superviseurs::CAPITALE.into(),
            vers: f.cible.clone(),
            point_de: de,
            point_vers: vers,
            depart,
            arrivee,
            tourelles: 0,
            escorte: None,
            poids_kg: 0.0,
            objets: Vec::new(),
        });
    }
    vus
}

/// D1311 : les vaisseaux d'un autre colon de la planète en route : ses flottes (hors saut) et les cargos de ses achats et
/// de ses ventes (entre sa Métropole et sa base).
fn vaisseaux_d_un_colon(
    ici: &moteur::donnees::Donnees,
    nom: &str,
    base: &moteur::etat::EtatBase,
    maintenant: i64,
) -> Vec<TrainVu> {
    let mut vus = Vec::new();
    for (n, f) in base.flottes.iter().enumerate() {
        let Some(t) = f.trajet.as_ref().filter(|t| t.arrivee > maintenant) else {
            continue;
        };
        if f.saut.is_some() || f.vaisseaux.is_empty() {
            continue;
        }
        let ici_point = f.position_a(maintenant);
        let Some(&fin) = t.points.last() else {
            continue;
        };
        vus.push(TrainVu {
            course: format!("{FLOTTE}{nom}:{n}"),
            logistic: nom.to_string(),
            de: String::new(),
            vers: String::new(),
            point_de: ici_point,
            point_vers: [fin[0], fin[1]],
            depart: maintenant,
            arrivee: t.arrivee,
            tourelles: f.vaisseaux.len(),
            escorte: None,
            poids_kg: 0.0,
            objets: Vec::new(),
        });
    }
    let ville = ici
        .ville(&base.metropole)
        .map(|v| v.id.clone())
        .unwrap_or_default();
    let p_ville = moteur::logistique::point(ici, &format!("metropole:{ville}"));
    let p_base = base.position(ici);
    for (k, c) in base.commandes.iter().enumerate() {
        if c.scripte || c.arrivee <= maintenant || c.compagnie == "repair" {
            continue;
        }
        let Some(p_ville) = p_ville else {
            continue;
        };
        let (de, vers) = if c.achat {
            (p_ville, p_base)
        } else {
            (p_base, p_ville)
        };
        vus.push(TrainVu {
            course: format!("{CARGO}{nom}:{k}"),
            logistic: nom.to_string(),
            de: String::new(),
            vers: String::new(),
            point_de: de,
            point_vers: vers,
            depart: c.depart,
            arrivee: c.arrivee,
            tourelles: 0,
            escorte: None,
            poids_kg: 0.0,
            objets: Vec::new(),
        });
    }
    vus
}

/// D1311 : les préfixes des vaisseaux vus sur sa planète (un convoi de Métropole, des Réparateurs d'État, la flotte ou le
/// cargo d'un autre colon).
const VILLE: &str = "ville:";
const REPARATEURS: &str = "reparateurs:";
const FLOTTE: &str = "flotte:";
const CARGO: &str = "cargo:";

/// D958, D1155 : les trains d'État de la planète sur le tronçon qu'ils roulent ; `voit` dit si l'on voit ce point.
fn trains_d_etat(
    ici: &moteur::donnees::Donnees,
    reseau: &moteur::trains_etat::ReseauEtat,
    maintenant: i64,
    voit: impl Fn([f64; 2]) -> bool,
) -> Vec<TrainVu> {
    let mut trains = Vec::new();
    for t in &reseau.trains {
        let Some(j) = t.trajet.as_ref().filter(|j| j.pille_le.is_none()) else {
            continue;
        };
        let Some((train, contenu)) = moteur::pillages::train_etat(ici, reseau, t.id, maintenant)
        else {
            continue;
        };
        let part = ((maintenant - train.depart) as f64
            / (train.arrivee - train.depart).max(1) as f64)
            .clamp(0.0, 1.0);
        let ici_point = [
            train.de[0] + (train.vers[0] - train.de[0]) * part,
            train.de[1] + (train.vers[1] - train.de[1]) * part,
        ];
        if !voit(ici_point) {
            continue;
        }
        let i = j.heures.iter().rposition(|&h| h <= maintenant).unwrap_or(0);
        let etape = |k: usize| {
            j.etapes
                .get(k)
                .map(|e| moteur::trains_etat::structure(e))
                .unwrap_or_default()
        };
        trains.push(TrainVu {
            course: format!("{CAPITALE}{}", t.id),
            logistic: "Capitale".into(),
            de: etape(i),
            vers: etape(i + 1),
            point_de: train.de,
            point_vers: train.vers,
            depart: train.depart,
            arrivee: train.arrivee,
            tourelles: train.tourelles.len(),
            escorte: None,
            poids_kg: contenu.iter().map(|(o, q)| q * ici.poids_kg(o)).sum(),
            objets: contenu.keys().cloned().collect(),
        });
    }
    trains
}

/// D960 : le préfixe d'un convoi (la flotte d'un colon qui porte un colis à la gare).
const CONVOI: &str = "convoi:";

/// D960 : le convoi de la flotte `flotte` d'une base, s'il porte encore ce colis en route et n'est pas déjà attaqué : sa
/// route (du départ à l'arrivée de son trajet, en ligne droite), la flotte et le colis.
fn route_convoi<'a>(
    base: &'a moteur::etat::EtatBase,
    flotte: i32,
    colis: &str,
    maintenant: i64,
) -> Option<(
    moteur::pillages::TrainEnRoute,
    &'a moteur::flottes::Flotte,
    &'a moteur::fret::ColisAbord,
)> {
    let f = base.flottes.get(usize::try_from(flotte).ok()?)?;
    let c = f
        .colis
        .as_ref()
        .filter(|c| c.colis == colis && !c.perdu && c.attaque.is_none())?;
    let t = f.trajet.as_ref().filter(|t| t.arrivee > maintenant)?;
    let (debut, fin) = (t.points.first()?, t.points.last()?);
    Some((
        moteur::pillages::TrainEnRoute {
            de: [debut[0], debut[1]],
            vers: [fin[0], fin[1]],
            depart: t.depart,
            arrivee: t.arrivee,
            tourelles: Vec::new(),
            munitions: std::collections::BTreeMap::new(),
            escorte: None,
        },
        f,
        c,
    ))
}

/// D960 : une flotte en escale pille un convoi : le pilleur et l'expéditeur sont verrouillés dans l'ordre de leur
/// identifiant, puis la course ; le combat (flotte contre flotte) attend son heure chez l'un et l'autre.
async fn piller_convoi(
    etat: &Etat,
    connecte: &Connecte,
    flotte: usize,
    course: Uuid,
) -> Resultat<Json<ReponseBase>> {
    let mut transaction = etat.base.begin().await?;
    let expediteur: Option<Uuid> =
        sqlx::query_scalar("select expediteur from courses where id = $1")
            .bind(course)
            .fetch_optional(&mut *transaction)
            .await?
            .flatten();
    let expediteur = expediteur.ok_or_else(|| regle(Refus::CoursePrise))?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or id = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(expediteur)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let cible = lignes
        .iter()
        .find(|l| l.0 == expediteur && l.0 != moi.0)
        .ok_or_else(|| regle(Refus::CoursePrise))?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let ligne: Option<(String, Uuid, i32)> = sqlx::query_as(
        "select planete, colis, flotte from courses where id = $1 and etat = 'depot' and flotte is not null \
         and depose_le >= $2 for update",
    )
    .bind(course)
    .bind(crate::courses::PAS_ENCORE)
    .fetch_optional(&mut *transaction)
    .await?;
    let (planete, colis, numero_convoi) = ligne.ok_or_else(|| regle(Refus::CoursePrise))?;
    if planete == moi.3 || cible.3 != planete {
        return Err(regle(Refus::CoursePrise));
    }
    let ici = donnees_de(&planete);
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    let mut base_cible = lire_etat(&cible.4)?;
    moteur::temps::avancer_avec(base_cible.donnees(), &mut base_cible, instant);
    let (route, convoi) = {
        let (route, f, _) = route_convoi(&base_cible, numero_convoi, &colis.to_string(), instant)
            .ok_or_else(|| regle(Refus::CoursePrise))?;
        (route, f.clone())
    };
    let texte: String = sqlx::query_scalar("select contenu::text from colis where id = $1")
        .bind(colis)
        .fetch_one(&mut *transaction)
        .await?;
    let contenu: BTreeMap<String, f64> =
        serde_json::from_str(&texte).map_err(|_| ErreurApi::Invalide("colis"))?;
    let numero_convoi = usize::try_from(numero_convoi).unwrap_or(usize::MAX);
    let d = base.donnees();
    let (issue, mut combat) = moteur::pillages::partir_convoi(
        d,
        ici,
        &mut base,
        flotte,
        &course.to_string(),
        &cible.2,
        (&convoi, numero_convoi),
        &route,
        &contenu,
        instant,
    )
    .map_err(regle)?;
    if let Some(i) = combat.interception.as_mut() {
        i.intercepteur = moi.2.clone();
        i.pillard = cible.2.clone();
        i.planete_pillard = cible.3.clone();
        i.cible = route_gare(&base_cible, numero_convoi);
        i.planete = planete.clone();
    }
    // Le convoi garde le combat qui l'attend.
    if let Some(c) = base_cible
        .flottes
        .get_mut(numero_convoi)
        .and_then(|f| f.colis.as_mut())
    {
        c.attaque = Some(combat);
    }
    let butin_kg = base
        .flottes
        .get(flotte)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| s.pillage.as_ref())
        .map_or(0.0, |p| moteur::raids::kg_pille(base.donnees(), &p.butin));
    sqlx::query(
        "insert into pillages (course, planete, attaquant, flotte, logistic, depart, rencontre, pille, butin_kg) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(course)
    .bind(&planete)
    .bind(moi.0)
    .bind(i32::try_from(flotte).unwrap_or(0))
    .bind(cible.0)
    .bind(instant)
    .bind(issue.rencontre)
    .bind(issue.pille)
    .bind(butin_kg)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, cible.0, &base_cible).await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(etat, connecte),
    }))
}

/// La gare vers laquelle va le convoi.
fn route_gare(base: &moteur::etat::EtatBase, numero: usize) -> String {
    base.flottes
        .get(numero)
        .and_then(|f| f.colis.as_ref())
        .map(|c| c.gare.clone())
        .unwrap_or_default()
}

/// D958 : le préfixe d'un train de la Capitale dans `TrainVu::course` et `DemandePillage::course`.
const CAPITALE: &str = "capitale:";

/// D958 : une flotte en escale pille un train de la Capitale. D1155 : un train d'État en route ; le réseau de la planète
/// et la base du pilleur sont verrouillés ; pillé, le train perd sa cargaison à la rencontre (inscrite au registre).
async fn piller_capitale(
    etat: &Etat,
    connecte: &Connecte,
    flotte: usize,
    lot_id: u64,
) -> Resultat<Json<ReponseBase>> {
    let mut transaction = etat.base.begin().await?;
    type Ligne = (Uuid, String, String, String, i64, i16, i64);
    let moi: Ligne = sqlx::query_as(
        "select id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let horloge = Horloge {
        decalage_s: moi.4,
        vitesse: moi.5,
        vitesse_depuis: moi.6,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&moi.3)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    // La planète de l'escale de la flotte : celle du train visé.
    let ville = base
        .flottes
        .get(flotte)
        .and_then(|f| f.escale(instant))
        .map(str::to_string)
        .ok_or_else(|| regle(Refus::PasSurPlace))?;
    let planete = base
        .donnees()
        .planete_de_ville(&ville)
        .map(|p| p.id.clone())
        .ok_or_else(|| regle(Refus::PasSurPlace))?;
    if planete == moi.2 {
        return Err(regle(Refus::PasSurPlace));
    }
    let mut reseau = crate::trains_etat::lire(&mut transaction, &planete, instant, true).await?;
    let ici = donnees_de(&planete);
    let id = u32::try_from(lot_id).map_err(|_| regle(Refus::CoursePrise))?;
    let k = reseau
        .trains
        .iter()
        .position(|t| t.id == id && t.trajet.as_ref().is_some_and(|j| j.pille_le.is_none()))
        .ok_or_else(|| regle(Refus::CoursePrise))?;
    let (train, contenu) = moteur::pillages::train_etat(ici, &reseau, id, instant)
        .filter(|(_, c)| !c.is_empty())
        .ok_or_else(|| regle(Refus::CoursePrise))?;
    let d = base.donnees();
    let issue = moteur::pillages::partir(
        d,
        ici,
        &mut base,
        flotte,
        &format!("{CAPITALE}{lot_id}"),
        "Capitale",
        &train,
        &contenu,
        instant,
    )
    .map_err(regle)?;
    // D1479 : le rapport du pilleur porte son nom.
    let _ = moteur::pillages::signer(&mut base, flotte, &moi.1);
    if issue.pille {
        if let Some(j) = reseau.trains[k].trajet.as_mut() {
            j.pille_le = Some(issue.rencontre);
        }
        crate::trains_etat::ecrire(&mut transaction, &planete, &reseau).await?;
    }
    let butin_kg = base
        .flottes
        .get(flotte)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| s.pillage.as_ref())
        .map_or(0.0, |p| moteur::raids::kg_pille(base.donnees(), &p.butin));
    sqlx::query(
        "insert into pillages (lot, planete, attaquant, flotte, depart, rencontre, pille, butin_kg) \
         values ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(i64::try_from(lot_id).unwrap_or(i64::MAX))
    .bind(&planete)
    .bind(moi.0)
    .bind(i32::try_from(flotte).unwrap_or(0))
    .bind(instant)
    .bind(issue.rencontre)
    .bind(issue.pille)
    .bind(butin_kg)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.1.clone(),
        planete: moi.2.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(etat, connecte),
    }))
}

/// D1859 : une flotte en escale pille le train d'un Logistic en tournée, sur le tronçon qu'il roule. Les deux bases sont
/// verrouillées dans l'ordre de leur identifiant, puis le réseau de l'État ; pillé, le train perd ce qu'il a à bord : ses
/// livraisons suivantes ne sont ni faites ni payées.
async fn piller_tournee(
    etat: &Etat,
    connecte: &Connecte,
    flotte: usize,
    transporteur: Uuid,
) -> Resultat<Json<ReponseBase>> {
    let mut transaction = etat.base.begin().await?;
    // D1862 : le Support qui escorte ce train est verrouillé avec eux.
    let garde = escorte_de(&mut transaction, transporteur).await?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or id = $2 or id = $3 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(transporteur)
    .bind(garde)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let logistic = lignes
        .iter()
        .find(|l| l.0 == transporteur && l.0 != moi.0 && l.3 != moi.3)
        .ok_or_else(|| regle(Refus::CoursePrise))?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let planete = &logistic.3;
    let ici = donnees_de(planete);
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    let mut base_logistic = lire_etat(&logistic.4)?;
    moteur::temps::avancer_avec(base_logistic.donnees(), &mut base_logistic, instant);
    let parti_le = base_logistic.tournee.as_ref().map_or(0, |t| t.depart);
    let mut support = match lignes.iter().find(|l| Some(l.0) == garde) {
        Some(l) => {
            let mut s = lire_etat(&l.4)?;
            moteur::temps::avancer_avec(s.donnees(), &mut s, instant);
            Some((l.0, l.2.as_str(), s))
        }
        None => None,
    };
    let (en_route, contenu) = {
        let (Some(tournee), Some(train)) = (&base_logistic.tournee, &base_logistic.train) else {
            return Err(regle(Refus::CoursePrise));
        };
        let (de, vers, depart, arrivee, contenu) = tournee
            .troncon(instant)
            .ok_or_else(|| regle(Refus::CoursePrise))?;
        let (Some(de), Some(vers)) = (moteur::fret::point(ici, de), moteur::fret::point(ici, vers))
        else {
            return Err(regle(Refus::CoursePrise));
        };
        let en_route = moteur::pillages::TrainEnRoute {
            de,
            vers,
            depart,
            arrivee,
            tourelles: train.tourelles.clone(),
            munitions: train.munitions.clone(),
            escorte: support.as_ref().and_then(|(_, nom, s)| {
                moteur::escortes::en_route(ici, s, nom, (&logistic.2, parti_le))
            }),
        };
        (en_route, moteur::tournees::butin(ici, tournee, &contenu))
    };
    let d = base.donnees();
    let avant = base.flottes.get(flotte).cloned();
    let issue = moteur::pillages::partir(
        d,
        ici,
        &mut base,
        flotte,
        &format!("{TOURNEE}{transporteur}"),
        &logistic.2,
        &en_route,
        &contenu,
        instant,
    )
    .map_err(regle)?;
    if let Some(t) = base_logistic.train.as_mut() {
        t.munitions = issue.munitions.clone();
    }
    if let Some(mut combat) = moteur::pillages::signer(&mut base, flotte, &moi.2) {
        if let (Some((_, _, s)), Some(avant)) = (support.as_mut(), &avant) {
            moteur::escortes::payer(ici, s, avant, &mut combat);
            moteur::escortes::prevenir(s, (&logistic.2, parti_le), combat.clone());
        }
        moteur::pillages::prevenir(&mut base_logistic, combat);
    }
    if let Some((id, _, s)) = &support {
        enregistrer(&mut transaction, *id, s).await?;
    }
    if issue.pille {
        condamner(
            &mut transaction,
            planete,
            transporteur,
            &mut base_logistic,
            Some(issue.rencontre),
            instant,
        )
        .await?;
    }
    let butin_kg = base
        .flottes
        .get(flotte)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| s.pillage.as_ref())
        .map_or(0.0, |p| moteur::raids::kg_pille(base.donnees(), &p.butin));
    sqlx::query(
        "insert into pillages (tournee, planete, attaquant, flotte, logistic, depart, rencontre, pille, butin_kg) \
         values (true, $1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(planete)
    .bind(moi.0)
    .bind(i32::try_from(flotte).unwrap_or(0))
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
        temps_reglable: temps_reglable(etat, connecte),
    }))
}

/// D1862 : la base du Support qui escorte le train de ce Logistic, s'il y en a un.
async fn escorte_de(c: &mut sqlx::PgConnection, transporteur: Uuid) -> Resultat<Option<Uuid>> {
    let id: Option<String> =
        sqlx::query_scalar("select etat #>> '{tournee,escorte,base}' from bases where id = $1")
            .bind(transporteur)
            .fetch_optional(&mut *c)
            .await?
            .flatten();
    Ok(id.and_then(|id| Uuid::parse_str(&id).ok()))
}

/// D1859 : le train en tournée tombera à l'instant `le` (`None` : son pilleur n'y arrivera pas), chez le Logistic et pour le
/// réseau de l'État dont il porte les marchandises.
async fn condamner(
    c: &mut sqlx::PgConnection,
    planete: &str,
    transporteur: Uuid,
    base: &mut moteur::etat::EtatBase,
    le: Option<i64>,
    instant: i64,
) -> Resultat<()> {
    if let Some(t) = base.tournee.as_mut() {
        t.pille_le = le;
    }
    let mut reseau = crate::trains_etat::lire(&mut *c, planete, instant, true).await?;
    moteur::tournees::perdre(&mut reseau, &transporteur.to_string(), le);
    crate::trains_etat::ecrire(&mut *c, planete, &reseau).await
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
    // D960 : un convoi de colis.
    if let Some(c) = demande.course.strip_prefix(CONVOI) {
        let c = Uuid::parse_str(c).map_err(|_| ErreurApi::Invalide("course"))?;
        return piller_convoi(&etat, &connecte, demande.flotte, c).await;
    }
    // D1859 : le train d'un Logistic en tournée.
    if let Some(l) = demande.course.strip_prefix(TOURNEE) {
        let l = Uuid::parse_str(l).map_err(|_| ErreurApi::Invalide("course"))?;
        return piller_tournee(&etat, &connecte, demande.flotte, l).await;
    }
    // D958 : un train de la Capitale.
    if let Some(lot) = demande.course.strip_prefix(CAPITALE) {
        let lot = lot
            .parse::<u64>()
            .map_err(|_| ErreurApi::Invalide("course"))?;
        return piller_capitale(&etat, &connecte, demande.flotte, lot).await;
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
        escorte: None,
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
    // D1479 : le rapport du combat attend son heure chez le pilleur et sur le train du Logistic.
    if let Some(combat) = moteur::pillages::signer(&mut base, demande.flotte, &moi.2) {
        moteur::pillages::prevenir(&mut base_logistic, combat);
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
        "insert into pillages (course, planete, attaquant, flotte, logistic, depart, rencontre, pille, butin_kg) \
         values ($1, $9, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(course)
    .bind(moi.0)
    .bind(i32::try_from(demande.flotte).unwrap_or(0))
    .bind(transporteur)
    .bind(instant)
    .bind(issue.rencontre)
    .bind(issue.pille)
    .bind(butin_kg)
    .bind(&planete)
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

/// D957 : un pilleur en route vers un train de ma planète, tel que la planète le voit.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PilleurVu {
    #[ts(type = "number")]
    pub pillage: i64,
    pub pilleur: String,
    pub planete: String,
    pub logistic: String,
    #[ts(type = "[number, number]")]
    pub depuis: [f64; 2],
    #[ts(type = "[number, number]")]
    pub point: [f64; 2],
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub rencontre: i64,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct PilleursVus {
    #[ts(type = "number")]
    pub maintenant: i64,
    pub pilleurs: Vec<PilleurVu>,
}

/// Intercepter un pilleur de train avec une flotte de la planète.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeInterceptionPilleur {
    pub flotte: usize,
    #[ts(type = "number")]
    pub pillage: i64,
}

/// La flotte du pilleur et son pillage en cours, s'il vise encore cette course à cette heure.
fn pillage_en_cours<'a>(
    base: &'a moteur::etat::EtatBase,
    flotte: usize,
    course: &str,
) -> Option<(
    &'a moteur::flottes::Saut,
    &'a moteur::pillages::PillageTrain,
)> {
    let saut = base.flottes.get(flotte)?.saut.as_ref()?;
    let p = saut.pillage.as_ref()?;
    (p.course == course && p.interception.is_none()).then_some((saut, p))
}

/// `GET /api/pilleurs-trains` — les flottes d'autres planètes en route pour piller un train de ma planète.
pub async fn pilleurs(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<PilleursVus>> {
    let maintenant = maintenant_ms().div_euclid(1000);
    let mut connexion = etat.base.acquire().await?;
    let (planete, mon_etat): (String, String) =
        sqlx::query_as("select planete, etat::text from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *connexion)
            .await?
            .ok_or(ErreurApi::Introuvable)?;
    let moi = lire_etat(&mon_etat).ok();
    // D961 : le sonar des Superviseurs (et le Radar de leur région) ; lus une fois.
    let etats = crate::superviseurs::etats(&mut connexion, &planete, maintenant).await?;
    let radar = crate::superviseurs::regles_radar(&mut connexion, &planete).await?;
    // D958 : un pillage vise une course, ou un train de la Capitale (`capitale:N`) ; D1859 : ou un train en tournée.
    type Ligne = (i64, String, i32, String, String, String, String);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select p.id, coalesce(p.course::text, 'capitale:' || p.lot, 'tournee:' || p.logistic), p.flotte, a.nom, a.planete, a.etat::text, \
         coalesce(l.nom, 'Capitale') \
         from pillages p left join courses c on c.id = p.course join bases a on a.id = p.attaquant \
         left join bases l on l.id = p.logistic \
         where coalesce(p.planete, c.planete) = $1 and p.rencontre > $2 \
         and coalesce(p.course::text, p.lot::text, p.logistic::text) is not null \
         and not exists (select 1 from pillages_interceptions i where i.pillage = p.id) \
         order by p.rencontre",
    )
    .bind(&planete)
    .bind(maintenant)
    .fetch_all(&mut *connexion)
    .await?;
    let ici = donnees_de(&planete);
    let mut pilleurs = Vec::new();
    for (id, course, flotte, pilleur, planete_pilleur, texte, logistic) in lignes {
        let Ok(base) = lire_etat(&texte) else {
            continue;
        };
        let Some((saut, p)) = pillage_en_cours(
            &base,
            usize::try_from(flotte).unwrap_or(usize::MAX),
            &course,
        ) else {
            continue;
        };
        let Some(&depuis) = ici.carte.villes.get(&saut.ville) else {
            continue;
        };
        // D961 (Preda, 14/12 : « au sonar seulement », comme les raids, D826) : vu d'un Superviseur en service qui
        // le repère, ou d'une de mes flottes.
        let vole = base
            .flottes
            .get(usize::try_from(flotte).unwrap_or(usize::MAX))
            .is_some_and(|f| f.vole(base.donnees()));
        if !vu(
            &etat,
            ici,
            moi.as_ref(),
            depuis,
            p,
            (vole, id),
            maintenant,
            (&radar, &etats),
        ) {
            continue;
        }
        pilleurs.push(PilleurVu {
            pillage: id,
            pilleur,
            planete: planete_pilleur,
            logistic,
            depuis,
            point: p.point,
            depart: p.depart,
            rencontre: p.rencontre,
        });
    }
    Ok(Json(PilleursVus {
        maintenant,
        pilleurs,
    }))
}

/// D961 : le pilleur est-il vu de la planète du train ? Comme un pillard de raid (D826, D844, D851) : repéré par le
/// sonar d'un Superviseur en service (pas pendant un Blackout), ou dans le rayon d'une de mes flottes.
#[allow(clippy::too_many_arguments)]
fn vu(
    etat: &Etat,
    ici: &moteur::donnees::Donnees,
    moi: Option<&moteur::etat::EtatBase>,
    depuis: [f64; 2],
    p: &moteur::pillages::PillageTrain,
    (vole, graine): (bool, i64),
    instant: i64,
    (radar, etats): (
        &moteur::superviseurs::ReglesSuperviseurs,
        &[moteur::superviseurs::EtatSuperviseur],
    ),
) -> bool {
    let route = moteur::raids::RaidEnRoute {
        base: String::new(),
        nom: p.logistic.clone(),
        point: p.point,
        depart: p.depart,
        arrivee: p.rencontre,
        demi_tour: None,
        charge: false,
        pille: Default::default(),
        detour: Vec::new(),
        eclaireur: false,
    };
    if moi.is_some_and(|m| {
        moteur::raids::vu_par_mes_flottes(ici, m, depuis, &route, instant).is_some()
    }) {
        return true;
    }
    crate::raids::sur_le_sonar(
        etat.config.reperage_pct,
        radar,
        ici,
        depuis,
        &route,
        vole,
        graine,
        instant,
        etats,
    )
}

/// `POST /api/intercepter-pilleur` — une flotte armée de la planète du train coupe la route du pilleur. Le combat se
/// joue au départ ; ses suites tombent à l'heure de la rencontre, chez l'un et l'autre. Tombé, le pilleur ne pille
/// plus : la course redevient une course comme les autres.
pub async fn intercepter(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeInterceptionPilleur>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("interception-pilleur:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    type LignePillage = (
        Option<Uuid>,
        Option<i64>,
        Option<String>,
        Uuid,
        i32,
        bool,
        Option<Uuid>,
    );
    let ligne: Option<LignePillage> = sqlx::query_as(
        "select course, lot, planete, attaquant, flotte, pille, case when tournee then logistic end \
         from pillages where id = $1",
    )
    .bind(demande.pillage)
    .fetch_optional(&mut *transaction)
    .await?;
    let (course, lot, planete_pillage, attaquant, flotte_pilleur, pille, en_tournee) =
        ligne.ok_or_else(|| regle(Refus::PilleurParti))?;
    // D958 : la cible du pilleur, telle que la garde son pillage : une course, ou un train de la Capitale.
    let cle = match (course, lot) {
        (Some(c), _) => c.to_string(),
        (None, Some(l)) => format!("{CAPITALE}{l}"),
        (None, None) if en_tournee.is_some() => {
            format!("{TOURNEE}{}", en_tournee.unwrap_or_default())
        }
        _ => return Err(regle(Refus::PilleurParti)),
    };
    let flotte_pilleur = usize::try_from(flotte_pilleur).unwrap_or(usize::MAX);
    // D960 : un convoi visé (une flotte qui porte un colis) : son expéditeur est verrouillé aussi.
    let convoi: Option<(Uuid, i32)> = match course {
        Some(c) => sqlx::query_as(
            "select expediteur, flotte from courses where id = $1 and etat = 'depot' and flotte is not null \
             and expediteur is not null",
        )
        .bind(c)
        .fetch_optional(&mut *transaction)
        .await?,
        None => None,
    };
    // D1479 : le Logistic dont le train est visé : son rapport tombe si le pilleur n'arrive pas.
    let logistic: Option<Uuid> = match course {
        Some(c) => {
            sqlx::query_scalar("select transporteur from courses where id = $1 and etat = 'prise'")
                .bind(c)
                .fetch_optional(&mut *transaction)
                .await?
                .flatten()
        }
        None => en_tournee,
    };
    // D1862 : l'escorte de ce train en est prévenue aussi.
    let garde = match en_tournee {
        Some(l) => escorte_de(&mut transaction, l).await?,
        None => None,
    };
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or id = $2 or id = $3 or id = $4 or id = $5 \
         order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(attaquant)
    .bind(convoi.map(|c| c.0))
    .bind(logistic)
    .bind(garde)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let pilleur = lignes
        .iter()
        .find(|l| l.0 == attaquant && l.0 != moi.0)
        .ok_or_else(|| regle(Refus::PilleurParti))?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    // La course est sur ma planète ; le pillage n'est pas encore intercepté.
    let planete_course: Option<String> = match course {
        Some(c) => {
            sqlx::query_scalar("select planete from courses where id = $1 for update")
                .bind(c)
                .fetch_optional(&mut *transaction)
                .await?
        }
        None => planete_pillage,
    };
    let deja: bool = sqlx::query_scalar(
        "select exists(select 1 from pillages_interceptions where pillage = $1)",
    )
    .bind(demande.pillage)
    .fetch_one(&mut *transaction)
    .await?;
    if deja || planete_course.as_deref() != Some(moi.3.as_str()) || pilleur.3 == moi.3 {
        return Err(regle(Refus::PilleurParti));
    }
    let ici = donnees_de(&moi.3);
    let mut base_pilleur = lire_etat(&pilleur.4)?;
    moteur::temps::avancer_avec(base_pilleur.donnees(), &mut base_pilleur, instant);
    let (depuis, pillage) = {
        let (saut, p) = pillage_en_cours(&base_pilleur, flotte_pilleur, &cle)
            .filter(|(_, p)| p.rencontre > instant)
            .ok_or_else(|| regle(Refus::PilleurParti))?;
        let depuis = *ici
            .carte
            .villes
            .get(&saut.ville)
            .ok_or_else(|| regle(Refus::PilleurParti))?;
        (depuis, p.clone())
    };
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    // D961 : on n'intercepte que le pilleur qu'on voit.
    {
        let etats = crate::superviseurs::etats(&mut transaction, &moi.3, instant).await?;
        let radar = crate::superviseurs::regles_radar(&mut transaction, &moi.3).await?;
        let vole = base_pilleur
            .flottes
            .get(flotte_pilleur)
            .is_some_and(|f| f.vole(base_pilleur.donnees()));
        if !vu(
            &etat,
            ici,
            Some(&base),
            depuis,
            &pillage,
            (vole, demande.pillage),
            instant,
            (&radar, &etats),
        ) {
            return Err(ErreurApi::Regle("pillard_cache".into()));
        }
    }
    let d = base.donnees();
    let (trajet, point, quand) =
        moteur::pillages::rattraper(d, &base, demande.flotte, depuis, &pillage, instant)
            .map_err(regle)?
            .ok_or_else(|| regle(Refus::PilleurHorsAtteinte))?;
    let mut combat = moteur::interceptions::jouer(
        d,
        &base.flottes[demande.flotte],
        demande.flotte,
        &base_pilleur.flottes[flotte_pilleur],
        flotte_pilleur,
        quand,
    );
    combat.lieu = Some(point);
    // D1810 : un Support qui protège le train d'un autre touche aussi la prime de sa ligue.
    moteur::metiers::servir(
        d,
        &base,
        &base_pilleur.flottes[flotte_pilleur],
        logistic != Some(moi.0),
        &mut combat,
    );
    if let Some(issue) = combat.interception.as_mut() {
        issue.intercepteur = moi.2.clone();
        issue.pillard = pilleur.2.clone();
        issue.planete_pillard = pilleur.3.clone();
        issue.cible = pillage.logistic.clone();
        issue.planete = moi.3.clone();
    }
    let detruit = combat
        .interception
        .as_ref()
        .is_some_and(|i| i.pillard_detruit);
    // L'intercepteur part ; le pilleur garde le combat qui l'attend.
    if let Some(f) = base.flottes.get_mut(demande.flotte) {
        f.partir(trajet, instant);
        f.chasse = Some(moteur::pillages::Chasse {
            pillage: demande.pillage,
            combat: combat.clone(),
        });
    }
    moteur::pillages::intercepte(&mut base_pilleur, flotte_pilleur, &combat);
    // D1479 : tombé avant la rencontre, il n'attaque pas le train, qu'il l'eût pillé ou non : pas de rapport au Logistic.
    if let Some(l) = logistic.filter(|_| detruit) {
        // D1859 : son train en tournée garde sa cargaison.
        let sauve = pille && en_tournee.is_some();
        // D1862 : l'escorte ne se battra pas, et touchera sa part. L'intercepteur est peut-être ce même Support.
        if let (Some(g), Some(ligne)) = (garde, lignes.iter().find(|x| x.0 == l)) {
            let depart = lire_etat(&ligne.4)?.tournee.map_or(0, |t| t.depart);
            let train = (ligne.2.as_str(), depart);
            let attaque = (pilleur.2.as_str(), pillage.rencontre);
            if g == moi.0 {
                moteur::escortes::oublier(&mut base, train, attaque, sauve);
            } else if let Some(x) = lignes.iter().find(|x| x.0 == g) {
                let mut support = lire_etat(&x.4)?;
                if moteur::escortes::oublier(&mut support, train, attaque, sauve) {
                    enregistrer(&mut transaction, g, &support).await?;
                }
            }
        }
        if l == moi.0 {
            moteur::pillages::oublier(&mut base, &pilleur.2, pillage.rencontre);
            if sauve {
                condamner(&mut transaction, &moi.3, l, &mut base, None, instant).await?;
            }
        } else if let Some(ligne) = lignes.iter().find(|x| x.0 == l) {
            let mut base_logistic = lire_etat(&ligne.4)?;
            let oubliee =
                moteur::pillages::oublier(&mut base_logistic, &pilleur.2, pillage.rencontre);
            if sauve {
                condamner(
                    &mut transaction,
                    &moi.3,
                    l,
                    &mut base_logistic,
                    None,
                    instant,
                )
                .await?;
            }
            if oubliee || sauve {
                enregistrer(&mut transaction, l, &base_logistic).await?;
            }
        }
    }
    // Tombé, le pilleur ne prend plus le colis : la course redevient normale.
    if detruit && pille {
        if let Some(c) = course {
            sqlx::query(
                "update courses set pille_le = null, pille_par = null \
                 where id = $1 and etat = 'prise' and pille_par = $2",
            )
            .bind(c)
            .bind(attaquant)
            .execute(&mut *transaction)
            .await?;
        }
        // D960 : le convoi n'est plus attaqué.
        if let Some((expediteur, numero)) = convoi.filter(|c| c.0 == moi.0) {
            // L'expéditeur a lui-même coupé la route du pilleur de son convoi.
            if let Some(c) = usize::try_from(numero)
                .ok()
                .and_then(|n| base.flottes.get_mut(n))
                .and_then(|f| f.colis.as_mut())
            {
                c.attaque = None;
            }
            let _ = expediteur;
        } else if let Some((expediteur, numero)) = convoi {
            if let Some(l) = lignes.iter().find(|l| l.0 == expediteur) {
                let mut base_convoi = lire_etat(&l.4)?;
                if let Some(c) = usize::try_from(numero)
                    .ok()
                    .and_then(|n| base_convoi.flottes.get_mut(n))
                    .and_then(|f| f.colis.as_mut())
                {
                    c.attaque = None;
                }
                enregistrer(&mut transaction, l.0, &base_convoi).await?;
            }
        }
        // D958, D1155 : le train d'État garde sa cargaison.
        if let Some(l) = lot.and_then(|l| u32::try_from(l).ok()) {
            let mut reseau =
                crate::trains_etat::lire(&mut transaction, &moi.3, quand, true).await?;
            for j in reseau
                .trains
                .iter_mut()
                .filter(|x| x.id == l)
                .filter_map(|x| x.trajet.as_mut())
            {
                j.pille_le = None;
            }
            crate::trains_etat::ecrire(&mut transaction, &moi.3, &reseau).await?;
        }
    }
    sqlx::query(
        "insert into pillages_interceptions (pillage, intercepteur, flotte, rencontre, pilleur_detruit) \
         values ($1, $2, $3, $4, $5)",
    )
    .bind(demande.pillage)
    .bind(moi.0)
    .bind(i32::try_from(demande.flotte).unwrap_or(0))
    .bind(quand)
    .bind(detruit)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, pilleur.0, &base_pilleur).await?;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// D1311 : le cargo d'un autre colon en route se voit, entre sa Métropole et sa base ; un cargo arrivé et une flotte
    /// à l'arrêt, non.
    #[test]
    fn les_cargos_et_flottes_d_un_colon_en_route() {
        let ici = donnees_de("teide");
        let mut autre = moteur::etat::EtatBase::neuve(0);
        autre.commandes.push(moteur::etat::Commande {
            compagnie: "total".into(),
            objet: "carburant".into(),
            quantite: 10.0,
            brut_tx: 0,
            course_tx: 0,
            taxe_tx: 0,
            net_tx: 0,
            decote_tx: 0,
            scripte: false,
            depart: 100,
            arrivee: 200,
            achat: true,
            lignes: Vec::new(),
            plein: false,
        });
        let vus = vaisseaux_d_un_colon(ici, "Helia", &autre, 150);
        assert_eq!(
            vus.len(),
            1,
            "{:?}",
            vus.iter().map(|v| &v.course).collect::<Vec<_>>()
        );
        assert!(vus[0].course.starts_with(CARGO));
        assert_eq!(vus[0].point_vers, autre.position(ici));
        let p = point_maintenant(&vus[0], 150);
        assert!(p != vus[0].point_de && p != vus[0].point_vers);
        assert!(vaisseaux_d_un_colon(ici, "Helia", &autre, 250).is_empty());
    }
}
