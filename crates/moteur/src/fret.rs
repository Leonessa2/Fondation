//! Le train de la ligue Logistic et la bourse de fret (D945, Preda, 11/12).
//!
//! « Les Superviseurs agissent comme des gares, et le véhicule des Logistic comme un train. » « Ils peuvent livrer de
//! Métropole à Superviseur à bastion, mais pas jusqu'à la base du joueur : la marchandise sera déposée dans le
//! Superviseur le plus proche et le joueur devra la retirer. » « Les deux : dans le cas où la bourse de fret ne serait
//! pas accomplie dans le délai, les Superviseurs prendraient le relais en terminant la course. »
//!
//! Le moteur tient le train d'une base (locomotive et wagons en service, sa gare, quand il est libre) et calcule les
//! courses ; les envois eux-mêmes, qui passent d'une base à l'autre, sont gardés par le serveur (table
//! `fret_envois`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{self, Refus};
use crate::donnees::{Donnees, Point};
use crate::etat::{Commande, EtatBase, TUTO_LIBRE};
use crate::trajets::distance;
use crate::types::Ligue;

/// La compagnie des cargos d'un retrait en gare.
pub const COMPAGNIE: &str = "gare";

/// D950 : ce que porte un cargo ou un train qui transporte un colis.
pub const COLIS: &str = "colis";

/// Les règles du train (bloc `[train]` de `ligues.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesTrain {
    /// D951 : le train est fait d'un châssis train et d'un moteur rail.
    pub chassis: String,
    pub moteur: String,
    /// L'ancienne locomotive (D944), encore acceptée à la place des deux.
    pub locomotive: String,
    pub wagon: String,
    /// Sa vitesse à vide, en km/h de jeu (plus que tout véhicule).
    pub vitesse_kmh: f64,
    /// D951 : ce que coûte un train plein, en % de sa vitesse.
    pub charge_pct: f64,
    /// D951 : tourelles qu'il peut porter.
    pub tourelles_max: usize,
    /// D952 : au combat, la motrice : son blindage (comme celui d'un véhicule) et son armure.
    pub blindage: f64,
    pub armure: crate::armes::Armure,
    /// D952 : munitions à bord, au plus (kg).
    pub munitions_max_kg: f64,
    /// D958 : les tourelles d'un train de la Capitale, et les munitions (kg) de chacune.
    pub capitale_tourelles: Vec<String>,
    pub capitale_munitions_kg: f64,
    /// Les lignes ne vont pas en ligne droite : la distance à vol d'oiseau, multipliée.
    pub detour: f64,
    /// D1152 (Preda, 17/12, Q-K236 : « le train des Logistic en consomme ») : le carburant qu'il brûle par km de
    /// ligne (à vide comme chargé), pris à l'Entrepôt (la Cuve) du Logistic au départ de chaque course.
    #[serde(default)]
    pub carburant_kg_km: f64,
    /// D1172 : son réservoir (kg), rempli à chaque Métropole où il s'arrête.
    #[serde(default)]
    pub reservoir_kg: f64,
    /// Ce que porte un wagon (kg).
    pub wagon_kg: f64,
    pub wagons_max: u32,
    /// Les délais qu'un expéditeur peut laisser à la bourse (heures réelles).
    pub delais_h: Vec<u32>,
    /// Les Superviseurs qui finissent une course mettent ce multiple du temps du train.
    pub relais_facteur: f64,
    /// La vitesse du cargo qui va retirer en gare (km/h de jeu).
    pub retrait_kmh: f64,
    /// Envois d'un même colon en même temps.
    pub envois_max: usize,
}

/// D949 : les règles des colis (bloc `[colis]` de `ligues.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesColis {
    /// Colis d'un même colon pas encore arrivés au bout.
    pub par_colon_max: u32,
    /// D1132 : les tailles de paquet, de la plus petite à la plus grande.
    #[serde(rename = "taille")]
    pub tailles: Vec<TaillePaquet>,
}

/// D1132 (Preda, Q-K161 : « 3 tailles de paquets selon la capacité ») : une taille de paquet.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TaillePaquet {
    pub id: String,
    /// Le prix d'un paquet vide.
    #[ts(type = "number")]
    pub prix_tx: i64,
    /// Ce qu'il porte au plus (kg).
    pub poids_max_kg: f64,
    /// Objets différents qu'il contient au plus.
    pub objets_max: usize,
}

impl ReglesColis {
    /// D1132 : le plus petit paquet qui contient `objets` objets différents pesant `poids` kg.
    pub fn paquet(&self, poids: f64, objets: usize) -> Option<&TaillePaquet> {
        self.tailles
            .iter()
            .find(|t| poids <= t.poids_max_kg + 1e-6 && objets <= t.objets_max)
    }

    /// Le plus grand paquet.
    pub fn plus_grand(&self) -> Option<&TaillePaquet> {
        self.tailles.last()
    }
}

/// D949 : emballe dans un paquet acheté ce que le colon prend de son Entrepôt. Tout est vérifié avant de rien
/// prendre : soit le paquet est fait en entier, soit rien ne bouge. Rend le poids du colis et le prix du paquet (D1132 :
/// le plus petit qui contient tout).
pub fn emballer(
    d: &Donnees,
    etat: &mut EtatBase,
    contenu: &BTreeMap<String, f64>,
) -> Result<(f64, i64), Refus> {
    let r = &d.ligues.colis;
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let objets_max = r.plus_grand().map_or(0, |t| t.objets_max);
    if contenu.is_empty() || contenu.len() > objets_max {
        return Err(Refus::DemandeInvalide);
    }
    // D978 : on emballe avec le Packageur, un module du Chantier.
    if !etat.module_pose(
        crate::types::IdBatiment::Chantier,
        &d.production.chantier.packageur,
    ) {
        return Err(Refus::PackageurRequis);
    }
    let mut poids = 0.0;
    for (objet, &quantite) in contenu {
        let fiche = d.objet(objet).ok_or(Refus::PasEnVente)?;
        if objet == COLIS || crate::comptoir::interdit(d, objet) {
            return Err(Refus::InterditAuComptoir);
        }
        if !actions::quantite_valide(quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
            return Err(Refus::QuantiteInvalide);
        }
        if etat.stock(objet) + 1e-9 < quantite {
            return Err(Refus::ObjetAbsent);
        }
        poids += fiche.poids_kg * quantite;
    }
    let prix = r
        .paquet(poids, contenu.len())
        .ok_or(Refus::TropLourd)?
        .prix_tx;
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    for (objet, &quantite) in contenu {
        actions::prendre(etat, objet, quantite)?;
    }
    etat.tx -= prix;
    Ok((poids, prix))
}

/// D949 : le colis défait à la base : tout revient à l'Entrepôt, s'il a la place (le paquet, lui, est perdu).
pub fn deballer(
    d: &Donnees,
    etat: &mut EtatBase,
    contenu: &BTreeMap<String, f64>,
) -> Result<(), Refus> {
    // D1307 : les liquides à la Cuve, le reste à l'Entrepôt.
    actions::place_commande(d, etat, &articles_kg(d, contenu))?;
    for (objet, &quantite) in contenu {
        etat.ajouter(objet, quantite);
    }
    Ok(())
}

/// D950 : une urgence de course (bloc `[courses]` de `ligues.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Urgence {
    pub id: String,
    /// Ce que l'expéditeur paie, d'avance.
    #[ts(type = "number")]
    pub prix_tx: i64,
    /// Le temps qu'un Logistic a pour la prendre, en heures réelles ; passé, le service public s'en charge.
    pub prise_h: f64,
    /// Le temps qu'il a pour la livrer une fois le colis chargé, en heures réelles.
    pub livraison_h: f64,
}

/// D950 : les règles des courses.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCourses {
    pub urgences: Vec<Urgence>,
    /// Un colis arrivé que personne ne retire part à la seconde main après ce temps (heures réelles).
    pub retrait_h: f64,
}

impl ReglesCourses {
    pub fn urgence(&self, id: &str) -> Option<&Urgence> {
        self.urgences.iter().find(|u| u.id == id)
    }
}

/// D950 : l'expéditeur porte son colis à la gare la plus proche (D948 : « l'expéditeur doit se déplacer ») : un cargo
/// de son Quai fait l'aller et retour, et paie la course d'avance. Rend la gare de départ et l'instant où le colis y
/// arrive. Rien ne change si un refus tombe.
pub fn porter_colis(
    d: &Donnees,
    etat: &mut EtatBase,
    prix_tx: i64,
    instant: i64,
) -> Result<(String, i64), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let gare = gare_proche(d, etat.position(d)).ok_or(Refus::DemandeInvalide)?;
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    if !(0..=1_000_000_000).contains(&prix_tx) {
        return Err(Refus::DemandeInvalide);
    }
    if etat.tx < prix_tx {
        return Err(Refus::TxInsuffisants);
    }
    let aller = duree_retrait_s(d, etat, &gare).max(1);
    etat.tx -= prix_tx;
    etat.commandes.push(Commande {
        compagnie: COMPAGNIE.to_string(),
        objet: COLIS.to_string(),
        quantite: 1.0,
        brut_tx: 0,
        course_tx: 0,
        taxe_tx: 0,
        net_tx: 0,
        decote_tx: 0,
        scripte: false,
        depart: instant,
        arrivee: instant + 2 * aller,
        achat: false,
        plein: false,
        lignes: Vec::new(),
    });
    Ok((gare, instant + aller))
}

