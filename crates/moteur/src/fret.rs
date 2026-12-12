//! Le train de la ligue Logistic et la bourse de fret (D945, Jonathan, 11/12).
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
    pub locomotive: String,
    pub wagon: String,
    /// Sa vitesse, en km/h de jeu (plus que tout véhicule).
    pub vitesse_kmh: f64,
    /// Les lignes ne vont pas en ligne droite : la distance à vol d'oiseau, multipliée.
    pub detour: f64,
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
    /// Le prix d'un paquet vide.
    #[ts(type = "number")]
    pub prix_tx: i64,
    /// Ce qu'un paquet porte au plus (kg).
    pub poids_max_kg: f64,
    /// Objets différents dans un même paquet.
    pub objets_max: usize,
    /// Colis d'un même colon pas encore arrivés au bout.
    pub par_colon_max: u32,
}

/// D949 : emballe dans un paquet acheté ce que le colon prend de son Entrepôt. Tout est vérifié avant de rien
/// prendre : soit le paquet est fait en entier, soit rien ne bouge. Rend le poids du colis.
pub fn emballer(
    d: &Donnees,
    etat: &mut EtatBase,
    contenu: &BTreeMap<String, f64>,
) -> Result<f64, Refus> {
    let r = &d.ligues.colis;
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if contenu.is_empty() || contenu.len() > r.objets_max {
        return Err(Refus::DemandeInvalide);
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
    if poids > r.poids_max_kg + 1e-6 {
        return Err(Refus::TropLourd);
    }
    if etat.tx < r.prix_tx {
        return Err(Refus::TxInsuffisants);
    }
    for (objet, &quantite) in contenu {
        actions::prendre(etat, objet, quantite)?;
    }
    etat.tx -= r.prix_tx;
    Ok(poids)
}

/// D949 : le colis défait à la base : tout revient à l'Entrepôt, s'il a la place (le paquet, lui, est perdu).
pub fn deballer(
    d: &Donnees,
    etat: &mut EtatBase,
    contenu: &BTreeMap<String, f64>,
) -> Result<(), Refus> {
    let poids: f64 = contenu.iter().map(|(o, &q)| poids_kg(d, o, q)).sum();
    if etat.poids_entrepot_kg(d) + etat.poids_attendu_kg(d) + poids
        > actions::limite_entrepot_kg(d, etat) + 1e-6
    {
        return Err(Refus::EntrepotPlein);
    }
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
        lignes: Vec::new(),
    });
    Ok((gare, instant + aller))
}

