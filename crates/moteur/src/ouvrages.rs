//! D1873 à D1876 (Preda, 26/12) : ce qu'une flotte arrêtée sur un point fait autrement que ramasser ou combattre.
//! - Extraire (D1873) un filon au sol, ou un astéroïde : cela prend du temps. L'Extracteur en est le maître ; un autre
//!   véhicule y arrive, lentement, avec une Foreuse de bord dans son Atelier. Un astéroïde ne se prend qu'à l'Extracteur volant.
//! - Ravitailler (D1874) un convoi en panne, avec le carburant de la flotte : « une mission ravitaillement ».
//! - Réparer (D1876) un véhicule ou une infrastructure de l'État avec un Réparateur et des plaques.
//! - Couper la route d'un fugitif (D1875) : son véhicule abîmé va de halte en halte ; on l'attend à la prochaine.
//!
//! Extraire et réparer occupent la flotte : elle ne part pas avant la fin, ou avant que le colon l'arrête.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;
use crate::evenements::{Butin, SorteEvenement};
use crate::flottes::{Flotte, Vaisseau};
use crate::interet::PointInteret;
use crate::trajets;

pub const FUGITIF: &str = "fugitif";

/// `flottes.toml [extraction]`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesExtraction {
    /// Le châssis fait pour cela, et ce qu'il sort par seconde réelle.
    pub vaisseau: String,
    pub vaisseau_kg_s: f64,
    /// Le module d'Atelier qui le permet, lentement, aux autres véhicules.
    pub module: String,
    pub module_kg_s: f64,
}

/// Ce qu'une flotte est en train de faire sur un point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Ouvrage {
    /// La sorte d'événement (`filon`, `asteroide`, `panne`, `avarie`).
    pub sorte: String,
    /// Le point du colon d'où sort le minerai : s'il arrête avant la fin, le reste y retourne.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub numero: Option<u32>,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
    /// Ce qui sera en soute à la fin, et ce que paie l'État.
    pub contenu: BTreeMap<String, f64>,
    #[ts(type = "number")]
    pub prime_tx: i64,
}

/// D1877 (Preda, 26/12 : « Coursier (Intercepteur) : amener un médicament à la Métropole ou autre infrastructure gouv, sinon la
/// personne décède ») : où le médicament est attendu, et le temps pour l'y porter une fois pris.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Medicament {
    /// Le lieu de l'État (`superviseurs::structures`).
    pub structure: String,
    pub point: Point,
    #[ts(type = "number")]
    pub duree_s: i64,
}

/// Le médicament à bord d'une flotte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MedicamentABord {
    pub structure: String,
    pub point: Point,
    /// Après cette heure, il est trop tard.
    #[ts(type = "number")]
    pub avant: i64,
    #[ts(type = "number")]
    pub prime_tx: i64,
}

/// L'Intercepteur : le seul à qui l'on confie une course, et celui qui en donne le temps.
const COURSIER: &str = "buggy";

impl Ouvrage {
    /// La part faite à cette heure, de 0 à 1.
    fn part(&self, t: i64) -> f64 {
        ((t - self.debut) as f64 / (self.fin - self.debut).max(1) as f64).clamp(0.0, 1.0)
    }
}

/// Une halte du fugitif : il y est de `de` à `a`, puis roule jusqu'à la suivante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Halte {
    pub point: Point,
    #[ts(type = "number")]
    pub de: i64,
    #[ts(type = "number")]
    pub a: i64,
}

/// Où est un butin à cette heure : seul un fugitif bouge.
pub fn position(b: &Butin, t: i64) -> Point {
    let Some(k) = b.haltes.iter().rposition(|h| h.de <= t) else {
        return b.point;
    };
    let h = &b.haltes[k];
    match b.haltes.get(k + 1) {
        Some(s) if t > h.a => {
            let x = (t - h.a) as f64 / (s.de - h.a).max(1) as f64;
            [0, 1].map(|i| h.point[i] + x * (s.point[i] - h.point[i]))
        }
        _ => h.point,
    }
}

/// Les haltes d'un fugitif parti de `centre` : chacune en terrain libre, en ligne droite depuis la précédente.
pub(crate) fn haltes(
    sorte: &SorteEvenement,
    centre: Point,
    debut: i64,
    tire: &dyn Fn(usize) -> f64,
    libre: &dyn Fn(Point) -> bool,
) -> Vec<Halte> {
    let n = i64::from(sorte.haltes.max(1));
    let route = ((sorte.duree_s - n * sorte.halte_s) / (n - 1).max(1)).max(1);
    let mut liste = vec![Halte {
        point: centre,
        de: debut,
        a: debut + sorte.halte_s,
    }];
    for k in 1..n {
        let ici = liste[liste.len() - 1].point;
        let r = k as usize * 3;
        let loin = sorte.rayon_u * (0.6 + 0.4 * tire(r));
        let suivante = (0..12).find_map(|e| {
            let angle = (tire(r + 1) + f64::from(e) / 12.0) * std::f64::consts::TAU;
            let p = trajets::ramener([ici[0] + loin * angle.cos(), ici[1] + loin * angle.sin()]);
            let pas = (trajets::distance(ici, p) / 8.0).ceil().max(1.0) as u32;
            (trajets::distance(ici, p) > 0.5 * loin
                && liste
                    .iter()
                    .all(|h| trajets::distance(h.point, p) > 0.5 * loin)
                && (1..=pas).all(|i| {
                    let x = f64::from(i) / f64::from(pas);
                    libre([0, 1].map(|j| ici[j] + x * (p[j] - ici[j])))
                }))
            .then_some(p)
        });
        let de = debut + k * (sorte.halte_s + route);
        // Cerné par l'eau ou la roche, il reste où il est.
        liste.push(Halte {
            point: suivante.unwrap_or(ici),
            de,
            a: de + sorte.halte_s,
        });
    }
    liste
}