/// D953 : l'instant où le train serait chargé à la gare `de` (après ses courses et le trajet à vide), et le temps de
/// la course chargée jusqu'à `vers`.
pub fn prevoir(
    d: &Donnees,
    etat: &EtatBase,
    de: &str,
    vers: &str,
    poids: f64,
    instant: i64,
) -> Result<(i64, i64), Refus> {
    let train = etat.train.as_ref().ok_or(Refus::TrainAbsent)?;
    Ok((
        train.libre_a.max(instant) + duree_train_s(d, train, &train.gare, de, 0.0),
        duree_train_s(d, train, de, vers, poids),
    ))
}

/// D959 : un colis à bord d'une flotte, en route pour sa gare.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ColisAbord {
    pub colis: String,
    pub gare: String,
    pub poids_kg: f64,
    /// La flotte est tombée en route : le colis est perdu.
    #[serde(default)]
    pub perdu: bool,
    /// D960 : une flotte d'une autre planète l'attaque en route : le combat, déjà joué, tombe à son heure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub attaque: Option<crate::combat::Combat>,
}

/// D959 : un colis déposé en gare par une flotte (ou perdu en route), à l'instant dit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ColisDepose {
    pub colis: String,
    #[ts(type = "number")]
    pub instant: i64,
    pub perdu: bool,
    /// D960 : perdu parce que pillé (la course ne rend pas son prix).
    #[serde(default)]
    pub pille: bool,
}

/// Les derniers dépôts gardés pour le serveur.
const DEPOTS_GARDES: usize = 40;

/// D959 : vrai si la flotte, un colis à bord, ne peut pas aller à `but` (autre chose que sa gare).
pub fn colis_retient(d: &Donnees, flotte: &crate::flottes::Flotte, but: Point) -> bool {
    flotte.colis.as_ref().is_some_and(|c| {
        point(d, &c.gare).is_none_or(|g| distance(g, but) > d.flottes.regles.portee_u)
    })
}

/// D959 (D955, Preda, 14/12 : « une flotte attaquable » plutôt qu'un cargo) : la flotte `numero`, à la base, charge
/// le colis et part le porter à la gare la plus proche ; la course est payée d'avance. Tant qu'elle le porte, elle ne
/// va nulle part ailleurs. Rend la gare et l'heure prévue de son arrivée. Rien ne change si un refus tombe.
#[allow(clippy::too_many_arguments)]
pub fn porter_colis_flotte(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    colis: &str,
    poids_kg: f64,
    prix_tx: i64,
    instant: i64,
) -> Result<(String, i64), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let base = etat.position(d);
    let gare = gare_proche(d, base).ok_or(Refus::DemandeInvalide)?;
    let but = point(d, &gare).ok_or(Refus::DemandeInvalide)?;
    let flotte = etat
        .flottes
        .get(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if flotte.saut.is_some() || flotte.trajet.is_some() || !flotte.est_a(d, base) {
        return Err(Refus::PasSurPlace);
    }
    if flotte.colis.is_some() {
        return Err(Refus::FlotteOccupee);
    }
    if flotte.fret_kg(d) + poids_kg > flotte.soute_max_kg(d) + 1e-6 {
        return Err(Refus::SoutePleine);
    }
    if !(0..=1_000_000_000).contains(&prix_tx) {
        return Err(Refus::DemandeInvalide);
    }
    if etat.tx < prix_tx {
        return Err(Refus::TxInsuffisants);
    }
    flotte.depart_possible(d)?;
    let trajet = crate::flottes::trajet_ou_refus(d, etat, numero, but, instant)?;
    let arrivee = trajet.arrivee;
    etat.tx -= prix_tx;
    let f = &mut etat.flottes[numero];
    f.partir(trajet, instant);
    f.colis = Some(ColisAbord {
        colis: colis.to_string(),
        gare: gare.clone(),
        poids_kg,
        perdu: false,
        attaque: None,
    });
    Ok((gare, arrivee))
}

/// D959 : les flottes arrivées à leur gare y déposent leur colis ; celles tombées en route l'ont perdu. Le serveur lit
/// `colis_deposes` pour ouvrir la course (ou la clore).
pub fn suivre_colis(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    for numero in 0..etat.flottes.len() {
        let Some(mut c) = etat.flottes[numero].colis.clone() else {
            continue;
        };
        // D960 : attaqué en route ; tombé, le convoi a perdu son colis aux pilleurs.
        let mut pille = false;
        if let Some(combat) = c.attaque.clone().filter(|x| x.instant <= maintenant) {
            crate::interceptions::subir(d, etat, &combat);
            if let Some(a) = etat.flottes[numero].colis.as_mut() {
                a.attaque = None;
            }
            if combat
                .interception
                .as_ref()
                .is_some_and(|i| i.pillard_detruit)
            {
                pille = true;
                c.perdu = true;
            }
        }
        let f = &etat.flottes[numero];
        let fin = f.trajet.as_ref().and_then(|t| t.fin());
        let arrivee = match (&f.trajet, fin) {
            (None, _) => Some(maintenant),
            (Some(_), Some(t)) if t <= maintenant => Some(t),
            _ => None,
        };
        let a_la_gare = arrivee.is_some_and(|t| {
            point(d, &c.gare)
                .is_some_and(|g| distance(f.position_a(t), g) <= d.flottes.regles.portee_u)
        });
        let depot = if pille {
            Some((c.attaque.as_ref().map_or(maintenant, |x| x.instant), true))
        } else if c.perdu {
            Some((maintenant, true))
        } else if a_la_gare {
            arrivee.map(|t| (t, false))
        } else {
            None
        };
        if let Some((instant, perdu)) = depot {
            etat.flottes[numero].colis = None;
            etat.colis_deposes.push(ColisDepose {
                colis: c.colis.clone(),
                instant,
                perdu,
                pille,
            });
            let trop = etat.colis_deposes.len().saturating_sub(DEPOTS_GARDES);
            etat.colis_deposes.drain(..trop);
            let note = if perdu {
                crate::journal::Evenement::ColisPerdu { flotte: numero }
            } else {
                crate::journal::Evenement::ColisDepose {
                    flotte: numero,
                    gare: c.gare.clone(),
                }
            };
            crate::journal::noter(etat, instant, note);
        }
    }
}

/// D950 : le train charge un colis à la gare `de` pour `vers`. Il doit pouvoir le porter, et l'avoir livré dans
/// `delai_s` après l'avoir chargé, sinon rien ne change. D953 : il ne charge pas avant `pas_avant` (il attend en
/// gare une ligne libre). Rend l'instant du chargement et celui de l'arrivée.
#[allow(clippy::too_many_arguments)]
pub fn charger_colis(
    d: &Donnees,
    etat: &mut EtatBase,
    de: &str,
    vers: &str,
    poids: f64,
    delai_s: i64,
    pas_avant: i64,
    instant: i64,
) -> Result<(i64, i64), Refus> {
    logistic(etat)?;
    let (prevu, duree) = prevoir(d, etat, de, vers, poids, instant)?;
    if duree > delai_s {
        return Err(Refus::CourseTropLongue);
    }
    let charge = prevu.max(pas_avant);
    let arrivee = course(d, etat, de, vers, (COLIS, 1.0, poids), instant, charge)?;
    Ok((charge, arrivee))
}

/// D950 : un colis arrivé en gare est retiré : un cargo de son Quai va le chercher et range son contenu à l'Entrepôt.
/// Rend l'instant de son arrivée à la base.
pub fn retirer_colis(
    d: &Donnees,
    etat: &mut EtatBase,
    gare: &str,
    contenu: &BTreeMap<String, f64>,
    instant: i64,
) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if point(d, gare).is_none() || contenu.is_empty() {
        return Err(Refus::DemandeInvalide);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    // D1307 : les liquides à la Cuve, le reste à l'Entrepôt.
    actions::place_commande(d, etat, &articles_kg(d, contenu))?;
    let lignes: Vec<actions::Materiau> = contenu
        .iter()
        .map(|(o, &q)| actions::Materiau {
            objet: o.clone(),
            quantite: q,
        })
        .collect();
    let premier = lignes[0].clone();
    let arrivee = instant + duree_retrait_s(d, etat, gare).max(1);
    etat.commandes.push(Commande {
        compagnie: COMPAGNIE.to_string(),
        objet: premier.objet,
        quantite: premier.quantite,
        brut_tx: 0,
        course_tx: 0,
        taxe_tx: 0,
        net_tx: 0,
        decote_tx: 0,
        scripte: false,
        depart: instant,
        arrivee,
        achat: true,
        plein: false,
        lignes: if lignes.len() > 1 { lignes } else { Vec::new() },
    });
    Ok(arrivee)
}

