//! Les flottes : des véhicules sortis du hangar, qui se déplacent sur la carte (D544).
//!
//! Un trajet est calculé une fois au départ ; la position à un instant donné s'en déduit. Les
//! règles des ordres (qui peut faire quoi, et quand) sont dans [`crate::actions`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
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
    /// La ruche de l'Essaim que la flotte attaque en arrivant (D606).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub attaque: Option<usize>,
    /// Le bastion que la flotte ravitaille en arrivant, et par quelle voie (D861).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub front: Option<MissionFront>,
    /// Les vers qui surgissent et chassent la flotte en route (D820). Si l'un l'attrape, elle s'arrête là.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vers: Vec<crate::vers::ChasseVer>,
    /// L'équipage qui travaille pendant ce trajet (D609).
    #[serde(default)]
    pub equipe: Vec<crate::equipage::Effort>,
    /// Le pilote s'épuise en route (D609) : [heure, distance parcourue] où la flotte reprend sa
    /// vitesse normale. Aucun : même vitesse tout du long.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub elan: Option<[f64; 2]>,
    /// D1431 : les changements d'allure suivants (des unités sans ration, puis épuisées), comme `elan`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<[f64; 2]>>", optional)]
    pub elans: Vec<[f64; 2]>,
    /// D1431 : la distance déjà comptée dans les rations et l'état de ses unités.
    #[serde(default)]
    pub marche_u: f64,
    /// Les dangers traversés (D615) : temps perdu, dégâts reçus à l'arrivée.
    #[serde(default)]
    pub dangers: Vec<crate::dangers::Traversee>,
    /// Le carburant brûlé pour aller plus vite (D671), payé au départ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub carburant: Option<Plein>,
    /// La marée a coupé la route (D695) : l'instant où la mer a changé. La flotte s'arrête alors à
    /// `barrage`, au bord de l'eau, ou là où la mer l'a prise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub maree: Option<i64>,
}

/// Le carburant d'un trajet (D671) : ce qui a été brûlé, et sur quelle distance (unités).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Plein {
    pub objet: String,
    pub kg: f64,
    pub distance_u: f64,
}

/// La vitesse d'une flotte (D671) : à 100 % d'état, la vitesse de ses équipements ; les dégâts et
/// la charge la font baisser jusqu'à un plancher ; le carburant, si le colon le veut, la pousse.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesVitesse {
    /// La vitesse la plus basse, en % de la normale (à 100 % de dégâts et soute pleine).
    pub plancher_pct: f64,
    /// Ce que coûte une soute pleine, en % de la vitesse.
    pub charge_pct: f64,
    /// D1438 : surchargée, la flotte garde au moins cette part de sa vitesse, en %.
    pub surcharge_plancher_pct: f64,
    #[serde(rename = "carburant")]
    pub carburants: Vec<CarburantFlotte>,
}

/// Un carburant que les flottes peuvent brûler (D671) : à partir d'un niveau de véhicule.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CarburantFlotte {
    pub objet: String,
    pub niveau_min: u32,
    /// La consommation, par véhicule qui roule ou vole, en kg par km.
    pub kg_km: f64,
}

impl Trajet {
    /// L'instant où la flotte s'arrête : son arrivée, ou plus tôt si la marée a coupé la route
    /// (D695) ou si un ver l'a attrapée (D820). Aucun quand un barrage de la prise en main la retient sans fin.
    pub fn fin(&self) -> Option<i64> {
        if let Some(c) = self.vers.iter().find(|c| c.prise) {
            return Some((c.fin().ceil() as i64).clamp(self.depart, self.arrivee));
        }
        match (self.barrage, self.maree) {
            (None, _) => Some(self.arrivee),
            (Some(b), Some(_)) => {
                Some((self.instant_a(b).ceil() as i64).clamp(self.depart, self.arrivee))
            }
            (Some(_), None) => None,
        }
    }

    /// Distance parcourue à cet instant.
    pub fn parcouru(&self, instant: f64) -> f64 {
        let total = trajets::longueur(&self.points);
        let (depart, arrivee) = (self.depart as f64, self.arrivee as f64);
        // D'un changement d'allure au suivant (D609, D1431).
        let mut avant = [depart, 0.0];
        let mut apres = [arrivee, total];
        for &e in self.elan.iter().chain(&self.elans) {
            if instant <= e[0] {
                apres = e;
                break;
            }
            avant = e;
        }
        let part = ((instant - avant[0]) / (apres[0] - avant[0]).max(1.0)).clamp(0.0, 1.0);
        let fait = avant[1] + (apres[1] - avant[1]) * part;
        fait.min(self.barrage.unwrap_or(f64::INFINITY))
    }

    /// L'heure où la flotte a parcouru `distance` unités de son chemin (D631).
    pub fn instant_a(&self, distance: f64) -> f64 {
        let (mut bas, mut haut) = (self.depart as f64, self.arrivee as f64);
        for _ in 0..48 {
            let milieu = (bas + haut) / 2.0;
            if self.parcouru(milieu) < distance {
                bas = milieu;
            } else {
                haut = milieu;
            }
        }
        haut
    }
}

/// Un véhicule : une carcasse, sa soute, et les équipements qu'on y a montés (D545). Chaque
/// équipement a son stockage, où l'on range ce qui le fait marcher (D546).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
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
    /// D969 : fin de la recharge de chaque emplacement amélioré (équipement, ou « soute »), en secondes.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(type = "Partial<Record<string, number>>")]
    pub recharges: BTreeMap<String, i64>,
    /// D1424 : ce que porte ce véhicule (kg ou unités) ; la soute de la flotte en est la somme (`portage.rs`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, f64>>", optional)]
    pub soute: BTreeMap<String, f64>,
    /// D1116 : les combats qu'une unité a survécus (son Expérience monte avec eux).
    #[serde(default, skip_serializing_if = "zero_u32")]
    #[ts(as = "Option<u32>", optional)]
    pub combats: u32,
    /// D1197 : le nom que le joueur lui a donné (sinon, celui de son modèle).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub nom: Option<String>,
    /// D1431 : la ration entamée d'une unité (`rations.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub repas: Option<crate::rations::Repas>,
    /// D1775 : l'heure où son Quai a fini de charger ou de décharger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number", optional)]
    pub quai: Option<i64>,
    /// D2061 : où il se tient quand une horde attaque la colonie (une voie, l'anneau, un bunker) ; aucun : sous le bouclier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub poste: Option<String>,
}

fn oui() -> bool {
    true
}

fn zero_u32(n: &u32) -> bool {
    *n == 0
}

/// D1114 : le châssis de l'escouade de Prédaciens (dix soldats, une unité au combat).
pub const ESCOUADE: &str = "predaciens";
/// D1114 : les Prédaciens d'une escouade.
pub const PREDACIENS_PAR_ESCOUADE: f64 = 10.0;
/// D1116 : les Bâtiments-Unités : l'Armement (ses armes) et l'Expérience (son objet d'Expérience).
pub const ARMEMENT: &str = "uni_armement";
pub const EXPERIENCE: &str = "uni_experience";
/// D1417 : le Sac (son sac à dos : ce qu'elle porte) et Sol ou Air (ses bottes ou son réacteur dorsal).
pub const SAC: &str = "uni_sac";
pub const DEPLACEMENT: &str = "uni_deplacement";
/// L'emplacement de la soute, pour les niveaux.
pub const SOUTE: &str = "soute";
/// D1329 (Preda, 20/12 : « le Sonar est un module qui se place dans l'Atelier ») : l'Atelier, Bâtiment-Véhicule des
/// modules. Avec un Sonar dedans, la flotte se sait prise en chasse (D692) et voit deux fois plus loin (D851) : le rôle
/// de l'ancien radar de bord. PROVISOIRE (Q-K323).
pub const RADAR: &str = "veh_atelier";
/// D1439 : le Quai d'un véhicule, indispensable.
pub const QUAI: &str = "veh_quai";
/// D1450 : la Cuve d'un véhicule, indispensable : son carburant (et l'eau contre les feux).
pub const CUVE: &str = "veh_cuve";
/// Le module qui le fait marcher : le Radar, le même objet qu'au Périmètre (D1475), de n'importe quelle génération.
pub const OBJET_RADAR: &str = "radar_perimetre_1";
pub const RACINE_RADAR: &str = "radar_perimetre_";

