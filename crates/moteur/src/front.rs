//! Le front de l'Essaim (D848, D861, D862), d'après la maquette « Front de l'Essaim ». Des bastions de la Capitale au
//! bord du mucus, posés une fois pour toutes par l'outil de cartes (D294). La Capitale les fournit tant que la chaîne
//! de ravitaillement tient (elle-même et le Superviseur le plus proche en service). La couvée qu'ils tiennent est un
//! peu plus forte qu'eux : seul, un bastion perd lentement ; rempli par les colons, il prend le dessus et use la
//! couvée. Un sabotage qui coupe la chaîne, ou une attaque d'une autre planète, peut le faire tomber : il est alors
//! infecté, reste sur la carte, et resert une fois nettoyé, rebâti et la chaîne remise. Un bastion de repli n'entre en
//! service que lorsqu'un des actifs qu'il couvre s'apprête à tomber.
//!
//! Le serveur tient l'état des bastions pour toute la planète (comme les couvées, D682) : il l'avance, y verse les
//! livraisons des colons, paie leur prime et use les couvées. Le moteur ne fait que préparer les livraisons.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;

const EPSILON: f64 = 1e-6;
/// Le pas de calcul quand le serveur avance un bastion.
const PAS_S: i64 = 300;

/// Les règles du front (`donnees/front.toml`). PROVISOIRE (Q-K113, Q-K114).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesFront {
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    pub plaques: f64,
    pub munitions_kg_h: f64,
    pub carburant_kg_h: f64,
    /// D1121 : les plaques que la Capitale envoie au dépôt par heure (la chaîne tenant).
    pub plaques_capitale_h: f64,
    /// D1121 : les plaques posées pour un point d'état réparé.
    pub plaques_par_pct: f64,
    /// D1158 : la dotation initiale d'un bastion (une seule fois, au départ du serveur), en % de son dépôt.
    pub depart_pct: f64,
    /// D1158 : les tourelles de garnison que la Capitale lui envoie au plus par lot.
    pub tourelles_par_lot: f64,
    pub seuil_pct: f64,
    /// D1436 : le carburant (kg par véhicule qui roule ou vole) qu'une flotte garde pour rentrer quand elle livre.
    #[serde(default)]
    pub reserve_retour_kg: f64,
    /// D1121 (Preda, 16/12 : « 6 h à 9 h sans aucune attaque pour retrouver 100 % ») : la réparation la plus rapide,
    /// en points d'état par heure, tant qu'il a des plaques à poser.
    pub tenue_pct_h: f64,
    /// D1114 : les escouades de Prédaciens de la Caserne qui défendent le bastion au combat, sans Caserne connue (la
    /// Caserne en aligne une par dizaine de ses Prédaciens).
    pub escouades: f64,
    /// D1114 (Preda, 15/12 : « les munitions sont consommées à chaque combat ») : ce que tire chaque tourelle de sa
    /// garnison à chaque combat (kg). Il n'en consomme plus à l'heure.
    pub munitions_tourelle_kg: f64,
    pub chute_pct: f64,
    #[ts(type = "number")]
    pub nettoyage_civisme: i64,
    pub reconstruction_plaques: f64,
    pub etat_releve_pct: f64,
    pub prime_valeur_pct: f64,
    pub civisme_par_t: f64,
    pub civisme_par_100_plaques: f64,
    pub mission_pct: f64,
    pub acheminement_tx_par_t_ku: f64,
    /// D1134 puis D1173 : la part de l'acheminement que la Capitale paie (le colon paie le reste au dépôt).
    #[serde(default)]
    pub subvention_pct: f64,
    /// D1198 : sans geste de son gérant depuis tant d'heures, un bastion repasse en automatique.
    #[serde(default = "gestion_abandon_h")]
    pub gestion_abandon_h: f64,
    /// D1303 : les escouades de la Caserne d'une Métropole (`metropole`) et de la Capitale (`capitale`).
    #[serde(default)]
    pub escouades_villes: std::collections::BTreeMap<String, u32>,
    /// D1305 : ce que tiennent le Dépôt (objets) et la Cuve (liquides) d'une Métropole au niveau 0 de son Dépôt (kg).
    #[serde(default)]
    pub depot_ville_kg: f64,
    #[serde(default)]
    pub cuve_ville_kg: f64,
    /// D890 : la garnison d'un bastion (ce qu'on voit sur sa page) : l'Enceinte et ses tourelles, le
    /// Commandement et ses opérateurs, la Caserne et ses Prédaciens.
    pub garnison: GarnisonBastion,
    /// D1460 : les rations des garnisons.
    pub vivres: crate::vivres::ReglesVivres,
    /// D1167 : le Chantier de toute structure d'État (bastion, Superviseur, Métropole, Capitale, infrastructure).
    pub chantier: ReglesChantierEtat,
    /// D864 : les lots de la Capitale et des dépôts, de Superviseur en Superviseur.
    pub logistique: crate::logistique::ReglesLogistique,
    /// D847 : les Essaims de chaque planète, la prise des structures d'État et la seule mauvaise fin.
    pub essaims: crate::essaims::ReglesEssaims,
    /// D896 : les hordes de l'Essaim en marche, leurs cibles.
    pub hordes: crate::hordes::ReglesHordes,
    /// D1545 : les missions de l'Appeau (un nid réveillé pour soulager un bastion).
    pub appeau: crate::appeau::ReglesAppeau,
    /// D902 : les bâtiments d'une couvée (Couveuse et ses reines, Essaimoir, Frontière).
    pub couvee: crate::couvees::ReglesCouvee,
    /// D937 : les règles de chaque bastion, par rang, ses bâtiments au niveau de sa région (`batiments_etat`) ;
    /// vide : celles-ci pour tous.
    #[serde(skip)]
    #[ts(skip)]
    pub par_bastion: Vec<ReglesFront>,
}

impl ReglesFront {
    /// D937 : les règles du bastion de ce rang (ses bâtiments au niveau de sa région).
    pub fn bastion(&self, rang: usize) -> &ReglesFront {
        self.par_bastion.get(rang).unwrap_or(self)
    }

    /// D937 : le prix de l'acheminement (TX par tonne et par millier d'unités) d'un dépôt fait à ce Superviseur.
    pub fn acheminement_au(&self, superviseur: Option<usize>) -> f64 {
        // D1401 : plus de Douane : le même tarif à tous les Superviseurs.
        let _ = superviseur;
        self.acheminement_tx_par_t_ku
    }
}

/// D890 : la garnison d'un bastion : ses tourelles. D891 : les opérateurs du Commandement et les Prédaciens de la
/// Caserne sont l'effet de leurs chantiers (`batiments_etat.rs`). PROVISOIRE.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct GarnisonBastion {
    /// Les emplacements de tourelles de l'Enceinte.
    pub emplacements: u32,
    /// D891 : les emplacements gagnés à chaque niveau de l'Enceinte (chantier `bastion_enceinte`).
    pub emplacements_par_niveau: u32,
    /// Les tourelles posées, dans l'ordre des emplacements.
    pub tourelles: Vec<String>,
}

/// Ce que fait un bastion (D294) : il tient une couvée, garde une Métropole loin du grand nid, ou attend en repli.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum GenreBastion {
    Actif,
    Nid,
    Repli,
}

/// Un bastion de la carte (bloc « bastions » de `carte*.toml`, `outils/bastions.mjs`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheBastion {
    pub nom: String,
    pub point: Point,
    pub genre: GenreBastion,
    /// Les ruches de la carte que tient un bastion actif.
    #[serde(default)]
    pub ruches: Vec<usize>,
    /// Les bastions actifs (numéros à partir de 1) que couvre un repli.
    #[serde(default)]
    pub couvre: Vec<usize>,
}

fn zero(n: &i64) -> bool {
    *n == 0
}

fn nul(x: &f64) -> bool {
    *x <= EPSILON
}

fn gestion_abandon_h() -> f64 {
    48.0
}

fn zero_u32(n: &u32) -> bool {
    *n == 0
}

/// D1198 (Preda, 18/12 : « en tant que compte admin je dois pouvoir gérer les items dans les … bastions …, comme si
/// un joueur était en charge de ces bâtiments … avec un fonctionnement automatique si personne ne s'en charge ») : ce que
/// garde son Dépôt sans l'avoir installé (tourelles, robots ouvriers, escouades), et qui le gère.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GestionBastion {
    /// Les tourelles de garnison au Dépôt, pas posées dans l'Enceinte.
    #[serde(default, skip_serializing_if = "nul")]
    #[ts(as = "Option<f64>", optional)]
    pub reserve_tourelles: f64,
    /// Les robots ouvriers au Dépôt, pas au Chantier.
    #[serde(default, skip_serializing_if = "zero_u32")]
    #[ts(as = "Option<u32>", optional)]
    pub reserve_robots: u32,
    /// Les escouades de Prédaciens au Dépôt, pas à la Caserne (elles ne se battent pas).
    #[serde(default, skip_serializing_if = "nul")]
    #[ts(as = "Option<f64>", optional)]
    pub reserve_escouades: f64,
    /// D1431 : les blessures de ses escouades au dernier combat (elles guérissent sur place).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub blesses: Option<crate::rations::Blessures>,
    /// D1460 : ses rations (comptées en rations simples).
    #[serde(default, skip_serializing_if = "nul")]
    #[ts(as = "Option<f64>", optional)]
    pub vivres: f64,
    /// Qui le gère (un compte admin, ou « gouvernement ») ; personne : l'automatique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gerant: Option<String>,
    /// Son dernier geste.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub gere_le: Option<i64>,
}

impl GestionBastion {
    /// Rien au Dépôt et personne pour le gérer.
    pub fn vide(&self) -> bool {
        *self == GestionBastion::default()
    }
}