/// Le train d'un Logistic, en service.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Train {
    pub wagons: u32,
    /// La gare où il est, ou où il arrive (`superviseur:N`, `metropole:…`).
    pub gare: String,
    /// L'instant où il a fini ses courses.
    #[ts(type = "number")]
    pub libre_a: i64,
    /// Ses courses pas encore finies.
    #[serde(default)]
    pub courses: Vec<Course>,
    /// D951 : ce dont il est fait (châssis et moteur rail) ; vide pour un train d'avant, fait d'une locomotive.
    #[serde(default)]
    pub pieces: Vec<String>,
    /// D951 : les tourelles montées dessus.
    #[serde(default)]
    pub tourelles: Vec<String>,
    /// D952 : les munitions à bord, pour ses tourelles.
    #[serde(default)]
    pub munitions: BTreeMap<String, f64>,
    /// D1172 : le carburant de son réservoir (kg) ; aucun dit : plein.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub carburant_kg: Option<f64>,
    /// D1479 : les attaques de pilleurs qui l'attendent en route, déjà jouées : leur rapport vient à leur heure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<crate::combat::Combat>>", optional)]
    pub attaques: Vec<crate::combat::Combat>,
}

impl Train {
    /// D1172 : le carburant à bord (kg).
    pub fn carburant(&self, d: &Donnees) -> f64 {
        self.carburant_kg.unwrap_or(d.ligues.train.reservoir_kg)
    }
}

/// D1172 : une gare de Métropole, où le train fait le plein.
pub fn est_metropole(gare: &str) -> bool {
    gare.starts_with("metropole:")
}

/// D1172 (Preda, 17/12, Q-K238) : le carburant d'une course, tronçon par tronçon : le plein à chaque Métropole où il
/// s'arrête (la gare où il attend, celle du départ, celle de l'arrivée). Rend ce qui reste à bord à l'arrivée et ce
/// qu'il a acheté en route ; aucun : il n'a pas assez à bord pour un tronçon.
pub fn plein_course(d: &Donnees, train: &Train, de: &str, vers: &str) -> Option<(f64, f64)> {
    let r = &d.ligues.train;
    let mut bord = train.carburant(d).min(r.reservoir_kg);
    let mut achat = 0.0;
    let mut plein = |gare: &str, bord: &mut f64| {
        if est_metropole(gare) {
            achat += (r.reservoir_kg - *bord).max(0.0);
            *bord = r.reservoir_kg;
        }
    };
    for (gare, km) in [
        (train.gare.as_str(), km_ligne(d, &train.gare, de)),
        (de, km_ligne(d, de, vers)),
    ] {
        plein(gare, &mut bord);
        let brule = (km * r.carburant_kg_km).ceil();
        if bord + 1e-6 < brule {
            return None;
        }
        bord -= brule;
    }
    plein(vers, &mut bord);
    Some((bord.max(0.0), achat))
}

/// Une course du train : d'une gare à l'autre, avec un envoi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Course {
    pub de: String,
    pub vers: String,
    pub objet: String,
    pub quantite: f64,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
}

/// Les gares : les Superviseurs, les Métropoles et la Capitale.
pub fn gares(d: &Donnees) -> Vec<(String, Point)> {
    crate::superviseurs::structures(d)
}

/// La gare d'une base : le Superviseur le plus proche (une Métropole s'il n'y en a pas).
pub fn gare_proche(d: &Donnees, ici: Point) -> Option<String> {
    let loin = |p: Point| distance(p, ici);
    d.carte
        .superviseurs
        .iter()
        .enumerate()
        .min_by(|a, b| loin(*a.1).total_cmp(&loin(*b.1)))
        .map(|(rang, _)| crate::superviseurs::cible(rang))
        .or_else(|| {
            gares(d)
                .into_iter()
                .min_by(|a, b| loin(a.1).total_cmp(&loin(b.1)))
                .map(|(id, _)| id)
        })
}

/// La place d'une gare.
pub fn point(d: &Donnees, gare: &str) -> Option<Point> {
    crate::logistique::point(d, gare)
}

fn secondes(d: &Donnees, kmh: f64, de: Point, vers: Point, detour: f64) -> i64 {
    // D831 : des km/h de jeu ; le temps du jeu va JEU_PAR_REEL fois plus vite.
    let u_s = kmh * crate::calendrier::JEU_PAR_REEL / d.flottes.regles.km_par_u / 3600.0;
    if u_s <= 0.0 {
        return 0;
    }
    (distance(de, vers) * detour / u_s).ceil() as i64
}

/// D961 : le temps du train à vide d'un point à l'autre (les étapes des trains de la Capitale).
pub fn duree_points_s(d: &Donnees, de: Point, vers: Point) -> i64 {
    let r = &d.ligues.train;
    secondes(d, r.vitesse_kmh, de, vers, r.detour)
}

/// Le temps du train d'une gare à l'autre, à vide et sans tourelle.
pub fn duree_s(d: &Donnees, de: &str, vers: &str) -> i64 {
    duree_vitesse_s(d, d.ligues.train.vitesse_kmh, de, vers)
}

fn duree_vitesse_s(d: &Donnees, kmh: f64, de: &str, vers: &str) -> i64 {
    match (point(d, de), point(d, vers)) {
        (Some(a), Some(b)) => secondes(d, kmh, a, b, d.ligues.train.detour),
        _ => 0,
    }
}

/// D951 : le poids de ses tourelles ; D952 : et de ses munitions.
pub fn tourelles_kg(d: &Donnees, train: &Train) -> f64 {
    train.tourelles.iter().map(|t| d.poids_kg(t)).sum::<f64>()
        + train
            .munitions
            .iter()
            .map(|(o, q)| q * d.poids_kg(o))
            .sum::<f64>()
}

/// D951 (D948 : « sa vitesse dépend de son chargement ») : sa vitesse quand il porte `poids` kg ; ses tourelles
/// comptent dans la charge. Plein, il perd `charge_pct` % de sa vitesse à vide.
pub fn vitesse_kmh(d: &Donnees, train: &Train, poids: f64) -> f64 {
    let r = &d.ligues.train;
    let part = ((poids + tourelles_kg(d, train)) / capacite_kg(d, train).max(1.0)).clamp(0.0, 1.0);
    r.vitesse_kmh * (1.0 - r.charge_pct / 100.0 * part)
}

/// D1152 : les km de ligne d'une gare à l'autre (détours compris).
pub fn km_ligne(d: &Donnees, de: &str, vers: &str) -> f64 {
    match (point(d, de), point(d, vers)) {
        (Some(a), Some(b)) => distance(a, b) * d.ligues.train.detour * d.flottes.regles.km_par_u,
        _ => 0.0,
    }
}

/// D1152 : le carburant d'une course du train : il rejoint `de` à vide, puis file jusqu'à `vers`.
pub fn carburant_course_kg(d: &Donnees, train: &Train, de: &str, vers: &str) -> f64 {
    ((km_ligne(d, &train.gare, de) + km_ligne(d, de, vers)) * d.ligues.train.carburant_kg_km).ceil()
}

/// D951 : le temps de ce train d'une gare à l'autre avec `poids` kg à bord.
pub fn duree_train_s(d: &Donnees, train: &Train, de: &str, vers: &str, poids: f64) -> i64 {
    duree_vitesse_s(d, vitesse_kmh(d, train, poids), de, vers)
}

/// D951 (D948 : « il utilise un emplacement de flotte ») : les emplacements de flotte libres pour les flottes ; le
/// train en service prend le dernier. Un train mis en service avant D951 à côté d'une flotte formée là ne la cache
/// pas : elle reste à sa place tant qu'elle a des véhicules.
pub fn emplacements_flottes(d: &Donnees, etat: &EtatBase) -> usize {
    let tous = d
        .production
        .spatioport
        .flottes(etat.niveau(crate::types::IdBatiment::Spatioport)) as usize;
    emplacements_libres(etat, tous)
}

/// D951 : les emplacements de flotte libres sur `tous`, selon le train et ce qui est formé au dernier.
pub fn emplacements_libres(etat: &EtatBase, tous: usize) -> usize {
    let dernier_pris = tous
        .checked_sub(1)
        .and_then(|i| etat.flottes.get(i))
        .is_some_and(|f| !f.libre());
    if etat.train.is_some() && !dernier_pris {
        tous.saturating_sub(1)
    } else {
        tous
    }
}

/// Le temps des Superviseurs qui finissent une course que personne n'a prise.
pub fn duree_relais_s(d: &Donnees, de: &str, vers: &str) -> i64 {
    (duree_s(d, de, vers) as f64 * d.ligues.train.relais_facteur).ceil() as i64
}

/// Le temps du cargo qui va retirer un envoi en gare et le ramène à la base.
pub fn duree_retrait_s(d: &Donnees, etat: &EtatBase, gare: &str) -> i64 {
    point(d, gare).map_or(0, |p| {
        secondes(d, d.ligues.train.retrait_kmh, p, etat.position(d), 1.0)
    })
}

