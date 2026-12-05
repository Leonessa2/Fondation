//! Les flottes : des véhicules sortis du hangar, qui se déplacent sur la carte (D544).
//!
//! Un trajet est calculé une fois au départ ; la position à un instant donné s'en déduit. Les
//! règles des ordres (qui peut faire quoi, et quand) sont dans [`crate::actions`].

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Domaine, Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::trajets::{self, Chemin};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Trajet {
    /// Les points du chemin : [x, y, distance depuis le départ].
    pub points: Chemin,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// Prise en main : le véhicule n'ira pas plus loin sur ce chemin (une horde approche).
    #[serde(default)]
    pub barrage: Option<f64>,
}

impl Trajet {
    /// Distance parcourue à cet instant.
    pub fn parcouru(&self, instant: f64) -> f64 {
        let total = trajets::longueur(&self.points);
        let duree = (self.arrivee - self.depart) as f64;
        let part = ((instant - self.depart as f64) / duree.max(1.0)).clamp(0.0, 1.0);
        (total * part).min(self.barrage.unwrap_or(f64::INFINITY))
    }
}

/// Un véhicule : une carcasse, sa soute, et les équipements qu'on y a montés (D545). Chaque
/// équipement a son stockage, où l'on range ce qui le fait marcher (D546).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Vaisseau {
    pub modele: String,
    pub equipements: Vec<String>,
    /// Dégâts reçus. PROVISOIRE : rien n'en inflige tant qu'il n'y a pas de combats.
    pub degats_pct: f64,
    /// Équipement → objet → quantité.
    pub contenus: BTreeMap<String, BTreeMap<String, f64>>,
    /// Niveau de chaque emplacement amélioré (équipement, ou « soute ») ; absent : le niveau
    /// d'usine. Le niveau reste à l'emplacement quand on démonte l'équipement (D547).
    pub niveaux: BTreeMap<String, u32>,
}

/// L'emplacement de la soute, pour les niveaux.
pub const SOUTE: &str = "soute";

/// Ce que fournit le contenu des équipements d'un véhicule.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Apports {
    pub cpu: u32,
    pub mw: f64,
    pub portance_kg: f64,
    pub puissance: f64,
}

/// Les bases d'avant D545 n'enregistraient que le nom du véhicule : il est alors complet.
impl<'de> Deserialize<'de> for Vaisseau {
    fn deserialize<D: Deserializer<'de>>(lecteur: D) -> Result<Vaisseau, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Lu {
            Nom(String),
            Vaisseau {
                modele: String,
                equipements: Vec<String>,
                degats_pct: f64,
                #[serde(default)]
                contenus: BTreeMap<String, BTreeMap<String, f64>>,
                #[serde(default)]
                niveaux: BTreeMap<String, u32>,
            },
        }
        Ok(match Lu::deserialize(lecteur)? {
            Lu::Nom(modele) => Vaisseau::d_usine(crate::donnees::donnees(), &modele),
            Lu::Vaisseau {
                modele,
                equipements,
                degats_pct,
                contenus,
                niveaux,
            } => Vaisseau {
                modele,
                equipements,
                degats_pct,
                contenus,
                niveaux,
            },
        })
    }
}

impl Vaisseau {
    /// Une carcasse : rien d'autre que sa soute.
    pub fn carcasse(modele: &str) -> Vaisseau {
        Vaisseau {
            modele: modele.to_string(),
            equipements: Vec::new(),
            degats_pct: 0.0,
            contenus: BTreeMap::new(),
            niveaux: BTreeMap::new(),
        }
    }

    /// Niveau d'un emplacement : un équipement, ou la soute.
    pub fn niveau(&self, d: &Donnees, id: &str) -> u32 {
        self.niveaux
            .get(id)
            .copied()
            .unwrap_or_else(|| d.flottes.equipement(id).map_or(1, |e| e.niveau))
    }

    /// Ce que l'amélioration au niveau suivant coûte, en TX.
    pub fn cout_amelioration(&self, d: &Donnees, id: &str) -> i64 {
        let r = &d.flottes.regles;
        let niveau = self.niveau(d, id).max(1);
        (r.amelioration_tx * r.croissance_cout.powi(niveau as i32 - 1)).round() as i64
    }

    /// Capacité du stockage d'un équipement à son niveau.
    pub fn stockage_kg(&self, d: &Donnees, equipement: &str) -> f64 {
        let Some(fiche) = d.flottes.equipement(equipement) else {
            return 0.0;
        };
        let niveau = self.niveau(d, equipement).max(1);
        fiche.stockage_kg * d.flottes.regles.croissance_stockage.powi(niveau as i32 - 1)
    }

    /// Capacité de sa soute à son niveau.
    pub fn soute_max_kg(&self, d: &Donnees) -> f64 {
        let base = d.flottes.vaisseau(&self.modele).map_or(0.0, |v| v.soute_kg);
        let niveau = self.niveau(d, SOUTE).max(1);
        base * d.flottes.regles.croissance_stockage.powi(niveau as i32 - 1)
    }