/// D1198 : un geste de gestion sur un bastion, le même pour un compte admin et pour les ordres du Gouvernement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "geste", rename_all = "snake_case")]
pub enum GesteBastion {
    /// Du Dépôt à l'Enceinte.
    PoserTourelles { nombre: u32 },
    /// De l'Enceinte au Dépôt.
    RetirerTourelles { nombre: u32 },
    /// Du Dépôt au Chantier.
    AffecterRobots { nombre: u32 },
    /// Du Chantier au Dépôt.
    RetirerRobots { nombre: u32 },
    /// Du Dépôt à la Caserne.
    AffecterEscouades { nombre: u32 },
    /// De la Caserne au Dépôt.
    RetirerEscouades { nombre: u32 },
    /// Le prendre en charge sans rien bouger.
    PrendreEnCharge,
    /// Le rendre à l'automatique : tout ce que garde le Dépôt s'installe.
    RendreAutomatique,
}

/// L'état d'un bastion, tenu par le serveur pour toute la planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatBastion {
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    pub plaques: f64,
    /// L'état des murs, de 0 à 100.
    pub etat_pct: f64,
    /// Jusqu'où le serveur l'a avancé.
    #[ts(type = "number")]
    pub maj_le: i64,
    /// Pris par l'Essaim : infecté (D862), il reste sur la carte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub tombe_le: Option<i64>,
    /// Nettoyé par une flotte depuis sa chute : il attend ses plaques et la chaîne de ravitaillement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub nettoye_le: Option<i64>,
    /// D1115 (« les Châssis-Units meurent lorsque leur état tombe à 0 % ») : les escouades de sa Caserne mortes au
    /// combat et pas encore reformées.
    #[serde(default, skip_serializing_if = "nul")]
    #[ts(as = "Option<f64>", optional)]
    pub escouades_perdues: f64,
    /// D1121 (Preda, 16/12, Q-K206 : « les escouades des bastions s'aguerrissent ») : les combats survécus de ses
    /// escouades, en moyenne sur toute sa garnison (une escouade reformée arrive Recrue, à 0).
    #[serde(default, skip_serializing_if = "nul")]
    #[ts(as = "Option<f64>", optional)]
    pub combats_escouades: f64,
    /// D1158 : les tourelles de garnison posées dans ses emplacements (un stock : livrées par la Capitale, perdues quand
    /// il tombe).
    #[serde(default)]
    pub tourelles: f64,
    /// La chaîne de ravitaillement est coupée (la Capitale ou son Superviseur hors service) : le serveur le dit.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub coupe: bool,
    /// D1167 : les robots ouvriers de son Chantier (donnés par l'État ; aucun dit : `robots_depart`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub robots: Option<u32>,
    /// D1169 : les Réparateurs de l'État au travail sur place (posé par le serveur à chaque passage, jamais gardé).
    #[serde(skip)]
    #[ts(skip)]
    pub renfort: Option<RenfortBastion>,
    /// D1198 : son Dépôt (ce qui n'est pas installé) et son gérant.
    #[serde(default, skip_serializing_if = "GestionBastion::vide")]
    #[ts(as = "Option<GestionBastion>", optional)]
    pub gestion: GestionBastion,
    /// D1322 (lot L3) : infecté, la horde qui l'a pris y reste en garnison (genre, nombre) ; c'est elle que les colons
    /// nettoient. Vide : une horde de la couvée la plus forte qu'il tenait (comme avant).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub garnison: Vec<(String, usize)>,
}

/// D1169 : une flotte de Réparateurs de l'État au travail sur un bastion : ses robots, les plaques de sa soute.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RenfortBastion {
    pub robots: u32,
    pub plaques: f64,
}

/// D1167 (Preda, 17/12) : le Chantier des structures d'État (`front.toml [chantier]`). PROVISOIRE (Q-K261).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesChantierEtat {
    /// Seule, sans robot ni plaque, une structure revient à 100 % en tant d'heures.
    pub seule_h: f64,
    /// Ce que répare chaque robot de son Chantier, en points par heure (en posant des plaques).
    pub robot_pct_h: f64,
    /// Les robots de chaque structure en attendant le Constructeur de la Capitale (D1168).
    pub robots_depart: u32,
}

impl ReglesChantierEtat {
    /// Sa réparation seule, en points par heure.
    pub fn seule_pct_h(&self) -> f64 {
        if self.seule_h > 0.0 {
            100.0 / self.seule_h
        } else {
            0.0
        }
    }
}

impl EtatBastion {
    /// Un bastion au départ du serveur : sa dotation initiale (D1158), une seule fois, avec toute sa garnison.
    pub fn neuf(r: &ReglesFront, instant: i64) -> Self {
        let part = r.depart_pct / 100.0;
        EtatBastion {
            munitions_kg: r.munitions_kg * part,
            carburant_kg: r.carburant_kg * part,
            plaques: r.plaques * part,
            etat_pct: 100.0,
            maj_le: instant,
            tombe_le: None,
            nettoye_le: None,
            coupe: false,
            escouades_perdues: 0.0,
            combats_escouades: 0.0,
            tourelles: f64::from(r.garnison.emplacements),
            robots: None,
            renfort: None,
            gestion: GestionBastion::default(),
            garnison: Vec::new(),
        }
    }

    /// D1198 : géré à la main (un gérant qui a agi depuis moins de `gestion_abandon_h`) ; sinon, l'automatique.
    pub fn manuel(&self, r: &ReglesFront, instant: i64) -> bool {
        let abandon = (r.gestion_abandon_h * 3600.0) as i64;
        self.gestion.gerant.is_some() && self.gestion.gere_le.is_some_and(|t| instant - t < abandon)
    }

    /// D1198 : ses escouades à la Caserne. D1444 : tombé, aucune : elles sont mortes avec lui ; la Capitale en renvoie une
    /// fois rebâti (D1159).
    pub fn escouades_presentes(&self, r: &ReglesFront) -> f64 {
        if self.tombe_le.is_some() {
            return 0.0;
        }
        (r.escouades - self.escouades_perdues).max(0.0)
    }

    /// D1198 : les tourelles que la Capitale doit encore lui envoyer (ses emplacements libres moins celles du Dépôt).
    pub fn tourelles_manquantes(&self, r: &ReglesFront) -> f64 {
        (self.place_tourelles(r) - self.gestion.reserve_tourelles).max(0.0)
    }

    /// D1198 : des tourelles, escouades et robots arrivés par un lot de la Capitale : ils s'installent (Enceinte,
    /// Caserne, Chantier). D1406 : même quand un gérant le tient ; son Dépôt ne garde que ce qu'il y range lui-même.
    pub fn recevoir_unites(
        &mut self,
        r: &ReglesFront,
        unites: (f64, f64, f64),
        robots_max: u32,
        _instant: i64,
    ) {
        let (tourelles, escouades, robots) = unites;
        self.poser_tourelles(r, tourelles);
        self.recevoir_escouades(r, escouades);
        self.ajouter_robots(r, robots, robots_max);
    }

    /// D1198 : en automatique, ce que garde le Dépôt s'installe.
    pub fn installer_reserves(&mut self, r: &ReglesFront, robots_max: u32, instant: i64) {
        if self.manuel(r, instant) || self.tombe_le.is_some() {
            return;
        }
        // D1460 : ses rations et ses blessés restent ; seules les réserves s'installent et le gérant s'en va.
        let g = self.gestion.clone();
        self.gestion.gerant = None;
        self.gestion.gere_le = None;
        let posees = self.poser_tourelles(r, g.reserve_tourelles);
        self.gestion.reserve_tourelles = g.reserve_tourelles - posees;
        let presentes = self.escouades_presentes(r);
        let entrent = g.reserve_escouades.min(self.escouades_perdues).max(0.0);
        if entrent > EPSILON {
            let total = presentes + entrent;
            if total > EPSILON {
                self.combats_escouades *= presentes / total;
            }
            self.escouades_perdues -= entrent;
        }
        self.gestion.reserve_escouades = g.reserve_escouades - entrent;
        let avant = self.robots(r);
        let apres = (avant + g.reserve_robots).min(robots_max.max(avant));
        if apres != avant {
            self.robots = Some(apres);
        }
        self.gestion.reserve_robots = g.reserve_robots - (apres - avant);
    }

    /// D1198 : un geste de son gérant (un compte admin, ou « gouvernement »). Tout geste le prend en charge, sauf
    /// `RendreAutomatique`.
    pub fn gerer(
        &mut self,
        r: &ReglesFront,
        geste: &GesteBastion,
        gerant: &str,
        robots_max: u32,
        instant: i64,
    ) -> Result<(), Refus> {
        if self.tombe_le.is_some() {
            return Err(Refus::DemandeInvalide);
        }
        let assez = |dispo: f64, n: u32| {
            if n == 0 || f64::from(n) > dispo + EPSILON {
                Err(Refus::QuantiteInvalide)
            } else {
                Ok(f64::from(n))
            }
        };
        match geste {
            GesteBastion::PoserTourelles { nombre } => {
                let n = assez(
                    self.gestion.reserve_tourelles.min(self.place_tourelles(r)),
                    *nombre,
                )?;
                self.tourelles += n;
                self.gestion.reserve_tourelles -= n;
            }
            GesteBastion::RetirerTourelles { nombre } => {
                let n = assez(self.tourelles, *nombre)?;
                self.tourelles -= n;
                self.gestion.reserve_tourelles += n;
            }
            GesteBastion::AffecterRobots { nombre } => {
                assez(f64::from(self.gestion.reserve_robots), *nombre)?;
                self.robots = Some(self.robots(r) + nombre);
                self.gestion.reserve_robots -= nombre;
            }
            GesteBastion::RetirerRobots { nombre } => {
                assez(f64::from(self.robots(r)), *nombre)?;
                self.robots = Some(self.robots(r) - nombre);
                self.gestion.reserve_robots += nombre;
            }
            GesteBastion::AffecterEscouades { nombre } => {
                let n = assez(self.gestion.reserve_escouades, *nombre)?;
                self.gestion.reserve_escouades -= n;
                self.escouades_perdues = (self.escouades_perdues - n).max(0.0);
            }
            GesteBastion::RetirerEscouades { nombre } => {
                let n = assez(self.escouades_presentes(r), *nombre)?;
                self.escouades_perdues += n;
                self.gestion.reserve_escouades += n;
            }
            GesteBastion::PrendreEnCharge => {}
            GesteBastion::RendreAutomatique => {
                self.gestion.gerant = None;
                self.gestion.gere_le = None;
                self.installer_reserves(r, robots_max, instant);
                return Ok(());
            }
        }
        self.gestion.gerant = Some(gerant.to_string());
        self.gestion.gere_le = Some(instant);
        Ok(())
    }