/// Ce que porte le train (kg).
pub fn capacite_kg(d: &Donnees, train: &Train) -> f64 {
    f64::from(train.wagons) * d.ligues.train.wagon_kg
}

pub(crate) fn logistic(etat: &EtatBase) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if etat.ligue != Some(Ligue::Logistic) {
        return Err(Refus::LigueRequise);
    }
    // D1403 (Preda, 20/12 : « elle permet de gérer ses propres trains et les commandes en cours ou à prendre ») : le
    // train et la bourse de fret se gèrent depuis la Gare de la colonie.
    if !etat.installes.contains(&crate::types::IdBatiment::Gare) {
        return Err(Refus::GareRequise);
    }
    Ok(())
}

fn libre(etat: &EtatBase, instant: i64) -> Result<&Train, Refus> {
    let train = etat.train.as_ref().ok_or(Refus::TrainAbsent)?;
    if train.libre_a > instant {
        return Err(Refus::TrainOccupe);
    }
    Ok(train)
}

/// Met en service la locomotive et `wagons` wagons de l'Entrepôt, à la gare de la base.
pub fn mettre_en_service(
    d: &Donnees,
    etat: &mut EtatBase,
    wagons: u32,
    instant: i64,
) -> Result<(), Refus> {
    logistic(etat)?;
    let r = &d.ligues.train;
    if etat.train.is_some() {
        return Err(Refus::DejaInstalle);
    }
    if wagons == 0 || wagons > r.wagons_max {
        return Err(Refus::QuantiteInvalide);
    }
    // D951 : un châssis train et un moteur rail ; à défaut, une ancienne locomotive.
    let pieces = if etat.stock(&r.chassis) >= 1.0 && etat.stock(&r.moteur) >= 1.0 {
        vec![r.chassis.clone(), r.moteur.clone()]
    } else if etat.stock(&r.locomotive) >= 1.0 {
        vec![r.locomotive.clone()]
    } else {
        return Err(Refus::ObjetAbsent);
    };
    if etat.stock(&r.wagon) < f64::from(wagons) {
        return Err(Refus::ObjetAbsent);
    }
    // D951 : il prend le dernier emplacement de flotte, qui doit être libre.
    let dernier = emplacements_flottes(d, etat);
    if dernier == 0 {
        return Err(Refus::EmplacementInconnu);
    }
    if etat.flottes.get(dernier - 1).is_some_and(|f| !f.libre()) {
        return Err(Refus::EmplacementTrainPris);
    }
    let gare = gare_proche(d, etat.position(d)).ok_or(Refus::DemandeInvalide)?;
    for p in &pieces {
        actions::prendre(etat, p, 1.0)?;
    }
    actions::prendre(etat, &r.wagon, f64::from(wagons))?;
    etat.train = Some(Train {
        wagons,
        gare,
        libre_a: instant,
        courses: Vec::new(),
        pieces,
        tourelles: Vec::new(),
        munitions: BTreeMap::new(),
        carburant_kg: None,
        attaques: Vec::new(),
    });
    Ok(())
}

/// Attelle ou dételle des wagons (le train à l'arrêt) : ils viennent de l'Entrepôt ou y retournent.
pub fn atteler(d: &Donnees, etat: &mut EtatBase, wagons: u32, instant: i64) -> Result<(), Refus> {
    logistic(etat)?;
    let r = &d.ligues.train;
    let avant = libre(etat, instant)?.wagons;
    if wagons == 0 || wagons > r.wagons_max {
        return Err(Refus::QuantiteInvalide);
    }
    if wagons > avant {
        if etat.stock(&r.wagon) < f64::from(wagons - avant) {
            return Err(Refus::ObjetAbsent);
        }
        actions::prendre(etat, &r.wagon, f64::from(wagons - avant))?;
    } else if wagons < avant {
        etat.ajouter(&r.wagon, f64::from(avant - wagons));
    }
    if let Some(train) = etat.train.as_mut() {
        train.wagons = wagons;
    }
    Ok(())
}

/// Retire le train du service (à l'arrêt) : ses pièces, ses wagons et ses tourelles reviennent à l'Entrepôt.
pub fn ranger(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Result<(), Refus> {
    libre(etat, instant)?;
    let r = &d.ligues.train;
    let Some(train) = etat.train.take() else {
        return Err(Refus::TrainAbsent);
    };
    if train.pieces.is_empty() {
        etat.ajouter(&r.locomotive, 1.0);
    }
    for p in train.pieces.iter().chain(&train.tourelles) {
        etat.ajouter(p, 1.0);
    }
    for (objet, &kg) in &train.munitions {
        etat.ajouter(objet, kg);
    }
    etat.ajouter(&r.wagon, f64::from(train.wagons));
    Ok(())
}

/// D951 : monte une tourelle de l'Entrepôt sur le train à l'arrêt.
pub fn monter_tourelle(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    instant: i64,
) -> Result<(), Refus> {
    logistic(etat)?;
    let n = libre(etat, instant)?.tourelles.len();
    if crate::armes::lire(&d.flottes.tourelles, objet).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    if n >= d.ligues.train.tourelles_max {
        return Err(Refus::PlusDePlace);
    }
    if etat.stock(objet) < 1.0 {
        return Err(Refus::ObjetAbsent);
    }
    actions::prendre(etat, objet, 1.0)?;
    if let Some(train) = etat.train.as_mut() {
        train.tourelles.push(objet.to_string());
    }
    Ok(())
}

/// D952 : règle à `kg` les munitions `objet` à bord du train à l'arrêt : le surplus est pris à l'Entrepôt, le reste
/// y revient.
pub fn regler_munitions(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    kg: f64,
    instant: i64,
) -> Result<(), Refus> {
    logistic(etat)?;
    let train = libre(etat, instant)?;
    let est_munition = d
        .flottes
        .tourelles
        .familles
        .iter()
        .any(|f| format!("munitions_{}", f.id) == objet);
    if !est_munition || !kg.is_finite() || kg < 0.0 {
        return Err(Refus::DemandeInvalide);
    }
    let avant = train.munitions.get(objet).copied().unwrap_or(0.0);
    let autres: f64 = train
        .munitions
        .iter()
        .filter(|(o, _)| o.as_str() != objet)
        .map(|(_, q)| q)
        .sum();
    if autres + kg > d.ligues.train.munitions_max_kg + 1e-6 {
        return Err(Refus::PlusDePlace);
    }
    if kg > avant {
        if etat.stock(objet) + 1e-6 < kg - avant {
            return Err(Refus::ObjetAbsent);
        }
        actions::prendre(etat, objet, kg - avant)?;
    } else if kg < avant {
        let rendu = (avant - kg) * d.poids_kg(objet);
        if etat.poids_entrepot_kg(d) + rendu > actions::limite_entrepot_kg(d, etat) + 1e-6 {
            return Err(Refus::EntrepotPlein);
        }
        etat.ajouter(objet, avant - kg);
    }
    if let Some(train) = etat.train.as_mut() {
        if kg <= 1e-9 {
            train.munitions.remove(objet);
        } else {
            train.munitions.insert(objet.to_string(), kg);
        }
    }
    Ok(())
}

/// D951 : démonte une tourelle du train à l'arrêt ; elle revient à l'Entrepôt.
pub fn demonter_tourelle(
    d: &Donnees,
    etat: &mut EtatBase,
    position: usize,
    instant: i64,
) -> Result<(), Refus> {
    let train = libre(etat, instant)?;
    let objet = train
        .tourelles
        .get(position)
        .cloned()
        .ok_or(Refus::EmplacementVide)?;
    if etat.poids_entrepot_kg(d) + d.poids_kg(&objet) > actions::limite_entrepot_kg(d, etat) + 1e-6
    {
        return Err(Refus::EntrepotPlein);
    }
    if let Some(train) = etat.train.as_mut() {
        train.tourelles.remove(position);
    }
    etat.ajouter(&objet, 1.0);
    Ok(())
}

/// Le poids d'un envoi.
/// D1307 : un contenu en (objet, kg), pour la place qu'il prend à la base.
fn articles_kg<'a>(d: &Donnees, contenu: &'a BTreeMap<String, f64>) -> Vec<(&'a str, f64)> {
    contenu
        .iter()
        .map(|(o, &q)| (o.as_str(), poids_kg(d, o, q)))
        .collect()
}

pub fn poids_kg(d: &Donnees, objet: &str, quantite: f64) -> f64 {
    d.objet(objet).map_or(0.0, |f| f.poids_kg * quantite)
}