/// Vrai si ce véhicule est un Extracteur en état.
fn extracteur(d: &Donnees, v: &Vaisseau) -> bool {
    v.modele == d.flottes.extraction.vaisseau && v.degats_pct < 100.0
}

/// Ce que la flotte sort par seconde de cette sorte de point (zéro : elle n'a pas ce qu'il faut).
pub fn debit_kg_s(d: &Donnees, f: &Flotte, sorte: &SorteEvenement) -> f64 {
    let r = &d.flottes.extraction;
    f.vaisseaux
        .iter()
        .filter(|v| v.degats_pct < 100.0)
        .map(|v| {
            let module = v
                .contenus
                .values()
                .any(|c| c.get(&r.module).is_some_and(|q| *q >= 1.0));
            // Au sol l'Extracteur qui roule, dans le ciel celui qui vole.
            if extracteur(d, v) && v.vole(d) == sorte.vole {
                r.vaisseau_kg_s
            } else if module && !sorte.vole {
                r.module_kg_s
            } else {
                0.0
            }
        })
        .sum()
}

/// Cette sorte de point peut-elle naître pour ce colon ? Un astéroïde : s'il a un Extracteur qui vole.
pub(crate) fn pour_lui(d: &Donnees, etat: &EtatBase, sorte: &SorteEvenement) -> bool {
    !sorte.vole
        || etat
            .flottes
            .iter()
            .flat_map(|f| &f.vaisseaux)
            .chain(&etat.hangar)
            .any(|v| v.modele == d.flottes.extraction.vaisseau && v.vole(d))
}

/// Ce qu'il y a dans un point de cette sorte qui naît pour ce colon : le minerai de son niveau, ou ce qu'un convoi demande.
/// Un colon qui a un Ravitailleur est appelé par de plus gros convois.
pub(crate) fn contenu(
    d: &Donnees,
    etat: &EtatBase,
    sorte: &SorteEvenement,
) -> BTreeMap<String, f64> {
    if !sorte.minerais.is_empty() {
        let niveau = etat.niveau(crate::types::IdBatiment::Commandement);
        let rang = (niveau / sorte.minerais_niveaux.max(1)) as usize;
        let objet = &sorte.minerais[rang.min(sorte.minerais.len() - 1)];
        return BTreeMap::from([(objet.clone(), sorte.quantite)]);
    }
    if !sorte.besoin.is_empty() {
        let citerne = etat
            .flottes
            .iter()
            .flat_map(|f| &f.vaisseaux)
            .chain(&etat.hangar)
            .any(|v| v.modele == "ravitailleur" && v.complet(d));
        let x = if citerne { sorte.gros_x.max(1.0) } else { 1.0 };
        return sorte
            .besoin
            .iter()
            .map(|(o, q)| (o.clone(), q * x))
            .collect();
    }
    sorte.contenu.clone()
}

/// La prime d'un convoi : plus grosse pour un gros.
pub fn prime_convoi(sorte: &SorteEvenement, demande: &BTreeMap<String, f64>) -> i64 {
    let gros = sorte
        .besoin
        .iter()
        .any(|(o, q)| demande.get(o).copied().unwrap_or(0.0) > q * 1.5);
    let x = if gros {
        sorte.gros_prime_x.max(1.0)
    } else {
        1.0
    };
    (sorte.prime_tx as f64 * x).round() as i64
}

/// La flotte, si elle est arrêtée là et libre.
fn sur_place<'a>(
    d: &Donnees,
    etat: &'a mut EtatBase,
    flotte: usize,
    point: Point,
) -> Result<&'a mut Flotte, Refus> {
    let f = crate::actions::flotte_arretee(etat, flotte)?;
    if trajets::distance(f.position, point) > d.flottes.regles.portee_u {
        return Err(Refus::PasSurPlace);
    }
    if f.ouvrage.is_some() || f.chantier.is_some() || f.deployee {
        return Err(Refus::FlotteOccupee);
    }
    Ok(f)
}

