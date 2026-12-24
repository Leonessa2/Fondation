//! `simuler --trader` : D1850, ce que rapporte par jour le métier du Trader, avec le vrai marché et les vrais ordres du
//! moteur. L'habile ne lit que ce que la page montre : les cours des trois planètes, les monnaies et les nouvelles. À côté,
//! celui qui place ses TX et attend ses dividendes, et celui qui achète au hasard.
//!
//! Le même Trader joue dans la simulation normale, dès qu'il a sa Bourse (`jouer`).

use std::collections::BTreeMap;

use moteur::actions::{jouer_avec, Action};
use moteur::bourse;
use moteur::change;
use moteur::cotations::{cle, Marche, NouvelleBourse};
use moteur::donnees::{Donnees, PLANETES_OUVERTES};
use moteur::etat::{EtatBase, EtatBatiment};
use moteur::types::{IdBatiment, Ligue};

use crate::{DEBUT, JOUR};

/// Le marché de la simulation, avec ce que le serveur garde à côté : les cotations de la veille et les nouvelles.
pub struct Place {
    marche: Marche,
    hier: Vec<BTreeMap<String, f64>>,
    nouvelles: Vec<NouvelleBourse>,
    graine: u64,
}

fn hasard(graine: &mut u64) -> f64 {
    *graine ^= *graine << 13;
    *graine ^= *graine >> 7;
    *graine ^= *graine << 17;
    (*graine >> 11) as f64 / (1u64 << 53) as f64
}

impl Place {
    pub fn ouvrir(d: &Donnees, t: i64, graine: u64, traders: u32) -> Self {
        let mut graine = graine.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let cloche = t / d.ligues.bourse.cloche_s;
        let mut marche = Marche::ouvrir(d, cloche, &mut || hasard(&mut graine));
        marche.traders = traders;
        Place {
            hier: vec![marche.cotes(d)],
            marche,
            nouvelles: Vec::new(),
            graine,
        }
    }

    /// Sonne les cloches jusqu'à `t`.
    pub fn avancer(&mut self, d: &Donnees, t: i64) {
        let s = d.ligues.bourse.cloche_s;
        for _ in 0..self.marche.retard(t / s) {
            let graine = &mut self.graine;
            let nouvelle = self.marche.sonner(d, &mut || hasard(graine));
            self.nouvelles.splice(0..0, nouvelle);
            self.nouvelles.truncate(12);
            self.hier.push(self.marche.cotes(d));
            let trop = self.hier.len().saturating_sub((JOUR / s) as usize + 1);
            self.hier.drain(..trop);
        }
    }

    /// Le marché, tel que la base le voit.
    pub fn montrer(&self, d: &Donnees, etat: &mut EtatBase) {
        let hier = self.hier.first().cloned().unwrap_or_default();
        etat.marche = self.marche.vu(d, hier, self.nouvelles.clone(), true);
    }

