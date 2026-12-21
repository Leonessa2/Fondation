//! D1177 (Preda, 18/12 : « afin que tu puisses être informé de la situation globale … une fois le jeu lancé, pour que
//! tu puisses mener les gouvernements de chaque planète ainsi que les zergs ») : les rapports de chaque camp, par planète
//! (étude ETUDE-SDK-RUST-ESSAIM.md, § 7 bis et 7 ter). L'Esprit zerg sait tout de ses couvées et ne voit des Terrans que
//! des tranches et des agrégats par zone ; le Gouvernement terran sait tout de ses structures et ne voit de l'Essaim que
//! ce que ses Superviseurs voient. Jamais de nom ni de texte de joueur. Le serveur les remplit (`serveur::rapports`) ;
//! ici, les types, les tranches et le texte, purs et sans réseau.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Point;

/// L'état d'une structure en tranches (ce que l'Esprit en sait, sans chiffre exact).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Tranche {
    /// 70 % et plus.
    Solide,
    /// De 30 à 70 %.
    Entame,
    /// Sous 30 %.
    AuBord,
    /// Tombé, pris ou hors service.
    Tombe,
}

/// La tranche d'un état en %.
pub fn tranche(pct: f64, tombe: bool) -> Tranche {
    if tombe {
        Tranche::Tombe
    } else if pct >= 70.0 {
        Tranche::Solide
    } else if pct >= 30.0 {
        Tranche::Entame
    } else {
        Tranche::AuBord
    }
}

impl Tranche {
    pub fn texte(self) -> &'static str {
        match self {
            Tranche::Solide => "solide",
            Tranche::Entame => "entamé",
            Tranche::AuBord => "au bord de la chute",
            Tranche::Tombe => "tombé",
        }
    }
}

/// Ce que les deux rapports ont en commun : où et quand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Contexte {
    pub planete: String,
    #[ts(type = "number")]
    pub instant: i64,
    pub saison: String,
    pub maree: String,
}

/// Une couvée de l'Essaim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CouveeVue {
    pub ruche: usize,
    /// L'Essaim auquel elle appartient (vide : celui de la planète).
    pub essaim: String,
    pub niveau: usize,
    pub sante_pct: f64,
    #[ts(type = "[number, number]")]
    pub point: Point,
    pub region: String,
    /// En pause : rien à attaquer à sa portée (D901).
    pub en_pause: bool,
    /// Sa prochaine horde, dans tant d'heures (si on le sait).
    pub prochaine_horde_h: Option<f64>,
    /// D1320 (lot L1) : ses unités prêtes, et ce qu'il lui en faut pour sa prochaine horde.
    #[serde(default)]
    pub unites_pretes: f64,
    #[serde(default)]
    pub taille_horde: f64,
    /// D1320 : sa biomasse et ses larves en réserve.
    #[serde(default)]
    pub biomasse: f64,
    #[serde(default)]
    pub larves: f64,
    /// D1320 : les unités qu'elle a perdues au combat depuis qu'elle tient un stock (D1321 : sa garde comprise).
    #[serde(default)]
    pub pertes: f64,
    /// D1322 (lot L3) : ses reines, et si elle est le grand nid (le seul qui en fait) avec ses reines prêtes.
    #[serde(default)]
    pub reines: usize,
    #[serde(default)]
    pub grand_nid: bool,
    #[serde(default)]
    pub reines_pretes: usize,
    /// D1302 : gérée (par un compte admin ou l'Esprit) : qui, et ses choix ; aucun : l'automatique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gestion: Option<String>,
}

/// Une horde en marche.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HordeVue {
    pub ruche: usize,
    /// `bastion:N`, `superviseur:N`, `base:…` (les bases ne sont jamais nommées : `colonie`).
    pub cible: String,
    pub unites: usize,
    pub aerienne: bool,
    /// Elle arrive dans tant de minutes.
    pub arrivee_min: f64,
}

/// Un bastion vu par l'Esprit : en tranches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BastionEsprit {
    pub rang: usize,
    pub nom: String,
    pub en_service: bool,
    pub tranche: Tranche,
    pub infecte: bool,
}