/// Le train fait une course : il rejoint la gare de départ, puis file à celle d'arrivée. Ses courses se suivent : il
/// part quand il a fini la précédente. Rend l'instant de son arrivée.
fn course(
    d: &Donnees,
    etat: &mut EtatBase,
    de: &str,
    vers: &str,
    // Ce qu'il porte : l'objet, sa quantité, son poids.
    (objet, quantite, poids): (&str, f64, f64),
    instant: i64,
    // D953 : il ne charge pas avant cet instant (une ligne libre).
    pas_avant: i64,
) -> Result<i64, Refus> {
    logistic(etat)?;
    let train = etat.train.as_ref().ok_or(Refus::TrainAbsent)?;
    if point(d, de).is_none() || point(d, vers).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    if poids > capacite_kg(d, train) + 1e-6 {
        return Err(Refus::TropLourd);
    }
    // D1152 puis D1172 : il brûle le carburant de son réservoir, et fait le plein aux Métropoles (payé à leur prix) ;
    // sans assez à bord pour un tronçon, il ne part pas.
    let (reste, achat) = plein_course(d, train, de, vers).ok_or(Refus::TrainASec)?;
    let prix = (achat * crate::front::prix(d, "carburant")).ceil() as i64;
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    let depart = train.libre_a.max(instant);
    // D951 : il rejoint la gare de départ à vide, puis file chargé ; D953 : s'il attend une ligne, il part plus tard.
    let charge = (depart + duree_train_s(d, train, &train.gare, de, 0.0)).max(pas_avant);
    let arrivee = charge + duree_train_s(d, train, de, vers, poids);
    if let Some(train) = etat.train.as_mut() {
        train.courses.retain(|c| c.arrivee > instant);
        train.courses.push(Course {
            de: de.to_string(),
            vers: vers.to_string(),
            objet: objet.to_string(),
            quantite,
            depart,
            arrivee,
        });
        train.gare = vers.to_string();
        train.libre_a = arrivee;
        train.carburant_kg = Some(reste);
    }
    etat.tx -= prix;
    Ok(arrivee)
}

/// Le train prend un envoi de la bourse (ou du Logistic lui-même). Rend l'instant de son arrivée en gare.
pub fn prendre_envoi(
    d: &Donnees,
    etat: &mut EtatBase,
    de: &str,
    vers: &str,
    objet: &str,
    quantite: f64,
    instant: i64,
) -> Result<i64, Refus> {
    let poids = poids_kg(d, objet, quantite);
    course(d, etat, de, vers, (objet, quantite, poids), instant, 0)
}

/// D946 : le train ravitaille un bastion. Il charge munitions, carburant et plaques de l'Entrepôt à la gare de la
/// base, file jusqu'à la gare du Superviseur le plus proche du bastion, qui le livre. Seul ce qui tient dans le dépôt
/// part. Le Logistic touche la prime entière (comme s'il l'avait portée lui-même) quand le serveur verse la livraison.
pub fn livrer_bastion(
    d: &Donnees,
    etat: &mut EtatBase,
    bastion: usize,
    munitions_kg: f64,
    carburant_kg: f64,
    plaques: f64,
    instant: i64,
) -> Result<i64, Refus> {
    logistic(etat)?;
    let fiche = d
        .carte
        .bastions
        .get(bastion)
        .ok_or(Refus::DemandeInvalide)?;
    let valides = [munitions_kg, carburant_kg, plaques]
        .iter()
        .all(|q| q.is_finite() && *q >= 0.0);
    if !valides || plaques.fract() != 0.0 || munitions_kg + carburant_kg + plaques <= 0.0 {
        return Err(Refus::QuantiteInvalide);
    }
    for (objet, n) in [
        ("munitions_normale", munitions_kg),
        ("carburant", carburant_kg),
        ("plaque", plaques),
    ] {
        if etat.stock(objet) + 1e-6 < n {
            return Err(Refus::ObjetAbsent);
        }
    }
    let toutes = crate::front::regles_ici(d, etat);
    let (pm, pc, pp) =
        crate::front::connu(d, etat, bastion, instant).place(toutes.bastion(bastion));
    if munitions_kg > pm + 1e-6 || carburant_kg > pc + 1e-6 || plaques > pp + 1e-6 {
        return Err(Refus::DepotPlein);
    }
    let de = gare_proche(d, etat.position(d)).ok_or(Refus::DemandeInvalide)?;
    let vers = crate::front::superviseur_de(d, fiche.point)
        .map(crate::superviseurs::cible)
        .ok_or(Refus::DemandeInvalide)?;
    let poids = munitions_kg + carburant_kg + poids_kg(d, "plaque", plaques);
    let en_gare = course(
        d,
        etat,
        &de,
        &vers,
        (&format!("bastion:{bastion}"), poids, poids),
        instant,
        0,
    )?;
    // Le Superviseur porte la cargaison de sa gare au bastion.
    let arrivee = en_gare + d.front.logistique.livraison_s;
    for (objet, n) in [
        ("munitions_normale", munitions_kg),
        ("carburant", carburant_kg),
        ("plaque", plaques),
    ] {
        if n > 0.0 {
            actions::prendre(etat, objet, n)?;
        }
    }
    let (prime_tx, civisme) = crate::front::prime(d, munitions_kg, carburant_kg, plaques);
    etat.livraisons_bastions
        .push(crate::front::LivraisonBastion {
            bastion,
            instant,
            arrivee,
            munitions_kg,
            carburant_kg,
            plaques,
            voie: crate::front::Voie::Train,
            prime_tx,
            civisme,
            acheminement_tx: 0,
            nettoyage: false,
            superviseur: None,
        });
    let note = crate::journal::Evenement::Ravitaillement {
        bastion,
        voie: crate::front::Voie::Train,
        munitions_kg,
        carburant_kg,
        plaques,
        arrivee,
        acheminement_tx: 0,
    };
    crate::journal::noter(etat, instant, note);
    Ok(arrivee)
}

/// D947 : ce qu'un envoi de la bourse peut porter à un bastion.
pub const OBJETS_FRONT: [&str; 3] = ["munitions_normale", "carburant", "plaque"];

/// D947 : la gare d'un bastion (celle du Superviseur le plus proche).
pub fn gare_bastion(d: &Donnees, bastion: usize) -> Option<String> {
    let fiche = d.carte.bastions.get(bastion)?;
    crate::front::superviseur_de(d, fiche.point).map(crate::superviseurs::cible)
}

/// D947 : la livraison au bastion d'un envoi de la bourse, arrivé en gare à `en_gare` (le Superviseur fait la
/// dernière étape). La prime et le civisme entiers sont à l'expéditeur.
pub fn livraison_envoi(
    d: &Donnees,
    bastion: usize,
    objet: &str,
    quantite: f64,
    instant: i64,
    en_gare: i64,
    voie: crate::front::Voie,
) -> crate::front::LivraisonBastion {
    let de = |o: &str| if objet == o { quantite } else { 0.0 };
    let (munitions_kg, carburant_kg, plaques) =
        (de("munitions_normale"), de("carburant"), de("plaque"));
    let (prime_tx, civisme) = crate::front::prime(d, munitions_kg, carburant_kg, plaques);
    crate::front::LivraisonBastion {
        bastion,
        instant,
        arrivee: en_gare + d.front.logistique.livraison_s,
        munitions_kg,
        carburant_kg,
        plaques,
        voie,
        prime_tx,
        civisme,
        acheminement_tx: 0,
        nettoyage: false,
        superviseur: None,
    }
}

/// D947 : un envoi de la bourse pour un bastion : munitions, carburant ou plaques, dans la place de son dépôt.
pub fn pour_bastion(
    d: &Donnees,
    etat: &EtatBase,
    bastion: usize,
    objet: &str,
    quantite: f64,
    instant: i64,
) -> Result<(), Refus> {
    if d.carte.bastions.get(bastion).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    let rang = OBJETS_FRONT
        .iter()
        .position(|o| *o == objet)
        .ok_or(Refus::ObjetRefuse)?;
    let toutes = crate::front::regles_ici(d, etat);
    let (pm, pc, pp) =
        crate::front::connu(d, etat, bastion, instant).place(toutes.bastion(bastion));
    if quantite > [pm, pc, pp][rang] + 1e-6 {
        return Err(Refus::DepotPlein);
    }
    Ok(())
}

/// Un envoi part à la bourse : la marchandise quitte l'Entrepôt (déposée en gare), le prix offert est payé d'avance.
pub fn envoyer(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    quantite: f64,
    prix_tx: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let fiche = d.objet(objet).ok_or(Refus::PasEnVente)?;
    if crate::comptoir::interdit(d, objet) {
        return Err(Refus::InterditAuComptoir);
    }
    if !actions::quantite_valide(quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
        return Err(Refus::QuantiteInvalide);
    }
    if !(0..=1_000_000_000).contains(&prix_tx) {
        return Err(Refus::DemandeInvalide);
    }
    if etat.tx < prix_tx {
        return Err(Refus::TxInsuffisants);
    }
    actions::prendre(etat, objet, quantite)?;
    etat.tx -= prix_tx;
    Ok(())
}

/// Un envoi annulé avant qu'un train le prenne : la marchandise et le prix reviennent.
pub fn annuler(etat: &mut EtatBase, objet: &str, quantite: f64, prix_tx: i64) {
    etat.ajouter(objet, quantite);
    etat.tx += prix_tx;
}