/// Ce que fournit le contenu des équipements d'un véhicule.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Apports {
    pub cpu: u32,
    pub mw: f64,
    pub puissance: f64,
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
            recharges: BTreeMap::new(),
            soute: BTreeMap::new(),
            combats: 0,
            nom: None,
            repas: None,
            quai: None,
            poste: None,
        }
    }

    /// D1775 : ce que son Quai passe par seconde, à son niveau (une unité charge à la main : comme au niveau 1).
    pub fn quai_kg_s(&self, d: &Donnees) -> f64 {
        let r = &d.flottes.regles;
        r.quai_kg_s * r.facteur_stockage(self.niveau(d, QUAI).max(1))
    }

    /// D1115 : un Châssis-Unit (une escouade), pas un véhicule.
    pub fn est_unite(&self, d: &Donnees) -> bool {
        d.flottes.vaisseau(&self.modele).is_some_and(|f| f.unite)
    }

    /// D1116 : son multiplicateur d'Expérience (l'objet de son Bâtiment-Unité Expérience) ; 1 sans.
    pub fn experience(&self, d: &Donnees) -> f64 {
        self.contenus
            .get(EXPERIENCE)
            .into_iter()
            .flatten()
            .find_map(|(o, &q)| (q > 0.0).then(|| crate::armes::experience(d, o)).flatten())
            .unwrap_or(1.0)
    }

    /// D1116 : une unité a survécu à un combat : son Expérience monte au niveau que ses combats lui donnent.
    pub fn aguerrir(&mut self, d: &Donnees) {
        self.combats += 1;
        if !self.equipements.iter().any(|e| e == EXPERIENCE) {
            return;
        }
        let Some(niveau) = d
            .flottes
            .unites
            .experiences
            .iter()
            .filter(|e| e.combats <= self.combats)
            .max_by_key(|e| e.combats)
        else {
            return;
        };
        let mut contenu = BTreeMap::new();
        contenu.insert(niveau.id.clone(), 1.0);
        self.contenus.insert(EXPERIENCE.to_string(), contenu);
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
        r.cout_depuis(self.niveau(d, id)).round() as i64
    }

    /// D969 : la recharge après l'amélioration au niveau suivant, en secondes réelles, sans le Chantier.
    pub fn recharge_amelioration_s(&self, d: &Donnees, id: &str) -> f64 {
        d.flottes
            .regles
            .recharge_vers(self.niveau(d, id).max(1) + 1)
    }

    /// Capacité du stockage d'un équipement à son niveau.
    pub fn stockage_kg(&self, d: &Donnees, equipement: &str) -> f64 {
        let Some(fiche) = d.flottes.equipement(equipement) else {
            return 0.0;
        };
        let niveau = self.niveau(d, equipement).max(1);
        fiche.stockage_kg * d.flottes.regles.facteur_stockage(niveau)
    }

    /// Capacité de sa soute à son niveau.
    pub fn soute_max_kg(&self, d: &Donnees) -> f64 {
        // D1417 : une unité porte ce que tient son sac à dos, au niveau de son Bâtiment-Unité Sac.
        let (base, niveau) = if self.est_unite(d) {
            let sac = d
                .flottes
                .unites
                .sacs
                .iter()
                .find(|s| self.a_dans(SAC, &s.id));
            (sac.map_or(0.0, |s| s.soute_kg), self.niveau(d, SAC).max(1))
        } else {
            let base = d.flottes.vaisseau(&self.modele).map_or(0.0, |v| v.soute_kg);
            (base, self.niveau(d, SOUTE).max(1))
        };
        base * d.flottes.regles.facteur_stockage(niveau)
    }

    /// Vrai si cet équipement contient cet objet.
    fn a_dans(&self, equipement: &str, objet: &str) -> bool {
        self.contenus
            .get(equipement)
            .and_then(|c| c.get(objet))
            .is_some_and(|q| *q >= 1.0 - 1e-9)
    }

    /// D1417 : ce qui fait marcher ou voler une unité : l'objet de son Bâtiment-Unité Sol ou Air.
    pub fn deplacement<'a>(&self, d: &'a Donnees) -> Option<&'a crate::armes::DeplacementUnite> {
        d.flottes
            .unites
            .deplacements
            .iter()
            .find(|p| self.a_dans(DEPLACEMENT, &p.id))
    }

    /// D1417 : une unité qui sort de la Caserne : ses Bâtiments-Unités vides, sauf l'Expérience (« Recrue »).
    pub fn recrue(d: &Donnees, modele: &str) -> Vaisseau {
        let mut v = Vaisseau::d_usine(d, modele);
        v.contenus.retain(|e, _| e == EXPERIENCE);
        v
    }

    /// Un véhicule complet, avec le contenu d'usine de ses équipements, et la propulsion d'usine de son type.
    pub fn d_usine(d: &Donnees, modele: &str) -> Vaisseau {
        let mut v = Vaisseau::carcasse(modele);
        let fiche = d.flottes.vaisseau(modele);
        // D1114 : une escouade à pied n'a pas de propulsion ; D1116 : elle a ses Bâtiments-Unités, rien d'autre.
        let unite = fiche.is_some_and(|f| f.unite);
        let usine = fiche.filter(|f| !f.unite).map(|f| f.usine);
        for e in d.flottes.equipements.iter().filter(|e| {
            if unite {
                e.unite
            } else {
                !e.unite && (e.requis || (e.propulsion.is_some() && e.propulsion == usine))
            }
        }) {
            v.equipements.push(e.id.clone());
            v.contenus.insert(e.id.clone(), e.origine.clone());
        }
        v
    }

    /// Vrai si aucun équipement indispensable ne manque, propulsion comprise (D840).
    pub fn complet(&self, d: &Donnees) -> bool {
        // D1116 : une unité n'a ni Poste, ni Générateur, ni MW, ni CPU ; D1417 : il lui faut de quoi marcher ou voler.
        if self.est_unite(d) {
            return self.domaine(d).is_some();
        }
        self.domaine(d).is_some()
            && !self.sans_moteur(d)
            && d.flottes
                .equipements
                .iter()
                .all(|e| !e.requis || self.equipements.contains(&e.id))
    }

    /// D2027 : son Propulseur ou son Moteur est vide : il lui faut son Moteur A8 ou M4 pour partir.
    pub fn sans_moteur(&self, d: &Donnees) -> bool {
        self.equipements
            .iter()
            .filter_map(|e| d.flottes.equipement(e))
            .filter(|e| e.propulsion.is_some() && !e.unite)
            .any(|e| {
                !self.contenus.get(&e.id).is_some_and(|c| {
                    c.iter()
                        .any(|(o, q)| e.accepte.contains(o) && *q >= 1.0 - 1e-9)
                })
            })
    }

    /// D840 : il roule ou il vole selon sa propulsion montée (Moteur : terre, Propulseur : air) ; aucune
    /// tant qu'il n'en a pas.
    pub fn domaine(&self, d: &Donnees) -> Option<Domaine> {
        // D1417 : une unité marche avec ses bottes (Preda-Sol), vole avec son réacteur dorsal (Preda-Air).
        if self.est_unite(d) {
            return self.deplacement(d).map(|p| p.domaine);
        }
        self.equipements
            .iter()
            .filter_map(|e| d.flottes.equipement(e))
            .find_map(|e| e.propulsion)
    }

    /// Vrai s'il vole (un Propulseur monté).
    pub fn vole(&self, d: &Donnees) -> bool {
        self.domaine(d) == Some(Domaine::Air)
    }

    /// D692, D840, D1329 : l'Atelier ne sert que s'il contient son Sonar.
    pub fn radar(&self) -> bool {
        self.equipements.iter().any(|e| e == RADAR)
            && self.contenus.get(RADAR).is_some_and(|c| {
                c.iter()
                    .any(|(o, q)| o.starts_with(RACINE_RADAR) && *q >= 1.0 - 1e-9)
            })
    }

    /// D1794 : ce que multiplie la vue du véhicule : son meilleur Radar ; 1 sans.
    pub fn radar_x(&self, d: &Donnees) -> f64 {
        if !self.radar() {
            return 1.0;
        }
        let dedans = &self.contenus[RADAR];
        d.production
            .perimetre
            .radars
            .iter()
            .filter(|r| dedans.get(&r.id).is_some_and(|q| *q >= 1.0 - 1e-9))
            .map(|r| r.vue_x)
            .fold(1.0, f64::max)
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

    /// Ce qu'il soulève : son Propulseur ou son Moteur, à son niveau (D2027, Preda, 29/12 : « la charge est définie par le
    /// Propulseur ou Moteur ainsi que les caractéristiques de base du châssis »), et ce que porte son châssis (D1114), au niveau
    /// de son Stockage (D2019).
    pub fn portance_kg(&self, d: &Donnees) -> f64 {
        let chassis = d.flottes.vaisseau(&self.modele).map_or(0.0, |f| {
            if f.unite {
                f.porte_kg
            } else {
                f.porte_kg
                    * d.flottes
                        .regles
                        .facteur_stockage(self.niveau(d, SOUTE).max(1))
            }
        });
        let propulsion: f64 = self
            .equipements
            .iter()
            .filter_map(|e| d.flottes.equipement(e))
            .filter(|e| e.portance_kg > 0.0)
            .map(|e| {
                e.portance_kg
                    * d.flottes
                        .regles
                        .facteur_stockage(self.niveau(d, &e.id).max(1))
            })
            .sum();
        propulsion + chassis
    }

    /// D2018 : la place des munitions dans son Poste de combat, au niveau de celui-ci (rien sans lui).
    pub fn munitions_max_kg(&self, d: &Donnees) -> f64 {
        self.equipements
            .iter()
            .filter_map(|e| d.flottes.equipement(e))
            .filter(|e| e.munitions_kg > 0.0)
            .map(|e| {
                e.munitions_kg
                    * d.flottes
                        .regles
                        .facteur_stockage(self.niveau(d, &e.id).max(1))
            })
            .sum()
    }

    /// Dit pourquoi le véhicule ne peut pas partir (rien : il peut).
    pub fn fonctionne(&self, d: &Donnees) -> Result<(), Refus> {
        if !self.complet(d) {
            return Err(Refus::VehiculeIncomplet);
        }
        // D1116 : une unité ne demande ni MW ni CPU.
        if self.est_unite(d) {
            return Ok(());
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

    /// D1450 : la contenance de sa Cuve : celle que prévoit son châssis, au niveau de sa Cuve. Sans Cuve, aucune (une unité
    /// n'en a pas).
    pub fn reservoir_max_kg(&self, d: &Donnees) -> f64 {
        let bord = d
            .flottes
            .vaisseau(&self.modele)
            .map_or(0.0, |f| f.reservoir_kg);
        if !self.equipements.iter().any(|e| e == CUVE) {
            return 0.0;
        }
        let niveau = self.niveau(d, CUVE).max(1);
        bord * d.flottes.regles.facteur_stockage(niveau)
    }

    /// D1792 (Preda, 27/12 : « il faut toujours prendre en compte les munitions et les tourelles ») : vrai s'il porte une
    /// tourelle (ou, pour une unité, une arme), ou des missiles à lancer. Un Poste de combat vide ne tire pas.
    pub fn arme(&self, d: &Donnees) -> bool {
        self.apports(d).puissance > 0.0 || !crate::missiles::arsenal(d, self).0.is_empty()
    }

    /// D1792 : vrai s'il est armé et que `stock` a de quoi charger au moins une de ses armes.
    pub fn charge_ses_armes(&self, d: &Donnees, stock: &BTreeMap<String, f64>) -> bool {
        !crate::missiles::arsenal(d, self).0.is_empty()
            || self
                .equipements
                .iter()
                .filter_map(|e| self.contenus.get(e))
                .flatten()
                .any(|(objet, q)| {
                    *q > 0.0
                        && d.flottes.apport(objet).is_some_and(|a| a.puissance > 0.0)
                        && crate::combat::munition_de(d, objet)
                            .is_none_or(|(m, _)| stock.get(&m).is_some_and(|s| *s > 1e-6))
                })
    }

    /// D975 : ce que les points d'attaque du châssis ajoutent à ses tourelles (D1792 : rien sans tourelle).
    pub fn attaque_de_bord(&self, d: &Donnees) -> f64 {
        if self.apports(d).puissance <= 0.0 {
            return 0.0;
        }
        d.flottes.vaisseau(&self.modele).map_or(0.0, |f| {
            f.attaque_points * d.flottes.combat.puissance_point_chassis
        })
    }

    /// D973 : vrai si son châssis accepte cet objet : une tourelle d'une famille qu'il porte, une plaque d'une armure
    /// qu'il accepte ; tout le reste, oui.
    pub fn porte(&self, d: &Donnees, objet: &str) -> bool {
        let Some(fiche) = d.flottes.vaisseau(&self.modele) else {
            return true;
        };
        if let Some(t) = crate::armes::lire(&d.flottes.tourelles, objet) {
            return fiche.tourelles.is_empty() || fiche.tourelles.contains(&t.famille.id);
        }
        // D1116 : une arme d'infanterie d'une famille qu'il porte.
        if let Some(a) = crate::armes::lire_arme(d, objet) {
            return fiche.tourelles.is_empty() || fiche.tourelles.contains(&a.famille.id);
        }
        if let Some(p) = d.flottes.plaques.iter().find(|p| p.id == objet) {
            return fiche.protections.contains(&p.armure);
        }
        true
    }

    /// D973 : l'armure du véhicule : celle de la plaque la plus lourde posée dans sa Structure, sinon celle de son type ;
    /// et les points de blindage de ses plaques.
    pub fn armure_et_plaques(&self, d: &Donnees) -> (crate::armes::Armure, f64) {
        let base = d
            .flottes
            .vaisseau(&self.modele)
            .map_or(crate::armes::Armure::Moyenne, |f| f.armure);
        let mut armure = None;
        let mut points = 0.0;
        for (objet, &q) in self
            .equipements
            .iter()
            .filter_map(|e| self.contenus.get(e))
            .flatten()
        {
            if let Some(p) = d.flottes.plaques.iter().find(|p| &p.id == objet) {
                points += p.points * q;
                if armure.is_none_or(|a| {
                    crate::armes::rang_armure(p.armure) > crate::armes::rang_armure(a)
                }) {
                    armure = Some(p.armure);
                }
            }
        }
        (armure.unwrap_or(base), points)
    }

    /// Range un objet dans le premier équipement monté qui l'accepte et a la place.
    pub fn ranger(&mut self, d: &Donnees, objet: &str) -> Result<(), Refus> {
        if !self.porte(d, objet) {
            return Err(Refus::ChassisIncompatible);
        }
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
            // D2019 : une baie de calcul ne pèse rien (D1197) : une seule par Navigation.
            let baie = |o: &str| o.starts_with("baie_");
            if baie(objet)
                && self
                    .contenus
                    .get(&id)
                    .is_some_and(|c| c.keys().any(|o| baie(o)))
            {
                continue;
            }
            // D1417 : une unité n'a qu'un sac, et des bottes ou un réacteur dorsal, quel que soit le niveau.
            let seul = id == SAC || id == DEPLACEMENT;
            if seul && self.contenu_kg(d, &id) > 0.0 {
                continue;
            }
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

    /// Le niveau du véhicule : la somme de ceux de ses équipements, soute comprise (D546).
    pub fn niveau_total(&self, d: &Donnees) -> u32 {
        self.equipements
            .iter()
            .map(|id| self.niveau(d, id))
            .sum::<u32>()
            + self.niveau(d, SOUTE).max(1)
    }

    /// D840 : la vitesse de son type, selon qu'il roule ou qu'il vole (0 sans propulsion).
    pub fn vitesse_kmh(&self, d: &Donnees) -> f64 {
        let Some(f) = d.flottes.vaisseau(&self.modele) else {
            return 0.0;
        };
        if f.unite {
            return self.deplacement(d).map_or(0.0, |p| p.vitesse_kmh);
        }
        match self.domaine(d) {
            Some(Domaine::Air) => f.vitesse_air_kmh,
            Some(Domaine::Terre) => f.vitesse_terre_kmh,
            None => 0.0,
        }
    }
}

/// Une flotte roule ou vole, jamais les deux (D123) : avec des appareils aériens, les véhicules
/// terrestres voyagent dans les transporteurs.
pub fn melange_possible(d: &Donnees, vaisseaux: &[Vaisseau]) -> bool {
    // D981 : une station est seule dans sa flotte.
    let station = vaisseaux.iter().any(|v| {
        d.flottes
            .vaisseau(&v.modele)
            .is_some_and(|f| f.station.is_some())
    });
    if station && vaisseaux.len() > 1 {
        return false;
    }
    let terrestres = vaisseaux.iter().filter(|v| !v.vole(d)).count();
    let places: usize = vaisseaux
        .iter()
        .filter(|v| v.vole(d))
        .filter_map(|v| d.flottes.vaisseau(&v.modele))
        .map(|f| f.transporte)
        .sum();
    terrestres == vaisseaux.len() || terrestres <= places
}

/// Ce qu'une flotte va faire au front en arrivant (D861).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MissionFront {
    pub bastion: usize,
    pub voie: crate::front::Voie,
    /// D862 : la flotte va nettoyer le bastion infecté (et non le ravitailler).
    #[serde(default)]
    pub nettoyer: bool,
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
    /// Un saut vers une autre planète, ou le retour (D598). Pendant le saut, la flotte n'est sur
    /// aucune carte de surface ; arrivée, elle est en escale dans la Métropole visée.
    #[serde(default)]
    pub saut: Option<Saut>,
    /// La dernière interception subie (D599) : gardée jusqu'au saut suivant, pour la montrer.
    #[serde(default)]
    pub interception: Option<Interception>,
    /// D1152 (Preda : « une option pour répartir l'inventaire entre chaque véhicule de la flotte, pour que chaque
    /// vaisseau aille au maximum de vitesse qu'il peut, pour ne pas ralentir la flotte qui va à la vitesse du plus lent ») :
    /// le chargement se répartit pour que le plus lent aille le plus vite possible ; sinon chacun en porte la même part.
    /// (Remplace le réglage D671 « brûler le carburant pour aller plus vite », mort depuis D976.) D1425 : enclenché de
    /// base ; il met aussi en commun les munitions et le carburant.
    #[serde(default = "oui")]
    pub repartir: bool,
    /// Partie couper la route d'un pillard (D688) : où et quand elle doit le rencontrer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub poursuite: Option<crate::interceptions::Poursuite>,
    /// Partie couvrir la base d'un autre colon de sa planète (D689) : arrivée, elle la défend.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub couverture: Option<crate::couvertures::Couverture>,
    /// D1420 : partie couper la route de cette horde de l'Essaim : elle l'attend sur son chemin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub horde: Option<i64>,
    /// D957 : partie couper la route d'un pilleur de train ; le combat, déjà joué, tombe à son heure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chasse: Option<crate::pillages::Chasse>,
    /// D959 : le colis qu'elle porte à la gare (D955 : « une flotte, visible et attaquable en route »).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub colis: Option<crate::fret::ColisAbord>,
    /// D981 : la station de la flotte est déployée (elle sert, mais ne bouge pas).
    #[serde(default)]
    pub deployee: bool,
    /// D1814 : arrêtée loin de la base, elle appelle un Logistic pour la réparer et la ravitailler.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub depannage: bool,
    /// D1862 : proposée pour escorter un train, ou partie avec lui.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub escorte: Option<crate::escortes::Escorte>,
    /// D1861 : elle est sortie depuis son dernier entretien : de retour à la base, le Logistic du contrat la remet en état.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub sortie: bool,
    /// D1461 : les prix de la station marchande (objet de sa soute → prix et monnaie).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub etal: BTreeMap<String, crate::stations::PrixEtal>,
    /// D1170 : ses Réparateurs travaillent au Chantier de cette structure d'État (elle ne bouge pas).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chantier: Option<String>,
    /// D1873, D1876 : elle extrait un filon ou répare pour l'État (elle ne bouge pas).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ouvrage: Option<crate::ouvrages::Ouvrage>,
    /// D1877 : le médicament qu'elle porte, et où il est attendu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub course: Option<crate::ouvrages::MedicamentABord>,
    /// D2074 : des survivants à bord : après cette heure, un transport de l'État est venu les chercher, sans prime.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub survivants_avant: Option<i64>,
    /// D1844 : pas de flotte ici : des missiles en vol occupent l'emplacement jusqu'à leur arrivée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tir: Option<crate::tirs::Tir>,
}

/// Une flotte interceptée par les bots d'une autre planète (D599) : sa soute est perdue, elle est
/// rapatriée à la base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Interception {
    /// La Métropole qu'elle visait.
    pub ville: String,
    #[ts(type = "number")]
    pub instant: i64,
    /// Ce qu'elle a perdu.
    pub perte: BTreeMap<String, f64>,
}

/// Un saut entre deux planètes (D598).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Saut {
    /// La Métropole visée sur l'autre planète (ou quittée, au retour).
    pub ville: String,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// Vrai : la flotte rentre chez elle.
    pub retour: bool,
    /// Vrai : elle apporte l'exotique d'une autre planète sans être toute en Furtif, et les
    /// habitants de la planète visée sont prévenus (D284).
    pub alerte: bool,
    /// Le risque d'être interceptée à l'approche (D599), fixé au départ.
    #[serde(default)]
    pub risque_pct: f64,
    /// Vrai une fois l'approche jouée (interceptée ou non).
    #[serde(default)]
    pub resolu: bool,
    /// Avant D852 : la zone des étrangers où elle se posait (0 à 2, D288). Depuis, elle se pose au hasard
    /// (`point_d_arrivee`) : toujours aucune.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub zone: Option<u8>,
    /// En escale, la flotte est partie raider une colonie de la planète (D685).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub raid: Option<crate::raids::RaidEnRoute>,
    /// D952 : en escale, la flotte est partie piller un train de la planète.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pillage: Option<crate::pillages::PillageTrain>,
    /// D992 : par l'Iris (D989) : arrivée droit à la Métropole, retour à l'Iris, ni alerte ni repérage.
    #[serde(default)]
    pub iris: bool,
}