/// Un bastion vu par le Gouvernement : tout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BastionGouvernement {
    pub rang: usize,
    pub nom: String,
    /// `actif`, `nid` ou `repli`.
    pub genre: String,
    pub en_service: bool,
    pub etat_pct: f64,
    pub tombe: bool,
    pub infecte: bool,
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    pub plaques: f64,
    pub tourelles: f64,
    /// D1412 : ses robots ouvriers au Chantier, ses escouades en vie à la Caserne, son Dépôt et qui le gère.
    #[serde(default)]
    pub robots: u32,
    #[serde(default)]
    pub escouades: f64,
    #[serde(default)]
    pub gestion: crate::front::GestionBastion,
    /// À sec dans tant d'heures, au rythme actuel.
    pub a_sec_h: Option<f64>,
    /// Livré par les colons sur 24 h, et par combien d'entre eux.
    pub livre_24h_kg: f64,
    pub livreurs_24h: u32,
}

/// Une structure d'État (Superviseur, Métropole, Capitale).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StructureVue {
    pub id: String,
    pub etat_pct: f64,
    pub tranche: Tranche,
    pub hors_service: bool,
    /// Prise par l'Essaim (D847).
    pub prise: bool,
    /// Une horde la menace.
    pub menacee: bool,
    /// Sabotages subis sur 24 h.
    pub sabotages_24h: u32,
}

/// Les colons d'une zone (une région de Superviseur), en agrégé : jamais de nom.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ZoneColons {
    pub region: String,
    pub bases: u32,
    /// Celles qui ont joué ces dernières 24 h.
    pub actives_24h: u32,
    /// Le niveau moyen de leurs bases (D750 : la somme des niveaux des bâtiments).
    pub niveau_moyen: f64,
    /// La défense de la zone : la somme des tourelles posées (D1326 : toutes visent le sol et l'air).
    pub tourelles: u32,
    /// Les colons de la zone qui ont livré au front sur 24 h.
    pub livreurs_24h: u32,
}

/// Le bilan des dernières 24 h.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Bilan24h {
    pub hordes_arrivees: u32,
    /// Celles qui ont fait des dégâts.
    pub hordes_victorieuses: u32,
    pub couvees_detruites: u32,
    pub bastions_tombes: u32,
    pub sabotages: u32,
    /// Ce que les colons ont livré au front (kg).
    pub livre_front_kg: f64,
}

/// D1177 : le rapport de l'Esprit zerg d'une planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RapportEsprit {
    pub contexte: Contexte,
    pub couvees: Vec<CouveeVue>,
    pub hordes: Vec<HordeVue>,
    pub bastions: Vec<BastionEsprit>,
    /// Les structures d'État, en tranches.
    pub structures: Vec<StructureVue>,
    pub zones: Vec<ZoneColons>,
    pub bilan: Bilan24h,
    /// D1179 : ses ordres en vigueur (aucun : les règles jouent).
    pub ordres: Option<crate::ordres::OrdresEsprit>,
}

/// D1177 : le rapport du Gouvernement terran d'une planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RapportGouvernement {
    pub contexte: Contexte,
    pub bastions: Vec<BastionGouvernement>,
    pub structures: Vec<StructureVue>,
    #[ts(type = "number")]
    pub tresor_tx: i64,
    /// Le stock de la Capitale.
    pub capitale: BTreeMap<String, f64>,
    /// Trains d'État en service, et envois en route vers les bastions.
    pub trains: u32,
    pub envois_en_route: u32,
    /// Les couvées et les hordes que les Superviseurs en service voient.
    pub couvees_vues: Vec<CouveeVue>,
    pub hordes_vues: Vec<HordeVue>,
    pub zones: Vec<ZoneColons>,
    pub bilan: Bilan24h,
    /// D1179 : ses ordres en vigueur (aucun : les règles jouent).
    pub ordres: Option<crate::ordres::OrdresGouvernement>,
    /// D1184 : les lois que le Parlement a votées : le Gouvernement les applique, il ne les change pas.
    #[serde(default)]
    pub lois: crate::parlement::Lois,
    /// D1406 : toute la flotte des trains d'État (audit du Gouvernement, recommandation 6).
    #[serde(default)]
    pub flotte: Vec<TrainEtatVu>,
    /// D1406 : les bastions et les structures qu'un gérant tient à la main, et depuis quand il n'a rien fait
    /// (recommandation 7 : l'alerte d'abandon).
    #[serde(default)]
    pub gerees: Vec<GestionVue>,
}

