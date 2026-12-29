//! D1424 (Preda, 21/12 : « chaque véhicule a son stockage ; quand les véhicules sont réunis en flotte, il n'y a pas de
//! stockage commun ; les nouveaux items reçus sont donnés à un vaisseau, et le mode équilibrer répartit temporairement les
//! items dans plusieurs pour équilibrer le poids, afin de ne pas ralentir la flotte quand c'est possible »).
//!
//! `Vaisseau.soute` est ce que porte chaque véhicule ; `Flotte.soute` en reste la somme, tenue par tout le jeu (achats,
//! missions, combats, pillages). [`Flotte::ranger`] les accorde après chaque ordre et chaque calcul : ce qui arrive va
//! dans un seul véhicule (celui qui a le plus de place), et dans les suivants seulement s'il n'y tient pas ; ce qui part
//! est pris à celui qui en a le plus. Les liquides suivent la même règle dans les Cuves (D976).
//!
//! D1425 (Preda, 21/12 : « les munitions et carburant peuvent être stockés dans un véhicule et être répartis à toute la
//! flotte, comme pour les items, quand le bouton est enclenché ; il est enclenché de base ») : équilibrée, la flotte met en
//! commun ses munitions et son carburant ; sinon, chaque véhicule tire et roule avec les siens, et le carburant reçu se
//! partage à parts égales entre ceux qui en brûlent (chacun fait son plein).

use std::collections::BTreeMap;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::flottes::{Flotte, Vaisseau};

const RIEN: f64 = 1e-6;

/// D1425 : où les véhicules d'une flotte prennent leurs munitions pendant un combat : la réserve commune, ou la leur.
pub(crate) enum Reserve {
    Commune(BTreeMap<String, f64>),
    Chacun,
}

impl Reserve {
    /// Le profil de combat de ce véhicule, armé avec ce que la réserve lui donne.
    pub(crate) fn profil(&mut self, d: &Donnees, v: &Vaisseau) -> crate::combat::Profil {
        match self {
            Reserve::Commune(stock) => crate::combat::profil_vehicule(d, v, stock),
            Reserve::Chacun => crate::combat::profil_vehicule(d, v, &mut v.soute.clone()),
        }
    }

    /// Où ce véhicule prend ses munitions.
    pub(crate) fn stock<'a>(&'a self, v: &'a Vaisseau) -> &'a BTreeMap<String, f64> {
        match self {
            Reserve::Commune(stock) => stock,
            Reserve::Chacun => &v.soute,
        }
    }
}

impl Vaisseau {
    /// Ce qu'il porte lui-même, sans les liquides ni les munitions de son Poste de combat (D2018), en kg.
    pub fn fret_kg(&self, d: &Donnees) -> f64 {
        self.porte_kg(d, false) - self.munitions_au_poste_kg(d)
    }

    /// D2018 : les munitions rangées dans son Poste de combat, en kg ; le trop-plein voyage au Stockage.
    pub fn munitions_au_poste_kg(&self, d: &Donnees) -> f64 {
        let siennes: f64 = self
            .soute
            .iter()
            .filter(|(o, _)| crate::armes::est_munition(&d.flottes.tourelles, o))
            .map(|(o, q)| q * d.poids_kg(o))
            .sum();
        siennes.min(self.munitions_max_kg(d))
    }

    /// Les liquides de sa Cuve, en kg.
    pub fn liquides_kg(&self, d: &Donnees) -> f64 {
        self.porte_kg(d, true)
    }

    fn porte_kg(&self, d: &Donnees, liquide: bool) -> f64 {
        self.soute
            .iter()
            .filter(|(o, _)| d.liquide(o) == liquide)
            .map(|(o, q)| q * d.poids_kg(o))
            .sum()
    }

    /// La place qui lui reste pour cet objet, en kg.
    fn place_kg(&self, d: &Donnees, objet: &str) -> f64 {
        if d.liquide(objet) {
            self.reservoir_max_kg(d) - self.liquides_kg(d)
        } else {
            let libre = self.soute_max_kg(d) - self.fret_kg(d);
            if crate::armes::est_munition(&d.flottes.tourelles, objet) {
                libre + self.munitions_max_kg(d) - self.munitions_au_poste_kg(d)
            } else {
                libre
            }
        }
    }

    /// D2018 : ce qui reste de place à une munition dans son Poste de combat ; rien pour un autre objet.
    fn poste_libre_kg(&self, d: &Donnees, objet: &str) -> f64 {
        if crate::armes::est_munition(&d.flottes.tourelles, objet) {
            (self.munitions_max_kg(d) - self.munitions_au_poste_kg(d)).max(0.0)
        } else {
            0.0
        }
    }