/// Le Logistic touche le prix de l'envoi qu'il prend.
pub fn payer(etat: &mut EtatBase, prix_tx: i64) {
    etat.tx += prix_tx;
}

/// Retire un envoi arrivé en gare : un cargo (un Quai occupé) va le chercher et le range à l'Entrepôt.
pub fn retirer(
    d: &Donnees,
    etat: &mut EtatBase,
    gare: &str,
    objet: &str,
    quantite: f64,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    // D1307 : un liquide à la Cuve, le reste à l'Entrepôt.
    actions::place_commande(d, etat, &[(objet, poids_kg(d, objet, quantite))])?;
    etat.commandes.push(Commande {
        compagnie: COMPAGNIE.to_string(),
        objet: objet.to_string(),
        quantite,
        brut_tx: 0,
        course_tx: 0,
        taxe_tx: 0,
        net_tx: 0,
        decote_tx: 0,
        scripte: false,
        depart: instant,
        arrivee: instant + duree_retrait_s(d, etat, gare).max(1),
        achat: true,
        plein: false,
        lignes: Vec::new(),
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    const T0: i64 = 1_800_000_000;

    fn logisticien() -> EtatBase {
        let mut etat = EtatBase::neuve(T0);
        etat.tutoriel = TUTO_LIBRE;
        etat.ligue = Some(Ligue::Logistic);
        etat.ajouter("locomotive", 1.0);
        etat.ajouter("wagon", 3.0);
        // D1152 : le train brûle le carburant de l'Entrepôt.
        etat.ajouter("carburant", 10_000.0);
        etat
    }

    /// D1403 : sans Gare installée, ni train ni bourse de fret.
    #[test]
    fn sans_gare_pas_de_train() {
        let d = donnees();
        let mut etat = logisticien();
        etat.installes
            .retain(|b| *b != crate::types::IdBatiment::Gare);
        assert_eq!(
            mettre_en_service(d, &mut etat, 1, T0),
            Err(Refus::GareRequise)
        );
    }

    #[test]
    fn le_train_file_de_gare_en_gare() {
        let d = donnees();
        let r = &d.ligues.train;
        let mut etat = logisticien();
        assert_eq!(
            mettre_en_service(d, &mut etat, 4, T0),
            Err(Refus::ObjetAbsent)
        );
        mettre_en_service(d, &mut etat, 2, T0).unwrap();
        assert_eq!(etat.stock("wagon"), 1.0);
        assert_eq!(etat.stock("locomotive"), 0.0);
        let train = etat.train.clone().unwrap();
        assert_eq!(capacite_kg(d, &train), 2.0 * r.wagon_kg);
        // Plus vite que tout véhicule.
        let plus_vite = d
            .flottes
            .vaisseaux
            .iter()
            .map(|t| t.vitesse_terre_kmh.max(t.vitesse_air_kmh))
            .fold(0.0, f64::max);
        assert!(r.vitesse_kmh > plus_vite);

        let gares = gares(d);
        let (de, vers) = (gares[0].0.clone(), gares[gares.len() - 1].0.clone());
        // Trop lourd pour deux wagons.
        let tonnes = 2.0 * r.wagon_kg / d.objet("plaque").unwrap().poids_kg + 1.0;
        assert_eq!(
            prendre_envoi(d, &mut etat, &de, &vers, "plaque", tonnes.ceil(), T0),
            Err(Refus::TropLourd)
        );
        let arrivee = prendre_envoi(d, &mut etat, &de, &vers, "vis", 10.0, T0).unwrap();
        let attendu = duree_s(d, &train.gare, &de) + duree_s(d, &de, &vers);
        assert_eq!(arrivee, T0 + attendu);
        assert!(duree_relais_s(d, &de, &vers) > duree_s(d, &de, &vers));
        // Une deuxième course attend la fin de la première.
        let suite = prendre_envoi(d, &mut etat, &vers, &de, "vis", 10.0, T0).unwrap();
        assert_eq!(suite, arrivee + duree_s(d, &vers, &de));
        // En route, on ne dételle ni ne range.
        assert_eq!(atteler(d, &mut etat, 3, T0), Err(Refus::TrainOccupe));
        assert_eq!(ranger(d, &mut etat, T0), Err(Refus::TrainOccupe));
        atteler(d, &mut etat, 3, suite).unwrap();
        assert_eq!(etat.stock("wagon"), 0.0);
        ranger(d, &mut etat, suite).unwrap();
        assert!(etat.train.is_none());
        assert_eq!(etat.stock("wagon"), 3.0);
        assert_eq!(etat.stock("locomotive"), 1.0);
    }

    /// D946 : le train porte munitions, carburant et plaques à un bastion ; seul ce qui tient dans le dépôt part.
    #[test]
    fn un_colis_s_emballe_en_entier_ou_pas_du_tout() {
        let d = donnees();
        let mut etat = logisticien();
        etat.tx = 1_000;
        etat.ajouter("munitions_normale", 300.0);
        etat.ajouter("plaque", 4.0);
        let mut contenu = BTreeMap::new();
        contenu.insert("munitions_normale".to_string(), 200.0);
        contenu.insert("plaque".to_string(), 5.0);
        // D978 : sans le Packageur au Chantier, on n'emballe pas.
        assert_eq!(
            emballer(d, &mut etat, &contenu),
            Err(Refus::PackageurRequis)
        );
        etat.modules.insert(
            crate::types::IdBatiment::Chantier,
            vec![d.production.chantier.packageur.clone()],
        );
        // Il manque une plaque : rien ne bouge, même pas les munitions.
        assert_eq!(emballer(d, &mut etat, &contenu), Err(Refus::ObjetAbsent));
        assert_eq!(
            (
                etat.stock("munitions_normale"),
                etat.stock("plaque"),
                etat.tx
            ),
            (300.0, 4.0, 1_000)
        );
        contenu.insert("plaque".to_string(), 1.5);
        assert_eq!(
            emballer(d, &mut etat, &contenu),
            Err(Refus::QuantiteInvalide)
        );
        contenu.insert("plaque".to_string(), 4.0);
        let (poids, prix) = emballer(d, &mut etat, &contenu).unwrap();
        // D1132 : deux objets, moins de 2 t : le petit paquet.
        assert_eq!(prix, d.ligues.colis.tailles[0].prix_tx);
        assert!((poids - (200.0 + 4.0 * d.objet("plaque").unwrap().poids_kg)).abs() < 1e-6);
        assert_eq!(
            (etat.stock("munitions_normale"), etat.stock("plaque")),
            (100.0, 0.0)
        );
        assert_eq!(etat.tx, 1_000 - prix);
        let r = &d.ligues.colis;
        assert_eq!(r.paquet(5_000.0, 2).map(|t| t.id.as_str()), Some("moyen"));
        assert_eq!(r.paquet(100.0, 10).map(|t| t.id.as_str()), Some("grand"));
        assert!(r.paquet(25_000.0, 1).is_none());
        deballer(d, &mut etat, &contenu).unwrap();
        assert_eq!(
            (etat.stock("munitions_normale"), etat.stock("plaque")),
            (300.0, 4.0)
        );
        // Trop lourd pour un paquet.
        etat.ajouter("munitions_normale", 30_000.0);
        let lourd = BTreeMap::from([("munitions_normale".to_string(), 25_000.0)]);
        assert_eq!(emballer(d, &mut etat, &lourd), Err(Refus::TropLourd));
        assert_eq!(
            emballer(d, &mut etat, &BTreeMap::new()),
            Err(Refus::DemandeInvalide)
        );
    }

    /// D951 : le train est fait d'un châssis train et d'un moteur rail, prend le dernier emplacement de flotte, porte
    /// des tourelles et va moins vite chargé.
    #[test]
    fn le_train_est_un_vaisseau() {
        let d = donnees();
        let r = &d.ligues.train;
        let mut etat = EtatBase::neuve(T0);
        etat.tutoriel = TUTO_LIBRE;
        etat.ligue = Some(Ligue::Logistic);
        etat.ajouter("carburant", 10_000.0);
        etat.ajouter("wagon", 2.0);
        etat.ajouter(&r.chassis, 1.0);
        assert_eq!(
            mettre_en_service(d, &mut etat, 2, T0),
            Err(Refus::ObjetAbsent)
        );
        etat.ajouter(&r.moteur, 1.0);
        // Une flotte formée au dernier emplacement le bloque.
        let tous = emplacements_flottes(d, &etat);
        let mut flotte = crate::flottes::Flotte::vide(etat.position(d));
        flotte
            .vaisseaux
            .push(crate::flottes::Vaisseau::d_usine(d, "buggy"));
        while etat.flottes.len() < tous {
            etat.flottes
                .push(crate::flottes::Flotte::vide(etat.position(d)));
        }
        etat.flottes[tous - 1] = flotte;
        assert_eq!(
            mettre_en_service(d, &mut etat, 2, T0),
            Err(Refus::EmplacementTrainPris)
        );
        etat.flottes[tous - 1].vaisseaux.clear();
        mettre_en_service(d, &mut etat, 2, T0).unwrap();
        assert_eq!(emplacements_flottes(d, &etat), tous - 1);
        assert_eq!(etat.stock(&r.chassis) + etat.stock(&r.moteur), 0.0);

        // Plus lent chargé ; les tourelles comptent.
        let train = etat.train.clone().unwrap();
        let gares = gares(d);
        let (de, vers) = (gares[0].0.clone(), gares[gares.len() - 1].0.clone());
        let vide = duree_train_s(d, &train, &de, &vers, 0.0);
        let plein = duree_train_s(d, &train, &de, &vers, capacite_kg(d, &train));
        assert_eq!(vide, duree_s(d, &de, &vers));
        assert!(plein as f64 > vide as f64 * 1.5);
        assert!(
            (vitesse_kmh(d, &train, capacite_kg(d, &train))
                - r.vitesse_kmh * (1.0 - r.charge_pct / 100.0))
                .abs()
                < 1e-9
        );

        let tourelle = "tourelle_percante_1";
        assert_eq!(
            monter_tourelle(d, &mut etat, tourelle, T0),
            Err(Refus::ObjetAbsent)
        );
        assert_eq!(
            monter_tourelle(d, &mut etat, "plaque", T0),
            Err(Refus::DemandeInvalide)
        );
        etat.ajouter(tourelle, 10.0);
        for _ in 0..r.tourelles_max {
            monter_tourelle(d, &mut etat, tourelle, T0).unwrap();
        }
        assert_eq!(
            monter_tourelle(d, &mut etat, tourelle, T0),
            Err(Refus::PlusDePlace)
        );
        let arme = etat.train.clone().unwrap();
        assert!(duree_train_s(d, &arme, &de, &vers, 0.0) > vide);
        demonter_tourelle(d, &mut etat, 0, T0).unwrap();
        assert_eq!(
            demonter_tourelle(d, &mut etat, 9, T0),
            Err(Refus::EmplacementVide)
        );
        // En route, on ne touche pas aux tourelles.
        let arrivee = prendre_envoi(d, &mut etat, &de, &vers, "plaque", 10.0, T0).unwrap();
        assert_eq!(
            monter_tourelle(d, &mut etat, tourelle, T0),
            Err(Refus::TrainOccupe)
        );
        // Rangé : châssis, moteur et tourelles reviennent.
        ranger(d, &mut etat, arrivee).unwrap();
        assert_eq!(etat.stock(&r.chassis), 1.0);
        assert_eq!(etat.stock(&r.moteur), 1.0);
        assert_eq!(etat.stock(tourelle), 10.0);
        assert_eq!(emplacements_flottes(d, &etat), tous);
        // Un train d'avant D951, à côté d'une flotte formée au dernier emplacement, ne la cache pas.
        etat.ajouter("locomotive", 1.0);
        mettre_en_service(d, &mut etat, 1, arrivee).unwrap();
        // Châssis et moteur passent avant une ancienne locomotive.
        assert_eq!(
            etat.train.as_ref().unwrap().pieces,
            vec![r.chassis.clone(), r.moteur.clone()]
        );
        assert_eq!(etat.stock("locomotive"), 1.0);
        etat.flottes[tous - 1]
            .vaisseaux
            .push(crate::flottes::Vaisseau::d_usine(d, "buggy"));
        assert_eq!(emplacements_flottes(d, &etat), tous);
        etat.flottes[tous - 1].vaisseaux.clear();
        ranger(d, &mut etat, arrivee).unwrap();
        assert_eq!(etat.stock("locomotive"), 1.0);
    }

    /// D959 : une flotte porte le colis à la gare ; elle ne va pas ailleurs, ne se défait pas, et le dépose à l'arrivée ;
    /// tombée en route, le colis est perdu.
    #[test]
    fn une_flotte_porte_le_colis_a_la_gare() {
        let d = donnees();
        let mut etat = EtatBase::neuve(T0);
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 1_000;
        let base = etat.position(d);
        let mut f = crate::flottes::Flotte::vide(base);
        // D1129 : à sec, une flotte ne part pas.
        f.soute.insert("carburant".into(), 200.0);
        f.vaisseaux
            .push(crate::flottes::Vaisseau::d_usine(d, "buggy"));
        etat.flottes.push(f);
        assert_eq!(
            porter_colis_flotte(d, &mut etat, 0, "k1", 1.0e9, 150, T0),
            Err(Refus::SoutePleine)
        );
        let (gare, arrivee) = porter_colis_flotte(d, &mut etat, 0, "k1", 50.0, 150, T0).unwrap();
        assert_eq!(etat.tx, 850);
        assert!(arrivee > T0);
        assert_eq!(
            porter_colis_flotte(d, &mut etat, 0, "k2", 50.0, 150, T0),
            Err(Refus::PasSurPlace)
        );
        // Ailleurs que la gare : refusé.
        let ailleurs = [base[0] + 400.0, base[1] + 400.0];
        assert!(colis_retient(d, &etat.flottes[0], ailleurs));
        assert!(!colis_retient(
            d,
            &etat.flottes[0],
            point(d, &gare).unwrap()
        ));
        assert!(crate::flottes::preparer(d, &etat, 0, ailleurs, T0).is_none());
        // Avant l'arrivée, rien ; à l'arrivée, déposé.
        suivre_colis(d, &mut etat, arrivee - 1);
        assert!(etat.colis_deposes.is_empty());
        suivre_colis(d, &mut etat, arrivee);
        assert_eq!(
            etat.colis_deposes,
            vec![ColisDepose {
                colis: "k1".into(),
                instant: arrivee,
                perdu: false,
                pille: false
            }]
        );
        assert!(etat.flottes[0].colis.is_none());
        // Tombée en route : perdu.
        etat.flottes[0].colis = Some(ColisAbord {
            colis: "k3".into(),
            gare: gare.clone(),
            poids_kg: 10.0,
            perdu: false,
            attaque: None,
        });
        etat.flottes[0].tomber(d, base);
        suivre_colis(d, &mut etat, arrivee + 10);
        assert!(etat
            .colis_deposes
            .last()
            .is_some_and(|c| c.colis == "k3" && c.perdu));
    }

    /// D952 : les munitions à bord, réglées en gare : prises à l'Entrepôt, rendues, plafonnées, comptées dans la charge.
    #[test]
    fn les_munitions_du_train() {
        let d = donnees();
        let r = &d.ligues.train;
        let mut etat = logisticien();
        mettre_en_service(d, &mut etat, 1, T0).unwrap();
        let vide = vitesse_kmh(d, etat.train.as_ref().unwrap(), 0.0);
        assert_eq!(
            regler_munitions(d, &mut etat, "plaque", 10.0, T0),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            regler_munitions(d, &mut etat, "munitions_percante", 50.0, T0),
            Err(Refus::ObjetAbsent)
        );
        etat.ajouter("munitions_percante", 1_000.0);
        etat.ajouter("munitions_siege", 1_000.0);
        regler_munitions(d, &mut etat, "munitions_percante", 300.0, T0).unwrap();
        assert_eq!(etat.stock("munitions_percante"), 700.0);
        assert_eq!(
            regler_munitions(d, &mut etat, "munitions_siege", r.munitions_max_kg, T0),
            Err(Refus::PlusDePlace)
        );
        assert!(vitesse_kmh(d, etat.train.as_ref().unwrap(), 0.0) < vide);
        regler_munitions(d, &mut etat, "munitions_percante", 100.0, T0).unwrap();
        assert_eq!(etat.stock("munitions_percante"), 900.0);
        ranger(d, &mut etat, T0).unwrap();
        assert_eq!(etat.stock("munitions_percante"), 1_000.0);
    }

    /// D951 : le cadeau d'adhésion Logistic est le plan du châssis, qui se fait au Chantier ; le moteur rail, chez les
    /// Workers (D1602 : à leur Assembleuse) ; la locomotive ne se fabrique plus.
    #[test]
    fn le_plan_du_chassis_train() {
        let d = donnees();
        let r = &d.ligues.train;
        let chantier = &d.production.chantier.recettes;
        let chassis = chantier.iter().find(|x| x.sortie == r.chassis).unwrap();
        assert!(chassis
            .entrees
            .iter()
            .any(|e| e.objet == "plan_chassis_train"));
        assert!(chassis.ligue.is_none());
        let ateliers = &d.production.assembleuse.recettes;
        let moteur = ateliers.iter().find(|x| x.sortie == r.moteur).unwrap();
        assert!(moteur.entrees.len() > 1);
        assert_eq!(
            d.article("kit_assembleuse").and_then(|a| a.ligue),
            Some(Ligue::Worker)
        );
        assert!(!chantier.iter().any(|x| x.sortie == r.locomotive));
        let logistic = d
            .ligues
            .ligues
            .iter()
            .find(|l| l.id == Ligue::Logistic)
            .unwrap();
        assert!(logistic
            .cadeaux
            .iter()
            .any(|c| c.objet == "plan_chassis_train"));
    }

    #[test]
    fn un_colis_va_a_la_gare_en_train_puis_a_la_base() {
        let d = donnees();
        let mut etat = logisticien();
        etat.tx = 1_000;
        // Trop cher : rien ne bouge.
        assert_eq!(
            porter_colis(d, &mut etat, 5_000, T0),
            Err(Refus::TxInsuffisants)
        );
        assert_eq!((etat.commandes.len(), etat.tx), (0, 1_000));
        let (gare, en_gare) = porter_colis(d, &mut etat, 150, T0).unwrap();
        assert!(en_gare > T0);
        assert_eq!(etat.tx, 850);
        let cargo = etat.commandes.last().unwrap().clone();
        assert_eq!(
            (cargo.objet.as_str(), cargo.achat, cargo.arrivee),
            (COLIS, false, T0 + 2 * (en_gare - T0))
        );
        // Le cargo rentre sans rien rapporter ni rien payer.
        etat.livrer(d, cargo.arrivee);
        assert_eq!((etat.commandes.len(), etat.tx), (0, 850));
        // Le train : pas encore en service, puis un délai impossible, puis la course.
        let vers = crate::superviseurs::structures(d)
            .into_iter()
            .map(|(id, _)| id)
            .find(|id| *id != gare)
            .unwrap();
        let t1 = cargo.arrivee;
        assert_eq!(
            charger_colis(d, &mut etat, &gare, &vers, 500.0, 3600, 0, t1),
            Err(Refus::TrainAbsent)
        );
        mettre_en_service(d, &mut etat, 1, t1).unwrap();
        assert_eq!(
            charger_colis(d, &mut etat, &gare, &vers, 500.0, 0, 0, t1),
            Err(Refus::CourseTropLongue)
        );
        assert!(etat.train.as_ref().unwrap().courses.is_empty());
        let (charge, arrivee) =
            charger_colis(d, &mut etat, &gare, &vers, 500.0, 3600, 0, t1).unwrap();
        assert!(charge >= t1 && arrivee >= charge && arrivee <= charge + 3600);
        assert_eq!(etat.train.as_ref().unwrap().gare, vers);
        // Le destinataire fait chercher le contenu : un cargo, plusieurs lignes.
        let contenu = BTreeMap::from([
            ("munitions_normale".to_string(), 100.0),
            ("plaque".to_string(), 2.0),
        ]);
        let retour = retirer_colis(d, &mut etat, &vers, &contenu, t1).unwrap();
        let cargo = etat.commandes.last().unwrap();
        assert_eq!(
            (cargo.achat, cargo.lignes.len(), cargo.arrivee),
            (true, 2, retour)
        );
        etat.livrer(d, retour);
        assert_eq!(
            (etat.stock("munitions_normale"), etat.stock("plaque")),
            (100.0, 2.0)
        );
    }

    /// D1172 (Preda, 17/12, Q-K238 : « le train a un réservoir, qu'il remplit en passant à une Métropole ») : il brûle
    /// le carburant de son réservoir ; il fait le plein à chaque Métropole où il s'arrête, au prix de la Métropole ; sans
    /// assez à bord pour un tronçon, il ne part pas.
    #[test]
    fn le_train_fait_le_plein_aux_metropoles() {
        let d = donnees();
        let r = &d.ligues.train;
        let villes: Vec<String> = d
            .carte
            .villes
            .keys()
            .map(|v| format!("metropole:{v}"))
            .collect();
        let sup = |k: usize| crate::superviseurs::cible(k);
        let mut train = Train {
            wagons: 1,
            gare: sup(0),
            libre_a: 0,
            courses: Vec::new(),
            pieces: Vec::new(),
            tourelles: Vec::new(),
            munitions: BTreeMap::new(),
            carburant_kg: None,
            attaques: Vec::new(),
        };
        // Plein au départ : une course entre deux Superviseurs brûle ce qu'il faut, sans rien acheter.
        let (reste, achat) = plein_course(d, &train, &sup(0), &sup(1)).unwrap();
        let km = km_ligne(d, &sup(0), &sup(1));
        assert!((r.reservoir_kg - reste - (km * r.carburant_kg_km).ceil()).abs() < 1e-6);
        assert_eq!(achat, 0.0);
        // Presque vide : il ne part pas ; vers une Métropole d'où il est, il fait le plein avant de partir.
        train.carburant_kg = Some(1.0);
        assert!(plein_course(d, &train, &sup(0), &sup(1)).is_none());
        train.gare = villes[0].clone();
        let (reste, achat) = plein_course(d, &train, &villes[0], &sup(0)).unwrap();
        assert!((achat - (r.reservoir_kg - 1.0)).abs() < 1e-6);
        assert!(reste < r.reservoir_kg);
        // Arrivé à une Métropole, il refait le plein : il repart plein.
        train.gare = sup(0);
        train.carburant_kg = None;
        let (reste, achat) = plein_course(d, &train, &sup(0), &villes[0]).unwrap();
        assert_eq!(reste, r.reservoir_kg);
        assert!(achat > 0.0);
        // Le plein se paie au prix de la Métropole.
        let mut etat = logisticien();
        mettre_en_service(d, &mut etat, 1, T0).unwrap();
        etat.train.as_mut().unwrap().carburant_kg = Some(800.0);
        let gare = etat.train.as_ref().unwrap().gare.clone();
        let tx = etat.tx;
        let (_, achat) = plein_course(d, etat.train.as_ref().unwrap(), &gare, &villes[0]).unwrap();
        prendre_envoi(d, &mut etat, &gare, &villes[0], "plaque", 1.0, T0).unwrap();
        let prix = (achat * crate::front::prix(d, "carburant")).ceil() as i64;
        assert_eq!(tx - etat.tx, prix);
        assert!(prix > 0);
    }

    #[test]
    fn le_train_ravitaille_un_bastion() {
        let d = donnees();
        let mut etat = logisticien();
        etat.ajouter("munitions_normale", 3_000.0);
        etat.ajouter("carburant", 500.0);
        etat.ajouter("plaque", 10.0);
        assert_eq!(
            livrer_bastion(d, &mut etat, 0, 500.0, 0.0, 0.0, T0),
            Err(Refus::TrainAbsent)
        );
        mettre_en_service(d, &mut etat, 1, T0).unwrap();
        let r = crate::front::regles_ici(d, &etat);
        let (pm, _, _) = crate::front::connu(d, &etat, 0, T0).place(r.bastion(0));
        assert_eq!(
            livrer_bastion(d, &mut etat, 0, pm + 100.0, 0.0, 0.0, T0),
            Err(Refus::DepotPlein)
        );
        let m = pm.min(1_000.0);
        let arrivee = livrer_bastion(d, &mut etat, 0, m, 400.0, 0.0, T0).unwrap();
        assert!(arrivee > T0);
        assert_eq!(etat.stock("munitions_normale"), 3_000.0 - m);
        // D1172 : 400 kg livrés ; le train brûle le carburant de son réservoir, pas celui de l'Entrepôt.
        assert_eq!(etat.stock("carburant"), 10_500.0 - 400.0);
        assert!(etat.train.as_ref().unwrap().carburant(d) < d.ligues.train.reservoir_kg);
        let l = etat.livraisons_bastions.last().unwrap();
        assert_eq!(
            (l.voie, l.arrivee, l.acheminement_tx),
            (crate::front::Voie::Train, arrivee, 0)
        );
        let (prime, _) = crate::front::prime(d, m, 400.0, 0.0);
        assert_eq!(l.prime_tx, prime);
        // Le train est en route : la course suivante attend.
        assert!(etat.train.as_ref().unwrap().libre_a > T0);
    }

    #[test]
    fn seul_un_logistic_met_le_train_en_service() {
        let d = donnees();
        let mut etat = logisticien();
        etat.ligue = Some(Ligue::Worker);
        assert_eq!(
            mettre_en_service(d, &mut etat, 1, T0),
            Err(Refus::LigueRequise)
        );
    }

    #[test]
    fn un_envoi_part_et_se_retire_en_gare() {
        let d = donnees();
        let mut etat = EtatBase::neuve(T0);
        etat.tutoriel = TUTO_LIBRE;
        etat.ajouter("plaque", 20.0);
        let tx = etat.tx;
        assert_eq!(
            envoyer(d, &mut etat, "plaque", 30.0, 100),
            Err(Refus::ObjetAbsent)
        );
        envoyer(d, &mut etat, "plaque", 20.0, 100).unwrap();
        assert_eq!(etat.stock("plaque"), 0.0);
        assert_eq!(etat.tx, tx - 100);
        annuler(&mut etat, "plaque", 20.0, 100);
        assert_eq!(etat.stock("plaque"), 20.0);
        assert_eq!(etat.tx, tx);
        let gare = gare_proche(d, etat.position(d)).unwrap();
        retirer(d, &mut etat, &gare, "plaque", 5.0, T0).unwrap();
        let cargo = etat.commandes.last().unwrap();
        assert_eq!(cargo.compagnie, COMPAGNIE);
        assert!(cargo.achat && cargo.arrivee > T0);
    }
}