    /// Les ordres que la base vient de passer pèsent sur le marché.
    pub fn peser(&mut self, etat: &mut EtatBase) {
        for (k, poids) in std::mem::take(&mut etat.mouvements_bourse) {
            if let Some((planete, compagnie)) = k.split_once(':') {
                self.marche.peser(planete, compagnie, poids);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Jeu {
    Habile,
    Epargne,
    Hasard,
}

/// Le gain (en Px) en dessous duquel l'habile ne se déplace pas.
const SEUIL: f64 = 0.012;

/// Ce que l'habile attend encore des nouvelles de cette action : leur force se lit, leur âge aussi.
fn a_venir(d: &Donnees, etat: &EtatBase, planete: &str, compagnie: &str) -> f64 {
    let r = &d.ligues.bourse;
    let toutes = etat.marche.nouvelles.iter();
    toutes
        .filter(|n| n.planete == planete && n.compagnie == compagnie)
        .map(|n| {
            let taille = if n.forte {
                r.nouvelle_forte_pct
            } else {
                r.nouvelle_pct
            };
            let heures = (etat.marche.le - n.le) as f64 / 3600.0;
            let sens = if n.hausse { 1.0 } else { -1.0 };
            sens * taille / 100.0
                * (1.0 - r.nouvelle_choc)
                * 0.5f64.powf(heures / r.nouvelle_demi_h)
        })
        .sum()
}

/// Change ce qu'il faut pour pouvoir payer `cout` dans la monnaie de la planète, en gardant `reserve` chez soi.
fn financer(d: &Donnees, etat: &mut EtatBase, planete: &str, cout: f64, reserve: i64, t: i64) {
    for autre in PLANETES_OUVERTES.iter().filter(|p| **p != planete) {
        let manque = cout - change::solde(etat, planete) as f64;
        let garde = if *autre == etat.planete { reserve } else { 0 };
        let libre = change::solde(etat, autre) - garde;
        if manque <= 0.0 || libre <= 0 {
            continue;
        }
        let taux = change::taux(etat, planete) / change::taux(etat, autre);
        let montant = (manque * taux * 1.02).ceil() as i64 + 2;
        let _ = change::changer(d, etat, autre, planete, montant.min(libre), true, t);
    }
}

/// Une connexion à la Bourse.
fn connexion(d: &Donnees, etat: &mut EtatBase, jeu: Jeu, reserve: i64, tirage: &mut u64, t: i64) {
    let r = &d.ligues.bourse;
    let compagnies = &r.compagnies;
    let plafond = bourse::plafond_tx(d, etat);
    let acheter = |etat: &mut EtatBase, planete: &str, compagnie: &str, valeur: f64| {
        let c = compagnies.iter().find(|c| c.id == compagnie)?;
        let libre = plafond - bourse::engage_tx(d, etat);
        let n = (valeur.min(libre) / c.prix).floor() as u32;
        let prix = bourse::cours(d, etat, planete, compagnie, t)?;
        let cout = prix * f64::from(n) * (1.02 + valeur / r.poids_tx);
        financer(d, etat, planete, cout, reserve, t);
        let garde = if planete == etat.planete { reserve } else { 0 };
        if n == 0 || (change::solde(etat, planete) - garde) as f64 <= cout {
            return None;
        }
        bourse::acheter(d, etat, planete, compagnie, n, t).ok()?;
        Some(n)
    };
    if jeu == Jeu::Epargne {
        // Des actions calmes de sa planète, gardées pour leur dividende.
        let ici = etat.planete.clone();
        for c in compagnies.iter().filter(|c| c.dividende_pct > 3.2) {
            acheter(etat, &ici, &c.id, plafond / 3.0);
        }
        return;
    }
    let tenues: Vec<(String, u32)> = etat
        .portefeuille
        .iter()
        .map(|(k, p)| (k.clone(), p.nombre))
        .collect();
    if jeu == Jeu::Hasard {
        for (k, n) in tenues {
            let (p, c) = k.split_once(':').unwrap_or_default();
            if hasard(tirage) < 0.5 {
                let _ = bourse::vendre(d, etat, p, c, n, t);
            }
        }
        let c = &compagnies[(hasard(tirage) * compagnies.len() as f64) as usize];
        let p = PLANETES_OUVERTES[(hasard(tirage) * 3.0) as usize];
        acheter(etat, p, &c.id, plafond / 3.0);
        return;
    }
    // L'habile : la moyenne des trois planètes est ce que vaut la compagnie ; l'écart d'une planète aura fondu de moitié à la
    // prochaine connexion. Il compte en Px.
    let en_px = |etat: &EtatBase, p: &str, c: &str| {
        let prix = bourse::cours(d, etat, p, c, t).unwrap_or(1.0);
        (prix * change::taux(etat, p)).ln()
    };
    let attendu = |etat: &EtatBase, p: &str, c: &str| {
        let k = |p: &str| {
            etat.marche
                .cotes
                .get(&cle(p, c))
                .copied()
                .unwrap_or(1.0)
                .ln()
        };
        let juste = PLANETES_OUVERTES.iter().map(|p| k(p)).sum::<f64>() / 3.0;
        let propre = en_px(etat, p, c) - k(p) - change::taux(etat, p).ln();
        let reference = compagnies
            .iter()
            .find(|x| x.id == c)
            .map_or(1.0, |x| x.prix)
            .ln();
        let poids = propre - reference;
        juste
            + (k(p) - juste) * 0.6
            + poids * 0.5
            + a_venir(d, etat, p, c)
            + reference
            + change::taux(etat, p).ln()
    };
    for (k, n) in tenues {
        let (p, c) = k.split_once(':').unwrap_or_default();
        if attendu(etat, p, c) - en_px(etat, p, c) < SEUIL {
            let _ = bourse::vendre(d, etat, p, c, n, t);
        }
    }
    let frais = 2.0 * bourse::frais_pct(d, etat) / 100.0;
    let mut offres: Vec<(f64, &str, &str, Option<&str>)> = Vec::new();
    for c in compagnies {
        for p in PLANETES_OUVERTES {
            for vers in PLANETES_OUVERTES {
                let passage = if vers == p {
                    0.0
                } else {
                    r.passage_pct / 100.0
                };
                let gain = attendu(etat, vers, &c.id) - en_px(etat, p, &c.id) - frais - passage;
                if gain > SEUIL {
                    offres.push((gain, &c.id, p, (vers != p).then_some(vers)));
                }
            }
        }
    }
    offres.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut pris: Vec<(&str, &str)> = Vec::new();
    for (gain, c, p, vers) in offres {
        if pris.contains(&(c, p)) {
            continue;
        }
        let valeur = (r.poids_tx * gain / 2.2).min(plafond / 3.0);
        let Some(n) = acheter(etat, p, c, valeur) else {
            continue;
        };
        pris.push((c, p));
        if let Some(vers) = vers {
            let _ = bourse::faire_passer(d, etat, (p, vers), c, n, t);
        }
    }
}

/// Ce que vaut tout ce que tient le Trader à la Bourse, en Px.
fn fortune(d: &Donnees, etat: &EtatBase, t: i64) -> f64 {
    let action = |p: &str, c: &str, n: u32| {
        bourse::cours(d, etat, p, c, t).unwrap_or(0.0) * f64::from(n) * change::taux(etat, p)
    };
    let monnaies: f64 = PLANETES_OUVERTES
        .iter()
        .map(|p| change::solde(etat, p) as f64 * change::taux(etat, p))
        .sum();
    let tenues: f64 = etat
        .portefeuille
        .iter()
        .filter_map(|(k, x)| k.split_once(':').map(|(p, c)| action(p, c, x.nombre)))
        .sum();
    let route = etat.passages_bourse.iter();
    monnaies
        + tenues
        + route
            .map(|x| action(&x.vers, &x.compagnie, x.nombre))
            .sum::<f64>()
}

/// Le gain moyen par jour de `n` Traders du même niveau qui jouent ensemble.
fn essai(d: &Donnees, jeu: Jeu, niveau: u32, n: usize, par_jour: i64, graine: u64) -> f64 {
    const JOURS: i64 = 40;
    let mut place = Place::ouvrir(d, DEBUT, graine, n as u32);
    let mut tirage = graine.wrapping_mul(77_777) | 1;
    let mut bases: Vec<EtatBase> = (0..n)
        .map(|_| {
            let mut e = EtatBase::neuve(DEBUT);
            e.tutoriel = moteur::etat::TUTO_LIBRE;
            e.ligue = Some(Ligue::Trader);
            e.installes.push(IdBatiment::Bourse);
            let modele = EtatBatiment {
                niveau,
                ..e.batiments[&IdBatiment::Commandement].clone()
            };
            e.batiments.insert(IdBatiment::Bourse, modele);
            e.tx = (1.3 * bourse::plafond_tx(d, &e)) as i64;
            place.montrer(d, &mut e);
            e
        })
        .collect();
    let avant: f64 = bases.iter().map(|e| fortune(d, e, DEBUT)).sum();
    let pas = JOUR / par_jour;
    let mut vus = vec![DEBUT; n];
    for k in 0..JOURS * par_jour {
        for (i, e) in bases.iter_mut().enumerate() {
            let t = DEBUT + k * pas + pas * i as i64 / n as i64;
            place.avancer(d, t);
            place.montrer(d, e);
            bourse::avancer(d, e, vus[i], t);
            vus[i] = t;
            connexion(d, e, jeu, 0, &mut tirage, t);
            place.peser(e);
        }
    }
    let fin = DEBUT + JOURS * JOUR;
    place.avancer(d, fin);
    let apres: f64 = bases
        .iter_mut()
        .zip(&vus)
        .map(|(e, vu)| {
            place.montrer(d, e);
            bourse::avancer(d, e, *vu, fin);
            fortune(d, e, fin)
        })
        .sum();
    (apres - avant) / n as f64 / JOURS as f64
}

/// Moyenne et pire partie de plusieurs essais.
fn mesurer(d: &Donnees, jeu: Jeu, niveau: u32, n: usize, par_jour: i64) -> String {
    let essais: Vec<f64> = std::thread::scope(|s| {
        let fils: Vec<_> = (1..=8)
            .map(|g| s.spawn(move || essai(d, jeu, niveau, n, par_jour, g)))
            .collect();
        fils.into_iter().filter_map(|f| f.join().ok()).collect()
    });
    let moyenne = essais.iter().sum::<f64>() / essais.len().max(1) as f64;
    let pire = essais.iter().copied().fold(f64::MAX, f64::min);
    format!("{moyenne:>5.0} (pire partie {pire:>5.0})")
}

pub fn tableau(d: &Donnees) {
    println!("Px par jour du métier seul, trois connexions par jour, 8 parties de 40 jours");
    for niveau in [1, 5, 10, 20, 30, 50] {
        println!(
            "niveau {niveau:>2} : habile {} · dividendes {} · au hasard {}",
            mesurer(d, Jeu::Habile, niveau, 1, 3),
            mesurer(d, Jeu::Epargne, niveau, 1, 3),
            mesurer(d, Jeu::Hasard, niveau, 1, 3)
        );
    }
    for n in [3, 8, 20] {
        println!(
            "niveau 10, {n:>2} Traders : {}",
            mesurer(d, Jeu::Habile, 10, n, 3)
        );
    }
    for c in [1, 2, 6, 12] {
        println!(
            "niveau 10, {c:>2} connexions par jour : {}",
            mesurer(d, Jeu::Habile, 10, 1, c)
        );
    }
}

/// Ce que le Trader simulé garde pour sa base.
const RESERVE_TX: i64 = 1_500;

/// Fin de connexion d'un Trader simulé : il achète sa Bourse dès qu'il le peut (la livraison du kit n'est pas jouée), puis
/// il y joue.
pub fn jouer(d: &Donnees, etat: &mut EtatBase, place: &mut Place, t: i64) {
    if etat.ligue != Some(Ligue::Trader) {
        return;
    }
    if !etat.installe(IdBatiment::Bourse) {
        let kit = "kit_bourse";
        let article = d.metropole.articles.iter();
        let prix = article
            .filter(|a| a.objet == kit)
            .find_map(|a| a.achat)
            .unwrap_or(0.0)
            .ceil() as i64;
        if etat.tx < prix + RESERVE_TX {
            return;
        }
        etat.tx -= prix;
        *etat.entrepot.entry(kit.into()).or_insert(0.0) += 1.0;
        let installer = Action::InstallerBatiment { objet: kit.into() };
        let _ = jouer_avec(d, etat, &installer, t);
    }
    if !etat.connecte(IdBatiment::Bourse) {
        return;
    }
    place.avancer(d, t);
    place.montrer(d, etat);
    connexion(d, etat, Jeu::Habile, RESERVE_TX, &mut 1, t);
    // Il ramène chez lui ce que sa Bourse n'emploie pas.
    let mut garde = bourse::plafond_tx(d, etat) - bourse::engage_tx(d, etat);
    let ici = etat.planete.clone();
    for p in PLANETES_OUVERTES.iter().filter(|p| **p != ici) {
        let solde = change::solde(etat, p);
        let trop = solde - garde.max(0.0) as i64;
        garde -= solde as f64;
        if trop > 100 {
            let _ = change::changer(d, etat, p, &ici, trop, true, t);
        }
    }
    place.peser(etat);
}

/// Ce que vaut sa Bourse : ses actions et ses monnaies d'ailleurs.
pub fn valeur(d: &Donnees, etat: &EtatBase, t: i64) -> f64 {
    fortune(d, etat, t) - etat.tx as f64 * change::taux(etat, &etat.planete)
}