    /// D1167 : les robots ouvriers de son Chantier.
    pub fn robots(&self, r: &ReglesFront) -> u32 {
        self.robots.unwrap_or(r.chantier.robots_depart)
    }

    /// D1168 : des robots ouvriers arrivés par un lot de la Capitale (au plus `max`).
    pub fn ajouter_robots(&mut self, r: &ReglesFront, robots: f64, max: u32) {
        let n = robots.floor().max(0.0) as u32;
        if n > 0 && self.tombe_le.is_none() {
            self.robots = Some((self.robots(r) + n).min(max));
        }
    }

    /// D1158 : les emplacements de tourelles libres (aucun s'il est tombé).
    pub fn place_tourelles(&self, r: &ReglesFront) -> f64 {
        if self.tombe_le.is_some() {
            return 0.0;
        }
        (f64::from(r.garnison.emplacements) - self.tourelles).max(0.0)
    }

    /// D1159 : les escouades qui lui manquent (aucune s'il est tombé). D1198 : celles du Dépôt ne manquent pas.
    pub fn escouades_manquantes(&self) -> f64 {
        if self.tombe_le.is_some() {
            return 0.0;
        }
        (self.escouades_perdues - self.gestion.reserve_escouades).max(0.0)
    }

    /// D1159 : des escouades arrivées de la Capitale rejoignent son casernement ; rend celles qui y entrent (les autres
    /// repartent, perdues pour lui). Elles arrivent Recrues : son aguerrissement moyen baisse d'autant.
    pub fn recevoir_escouades(&mut self, r: &ReglesFront, nombre: f64) -> f64 {
        let entrent = nombre.min(self.escouades_perdues.max(0.0)).max(0.0);
        let entrent = if self.tombe_le.is_some() {
            0.0
        } else {
            entrent
        };
        if entrent > EPSILON {
            let presentes = (r.escouades - self.escouades_perdues).max(0.0);
            let total = presentes + entrent;
            if total > EPSILON {
                self.combats_escouades *= presentes / total;
            }
            self.escouades_perdues -= entrent;
        }
        entrent
    }

    /// D1158 : pose des tourelles livrées dans ses emplacements libres ; rend celles qui sont posées (le reste est perdu).
    pub fn poser_tourelles(&mut self, r: &ReglesFront, nombre: f64) -> f64 {
        let posees = nombre.min(self.place_tourelles(r)).max(0.0);
        self.tourelles += posees;
        posees
    }

    /// Le ravitaillement, en % : la moyenne des munitions et du carburant.
    pub fn ravitaillement_pct(&self, r: &ReglesFront) -> f64 {
        50.0 * (self.munitions_kg / r.munitions_kg.max(EPSILON)
            + self.carburant_kg / r.carburant_kg.max(EPSILON))
    }

    /// À sec : plus de munitions ou plus de carburant.
    pub fn a_sec(&self) -> bool {
        self.munitions_kg <= EPSILON || self.carburant_kg <= EPSILON
    }

    /// Tombé et pas encore nettoyé (D862).
    pub fn infecte(&self) -> bool {
        self.tombe_le.is_some() && self.nettoye_le.is_none()
    }

    /// La place libre du dépôt : munitions, carburant, plaques. Infecté, il n'accepte rien ; nettoyé, que des plaques,
    /// jusqu'à de quoi le rebâtir.
    pub fn place(&self, r: &ReglesFront) -> (f64, f64, f64) {
        if self.tombe_le.is_some() {
            let plaques = if self.nettoye_le.is_some() {
                (r.reconstruction_plaques - self.plaques).max(0.0)
            } else {
                0.0
            };
            return (0.0, 0.0, plaques);
        }
        (
            (r.munitions_kg - self.munitions_kg).max(0.0),
            (r.carburant_kg - self.carburant_kg).max(0.0),
            (r.plaques - self.plaques).max(0.0),
        )
    }

    /// L'Essaim le prend : infecté, son dépôt perdu.
    pub fn tomber(&mut self, instant: i64) {
        self.etat_pct = 0.0;
        self.tombe_le = Some(instant);
        self.nettoye_le = None;
        self.munitions_kg = 0.0;
        self.carburant_kg = 0.0;
        self.plaques = 0.0;
        self.tourelles = 0.0;
        // D1198 : son Dépôt avec ; son gérant le reste.
        self.gestion.reserve_tourelles = 0.0;
        self.gestion.reserve_robots = 0;
        self.gestion.reserve_escouades = 0.0;
    }
}

/// Ravitaillé au-dessus de `seuil_pct` : il tient (il se répare). D1121 : plus de renfort tout ou rien des colons ;
/// leurs plaques comptent une à une (`plaques_par_pct`).
fn tient(r: &ReglesFront, b: &EtatBastion) -> bool {
    !b.a_sec() && b.ravitaillement_pct(r) + EPSILON >= r.seuil_pct
}

/// Ce qu'il puise dans son dépôt par heure (munitions, carburant). D1114 : plus de munitions à l'heure, sa garnison les
/// tire à chaque combat (`tirer`). D1158 : tout son carburant vient de son dépôt, que les trains remplissent.
fn puise_h(r: &ReglesFront, _b: &EtatBastion) -> (f64, f64) {
    (0.0, r.carburant_kg_h)
}

/// D1114 (Preda, 15/12 : « les munitions sont consommées à chaque combat ; après un combat, la Capitale ravitaille »)
/// : au combat, les tourelles de sa garnison qui ont de quoi tirer (`munitions_tourelle_kg` chacune, et du carburant)
/// tirent ; il les prend dans son dépôt. Rend les tourelles qui tirent. D1158 : seulement celles qui sont posées.
pub fn tirer(r: &ReglesFront, b: &mut EtatBastion, tourelles: &[String]) -> Vec<String> {
    if b.carburant_kg <= EPSILON || b.tombe_le.is_some() {
        return Vec::new();
    }
    let n = if r.munitions_tourelle_kg <= EPSILON {
        tourelles.len()
    } else {
        ((b.munitions_kg + EPSILON) / r.munitions_tourelle_kg).floor() as usize
    }
    .min(tourelles.len())
    .min((b.tourelles + EPSILON).floor().max(0.0) as usize);
    b.munitions_kg = (b.munitions_kg - n as f64 * r.munitions_tourelle_kg).max(0.0);
    tourelles[..n].to_vec()
}

/// Dans combien de secondes le bastion sera à sec, s'il ne reçoit rien (None : jamais, ou déjà).
pub fn a_sec_dans_s(r: &ReglesFront, b: &EtatBastion) -> Option<i64> {
    if b.tombe_le.is_some() || b.a_sec() {
        return None;
    }
    let (m, c) = puise_h(r, b);
    let heures = [(b.munitions_kg, m), (b.carburant_kg, c)]
        .into_iter()
        .filter(|(_, h)| *h > EPSILON)
        .map(|(stock, h)| stock / h)
        .fold(f64::INFINITY, f64::min);
    heures.is_finite().then(|| (heures * 3600.0).round() as i64)
}

/// Le bastion `rang` (à partir de 0) est-il en service ? Un actif ou un bastion du grand nid s'il est proche du grand
/// nid (D896 : les autres attendent en réserve) ; un repli seulement quand l'un des actifs qu'il couvre s'apprête à
/// tomber (sous `chute_pct`) ou est tombé (D862).
pub fn en_service(d: &Donnees, bastions: &BTreeMap<usize, EtatBastion>, rang: usize) -> bool {
    let Some(fiche) = d.carte.bastions.get(rang) else {
        return false;
    };
    match fiche.genre {
        GenreBastion::Actif | GenreBastion::Nid => crate::hordes::proche_du_nid(d, rang),
        GenreBastion::Repli => fiche.couvre.iter().any(|&n| {
            n >= 1
                && bastions
                    .get(&(n - 1))
                    .is_some_and(|b| b.tombe_le.is_some() || b.etat_pct < d.front.chute_pct)
        }),
    }
}