    fn mettre(&mut self, objet: &str, quantite: f64) {
        *self.soute.entry(objet.to_string()).or_insert(0.0) += quantite;
    }

    /// Retire au plus `quantite` ; rend ce qui est sorti.
    fn oter(&mut self, objet: &str, quantite: f64) -> f64 {
        let Some(a) = self.soute.get_mut(objet) else {
            return 0.0;
        };
        let pris = a.min(quantite);
        *a -= pris;
        if *a <= RIEN {
            self.soute.remove(objet);
        }
        pris
    }
}

impl Flotte {
    /// D1425 : ses munitions pour un combat.
    pub(crate) fn reserve(&self) -> Reserve {
        if self.repartir || self.vaisseaux.len() < 2 {
            Reserve::Commune(self.soute.clone())
        } else {
            Reserve::Chacun
        }
    }

    /// D1425 : ce carburant se partage à parts égales entre ceux qui en brûlent (flotte non équilibrée).
    fn chacun_son_plein(&self, d: &Donnees, objet: &str) -> bool {
        !self.repartir
            && d.flottes
                .vitesse
                .carburants
                .iter()
                .any(|c| c.objet == objet)
    }

    /// Les rangs de ceux qui brûlent du carburant (`moteurs`).
    fn rangs_moteurs(&self, d: &Donnees) -> Vec<usize> {
        let aerienne = self.vaisseaux.iter().any(|v| v.vole(d));
        (0..self.vaisseaux.len())
            .filter(|&n| {
                let v = &self.vaisseaux[n];
                (!aerienne || v.vole(d)) && !v.est_unite(d)
            })
            .collect()
    }

    /// D1425 : le carburant dont la flotte dispose pour rouler ou sauter : tout, si elle est équilibrée ; sinon, elle
    /// s'arrête avec le premier à sec (ils en brûlent tous autant).
    pub fn carburant_a_bord(&self, d: &Donnees, objet: &str) -> f64 {
        let tout = self.soute.get(objet).copied().unwrap_or(0.0);
        if !self.chacun_son_plein(d, objet) {
            return tout;
        }
        let mut copie;
        let f = if self.rangee() {
            self
        } else {
            copie = self.clone();
            copie.ranger(d);
            &copie
        };
        let rangs = f.rangs_moteurs(d);
        let moindre = rangs
            .iter()
            .map(|&n| f.vaisseaux[n].soute.get(objet).copied().unwrap_or(0.0))
            .fold(f64::INFINITY, f64::min);
        if rangs.is_empty() {
            tout
        } else {
            (moindre * rangs.len() as f64).min(tout)
        }
    }

    fn porte_en_tout(&self, objet: &str) -> f64 {
        self.vaisseaux
            .iter()
            .filter_map(|v| v.soute.get(objet))
            .sum()
    }

    /// Vrai si les véhicules portent exactement ce que dit la somme.
    pub fn rangee(&self) -> bool {
        self.vaisseaux.is_empty()
            || (self
                .soute
                .iter()
                .all(|(o, q)| (self.porte_en_tout(o) - q).abs() <= RIEN)
                && self
                    .vaisseaux
                    .iter()
                    .flat_map(|v| v.soute.keys())
                    .all(|o| self.soute.contains_key(o)))
    }

    /// Accorde ce que porte chaque véhicule à la somme de la flotte.
    pub fn ranger(&mut self, d: &Donnees) {
        if self.rangee() {
            return;
        }
        let objets: std::collections::BTreeSet<String> = self
            .soute
            .keys()
            .chain(self.vaisseaux.iter().flat_map(|v| v.soute.keys()))
            .cloned()
            .collect();
        // D'abord ce qui est parti (la place se libère), puis ce qui est arrivé.
        let ecart =
            |f: &Flotte, o: &str| f.soute.get(o).copied().unwrap_or(0.0) - f.porte_en_tout(o);
        for o in &objets {
            let mut trop = -ecart(self, o);
            if trop > RIEN && self.chacun_son_plein(d, o) {
                let rangs = self.rangs_moteurs(d);
                let part = trop / rangs.len().max(1) as f64;
                for n in rangs {
                    trop -= self.vaisseaux[n].oter(o, part);
                }
            }
            while trop > RIEN {
                let Some(n) = self.plus_grand(|v| v.soute.get(o).copied().unwrap_or(0.0)) else {
                    break;
                };
                let pris = self.vaisseaux[n].oter(o, trop);
                if pris <= 0.0 {
                    break;
                }
                trop -= pris;
            }
        }
        for o in &objets {
            let mut recu = ecart(self, o);
            if recu > RIEN && self.chacun_son_plein(d, o) {
                recu -= self.faire_les_pleins(d, o, recu);
            }
            if recu > RIEN {
                self.recevoir(d, o, recu);
            }
        }
    }