/// Un nombre de 0 à 100, toujours le même pour un même saut : l'issue de l'approche ne se
/// rejoue pas en recommençant (D599).
pub fn tirage(depart: i64, ville: &str, rang: usize) -> f64 {
    let mut x = depart as u64 ^ ((rang as u64) << 48);
    for octet in ville.bytes() {
        x = (x ^ u64::from(octet)).wrapping_mul(0x0100_0000_01b3);
    }
    // splitmix64
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64 * 100.0
}

/// D852 : où se pose la flotte `flotte` partie à `depart` vers `ville` : un point tiré au hasard sur la terre
/// ferme de la planète de la ville (toujours le même pour ce départ). Aucun : ville inconnue.
pub fn point_d_arrivee(d: &Donnees, ville: &str, depart: i64, flotte: usize) -> Option<Point> {
    let planete = d.planete_de_ville(ville)?;
    let ici = crate::donnees::donnees_de(&planete.id);
    let terrain = ici.terrain(depart);
    let (l, h) = trajets::taille();
    let cle = format!("atterrissage-{ville}");
    (0..64)
        .find_map(|k| {
            let rang = flotte * 1000 + 2 * k;
            let p = [
                tirage(depart, &cle, rang) / 100.0 * l,
                tirage(depart, &cle, rang + 1) / 100.0 * h,
            ];
            trajets::praticable(p, terrain).then_some(p)
        })
        .or_else(|| ici.carte.villes.get(ville).copied())
}

/// D636, D1875 : ceux qui restent à bord jusqu'à une Métropole : ils ne se déchargent pas à la base.
pub fn passager(objet: &str) -> bool {
    matches!(objet, "survivant" | crate::ouvrages::FUGITIF)
}