/// Avance un bastion jusqu'à `jusqua` (D862) : il puise dans son dépôt, se répare s'il est ravitaillé (plus vite si
/// les colons l'ont rempli). Nettoyé, il se relève quand il a ses plaques et que la chaîne est remise. D1113
/// (Preda, 15/12 : « enlève tous les calculs fixes du jeu, les combats doivent se faire avec des flottes ») : il ne
/// perd plus d'état à l'heure (pression de la couvée, à sec) et n'use plus les couvées : seules les hordes qui
/// l'attaquent (`hordes::degats_bastion`) et les flottes l'abîment.
pub fn avancer(r: &ReglesFront, b: &mut EtatBastion, jusqua: i64, en_service: bool) {
    while b.maj_le < jusqua {
        let pas = PAS_S.min(jusqua - b.maj_le);
        let instant = b.maj_le + pas;
        b.maj_le = instant;
        if b.tombe_le.is_some() {
            if b.nettoye_le.is_some() && !b.coupe && b.plaques + EPSILON >= r.reconstruction_plaques
            {
                // D1158 : rebâti avec ses plaques, il repart vide, sans tourelles : les trains de la Capitale le
                // remplissent (plus de remplissage gratuit).
                b.tombe_le = None;
                b.nettoye_le = None;
                b.munitions_kg = 0.0;
                b.carburant_kg = 0.0;
                b.plaques = (b.plaques - r.reconstruction_plaques).max(0.0);
                b.tourelles = 0.0;
                // D1159 : ses escouades sont mortes avec lui ; la Capitale lui en renvoie.
                b.escouades_perdues = r.escouades;
                b.combats_escouades = 0.0;
                b.etat_pct = r.etat_releve_pct;
            }
            continue;
        }
        if !en_service {
            continue;
        }
        let h = pas as f64 / 3600.0;
        // D1460 : ses escouades mangent leurs rations.
        let presentes = (r.escouades - b.escouades_perdues).max(0.0);
        let g = &mut b.gestion;
        crate::vivres::manger(&r.vivres, &mut g.vivres, &mut g.blesses, presentes, h);
        // D1159 : plus de reformation gratuite : ses escouades arrivent de la Caserne de la Capitale par les trains.
        let tient = tient(r, b);
        let (m_h, c_h) = puise_h(r, b);
        b.munitions_kg = (b.munitions_kg - m_h * h).max(0.0);
        b.carburant_kg = (b.carburant_kg - c_h * h).max(0.0);
        // D1167 (Preda, 17/12) : seul, sans plaques, il revient à 100 % en 24 h (tenue_pct_h, son Générateur
        // l'accélère) ; les robots de son Chantier y ajoutent chacun robot_pct_h en posant ses plaques (D1158 : elles
        // arrivent par les trains de la Capitale ; celles des colons comptent une à une).
        let _ = tient;
        let seul = (r.tenue_pct_h * h).min(100.0 - b.etat_pct).max(0.0);
        b.etat_pct = (b.etat_pct + seul).min(100.0);
        let possible = if r.plaques_par_pct <= EPSILON {
            f64::INFINITY
        } else {
            b.plaques / r.plaques_par_pct
        };
        let gain = (f64::from(b.robots(r)) * r.chantier.robot_pct_h * h)
            .min(possible)
            .min(100.0 - b.etat_pct)
            .max(0.0);
        b.plaques = (b.plaques - gain * r.plaques_par_pct).max(0.0);
        b.etat_pct = (b.etat_pct + gain).min(100.0);
        // D1169 : les Réparateurs de l'État au travail posent les plaques de leur soute.
        if let Some(rf) = b.renfort.as_mut() {
            let possible = if r.plaques_par_pct <= EPSILON {
                f64::INFINITY
            } else {
                rf.plaques / r.plaques_par_pct
            };
            let gain = (f64::from(rf.robots) * r.chantier.robot_pct_h * h)
                .min(possible)
                .min(100.0 - b.etat_pct)
                .max(0.0);
            rf.plaques = (rf.plaques - gain * r.plaques_par_pct).max(0.0);
            b.etat_pct = (b.etat_pct + gain).min(100.0);
        }
    }
}

/// Un coup porté au bastion par une flotte d'une autre planète (D862) : `degats_pct` points en moins ; à 0, il tombe.
pub fn subir(b: &mut EtatBastion, degats_pct: f64, instant: i64) {
    if b.tombe_le.is_some() {
        return;
    }
    b.etat_pct = (b.etat_pct - degats_pct.max(0.0)).max(0.0);
    if b.etat_pct <= 0.0 {
        b.tomber(instant);
    }
}

/// Verse une livraison dans le dépôt (ce qui dépasse la place est perdu) ; un nettoyage débarrasse un bastion infecté.
/// Renvoie ce qui est entré : munitions, carburant, plaques.
pub fn recevoir(r: &ReglesFront, b: &mut EtatBastion, l: &LivraisonBastion) -> (f64, f64, f64) {
    if l.nettoyage && b.infecte() {
        b.nettoye_le = Some(l.arrivee);
        // D1322 : sa garnison est morte.
        b.garnison.clear();
    }
    let (pm, pc, pp) = b.place(r);
    let entre = (
        l.munitions_kg.min(pm).max(0.0),
        l.carburant_kg.min(pc).max(0.0),
        l.plaques.min(pp).max(0.0),
    );
    b.munitions_kg += entre.0;
    b.carburant_kg += entre.1;
    b.plaques += entre.2;
    entre
}

/// Comment le colon livre (maquette, planche « Livrer ») : lui-même jusqu'au bastion (la marge, le risque), ou au
/// Superviseur, qui l'envoie de Superviseur en Superviseur (le confort : un coût d'acheminement, D862, D864).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Voie {
    Moi,
    Superviseur,
    /// D946 : le train d'un Logistic, de gare en gare.
    Train,
}

/// Une livraison à un bastion, préparée par le moteur ; le serveur la verse à son arrivée et paie la prime.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LivraisonBastion {
    pub bastion: usize,
    #[ts(type = "number")]
    pub instant: i64,
    /// Quand elle entre au dépôt : tout de suite si le colon l'a portée, à l'arrivée du convoi sinon.
    #[ts(type = "number")]
    pub arrivee: i64,
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    pub plaques: f64,
    pub voie: Voie,
    /// La prime que le Trésor doit (le serveur la paie, dans la limite de sa caisse) et le civisme gagné.
    #[ts(type = "number")]
    pub prime_tx: i64,
    #[ts(type = "number")]
    pub civisme: i64,
    /// Le coût d'acheminement de la course (D862) ; D1173 : la Capitale en paie `subvention_pct` %.
    #[serde(default, skip_serializing_if = "zero")]
    #[ts(type = "number")]
    pub acheminement_tx: i64,
    /// Une flotte armée a nettoyé le bastion infecté (D862).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nettoyage: bool,
    /// Le Superviseur où elle a été déposée (D864) : le lot part de là.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub superviseur: Option<usize>,
}

/// Le prix d'une ressource à la Métropole (son prix d'achat, sinon ce qu'on en tire).
pub fn prix(d: &Donnees, objet: &str) -> f64 {
    let articles = || d.metropole.articles.iter().filter(|a| a.objet == objet);
    articles()
        .find_map(|a| a.achat)
        .or_else(|| articles().find_map(|a| a.vente))
        .unwrap_or(0.0)
}

/// D1174 (Preda, 17/12, Q-K209) : la réputation d'une livraison à un bastion, au tonnage (arrondi au-dessus).
pub fn reputation_livraison(d: &Donnees, l: &LivraisonBastion) -> i64 {
    let kg = l.munitions_kg + l.carburant_kg + d.poids_kg("plaque") * l.plaques;
    if kg <= 1e-9 {
        return 0;
    }
    ((kg / 1000.0).ceil() as i64) * d.capitale.reputation.ravitaillement_par_t
}

/// D1427 (Preda, 21/12, Q-K260 et Q-K264) : des plaques données à une infrastructure, ou posées par ses Réparateurs sur
/// une structure d'État, valent au colon le même civisme que celles du front.
pub fn civisme_plaques(d: &Donnees, etat: &mut EtatBase, plaques: f64, instant: i64) {
    let points = (plaques / 100.0 * d.front.civisme_par_100_plaques).round() as i64;
    if points <= 0 {
        return;
    }
    etat.plaques_civisme.push((plaques, points));
    let note = crate::journal::Evenement::CivismePlaques {
        plaques,
        civisme: points,
    };
    crate::journal::noter(etat, instant, note);
}

/// La prime et le civisme d'une livraison (D862) : la moitié de la valeur des ressources, le civisme au tonnage.
pub fn prime(d: &Donnees, munitions_kg: f64, carburant_kg: f64, plaques: f64) -> (i64, i64) {
    let r = &d.front;
    let valeur = munitions_kg * prix(d, "munitions")
        + carburant_kg * prix(d, "carburant")
        + plaques * prix(d, "plaque");
    let tx = valeur * r.prime_valeur_pct / 100.0;
    let tonnes = (munitions_kg + carburant_kg) / 1000.0;
    let civisme = tonnes * r.civisme_par_t + plaques / 100.0 * r.civisme_par_100_plaques;
    ((tx + 1e-9).floor() as i64, civisme.round() as i64)
}

/// D1173 (Preda, 17/12, Q-K215 : « rien à payer, en précisant que c'est la Capitale qui subventionne ») : ce que le
/// colon paie de l'acheminement au dépôt ; la Capitale paie le reste.
pub fn part_colon(r: &ReglesFront, acheminement_tx: i64) -> i64 {
    let part = (100.0 - r.subvention_pct).clamp(0.0, 100.0) / 100.0;
    ((acheminement_tx.max(0) as f64) * part).ceil() as i64
}

/// D1173 : ce que la Capitale paie de l'acheminement (au Trésor de la planète).
pub fn part_capitale(r: &ReglesFront, acheminement_tx: i64) -> i64 {
    acheminement_tx.max(0) - part_colon(r, acheminement_tx)
}

/// Le coût d'acheminement d'un dépôt au Superviseur `depuis` jusqu'au bastion (D862) : au tonnage et à la route.
pub fn acheminement(
    d: &Donnees,
    r: &ReglesFront,
    depuis: Point,
    bastion: Point,
    munitions_kg: f64,
    carburant_kg: f64,
    plaques: f64,
) -> i64 {
    let plaque_kg = d.objet("plaque").map_or(1.0, |o| o.poids_kg);
    let tonnes = (munitions_kg + carburant_kg + plaques * plaque_kg) / 1000.0;
    let ku = crate::trajets::distance(depuis, bastion) / 1000.0;
    // D1401 : le tarif de base, à tous les Superviseurs (plus de Douane).
    let tarif = r.acheminement_au(superviseur_de(d, depuis));
    (tonnes * ku * tarif - 1e-9).ceil().max(0.0) as i64
}

/// L'heure d'arrivée prévue au bastion d'un dépôt fait au Superviseur `superviseur` à `instant` (D864) : D1155, par
/// un train d'État jusqu'à la gare du bastion, puis son convoi, sans panne ni attente (le serveur le fait voyager pour
/// de vrai).
pub fn arrivee_depot(d: &Donnees, superviseur: usize, bastion: Point, instant: i64) -> i64 {
    instant + crate::trains_etat::duree_estimee(d, &crate::registre::gare(superviseur), bastion)
}

/// D891 : les règles du front de la planète du colon, les bâtiments de ses bastions au niveau de leurs chantiers.
pub fn regles_ici(d: &Donnees, etat: &EtatBase) -> ReglesFront {
    crate::batiments_etat::regles_front(d, &crate::batiments_etat::niveaux(&etat.chantiers))
}

/// L'état connu d'un bastion : celui que le serveur a donné, plus ce que le colon y a déjà porté depuis.
pub fn connu(d: &Donnees, etat: &EtatBase, bastion: usize, instant: i64) -> EtatBastion {
    let toutes = regles_ici(d, etat);
    let r = toutes.bastion(bastion);
    let mut b = etat
        .bastions
        .get(&bastion)
        .cloned()
        .unwrap_or_else(|| EtatBastion::neuf(r, instant));
    for l in etat
        .livraisons_bastions
        .iter()
        .filter(|l| l.bastion == bastion)
    {
        recevoir(r, &mut b, l);
    }
    b
}