    /// D1425 : partage ce carburant entre ceux qui en brûlent, dans la place de chaque Cuve ; rend ce qui a été versé.
    fn faire_les_pleins(&mut self, d: &Donnees, objet: &str, quantite: f64) -> f64 {
        let poids = d.poids_kg(objet).max(1e-9);
        let mut rangs = self.rangs_moteurs(d);
        let mut reste = quantite;
        while reste > RIEN && !rangs.is_empty() {
            let part = reste / rangs.len() as f64;
            let mut pleins = Vec::new();
            for &n in &rangs {
                let place = (self.vaisseaux[n].place_kg(d, objet) / poids).max(0.0);
                let pris = part.min(place);
                if pris > 0.0 {
                    self.vaisseaux[n].mettre(objet, pris);
                    reste -= pris;
                }
                if place <= part {
                    pleins.push(n);
                }
            }
            if pleins.is_empty() {
                break;
            }
            rangs.retain(|n| !pleins.contains(n));
        }
        quantite - reste.max(0.0)
    }

    /// Le véhicule pour lequel cette mesure est la plus grande (le premier, à égalité).
    fn plus_grand(&self, mesure: impl Fn(&Vaisseau) -> f64) -> Option<usize> {
        let mut meilleur: Option<(usize, f64)> = None;
        for (n, v) in self.vaisseaux.iter().enumerate() {
            let m = mesure(v);
            if meilleur.is_none_or(|(_, b)| m > b + RIEN) {
                meilleur = Some((n, m));
            }
        }
        meilleur.map(|(n, _)| n)
    }

    /// Ce qui arrive va dans un seul véhicule ; s'il n'y tient pas, le reste va dans le suivant qui a le plus de place. Ce
    /// qui ne tient nulle part reste au premier (il est surchargé).
    fn recevoir(&mut self, d: &Donnees, objet: &str, quantite: f64) {
        let poids = d.poids_kg(objet);
        let entier = d.objet(objet).is_some_and(|f| !f.vrac);
        let Some(premier) = self.plus_grand(|v| v.place_kg(d, objet)) else {
            return;
        };
        let mut reste = quantite;
        // D2018 : une munition remplit d'abord les Postes de combat, puis les Stockages.
        for _ in 0..2 * self.vaisseaux.len() {
            let au_poste = self
                .vaisseaux
                .iter()
                .any(|v| v.poste_libre_kg(d, objet) > RIEN);
            let place_de = |v: &Vaisseau| {
                if au_poste {
                    v.poste_libre_kg(d, objet)
                } else {
                    v.place_kg(d, objet)
                }
            };
            let Some(n) = self.plus_grand(place_de) else {
                break;
            };
            let place = place_de(&self.vaisseaux[n]) + RIEN;
            let mut pris = if poids > 0.0 {
                (place / poids).max(0.0).min(reste)
            } else {
                reste
            };
            if entier && pris < reste {
                pris = pris.floor();
            }
            if pris <= 0.0 {
                break;
            }
            self.vaisseaux[n].mettre(objet, pris);
            reste -= pris;
            if reste <= RIEN {
                return;
            }
        }
        self.vaisseaux[premier].mettre(objet, reste);
    }

    /// Le fret de chaque véhicule, en kg, avec la marchandise de la mission et le colis : dans celui qui a le plus de place.
    pub(crate) fn frets_kg(&self, d: &Donnees) -> Vec<f64> {
        let mut copie;
        let f = if self.rangee() {
            self
        } else {
            copie = self.clone();
            copie.ranger(d);
            &copie
        };
        let mut frets: Vec<f64> = f.vaisseaux.iter().map(|v| v.fret_kg(d)).collect();
        let places: Vec<f64> = f.vaisseaux.iter().map(|v| v.soute_max_kg(d)).collect();
        let mut a_part = self.a_part_kg(d);
        for _ in 0..frets.len() {
            if a_part <= RIEN {
                break;
            }
            let Some(n) = (0..frets.len())
                .max_by(|&a, &b| (places[a] - frets[a]).total_cmp(&(places[b] - frets[b])))
            else {
                break;
            };
            let pris = (places[n] - frets[n]).max(0.0).min(a_part);
            frets[n] += pris;
            a_part -= pris;
        }
        if let Some(f) = frets.first_mut() {
            *f += a_part.max(0.0);
        }
        frets
    }