/// Ce qu'une flotte ne perd jamais, même tombée à 0 % (D656) : les humains (personnel, survivants)
/// et l'équipage. PROVISOIRE : les objets de quête s'y ajouteront quand il y en aura.
pub fn imperdable(d: &Donnees, objet: &str) -> bool {
    objet == "humain"
        || passager(objet)
        || d.objet(objet).is_some_and(|f| f.categorie == "equipage")
}

impl Flotte {
    /// Vrai si l'un de ses véhicules porte un Sonar dans son Atelier (D692, D1329) : elle se sait prise en chasse.
    pub fn detecte(&self) -> bool {
        self.vaisseaux.iter().any(|v| v.radar())
    }

    /// Une flotte sans vaisseau, à la base.
    pub fn vide(base: Point) -> Flotte {
        Flotte {
            vaisseaux: Vec::new(),
            position: base,
            trajet: None,
            soute: BTreeMap::new(),
            mission: None,
            saut: None,
            interception: None,
            repartir: true,
            poursuite: None,
            couverture: None,
            horde: None,
            chasse: None,
            colis: None,
            deployee: false,
            depannage: false,
            escorte: None,
            sortie: false,
            etal: BTreeMap::new(),
            chantier: None,
            ouvrage: None,
            course: None,
            survivants_avant: None,
            tir: None,
        }
    }

    /// Un emplacement libre : ni véhicule, ni missiles en vol (D1844).
    pub fn libre(&self) -> bool {
        self.vaisseaux.is_empty() && self.tir.is_none()
    }

    /// Une flotte tombée à 0 % (combat, forces de l'ordre) : tous ses véhicules à 100 % de dégâts,
    /// la soute perdue sauf ce qui ne se perd jamais (D656), la mission perdue, et la flotte
    /// rapatriée à la base (D40).
    pub fn tomber(&mut self, d: &Donnees, base: Point) {
        for v in &mut self.vaisseaux {
            v.degats_pct = 100.0;
        }
        self.soute.retain(|objet, _| imperdable(d, objet));
        // D959 : le colis qu'elle portait est perdu.
        if let Some(c) = self.colis.as_mut() {
            c.perdu = true;
        }
        self.mission = None;
        self.ouvrage = None;
        self.escorte = None;
        self.trajet = None;
        self.poursuite = None;
        self.couverture = None;
        self.horde = None;
        self.position = base;
    }

    /// D2050 : ramenée d'office à la base avec sa soute, quoi qu'elle fasse. Des missiles en vol sont perdus ; le colis d'un
    /// autre aussi.
    pub fn rapatrier(&mut self, base: Point) {
        *self = Flotte {
            vaisseaux: std::mem::take(&mut self.vaisseaux),
            soute: std::mem::take(&mut self.soute),
            repartir: self.repartir,
            colis: self.colis.take().map(|mut c| {
                c.perdu = true;
                c
            }),
            etal: std::mem::take(&mut self.etal),
            ..Flotte::vide(base)
        };
    }

    /// Prise par la marée (D695) : une flotte au sol, arrêtée là où la mer (ou la crue d'un barrage, D1000) a
    /// recouvert la terre. Rend l'instant où la marée la libère : le prochain changement (D299) où sa case redevient
    /// praticable, dans la journée. Aucun si elle est au sec, ou si la marée n'y peut rien.
    pub fn prise_par_la_maree(
        &self,
        d: &Donnees,
        tutoriel: u8,
        ruptures: &[crate::marees::Rupture],
        instant: i64,
    ) -> Option<i64> {
        if tutoriel < TUTO_LIBRE
            || self.vaisseaux.is_empty()
            || self.saut.is_some()
            || self.survole(d)
            || self
                .trajet
                .as_ref()
                .is_some_and(|t| t.fin().is_none_or(|f| f > instant))
        {
            return None;
        }
        let ici = self.position_a(instant);
        if trajets::praticable(ici, d.terrain_rompu(instant, ruptures)) {
            return None;
        }
        let mut change = crate::marees::fin_maree(instant);
        for _ in 0..4 {
            if trajets::praticable(ici, d.terrain_rompu(change, ruptures)) {
                return Some(change);
            }
            change = crate::marees::fin_maree(change);
        }
        None
    }

    /// Vrai si la flotte est arrêtée à cet endroit.
    pub fn est_a(&self, d: &Donnees, lieu: Point) -> bool {
        self.trajet.is_none()
            && self.saut.is_none()
            && trajets::distance(self.position, lieu) <= d.flottes.regles.portee_u
    }

    /// D1748 : elle roule, vole ou saute en ce moment (son raid compris) ; en escale ou arrêtée, non.
    pub fn en_route(&self, instant: i64) -> bool {
        let trajet = self.trajet.as_ref().and_then(|t| t.fin());
        let saute = |s: &Saut| s.arrivee > instant || s.raid.is_some() || s.pillage.is_some();
        trajet.is_some_and(|fin| fin > instant) || self.saut.as_ref().is_some_and(saute)
    }

    /// La Métropole d'une autre planète où la flotte est en escale à cet instant (pas partie en raid, D685, ni piller
    /// un train, D952).
    pub fn escale(&self, instant: i64) -> Option<&str> {
        self.saut
            .as_ref()
            .filter(|s| {
                !s.retour && s.arrivee <= instant && s.raid.is_none() && s.pillage.is_none()
            })
            .map(|s| s.ville.as_str())
    }

    /// Vrai si tous ses vaisseaux volent, ou tiennent dans les soutes de ceux qui volent.
    /// Elle passe par les airs, en ligne droite (D637) : une flotte qui vole, ou dont tous les
    /// véhicules survolent la carte comme des drones.
    pub fn survole(&self, d: &Donnees) -> bool {
        let drones = !self.vaisseaux.is_empty()
            && self
                .vaisseaux
                .iter()
                .all(|v| d.flottes.vaisseau(&v.modele).is_some_and(|f| f.survol));
        drones || self.vole(d)
    }

    pub fn vole(&self, d: &Donnees) -> bool {
        let air = self.vaisseaux.iter().any(|v| v.vole(d));
        air && melange_possible(d, &self.vaisseaux)
    }

    /// L'exotique d'une autre planète que `planete` dans sa soute, en kg (D284).
    pub fn exotique_etranger_kg(&self, d: &Donnees, planete: &str) -> f64 {
        d.metropole
            .planetes
            .iter()
            .filter(|p| p.id != planete)
            .filter_map(|p| self.soute.get(&p.exotique))
            .sum()
    }

    /// Vrai si elle n'a que des Furtifs : pas d'alerte générale (D284).
    pub fn furtive(&self) -> bool {
        self.vaisseaux.iter().all(|v| v.modele == "furtif")
    }

    /// Vrai si son arrivée sur `planete` y déclenche l'alerte (D284).
    pub fn donne_l_alerte(&self, d: &Donnees, planete: &str) -> bool {
        !self.furtive() && self.exotique_etranger_kg(d, planete) > 1e-6
    }

    /// D1174 (Q-K84) : la part de la chance normale des Superviseurs de la repérer : toute en Furtif, très basse.
    pub fn facteur_reperage(&self, d: &Donnees) -> f64 {
        if self.furtive() {
            d.flottes.saut.furtif_reperage_pct.clamp(0.0, 100.0) / 100.0
        } else {
            1.0
        }
    }

    /// D1174 : repérée par les Superviseurs, elle donne l'alerte si elle porte de l'exotique d'ailleurs, même en Furtif.
    pub fn alerte_si_reperee(&self, d: &Donnees, planete: &str) -> bool {
        self.exotique_etranger_kg(d, planete) > 1e-6
    }

    /// Le risque (%) que les bots de `planete` l'interceptent à l'approche (D599).
    pub fn risque_interception(&self, d: &Donnees, planete: &str) -> f64 {
        if !self.donne_l_alerte(d, planete) {
            return 0.0;
        }
        self.risque_si_reperee(d, planete)
    }

    /// D1174 : le risque d'interception d'une flotte repérée qui donne l'alerte (un Furtif repéré compris).
    pub fn risque_si_reperee(&self, d: &Donnees, planete: &str) -> f64 {
        if !self.alerte_si_reperee(d, planete) {
            return 0.0;
        }
        let r = &d.flottes.saut;
        let tonnes = self.exotique_etranger_kg(d, planete) / 1000.0;
        let brut = (r.interception_base_pct + r.interception_par_tonne_pct * tonnes)
            .min(r.interception_max_pct);
        let puissance: f64 = self.vaisseaux.iter().map(|v| v.apports(d).puissance).sum();
        brut * r.puissance_moitie / (r.puissance_moitie + puissance.max(0.0))
    }

    /// Le carburant (kg) qu'un saut de cette durée lui fait brûler.
    pub fn carburant_saut_kg(&self, d: &Donnees, duree_s: i64) -> f64 {
        // D1151 : seuls ceux qui volent (les autres sont en soute) et pas les unités, comme sur la planète.
        let kg =
            self.moteurs(d).len() as f64 * d.flottes.saut.carburant_kg_h * duree_s as f64 / 3600.0;
        kg.ceil()
    }

    pub fn soute_max_kg(&self, d: &Donnees) -> f64 {
        self.vaisseaux.iter().map(|v| v.soute_max_kg(d)).sum()
    }

    /// D976 : les liquides de la soute (eau, carburant) : ils sont dans le Réservoir de la flotte.
    pub fn liquides_kg(&self, d: &Donnees) -> f64 {
        self.soute
            .iter()
            .filter(|(objet, _)| d.liquide(objet))
            .map(|(objet, quantite)| quantite * d.poids_kg(objet))
            .sum()
    }

    /// D976 : ce que porte la soute, sans les liquides (ceux-là vont au Réservoir) ni les munitions des Postes de combat
    /// (D2018).
    pub fn fret_kg(&self, d: &Donnees) -> f64 {
        self.soute_kg(d) - self.liquides_kg(d) - self.munitions_au_poste_kg(d)
    }

    /// D2018 : la place des munitions dans les Postes de combat de la flotte.
    pub fn munitions_max_kg(&self, d: &Donnees) -> f64 {
        self.vaisseaux.iter().map(|v| v.munitions_max_kg(d)).sum()
    }

    /// D2018 (Preda, 28/12 : « les munitions doivent être stockables et utilisées dans le Poste de combat, pas dans le
    /// stockage ») : les munitions rangées dans les Postes de combat ; le trop-plein voyage au Stockage.
    pub fn munitions_au_poste_kg(&self, d: &Donnees) -> f64 {
        if !self.repartir && self.rangee() {
            return self
                .vaisseaux
                .iter()
                .map(|v| v.munitions_au_poste_kg(d))
                .sum();
        }
        let tout: f64 = self
            .soute
            .iter()
            .filter(|(o, _)| crate::armes::est_munition(&d.flottes.tourelles, o))
            .map(|(o, q)| q * d.poids_kg(o))
            .sum();
        tout.min(self.munitions_max_kg(d))
    }