/// D1406 : un train d'État, vu par le Gouvernement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrainEtatVu {
    pub id: u32,
    /// Où il est, ou d'où il est parti : `capitale` ou `gare:N` (la gare du Superviseur N).
    pub lieu: String,
    /// Sa destination, s'il roule.
    pub vers: Option<String>,
    /// Il y arrive dans tant de minutes.
    pub arrivee_min: Option<f64>,
    /// Il roule à vide chercher un chargement.
    pub vide: bool,
    /// D1432 : ce qu'il porte, objet → quantité (vide : rien à bord).
    #[serde(default)]
    pub contenu: BTreeMap<String, f64>,
}

/// D1406 : une structure ou un bastion tenu à la main.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GestionVue {
    /// `bastion:N`, `superviseur:N`, `metropole:x`, `capitale`, `infra:<id>`.
    pub id: String,
    /// Le pseudo du compte, ou « gouvernement ».
    pub gerant: String,
    /// Heures depuis son dernier geste.
    pub sans_geste_h: f64,
    /// Heures avant que l'automatique reprenne (`gestion_abandon_h`).
    pub reprise_h: f64,
}

/// D1184 : les secteurs d'une loi `front_prioritaire` (0 : le bastion le plus entamé d'abord).
const SECTEURS: [&str; 5] = ["le plus entamé", "nord", "est", "sud", "ouest"];
/// D1184 : les ateliers d'une loi `priorite_capitale` (`decideur_etat::Priorite`).
const ATELIERS: [&str; 5] = [
    "munitions",
    "carburant",
    "plaques",
    "réparations",
    "Caserne",
];

/// D1184 : les lois en vigueur, en une ligne.
pub fn ligne_lois(l: &crate::parlement::Lois) -> String {
    format!(
        "Capitale sert d'abord : {} · front prioritaire : {} · {} % du Trésor en primes du front · mobilisation : {} · \
         taxe exotique {} % · Traders {}{} · prime de soutien {} TX · taxe des Superviseurs {} ‰",
        ATELIERS.get(l.priorite_capitale as usize).unwrap_or(&"?"),
        SECTEURS.get(l.front_prioritaire as usize).unwrap_or(&"?"),
        l.budget_front_pct,
        if l.mobilisation { "oui" } else { "non" },
        l.taxe_exotique_pct,
        if l.traders_ouverts { "ouverts" } else { "fermés" },
        if l.traders_ouverts && l.taxe_traders_pct > 0 {
            format!(" (taxe {} %)", l.taxe_traders_pct)
        } else {
            String::new()
        },
        l.prime_support_tx,
        l.taxe_superviseurs_pm,
    )
}

/// D1184 : une planète en une ligne, vue par le Gouvernement (la vue d'ensemble des planètes).
pub fn resume_gouvernement(r: &RapportGouvernement) -> String {
    let en_service = r
        .bastions
        .iter()
        .filter(|b| b.en_service && !b.tombe)
        .count();
    let tombes = r.bastions.iter().filter(|b| b.tombe).count();
    let a_sec = r
        .bastions
        .iter()
        .filter(|b| b.a_sec_h.is_some_and(|h| h < 12.0))
        .count();
    let prises = r.structures.iter().filter(|s| s.prise).count();
    let menacees = r.structures.iter().filter(|s| s.menacee).count();
    let colons: u32 = r.zones.iter().map(|z| z.bases).sum();
    format!(
        "{} : bastions {} en service, {} tombés, {} à sec sous 12 h · structures {} prises, {} menacées · \
         Trésor {} TX · {} couvées vues, {} hordes en route · {} colons · 24 h : {} hordes, {} victorieuses, \
         {:.0} kg livrés au front",
        r.contexte.planete,
        en_service,
        tombes,
        a_sec,
        prises,
        menacees,
        r.tresor_tx,
        r.couvees_vues.len(),
        r.hordes_vues.len(),
        colons,
        r.bilan.hordes_arrivees,
        r.bilan.hordes_victorieuses,
        r.bilan.livre_front_kg,
    )
}