/// Commence à extraire ce que la flotte peut porter. Ce qu'elle va prendre quitte le filon tout de suite : deux colons ne se
/// partagent pas les mêmes kilos. Rend vrai si le filon est à sec.
pub(crate) fn extraire(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    point: &mut PointInteret,
    sorte: &SorteEvenement,
) -> Result<bool, Refus> {
    let instant = etat.calcule_le;
    let a_lui = etat
        .points_interet
        .iter()
        .any(|p| p.numero == point.numero && p.repere == point.repere && p.point == point.point);
    let f = sur_place(d, etat, flotte, point.point)?;
    let debit = debit_kg_s(d, f, sorte);
    if debit <= 0.0 {
        return Err(if sorte.vole {
            Refus::ExtracteurVolantRequis
        } else {
            Refus::ForeuseRequise
        });
    }
    let place = (f.soute_max_kg(d) - f.fret_kg(d))
        .min(f.portance_kg(d) - f.charge_kg(d))
        .max(0.0);
    let Some((objet, reste)) = point.contenu.iter_mut().next() else {
        return Ok(true);
    };
    let kg = reste.min(place.floor());
    if kg < 1.0 {
        return Err(Refus::SoutePleine);
    }
    *reste -= kg;
    f.ouvrage = Some(Ouvrage {
        sorte: point.sorte.clone(),
        numero: a_lui.then_some(point.numero),
        debut: instant,
        fin: instant + (kg / debit).ceil() as i64,
        contenu: BTreeMap::from([(objet.clone(), kg)]),
        prime_tx: 0,
    });
    // Le sien reste sur la carte jusqu'à la fin de l'ouvrage : si le colon arrête avant, le reste y retourne.
    Ok(!a_lui && point.contenu.values().all(|q| *q < 1.0))
}

/// Donne au convoi le carburant qu'il demande, en gardant de quoi rentrer. La Métropole paie, et le convoi laisse ce qui sert
/// au colon (`butins.toml`).
pub(crate) fn ravitailler(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    point: &PointInteret,
    sorte: &SorteEvenement,
) -> Result<(), Refus> {
    let instant = etat.calcule_le;
    let base = etat.position(d);
    let marge = d.capitale.ateliers_capitale.reparateurs.marge_retour;
    let extra = crate::butins::tirer(
        d,
        etat,
        &sorte.id,
        point.repere,
        &format!("{}-{}", sorte.id, point.numero),
    );
    let f = sur_place(d, etat, flotte, point.point)?;
    for (objet, q) in &point.contenu {
        let retour = f
            .carburant_utilisable(d)
            .filter(|c| c.objet == *objet)
            .map_or(0.0, |c| {
                let par_u = c.kg_km * d.flottes.regles.km_par_u * f.moteurs(d).len() as f64;
                trajets::distance(f.position, base) * par_u * marge
            });
        if f.soute.get(objet).copied().unwrap_or(0.0) + 1e-9 < q + retour {
            return Err(Refus::CarburantInsuffisant);
        }
    }
    for (objet, q) in &point.contenu {
        if let Some(s) = f.soute.get_mut(objet) {
            *s -= q;
            if *s <= 1e-9 {
                f.soute.remove(objet);
            }
        }
    }
    let recu = crate::evenements::ce_qui_tient(d, f, &extra);
    for (objet, q) in &recu {
        *f.soute.entry(objet.clone()).or_insert(0.0) += q;
    }
    let prime = prime_convoi(sorte, &point.contenu);
    crate::tresor::devoir(etat, "prime_point", prime);
    etat.trouvailles += 1;
    noter(etat, instant, flotte, &sorte.id, recu, prime);
    Ok(())
}

/// D1877 : le lieu de l'État qui attend le médicament de ce point (D1797 : une Métropole, la Capitale ou une Résidence), et le temps qu'on a : celui d'un Fox en bon état, par la
/// route, et un peu plus. Abîmé, surchargé ou suivi d'un véhicule lent par la route, il risque de ne pas y arriver.
pub(crate) fn course(
    d: &Donnees,
    etat: &EtatBase,
    sorte: &SorteEvenement,
    point: Point,
    (debut, fin): (i64, i64),
    tire: f64,
) -> Option<Medicament> {
    let [pres, loin] = sorte.course_u;
    let lieux: Vec<(String, Point)> = crate::superviseurs::structures(d)
        .into_iter()
        .filter(|(id, _)| !id.starts_with("superviseur:"))
        .chain(crate::infrastructures::residences_nommees(d))
        .filter(|(_, p)| (pres..=loin).contains(&trajets::distance(point, *p)))
        .collect();
    let mut essai = etat.clone();
    let mut fox = Flotte::vide(point);
    fox.vaisseaux.push(Vaisseau::d_usine(d, COURSIER));
    essai.flottes = vec![fox];
    let premier = (tire * lieux.len() as f64) as usize;
    (0..lieux.len()).find_map(|k| {
        let (structure, la) = &lieux[(premier + k) % lieux.len()];
        if !crate::evenements::toujours_relies(d.rang_planete(), point, *la, debut, fin) {
            return None;
        }
        let route = crate::flottes::preparer_sans_carburant(d, &essai, 0, *la, debut)?;
        let duree = (route.fin()? - debut) as f64 * sorte.course_marge;
        Some(Medicament {
            structure: structure.clone(),
            point: *la,
            duree_s: (duree / 30.0).ceil() as i64 * 30,
        })
    })
}

/// La flotte prend le médicament et part aussitôt.
pub(crate) fn prendre_course(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    point: &PointInteret,
    sorte: &SorteEvenement,
) -> Result<(), Refus> {
    let instant = etat.calcule_le;
    let c = point.course.clone().ok_or(Refus::InteretPerdu)?;
    let f = sur_place(d, etat, flotte, point.point)?;
    if f.course.is_some() {
        return Err(Refus::FlotteOccupee);
    }
    if !f.vaisseaux.iter().any(|v| v.modele == COURSIER) {
        return Err(Refus::IntercepteurRequis);
    }
    f.depart_possible(d)?;
    let trajet = crate::flottes::trajet_ou_refus(d, etat, flotte, c.point, instant)?;
    let avant = instant + c.duree_s;
    if trajet.fin().is_none_or(|fin| fin > avant) {
        return Err(Refus::TropLent);
    }
    let f = &mut etat.flottes[flotte];
    f.partir(trajet, instant);
    f.course = Some(MedicamentABord {
        structure: c.structure,
        point: c.point,
        avant,
        prime_tx: sorte.prime_tx,
    });
    etat.trouvailles += 1;
    Ok(())
}