/// D1436 : le carburant que la flotte garde pour rentrer (kg).
pub fn reserve_retour(d: &Donnees, r: &ReglesFront, flotte: &crate::flottes::Flotte) -> f64 {
    r.reserve_retour_kg * flotte.moteurs(d).len() as f64
}

/// Livre au bastion ce que la flotte porte (munitions, carburant, plaques), dans la limite de la place de son dépôt
/// (D861). `depuis` : le Superviseur où la flotte dépose, pour la voie du confort ; le colon y paie l'acheminement.
pub fn livrer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    bastion: usize,
    voie: Voie,
    depuis: Point,
    instant: i64,
) -> Result<(), Refus> {
    let fiche = d
        .carte
        .bastions
        .get(bastion)
        .ok_or(Refus::DemandeInvalide)?;
    let toutes = regles_ici(d, etat);
    let r = toutes.bastion(bastion);
    let (pm, pc, pp) = connu(d, etat, bastion, instant).place(r);
    let porte =
        |soute: &BTreeMap<String, f64>, objet: &str| soute.get(objet).copied().unwrap_or(0.0);
    let choisie = etat.flottes.get(flotte).ok_or(Refus::DemandeInvalide)?;
    let soute = &choisie.soute;
    let reserve = reserve_retour(d, r, choisie);
    let munitions = porte(soute, "munitions").min(pm);
    let carburant = (porte(soute, "carburant") - reserve).max(0.0).min(pc);
    let plaques = porte(soute, "plaque").floor().min(pp.floor());
    if munitions + carburant + plaques <= EPSILON {
        let carburant = porte(soute, "carburant");
        let rien = porte(soute, "munitions") + porte(soute, "plaque");
        return Err(if rien > EPSILON || carburant > reserve + EPSILON {
            Refus::DepotPlein
        } else if carburant > EPSILON {
            Refus::ReserveRetour
        } else {
            Refus::ObjetAbsent
        });
    }
    let acheminement_tx = match voie {
        // Une flotte ne prend pas le train (D946 : le train ravitaille avec fret::livrer_bastion).
        Voie::Moi | Voie::Train => 0,
        Voie::Superviseur => acheminement(d, r, depuis, fiche.point, munitions, carburant, plaques),
    };
    // D1173 (Q-K215) : la Capitale subventionne la course ; le colon n'en paie que le reste.
    let paye = part_colon(r, acheminement_tx);
    if etat.tx < paye {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= paye;
    let soute = &mut etat.flottes[flotte].soute;
    for (objet, n) in [
        ("munitions", munitions),
        ("carburant", carburant),
        ("plaque", plaques),
    ] {
        if n > 0.0 {
            let reste = porte(soute, objet) - n;
            if reste <= EPSILON {
                soute.remove(objet);
            } else {
                soute.insert(objet.to_string(), reste);
            }
        }
    }
    let superviseur = match voie {
        Voie::Moi | Voie::Train => None,
        Voie::Superviseur => superviseur_de(d, depuis),
    };
    let arrivee = match superviseur {
        Some(s) => arrivee_depot(d, s, fiche.point, instant),
        None => instant,
    };
    let (prime_tx, civisme) = prime(d, munitions, carburant, plaques);
    etat.livraisons_bastions.push(LivraisonBastion {
        bastion,
        instant,
        arrivee,
        munitions_kg: munitions,
        carburant_kg: carburant,
        plaques,
        voie,
        prime_tx,
        civisme,
        acheminement_tx,
        nettoyage: false,
        superviseur,
    });
    let note = crate::journal::Evenement::Ravitaillement {
        bastion,
        voie,
        munitions_kg: munitions,
        carburant_kg: carburant,
        plaques,
        arrivee,
        acheminement_tx,
    };
    crate::journal::noter(etat, instant, note);
    Ok(())
}

/// La puissance de feu d'une flotte : ce que tirent ses véhicules encore debout.
pub fn puissance(d: &Donnees, f: &crate::flottes::Flotte) -> f64 {
    crate::combat::combattants(d, f)
        .into_iter()
        .map(|i| f.vaisseaux[i].apports(d).puissance)
        .sum()
}

/// Une flotte armée arrêtée au bastion infecté le nettoie (D862) ; le colon gagne du civisme ; le serveur le note à
/// l'arrivée. D1113 : un vrai combat contre l'infection (une horde de la couvée la plus forte qu'il tenait, et son nid
/// naissant) : la flotte la nettoie si elle abat le nid ; ses véhicules gardent les dégâts, et le journal dit un
/// combat perdu.
pub fn nettoyer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    bastion: usize,
    instant: i64,
) -> Result<(), Refus> {
    let r = &d.front;
    if d.carte.bastions.get(bastion).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    if !connu(d, etat, bastion, instant).infecte() {
        return Err(Refus::BastionSain);
    }
    let f = etat.flottes.get(flotte).ok_or(Refus::DemandeInvalide)?;
    if crate::combat::combattants(d, f).is_empty() {
        return Err(Refus::SansArme);
    }
    let niveau = d.carte.bastions[bastion]
        .ruches
        .iter()
        .map(|&ruche| crate::combat::niveau_ruche(d, etat, ruche, instant))
        .max()
        .unwrap_or(1);
    // D1322 (lot L3) : la garnison qui l'a pris, si le serveur la connaît.
    let garnison = connu(d, etat, bastion, instant).garnison;
    let (nettoye, santes) = if garnison.is_empty() {
        crate::combat::infection(d, f, niveau, (instant, bastion, flotte))
    } else {
        crate::combat::infection_garnison(d, f, &garnison, (instant, bastion, flotte))
    };
    for (i, sante) in santes {
        if let Some(v) = etat.flottes[flotte].vaisseaux.get_mut(i) {
            // Un véhicule n'en sort jamais détruit ; D1115 : une unité (escouade) à 0 % y meurt.
            let unite = d.flottes.vaisseau(&v.modele).is_some_and(|f| f.unite);
            v.degats_pct = ((1.0 - sante) * 100.0).clamp(0.0, if unite { 100.0 } else { 99.0 });
        }
    }
    etat.enterrer(d, instant);
    if !nettoye {
        crate::journal::noter(
            etat,
            instant,
            crate::journal::Evenement::Nettoyage {
                flotte,
                bastion,
                manque: true,
            },
        );
        return Ok(());
    }
    etat.livraisons_bastions.push(LivraisonBastion {
        bastion,
        instant,
        arrivee: instant,
        munitions_kg: 0.0,
        carburant_kg: 0.0,
        plaques: 0.0,
        voie: Voie::Moi,
        prime_tx: 0,
        civisme: r.nettoyage_civisme,
        acheminement_tx: 0,
        nettoyage: true,
        superviseur: None,
    });
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::Nettoyage {
            flotte,
            bastion,
            manque: false,
        },
    );
    Ok(())
}

/// L'identifiant d'un bastion parmi les cibles d'une flotte d'une autre planète.
pub fn cible(bastion: usize) -> String {
    format!("bastion:{bastion}")
}

/// Le bastion d'un identifiant de cible (`bastion:N`).
pub fn bastion_de(id: &str) -> Option<usize> {
    id.strip_prefix("bastion:")?.parse().ok()
}

/// Une flotte armée en escale sur la planète `ici` part attaquer un de ses bastions (D862), comme un Superviseur
/// (D817) : l'heure de l'attaque et les points qu'elle lui ôtera.
pub fn attaquer(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    combat: &crate::superviseurs::CibleInfra,
    maintenant: i64,
) -> Result<(i64, f64), Refus> {
    let bastion = combat.graine.saturating_sub(graine(0));
    let fiche = ici
        .carte
        .bastions
        .get(bastion)
        .ok_or(Refus::DemandeInvalide)?;
    let nom = format!("Bastion {}", fiche.nom);
    let arrivee = crate::raids::partir(
        d,
        ici,
        etat,
        numero,
        &cible(bastion),
        &nom,
        fiche.point,
        maintenant,
    )?;
    // D1110, D1112 : un vrai combat, contre le bastion à son niveau et sa garnison.
    let degats = etat.flottes.get(numero).map_or(0.0, |f| {
        crate::combat::infrastructure(d, f, combat, (arrivee, numero)).0
    });
    Ok((arrivee, degats))
}

/// D1112 : le bastion `bastion` de la planète `ici` comme cible d'un combat : son niveau (ses bâtiments dans sa région)
/// et sa garnison (les tourelles de ses emplacements).
pub fn cible_infra(
    ici: &Donnees,
    niveaux: &crate::batiments_etat::Niveaux,
    bastion: usize,
) -> Option<crate::superviseurs::CibleInfra> {
    let fiche = ici.carte.bastions.get(bastion)?;
    let region = crate::regions::de_point(ici, fiche.point);
    let places = crate::batiments_etat::emplacements(ici, niveaux, &region) as usize;
    let escouades = crate::batiments_etat::regles_front(ici, niveaux)
        .bastion(bastion)
        .escouades;
    Some(crate::superviseurs::CibleInfra {
        sorte: crate::structures::BASTION.into(),
        tourelles_rangees: 0,
        escouades: escouades.round().max(0.0) as usize,
        combats_escouades: 0,
        blesses: None,
        nourries: false,
        soutiens: Vec::new(),
        niveau: crate::batiments_etat::niveau_structure(
            ici,
            niveaux,
            crate::structures::BASTION,
            &region,
        ),
        tourelles: ici
            .front
            .garnison
            .tourelles
            .iter()
            .take(places)
            .cloned()
            .collect(),
        graine: graine(bastion),
    })
}

/// D1110 : la graine du combat contre un bastion (à part de celles des Superviseurs).
pub fn graine(bastion: usize) -> usize {
    1000 + bastion
}