    /// Un véhicule complet, avec le contenu d'usine de ses équipements.
    pub fn d_usine(d: &Donnees, modele: &str) -> Vaisseau {
        let mut v = Vaisseau::carcasse(modele);
        for e in d.flottes.equipements.iter().filter(|e| e.requis) {
            v.equipements.push(e.id.clone());
            v.contenus.insert(e.id.clone(), e.origine.clone());
        }
        v
    }

    /// Vrai si aucun équipement indispensable ne manque.
    pub fn complet(&self, d: &Donnees) -> bool {
        d.flottes
            .equipements
            .iter()
            .all(|e| !e.requis || self.equipements.contains(&e.id))
    }

    /// Poids de ce que contient un équipement.
    pub fn contenu_kg(&self, d: &Donnees, equipement: &str) -> f64 {
        self.contenus
            .get(equipement)
            .map_or(0.0, |c| c.iter().map(|(o, q)| q * d.poids_kg(o)).sum())
    }

    /// Ce que fournit le contenu de ses équipements.
    pub fn apports(&self, d: &Donnees) -> Apports {
        let mut total = Apports::default();
        for (objet, quantite) in self
            .equipements
            .iter()
            .filter_map(|e| self.contenus.get(e))
            .flatten()
        {
            if let Some(a) = d.flottes.apport(objet) {
                total.cpu += a.cpu * quantite.round() as u32;
                total.mw += a.mw * quantite;
                total.portance_kg += a.portance_kg * quantite;
                total.puissance += a.puissance * quantite;
            }
        }
        total
    }

    /// CPU et MW pris par ses équipements.
    pub fn besoins(&self, d: &Donnees) -> (u32, f64) {
        let fiches = || {
            self.equipements
                .iter()
                .filter_map(|e| d.flottes.equipement(e))
        };
        (fiches().map(|e| e.cpu).sum(), fiches().map(|e| e.mw).sum())
    }

    /// Masse du véhicule : carcasse, équipements et ce qu'ils contiennent (sans la soute).
    pub fn masse_kg(&self, d: &Donnees) -> f64 {
        let equipements: f64 = self.equipements.iter().map(|e| d.poids_kg(e)).sum();
        let contenus: f64 = self.contenus.keys().map(|e| self.contenu_kg(d, e)).sum();
        d.poids_kg(&self.modele) + equipements + contenus
    }

    /// Dit pourquoi le véhicule ne peut pas partir (rien : il peut).
    pub fn fonctionne(&self, d: &Donnees) -> Result<(), Refus> {
        if !self.complet(d) {
            return Err(Refus::VehiculeIncomplet);
        }
        let (cpu, mw) = self.besoins(d);
        let apports = self.apports(d);
        if apports.mw + 1e-9 < mw {
            return Err(Refus::EnergieInsuffisante);
        }
        if apports.cpu < cpu {
            return Err(Refus::CpuInsuffisant);
        }
        Ok(())
    }

    /// Range un objet dans le premier équipement monté qui l'accepte et a la place.
    pub fn ranger(&mut self, d: &Donnees, objet: &str) -> Result<(), Refus> {
        let poids = d.poids_kg(objet);
        let mut accepte = false;
        for id in self.equipements.clone() {
            let Some(fiche) = d.flottes.equipement(&id) else {
                continue;
            };
            if !fiche.accepte.iter().any(|a| a == objet) {
                continue;
            }
            accepte = true;
            if self.contenu_kg(d, &id) + poids <= self.stockage_kg(d, &id) + 1e-9 {
                let contenu = self.contenus.entry(id).or_default();
                *contenu.entry(objet.to_string()).or_insert(0.0) += 1.0;
                return Ok(());
            }
        }
        Err(if accepte {
            Refus::StockagePlein
        } else {
            Refus::DemandeInvalide
        })
    }

    /// Retire une unité d'un objet du stockage d'un équipement.
    pub fn sortir(&mut self, equipement: &str, objet: &str) -> Result<(), Refus> {
        let contenu = self
            .contenus
            .get_mut(equipement)
            .ok_or(Refus::ObjetAbsent)?;
        let quantite = contenu.get_mut(objet).ok_or(Refus::ObjetAbsent)?;
        *quantite -= 1.0;
        if *quantite <= 1e-9 {
            contenu.remove(objet);
        }
        Ok(())
    }

    /// Vide le stockage d'un équipement.
    pub fn vider(&mut self, equipement: &str) -> BTreeMap<String, f64> {
        self.contenus.remove(equipement).unwrap_or_default()
    }

    fn vitesse_kmh(&self, d: &Donnees) -> f64 {
        self.equipements
            .iter()
            .filter_map(|id| d.flottes.equipement(id))
            .map(|e| e.vitesse_kmh)
            .sum()
    }
}