/// Les médicaments arrivés, ou perdus, avant `maintenant`.
fn livrer_courses(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    let portee = d.flottes.regles.portee_u;
    for n in 0..etat.flottes.len() {
        let f = &etat.flottes[n];
        let Some(c) = f.course.clone() else {
            continue;
        };
        let arrivee = match &f.trajet {
            Some(t) => t.fin(),
            None => Some(etat.calcule_le),
        };
        let limite = maintenant.min(c.avant);
        let arrivee = arrivee
            .filter(|a| *a <= limite && f.saut.is_none())
            .filter(|a| trajets::distance(f.position_a(*a), c.point) <= portee);
        let (instant, livre) = match arrivee {
            Some(a) => (a, true),
            None if maintenant > c.avant => (c.avant, false),
            None => continue,
        };
        etat.flottes[n].course = None;
        let prime_tx = if livre { c.prime_tx } else { 0 };
        crate::tresor::devoir(etat, "prime_point", prime_tx);
        let note = crate::journal::Evenement::Course {
            flotte: n,
            structure: c.structure,
            livre,
            prime_tx,
        };
        crate::journal::noter(etat, instant, note);
    }
}

/// Commence une réparation publique : il faut un Réparateur et les plaques, posées tout de suite.
pub(crate) fn reparer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    butin: &Butin,
    sorte: &SorteEvenement,
) -> Result<(), Refus> {
    let instant = etat.calcule_le;
    let f = sur_place(d, etat, flotte, butin.point)?;
    let modele = &d.capitale.ateliers_capitale.reparateurs.vaisseau;
    let n = f
        .vaisseaux
        .iter()
        .filter(|v| v.modele == *modele && v.degats_pct < 100.0)
        .count() as i64;
    if n == 0 {
        return Err(Refus::ReparateurRequis);
    }
    if sorte
        .besoin
        .iter()
        .any(|(o, q)| f.soute.get(o).copied().unwrap_or(0.0) + 1e-9 < *q)
    {
        return Err(Refus::ObjetAbsent);
    }
    for (objet, q) in &sorte.besoin {
        if let Some(s) = f.soute.get_mut(objet) {
            *s -= q;
            if *s <= 1e-9 {
                f.soute.remove(objet);
            }
        }
    }
    f.ouvrage = Some(Ouvrage {
        sorte: sorte.id.clone(),
        numero: None,
        debut: instant,
        fin: instant + (sorte.travail_s / n).max(1),
        contenu: BTreeMap::new(),
        prime_tx: sorte.prime_tx,
    });
    Ok(())
}

fn noter(
    etat: &mut EtatBase,
    instant: i64,
    flotte: usize,
    sorte: &str,
    contenu: BTreeMap<String, f64>,
    prime_tx: i64,
) {
    let note = crate::journal::Evenement::Ouvrage {
        flotte,
        sorte: sorte.to_string(),
        contenu,
        prime_tx,
    };
    crate::journal::noter(etat, instant, note);
}

/// Range ce qui est fait à cette heure, paie, et rend au filon ce qui n'en est pas sorti.
fn finir(etat: &mut EtatBase, flotte: usize, instant: i64) {
    let Some(o) = etat.flottes[flotte].ouvrage.take() else {
        return;
    };
    let part = o.part(instant);
    let mut fait = BTreeMap::new();
    for (objet, q) in &o.contenu {
        let pris = if part >= 1.0 { *q } else { (q * part).floor() };
        if pris > 0.0 {
            *etat.flottes[flotte]
                .soute
                .entry(objet.clone())
                .or_insert(0.0) += pris;
            fait.insert(objet.clone(), pris);
        }
        let point = etat
            .points_interet
            .iter_mut()
            .find(|p| Some(p.numero) == o.numero);
        if let Some(p) = point.filter(|_| q - pris > 0.0) {
            *p.contenu.entry(objet.clone()).or_insert(0.0) += q - pris;
        }
    }
    let prime = (o.prime_tx as f64 * part).round() as i64;
    crate::tresor::devoir(etat, "prime_point", prime);
    if !fait.is_empty() || prime != 0 {
        noter(etat, instant, flotte, &o.sorte, fait, prime);
    }
}