    /// Surchargée (D1197, D1438) : un de ses véhicules porte plus que son stockage. En mode équilibré, c'est la somme qui
    /// compte : les autres prennent le trop-plein.
    pub fn deborde(&self, d: &Donnees) -> bool {
        if self.repartir {
            return self.fret_kg(d) > self.soute_max_kg(d) + RIEN;
        }
        self.frets_kg(d)
            .iter()
            .zip(&self.vaisseaux)
            .any(|(kg, v)| *kg > v.soute_max_kg(d) + RIEN)
    }

    /// Au Quai, charge ce véhicule-là. La soute se surcharge jusqu'à une limite (D1197) ; la Cuve, jamais.
    pub(crate) fn charger_vehicule(
        &mut self,
        d: &Donnees,
        position: usize,
        objet: &str,
        quantite: f64,
    ) -> Result<(), Refus> {
        self.ranger(d);
        let v = self
            .vaisseaux
            .get_mut(position)
            .ok_or(Refus::EmplacementInconnu)?;
        v.mettre(objet, quantite);
        if v.liquides_kg(d) > v.reservoir_max_kg(d) + RIEN {
            return Err(Refus::ReservoirPlein);
        }
        let limite = v.soute_max_kg(d) * (1.0 + d.flottes.regles.surcharge_soute_pct / 100.0);
        if v.fret_kg(d) > limite + RIEN {
            return Err(Refus::SoutePleine);
        }
        *self.soute.entry(objet.to_string()).or_insert(0.0) += quantite;
        Ok(())
    }

    /// Prend cette quantité dans ce véhicule-là (la somme de la flotte n'est pas touchée).
    pub(crate) fn prendre_au_vehicule(
        &mut self,
        d: &Donnees,
        position: usize,
        objet: &str,
        quantite: f64,
    ) -> Result<(), Refus> {
        self.ranger(d);
        let v = self
            .vaisseaux
            .get_mut(position)
            .ok_or(Refus::EmplacementInconnu)?;
        if v.soute.get(objet).copied().unwrap_or(0.0) + 1e-9 < quantite {
            return Err(Refus::ObjetAbsent);
        }
        v.oter(objet, quantite);
        Ok(())
    }

    /// Passe une quantité d'un véhicule à un autre de la flotte, dans la place qu'il a.
    pub fn passer(
        &mut self,
        d: &Donnees,
        de: usize,
        vers: usize,
        objet: &str,
        quantite: f64,
    ) -> Result<(), Refus> {
        if de == vers || vers >= self.vaisseaux.len() {
            return Err(Refus::EmplacementInconnu);
        }
        self.prendre_au_vehicule(d, de, objet, quantite)?;
        let v = &mut self.vaisseaux[vers];
        if v.place_kg(d, objet) + RIEN < quantite * d.poids_kg(objet) {
            return Err(if d.liquide(objet) {
                Refus::ReservoirPlein
            } else {
                Refus::SoutePleine
            });
        }
        v.mettre(objet, quantite);
        Ok(())
    }