/// D950 : le train charge un colis à la gare `de` pour `vers`. Il doit pouvoir le porter, et l'avoir livré dans
/// `delai_s` après l'avoir chargé, sinon rien ne change. Rend l'instant du chargement et celui de l'arrivée.
pub fn charger_colis(
    d: &Donnees,
    etat: &mut EtatBase,
    de: &str,
    vers: &str,
    poids: f64,
    delai_s: i64,
    instant: i64,
) -> Result<(i64, i64), Refus> {
    logistic(etat)?;
    let train = etat.train.as_ref().ok_or(Refus::TrainAbsent)?;
    let charge = train.libre_a.max(instant) + duree_s(d, &train.gare, de);
    if charge + duree_s(d, de, vers) > charge + delai_s {
        return Err(Refus::CourseTropLongue);
    }
    let arrivee = course(d, etat, de, vers, (COLIS, 1.0, poids), instant)?;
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
    let poids: f64 = contenu.iter().map(|(o, &q)| poids_kg(d, o, q)).sum();
    if etat.poids_entrepot_kg(d) + etat.poids_attendu_kg(d) + poids
        > actions::limite_entrepot_kg(d, etat) + 1e-6
    {
        return Err(Refus::EntrepotPlein);
    }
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

/// Le temps du train d'une gare à l'autre.
pub fn duree_s(d: &Donnees, de: &str, vers: &str) -> i64 {
    let r = &d.ligues.train;
    match (point(d, de), point(d, vers)) {
        (Some(a), Some(b)) => secondes(d, r.vitesse_kmh, a, b, r.detour),
        _ => 0,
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

fn logistic(etat: &EtatBase) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if etat.ligue != Some(Ligue::Logistic) {
        return Err(Refus::LigueRequise);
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
    if etat.stock(&r.locomotive) < 1.0 || etat.stock(&r.wagon) < f64::from(wagons) {
        return Err(Refus::ObjetAbsent);
    }
    let gare = gare_proche(d, etat.position(d)).ok_or(Refus::DemandeInvalide)?;
    actions::prendre(etat, &r.locomotive, 1.0)?;
    actions::prendre(etat, &r.wagon, f64::from(wagons))?;
    etat.train = Some(Train {
        wagons,
        gare,
        libre_a: instant,
        courses: Vec::new(),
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
        actions::prendre(etat, &r.wagon, f64::from(wagons - avant))?;
    } else if wagons < avant {
        etat.ajouter(&r.wagon, f64::from(avant - wagons));
    }
    if let Some(train) = etat.train.as_mut() {
        train.wagons = wagons;
    }
    Ok(())
}

/// Retire le train du service (à l'arrêt) : locomotive et wagons reviennent à l'Entrepôt.
pub fn ranger(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Result<(), Refus> {
    let wagons = libre(etat, instant)?.wagons;
    let r = &d.ligues.train;
    etat.train = None;
    etat.ajouter(&r.locomotive, 1.0);
    etat.ajouter(&r.wagon, f64::from(wagons));
    Ok(())
}

/// Le poids d'un envoi.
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
) -> Result<i64, Refus> {
    logistic(etat)?;
    let train = etat.train.as_ref().ok_or(Refus::TrainAbsent)?;
    if point(d, de).is_none() || point(d, vers).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    if poids > capacite_kg(d, train) + 1e-6 {
        return Err(Refus::TropLourd);
    }
    let depart = train.libre_a.max(instant);
    let arrivee = depart + duree_s(d, &train.gare, de) + duree_s(d, de, vers);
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
    }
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
    course(d, etat, de, vers, (objet, quantite, poids), instant)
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
        ("munitions", munitions_kg),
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
    )?;
    // Le Superviseur porte la cargaison de sa gare au bastion.
    let arrivee = en_gare + d.front.logistique.livraison_s;
    for (objet, n) in [
        ("munitions", munitions_kg),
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
pub const OBJETS_FRONT: [&str; 3] = ["munitions", "carburant", "plaque"];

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
    let (munitions_kg, carburant_kg, plaques) = (de("munitions"), de("carburant"), de("plaque"));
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
    let poids_apres =
        etat.poids_entrepot_kg(d) + etat.poids_attendu_kg(d) + poids_kg(d, objet, quantite);
    if poids_apres > actions::limite_entrepot_kg(d, etat) + 1e-6 {
        return Err(Refus::EntrepotPlein);
    }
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
        etat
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
        let arrivee = prendre_envoi(d, &mut etat, &de, &vers, "plaque", 10.0, T0).unwrap();
        let attendu = duree_s(d, &train.gare, &de) + duree_s(d, &de, &vers);
        assert_eq!(arrivee, T0 + attendu);
        assert!(duree_relais_s(d, &de, &vers) > duree_s(d, &de, &vers));
        // Une deuxième course attend la fin de la première.
        let suite = prendre_envoi(d, &mut etat, &vers, &de, "plaque", 10.0, T0).unwrap();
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
        etat.ajouter("munitions", 300.0);
        etat.ajouter("plaque", 4.0);
        let mut contenu = BTreeMap::new();
        contenu.insert("munitions".to_string(), 200.0);
        contenu.insert("plaque".to_string(), 5.0);
        // Il manque une plaque : rien ne bouge, même pas les munitions.
        assert_eq!(emballer(d, &mut etat, &contenu), Err(Refus::ObjetAbsent));
        assert_eq!(
            (etat.stock("munitions"), etat.stock("plaque"), etat.tx),
            (300.0, 4.0, 1_000)
        );
        contenu.insert("plaque".to_string(), 1.5);
        assert_eq!(
            emballer(d, &mut etat, &contenu),
            Err(Refus::QuantiteInvalide)
        );
        contenu.insert("plaque".to_string(), 4.0);
        let poids = emballer(d, &mut etat, &contenu).unwrap();
        assert!((poids - (200.0 + 4.0 * d.objet("plaque").unwrap().poids_kg)).abs() < 1e-6);
        assert_eq!(
            (etat.stock("munitions"), etat.stock("plaque")),
            (100.0, 0.0)
        );
        assert_eq!(etat.tx, 1_000 - d.ligues.colis.prix_tx);
        deballer(d, &mut etat, &contenu).unwrap();
        assert_eq!(
            (etat.stock("munitions"), etat.stock("plaque")),
            (300.0, 4.0)
        );
        // Trop lourd pour un paquet.
        etat.ajouter("munitions", 30_000.0);
        let lourd = BTreeMap::from([("munitions".to_string(), 25_000.0)]);
        assert_eq!(emballer(d, &mut etat, &lourd), Err(Refus::TropLourd));
        assert_eq!(
            emballer(d, &mut etat, &BTreeMap::new()),
            Err(Refus::DemandeInvalide)
        );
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
            charger_colis(d, &mut etat, &gare, &vers, 500.0, 3600, t1),
            Err(Refus::TrainAbsent)
        );
        mettre_en_service(d, &mut etat, 1, t1).unwrap();
        assert_eq!(
            charger_colis(d, &mut etat, &gare, &vers, 500.0, 0, t1),
            Err(Refus::CourseTropLongue)
        );
        assert!(etat.train.as_ref().unwrap().courses.is_empty());
        let (charge, arrivee) = charger_colis(d, &mut etat, &gare, &vers, 500.0, 3600, t1).unwrap();
        assert!(charge >= t1 && arrivee >= charge && arrivee <= charge + 3600);
        assert_eq!(etat.train.as_ref().unwrap().gare, vers);
        // Le destinataire fait chercher le contenu : un cargo, plusieurs lignes.
        let contenu = BTreeMap::from([
            ("munitions".to_string(), 100.0),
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
            (etat.stock("munitions"), etat.stock("plaque")),
            (100.0, 2.0)
        );
    }

    #[test]
    fn le_train_ravitaille_un_bastion() {
        let d = donnees();
        let mut etat = logisticien();
        etat.ajouter("munitions", 3_000.0);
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
        assert_eq!(etat.stock("munitions"), 3_000.0 - m);
        assert_eq!(etat.stock("carburant"), 100.0);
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