/// D2074 (Preda, 31/12 : « il faut que la mission ait un compteur une fois que je l'ai enclenchée, et qu'une fois le délai
/// dépassé les survivants soient retirés de mon véhicule ») : les survivants à bord depuis trop longtemps. Ceux d'avant cette
/// règle n'ont pas d'échéance : leur délai part de maintenant.
fn reprendre_survivants(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    for n in 0..etat.flottes.len() {
        let depuis = etat.calcule_le;
        let f = &mut etat.flottes[n];
        let nombre = f.soute.get("survivant").copied().unwrap_or(0.0).round() as u32;
        if nombre == 0 {
            f.survivants_avant = None;
            continue;
        }
        let avant = *f
            .survivants_avant
            .get_or_insert(depuis + d.evenements.regles.delai_survivants_s);
        if maintenant < avant {
            continue;
        }
        f.soute.remove("survivant");
        f.survivants_avant = None;
        f.ranger(d);
        let note = crate::journal::Evenement::SurvivantsRepris { flotte: n, nombre };
        crate::journal::noter(etat, avant, note);
    }
}

/// Les médicaments livrés et les ouvrages finis avant `maintenant`.
pub(crate) fn avancer(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    livrer_courses(d, etat, maintenant);
    reprendre_survivants(d, etat, maintenant);
    for n in 0..etat.flottes.len() {
        let fin = etat.flottes[n].ouvrage.as_ref().map(|o| o.fin);
        if let Some(fin) = fin.filter(|f| *f <= maintenant) {
            finir(etat, n, fin);
        }
    }
    // Un filon vidé par celui qui vient de finir ne reste pas sur la carte.
    let occupes: Vec<u32> = etat
        .flottes
        .iter()
        .filter_map(|f| f.ouvrage.as_ref()?.numero)
        .collect();
    etat.points_interet.retain(|p| {
        occupes.contains(&p.numero) || p.contenu.is_empty() || p.contenu.values().any(|q| *q > 1e-9)
    });
}

/// Le colon arrête : la flotte garde ce qui est fait et peut repartir.
pub(crate) fn arreter(etat: &mut EtatBase, flotte: usize, maintenant: i64) -> Result<(), Refus> {
    if etat
        .flottes
        .get(flotte)
        .ok_or(Refus::EmplacementVide)?
        .ouvrage
        .is_none()
    {
        return Err(Refus::DemandeInvalide);
    }
    finir(etat, flotte, maintenant);
    Ok(())
}

