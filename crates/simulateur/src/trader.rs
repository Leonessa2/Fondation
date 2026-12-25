//! `simuler --trader` : D1850, ce que rapporte par jour le métier du Trader, avec le vrai marché et les vrais ordres du
//! moteur. L'habile ne lit que ce que la page montre : les cours des trois planètes, les monnaies et les nouvelles. À côté,
//! celui qui place ses TX et attend ses dividendes, et celui qui achète au hasard.
//!
//! Le même Trader joue dans la simulation normale, dès qu'il a sa Bourse (`jouer`).

use std::collections::BTreeMap;

use moteur::actions::{jouer_avec, Action};
use moteur::bourse;
use moteur::change;
use moteur::cotations::{cle, Marche, NouvelleBourse, RUMEUR};
use moteur::donnees::{Donnees, PLANETES_OUVERTES};
use moteur::etat::{EtatBase, EtatBatiment};
use moteur::locales;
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
            let nouvelles = self.marche.sonner(d, &mut || hasard(graine));
            self.nouvelles.splice(0..0, nouvelles);
            self.nouvelles.truncate(12);
            self.hier.push(self.marche.cotes(d));
            let trop = self.hier.len().saturating_sub((JOUR / s) as usize + 1);
            self.hier.drain(..trop);
        }
    }

    /// D1854 : ce que les autres ligues font à l'État, au hasard : `par_jour` attaques, étalées sur la journée.
    pub fn attaquer(&mut self, d: &Donnees, t: i64, chance: f64) {
        const FAITS: [(&str, &str); 8] = [
            ("sabotage", "infra:mine_ferrifere"),
            ("missiles", "infra:raffinerie_petroliere"),
            ("sabotage", "infra:usine_munitions"),
            ("missiles", "infra:arsenal_capitale"),
            ("sabotage", "infra:habitations_nord"),
            ("sabotage", "superviseur:3"),
            ("defense", ""),
            ("raid", ""),
        ];
        let graine = &mut self.graine;
        if hasard(graine) >= chance {
            return;
        }
        let (genre, cible) = FAITS[(hasard(graine) * FAITS.len() as f64) as usize];
        let planete = PLANETES_OUVERTES[(hasard(graine) * 3.0) as usize];
        let fait = (planete, genre, Some(cible));
        let nouvelle = self.marche.reagir(d, fait, t, &mut || hasard(graine));
        self.nouvelles.splice(0..0, nouvelle);
        let proche = self
            .marche
            .toucher_ville(d, fait, t, &mut || hasard(graine));
        self.nouvelles.splice(0..0, proche);
    }

    /// D1853 : ce que tous les Traders tiennent, que le serveur compte à chaque cloche.
    pub fn tenir<'a>(&mut self, d: &Donnees, bases: impl Iterator<Item = &'a EtatBase>) {
        self.marche.tenus.clear();
        for (k, p) in bases.flat_map(|e| &e.portefeuille) {
            let id = k.split_once(':').map_or("", |x| x.1);
            if let Some(c) = d.ligues.bourse.compagnies.iter().find(|c| c.id == id) {
                *self.marche.tenus.entry(id.to_string()).or_default() +=
                    c.prix * f64::from(p.nombre);
            }
        }
    }

    /// Le marché, tel que la base le voit.
    pub fn montrer(&self, d: &Donnees, etat: &mut EtatBase) {
        let hier = self.hier.first().cloned().unwrap_or_default();
        etat.marche = self.marche.vu(d, hier, self.nouvelles.clone(), true);
        bourse::solder(d, etat, self.marche.cloche * d.ligues.bourse.cloche_s);
    }

    /// D1853 : ce que les caractères auront ajouté à chaque compagnie dans huit heures, en moyenne.
    fn secrets(&self, d: &Donnees) -> BTreeMap<String, f64> {
        let r = &d.ligues.bourse;
        let heures = (self.marche.cloche * r.cloche_s) as f64 / 3600.0;
        let depuis = heures % r.seance_h;
        let passe = |h: f64| 1.0 - 0.5f64.powf(h / r.nouvelle_demi_h);
        let mut secrets = BTreeMap::new();
        for (id, force) in self.marche.caracteres(d) {
            let compagnie = r.compagnies.iter().find(|c| c.id == id);
            let vivacite = compagnie.map_or(1.0, |c| c.vivacite);
            let humeur = self.marche.humeurs.get(&id).copied().unwrap_or_default();
            let prochain = force * r.caractere_chance * vivacite * r.caractere_pct / 100.0;
            let oubli = 1.0 - 0.5f64.powf(8.0 / r.caractere_oubli_h);
            secrets.insert(
                id,
                humeur.a_venir * passe(8.0) + prochain * passe(depuis) - humeur.fait * oubli,
            );
        }
        secrets
    }

    /// Le marché du serveur, que nul colon ne voit.
    pub fn marche(&self) -> &Marche {
        &self.marche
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
    /// D1853 : l'habile qui a tout deviné : il sait ce que chaque caractère fera à la prochaine séance. Personne n'en sait
    /// autant ; c'est le plus qu'on puisse en tirer.
    Initie,
    Epargne,
    /// D1856 : la voie la plus simple : tout sur le S&NP de sa planète.
    Fonds,
    /// D1856 : l'habile qui suit aussi l'élan des petites compagnies ; et celui qui ne joue qu'elles, les yeux ouverts ou au
    /// hasard.
    Complet,
    Suiveur,
    Joueur,
    Hasard,
}