/// D1184 : une planète en une ligne, vue par l'Esprit de l'Essaim.
pub fn resume_esprit(r: &RapportEsprit) -> String {
    let niveau = r.couvees.iter().map(|c| c.niveau).max().unwrap_or(0);
    let tombes = r
        .bastions
        .iter()
        .filter(|b| b.tranche == Tranche::Tombe)
        .count();
    let au_bord = r
        .bastions
        .iter()
        .filter(|b| b.tranche == Tranche::AuBord)
        .count();
    let prises = r.structures.iter().filter(|s| s.prise).count();
    let colons: u32 = r.zones.iter().map(|z| z.bases).sum();
    format!(
        "{} : {} couvées (niveau {} au plus), {} hordes en route · bastions {} tombés, {} au bord · {} structures prises · \
         {} colons · 24 h : {} hordes, {} victorieuses, {} couvées détruites",
        r.contexte.planete,
        r.couvees.len(),
        niveau,
        r.hordes.len(),
        tombes,
        au_bord,
        prises,
        colons,
        r.bilan.hordes_arrivees,
        r.bilan.hordes_victorieuses,
        r.bilan.couvees_detruites,
    )
}

/// Ce que l'Esprit sait d'une structure : sa tranche, sans le chiffre (D1177, § 7 ter).
pub fn pour_esprit(s: &StructureVue) -> StructureVue {
    StructureVue {
        etat_pct: 0.0,
        sabotages_24h: 0,
        ..s.clone()
    }
}

/// D1177 : la région d'une couvée ou d'une horde, et si les Superviseurs en service la voient (dans leur rayon).
pub fn vue_par_superviseurs(superviseurs: &[(Point, bool)], rayon_u: f64, point: Point) -> bool {
    superviseurs
        .iter()
        .any(|&(s, en_service)| en_service && crate::trajets::distance(s, point) <= rayon_u)
}

fn ligne_contexte(t: &mut String, c: &Contexte) {
    let _ = writeln!(
        t,
        "Planète {} · saison : {} · marée : {}",
        c.planete, c.saison, c.maree
    );
}

fn ligne_bilan(t: &mut String, b: &Bilan24h) {
    let _ = writeln!(
        t,
        "Dernières 24 h : {} hordes arrivées ({} avec des dégâts), {} couvées détruites, {} bastions tombés, \
         {} sabotages, {:.1} t livrées au front par les colons.",
        b.hordes_arrivees,
        b.hordes_victorieuses,
        b.couvees_detruites,
        b.bastions_tombes,
        b.sabotages,
        b.livre_front_kg / 1000.0
    );
}

fn lignes_hordes(t: &mut String, hordes: &[HordeVue]) {
    if hordes.is_empty() {
        let _ = writeln!(t, "Aucune horde en marche.");
    }
    for h in hordes {
        let _ = writeln!(
            t,
            "- horde de la couvée {} vers {} : {} unités{}, arrivée dans {:.0} min",
            h.ruche,
            h.cible,
            h.unites,
            if h.aerienne { " (aérienne)" } else { "" },
            h.arrivee_min
        );
    }
}

fn lignes_couvees(t: &mut String, couvees: &[CouveeVue]) {
    for c in couvees {
        let _ = writeln!(
            t,
            "- couvée {}{} : niveau {}, santé {:.0} %, région {}{}{}",
            c.ruche,
            if c.essaim.is_empty() {
                String::new()
            } else {
                format!(" ({})", c.essaim)
            },
            c.niveau,
            c.sante_pct,
            c.region,
            if c.en_pause { ", en pause" } else { "" },
            c.prochaine_horde_h
                .map(|h| format!(", prochaine horde dans {h:.1} h"))
                .unwrap_or_default()
        );
        // D1320 à D1322 : son stock, ses pertes, ses reines.
        let _ = writeln!(
            t,
            "  stock : {:.0} unités prêtes sur {:.0} pour sa prochaine horde, {:.0} larves, {:.0} biomasse ; {:.0} perdues ; {} reines{}",
            c.unites_pretes,
            c.taille_horde,
            c.larves,
            c.biomasse,
            c.pertes,
            c.reines,
            if c.grand_nid {
                format!(" ; grand nid, {} reines prêtes", c.reines_pretes)
            } else {
                String::new()
            }
        );
        if let Some(g) = &c.gestion {
            let _ = writeln!(t, "  {g}");
        }
    }
}