/// Le rang du Superviseur le plus proche d'un point : le maillon de la chaîne de ravitaillement d'un bastion, et le
/// Superviseur où une flotte dépose pour la voie du confort.
pub fn superviseur_de(d: &Donnees, point: Point) -> Option<usize> {
    d.carte
        .superviseurs
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            crate::trajets::distance(**a, point).total_cmp(&crate::trajets::distance(**b, point))
        })
        .map(|(rang, _)| rang)
}

/// Le Superviseur le plus proche d'un point.
pub fn superviseur_proche(d: &Donnees, point: Point) -> Option<Point> {
    superviseur_de(d, point).map(|rang| d.carte.superviseurs[rang])
}

/// Où va une flotte qui part ravitailler le bastion par cette voie.
pub fn destination(d: &Donnees, depuis: Point, bastion: usize, voie: Voie) -> Option<Point> {
    let fiche = d.carte.bastions.get(bastion)?;
    match voie {
        Voie::Moi => Some(fiche.point),
        Voie::Superviseur => superviseur_proche(d, depuis),
        Voie::Train => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D890 : la garnison d'un bastion : des tourelles connues, pas plus que d'emplacements.
    #[test]
    fn la_garnison_d_un_bastion_tient_debout() {
        let d = donnees();
        let g = &d.front.garnison;
        // D891 : la liste remplit aussi les emplacements gagnés par niveau (5 niveaux au plus).
        assert!(g.tourelles.len() as u32 <= g.emplacements + 5 * g.emplacements_par_niveau);
        for t in &g.tourelles {
            assert!(crate::armes::lire(&d.flottes.tourelles, t).is_some(), "{t}");
            assert!(d.objet(t).is_some(), "{t}");
        }
        // D891 : les opérateurs et les Prédaciens sont l'effet des chantiers du Commandement et de la Caserne.
        let base = |id| crate::batiments_etat::effet_base(d, id).unwrap();
        assert_eq!(base(crate::batiments_etat::COMMANDEMENT), 50.0);
        assert_eq!(base(crate::batiments_etat::CASERNE), 100.0);
    }

    fn actif(d: &Donnees) -> usize {
        d.carte
            .bastions
            .iter()
            .position(|b| b.genre == GenreBastion::Actif)
            .unwrap()
    }

    /// D294, D1011 : les bastions de Teide sont sur la carte, chaque actif tient au moins une ruche.
    #[test]
    fn les_bastions_sont_sur_la_carte() {
        let d = donnees();
        let n = d.carte.bastions.len();
        assert_eq!(n, 33);
        for b in &d.carte.bastions {
            match b.genre {
                GenreBastion::Actif => assert!(
                    b.ruches.iter().all(|&r| r < d.carte.ruches.len()) && !b.ruches.is_empty()
                ),
                // Un repli posé près d'une ville peut ne couvrir aucun actif : il reste en réserve.
                GenreBastion::Repli => assert!(b.couvre.iter().all(|c| (1..=n).contains(c))),
                GenreBastion::Nid => {}
            }
        }
        assert_eq!(d.carte.bastions[0].nom, "Halden");
    }

    /// D1113 : il ne perd plus rien à l'heure (seules les hordes l'abîment). D1158 : rien de gratuit : il brûle son
    /// carburant et ne reçoit plus de plaques d'elles-mêmes ; seuls les trains de la Capitale le remplissent.
    #[test]
    fn seul_un_bastion_brule_son_carburant() {
        let d = donnees();
        let r = &d.front;
        let mut b = EtatBastion::neuf(r, 0);
        assert_eq!(b.tourelles, f64::from(r.garnison.emplacements));
        let c0 = b.carburant_kg;
        assert_eq!(
            a_sec_dans_s(r, &b),
            Some((c0 / r.carburant_kg_h * 3600.0).round() as i64)
        );
        avancer(r, &mut b, 3 * 3600, true);
        assert_eq!(b.etat_pct, 100.0);
        assert!((b.carburant_kg - (c0 - 3.0 * r.carburant_kg_h)).abs() < 1e-6);
        // D1167 : sans plaques au dépôt, il se répare seul (100 % en 24 h), ses robots n'ayant rien à poser.
        b.etat_pct = 80.0;
        b.plaques = 0.0;
        avancer(r, &mut b, 6 * 3600, true);
        assert!(
            (b.etat_pct - (80.0 + 3.0 * r.tenue_pct_h)).abs() < 1e-6,
            "{}",
            b.etat_pct
        );
        assert_eq!(b.plaques, 0.0);
    }

    /// D1167 : il se répare seul de tenue_pct_h ; les robots de son Chantier y ajoutent chacun robot_pct_h tant qu'il a
    /// des plaques, chaque point en coûtant plaques_par_pct. D1158 : tombé, il perd ses tourelles ; rebâti, il repart vide.
    /// D1169 : des Réparateurs de l'État au travail posent les plaques de leur soute, en plus de ses robots.
    #[test]
    fn ses_reparateurs_posent_les_plaques_de_leur_soute() {
        let d = donnees();
        let r = &d.front;
        let essai = |renfort: Option<RenfortBastion>| {
            let mut b = EtatBastion::neuf(r, 0);
            b.munitions_kg = r.munitions_kg;
            b.carburant_kg = r.carburant_kg;
            b.etat_pct = 50.0;
            b.plaques = 0.0;
            b.renfort = renfort;
            avancer(r, &mut b, 3600, true);
            b
        };
        let seul = essai(None);
        let plaques = 20.0 * r.plaques_par_pct;
        let aide = essai(Some(RenfortBastion { robots: 3, plaques }));
        let gain = 3.0 * r.chantier.robot_pct_h;
        assert!(
            (aide.etat_pct - seul.etat_pct - gain).abs() < 1e-6,
            "{} {}",
            aide.etat_pct,
            seul.etat_pct
        );
        let reste = aide.renfort.as_ref().unwrap().plaques;
        assert!((reste - (plaques - gain * r.plaques_par_pct)).abs() < 1e-6);
    }

    #[test]
    fn ses_robots_arrivent_par_ses_lots() {
        let d = donnees();
        let r = &d.front.bastion(0);
        let mut b = EtatBastion::neuf(r, 0);
        assert_eq!(b.robots(r), r.chantier.robots_depart);
        b.ajouter_robots(r, 1.0, 6);
        assert_eq!(b.robots(r), r.chantier.robots_depart + 1);
        b.ajouter_robots(r, 50.0, 6);
        assert_eq!(b.robots(r), 6);
        // Tombé, il n'en reçoit plus.
        b.tombe_le = Some(1);
        b.robots = None;
        b.ajouter_robots(r, 3.0, 6);
        assert_eq!(b.robots, None);
    }

    #[test]
    fn il_se_repare_avec_ses_plaques() {
        let d = donnees();
        let r = &d.front;
        let mut b = EtatBastion::neuf(r, 0);
        b.munitions_kg = r.munitions_kg;
        b.carburant_kg = r.carburant_kg;
        b.etat_pct = 90.0;
        b.plaques = 5.0 * r.plaques_par_pct;
        avancer(r, &mut b, 3600, true);
        assert!(
            (b.etat_pct - (95.0 + r.tenue_pct_h)).abs() < 1e-6,
            "{}",
            b.etat_pct
        );
        assert!(b.plaques < 1e-6);
        avancer(r, &mut b, 2 * 3600, true);
        assert!((b.etat_pct - 100.0).abs() < 1e-6);
        // Les tourelles : tombé, il les perd ; nettoyé et rebâti avec ses plaques, il repart vide.
        subir(&mut b, 100.0, 3 * 3600);
        assert_eq!(b.tourelles, 0.0);
        // D1444 : sa garnison tombe avec lui ; aucune escouade ne l'attend quand il est rebâti.
        assert_eq!(b.escouades_presentes(r), 0.0);
        assert_eq!(b.place_tourelles(r), 0.0);
        b.nettoye_le = Some(3 * 3600);
        b.plaques = r.reconstruction_plaques + 10.0;
        avancer(r, &mut b, 4 * 3600, true);
        assert!(b.tombe_le.is_none());
        assert_eq!(b.escouades_presentes(r), 0.0);
        assert_eq!(b.escouades_manquantes(), r.escouades);
        assert_eq!(
            (b.munitions_kg, b.carburant_kg, b.tourelles),
            (0.0, 0.0, 0.0)
        );
        // D1167 : rebâti, ses robots posent ce qui reste de plaques.
        assert!(b.plaques <= 10.0 + 1e-6);
        // Les trains lui apportent ses tourelles : il en pose au plus ses emplacements.
        let places = f64::from(r.garnison.emplacements);
        assert_eq!(b.poser_tourelles(r, places + 3.0), places);
        assert_eq!(b.place_tourelles(r), 0.0);
        // Sans munitions, ses tourelles ne tirent pas ; avec, seulement celles qui sont posées.
        b.munitions_kg = r.munitions_kg;
        b.carburant_kg = r.carburant_kg;
        b.tourelles = 2.0;
        let tirent = tirer(r, &mut b, &r.garnison.tourelles);
        assert_eq!(tirent.len(), 2);
    }

    /// D1113 : une horde est un vrai combat contre le bastion ; à sec, sa garnison ne tire plus et il prend plus.
    #[test]
    fn une_horde_frappe_plus_fort_un_bastion_a_sec() {
        let d = donnees();
        let cible = cible_infra(d, &crate::batiments_etat::Niveaux::new(), actif(d)).unwrap();
        assert_eq!(cible.sorte, crate::structures::BASTION);
        assert!(cible.escouades > 0 && !cible.tourelles.is_empty());
        let horde = crate::hordes::contre_bastion(
            d,
            // D1193 : une couvée de niveau 25 (l'ancien sommet) ; plus haut, elle écrase le bastion armé ou non.
            &crate::hordes::unites(
                d,
                crate::couvees::niveau_min() * d.flottes.combat.niveaux,
                false,
            ),
        );
        let mut b = EtatBastion::neuf(&d.front, 0);
        let arme =
            crate::hordes::degats_bastion(d, &d.front, &mut b.clone(), &horde, &cible, 1_000);
        b.munitions_kg = 0.0;
        let sec = crate::hordes::degats_bastion(d, &d.front, &mut b, &horde, &cible, 1_000);
        assert!(sec > arme, "{sec} / {arme}");
        assert!(sec <= d.front.hordes.degats_bastion_pct);
    }

    /// D1114 : les munitions partent au combat, pas à l'heure : chaque tourelle qui tire prend les siennes dans le dépôt ;
    /// sans assez, une partie seulement tire ; sans carburant, aucune.
    #[test]
    fn les_munitions_partent_au_combat() {
        let d = donnees();
        let r = &d.front;
        let tourelles: Vec<String> = vec!["t".into(); 12];
        let mut b = EtatBastion::neuf(r, 0);
        b.munitions_kg = r.munitions_kg;
        b.carburant_kg = r.carburant_kg;
        let avant = b.munitions_kg;
        avancer(r, &mut b, 3600, true);
        assert_eq!(b.munitions_kg, avant);
        assert_eq!(tirer(r, &mut b, &tourelles).len(), 12);
        assert!((b.munitions_kg - (avant - 12.0 * r.munitions_tourelle_kg)).abs() < 1e-6);
        b.munitions_kg = 3.5 * r.munitions_tourelle_kg;
        assert_eq!(tirer(r, &mut b, &tourelles).len(), 3);
        b.munitions_kg = r.munitions_kg;
        b.carburant_kg = 0.0;
        assert!(tirer(r, &mut b, &tourelles).is_empty());
    }

    /// D862 : la chaîne coupée (un Superviseur saboté), il se vide en 6 h et tombe ; infecté, il reste sur la carte,
    /// se nettoie, se rebâtit et repart quand la chaîne est remise.
    #[test]
    fn coupe_il_tombe_puis_se_nettoie() {
        let d = donnees();
        let r = &d.front;
        let mut b = EtatBastion::neuf(r, 0);
        b.coupe = true;
        assert_eq!(a_sec_dans_s(r, &b), Some(6 * 3600));
        avancer(r, &mut b, 20 * 3600, true);
        assert!(b.a_sec());
        // D1113 : à sec, il ne s'abîme plus tout seul : ce sont les hordes qui le font tomber.
        assert_eq!((b.tombe_le, b.etat_pct), (None, 100.0));
        subir(&mut b, 100.0, 26 * 3600);
        assert!(b.infecte());
        assert_eq!(b.place(r), (0.0, 0.0, 0.0));
        let mut l = LivraisonBastion {
            bastion: 0,
            instant: 0,
            arrivee: 26 * 3600,
            munitions_kg: 0.0,
            carburant_kg: 0.0,
            plaques: 0.0,
            voie: Voie::Moi,
            prime_tx: 0,
            civisme: 0,
            acheminement_tx: 0,
            nettoyage: true,
            superviseur: None,
        };
        recevoir(r, &mut b, &l);
        assert!(!b.infecte());
        assert_eq!(b.place(r), (0.0, 0.0, r.reconstruction_plaques));
        l.nettoyage = false;
        l.plaques = 500.0;
        recevoir(r, &mut b, &l);
        // La chaîne encore coupée : il attend.
        avancer(r, &mut b, 27 * 3600, true);
        assert!(b.tombe_le.is_some());
        b.coupe = false;
        avancer(r, &mut b, 28 * 3600, true);
        assert_eq!(b.tombe_le, None);
        assert!(b.etat_pct >= r.etat_releve_pct - 1.0);
    }

    /// D862 : une attaque d'une autre planète ôte des points ; à 0, il tombe.
    #[test]
    fn une_attaque_peut_le_faire_tomber() {
        let r = &donnees().front;
        let mut b = EtatBastion::neuf(r, 0);
        subir(&mut b, 30.0, 10);
        assert_eq!(b.etat_pct, 70.0);
        subir(&mut b, 80.0, 20);
        assert_eq!(b.tombe_le, Some(20));
        assert!(b.infecte());
    }

    /// D1174 (Preda, 17/12, Q-K209) : ravitailler un bastion rapporte de la réputation, au tonnage arrondi au-dessus.
    #[test]
    fn ravitailler_rapporte_de_la_reputation() {
        let d = donnees();
        let par_t = d.capitale.reputation.ravitaillement_par_t;
        assert!(par_t > 0 && d.capitale.reputation.soutien > 0);
        let mut l = LivraisonBastion {
            bastion: 0,
            instant: 0,
            arrivee: 0,
            munitions_kg: 0.0,
            carburant_kg: 0.0,
            plaques: 0.0,
            voie: Voie::Moi,
            prime_tx: 0,
            civisme: 0,
            acheminement_tx: 0,
            nettoyage: false,
            superviseur: None,
        };
        assert_eq!(reputation_livraison(d, &l), 0);
        l.munitions_kg = 1500.0;
        assert_eq!(reputation_livraison(d, &l), 2 * par_t);
        l.carburant_kg = 500.0;
        assert_eq!(reputation_livraison(d, &l), 2 * par_t);
        l.plaques = 1.0;
        assert_eq!(reputation_livraison(d, &l), 3 * par_t);
    }

    /// D862 : la mission paie la moitié de la valeur (2 t de munitions à 0,6 TX/kg = 600 TX) ; depuis un Superviseur,
    /// le colon paie l'acheminement (30 TX la tonne par 1000 u).
    #[test]
    fn la_prime_vaut_la_moitie() {
        let d = donnees();
        assert_eq!(prime(d, 2000.0, 0.0, 0.0), (600, 12));
        assert_eq!(prime(d, 0.0, 1000.0, 0.0), (150, 6));
        let a: Point = [0.0, 0.0];
        let b: Point = [2000.0, 0.0];
        assert_eq!(acheminement(d, &d.front, a, b, 1000.0, 0.0, 0.0), 60);
    }

    /// D862 : un repli n'entre en service que si l'un des actifs qu'il couvre s'apprête à tomber.
    #[test]
    fn un_repli_attend_qu_un_actif_flanche() {
        let d = donnees();
        let repli = d
            .carte
            .bastions
            .iter()
            .position(|b| b.genre == GenreBastion::Repli && !b.couvre.is_empty())
            .unwrap();
        let mut bastions = BTreeMap::new();
        assert!(!en_service(d, &bastions, repli));
        let couvert = d.carte.bastions[repli].couvre[0] - 1;
        let mut flanche = EtatBastion::neuf(&d.front, 0);
        flanche.etat_pct = 50.0;
        bastions.insert(couvert, flanche.clone());
        assert!(!en_service(d, &bastions, repli));
        flanche.etat_pct = d.front.chute_pct - 1.0;
        bastions.insert(couvert, flanche);
        assert!(en_service(d, &bastions, repli));
    }
    /// D1113 : le banc du front : ce qu'une horde ôte à un bastion (armé ou à sec) et à un Superviseur, et combien de
    /// hordes une couvée attirée envoie par jour. `cargo test -p moteur --release --lib banc_du_front -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn banc_du_declin() {
        // D1121 : un bastion face à une couvée née avec lui, qui grandit (un niveau tous les palier_s) ; la Capitale lui
        // rend munitions et carburant après chaque combat ; chaque joueur lui livre PLAQUES_JOUEUR plaques par jour.
        const PLAQUES_JOUEUR: f64 = 500.0;
        // D1159 : ce que la Caserne de la Capitale lui livre par jour (sa part de 7 bastions, la population limitant).
        const ESCOUADES_LIVREES_JOUR: f64 = 0.7;
        let base = donnees();
        // ESSAIS_DECLIN="échelle/escouades livrées par jour/plaques de la Capitale par heure/plaques par point,…"
        let essais: Vec<Vec<f64>> = std::env::var("ESSAIS_DECLIN")
            .ok()
            .map(|v| {
                v.split(',')
                    .map(|e| e.split('/').filter_map(|x| x.parse().ok()).collect())
                    .filter(|e: &Vec<f64>| e.len() == 4)
                    .collect()
            })
            .unwrap_or_default();
        let f = &base.front;
        let essais = if essais.is_empty() {
            vec![vec![
                f.hordes.echelle_bastion,
                ESCOUADES_LIVREES_JOUR,
                f.plaques_capitale_h,
                f.plaques_par_pct,
            ]]
        } else {
            essais
        };
        for e in essais {
            let mut copie = base.clone();
            copie.front.hordes.echelle_bastion = e[0];
            copie.front.plaques_capitale_h = e[2];
            copie.front.plaques_par_pct = e[3];
            // D1320 : PRODUCTION_BASTION=x pour essayer une autre production d'une couvée attirée.
            if let Some(x) = std::env::var("PRODUCTION_BASTION")
                .ok()
                .and_then(|v| v.parse().ok())
            {
                copie.front.couvee.production_bastion_x = x;
            }
            println!(
                "échelle {}, {} escouades livrées par jour, Capitale {} plaques/h, {} plaques par point",
                e[0], e[1], e[2], e[3]
            );
            let d = &copie;
            let t0 = 1_797_206_400;
            let rien = crate::batiments_etat::Niveaux::new();
            let bastion = cible_infra(d, &rien, actif(d)).unwrap();
            // D1320 (lot L1) : la couvée produit son stock heure par heure (attirée par le bastion) ; une horde part
            // quand le stock a toutes ses masses, ses survivantes rentrent TRAJET_S plus tard.
            const PAS_S: i64 = 3600;
            const TRAJET_S: i64 = 6 * 3600;
            let rythme = crate::couvees::rythme(d, true, true, false);
            for joueurs in [0usize, 1, 3, 10] {
                let mut b = EtatBastion::neuf(&d.front, 0);
                let mut nee = t0;
                let mut stock = crate::couvees::StockCouvee::dote(d, 1, t0);
                let mut t = 0i64;
                let mut jours = Vec::new();
                let mut lancees = 0usize;
                while t < 60 * 86_400 && b.tombe_le.is_none() {
                    t += PAS_S;
                    avancer(&d.front, &mut b, t, true);
                    // D1158 : les plaques de la Capitale arrivent par ses trains (plaques_capitale_h par heure).
                    let livre = joueurs as f64 * PLAQUES_JOUEUR * PAS_S as f64 / 86_400.0
                        + d.front.plaques_capitale_h * PAS_S as f64 / 3600.0;
                    b.plaques = (b.plaques + livre).min(d.front.plaques);
                    b.recevoir_escouades(&d.front, e[1] * PAS_S as f64 / 86_400.0);
                    crate::couvees::avancer_stock(
                        d,
                        &mut stock,
                        &mut nee,
                        &mut 1.0,
                        rythme,
                        t0 + t,
                    );
                    let n = crate::hordes::niveau(d, nee, t0 + t);
                    let gros =
                        crate::hordes::contre_bastion(d, &crate::hordes::unites(d, n, false));
                    let taille = crate::hordes::total(&gros) as f64;
                    if stock.prendre(taille) {
                        b.munitions_kg = d.front.munitions_kg;
                        b.carburant_kg = d.front.carburant_kg;
                        let (coup, _, debout) = crate::hordes::combat_bastion(
                            d,
                            &d.front,
                            &mut b,
                            &gros,
                            &bastion,
                            t0 + t,
                        );
                        subir(&mut b, coup, t);
                        stock.rentrer(taille, debout as f64, t0 + t + TRAJET_S);
                        lancees += 1;
                    }
                    let jour = (t / 86_400) as usize;
                    if jours.len() <= jour {
                        jours.resize(jour + 1, 0.0);
                    }
                    jours[jour] = b.etat_pct;
                }
                assert!(stock.trace_tient());
                println!(
                    "{joueurs:>2} joueurs : {lancees} hordes, {:.0} unités produites, {:.0} mortes, {:.0} rentrées",
                    stock.produites, stock.mortes, stock.rentrees
                );
                let releves: Vec<String> =
                    jours.iter().step_by(2).map(|e| format!("{e:.0}")).collect();
                println!(
                    "{joueurs:>2} joueurs : {} ; état tous les 2 jours : {}",
                    match b.tombe_le {
                        Some(q) => format!("tombe au jour {:.1}", q as f64 / 86_400.0),
                        None => format!("tient 60 jours ({:.0} %)", b.etat_pct),
                    },
                    releves.join(" ")
                );
            }
        }
    }

    #[test]
    #[ignore]
    fn banc_du_front() {
        let d = donnees();
        let h = crate::hordes::regles(d);
        let t = 1_797_206_400;
        let rien = crate::batiments_etat::Niveaux::new();
        let bastion = cible_infra(d, &rien, actif(d)).unwrap();
        let sup = crate::superviseurs::cible_infra(d, &rien, 0).unwrap();
        println!(
            "bastion niveau {}, {} tourelles, {} escouades ; Superviseur niveau {} ; réparation {} %/h au plus, {} plaques par point",
            bastion.niveau,
            bastion.tourelles.len(),
            bastion.escouades,
            sup.niveau,
            d.front.tenue_pct_h,
            d.front.plaques_par_pct
        );
        let mut sec = EtatBastion::neuf(&d.front, 0);
        sec.munitions_kg = 0.0;
        let mut arme = EtatBastion::neuf(&d.front, 0);
        arme.munitions_kg = d.front.munitions_kg;
        let reparation = 24.0 * d.front.tenue_pct_h;
        for n in 1..=5usize {
            let nee = t - (n as i64 - 1) * d.flottes.combat.palier_s;
            let n = crate::hordes::niveau(d, nee, t);
            let par_jour = 86_400.0 * h.cadence_bastion
                / crate::couvees::remplissage_s(d, nee, 1.0, t).max(1) as f64;
            let mut ligne = format!("couvée {n} : {par_jour:.2} hordes/jour");
            for aerienne in [false, true] {
                let u = crate::hordes::unites(d, n, aerienne);
                let gros = crate::hordes::contre_bastion(d, &u);
                let moy =
                    |f: &dyn Fn(i64) -> f64| (0..20).map(|k| f(t + k * 7919)).sum::<f64>() / 20.0;
                let coup = moy(&|i| {
                    crate::hordes::degats_bastion(
                        d,
                        &d.front,
                        &mut arme.clone(),
                        &gros,
                        &bastion,
                        i,
                    )
                });
                ligne += &format!(
                    " | {} : bastion {:.1} % (à sec {:.1} %, {:+.1} %/jour ravitaillé), Superviseur {:.1} %",
                    if aerienne { "air" } else { "sol" },
                    coup,
                    moy(&|i| {
                        crate::hordes::degats_bastion(d, &d.front, &mut sec.clone(), &gros, &bastion, i)
                    }),
                    reparation - coup * par_jour,
                    moy(&|i| crate::hordes::degats_superviseur(d, &u, &sup, i))
                );
            }
            println!("{ligne}");
            // D1115 : 30 jours de hordes au sol, la Capitale refaisant ses munitions entre deux combats ; ses escouades
            // mortes manquent jusqu'à ce que la Caserne les reforme.
            let gros = crate::hordes::contre_bastion(d, &crate::hordes::unites(d, n, false));
            for plaques in [false, true] {
                let mut b = EtatBastion::neuf(&d.front, 0);
                b.munitions_kg = d.front.munitions_kg;
                b.carburant_kg = d.front.carburant_kg;
                let ecart = (86_400.0 / par_jour.max(0.01)) as i64;
                let mut t2 = 0;
                let mut escouades = 0.0;
                let mut combats = 0;
                while t2 < 30 * 86_400 && b.tombe_le.is_none() {
                    t2 += ecart;
                    avancer(&d.front, &mut b, t2, true);
                    b.munitions_kg = d.front.munitions_kg;
                    b.carburant_kg = d.front.carburant_kg;
                    if plaques {
                        b.plaques = d.front.plaques;
                    }
                    escouades += bastion.escouades as f64 - b.escouades_perdues.ceil();
                    combats += 1;
                    let coup =
                        crate::hordes::degats_bastion(d, &d.front, &mut b, &gros, &bastion, t + t2);
                    subir(&mut b, coup, t2);
                }
                println!(
                "    30 jours, munitions de la Capitale{} : état {:.0} %, {:.1} escouades en moyenne au combat",
                if plaques { " et plaques des colons" } else { " seules" },
                b.etat_pct,
                escouades / combats.max(1) as f64
            );
            }
        }
    }
}