    /// Une unité meurt (D1115) : ce qu'elle portait est perdu avec elle, sauf ce qui ne se perd jamais (D656).
    pub(crate) fn perdre_avec(&mut self, d: &Donnees, porte: &BTreeMap<String, f64>) {
        for (o, q) in porte {
            if crate::flottes::imperdable(d, o) {
                continue;
            }
            if let Some(a) = self.soute.get_mut(o) {
                *a -= q;
                if *a <= RIEN {
                    self.soute.remove(o);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    fn flotte(n: usize) -> Flotte {
        let d = donnees();
        let mut f = Flotte::vide([0.0, 0.0]);
        for _ in 0..n {
            f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        }
        f
    }

    /// Ce qui arrive va à un seul véhicule ; trop gros, il déborde sur le suivant ; ce qui part est repris.
    #[test]
    fn ce_qui_arrive_va_a_un_seul_vehicule() {
        let d = donnees();
        let mut f = flotte(3);
        let un = f.vaisseaux[0].soute_max_kg(d);
        f.soute.insert("ferraille".into(), un * 0.5);
        f.soute.insert("carburant".into(), 20.0);
        f.ranger(d);
        assert_eq!(f.vaisseaux.iter().filter(|v| v.fret_kg(d) > 0.0).count(), 1);
        assert_eq!(
            f.vaisseaux
                .iter()
                .filter(|v| v.liquides_kg(d) > 0.0)
                .count(),
            1
        );
        // Un autre objet va à celui qui a le plus de place : pas le même.
        f.soute.insert("ferrite".into(), 10.0);
        f.ranger(d);
        assert_eq!(f.vaisseaux[1].soute.get("ferrite"), Some(&10.0));
        f.soute.insert("ferraille".into(), un * 2.2);
        f.ranger(d);
        assert!(f.rangee() && !f.deborde(d));
        assert!(f.vaisseaux.iter().all(|v| v.fret_kg(d) <= un + 1e-3));
        f.soute.remove("ferraille");
        f.ranger(d);
        assert!(f
            .vaisseaux
            .iter()
            .all(|v| !v.soute.contains_key("ferraille")));
        // Des pièces entières ne se coupent pas en deux.
        f.soute.insert("veh_turbine".into(), 5.0);
        f.ranger(d);
        assert!(f
            .vaisseaux
            .iter()
            .filter_map(|v| v.soute.get("veh_turbine"))
            .all(|q| q.fract() == 0.0));
    }

    /// Un seul véhicule plein ralentit la flotte ; équilibrer lui rend sa vitesse sans rien changer à ce que chacun porte.
    #[test]
    fn equilibrer_ne_change_que_la_vitesse() {
        let d = donnees();
        let mut f = flotte(3);
        let un = f.vaisseaux[0].soute_max_kg(d);
        f.repartir = false;
        let vide = f.vitesse_route_kmh(d);
        f.soute.insert("ferraille".into(), un);
        f.ranger(d);
        let sans = f.vitesse_route_kmh(d);
        let avant = f.vaisseaux.clone();
        f.repartir = true;
        let avec = f.vitesse_route_kmh(d);
        assert!(sans < avec && avec < vide, "{sans} {avec} {vide}");
        f.ranger(d);
        assert_eq!(f.vaisseaux, avant);
    }

    /// D1425 : équilibrée (de base), la flotte roule et tire avec ce que porte un seul véhicule ; sinon, chacun a le sien.
    #[test]
    fn munitions_et_carburant_se_partagent_si_equilibree() {
        let d = donnees();
        let mut f = flotte(2);
        assert!(f.repartir);
        let o = d.flottes.vitesse.carburants[0].objet.clone();
        f.soute.insert(o.clone(), 60.0);
        f.ranger(d);
        assert_eq!(f.vaisseaux[0].soute[&o], 60.0);
        assert_eq!(f.carburant_a_bord(d, &o), 60.0);
        f.repartir = false;
        assert_eq!(f.carburant_a_bord(d, &o), 0.0);
        assert!(f.carburant_utilisable(d).is_none());
        f.passer(d, 0, 1, &o, 20.0).unwrap();
        assert_eq!(f.carburant_a_bord(d, &o), 40.0);
        // Ce qu'on brûle est pris à chacun, ce qu'on reçoit se partage.
        f.soute.insert(o.clone(), 40.0);
        f.ranger(d);
        assert_eq!(
            (f.vaisseaux[0].soute[&o], f.vaisseaux[1].soute[&o]),
            (30.0, 10.0)
        );
        f.soute.insert(o.clone(), 60.0);
        f.ranger(d);
        assert_eq!(
            (f.vaisseaux[0].soute[&o], f.vaisseaux[1].soute[&o]),
            (40.0, 20.0)
        );
    }

    #[test]
    fn passer_d_un_vehicule_a_l_autre() {
        let d = donnees();
        let mut f = flotte(2);
        let un = f.vaisseaux[0].soute_max_kg(d);
        f.soute.insert("ferraille".into(), 30.0);
        f.ranger(d);
        f.passer(d, 0, 1, "ferraille", 10.0).unwrap();
        assert_eq!(f.vaisseaux[0].soute["ferraille"], 20.0);
        assert_eq!(f.vaisseaux[1].soute["ferraille"], 10.0);
        assert!(f.rangee());
        assert_eq!(
            f.clone().passer(d, 0, 1, "ferraille", 21.0),
            Err(Refus::ObjetAbsent)
        );
        assert_eq!(
            f.clone().passer(d, 0, 0, "ferraille", 1.0),
            Err(Refus::EmplacementInconnu)
        );
        f.charger_vehicule(d, 1, "ferrite", un - 10.0).unwrap();
        assert_eq!(
            f.clone().passer(d, 0, 1, "ferraille", 1.0),
            Err(Refus::SoutePleine)
        );
        // Surchargé, il bloque la flotte, sauf si les autres prennent son trop-plein.
        f.charger_vehicule(d, 1, "ferrite", 10.0).unwrap();
        f.repartir = false;
        assert!(f.deborde(d));
        f.repartir = true;
        assert!(!f.deborde(d));
    }
}