fn lignes_zones(t: &mut String, zones: &[ZoneColons]) {
    for z in zones.iter().filter(|z| z.bases > 0) {
        let _ = writeln!(
            t,
            "- {} : {} bases ({} actives sur 24 h), niveau de base moyen {:.0}, tourelles {}, \
             {} livrent au front",
            z.region, z.bases, z.actives_24h, z.niveau_moyen, z.tourelles, z.livreurs_24h
        );
    }
}

/// Le rapport de l'Esprit en texte (pour un prompt, ou pour le lire).
pub fn texte_esprit(r: &RapportEsprit) -> String {
    let mut t = String::new();
    let _ = writeln!(t, "RAPPORT DE L'ESPRIT DE L'ESSAIM");
    ligne_contexte(&mut t, &r.contexte);
    let _ = writeln!(t, "\nTes couvées ({}) :", r.couvees.len());
    lignes_couvees(&mut t, &r.couvees);
    let _ = writeln!(t, "\nTes hordes :");
    lignes_hordes(&mut t, &r.hordes);
    let _ = writeln!(t, "\nLes bastions terrans :");
    for b in &r.bastions {
        let _ = writeln!(
            t,
            "- {} ({}) : {}{}{}",
            b.nom,
            b.rang,
            b.tranche.texte(),
            if b.en_service { "" } else { ", en réserve" },
            if b.infecte { ", infecté" } else { "" }
        );
    }
    let _ = writeln!(t, "\nLes structures d'État :");
    for s in &r.structures {
        let _ = writeln!(
            t,
            "- {} : {}{}{}",
            s.id,
            s.tranche.texte(),
            if s.prise { ", prise" } else { "" },
            if s.menacee { ", menacée" } else { "" }
        );
    }
    let _ = writeln!(t, "\nLes colonies, par zone :");
    lignes_zones(&mut t, &r.zones);
    let _ = writeln!(t);
    ligne_bilan(&mut t, &r.bilan);
    let _ = writeln!(
        t,
        "\nTes ordres en vigueur : {}",
        match &r.ordres {
            Some(o) => format!(
                "front principal {}, Superviseurs ×{}, part aérienne ×{}",
                o.front_principal
                    .map_or("aucun".to_string(), |b| format!("bastion {b}")),
                o.superviseurs,
                o.aerien
            ),
            None => "aucun (les règles jouent)".to_string(),
        }
    );
    t
}