#[cfg(test)]
mod gestion_des_bastions {
    use super::*;
    use crate::donnees::donnees;

    const T: i64 = 1_000_000;

    /// D1198 : un gérant retire des tourelles, des robots et des escouades au Dépôt et les remet ; géré, ce qui arrive
    /// de la Capitale reste au Dépôt ; rendu à l'automatique (ou abandonné), tout s'installe.
    #[test]
    fn un_gerant_installe_et_retire_puis_l_automatique_reprend() {
        let r = &donnees().front;
        let mut b = EtatBastion::neuf(r, T);
        let tourelles = b.tourelles;
        let robots = b.robots(r);
        assert!(!b.manuel(r, T));
        b.gerer(
            r,
            &GesteBastion::RetirerTourelles { nombre: 2 },
            "Preda",
            6,
            T,
        )
        .unwrap();
        assert_eq!(b.tourelles, tourelles - 2.0);
        assert_eq!(b.gestion.reserve_tourelles, 2.0);
        assert!(b.manuel(r, T + 3600));
        b.gerer(r, &GesteBastion::RetirerRobots { nombre: 1 }, "Preda", 6, T)
            .unwrap();
        assert_eq!(b.robots(r), robots - 1);
        b.gerer(
            r,
            &GesteBastion::RetirerEscouades { nombre: 3 },
            "Preda",
            6,
            T,
        )
        .unwrap();
        assert!((b.escouades_presentes(r) - (r.escouades - 3.0)).abs() < 1e-9);
        // Les escouades du Dépôt ne manquent pas : la Capitale n'en renvoie pas.
        assert_eq!(b.escouades_manquantes(), 0.0);
        // Pas plus qu'il n'y en a.
        assert_eq!(
            b.gerer(
                r,
                &GesteBastion::PoserTourelles { nombre: 3 },
                "Preda",
                6,
                T
            ),
            Err(Refus::QuantiteInvalide)
        );
        b.gerer(
            r,
            &GesteBastion::PoserTourelles { nombre: 1 },
            "Preda",
            6,
            T,
        )
        .unwrap();
        assert_eq!(b.gestion.reserve_tourelles, 1.0);
        // Une tourelle perdue au combat ; D1406 : même géré, le lot de la Capitale qui la remplace s'installe, et le
        // Dépôt garde ce que le gérant y a rangé.
        b.tourelles -= 1.0;
        b.recevoir_unites(r, (1.0, 0.0, 0.0), 6, T + 60);
        assert_eq!(b.gestion.reserve_tourelles, 1.0);
        assert_eq!(b.tourelles, tourelles - 1.0);
        // Rendu à l'automatique : tout s'installe.
        b.gerer(r, &GesteBastion::RendreAutomatique, "Preda", 6, T + 120)
            .unwrap();
        assert!(!b.manuel(r, T + 120));
        assert_eq!(b.tourelles, tourelles);
        assert_eq!(b.gestion.reserve_tourelles, 0.0);
        assert_eq!(b.robots(r), robots);
        assert!((b.escouades_presentes(r) - r.escouades).abs() < 1e-9);
        // Abandonné (aucun geste depuis gestion_abandon_h) : l'automatique reprend aussi.
        b.gerer(
            r,
            &GesteBastion::RetirerTourelles { nombre: 1 },
            "Preda",
            6,
            T,
        )
        .unwrap();
        let plus_tard = T + (r.gestion_abandon_h * 3600.0) as i64 + 1;
        assert!(!b.manuel(r, plus_tard));
        // D1460 : installer les réserves ne touche ni aux rations ni aux blessés.
        let blesses = Some(crate::rations::Blessures {
            degats_pct: 40.0,
            le: T,
        });
        b.gestion.vivres = 12.0;
        b.gestion.blesses = blesses;
        b.installer_reserves(r, 6, plus_tard);
        assert_eq!(b.gestion.reserve_tourelles, 0.0);
        assert_eq!(b.gestion.gerant, None);
        assert_eq!(b.gestion.vivres, 12.0);
        assert_eq!(b.gestion.blesses, blesses);
    }
}