    /// D2018 : les mêmes, objet par objet : dans chaque Poste, chaque munition à proportion de ce que porte le véhicule.
    pub fn munitions_au_poste(&self, d: &Donnees) -> BTreeMap<String, f64> {
        let mut au_poste = BTreeMap::new();
        let mut compter = |soute: &BTreeMap<String, f64>, kg: f64| {
            let siennes =
                |(o, _): &(&String, &f64)| crate::armes::est_munition(&d.flottes.tourelles, o);
            let tout: f64 = soute
                .iter()
                .filter(siennes)
                .map(|(o, q)| q * d.poids_kg(o))
                .sum();
            for (o, q) in soute.iter().filter(siennes) {
                if kg > 1e-6 && tout > 1e-6 {
                    *au_poste.entry(o.clone()).or_insert(0.0) += q * (kg / tout).min(1.0);
                }
            }
        };
        if !self.repartir && self.rangee() {
            for v in &self.vaisseaux {
                compter(&v.soute, v.munitions_au_poste_kg(d));
            }
        } else {
            compter(&self.soute, self.munitions_au_poste_kg(d));
        }
        au_poste
    }

    /// D976 : la contenance du Réservoir : les réservoirs de bord des véhicules et leurs équipements Réservoir.
    pub fn reservoir_max_kg(&self, d: &Donnees) -> f64 {
        self.vaisseaux.iter().map(|v| v.reservoir_max_kg(d)).sum()
    }

    /// D1438 : ce que la soute porte au plus, surcharge comprise.
    pub fn soute_limite_kg(&self, d: &Donnees) -> f64 {
        self.soute_max_kg(d) * (1.0 + d.flottes.regles.surcharge_soute_pct / 100.0)
    }

    /// D1438 (Preda, 21/12 : « je dois pouvoir ramasser en soute même si je suis plein, cela passera mon stockage en
    /// surcharge et donc baissera mon état, et donc me fera déplacer moins vite ») : les points d'état que lui coûte sa
    /// surcharge, comme un bâtiment (10 par tranche de 10 % en trop, 100 au plus). Équilibrée, la somme compte ; sinon,
    /// son véhicule le plus surchargé.
    pub fn surcharge_pct(&self, d: &Donnees) -> f64 {
        let r = &d.batiments.regles;
        let malus = |kg: f64, max: f64| {
            if max <= 0.0 && kg > 1e-6 {
                return 100.0;
            }
            crate::energie::surcharge_pct(kg, max, r.surcharge_tranche, r.surcharge_malus_pct)
        };
        let pire = if self.repartir {
            malus(self.fret_kg(d), self.soute_max_kg(d))
        } else {
            self.frets_kg(d)
                .iter()
                .zip(&self.vaisseaux)
                .map(|(kg, v)| malus(*kg, v.soute_max_kg(d)))
                .fold(0.0, f64::max)
        };
        pire.min(100.0)
    }

    /// D976 : refuse si la soute (sans les liquides) dépasse sa surcharge permise (D1438), ou si le Réservoir déborde.
    pub fn debordee(&self, d: &Donnees) -> Result<(), Refus> {
        if self.fret_kg(d) > self.soute_limite_kg(d) + 1e-6 {
            return Err(Refus::SoutePleine);
        }
        if self.liquides_kg(d) > self.reservoir_max_kg(d) + 1e-6 {
            return Err(Refus::ReservoirPlein);
        }
        Ok(())
    }

    /// D976 : vrai s'il y a la place pour `kg` de cet objet (au Réservoir pour un liquide, en soute sinon).
    pub fn a_la_place(&self, d: &Donnees, objet: &str, kg: f64) -> bool {
        if d.liquide(objet) {
            self.liquides_kg(d) + kg <= self.reservoir_max_kg(d) + 1e-6
        } else {
            let poste = if crate::armes::est_munition(&d.flottes.tourelles, objet) {
                self.munitions_max_kg(d) - self.munitions_au_poste_kg(d)
            } else {
                0.0
            };
            self.fret_kg(d) + kg <= self.soute_max_kg(d) + poste + 1e-6
        }
    }

    pub fn soute_kg(&self, d: &Donnees) -> f64 {
        let objets: f64 = self
            .soute
            .iter()
            .map(|(objet, quantite)| quantite * d.poids_kg(objet))
            .sum();
        objets + self.a_part_kg(d)
    }

    /// Ce qu'elle porte hors de sa soute : la marchandise de sa mission, et (D959) le colis pour la gare.
    pub(crate) fn a_part_kg(&self, d: &Donnees) -> f64 {
        let mission = self.mission.as_ref().and_then(|id| d.mission(id));
        let colis = self.colis.as_ref().map_or(0.0, |c| c.poids_kg);
        mission.map_or(0.0, |m| m.poids_kg) + colis
    }

    /// Masse de la flotte, soute comprise.
    pub fn masse_kg(&self, d: &Donnees) -> f64 {
        self.vaisseaux.iter().map(|v| v.masse_kg(d)).sum::<f64>() + self.soute_kg(d)
    }

    /// Ce que la propulsion doit soulever (D853) : la masse sans les structures, qui portent leur propre
    /// poids. PROVISOIRE (Q-K102) : sans cela, un Stockeur ou un Ravitailleur (3 000 et 2 600 kg) ne partait
    /// jamais avec un seul Moteur M4 ou A8 (3 000 kg).
    pub fn charge_kg(&self, d: &Donnees) -> f64 {
        let structures: f64 = self.vaisseaux.iter().map(|v| d.poids_kg(&v.modele)).sum();
        self.masse_kg(d) - structures
    }

    /// Ce que ses turbines soulèvent (D546) ; D1114 : et ce que portent ses escouades à pied.
    pub fn portance_kg(&self, d: &Donnees) -> f64 {
        self.vaisseaux.iter().map(|v| v.portance_kg(d)).sum()
    }

    /// D1775 : l'heure où tous ses Quais ont fini (0 : rien n'est jamais passé).
    pub fn fin_du_quai(&self) -> i64 {
        self.vaisseaux
            .iter()
            .filter_map(|v| v.quai)
            .max()
            .unwrap_or(0)
    }

    /// D1775 : ce qui a changé dans chaque véhicule depuis `avant` passe par son Quai, à la suite de ce qui y passe déjà. Les
    /// liquides vont à la Cuve : ils ne comptent pas.
    pub fn passer_au_quai(&mut self, d: &Donnees, avant: &Flotte, maintenant: i64) {
        if self.vaisseaux.len() != avant.vaisseaux.len() {
            return;
        }
        for (v, a) in self.vaisseaux.iter_mut().zip(&avant.vaisseaux) {
            let objets: std::collections::BTreeSet<&String> =
                v.soute.keys().chain(a.soute.keys()).collect();
            let kg: f64 = objets
                .into_iter()
                .filter(|o| !d.liquide(o))
                .map(|o| {
                    let q = |v: &Vaisseau| v.soute.get(o).copied().unwrap_or(0.0);
                    (q(v) - q(a)).abs() * d.poids_kg(o)
                })
                .sum();
            if kg > 1e-6 {
                let duree = (kg / v.quai_kg_s(d).max(1e-6)).ceil() as i64;
                v.quai = Some(v.quai.unwrap_or(0).max(maintenant) + duree);
            }
        }
    }

    /// Dit pourquoi la flotte ne peut pas partir (rien : elle peut).
    pub fn depart_possible(&self, d: &Donnees) -> Result<(), Refus> {
        // D981 : une station déployée se replie d'abord.
        if self.deployee {
            return Err(Refus::StationDeployee);
        }
        // D1170 : au Chantier d'une structure d'État, elle le quitte d'abord.
        if self.chantier.is_some() || self.ouvrage.is_some() || self.en_escorte() {
            return Err(Refus::FlotteOccupee);
        }
        for v in &self.vaisseaux {
            v.fonctionne(d)?;
        }
        if self.charge_kg(d) > self.portance_kg(d) + 1e-6 {
            return Err(Refus::TropLourd);
        }
        Ok(())
    }

    /// D1115 (Preda, 16/12 : « les Châssis-Units meurent lorsque leur état tombe à 0 % ») : ses unités à 0 % meurent et
    /// la quittent, avec leur équipement. Rend combien sont mortes.
    pub fn enterrer(&mut self, d: &Donnees) -> usize {
        let mort = |v: &Vaisseau| {
            v.degats_pct >= 100.0 - 1e-9 && d.flottes.vaisseau(&v.modele).is_some_and(|f| f.unite)
        };
        if !self.vaisseaux.iter().any(mort) {
            return 0;
        }
        // D1424 : ce que chacune portait est perdu avec elle.
        self.ranger(d);
        let morts: Vec<Vaisseau> = self.vaisseaux.iter().filter(|v| mort(v)).cloned().collect();
        self.vaisseaux.retain(|v| !mort(v));
        for v in &morts {
            self.perdre_avec(d, &v.soute);
        }
        self.ranger(d);
        morts.len()
    }

    /// D2035 : un de ses véhicules ne marche plus (moteur, énergie ou pilote manquant) : loin de la base, elle se remorque.
    pub fn en_panne(&self, d: &Donnees) -> bool {
        matches!(
            self.depart_possible(d),
            Err(Refus::VehiculeIncomplet | Refus::EnergieInsuffisante | Refus::CpuInsuffisant)
        )
    }

    /// Vrai si tous ses véhicules peuvent partir.
    pub fn prete(&self, d: &Donnees) -> bool {
        self.depart_possible(d).is_ok()
    }

    /// Vitesse sur terrain normal (unités par seconde) : celle du plus lent. Ceux qui voyagent en
    /// soute ne ralentissent personne.
    pub(crate) fn vitesse_u_s(&self, d: &Donnees, tutoriel: u8) -> f64 {
        if tutoriel < TUTO_LIBRE {
            return d.flottes.regles.vitesse_tutoriel_u_s;
        }
        // D831 : des km/h de jeu, le temps du jeu va JEU_PAR_REEL fois plus vite.
        self.vitesse_route_kmh(d) * crate::calendrier::JEU_PAR_REEL
            / d.flottes.regles.km_par_u
            / 3600.0
    }

    /// La vitesse de route de la flotte (km/h de jeu) : celle du plus lent de ceux qui roulent ou volent. D671 : les
    /// dégâts et la charge ralentissent, jusqu'au plancher. D1424 : chacun porte ce qu'il a dans son stockage (les liquides
    /// sont au Réservoir, D976) ; ou, si le colon le demande (`repartir`, D1152), le tout est équilibré : d'abord dans les
    /// véhicules portés en soute, puis répartie pour que le plus lent aille le plus vite possible. D1438 : surchargée, elle
    /// perd en plus un pour cent de vitesse par point d'état que lui coûte sa surcharge, jusqu'à un plancher.
    pub fn vitesse_route_kmh(&self, d: &Donnees) -> f64 {
        let reste = 100.0 - self.surcharge_pct(d);
        self.vitesse_sans_surcharge_kmh(d)
            * (reste.max(d.flottes.vitesse.surcharge_plancher_pct) / 100.0)
    }