/// La première halte du fugitif que la flotte atteint avant qu'il en reparte.
pub fn ou_l_attendre(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
    id: &str,
    maintenant: i64,
) -> Result<Point, Refus> {
    let butin = crate::evenements::actifs(d, &etat.activite, maintenant)
        .into_iter()
        .find(|b| b.id == id && !b.haltes.is_empty())
        .ok_or(Refus::InteretPerdu)?;
    let f = etat.flottes.get(flotte).ok_or(Refus::EmplacementVide)?;
    f.depart_possible(d)?;
    let mut refus = Refus::FugitifHorsDePortee;
    for h in butin.haltes.iter().filter(|h| h.a > maintenant) {
        match crate::flottes::trajet_ou_refus(d, etat, flotte, h.point, maintenant) {
            Ok(t) if t.fin().is_some_and(|fin| fin < h.a) => return Ok(h.point),
            Ok(_) => {}
            Err(r) => refus = r,
        }
    }
    Err(refus)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action};
    use crate::donnees::{donnees, donnees_de, PLANETES_OUVERTES};
    use crate::etat::TUTO_LIBRE;

    const T: i64 = 1_800_000_000;

    fn sorte<'a>(d: &'a Donnees, id: &str) -> &'a SorteEvenement {
        d.evenements.sortes.iter().find(|s| s.id == id).unwrap()
    }

    /// Une base en jeu libre, une flotte de ces véhicules arrêtée à 120 u, et ce point sous elle.
    fn base(d: &Donnees, modeles: &[&str], id: &str) -> EtatBase {
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = TUTO_LIBRE;
        let ici = etat.position(d);
        etat.flottes = vec![Flotte::vide(ici)];
        let point = crate::appels::place(d, &etat, 120.0, 0.0, (T, T + 7200)).unwrap_or(ici);
        etat.flottes[0].vaisseaux = modeles.iter().map(|m| Vaisseau::d_usine(d, m)).collect();
        etat.flottes[0].position = point;
        let s = sorte(d, id);
        let contenu = contenu(d, &etat, s);
        etat.points_interet = vec![PointInteret {
            numero: 7,
            sorte: id.into(),
            point,
            equipier: String::new(),
            expire: T + s.duree_s,
            repere: T,
            contenu,
            tempete: None,
            prive: false,
            quete: None,
            course: None,
            entame: None,
        }];
        etat
    }

    fn prendre(d: &Donnees, etat: &mut EtatBase, t: i64) -> Result<(), Refus> {
        let action = Action::RecupererInteret {
            flotte: 0,
            numero: 7,
        };
        jouer_avec(d, etat, &action, t).map(|_| ())
    }

    fn foreuse(d: &Donnees, etat: &mut EtatBase) {
        let v = &mut etat.flottes[0].vaisseaux[0];
        v.equipements.push("veh_atelier".into());
        v.contenus.insert(
            "veh_atelier".into(),
            BTreeMap::from([(d.flottes.extraction.module.clone(), 1.0)]),
        );
    }

    /// Un Fox et sa Foreuse sèchent le filon en deux passages, l'Extracteur en un, plusieurs fois plus vite ; un Fox nu, non.
    #[test]
    fn un_filon_se_seche_en_deux_passages() {
        let d = donnees();
        let mut nu = base(d, &["buggy"], "filon");
        assert_eq!(prendre(d, &mut nu, T), Err(Refus::ForeuseRequise));

        let total = sorte(d, "filon").quantite;
        let mut fox = base(d, &["buggy"], "filon");
        foreuse(d, &mut fox);
        let mut t = T;
        let mut sorti = 0.0;
        for passage in 1..=2 {
            prendre(d, &mut fox, t).unwrap();
            assert_eq!(prendre(d, &mut fox, t), Err(Refus::FlotteOccupee));
            assert_eq!(fox.flottes[0].depart_possible(d), Err(Refus::FlotteOccupee));
            t = fox.flottes[0].ouvrage.as_ref().unwrap().fin;
            crate::temps::avancer_avec(d, &mut fox, t);
            assert!(fox.flottes[0].ouvrage.is_none());
            sorti += fox.flottes[0].soute.remove("titane").unwrap();
            for v in &mut fox.flottes[0].vaisseaux {
                v.soute.remove("titane");
            }
            let reste = fox.points_interet.iter().any(|p| p.numero == 7);
            assert_eq!(reste, passage < 2);
        }
        assert!((sorti - total).abs() < 1e-6, "{sorti}");

        let mut lui = base(d, &["extracteur"], "filon");
        prendre(d, &mut lui, T).unwrap();
        let fin = lui.flottes[0].ouvrage.as_ref().unwrap().fin;
        crate::temps::avancer_avec(d, &mut lui, fin);
        assert_eq!(lui.flottes[0].soute["titane"], total);
        assert!(lui.points_interet.iter().all(|p| p.numero != 7));
        assert!((fin - T) * 3 < t - T, "{} contre {}", fin - T, t - T);
    }

    /// Arrêté à mi-chemin : la moitié en soute, l'autre dans le filon ; rien ne se perd ni ne se crée.
    #[test]
    fn arreter_rend_le_reste_au_filon() {
        let d = donnees();
        let total = sorte(d, "filon").quantite;
        let mut etat = base(d, &["extracteur"], "filon");
        prendre(d, &mut etat, T).unwrap();
        // Rien à prendre pour les autres pendant qu'il le finit.
        assert!(!etat.points_interet[0].public(d, T + 1801));
        let action = Action::ArreterOuvrage { flotte: 0 };
        jouer_avec(d, &mut etat, &action, T + 100).unwrap();
        let bord = etat.flottes[0].soute["titane"];
        assert!((bord - total / 2.0).abs() < 1.0, "{bord}");
        assert_eq!(bord + etat.points_interet[0].contenu["titane"], total);
        assert!(etat.flottes[0].depart_possible(d).is_ok());
    }

    /// Un astéroïde : seulement pour l'Extracteur qui vole, et il n'en passe que pour qui en a un.
    #[test]
    fn un_asteroide_demande_un_extracteur_qui_vole() {
        let d = donnees();
        let s = sorte(d, "asteroide");
        let mut etat = base(d, &["extracteur"], "asteroide");
        assert!(!pour_lui(d, &etat, s));
        assert_eq!(prendre(d, &mut etat, T), Err(Refus::ExtracteurVolantRequis));
        let v = &mut etat.flottes[0].vaisseaux[0];
        v.equipements.retain(|e| e != "veh_moteur");
        v.contenus.remove("veh_moteur");
        v.equipements.push("veh_turbine".into());
        v.contenus.insert(
            "veh_turbine".into(),
            BTreeMap::from([("moteur_z8".into(), 1.0)]),
        );
        assert!(v.vole(d) && pour_lui(d, &etat, s));
        prendre(d, &mut etat, T).unwrap();
        let kg: f64 = etat.flottes[0]
            .ouvrage
            .as_ref()
            .unwrap()
            .contenu
            .values()
            .sum();
        assert!(kg < s.quantite && 2.0 * kg >= s.quantite, "{kg}");
    }

    /// Chacun son métier : à prix égal ou presque, le Stockeur porte plus, le Ravitailleur a plus de carburant, le Réparateur
    /// répare ; l'Extracteur les bat tous sur un filon et porte plus que tout véhicule de combat.
    #[test]
    fn chacun_reste_le_meilleur_dans_son_domaine() {
        let d = donnees();
        let f = |id: &str| d.flottes.vaisseau(id).unwrap();
        let ex = f("extracteur");
        assert!(f("cargo").soute_kg >= 2.0 * ex.soute_kg);
        assert!(f("logistique").soute_kg > ex.soute_kg && f("ravitailleur").soute_kg > ex.soute_kg);
        assert!(f("ravitailleur").reservoir_kg > 4.0 * ex.reservoir_kg);
        assert_ne!(
            d.capitale.ateliers_capitale.reparateurs.vaisseau,
            "extracteur"
        );
        assert_eq!(ex.attaque_points, 0.0);
        for v in d
            .flottes
            .vaisseaux
            .iter()
            .filter(|v| v.attaque_points > 0.0)
        {
            assert!(v.soute_kg < ex.soute_kg, "{}", v.id);
        }
        let r = &d.flottes.extraction;
        assert!(r.vaisseau_kg_s >= 3.0 * r.module_kg_s);
    }

    /// Le convoi prend son carburant dans la Cuve, la flotte garde de quoi rentrer ; un Ravitailleur en dépanne de plus gros.
    #[test]
    fn un_convoi_se_ravitaille() {
        let d = donnees();
        let s = sorte(d, "convoi");
        let mut etat = base(d, &["buggy"], "convoi");
        etat.flottes[0].soute = BTreeMap::from([("carburant".into(), s.besoin["carburant"])]);
        assert_eq!(prendre(d, &mut etat, T), Err(Refus::CarburantInsuffisant));
        etat.flottes[0].soute = BTreeMap::from([("carburant".into(), 200.0)]);
        etat.flottes[0].vaisseaux[0].soute = Default::default();
        let avant = etat.tx;
        prendre(d, &mut etat, T).unwrap();
        crate::tresor::tout_regler(&mut etat);
        assert_eq!(etat.tx - avant, s.prime_tx);
        assert!(etat.flottes[0].soute["carburant"] <= 200.0 - s.besoin["carburant"] + 1e-6);
        assert!(etat.points_interet.is_empty());
        // Un Fox plein peut toujours dépanner un petit convoi.
        assert!(d.flottes.vaisseau("buggy").unwrap().reservoir_kg >= 2.0 * s.besoin["carburant"]);

        let gros = base(d, &["ravitailleur"], "convoi");
        let demande = &gros.points_interet[0].contenu;
        assert_eq!(demande["carburant"], s.besoin["carburant"] * s.gros_x);
        assert!(prime_convoi(s, demande) > 3 * s.prime_tx);
        let cuve = d.flottes.vaisseau("ravitailleur").unwrap().reservoir_kg;
        assert!(demande["carburant"] < 0.8 * cuve);
    }

    /// Un butin public de cette sorte, le premier après T, à son début.
    fn public(d: &Donnees, id: &str) -> Butin {
        let p = crate::evenements::periode(d, T);
        let activite = (p..p + 400).map(|k| (k, 6)).collect();
        crate::evenements::entre(d, &activite, T, T + 400 * 3600)
            .into_iter()
            .find(|b| b.sorte == id && b.debut > T)
            .unwrap_or_else(|| panic!("{id} n'est jamais venu"))
    }

    /// Une réparation publique : un Réparateur, des plaques, du temps ; à deux, deux fois plus vite.
    #[test]
    fn une_reparation_publique_paie_a_la_fin() {
        let d = donnees();
        for id in ["panne", "avarie"] {
            let s = sorte(d, id);
            let b = public(d, id);
            let mut etat = EtatBase::neuve(b.debut);
            etat.tutoriel = TUTO_LIBRE;
            etat.flottes = vec![Flotte::vide(b.point)];
            etat.flottes[0].vaisseaux = vec![Vaisseau::d_usine(d, "buggy")];
            etat.flottes[0].soute = s.besoin.clone();
            let essai = |etat: &mut EtatBase| crate::evenements::ramasser(d, etat, 0, &b);
            assert_eq!(essai(&mut etat), Err(Refus::ReparateurRequis));
            etat.flottes[0].vaisseaux = vec![Vaisseau::d_usine(d, "reparateur"); 2];
            etat.flottes[0].soute.clear();
            assert_eq!(essai(&mut etat), Err(Refus::ObjetAbsent));
            etat.flottes[0].soute = s.besoin.clone();
            assert_eq!(essai(&mut etat), Ok(true));
            assert!(etat.flottes[0].soute.is_empty());
            let fin = etat.flottes[0].ouvrage.as_ref().unwrap().fin;
            assert_eq!(fin - b.debut, s.travail_s / 2);
            let avant = etat.tx;
            avancer(d, &mut etat, fin - 1);
            assert_eq!(etat.tx, avant);
            avancer(d, &mut etat, fin);
            crate::tresor::tout_regler(&mut etat);
            assert_eq!(etat.tx - avant, s.prime_tx);
            // L'État paie plus que ce que coûtent les plaques.
            let prix = d
                .metropole
                .articles
                .iter()
                .find(|a| a.objet == "plaque")
                .unwrap();
            assert!(s.prime_tx as f64 > 1.5 * s.besoin["plaque"] * prix.achat.unwrap());
        }
    }

    /// Le fugitif roule de halte en halte, toujours en terrain libre, moins vite qu'un Fox ; on l'attend, on l'arrête, on le livre.
    #[test]
    fn un_fugitif_s_intercepte_et_se_livre() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let b = public(d, FUGITIF);
            let s = sorte(d, FUGITIF);
            assert_eq!(b.haltes.len(), s.haltes as usize);
            assert_eq!(b.haltes.last().unwrap().a, b.fin);
            let fox = Flotte {
                vaisseaux: vec![Vaisseau::d_usine(d, "buggy")],
                ..Flotte::vide(b.point)
            };
            let mut avant = b.point;
            for t in b.debut..b.fin {
                let p = position(&b, t);
                let pas = trajets::distance(avant, p);
                assert!(pas < 0.7 * fox.vitesse_u_s(d, TUTO_LIBRE), "{pas}");
                assert!(trajets::praticable(p, d.terrain(t)), "{planete} {p:?}");
                avant = p;
            }
            assert!(
                trajets::distance(b.point, avant) > 0.0,
                "{planete} : immobile"
            );
        }
        let d = donnees();
        let b = public(d, FUGITIF);
        let t = b.debut + 60;
        let mut etat = EtatBase::neuve(t);
        etat.tutoriel = TUTO_LIBRE;
        etat.activite = {
            let p = crate::evenements::periode(d, T);
            (p..p + 400).map(|k| (k, 6)).collect()
        };
        etat.flottes = vec![Flotte::vide(b.haltes[2].point)];
        etat.flottes[0].vaisseaux = vec![Vaisseau::d_usine(d, "cuirasse"); 3];
        for v in &mut etat.flottes[0].vaisseaux {
            v.equipements.push("veh_combat".into());
            let energie = v.contenus.entry("veh_generateur".into()).or_default();
            energie.insert("cellule_energie".into(), 6.0);
        }
        assert_eq!(etat.flottes[0].depart_possible(d), Ok(()));
        etat.flottes[0].soute = BTreeMap::from([("carburant".into(), 900.0)]);
        crate::combat::armer_essai(d, &mut etat.flottes[0]);
        // Il part de la halte du milieu : il y a le temps.
        let action = Action::Intercepter {
            flotte: 0,
            butin: b.id.clone(),
        };
        jouer_avec(d, &mut etat, &action, t).unwrap();
        let trajet = etat.flottes[0].trajet.clone();
        let quand = trajet.and_then(|x| x.fin()).unwrap_or(t);
        let halte = b
            .haltes
            .iter()
            .find(|h| h.a > quand)
            .expect("une halte à temps");
        let la = quand.max(halte.de);
        crate::temps::avancer_avec(d, &mut etat, la);
        let ici = crate::evenements::actifs(d, &etat.activite.clone(), la)
            .into_iter()
            .find(|x| x.id == b.id)
            .unwrap();
        assert_eq!(crate::evenements::ramasser(d, &mut etat, 0, &ici), Ok(true));
        assert_eq!(etat.flottes[0].soute[FUGITIF], 1.0);
        let livrer = Action::LivrerFugitif { flotte: 0 };
        assert!(jouer_avec(d, &mut etat, &livrer, la).is_err());
        etat.flottes[0].position = d.carte.capitale;
        let avant = etat.tx;
        jouer_avec(d, &mut etat, &livrer, la).unwrap();
        crate::tresor::tout_regler(&mut etat);
        assert_eq!(etat.tx - avant, d.evenements.regles.prime_fugitif_tx);
        assert!(!etat.flottes[0].soute.contains_key(FUGITIF));
    }

    /// Un premier Fox armé, au début, gagne contre un fugitif neuf fois sur dix.
    #[test]
    fn un_premier_fox_arme_arrete_un_fugitif() {
        let d = donnees();
        let s = sorte(d, FUGITIF);
        for (niveau, minimum) in [(1, 85), (2, 70)] {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                BTreeMap::from([("tourelle_normale_1".into(), 1.0)]),
            );
            let mut f = Flotte::vide([0.0, 0.0]);
            f.vaisseaux = vec![v];
            f.soute = BTreeMap::from([("munitions_normale".into(), 80.0)]);
            let gagnes = (0..100)
                .filter(|g| {
                    crate::combat::fugitif(d, &f, niveau, s.sante, (T + g * 97, 21_000, 0)).0
                })
                .count();
            println!("niveau {niveau} : {gagnes} %");
            assert!(gagnes >= minimum, "niveau {niveau} : {gagnes} %");
        }
    }

    /// D1877 : un Fox prend le médicament, part aussitôt et livre à temps ; un Stockeur est refusé, une route trop longue pour le temps donné aussi ; détourné, c'est trop tard.
    #[test]
    fn un_coursier_livre_a_temps() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let banc = |modele: &str| {
                let mut etat = base(d, &[modele], "coursier");
                etat.planete = planete.to_string();
                let s = sorte(d, "coursier");
                let ici = etat.points_interet[0].point;
                let c = course(d, &etat, s, ici, (T, T + s.duree_s), 0.3);
                etat.points_interet[0].course = c;
                etat.flottes[0].soute.insert("carburant".into(), 200.0);
                etat
            };
            let mut etat = banc("buggy");
            if etat.points_interet[0].course.is_none() {
                continue;
            }
            assert_eq!(
                prendre(d, &mut banc("cargo"), T),
                Err(Refus::IntercepteurRequis)
            );
            let mut lent = etat.clone();
            let c = lent.points_interet[0].course.as_mut().unwrap();
            c.duree_s /= 2;
            let r = prendre(d, &mut lent, T);
            assert_eq!(r, Err(Refus::TropLent), "{planete}");
            let avant = etat.tx;
            prendre(d, &mut etat, T).unwrap();
            assert!(etat.points_interet.is_empty());
            let c = etat.flottes[0].course.clone().unwrap();
            let mut perdu = etat.clone();
            crate::temps::avancer_avec(d, &mut etat, c.avant + 60);
            assert!(etat.flottes[0].course.is_none());
            crate::tresor::tout_regler(&mut etat);
            assert_eq!(etat.tx, avant + sorte(d, "coursier").prime_tx);
            perdu.flottes[0].arreter(T + 5);
            crate::temps::avancer_avec(d, &mut perdu, c.avant + 60);
            assert!(perdu.flottes[0].course.is_none());
            assert_eq!(perdu.tx, avant);
            assert!(perdu.journal.iter().any(|m| matches!(
                m.quoi,
                crate::journal::Evenement::Course { livre: false, .. }
            )));
        }
    }
}
