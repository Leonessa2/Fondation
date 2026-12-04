//! Les flottes : des véhicules sortis du hangar, qui se déplacent sur la carte (D544).
//!
//! Un trajet est calculé une fois au départ ; la position à un instant donné s'en déduit. Les
//! règles des ordres (qui peut faire quoi, et quand) sont dans [`crate::actions`].

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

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

/// Un véhicule : une carcasse, sa soute, et les équipements qu'on y a montés (D545).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Vaisseau {
    pub modele: String,
    pub equipements: Vec<String>,
    /// Dégâts reçus. PROVISOIRE : rien n'en inflige tant qu'il n'y a pas de combats.
    pub degats_pct: f64,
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
            },
        }
        Ok(match Lu::deserialize(lecteur)? {
            Lu::Nom(modele) => {
                let requis = crate::donnees::donnees().flottes.equipements.iter();
                Vaisseau {
                    modele,
                    equipements: requis.filter(|e| e.requis).map(|e| e.id.clone()).collect(),
                    degats_pct: 0.0,
                }
            }
            Lu::Vaisseau {
                modele,
                equipements,
                degats_pct,
            } => Vaisseau {
                modele,
                equipements,
                degats_pct,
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
        }
    }

    /// Vrai si rien d'indispensable ne manque : il peut partir.
    pub fn complet(&self, d: &Donnees) -> bool {
        d.flottes
            .equipements
            .iter()
            .all(|e| !e.requis || self.equipements.contains(&e.id))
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
        self.vaisseaux
            .iter()
            .filter_map(|v| d.flottes.vaisseau(&v.modele))
            .map(|v| v.soute_kg)
            .sum()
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

    /// Vrai si tous ses véhicules peuvent partir.
    pub fn prete(&self, d: &Donnees) -> bool {
        self.vaisseaux.iter().all(|v| v.complet(d))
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