    fn vitesse_sans_surcharge_kmh(&self, d: &Donnees) -> f64 {
        let vole = |v: &&Vaisseau| v.vole(d);
        let aerienne = self.vaisseaux.iter().any(|v| vole(&v));
        let r = &d.flottes.vitesse;
        let plancher = r.plancher_pct / 100.0;
        let k = r.charge_pct / 100.0;
        let frets = self.frets_kg(d);
        // D1431 : une unité va selon ses rations, pas selon ses dégâts.
        let allures = crate::rations::allures(d, self);
        let (roulent, portent): (Vec<(&Vaisseau, f64)>, Vec<f64>) = self
            .vaisseaux
            .iter()
            .zip(allures)
            .zip(frets)
            .filter(|((v, _), _)| !aerienne || vole(v))
            .unzip();
        if roulent.is_empty() {
            return 0.0;
        }
        // Pour chacun : sa vitesse de type, son état et sa soute.
        let fiches: Vec<(f64, f64, f64)> = roulent
            .iter()
            .map(|&(v, allure)| {
                let etat = if v.est_unite(d) {
                    1.0
                } else {
                    1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0 * (1.0 - plancher)
                };
                (v.vitesse_kmh(d) * allure, etat, v.soute_max_kg(d))
            })
            .collect();
        let vitesse = |(base, etat, _): (f64, f64, f64), charge: f64| {
            base * (etat * (1.0 - charge.clamp(0.0, 1.0) * k)).max(plancher)
        };
        let fret = self.fret_kg(d).max(0.0);
        let max = self.soute_max_kg(d);
        if !self.repartir || k <= 0.0 {
            return fiches
                .iter()
                .zip(portent)
                .map(|(&f, kg)| {
                    let plein = if kg > 0.0 { 1.0 } else { 0.0 };
                    vitesse(f, if f.2 > 0.0 { kg / f.2 } else { plein })
                })
                .fold(f64::INFINITY, f64::min);
        }
        // Les véhicules portés en soute prennent d'abord ce qu'ils peuvent : ils ne ralentissent personne.
        let portes: f64 = max - fiches.iter().map(|f| f.2).sum::<f64>();
        let reste = (fret - portes.max(0.0)).max(0.0);
        // La charge que peut prendre un véhicule pour aller au moins à `cible` (None : il n'y arrive pas, même vide).
        let peut = |(base, etat, soute): (f64, f64, f64), cible: f64| -> Option<f64> {
            if cible <= base * plancher + 1e-12 {
                return Some(soute);
            }
            if cible > base * etat + 1e-12 {
                return None;
            }
            let c = ((1.0 - cible / (base * etat)) / k).clamp(0.0, 1.0);
            Some(c * soute)
        };
        let possible = |cible: f64| {
            fiches
                .iter()
                .map(|&f| peut(f, cible))
                .try_fold(0.0, |t, x| x.map(|x| t + x))
                .is_some_and(|t| t + 1e-9 >= reste)
        };
        // D1318 : surchargée (plus de fret que toutes les soutes), elle roule comme pleine, comme sans répartition ; elle
        // n'est jamais à l'arrêt (une vitesse nulle donnait un trajet « arrivé » en une seconde, sans bouger).
        let (mut bas, mut haut) = (
            fiches
                .iter()
                .map(|&(b, e, _)| b * (e * (1.0 - k)).max(plancher))
                .fold(f64::INFINITY, f64::min),
            fiches
                .iter()
                .map(|&(b, e, _)| b * e.max(plancher))
                .fold(f64::INFINITY, f64::min),
        );
        if possible(haut) {
            return haut;
        }
        for _ in 0..60 {
            let milieu = (bas + haut) / 2.0;
            if possible(milieu) {
                bas = milieu;
            } else {
                haut = milieu;
            }
        }
        bas
    }

    /// Ceux qui roulent ou volent (les autres voyagent en soute). D1151 : une unité (les Prédaciens) marche, sans
    /// carburant ; seuls les véhicules terrans en brûlent.
    pub fn moteurs(&self, d: &Donnees) -> Vec<&Vaisseau> {
        let vole = |v: &&Vaisseau| v.vole(d);
        let aerienne = self.vaisseaux.iter().any(|v| vole(&v));
        self.vaisseaux
            .iter()
            .filter(|v| !aerienne || vole(v))
            .filter(|v| !v.est_unite(d))
            .collect()
    }

    /// Le carburant que la flotte peut brûler (D671) : le plus puissant de sa soute que ses
    /// véhicules acceptent tous (selon leur niveau).
    pub fn carburant_utilisable<'a>(&self, d: &'a Donnees) -> Option<&'a CarburantFlotte> {
        let niveau = self.moteurs(d).iter().map(|v| v.niveau_total(d)).min()?;
        d.flottes
            .vitesse
            .carburants
            .iter()
            .filter(|c| c.niveau_min <= niveau && self.carburant_a_bord(d, &c.objet) > 1e-9)
            .min_by(|a, b| a.kg_km.total_cmp(&b.kg_km))
    }

    /// Part sur ce trajet (D671) : rend le carburant pas encore brûlé de l'ancien trajet, brûle
    /// celui du nouveau.
    pub fn partir(&mut self, trajet: Trajet, maintenant: i64) {
        self.arreter(maintenant);
        // D1814 : repartie, elle n'attend plus le Logistic. D1862 : ni un train à escorter.
        self.depannage = false;
        self.escorte = None;
        if let Some(p) = &trajet.carburant {
            if let Some(q) = self.soute.get_mut(&p.objet) {
                *q -= p.kg;
                if *q <= 1e-9 {
                    self.soute.remove(&p.objet);
                }
            }
        }
        self.trajet = Some(trajet);
    }

    /// S'arrête là où elle est ; le carburant pas encore brûlé revient dans la soute (D671).
    pub fn arreter(&mut self, maintenant: i64) {
        // Un nouvel ordre abandonne la poursuite d'un pillard (D688) ou la couverture d'un allié (D689).
        self.poursuite = None;
        self.couverture = None;
        self.horde = None;
        self.position = self.position_a(maintenant);
        if let Some(t) = self.trajet.take() {
            let fait = t.parcouru(maintenant as f64);
            if let Some(p) = t.carburant.filter(|p| p.distance_u > 0.0) {
                let fait = fait.min(p.distance_u);
                let reste = p.kg * (1.0 - fait / p.distance_u);
                if reste > 1e-9 {
                    *self.soute.entry(p.objet).or_insert(0.0) += reste;
                }
            }
        }
    }
}

/// D942 (Preda, Q-K127 : « recalculer les trajets en route quand un barrage cède ») : les barrages endommagés de la
/// planète ont changé depuis `anciennes` (ceux que voyaient les trajets lancés) ; chaque flotte au sol encore en route
/// repart, depuis le point atteint au changement (au plus tôt au dernier calcul de la base), sur le meilleur chemin de la
/// nouvelle carte vers le même but, avec la même mission. Sans chemin, la route est coupée comme par la marée (D695).
pub fn barrages_en_route(d: &Donnees, etat: &mut EtatBase, anciennes: &[crate::marees::Rupture]) {
    if etat.tutoriel < TUTO_LIBRE {
        return;
    }
    let ajoutees = etat.ruptures.iter().filter(|r| !anciennes.contains(r));
    let retirees = anciennes.iter().filter(|r| !etat.ruptures.contains(r));
    let Some(depuis) = ajoutees.chain(retirees).map(|r| r.debut).min() else {
        return;
    };
    let ruptures = etat.ruptures.clone();
    for n in 0..etat.flottes.len() {
        let f = &etat.flottes[n];
        let Some(t) = f.trajet.as_ref() else { continue };
        if f.saut.is_some() || f.survole(d) || f.en_escorte() {
            continue;
        }
        let quand = depuis.max(etat.calcule_le).max(t.depart);
        if t.fin().is_none_or(|fin| fin <= quand) {
            continue;
        }
        let Some(but) = t.points.last().map(|p| [p[0], p[1]]) else {
            continue;
        };
        if refaire(d, etat, n, but, quand).is_none() {
            if let Some(t) = etat.flottes[n].trajet.as_mut() {
                suivre_la_maree(d, &ruptures, t, |_, _, _| None);
            }
        }
    }
}

/// La flotte en route refait son chemin vers `but` à `quand`, avec la même mission. Rien si ce chemin n'existe pas : elle garde
/// alors le sien.
pub(crate) fn refaire(
    d: &Donnees,
    etat: &mut EtatBase,
    n: usize,
    but: Point,
    quand: i64,
) -> Option<()> {
    let mut nouveau = preparer_en_route(d, etat, n, but, quand)?;
    let f = &mut etat.flottes[n];
    let t = f.trajet.as_ref()?;
    (nouveau.attaque, nouveau.front) = (t.attaque, t.front);
    let (poursuite, couverture) = (f.poursuite.clone(), f.couverture.clone());
    f.partir(nouveau, quand);
    (f.poursuite, f.couverture) = (poursuite, couverture);
    Some(())
}

/// Le trajet que ferait cette flotte si elle partait maintenant. Aucun si l'endroit est
/// inaccessible par la terre.
/// D966 : pour l'écran « Se déplacer » d'une flotte au sol, les cases de la carte qu'elle peut atteindre maintenant
/// (sa saison, sa marée, ses barrages ; [`trajets::cases_atteignables`]) ; rien pour une flotte qui vole.
pub fn cases_atteignables(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
    maintenant: i64,
) -> Option<Vec<u8>> {
    let f = etat.flottes.get(flotte)?;
    if f.vaisseaux.is_empty() || f.survole(d) {
        return None;
    }
    let terrain = if etat.tutoriel >= TUTO_LIBRE {
        etat.terrain(d, maintenant)
    } else {
        crate::marees::Terrain::mi(d.rang_planete(), crate::saisons::saison(maintenant))
    };
    Some(trajets::cases_atteignables(
        f.position_a(maintenant),
        terrain,
    ))
}

pub fn preparer(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
    but: Point,
    maintenant: i64,
) -> Option<Trajet> {
    preparer_avec(d, etat, flotte, but, maintenant, true)
}