/// Une flotte roule ou vole, jamais les deux (D123) : avec des appareils aériens, les véhicules
/// terrestres voyagent dans les transporteurs.
pub fn melange_possible(d: &Donnees, vaisseaux: &[Vaisseau]) -> bool {
    let fiches = || {
        vaisseaux
            .iter()
            .filter_map(|v| d.flottes.vaisseau(&v.modele))
    };
    let terrestres = fiches().filter(|f| f.domaine == Domaine::Terre).count();
    let places: usize = fiches().map(|f| f.transporte).sum();
    terrestres == vaisseaux.len() || terrestres <= places
}

/// Une flotte, dans son emplacement. Sans véhicule, l'emplacement est libre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Flotte {
    pub vaisseaux: Vec<Vaisseau>,
    /// Où elle est, ou d'où elle est partie.
    pub position: Point,
    pub trajet: Option<Trajet>,
    /// Ce qu'elle transporte (kg ou unités).
    pub soute: BTreeMap<String, f64>,
    /// La mission dont elle transporte la marchandise.
    pub mission: Option<String>,
}

impl Flotte {
    pub fn vide(d: &Donnees) -> Flotte {
        Flotte {
            vaisseaux: Vec::new(),
            position: d.carte.base,
            trajet: None,
            soute: BTreeMap::new(),
            mission: None,
        }
    }

    /// Vrai si la flotte est arrêtée à cet endroit.
    pub fn est_a(&self, d: &Donnees, lieu: Point) -> bool {
        self.trajet.is_none() && trajets::distance(self.position, lieu) <= d.flottes.regles.portee_u
    }

    pub fn soute_max_kg(&self, d: &Donnees) -> f64 {
        self.vaisseaux.iter().map(|v| v.soute_max_kg(d)).sum()
    }

    pub fn soute_kg(&self, d: &Donnees) -> f64 {
        let objets: f64 = self
            .soute
            .iter()
            .map(|(objet, quantite)| quantite * d.poids_kg(objet))
            .sum();
        let mission = self.mission.as_ref().and_then(|id| d.mission(id));
        objets + mission.map_or(0.0, |m| m.poids_kg)
    }

    /// Masse de la flotte, soute comprise.
    pub fn masse_kg(&self, d: &Donnees) -> f64 {
        self.vaisseaux.iter().map(|v| v.masse_kg(d)).sum::<f64>() + self.soute_kg(d)
    }

    /// Ce que ses turbines soulèvent (D546).
    pub fn portance_kg(&self, d: &Donnees) -> f64 {
        self.vaisseaux
            .iter()
            .map(|v| v.apports(d).portance_kg)
            .sum()
    }

    /// Dit pourquoi la flotte ne peut pas partir (rien : elle peut).
    pub fn depart_possible(&self, d: &Donnees) -> Result<(), Refus> {
        for v in &self.vaisseaux {
            v.fonctionne(d)?;
        }
        if self.masse_kg(d) > self.portance_kg(d) + 1e-6 {
            return Err(Refus::TropLourd);
        }
        Ok(())
    }

    /// Vrai si tous ses véhicules peuvent partir.
    pub fn prete(&self, d: &Donnees) -> bool {
        self.depart_possible(d).is_ok()
    }

    /// Vitesse sur terrain normal (unités par seconde) : celle du plus lent. Ceux qui voyagent en
    /// soute ne ralentissent personne.
    fn vitesse_u_s(&self, d: &Donnees, tutoriel: u8) -> f64 {
        if tutoriel < TUTO_LIBRE {
            return d.flottes.regles.vitesse_tutoriel_u_s;
        }
        let vole = |v: &&Vaisseau| {
            let fiche = d.flottes.vaisseau(&v.modele);
            fiche.is_some_and(|f| f.domaine == Domaine::Air)
        };
        let aerienne = self.vaisseaux.iter().any(|v| vole(&v));
        self.vaisseaux
            .iter()
            .filter(|v| !aerienne || vole(v))
            .map(|v| v.vitesse_kmh(d) / d.flottes.regles.km_par_u / 3600.0)
            .fold(f64::INFINITY, f64::min)
    }
}

/// Le trajet que ferait cette flotte si elle partait maintenant. Aucun si l'endroit est
/// inaccessible par la terre.
pub fn preparer(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
    but: Point,
    maintenant: i64,
) -> Option<Trajet> {
    let flotte = etat.flottes.get(flotte)?;
    if flotte.vaisseaux.is_empty() || !flotte.prete(d) || !but.iter().all(|c| c.is_finite()) {
        return None;
    }
    let dangers: Vec<Point> = etat.horde.into_iter().collect();
    let points = trajets::chercher(
        flotte.position_a(maintenant),
        but,
        &dangers,
        d.flottes.regles.rayon_horde_u,
    )?;
    let duree = trajets::longueur(&points) / flotte.vitesse_u_s(d, etat.tutoriel);
    Some(Trajet {
        points,
        depart: maintenant,
        arrivee: maintenant + (duree.ceil() as i64).max(1),
        barrage: None,
    })
}

impl Flotte {
    /// Où est la flotte à cet instant.
    pub fn position_a(&self, instant: i64) -> Point {
        match &self.trajet {
            Some(t) => trajets::point_a(&t.points, t.parcouru(instant as f64)),
            None => self.position,
        }
    }
}