/// Le gain (en Px) en dessous duquel l'habile ne se déplace pas.
const SEUIL: f64 = 0.012;

/// Ce que l'habile attend encore des nouvelles de cette action : leur force se lit, leur âge aussi.
fn a_venir(d: &Donnees, etat: &EtatBase, planete: &str, compagnie: &str) -> f64 {
    let r = &d.ligues.bourse;
    let toutes = etat.marche.nouvelles.iter();
    toutes
        .filter(|n| n.planete == planete && n.compagnie == compagnie && n.sujet != RUMEUR)
        .map(|n| {
            let taille = if n.sujet.parse::<u32>().is_err() {
                (r.fait_min_pct + r.fait_max_pct) / 2.0
            } else if n.forte {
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
pub fn financer(d: &Donnees, etat: &mut EtatBase, planete: &str, cout: f64, reserve: i64, t: i64) {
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

/// D1856 : les petites compagnies. Le suiveur lit la courbe des dernières 24 h : il monte dans ce qui monte, descend dès que
/// l'élan tombe ou que la Bourse la dit fragile. Le joueur achète et garde au hasard, jusqu'à la fin.
fn petites(d: &Donnees, etat: &mut EtatBase, jeu: Jeu, tirage: &mut u64, t: i64) {
    let r = &d.ligues.bourse;
    let plafond = bourse::plafond_tx(d, etat);
    let cotees: Vec<(String, f64, f64)> = etat
        .marche
        .cotes
        .iter()
        .filter(|(k, _)| {
            k.split_once(':')
                .is_some_and(|x| locales::ville(x.1).is_some())
        })
        .map(|(k, x)| {
            let hier = etat.marche.hier.get(k).copied().unwrap_or(*x);
            (k.clone(), *x, (x / hier).ln())
        })
        .collect();
    for (k, cote, elan) in cotees {
        let (p, c) = k.split_once(':').unwrap_or_default();
        let tenu = etat.portefeuille.get(&k).map_or(0, |x| x.nombre);
        let fragile = locales::tension(&r.locales, cote) == Some(locales::Tension::Fragile);
        if tenu > 0 && jeu != Jeu::Joueur && (elan < 0.0 || fragile) {
            let _ = bourse::vendre(d, etat, p, c, tenu, t);
        }
        let entre = if jeu == Jeu::Joueur {
            hasard(tirage) < 0.1
        } else {
            elan > 0.035 && !fragile
        };
        // Autant que ce que l'élan promet encore, comme pour une grande.
        let mise = if jeu == Jeu::Joueur {
            plafond / 9.0
        } else {
            (r.poids_tx * r.locales.profondeur * elan / 2.2).min(plafond / 6.0)
        };
        if tenu == 0 && entre {
            let n = (mise.min(plafond - bourse::engage_tx(d, etat)) / r.locales.prix / cote) as u32;
            if n > 0 {
                let prix = bourse::cours(d, etat, p, c, t).unwrap_or(0.0);
                financer(d, etat, p, prix * f64::from(n) * 1.1, 0, t);
                let _ = bourse::acheter(d, etat, p, c, n, t);
            }
        }
    }
}

/// Une connexion à la Bourse ; `secrets` : ce que l'initié sait de chaque compagnie.
fn connexion(
    d: &Donnees,
    etat: &mut EtatBase,
    (jeu, secrets): (Jeu, &BTreeMap<String, f64>),
    reserve: i64,
    tirage: &mut u64,
    t: i64,
) {
    let r = &d.ligues.bourse;
    let compagnies = &r.compagnies;
    let plafond = bourse::plafond_tx(d, etat);
    let acheter = |etat: &mut EtatBase, planete: &str, compagnie: &str, valeur: f64| {
        let mut toutes = compagnies.iter();
        let reference = match toutes.find(|c| c.id == compagnie) {
            Some(c) => c.prix,
            None => r.fonds.prix,
        };
        let libre = plafond - bourse::engage_tx(d, etat);
        let n = (valeur.min(libre) / reference).floor() as u32;
        let prix = bourse::cours(d, etat, planete, compagnie, t)?;
        let large = if compagnie == bourse::FONDS {
            10.0
        } else {
            1.0
        };
        let cout = prix * f64::from(n) * (1.02 + valeur / r.poids_tx / large);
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
        let mut genereuses: Vec<_> = compagnies.iter().collect();
        genereuses.sort_by(|a, b| b.dividende_pct.total_cmp(&a.dividende_pct));
        for c in genereuses.into_iter().take(3) {
            acheter(etat, &ici, &c.id, plafond / 3.0);
        }
        return;
    }
    if jeu == Jeu::Fonds {
        let ici = etat.planete.clone();
        acheter(etat, &ici, bourse::FONDS, plafond);
        return;
    }
    if matches!(jeu, Jeu::Complet | Jeu::Suiveur | Jeu::Joueur) {
        petites(d, etat, jeu, tirage, t);
        if jeu != Jeu::Complet {
            return;
        }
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
            + secrets.get(c).copied().unwrap_or(0.0)
            + reference
            + change::taux(etat, p).ln()
    };
    for (k, n) in tenues {
        let (p, c) = k.split_once(':').unwrap_or_default();
        if locales::ville(c).is_some() {
            continue;
        }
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
pub fn fortune(d: &Donnees, etat: &EtatBase, t: i64) -> f64 {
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
            let mut e = trader(d, niveau);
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
            // Trois attaques par jour, toutes planètes ensemble, comme sur un serveur calme.
            place.attaquer(d, t, 3.0 / par_jour as f64 / n as f64);
            place.montrer(d, e);
            bourse::avancer(d, e, vus[i], t);
            vus[i] = t;
            let secrets = if jeu == Jeu::Initie {
                place.secrets(d)
            } else {
                BTreeMap::new()
            };
            connexion(d, e, (jeu, &secrets), 0, &mut tirage, t);
            place.peser(e);
        }
        place.tenir(d, bases.iter());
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

/// D1853 : sur les séances où une règle dit « monte » ou « baisse », combien de fois le cours l'a vraiment fait avant la
/// suivante, et de combien il a bougé dans ce sens, en moyenne. Huit Traders habiles, une année.
fn justesse(d: &Donnees) {
    let r = &d.ligues.bourse;
    let (mut place, mut bases) = (Place::ouvrir(d, DEBUT, 5, 8), Vec::new());
    for _ in 0..8 {
        bases.push(trader(d, 10));
    }
    let seance = (r.seance_h * 3600.0) as i64;
    let mut mesures: BTreeMap<String, (u32, u32, f64)> = BTreeMap::new();
    let mut t = (DEBUT / seance + 1) * seance - r.cloche_s;
    for _ in 0..365 * 3 {
        // Juste avant la séance : ce que chaque règle annonce, puis huit heures de jeu.
        place.avancer(d, t);
        place.tenir(d, bases.iter());
        let forces = place.marche.caracteres(d);
        let valeur = |place: &Place| -> BTreeMap<String, f64> {
            let toutes = r.compagnies.iter();
            toutes
                .map(|c| (c.id.clone(), place.marche.valeur(d, c)))
                .collect()
        };
        let avant = valeur(&place);
        for e in &mut bases {
            t += seance / 8;
            place.avancer(d, t);
            place.attaquer(d, t, 1.0 / 8.0);
            place.montrer(d, e);
            bourse::avancer(d, e, t - seance, t);
            connexion(d, e, (Jeu::Habile, &BTreeMap::new()), 0, &mut 1, t);
            place.peser(e);
        }
        let apres = valeur(&place);
        for (id, force) in forces.into_iter().filter(|(_, f)| f.abs() > 0.3) {
            let sens = (apres[&id] - avant[&id]) * force.signum();
            let m = mesures.entry(id).or_default();
            *m = (m.0 + 1, m.1 + u32::from(sens > 0.0), m.2 + sens);
        }
    }
    for (id, (n, juste, somme)) in mesures {
        println!(
            "{id:<19} {n:>4} séances · la règle se vérifie {:.0} fois sur 100 · {:+.1} % en moyenne",
            100.0 * f64::from(juste) / f64::from(n),
            100.0 * somme / f64::from(n)
        );
    }
}

/// Un Trader neuf, sa Bourse à ce niveau, de quoi remplir son portefeuille.
pub fn trader(d: &Donnees, niveau: u32) -> EtatBase {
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
    e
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
    justesse(d);
    println!("Px par jour du métier seul, trois connexions par jour, 8 parties de 40 jours");
    for niveau in [1, 5, 10, 20, 30, 50] {
        let gains = [
            ("habile", Jeu::Habile),
            ("initié", Jeu::Initie),
            ("complet", Jeu::Complet),
            ("dividendes", Jeu::Epargne),
            ("S&NP", Jeu::Fonds),
            ("petites, à l'élan", Jeu::Suiveur),
            ("petites, au hasard", Jeu::Joueur),
            ("au hasard", Jeu::Hasard),
        ]
        .map(|(nom, jeu)| format!("{nom} {}", mesurer(d, jeu, niveau, 1, 3)));
        println!("niveau {niveau:>2} : {}", gains.join(" · "));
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

/// `simuler --petites` : les petites compagnies seules (D1856).
pub fn tableau_petites(d: &Donnees) {
    for niveau in [1, 10, 50] {
        let gains = [
            ("habile", Jeu::Habile),
            ("complet", Jeu::Complet),
            ("à l'élan", Jeu::Suiveur),
            ("au hasard", Jeu::Joueur),
            ("S&NP", Jeu::Fonds),
            ("dividendes", Jeu::Epargne),
        ]
        .map(|(nom, jeu)| format!("{nom} {}", mesurer(d, jeu, niveau, 1, 3)));
        println!("niveau {niveau:>2} : {}", gains.join(" · "));
    }
}

/// `simuler --placements` : D1865, ce qu'un colon gagne ou perd, semaine après semaine, chez un Trader habile ou qui joue au
/// hasard, et ce que ses clients rapportent au Trader (toutes ses places prises, au plus haut montant).
pub fn tableau_placements(d: &Donnees) {
    use moteur::placements::{comptes, montant_max, places, point, Point};
    const SEMAINES: usize = 8;
    for (nom, jeu) in [("habile", Jeu::Habile), ("au hasard", Jeu::Hasard)] {
        for niveau in [1, 10, 30] {
            let parties: Vec<Vec<Point>> = std::thread::scope(|s| {
                let fils: Vec<_> = (1..=8u64)
                    .map(|graine| {
                        s.spawn(move || {
                            let mut place = Place::ouvrir(d, DEBUT, graine, 1);
                            let mut tirage = graine.wrapping_mul(77_777) | 1;
                            let mut e = trader(d, niveau);
                            let secrets = BTreeMap::new();
                            let mut vu = DEBUT;
                            let mut points = Vec::new();
                            for k in 0..=(SEMAINES as i64 * 21) {
                                let t = DEBUT + k * JOUR / 3;
                                place.avancer(d, t);
                                place.attaquer(d, t, 1.0);
                                place.montrer(d, &mut e);
                                bourse::avancer(d, &mut e, vu, t);
                                vu = t;
                                if k % 21 == 0 {
                                    points.extend(point(d, &e, t));
                                }
                                connexion(d, &mut e, (jeu, &secrets), 0, &mut tirage, t);
                                place.peser(&mut e);
                                place.tenir(d, std::iter::once(&e));
                            }
                            points
                        })
                    })
                    .collect();
                fils.into_iter().filter_map(|f| f.join().ok()).collect()
            });
            let e = trader(d, niveau);
            let mise = montant_max(d, &e);
            let semaines: Vec<_> = parties
                .iter()
                .flat_map(|p| p.windows(2))
                .map(|w| comptes(d, mise, w[0], Some(w[1])))
                .collect();
            let n = semaines.len().max(1) as f64;
            let nets = semaines.iter().map(|k| k.rendu_tx - mise);
            let part = semaines.iter().map(|k| k.part_tx).sum::<i64>() as f64 / n;
            println!(
                "{nom}, niveau {niveau:>2} : {mise} TX placés, {:+.0} TX par semaine pour le colon (de {:+} à {:+}, {:.0} % des semaines en perte) ; Trader : {:.0} TX par jour avec {} clients",
                nets.clone().sum::<i64>() as f64 / n,
                nets.clone().min().unwrap_or(0),
                nets.clone().max().unwrap_or(0),
                100.0 * nets.filter(|x| *x < 0).count() as f64 / n,
                part * places(d, &e) as f64 / 7.0,
                places(d, &e),
            );
        }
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
    let secrets = BTreeMap::new();
    connexion(d, etat, (Jeu::Complet, &secrets), RESERVE_TX, &mut 1, t);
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
    place.tenir(d, std::iter::once(&*etat));
}

/// Ce que vaut sa Bourse : ses actions et ses monnaies d'ailleurs.
pub fn valeur(d: &Donnees, etat: &EtatBase, t: i64) -> f64 {
    fortune(d, etat, t) - etat.tx as f64 * change::taux(etat, &etat.planete)
}