/// D1151 : le nouveau trajet d'une flotte déjà en route (un barrage cède, un équipier change) : le carburant pris pour
/// l'ancien et pas encore brûlé compte (avant, la flotte pouvait être jugée à sec avec un réservoir assez plein).
pub fn preparer_en_route(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
    but: Point,
    maintenant: i64,
) -> Option<Trajet> {
    let mut essai = etat.clone();
    essai.flottes.get_mut(flotte)?.arreter(maintenant);
    preparer(d, &essai, flotte, but, maintenant)
}

/// D1151, D2035 : le trajet, ou le refus qui dit la vraie raison. Tous les ordres de déplacement le disent de la même façon.
pub fn trajet_ou_refus(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
    but: Point,
    maintenant: i64,
) -> Result<Trajet, Refus> {
    match preparer(d, etat, flotte, but, maintenant) {
        Some(t) => Ok(t),
        None => Err(raison_du_refus(d, etat, flotte, but, maintenant)),
    }
}

/// D2035 (« ça m'écrit inaccessible par la terre alors qu'une de mes troupes est volante ») : pourquoi `preparer` ne donne pas
/// de trajet. « Aucun chemin par la terre » ne se dit que d'une flotte qui roule et que la carte arrête vraiment.
pub fn raison_du_refus(
    d: &Donnees,
    etat: &EtatBase,
    numero: usize,
    but: Point,
    maintenant: i64,
) -> Refus {
    let Some(flotte) = etat.flottes.get(numero).filter(|f| !f.vaisseaux.is_empty()) else {
        return Refus::EmplacementVide;
    };
    if let Err(refus) = flotte.depart_possible(d) {
        return refus;
    }
    if crate::fret::colis_retient(d, flotte, but) {
        return Refus::ColisABord;
    }
    if flotte
        .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
        .is_some()
    {
        return Refus::PriseParLaMaree;
    }
    if a_sec_pour(d, etat, numero, but, maintenant) {
        return Refus::ASec;
    }
    // Un de ses véhicules vole, mais ne peut pas porter tous les autres : elle roule.
    if !flotte.survole(d) && flotte.vaisseaux.iter().any(|v| v.vole(d)) {
        return Refus::TropAPorter;
    }
    Refus::LieuInaccessible
}

/// D1129 : vrai si la flotte pourrait faire ce trajet, mais n'a pas assez de carburant pour aller jusqu'au bout.
pub fn a_sec_pour(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
    but: Point,
    maintenant: i64,
) -> bool {
    preparer_avec(d, etat, flotte, but, maintenant, true).is_none()
        && preparer_avec(d, etat, flotte, but, maintenant, false).is_some()
}

/// D1877 : le trajet sans regarder le carburant à bord : le temps qu'un véhicule type mettrait.
pub(crate) fn preparer_sans_carburant(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
    but: Point,
    maintenant: i64,
) -> Option<Trajet> {
    preparer_avec(d, etat, flotte, but, maintenant, false)
}

/// D1462 (Preda, 21/12 : « savoir combien de carburant cela représente quand je fais un trajet, et si je vais en avoir assez
/// pour rentrer ou aller vers un point le plus proche pour me ravitailler ») : le carburant d'un trajet, de son retour à la
/// base, et du plus proche point où refaire le plein depuis la destination (la base, une Métropole, une raffinerie).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BilanCarburant {
    pub objet: String,
    /// Ce que la flotte peut brûler, avant de partir.
    pub bord_kg: f64,
    pub aller_kg: f64,
    /// De la destination à la base ; aucun chemin : rien.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub retour_kg: Option<f64>,
    /// Le point de ravitaillement le plus proche de la destination (`base`, une ville, une infrastructure).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub plein_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub plein_kg: Option<f64>,
}