/// Le rapport du Gouvernement en texte.
pub fn texte_gouvernement(r: &RapportGouvernement) -> String {
    let mut t = String::new();
    let _ = writeln!(t, "RAPPORT DU GOUVERNEMENT");
    ligne_contexte(&mut t, &r.contexte);
    let _ = writeln!(
        t,
        "Trésor : {} TX · trains d'État : {} · envois en route vers les bastions : {}",
        r.tresor_tx, r.trains, r.envois_en_route
    );
    let _ = writeln!(t, "\nLes bastions :");
    for b in &r.bastions {
        let _ = writeln!(
            t,
            "- {} ({}, {}) : {:.0} %{}{}{} · munitions {:.0} kg, carburant {:.0} kg, plaques {:.0}, tourelles {:.0}{} · \
             livré 24 h : {:.0} kg par {} colons",
            b.nom,
            b.rang,
            b.genre,
            b.etat_pct,
            if b.en_service { "" } else { ", en réserve" },
            if b.tombe { ", TOMBÉ" } else { "" },
            if b.infecte { ", infecté" } else { "" },
            b.munitions_kg,
            b.carburant_kg,
            b.plaques,
            b.tourelles,
            b.a_sec_h
                .map(|h| format!(", à sec dans {h:.1} h"))
                .unwrap_or_default(),
            b.livre_24h_kg,
            b.livreurs_24h
        );
    }
    let _ = writeln!(t, "\nLes structures d'État :");
    for s in &r.structures {
        let _ = writeln!(
            t,
            "- {} : {:.0} %{}{}{}{}",
            s.id,
            s.etat_pct,
            if s.hors_service { ", hors service" } else { "" },
            if s.prise { ", prise par l'Essaim" } else { "" },
            if s.menacee { ", menacée" } else { "" },
            if s.sabotages_24h > 0 {
                format!(", {} sabotages en 24 h", s.sabotages_24h)
            } else {
                String::new()
            }
        );
    }
    let _ = writeln!(t, "\nStock de la Capitale :");
    if r.capitale.is_empty() {
        let _ = writeln!(t, "(vide)");
    }
    for (objet, q) in &r.capitale {
        let _ = writeln!(t, "- {objet} : {q:.0}");
    }
    let _ = writeln!(
        t,
        "\nL'Essaim vu par les Superviseurs ({} couvées) :",
        r.couvees_vues.len()
    );
    lignes_couvees(&mut t, &r.couvees_vues);
    lignes_hordes(&mut t, &r.hordes_vues);
    let _ = writeln!(t, "\nLes colons, par zone :");
    lignes_zones(&mut t, &r.zones);
    let _ = writeln!(t);
    ligne_bilan(&mut t, &r.bilan);
    let _ = writeln!(t, "\nLois du Parlement : {}", ligne_lois(&r.lois));
    let _ = writeln!(
        t,
        "\nTes ordres en vigueur : {}",
        match &r.ordres {
            Some(o) if !o.priorites.is_empty() =>
                format!("bastions servis d'abord {:?}", o.priorites),
            Some(_) => "aucune priorité".to_string(),
            None => "aucun (les règles jouent)".to_string(),
        }
    );
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D1184 : les lois en une ligne, avec leurs valeurs par défaut.
    #[test]
    fn les_lois_en_une_ligne() {
        let l = crate::parlement::Lois::default();
        let t = ligne_lois(&l);
        assert!(
            t.starts_with(
                "Capitale sert d'abord : munitions · front prioritaire : le plus entamé · 50 %"
            ),
            "{t}"
        );
        assert!(t.contains("mobilisation : oui"));
        assert!(t.contains("Traders ouverts ·"));
    }

    #[test]
    fn les_tranches() {
        assert_eq!(tranche(100.0, false), Tranche::Solide);
        assert_eq!(tranche(70.0, false), Tranche::Solide);
        assert_eq!(tranche(50.0, false), Tranche::Entame);
        assert_eq!(tranche(29.9, false), Tranche::AuBord);
        assert_eq!(tranche(90.0, true), Tranche::Tombe);
    }

    /// D1177 : l'Esprit ne voit que la tranche d'une structure, jamais son chiffre ni ses sabotages.
    #[test]
    fn l_esprit_ne_voit_que_des_tranches() {
        let s = StructureVue {
            id: "superviseur:3".into(),
            etat_pct: 42.0,
            tranche: tranche(42.0, false),
            hors_service: false,
            prise: false,
            menacee: true,
            sabotages_24h: 2,
        };
        let e = pour_esprit(&s);
        assert_eq!((e.etat_pct, e.sabotages_24h), (0.0, 0));
        assert_eq!(e.tranche, Tranche::Entame);
        let r = RapportEsprit {
            contexte: Contexte {
                planete: "teide".into(),
                instant: 0,
                saison: "hiver".into(),
                maree: "mi".into(),
            },
            couvees: Vec::new(),
            hordes: Vec::new(),
            bastions: Vec::new(),
            structures: vec![e],
            zones: Vec::new(),
            bilan: Bilan24h::default(),
            ordres: None,
        };
        let t = texte_esprit(&r);
        assert!(t.contains("superviseur:3 : entamé, menacée"));
        assert!(!t.contains("42"));
    }

    #[test]
    fn les_superviseurs_ne_voient_que_dans_leur_rayon() {
        let sup = [([0.0, 0.0], true), ([1000.0, 0.0], false)];
        assert!(vue_par_superviseurs(&sup, 600.0, [500.0, 0.0]));
        assert!(!vue_par_superviseurs(&sup, 600.0, [1000.0, 0.0]));
    }
}