/// Le bilan du carburant d'un trajet vers `but` ; rien pendant la prise en main, ou pour une flotte sans moteur.
pub fn bilan_carburant(
    d: &Donnees,
    etat: &EtatBase,
    numero: usize,
    but: Point,
    maintenant: i64,
) -> Option<BilanCarburant> {
    // En route, le carburant pas encore brûlé de son trajet lui revient si elle change de cap.
    let mut arretee = etat.clone();
    arretee.flottes.get_mut(numero)?.arreter(maintenant);
    let etat = &arretee;
    let flotte = etat.flottes.get(numero)?;
    let moteurs = flotte.moteurs(d).len();
    if etat.tutoriel < TUTO_LIBRE || moteurs == 0 {
        return None;
    }
    // À sec : le carburant ordinaire, celui qu'elle prendrait.
    let c = flotte.carburant_utilisable(d).or_else(|| {
        d.flottes
            .vitesse
            .carburants
            .iter()
            .find(|c| c.objet == "carburant")
    })?;
    let par_u = c.kg_km * d.flottes.regles.km_par_u * moteurs as f64;
    let bord_kg = flotte.carburant_a_bord(d, &c.objet);
    let brule = |etat: &EtatBase, vers: Point| {
        preparer_avec(d, etat, numero, vers, maintenant, false)
            .map(|t| trajets::longueur(&t.points) * par_u)
    };
    let aller_kg = brule(etat, but)?;
    let mut la_bas = etat.clone();
    let f = la_bas.flottes.get_mut(numero)?;
    f.trajet = None;
    f.position = but;
    let base = etat.position(d);
    let retour_kg = brule(&la_bas, base);
    // Les deux plus proches à vol d'oiseau, départagés par la route.
    let mut pleins: Vec<(String, Point)> = d
        .carte
        .villes
        .iter()
        .map(|(id, &p)| (id.clone(), p))
        .chain(
            d.capitale
                .mines
                .iter()
                .filter(|m| m.article.iter().any(|a| a.objet == c.objet))
                .filter_map(|m| Some((m.id.clone(), crate::infrastructures::point_mine(d, m)?))),
        )
        .collect();
    pleins.sort_by(|a, b| trajets::distance(a.1, but).total_cmp(&trajets::distance(b.1, but)));
    let plein = pleins
        .into_iter()
        .take(2)
        .filter_map(|(id, p)| Some((id, brule(&la_bas, p)?)))
        .chain(retour_kg.map(|kg| ("base".to_string(), kg)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    Some(BilanCarburant {
        objet: c.objet.clone(),
        bord_kg,
        aller_kg,
        retour_kg,
        plein_kg: plein.as_ref().map(|p| p.1),
        plein_id: plein.map(|p| p.0),
    })
}

/// Le trajet ; `carburant` : D1129, sans assez de carburant pour tout le trajet (hors prise en main), pas de trajet.
fn preparer_avec(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
    but: Point,
    maintenant: i64,
    carburant: bool,
) -> Option<Trajet> {
    let numero = flotte;
    let flotte = etat.flottes.get(flotte)?;
    if flotte.vaisseaux.is_empty() || !flotte.prete(d) || !but.iter().all(|c| c.is_finite()) {
        return None;
    }
    // D959 : avec un colis à bord, elle ne va qu'à sa gare.
    if crate::fret::colis_retient(d, flotte, but) {
        return None;
    }
    // D1775 : encore au Quai, elle part quand il a fini.
    let maintenant = maintenant.max(flotte.fin_du_quai());
    let libre = etat.tutoriel >= TUTO_LIBRE;
    // La horde et les dangers qu'on ne franchit pas se contournent (D615) ; pas de danger pendant la prise en main.
    let actifs = if libre {
        crate::dangers::actifs_sans(d, &etat.feux_eteints, maintenant)
    } else {
        Vec::new()
    };
    let air = flotte.survole(d);
    let mut obstacles = crate::dangers::obstacles(d, &actifs, air);
    obstacles.extend(etat.horde.map(|h| (h, d.flottes.regles.rayon_horde_u)));
    let depart = flotte.position_a(maintenant);
    // Prise par la marée (D695) : elle attend que la mer change, ou le remorquage.
    if !air
        && flotte
            .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
            .is_some()
    {
        return None;
    }
    let points = if air {
        // Par les airs, tout droit (D637) : l'eau, le relief, la saison et la marée ne gênent pas.
        trajets::voler(depart, but, &obstacles)
    } else {
        // La carte du départ : sa saison (D632), sa marée (D299) et ses barrages (D1000) ; pendant la prise en main,
        // la mer reste à l'équilibre et les barrages tiennent.
        let terrain = if libre {
            etat.terrain(d, maintenant)
        } else {
            crate::marees::Terrain::mi(d.rang_planete(), crate::saisons::saison(maintenant))
        };
        // D2032 : les groupes de l'Essaim repérés se contournent, aussi largement que le terrain le permet ; s'il n'y a pas
        // d'autre route, elle passe quand même.
        let detour = crate::maraudes::DETOURS.iter().find_map(|&part| {
            let groupes = crate::maraudes::obstacles(d, etat, (depart, but), maintenant, part);
            if !libre || groupes.is_empty() {
                return None;
            }
            let tous: Vec<_> = obstacles.iter().copied().chain(groupes).collect();
            trajets::chercher_autour(depart, but, &tous, terrain)
        });
        match detour {
            Some(points) => points,
            None => trajets::chercher_autour(depart, but, &obstacles, terrain)?,
        }
    };
    // L'équipage (D609) : avec un navigateur, toute la flotte roule plus vite tant qu'il tient.
    let equipe = crate::equipage::equipe_au_depart(d, etat, numero, maintenant);
    let minuter = |points: Chemin| {
        minuter(
            d,
            etat,
            flotte,
            &actifs,
            air,
            equipe.clone(),
            points,
            maintenant,
        )
    };
    let mut trajet = minuter(points);
    // D1129 : à sec, elle ne part pas ; le carburant doit couvrir tout le trajet.
    if carburant && libre && !flotte.moteurs(d).is_empty() {
        let longueur = trajets::longueur(&trajet.points);
        let couvert = trajet.carburant.as_ref().map_or(0.0, |p| p.distance_u);
        // Rester sur place ne demande rien.
        if longueur > 1e-6 && couvert < longueur - 1e-6 {
            return None;
        }
    }
    if !air && libre {
        // D299 : à chaque changement de marée (et de saison) en route, la suite se recalcule sur la nouvelle carte ;
        // si la mer a tout coupé, la flotte s'arrête (D695).
        suivre_la_maree(d, &etat.ruptures, &mut trajet, |trajet, instant, fait| {
            let ici = trajets::point_a(&trajet.points, fait);
            let suite = trajets::chercher_autour(ici, but, &obstacles, etat.terrain(d, instant))?;
            Some(minuter(raccorder(&trajet.points, fait, suite)))
        });
        // Les vers des sables (D820) : ce qui roule les fait surgir.
        let normale = flotte.vitesse_u_s(d, etat.tutoriel);
        crate::vers::chasser(
            d,
            &mut trajet,
            normale,
            crate::chantiers::vers_repousses(etat),
        );
    }
    Some(trajet)
}

/// Le trajet d'une flotte sur ce chemin, parti à `maintenant` : sa vitesse (équipage, carburant), les dangers
/// traversés, l'heure d'arrivée.
#[allow(clippy::too_many_arguments)]
fn minuter(
    d: &Donnees,
    etat: &EtatBase,
    flotte: &Flotte,
    actifs: &[crate::dangers::Danger],
    air: bool,
    mut equipe: Vec<crate::equipage::Effort>,
    points: Chemin,
    maintenant: i64,
) -> Trajet {
    let r = &d.flottes.equipage;
    let longueur = trajets::longueur(&points);
    let normale = flotte.vitesse_u_s(d, etat.tutoriel);
    let navigateur = equipe
        .iter()
        .find(|e| e.competence == crate::equipage::Competence::Navigation);
    // D976 : le carburant fait rouler la flotte ; il se brûle au km. Pas pendant la prise en main. D1129 : sans assez de
    // carburant, `preparer` ne donne pas de trajet (la vitesse ne change plus).
    let km_par_u = d.flottes.regles.km_par_u;
    let compte = etat.tutoriel >= TUTO_LIBRE;
    let carburant = flotte.carburant_utilisable(d).filter(|_| compte).map(|c| {
        let par_u = c.kg_km * km_par_u * flotte.moteurs(d).len() as f64;
        let stock = flotte.carburant_a_bord(d, &c.objet);
        (
            c,
            if par_u > 0.0 {
                stock / par_u
            } else {
                f64::INFINITY
            },
            par_u,
        )
    });
    // Les morceaux du trajet : le navigateur tient un temps, les rations des unités une distance (D1431).
    let tient = navigateur.map_or(0.0, |n| n.forme / r.fatigue_s(n.competence));
    let bonus_nav = 1.0 + r.vitesse_pct / 100.0;
    let (mut t, mut x) = (0.0_f64, 0.0_f64);
    let mut elans = Vec::new();
    for (fin, allure) in crate::rations::etapes(d, flotte, etat.tutoriel, longueur) {
        while x < fin - 1e-6 {
            let nav = navigateur.is_some() && t < tient - 1e-6;
            let v = allure * if nav { bonus_nav } else { 1.0 };
            let mut pas = (fin - x) / v;
            if nav {
                pas = pas.min(tient - t);
            }
            t += pas;
            x += v * pas;
            elans.push([maintenant as f64 + t, x]);
        }
    }
    // Le dernier morceau finit à l'arrivée.
    elans.pop();
    let elan = (!elans.is_empty()).then(|| elans.remove(0));
    let duree = t;
    let plein = carburant.map(|(c, portee, par_u)| {
        let distance_u = portee.min(longueur);
        Plein {
            objet: c.objet.clone(),
            kg: distance_u * par_u,
            distance_u,
        }
    });
    let traverses = crate::dangers::traverser(d, actifs, &points, normale, air);
    let retard: i64 = traverses.iter().map(|t| t.retard_s).sum();
    let arrivee = maintenant + (duree.ceil() as i64).max(1) + retard;
    for e in &mut equipe {
        // Une compétence qui ne s'use pas en route (la cartographie, D631) tient jusqu'à l'arrivée.
        let usure = r.fatigue_s(e.competence);
        e.fin = if usure > 0.0 {
            (maintenant + (e.forme / usure).ceil() as i64).min(arrivee)
        } else {
            arrivee
        };
    }
    Trajet {
        points,
        depart: maintenant,
        arrivee,
        barrage: None,
        attaque: None,
        front: None,
        vers: Vec::new(),
        equipe,
        elan,
        elans,
        marche_u: 0.0,
        dangers: traverses,
        carburant: plein.filter(|p| p.kg > 0.0),
        maree: None,
    }
}

/// Le chemin parcouru jusqu'à `fait` unités, puis `suite` (qui part du point atteint, ramené dans la carte) :
/// déroulée du même côté des bords que le chemin, ses coûts comptés depuis le départ.
pub(crate) fn raccorder(chemin: &Chemin, fait: f64, suite: Chemin) -> Chemin {
    let mut tout: Chemin = chemin.iter().copied().take_while(|p| p[2] < fait).collect();
    // Le point atteint, tel qu'il est sur le chemin (éventuellement au-delà d'un bord).
    let ici = match chemin.windows(2).find(|w| w[1][2] >= fait) {
        Some(w) => {
            let part = ((fait - w[0][2]) / (w[1][2] - w[0][2]).max(1e-9)).clamp(0.0, 1.0);
            [
                w[0][0] + (w[1][0] - w[0][0]) * part,
                w[0][1] + (w[1][1] - w[0][1]) * part,
            ]
        }
        None => chemin.last().map_or([0.0, 0.0], |p| [p[0], p[1]]),
    };
    let debut = suite.first().map_or(ici, |p| [p[0], p[1]]);
    let (dx, dy) = (ici[0] - debut[0], ici[1] - debut[1]);
    if tout.is_empty() {
        tout.push([ici[0], ici[1], 0.0]);
    }
    tout.extend(
        suite
            .into_iter()
            .map(|[x, y, c]| [x + dx, y + dy, c + fait])
            .skip_while(|p| {
                p[2] <= fait && (p[0] - ici[0]).abs() < 1e-9 && (p[1] - ici[1]).abs() < 1e-9
            }),
    );
    if tout.last().is_some_and(|p| p[2] < fait) {
        tout.push([ici[0], ici[1], fait]);
    }
    tout
}

/// Le plus de recalculs d'un même trajet (trois jours de marées) ; au-delà, la route garde son tracé et la
/// marée ne fait plus que la couper (D695).
const RECALCULS: usize = 12;

/// D299 : à chaque changement de la carte en route (marée, saison, barrage qui cède ou est réparé), la suite du
/// trajet se recalcule depuis le point atteint (`recalculer`, qui rend le trajet complet). Si la mer a recouvert
/// la flotte ou qu'aucun chemin ne passe plus et que la suite est sous l'eau, elle s'arrête (D695) : là où la
/// mer la prend si elle est déjà dans l'eau (elle y reste prise), sinon au bord de l'eau.
pub(crate) fn suivre_la_maree(
    d: &Donnees,
    ruptures: &[crate::marees::Rupture],
    trajet: &mut Trajet,
    recalculer: impl Fn(&Trajet, i64, f64) -> Option<Trajet>,
) {
    const PAS_U: f64 = 5.0;
    let prochain = |t: i64| {
        let maree = crate::marees::fin_maree(t);
        crate::marees::prochaine_rupture(ruptures, t).map_or(maree, |r| r.min(maree))
    };
    let mut change = prochain(trajet.depart);
    let mut recalculs = 0;
    while change < trajet.arrivee {
        let terrain = d.terrain_rompu(change, ruptures);
        let fait = trajet.parcouru(change as f64);
        let ici = trajets::point_a(&trajet.points, fait);
        if trajets::praticable(ici, terrain) && recalculs < RECALCULS {
            if let Some(mut nouveau) = recalculer(trajet, change, fait) {
                // Le nouveau chemin change un peu l'allure (les retards des dangers se répartissent sur tout le
                // trajet) : on raccorde là où la flotte se trouve vraiment au changement, selon le nouveau trajet.
                let total = trajets::longueur(&trajet.points);
                let mut raccord = fait;
                for _ in 0..4 {
                    let la = nouveau.parcouru(change as f64).min(total);
                    if (la - raccord).abs() < 0.5
                        || !trajets::praticable(trajets::point_a(&trajet.points, la), terrain)
                    {
                        break;
                    }
                    raccord = la;
                    match recalculer(trajet, change, la) {
                        Some(n) => nouveau = n,
                        None => break,
                    }
                }
                recalculs += 1;
                *trajet = nouveau;
                change = prochain(change);
                continue;
            }
        }
        // Pas d'autre chemin : la suite tient-elle encore ?
        let total = trajets::longueur(&trajet.points);
        let mut x = fait;
        let mut dernier_sec = fait;
        let mut coupe = None;
        while x <= total {
            if !trajets::praticable(trajets::point_a(&trajet.points, x), terrain) {
                coupe = Some(if trajets::praticable(ici, terrain) {
                    dernier_sec
                } else {
                    fait
                });
                break;
            }
            dernier_sec = x;
            x += PAS_U;
        }
        if let Some(b) = coupe {
            trajet.barrage = Some(b);
            trajet.maree = Some(change);
            return;
        }
        change = prochain(change);
    }
}

impl Flotte {
    /// D851 : le rayon où la flotte voit une flotte ennemie qui passe : celui de son meilleur vaisseau, plus grand
    /// avec un radar de bord qui marche.
    pub fn detection_u(&self, d: &Donnees) -> f64 {
        // D981 : une station ne voit loin que déployée.
        let rayon = self
            .vaisseaux
            .iter()
            .filter_map(|v| d.flottes.vaisseau(&v.modele))
            .filter(|f| f.station.is_none() || self.deployee)
            .map(|f| f.detection_u)
            .fold(0.0, f64::max);
        // D1794 : le meilleur Radar à bord multiplie cette vue.
        self.vaisseaux
            .iter()
            .map(|v| v.radar_x(d))
            .fold(1.0, f64::max)
            * rayon
    }

    /// Où est la flotte à cet instant.
    pub fn position_a(&self, instant: i64) -> Point {
        match &self.trajet {
            Some(t) => trajets::point_a(&t.points, t.parcouru(instant as f64)),
            None => self.position,
        }
    }
}

#[cfg(test)]
mod tests_bilan {
    use super::*;

    /// D1462 : le bilan dit l'aller, le retour et le plein le plus proche, même quand la flotte est à sec ; l'aller est
    /// celui que le départ brûle vraiment.
    #[test]
    fn le_bilan_du_carburant() {
        let d = crate::donnees::donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        let base = etat.position(d);
        let mut f = Flotte::vide(base);
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        f.soute.insert("carburant".into(), 1000.0);
        etat.flottes = vec![f];
        let but = d.carte.superviseurs[0];
        let t0 = 1_797_206_400;
        let b = bilan_carburant(d, &etat, 0, but, t0).unwrap();
        assert_eq!(b.bord_kg, 1000.0);
        let part = preparer(d, &etat, 0, but, t0).unwrap();
        assert!((part.carburant.unwrap().kg - b.aller_kg).abs() < 1e-6);
        let (retour, plein) = (b.retour_kg.unwrap(), b.plein_kg.unwrap());
        assert!(retour > 0.0 && plein <= retour + 1e-6);
        assert!(b.plein_id.is_some());
        etat.flottes[0].soute.clear();
        let sec = bilan_carburant(d, &etat, 0, but, t0).unwrap();
        assert_eq!(sec.bord_kg, 0.0);
        assert!((sec.aller_kg - b.aller_kg).abs() < 1e-6);
        etat.tutoriel = 0;
        assert!(bilan_carburant(d, &etat, 0, but, t0).is_none());
    }
}
