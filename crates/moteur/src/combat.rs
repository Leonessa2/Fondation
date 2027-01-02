//! Le combat contre l'Essaim (BIBLE §11, D603) : une flotte terrestre attaque une ruche et sa horde.
//! Échanges simultanés, salve par salve : chaque unité vivante tire une fois sur un ennemi encore
//! debout, choisi selon ce qu'elle frappe le mieux ; les dégâts tombent tous à la fin de la salve.
//! Tout est tiré d'un hasard fixé par l'heure, la ruche et la flotte : le même combat se rejoue
//! à l'identique (le replay le montre tel qu'il s'est passé).
//!
//! Les genres d'unités sont ceux du replay de la maquette (`maquettes/combat`) : « tank » pour les
//! véhicules, « gru », « cra », « beh » et « ruche » pour l'Essaim (D842 : et leurs cousins, voir [[combat.essaim]]).
//!
//! D841 : chaque unité a ses armes (type d'attaque, ce qu'elles visent : sol ou air) et une armure ;
//! la part des dégâts qui passe vient du tableau de Warcraft 3 (`crate::armes`). Un véhicule aérien
//! se bat s'il a de quoi tirer, mais ne vise le sol qu'avec des tourelles contre Sol.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::armes::{Arme, Armure, Attaque, Contre};
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;
use crate::flottes::Flotte;

/// Le camp d'une unité : l'assaillant (la flotte du joueur) ou le défenseur (l'Essaim).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Camp {
    Assaillant,
    Defenseur,
}

/// Une unité du combat. `vaisseau` : son rang dans la flotte, pour l'assaillant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UniteCombat {
    pub camp: Camp,
    pub genre: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub vaisseau: Option<usize>,
    /// D1836 : le modèle d'un véhicule, des deux camps : le rapport et le replay montrent ce qui s'est vraiment battu.
    /// Aucun pour une bête, une tourelle ou une structure, ni dans un combat d'avant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub modele: Option<String>,
}

/// Un tir d'une salve : de qui, sur qui, touché ou non, et les dégâts (part de la santé, 0 à 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Tir {
    pub de: usize,
    pub vers: usize,
    pub touche: bool,
    pub degats: f64,
    /// D982 : un missile d'assaut.
    #[serde(default)]
    pub missile: bool,
    /// D982 : l'unité dont une contre-mesure est partie à sa rencontre (interceptée si `touche` est faux).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub contremesure: Option<usize>,
}

/// L'issue d'une vague de l'Essaim contre la base (D607).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Defense {
    /// La base a tenu (D1793).
    pub repoussee: bool,
    /// D1793 : plus rien de la horde ne pouvait l'atteindre : c'est sur elle que se mesurent les prochaines hordes.
    #[serde(skip)]
    #[ts(skip)]
    pub nette: bool,
    /// Ce que les dégâts généraux de la base ont pris, en %.
    pub degats_pct: f64,
    /// Les bâtiments que la horde a corrompus en atteignant la base (D694).
    #[serde(default)]
    pub corrompus: Vec<crate::types::IdBatiment>,
    /// D974 : ce que le bouclier dôme a arrêté (ses PV perdus), en points de dégâts.
    #[serde(default)]
    pub bouclier_pct: f64,
    /// D1445 : le bouclier dôme allumé au début du combat : ses PV, et ses PV pleins (le replay le montre à part de la base).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bouclier: Option<(f64, f64)>,
    /// D1454 : les tourelles de la base, soudées à elle (elles tirent d'une seule voix, l'unité « bat ») : pour le replay.
    #[serde(default)]
    pub tourelles: usize,
    /// D1720 : le type d'attaque de chaque tourelle qui tire, pour le replay (à court de munitions, elle n'y est pas ; vide : un
    /// combat d'avant).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::armes::Attaque>>")]
    pub attaques: Vec<crate::armes::Attaque>,
    /// D1426 : la biomasse des unités tuées, entrée à l'Entrepôt (kg).
    #[serde(default)]
    pub biomasse_kg: f64,
    /// D1358 : la horde de démonstration de la prise en main (D1354) : le ralenti ne la présente pas au niveau de sa ruche.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub tutoriel: bool,
    /// D1588 : la horde d'un nid que le colon a réveillé (la quête de la toxine).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub toxine: Option<crate::toxine::VagueToxine>,
}

/// Une vague de l'Essaim en route vers la base (D607). D896 : c'est une horde lancée par le serveur, à la mesure de la
/// base ; ses unités viennent avec elle (vide : celles de la vague de sa couvée, comme avant).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Vague {
    pub ruche: usize,
    #[ts(type = "number")]
    pub arrivee: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unites: Vec<(String, usize)>,
    #[serde(default)]
    pub aerienne: bool,
    /// D1354 : la horde de démonstration de la prise en main, lancée par le moteur et non par le serveur (il la laisse
    /// arriver, et ne rend pas ses survivantes à une couvée).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub tutoriel: bool,
    /// D1588 : le colon a versé la toxine dans son nid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub toxine: Option<crate::toxine::VagueToxine>,
    /// D2092 : un point de sa route, juste avant la colonie : c'est de là qu'elle attaque.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(as = "Option<[f64; 2]>", optional)]
    pub depuis: Option<Point>,
}

/// Une couvée de l'Essaim telle que toute la planète la voit (D654, D682), tenue par le serveur :
/// sa naissance (son niveau en découle) et ce qui lui reste de santé, entamée par tous les colons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Couvee {
    #[ts(type = "number")]
    pub nee_le: i64,
    /// De 0 à 1.
    pub sante: f64,
    /// Une couvée née d'un nid qui a éclos (D683) : là où était le nid. Sinon, une ruche de la carte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "[number, number]")]
    pub point: Option<Point>,
    /// D847 : l'Essaim venu d'ailleurs auquel elle appartient (une invasion). Vide : l'Essaim de la planète.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub essaim: Option<String>,
    /// D1302 : qui la gère et ses choix (aucun : l'automatique).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gestion: Option<crate::gestion_structures::GestionCouvee>,
    /// D1321 (lot L2) : les unités prêtes de son stock, sa garde au plus (aucune : pas de stock connu, la garde de son
    /// niveau).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub garde: Option<f64>,
    /// D1321 : ses tourelles vivantes debout (aucune : toutes celles de son niveau).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tourelles: Option<usize>,
    /// D1322 (lot L3) : détruite et pas encore refondée par un essaimage (elle ne repousse plus d'elle-même).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub detruite: bool,
}

/// Le rang de la couvée née d'un nid (D683), le même pour tous les colons : après les ruches de la
/// carte, tiré de l'identifiant du nid.
pub fn ruche_du_nid(d: &Donnees, nid: &str) -> usize {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for o in nid.bytes() {
        h ^= u64::from(o);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    d.carte.ruches.len() + (h % 1_000_000) as usize
}

/// Où est la couvée : une ruche de la carte, ou une couvée née d'un nid (D683).
pub fn lieu_ruche(d: &Donnees, etat: &EtatBase, ruche: usize) -> Option<Point> {
    d.carte
        .ruches
        .get(ruche)
        .copied()
        .or_else(|| etat.couvees.get(&ruche).and_then(|c| c.point))
}

/// Toutes les couvées de la planète : les ruches de la carte, puis celles nées des nids (D683).
pub fn toutes_ruches(d: &Donnees, etat: &EtatBase) -> Vec<usize> {
    (0..d.carte.ruches.len())
        .chain(
            etat.couvees
                .iter()
                .filter(|(_, c)| c.point.is_some())
                .map(|(&r, _)| r),
        )
        .collect()
}

/// Un coup porté à une couvée pendant un combat (D682) : le serveur le compte pour toute la planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Coup {
    pub ruche: usize,
    #[ts(type = "number")]
    pub instant: i64,
    /// La santé enlevée (0 à 1).
    pub degats: f64,
    pub detruite: bool,
    /// D1321 (lot L2) : les unités de sa garde tuées, et ses tourelles vivantes tombées.
    #[serde(default)]
    pub garde_mortes: f64,
    #[serde(default)]
    pub tourelles_perdues: usize,
}

/// D1463 : l'issue de l'attaque d'une structure (un Superviseur, un fort, une Métropole, la Capitale, un bastion).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AttaqueStructure {
    /// Son identifiant de cible (`superviseur:N`, `metropole:ID`, `capitale`, `bastion:N`).
    pub cible: String,
    /// Sa sorte (la clé de sa fiche dans `[[combat.structures]]`).
    pub sorte: String,
    pub niveau: u32,
    /// La planète où elle est.
    pub planete: String,
    /// L'état où l'attaque l'a laissée, en %.
    pub etat_pct: f64,
    /// Les points d'état que l'attaque lui a ôtés.
    pub degats_pct: f64,
    /// D1828 : ce combat vu par une flotte venue en soutien de la structure (sa copie) ; aucun : celle qui l'attaque.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub soutien: Option<VuDuSoutien>,
    /// D1831 : ce qu'un Raider emporte de la mine attaquée.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, f64>>", optional)]
    pub pille: BTreeMap<String, f64>,
}

/// D2037 : l'assaut d'un camp de bandits, ou la prise d'un fugitif : de quoi en faire le rapport et le replay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IssueCamp {
    pub niveau: usize,
    /// Le camp est tombé (ou le fugitif est pris).
    pub pris: bool,
    /// Un véhicule en fuite, sans camp autour.
    pub fugitif: bool,
    /// Ce que la flotte emporte, et la prime de l'État.
    pub butin: BTreeMap<String, f64>,
    #[ts(type = "number")]
    pub prime_tx: i64,
}

/// D1828 : ce que la copie d'une flotte en soutien sait en plus : qui attaquait, ses véhicules parmi les unités, et ce que
/// son combat lui a valu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VuDuSoutien {
    /// La base de l'attaquant, et sa planète.
    pub attaquant: String,
    pub origine: String,
    /// Le rang de sa première unité, et combien elle en a.
    pub premier: usize,
    pub nombre: usize,
    /// Les points d'état qu'elle a ôtés aux véhicules de l'attaquant.
    pub otes: f64,
    /// Ceux qu'elle a épargnés à la structure.
    pub epargnes: f64,
    /// La prime de la ligue Support, réparations comprises (TX).
    #[ts(type = "number")]
    pub prime_tx: i64,
    /// D1833 : l'attaquant est une horde de l'Essaim (`attaquant` est vide), et non un pillard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub horde: Option<HordeGardee>,
}

/// D1833 : la horde qui a attaqué un bastion. Elle compte des centaines de bêtes : le combat les garde par paquets d'un même
/// genre, et leurs vrais nombres sont ici.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HordeGardee {
    pub genres: Vec<BetesVues>,
    /// Les bêtes que représente un paquet, au plus.
    pub paquet: usize,
    /// Les bêtes tombées de plus grâce à cette flotte.
    pub tombees: f64,
}

/// D1833 : les bêtes d'un genre : venues, et encore debout à la fin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BetesVues {
    pub genre: String,
    pub venues: usize,
    pub debout: usize,
}

/// Le compte rendu d'un combat, de quoi le rejouer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Combat {
    #[ts(type = "number")]
    pub instant: i64,
    pub ruche: usize,
    /// Le niveau de la couvée au moment du combat (D654) ; 0 : combat d'avant les couvées.
    #[serde(default)]
    pub niveau: usize,
    pub flotte: usize,
    pub unites: Vec<UniteCombat>,
    /// La santé de chaque unité (0 à 1) avant la première salve, puis après chacune.
    pub sante: Vec<Vec<f64>>,
    pub salves: Vec<Vec<Tir>>,
    /// La ruche est détruite.
    pub ruche_detruite: bool,
    /// Où était la couvée (D683) : les couvées nées des nids n'ont pas de place fixe sur la carte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "[number, number]")]
    pub lieu: Option<Point>,
    /// Tous les véhicules sont à 0 % : la flotte est rapatriée, sa soute perdue (D40).
    pub flotte_detruite: bool,
    /// Une vague contre la base (D607) : son issue. Sinon, une flotte contre une ruche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub defense: Option<Defense>,
    /// Un raid d'un colon d'une autre planète contre une base (D685) : son issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub raid: Option<crate::raids::IssueRaid>,
    /// Une flotte d'ici qui coupe la route d'un pillard (D688) : son issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub interception: Option<crate::interceptions::IssueInterception>,
    /// D1420 : un combat contre une horde en marche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub horde: Option<crate::rencontres::IssueHorde>,
    /// D1463 : l'attaque d'une structure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub structure: Option<AttaqueStructure>,
    /// D1479 : l'attaque d'un train (D952) : son issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub train: Option<crate::pillages::IssueTrain>,
    /// D2037 : l'assaut d'un camp de bandits : son issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub camp: Option<IssueCamp>,
    /// Le temps qu'il faisait (D810) : un orage gêne les tirs des deux camps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub meteo: Option<crate::dangers::Meteo>,
    /// D1115 : les modèles des véhicules de chaque flotte du joueur au moment du combat (flotte, puis rang), pour le
    /// replay : une unité morte quitte sa flotte et décale les rangs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<Vec<String>>>", optional)]
    pub modeles: Vec<Vec<String>>,
    /// D2061 : la bataille devant la colonie, avec ses vraies tranchées, ses pièges et ses bunkers : l'écran la rejoue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, as = "Option<crate::tranchees::assaut::Scene>")]
    pub tranchees: Option<Box<crate::tranchees::assaut::Scene>>,
}

/// D1115 : garde un combat pour le replay (les 5 derniers) : il note d'abord les modèles des flottes, puis les unités
/// mortes au combat quittent leur flotte (`EtatBase::enterrer`). D1116 : les unités du joueur (son camp, `camp`) qui
/// ont survécu s'aguerrissent (leur Expérience monte avec les combats).
pub fn garder(d: &Donnees, etat: &mut EtatBase, mut combat: Combat, camp: Camp) {
    combat.modeles = modeles_des_flottes(etat);
    let fin = combat.sante.last().cloned().unwrap_or_default();
    let mut rang_raid = 0;
    for (u, &h) in combat.unites.iter().zip(&fin) {
        if u.camp != camp {
            continue;
        }
        let place = match u.vaisseau {
            // D1862 : au rapport d'un train, les véhicules qui le défendent sont ceux de l'escorte, sans unité à aguerrir.
            Some(_) if camp == Camp::Defenseur && combat.train.is_some() => None,
            Some(i) => {
                let flotte = match &combat.interception {
                    Some(x) if camp == Camp::Defenseur => x.flotte_pillard,
                    _ => combat.flotte,
                };
                Some((flotte, i))
            }
            // Un raid : les véhicules du défenseur, dans l'ordre de ses unités « tank » (IssueRaid.defenseurs).
            None if camp == Camp::Defenseur && u.genre == "tank" => {
                let p = combat
                    .raid
                    .as_ref()
                    .and_then(|r| r.defenseurs.get(rang_raid).copied());
                rang_raid += 1;
                p
            }
            None => None,
        };
        let Some((f, i)) = place.filter(|_| h > 1e-9) else {
            continue;
        };
        if let Some(v) = etat.flottes.get_mut(f).and_then(|f| f.vaisseaux.get_mut(i)) {
            if v.est_unite(d) {
                v.aguerrir(d);
            }
        }
    }
    etat.enterrer(d, combat.instant);
    crate::faits::compter(etat, &combat, camp);
    crate::badges::au_combat(d, etat, &combat, camp);
    ranger(etat, combat);
}

/// Les modèles des véhicules de chaque flotte, comme `Combat::modeles` les note.
fn modeles_des_flottes(etat: &EtatBase) -> Vec<Vec<String>> {
    etat.flottes
        .iter()
        .map(|f| f.vaisseaux.iter().map(|v| v.modele.clone()).collect())
        .collect()
}

/// Le combat rejoint les 5 derniers.
fn ranger(etat: &mut EtatBase, combat: Combat) {
    etat.combats.push(combat);
    let trop = etat.combats.len().saturating_sub(5);
    etat.combats.drain(..trop);
}

/// D1463 : ce qu'il faut pour rejouer l'attaque d'une structure : ses unités, leur santé avant puis après chaque salve, les
/// tirs.
pub(crate) type Trace = (Vec<UniteCombat>, Vec<Vec<f64>>, Vec<Vec<Tir>>);

/// D1463 : garde l'attaque d'une structure, pour son rapport et son replay. Rien d'autre : ses règles (les dégâts des
/// véhicules, l'Expérience, les faits d'armes) restent celles de `superviseurs::rentrer_avec_pertes`.
pub(crate) fn garder_structure(
    etat: &mut EtatBase,
    flotte: usize,
    instant: i64,
    trace: Trace,
    structure: AttaqueStructure,
) {
    let mut combat = contre_structure(instant, trace, structure);
    combat.flotte = flotte;
    combat.modeles = modeles_des_flottes(etat);
    ranger(etat, combat);
}

/// D2037 : garde l'assaut d'un camp de bandits, pour son rapport et son replay ; ses règles ne changent pas.
pub(crate) fn garder_camp(
    etat: &mut EtatBase,
    flotte: usize,
    lieu: Point,
    (unites, sante, salves): Trace,
    camp: IssueCamp,
) {
    let fin = sante.last().cloned().unwrap_or_default();
    let flotte_detruite = !debout(&unites, &fin, Camp::Assaillant);
    let modeles = modeles_des_flottes(etat);
    let combat = Combat {
        instant: etat.calcule_le,
        ruche: 0,
        niveau: 0,
        flotte,
        unites,
        sante,
        salves,
        ruche_detruite: false,
        lieu: Some(lieu),
        flotte_detruite,
        defense: None,
        raid: None,
        interception: None,
        train: None,
        camp: Some(camp),
        horde: None,
        structure: None,
        meteo: None,
        modeles,
        tranchees: None,
    };
    ranger(etat, combat);
}

/// Le combat contre une structure, sans la flotte de personne.
pub(crate) fn contre_structure(
    instant: i64,
    (unites, sante, salves): Trace,
    structure: AttaqueStructure,
) -> Combat {
    let fin = sante.last().cloned().unwrap_or_default();
    let flotte_detruite = !debout(&unites, &fin, Camp::Assaillant);
    Combat {
        instant,
        ruche: 0,
        niveau: 0,
        flotte: 0,
        unites,
        sante,
        salves,
        ruche_detruite: false,
        lieu: None,
        flotte_detruite,
        defense: None,
        raid: None,
        interception: None,
        train: None,
        camp: None,
        horde: None,
        structure: Some(structure),
        meteo: None,
        modeles: Vec::new(),
        tranchees: None,
    }
}

/// D1828 : les rangs, parmi les unités de l'attaque d'une structure, des véhicules de chacune des flottes venues la soutenir.
pub fn rangs_soutiens(
    d: &Donnees,
    combat: &Combat,
    soutiens: &[Flotte],
) -> Vec<std::ops::Range<usize>> {
    let mut premier = combat
        .unites
        .iter()
        .position(|u| u.genre == SOUTIEN)
        .unwrap_or(combat.unites.len());
    soutiens
        .iter()
        .map(|f| {
            let n = combattants(d, f).len();
            premier += n;
            premier - n..premier
        })
        .collect()
}

/// D1833 : au plus ce nombre de paquets (et un par genre) pour une horde.
const PAQUETS: usize = 18;

/// D1833 : une horde contre une structure, ramenée à ce qu'il faut pour la revoir : ses `betes` premières unités deviennent des
/// paquets d'un même genre, et chaque tireur n'a plus qu'un tir par salve, sur ce qu'il a le plus touché, avec tous ses dégâts.
fn condenser(betes: usize, (unites, sante, salves): Trace) -> (Trace, HordeGardee) {
    let paquet = betes.div_ceil(PAQUETS).max(1);
    let fin = sante.last().cloned().unwrap_or_default();
    let mut paquets: Vec<std::ops::Range<usize>> = Vec::new();
    let mut genres: Vec<BetesVues> = Vec::new();
    for (i, u) in unites.iter().take(betes).enumerate() {
        let debout = usize::from(fin.get(i).is_some_and(|&h| h > 1e-9));
        let suite = genres.last().is_some_and(|g| g.genre == u.genre);
        match (genres.last_mut().filter(|_| suite), paquets.last_mut()) {
            (Some(g), Some(p)) => {
                g.venues += 1;
                g.debout += debout;
                if p.len() < paquet {
                    p.end = i + 1;
                } else {
                    paquets.push(i..i + 1);
                }
            }
            _ => {
                genres.push(BetesVues {
                    genre: u.genre.clone(),
                    venues: 1,
                    debout,
                });
                paquets.push(i..i + 1);
            }
        }
    }
    let mut rang = vec![0; unites.len()];
    for (k, p) in paquets.iter().enumerate() {
        rang[p.clone()].fill(k);
    }
    for (k, r) in rang.iter_mut().skip(betes).enumerate() {
        *r = paquets.len() + k;
    }
    let mut ensemble: Vec<UniteCombat> = paquets.iter().map(|p| unites[p.start].clone()).collect();
    ensemble.extend(unites.iter().skip(betes).cloned());
    let sante = sante
        .iter()
        .map(|s| {
            let moyenne = |p: &std::ops::Range<usize>| {
                // Arrondie au-dessus : un paquet n'est à zéro que si toutes ses bêtes le sont.
                (s[p.clone()].iter().sum::<f64>() / p.len() as f64 * 1e3).ceil() / 1e3
            };
            let mut v: Vec<f64> = paquets.iter().map(moyenne).collect();
            v.extend(&s[betes..]);
            v
        })
        .collect();
    let salves = salves
        .iter()
        .map(|salve| {
            // Par tireur : ses dégâts sur chacun, et s'il a touché.
            let mut tireurs: BTreeMap<usize, (bool, BTreeMap<usize, f64>)> = BTreeMap::new();
            for t in salve {
                let x = tireurs.entry(rang[t.de]).or_default();
                x.0 |= t.touche;
                *x.1.entry(rang[t.vers]).or_default() += t.degats;
            }
            tireurs
                .into_iter()
                .filter_map(|(de, (touche, cibles))| {
                    let total: f64 = cibles.values().sum();
                    let (vers, _) = cibles.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
                    Some(Tir {
                        de,
                        vers,
                        touche,
                        degats: (total * 1e4).round() / 1e4,
                        missile: false,
                        contremesure: None,
                    })
                })
                .collect()
        })
        .collect();
    let vue = HordeGardee {
        genres,
        paquet,
        tombees: 0.0,
    };
    ((ensemble, sante, salves), vue)
}

/// D1833 : la flotte `numero`, en soutien d'un bastion qu'une horde a attaqué, garde le combat pour le revoir. `rangs` : ses
/// véhicules parmi les unités ; `(epargnes, tombees, prime_tx)` : ce qu'elle a valu au bastion, et sa paie.
pub fn garder_garde(
    etat: &mut EtatBase,
    numero: usize,
    (combat, horde): (&Combat, &HordeGardee),
    rangs: std::ops::Range<usize>,
    (epargnes, tombees, prime_tx): (f64, f64, i64),
) {
    let vue = VuDuSoutien {
        attaquant: String::new(),
        origine: String::new(),
        premier: rangs.start,
        nombre: rangs.len(),
        otes: 0.0,
        epargnes,
        prime_tx,
        horde: Some(HordeGardee {
            tombees,
            ..horde.clone()
        }),
    };
    garder_soutien(etat, numero, combat, vue);
}

/// D1828 : la flotte `numero`, venue en soutien, garde sa copie du combat, pour le revoir.
pub(crate) fn garder_soutien(
    etat: &mut EtatBase,
    numero: usize,
    combat: &Combat,
    vue: VuDuSoutien,
) {
    let mut copie = combat.clone();
    copie.flotte = numero;
    // Deux de ses flottes au même endroit : chacune son rapport, à une seconde d'écart (une page s'ouvre par son heure).
    while etat.combats.iter().any(|c| c.instant == copie.instant) {
        copie.instant += 1;
    }
    copie.modeles = modeles_des_flottes(etat);
    if let Some(s) = copie.structure.as_mut() {
        s.soutien = Some(vue);
    }
    ranger(etat, copie);
}

/// Les forces d'une couvée de ce niveau : sa horde grandit avec lui (D654).
pub fn horde(d: &Donnees, niveau: usize) -> Vec<(String, usize)> {
    let r = &d.flottes.combat;
    // D1152 : la horde suit le niveau de l'Essaimoir de la couvée.
    let niveau =
        crate::couvees::niveau_de(niveau, crate::couvees::ESSAIMOIR).clamp(1, r.niveaux.max(1));
    r.essaim
        .iter()
        .map(|g| (g.genre.clone(), g.nombre_au(niveau)))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// Le niveau d'une couvée de l'Essaim à cet instant (D654, D674 ; D1152 : la somme de ceux de ses bâtiments) : elle grandit
/// d'un niveau tous les `palier_s` depuis sa naissance. Détruite par ce colon, elle renaît jeune à
/// sa repousse ; sinon elle a déjà un âge à l'arrivée du colon (les anciennes et les jeunes se
/// mêlent sur la carte).
pub fn niveau_ruche(d: &Donnees, etat: &EtatBase, ruche: usize, instant: i64) -> usize {
    let r = &d.flottes.combat;
    let n = r.niveaux.max(1);
    let palier = r.palier_s.max(1);
    // D682 : la couvée partagée de la planète, si le serveur l'a donnée.
    let naissance = match (etat.couvees.get(&ruche), etat.ruches_detruites.get(&ruche)) {
        (Some(c), _) => c.nee_le,
        (None, Some(&t)) => t + r.repousse_s,
        (None, None) => etat.couvees_depuis - (ruche % n) as i64 * palier,
    };
    crate::couvees::niveau_age(d, instant - naissance)
}

/// Les véhicules qui combattent : encore debout, avec de quoi tirer (D841 : aériens compris ; leurs
/// tourelles disent ce qu'ils peuvent viser). D1792 : une tourelle et ses munitions, ou des missiles.
pub fn combattants(d: &Donnees, flotte: &Flotte) -> Vec<usize> {
    let reserve = flotte.reserve();
    armes(d, flotte)
        .into_iter()
        .filter(|&i| {
            let v = &flotte.vaisseaux[i];
            v.charge_ses_armes(d, reserve.stock(v))
        })
        .collect()
}

/// Les véhicules debout qui portent une arme, chargée ou non.
fn armes(d: &Donnees, flotte: &Flotte) -> Vec<usize> {
    flotte
        .vaisseaux
        .iter()
        .enumerate()
        .filter(|(_, v)| v.degats_pct < 100.0 && v.arme(d))
        .map(|(i, _)| i)
        .collect()
}

/// D1792 : cette flotte peut-elle attaquer ? Il lui faut une tourelle, et ses munitions.
pub fn prete_a_tirer(d: &Donnees, flotte: &Flotte) -> Result<(), crate::actions::Refus> {
    if !combattants(d, flotte).is_empty() {
        Ok(())
    } else if armes(d, flotte).is_empty() {
        Err(crate::actions::Refus::SansArme)
    } else {
        Err(crate::actions::Refus::SansMunitions)
    }
}

/// Vrai si la ruche a été détruite et n'a pas encore repoussé à cet instant ; D1322 : détruite pour le serveur, elle
/// attend un essaimage (elle ne repousse plus d'elle-même).
pub fn repousse(d: &Donnees, etat: &EtatBase, ruche: usize, instant: i64) -> bool {
    etat.ruches_detruites.get(&ruche).is_some_and(|&t| {
        instant < t + d.flottes.combat.repousse_s
            || etat.couvees.get(&ruche).is_some_and(|c| c.detruite)
    })
}

/// Joue le combat de la flotte `numero` contre la ruche et en applique l'issue (D603) : les dégâts
/// des véhicules ; tous à 0 %, la soute perdue et la flotte rapatriée (D40) ; la ruche détruite.
/// Les vérifications (sur place, armée, ruche debout) sont faites avant.
pub fn livrer(d: &Donnees, etat: &mut EtatBase, numero: usize, ruche: usize, instant: i64) {
    let base = etat.position(d);
    let niveau = niveau_ruche(d, etat, ruche, instant);
    // D682 : la couvée garde les blessures que lui ont faites les autres colons.
    let entamee = etat
        .couvees
        .get(&ruche)
        .map_or(1.0, |c| c.sante.clamp(0.0, 1.0));
    let lieu = lieu_ruche(d, etat, ruche);
    let point = etat.couvees.get(&ruche).and_then(|c| c.point);
    let presentes = hordes_presentes(d, etat, ruche, niveau, instant);
    // D1321 : sa garde et ses tourelles sont celles de son stock.
    let garde = etat.couvees.get(&ruche).and_then(|c| c.garde);
    let tourelles = etat.couvees.get(&ruche).and_then(|c| c.tourelles);
    let choisie = &mut etat.flottes[numero];
    let mut combat = jouer_defendue(
        d,
        choisie,
        (numero, ruche, niveau),
        entamee,
        (presentes, garde, tourelles),
        instant,
    );
    combat.lieu = lieu;
    let fin = combat.sante.last().cloned().unwrap_or_default();
    consommer(d, choisie, &combat, Camp::Assaillant);
    for (u, h) in combat.unites.iter().zip(&fin) {
        if let Some(i) = u.vaisseau {
            choisie.vaisseaux[i].degats_pct = ((1.0 - h) * 100.0).clamp(0.0, 100.0);
        }
    }
    if combat.flotte_detruite {
        choisie.tomber(d, base);
    }
    if combat.ruche_detruite {
        etat.ruches_detruites.insert(ruche, instant);
    }
    // La santé de la couvée à la fin du combat : le coup est noté pour le serveur.
    let reste = combat
        .unites
        .iter()
        .zip(&fin)
        .find(|(u, _)| u.genre == "ruche")
        .map_or(entamee, |(_, h)| *h);
    // D1321 : ce que sa garde et sa Frontière ont perdu.
    let tombees = |genres: &[&str]| {
        combat
            .unites
            .iter()
            .zip(&fin)
            .filter(|(u, &h)| {
                u.camp == Camp::Defenseur && genres.contains(&u.genre.as_str()) && h <= 1e-9
            })
            .count()
    };
    let tourelles_perdues = tombees(&["aiguillon", "sporuleur"]);
    let garde_mortes = combat
        .unites
        .iter()
        .zip(&fin)
        .filter(|(u, &h)| {
            u.camp == Camp::Defenseur
                && u.vaisseau.is_none()
                && !["ruche", "aiguillon", "sporuleur"].contains(&u.genre.as_str())
                && h <= 1e-9
        })
        .count() as f64;
    if entamee - reste > 1e-9
        || combat.ruche_detruite
        || garde_mortes > 0.0
        || tourelles_perdues > 0
    {
        etat.coups_couvees.push(Coup {
            ruche,
            instant,
            degats: (entamee - reste).max(0.0),
            detruite: combat.ruche_detruite,
            garde_mortes,
            tourelles_perdues,
        });
        let avant = etat.couvees.get(&ruche).cloned();
        let nee_le = etat.couvees.get(&ruche).map_or(instant, |c| c.nee_le);
        let essaim = etat.couvees.get(&ruche).and_then(|c| c.essaim.clone());
        let sante = if combat.ruche_detruite { 1.0 } else { reste };
        let nee_le = if combat.ruche_detruite {
            instant + d.flottes.combat.repousse_s
        } else {
            nee_le
        };
        etat.couvees.insert(
            ruche,
            Couvee {
                nee_le,
                sante,
                point,
                essaim,
                gestion: None,
                // D1321 : jusqu'au prochain passage du serveur, ce qu'il lui reste.
                garde: avant
                    .as_ref()
                    .and_then(|c| c.garde)
                    .map(|g| (g - garde_mortes).max(0.0)),
                tourelles: avant
                    .as_ref()
                    .and_then(|c| c.tourelles)
                    .map(|n| n.saturating_sub(tourelles_perdues)),
                detruite: combat.ruche_detruite,
            },
        );
    }
    let raconte = crate::journal::Evenement::Combat {
        flotte: numero,
        ruche,
        ruche_detruite: combat.ruche_detruite,
        flotte_detruite: combat.flotte_detruite,
    };
    crate::journal::noter(etat, instant, raconte);
    garder(d, etat, combat, Camp::Assaillant);
}

impl Combat {
    /// Un combat vide avec ces salves, pour les essais.
    #[cfg(test)]
    pub(crate) fn pour_essai(salves: Vec<Vec<Tir>>) -> Combat {
        Combat {
            instant: 0,
            ruche: 0,
            niveau: 0,
            flotte: 0,
            unites: Vec::new(),
            sante: Vec::new(),
            salves,
            ruche_detruite: false,
            lieu: None,
            flotte_detruite: false,
            defense: None,
            raid: None,
            interception: None,
            train: None,
            camp: None,
            horde: None,
            structure: None,
            meteo: None,
            modeles: Vec::new(),
            tranchees: None,
        }
    }
}

/// Un petit hasard déterministe (splitmix64).
pub(crate) struct Hasard(u64);

impl Hasard {
    pub(crate) fn nouveau(instant: i64, ruche: usize, flotte: usize) -> Hasard {
        Hasard(instant as u64 ^ ((ruche as u64) << 40) ^ ((flotte as u64) << 56) ^ 0x5eed)
    }

    pub(crate) fn suivant(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^= x >> 31;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Les caractéristiques d'une unité au combat (D841) : ses armes, son armure, son blindage (part des
/// dégâts arrêtée, 0 à 1) et si elle vole.
#[derive(Clone)]
pub(crate) struct Profil {
    pub(crate) armes: Vec<Arme>,
    pub(crate) armure: Armure,
    pub(crate) blindage: f64,
    pub(crate) vole: bool,
    /// D842 : elle explose en touchant sa cible.
    pub(crate) kamikaze: bool,
    /// D973 : sa résistance (les PV de son châssis ÷ `pv_reference`) : les dégâts reçus sont divisés par elle.
    pub(crate) pv: f64,
    /// D982 : les générations de ses missiles d'assaut et de ses contre-mesures, la plus haute d'abord.
    pub(crate) missiles: Vec<u8>,
    pub(crate) contremesures: Vec<u8>,
}

impl Profil {
    /// D1112 : une structure (colonie, couvée, bastion, Superviseur, Métropole, Capitale, camp) : Fortifiée, ses points
    /// de défense et sa santé à ce niveau (`structures.rs`). Elle ne tire pas : ses tourelles se battent à côté.
    pub(crate) fn structure(d: &Donnees, sorte: &str, niveau: u32) -> Profil {
        let (defense, pv) = crate::structures::fiche(d, sorte)
            .map_or((0.0, 1.0), |f| (f.defense(niveau), f.pv(niveau)));
        let mut p = Profil::batiment(
            d,
            crate::structures::arret(d, crate::structures::blindage(d, defense)),
        );
        p.pv = pv.max(1e-9);
        p
    }

    /// D1454 (Preda, 21/12) : la base et ses tourelles ne font qu'un : ses armes sont celles de ses tourelles, chacune la
    /// rend plus solide, et toutes tirent tant qu'elle tient. `part` : la force de leurs tirs (D980 : l'état de la base).
    pub(crate) fn souder(&mut self, d: &Donnees, tourelles: Vec<Profil>, part: f64) {
        for t in tourelles {
            self.pv += d.flottes.combat.defense.pv_tourelle;
            self.armes.extend(t.armes.into_iter().map(|mut a| {
                a.puissance *= part;
                a
            }));
        }
    }

    /// Une unité qui ne tire pas (la base).
    pub(crate) fn batiment(d: &Donnees, blindage: f64) -> Profil {
        Profil {
            missiles: Vec::new(),
            contremesures: Vec::new(),
            armes: Vec::new(),
            armure: d.flottes.combat.armure_batiments,
            blindage,
            vole: false,
            kamikaze: false,
            pv: 1.0,
        }
    }
}

/// Ce que tire une arme : sa munition et les kg d'un combat ; rien pour une arme qui n'en demande pas.
pub(crate) fn munition_de(d: &Donnees, objet: &str) -> Option<(String, f64)> {
    let r = &d.flottes.tourelles;
    if let Some(m) = crate::armes::munition(r, objet) {
        return Some((m, r.munitions_kg));
    }
    // D1116 : une arme d'infanterie tire les munitions de sa famille, moins qu'une tourelle.
    let a = crate::armes::lire_arme(d, objet)?;
    Some((
        format!("munitions_{}", a.famille.id),
        d.flottes.unites.munitions_kg,
    ))
}

/// D862 : une tourelle tire si elle a sa munition (selon sa famille) ; prend dans `stock` ce qu'il faut pour un
/// combat à `n` tourelles et renvoie la part (0 à 1) qui peut tirer. Une arme qui n'est pas une tourelle n'en a
/// pas besoin.
pub(crate) fn armer(d: &Donnees, objet: &str, n: f64, stock: &mut BTreeMap<String, f64>) -> f64 {
    let Some((m, par_arme)) = munition_de(d, objet) else {
        return 1.0;
    };
    let besoin = par_arme * n;
    if besoin <= 1e-9 {
        return 1.0;
    }
    let a = stock.get(&m).copied().unwrap_or(0.0);
    let pris = a.min(besoin);
    if a - pris <= 1e-6 {
        stock.remove(&m);
    } else {
        stock.insert(m, a - pris);
    }
    pris / besoin
}

/// D862 : les véhicules du camp `camp` qui ont combattu ont tiré les munitions de la soute de leur flotte.
/// D1425 : équilibrée, dans la réserve commune ; sinon, chacun les siennes.
pub fn consommer(d: &Donnees, flotte: &mut Flotte, combat: &Combat, camp: Camp) {
    let siens = combat.unites.iter().enumerate();
    let siens = siens.filter(|(_, u)| u.camp == camp);
    let siens: Vec<(usize, usize)> = siens.filter_map(|(j, u)| Some((u.vaisseau?, j))).collect();
    consommer_unites(d, flotte, combat, &siens);
}

/// D2077 (Preda, 31/12 : « les munitions de mes véhicules ne sont pas consommées ») : le même compte pour des véhicules
/// donnés, chacun avec son unité dans le combat : ceux qui défendent leur base ou celle d'un voisin.
pub(crate) fn consommer_unites(
    d: &Donnees,
    flotte: &mut Flotte,
    combat: &Combat,
    siens: &[(usize, usize)],
) {
    flotte.ranger(d);
    let chacun = matches!(flotte.reserve(), crate::portage::Reserve::Chacun);
    let mut soute = std::mem::take(&mut flotte.soute);
    for &(i, j) in siens {
        if let Some(v) = flotte.vaisseaux.get_mut(i) {
            tirer(d, v, &mut soute, chacun);
            // D982 : ses missiles tirés et ses contre-mesures dépensées.
            crate::missiles::depenser(d, v, combat, j);
        }
    }
    flotte.soute = soute;
}

/// D1792 : les véhicules (`rangs`) qui se sont battus sans récit de combat (un camp, un nid naissant, un fugitif) ont tiré,
/// eux aussi, leurs munitions et leurs missiles.
pub(crate) fn depenser_munitions(d: &Donnees, flotte: &mut Flotte, rangs: &[usize]) {
    flotte.ranger(d);
    let chacun = matches!(flotte.reserve(), crate::portage::Reserve::Chacun);
    let mut soute = std::mem::take(&mut flotte.soute);
    for &i in rangs {
        let Some(v) = flotte.vaisseaux.get_mut(i) else {
            continue;
        };
        tirer(d, v, &mut soute, chacun);
        if let Some(c) = v.contenus.get_mut(&d.flottes.combat.missiles.lanceur) {
            c.retain(|o, _| !d.flottes.combat.missiles.assaut.contains(o));
        }
    }
    flotte.soute = soute;
}

/// Ce véhicule a tiré : ses munitions sortent de la réserve commune ou, à `chacun` les siennes, de sa soute et du total.
fn tirer(
    d: &Donnees,
    v: &mut crate::flottes::Vaisseau,
    soute: &mut BTreeMap<String, f64>,
    chacun: bool,
) {
    if !chacun {
        profil_vehicule(d, v, soute);
        return;
    }
    let mut sienne = std::mem::take(&mut v.soute);
    let avant = sienne.clone();
    profil_vehicule(d, v, &mut sienne);
    for (o, q) in avant {
        let tire = q - sienne.get(&o).copied().unwrap_or(0.0);
        if let Some(a) = soute.get_mut(&o).filter(|_| tire > 0.0) {
            *a -= tire;
        }
    }
    soute.retain(|_, q| *q > 1e-9);
    v.soute = sienne;
}

/// D1435 (Preda, 21/12 : « le Périmètre devrait avoir un stockage pour ces tourelles, afin d'y mettre des munitions ») :
/// les munitions du Périmètre ; celles de l'Entrepôt ne servent pas.
pub(crate) fn munitions_perimetre(etat: &EtatBase) -> BTreeMap<String, f64> {
    etat.entrepot
        .iter()
        .filter_map(|(cle, q)| {
            let objet = crate::etat::objet_dans(crate::types::IdBatiment::Perimetre, cle)?;
            Some((objet.to_string(), *q))
        })
        .collect()
}

/// Le profil de chaque tourelle posée ; D2082 : celle qu'on monte ou qu'on démonte est là, sans tirer.
pub(crate) fn profils_tourelles(
    d: &Donnees,
    etat: &EtatBase,
    tourelles: &[String],
    stock: &mut BTreeMap<String, f64>,
) -> Vec<Profil> {
    tourelles
        .iter()
        .enumerate()
        .map(|(i, objet)| {
            if etat.tranchees.en_travaux(i) {
                let mut p = profil_tourelle(d, objet, &mut BTreeMap::new());
                p.armes.clear();
                p
            } else {
                profil_tourelle(d, objet, stock)
            }
        })
        .collect()
}

/// D862, D1435 : les tourelles du Périmètre ont tiré les munitions de son stockage.
pub(crate) fn consommer_tourelles(d: &Donnees, etat: &mut EtatBase) {
    let avant = munitions_perimetre(etat);
    let mut stock = avant.clone();
    let parts = crate::perimetre::munitions(d, etat);
    for (i, (objet, part)) in etat.tourelles.iter().zip(parts).enumerate() {
        // D2082 : celle qu'on monte ou qu'on démonte n'a pas tiré.
        if !etat.tranchees.en_travaux(i) {
            armer(d, objet, part, &mut stock);
        }
    }
    for (objet, q) in avant {
        let tire = q - stock.get(&objet).copied().unwrap_or(0.0);
        etat.ajouter(
            &crate::etat::cle_dans(crate::types::IdBatiment::Perimetre, &objet),
            -tire,
        );
    }
}

/// Le profil d'un véhicule : les armes de ses tourelles, l'armure de son type, son blindage (carcasse et
/// équipements), et s'il vole. Ses tourelles prennent leurs munitions dans `stock` (la soute de sa flotte, D862).
pub(crate) fn profil_vehicule(
    d: &Donnees,
    v: &crate::flottes::Vaisseau,
    stock: &mut BTreeMap<String, f64>,
) -> Profil {
    monter_profil(d, v, stock, 0.0)
}

/// D1792 : le profil d'un véhicule ou d'une escouade que le jeu fournit armé et approvisionné (une garnison de l'État, une
/// flotte prêtée pour une épreuve) : les armes de son châssis tirent sans tourelle.
pub(crate) fn profil_fourni(d: &Donnees, v: &crate::flottes::Vaisseau) -> Profil {
    monter_profil(d, v, &mut BTreeMap::new(), 1.0)
}

/// `chargee` : la part des armes du châssis qui tire d'office.
fn monter_profil(
    d: &Donnees,
    v: &crate::flottes::Vaisseau,
    stock: &mut BTreeMap<String, f64>,
    mut chargee: f64,
) -> Profil {
    let r = &d.flottes.combat;
    let fiche = d.flottes.vaisseau(&v.modele);
    let blindage = fiche.map_or(0.0, |f| f.blindage)
        + v.equipements
            .iter()
            .filter_map(|e| d.flottes.equipement(e))
            .map(|e| e.blindage)
            .sum::<f64>();
    let mut armes = Vec::new();
    for (objet, &quantite) in v
        .equipements
        .iter()
        .filter_map(|e| v.contenus.get(e))
        .flatten()
    {
        let Some(apport) = d.flottes.apport(objet).filter(|a| a.puissance > 0.0) else {
            continue;
        };
        let (attaque, contre) = match crate::armes::lire(&d.flottes.tourelles, objet) {
            Some(t) => (t.famille.attaque, Contre::TOUS.to_vec()),
            // D1116 : une arme d'infanterie vise ce que vise sa famille.
            None => match crate::armes::lire_arme(d, objet) {
                Some(a) => (a.famille.attaque, Contre::TOUS.to_vec()),
                None => (Attaque::Normale, vec![Contre::Sol]),
            },
        };
        let part = armer(d, objet, quantite, stock);
        if part <= 0.0 {
            continue;
        }
        // D1792 : les canons du châssis suivent la mieux servie de ses tourelles.
        chargee = chargee.max(part);
        crate::armes::cumuler(
            &mut armes,
            Arme {
                puissance: apport.puissance * quantite * part * r.puissance_par_point,
                attaque,
                contre,
                concentre: false,
            },
        );
    }
    // D975 : les points d'attaque du châssis, de son type d'attaque. Ils visent le sol et les airs (l'Intercepteur au sol est
    // le contre du Chasseur), sauf le Siège : le sol seulement. D1792 : ils s'ajoutent à des tourelles chargées, jamais seuls.
    let bord = fiche.map_or(0.0, |f| {
        f.attaque_points * r.puissance_point_chassis * chargee
    });
    if let (Some(f), true) = (fiche, bord > 0.0) {
        // D1106 : un gros châssis tire plusieurs coups par salve (un par tranche de `points_par_tir` points d'attaque) :
        // sa puissance se répartit au lieu de se perdre sur une seule cible déjà à terre.
        let tirs = (f.attaque_points / r.points_par_tir.max(1e-9))
            .ceil()
            .max(1.0);
        let arme = Arme {
            puissance: bord * r.puissance_par_point / tirs,
            attaque: f.attaque,
            contre: if f.attaque == Attaque::Siege {
                vec![Contre::Sol]
            } else {
                vec![Contre::Sol, Contre::Air]
            },
            concentre: false,
        };
        for _ in 0..tirs as usize {
            armes.push(arme.clone());
        }
    }
    // D973 : la cadence du châssis multiplie la puissance de ses tourelles ; ses plaques donnent l'armure et du blindage.
    // D1116 : l'Expérience d'une unité multiplie ses dégâts et sa défense.
    let experience = v.experience(d);
    let cadence = fiche.map_or(1.0, |f| f.cadence);
    // D1431 : les tirs d'une unité suivent son état.
    let force = crate::rations::force(d, v);
    for arme in &mut armes {
        arme.puissance *= cadence * experience * force;
    }
    let (armure, plaques) = v.armure_et_plaques(d);
    // D975 : et les points de défense du châssis.
    let blindage =
        (blindage + plaques + fiche.map_or(0.0, |f| f.defense_points * r.blindage_point_chassis))
            * experience;
    // D982 : les missiles de son Lance-missiles.
    let (missiles, contremesures) = crate::missiles::arsenal(d, v);
    Profil {
        missiles,
        contremesures,
        armes,
        armure,
        blindage: (blindage / (blindage + r.blindage_moitie)).min(r.blindage_max),
        vole: v.vole(d),
        kamikaze: false,
        pv: fiche.map_or(1.0, |f| f.pv / r.pv_reference.max(1e-9)),
    }
}

/// Le profil d'une tourelle posée au Périmètre (D841) : son arme, l'armure des bâtiments. Elle prend sa munition
/// dans `stock` (l'Entrepôt, D862).
pub(crate) fn profil_tourelle(
    d: &Donnees,
    objet: &str,
    stock: &mut BTreeMap<String, f64>,
) -> Profil {
    let r = &d.flottes.combat;
    let mut armes = Vec::new();
    let part = armer(d, objet, 1.0, stock);
    if let (Some(t), true) = (crate::armes::lire(&d.flottes.tourelles, objet), part > 0.0) {
        let mut arme = crate::armes::arme(&d.flottes.tourelles, &t);
        arme.puissance *= r.puissance_par_point * part;
        // D941 (Preda, Q-K120 : « la génération doit compter plus au combat ») : un tir tue déjà une unité de
        // l'Essaim ; une génération plus haute tire plus souvent.
        for _ in 1..crate::armes::tirs(&d.flottes.tourelles, &t) {
            armes.push(arme.clone());
        }
        armes.push(arme);
    }
    Profil {
        missiles: Vec::new(),
        contremesures: Vec::new(),
        armes,
        armure: r.armure_batiments,
        blindage: r.defense.blindage_tourelle,
        vole: false,
        kamikaze: false,
        pv: 1.0,
    }
}

/// D1109 : une tourelle vivante de couvée : une tourelle du système terran (famille, contre, génération, tirs), de la
/// puissance des couvées, sans munitions, Fortifiée comme les bâtiments.
pub(crate) fn profil_tourelle_couvee(d: &Donnees, objet: &str) -> Profil {
    let mut profil = profil_tourelle_louee(d, objet);
    let puissance = crate::armes::lire(&d.flottes.tourelles, objet)
        .and_then(|t| {
            d.front
                .couvee
                .tourelles
                .puissance
                .get((t.generation as usize).max(1) - 1)
        })
        .copied()
        .unwrap_or_default()
        * d.flottes.combat.puissance_par_point;
    for arme in &mut profil.armes {
        arme.puissance = puissance;
    }
    profil
}

/// D1720 : le type d'attaque de chaque tourelle qui tire.
pub(crate) fn attaques(tours: &[Profil]) -> Vec<crate::armes::Attaque> {
    tours
        .iter()
        .filter_map(|t| t.armes.first().map(|a| a.attaque))
        .collect()
}

/// D986 : une tourelle louée à Open Security, qui arrive avec ses munitions.
pub(crate) fn profil_tourelle_louee(d: &Donnees, objet: &str) -> Profil {
    let mut plein = BTreeMap::new();
    if let Some(m) = crate::armes::munition(&d.flottes.tourelles, objet) {
        plein.insert(m, f64::MAX / 4.0);
    }
    profil_tourelle(d, objet, &mut plein)
}

/// Le profil d'un garde d'Open Security (D647, D841).
/// D1114 (Preda, 15/12 : « les Prédaciens sont des unités terranes qui fonctionnent sur le même principe qu'un châssis
/// de véhicule ») : une escouade de Prédaciens d'une garnison (la Caserne d'un bastion) : le châssis à pied et son Poste
/// de combat, comme une escouade qu'un joueur aurait montée.
/// D1121 : une escouade de la Caserne d'un bastion qui a survécu à tant de combats (son Expérience). D1431 : avec ses
/// blessures (en %).
pub(crate) fn profil_escouade_aguerrie(d: &Donnees, combats: u32, degats_pct: f64) -> Profil {
    // D1116 : formée, elle a son Armement (l'attaque de son châssis), sa Structure et son Expérience (Recrue).
    let mut v = crate::flottes::Vaisseau::d_usine(d, ESCOUADE);
    v.degats_pct = degats_pct;
    if combats > 0 {
        v.combats = combats - 1;
        v.aguerrir(d);
    }
    profil_fourni(d, &v)
}

/// D1460 : nourrie de ses rations, la garnison tire plus fort.
fn nourrir(d: &Donnees, cible: &crate::superviseurs::CibleInfra, escouade: &mut Profil) {
    if cible.nourries {
        for a in &mut escouade.armes {
            a.puissance *= 1.0 + d.front.vivres.force_pct / 100.0;
        }
    }
}

/// Le genre d'une escouade de Prédaciens au combat (D1114).
pub const ESCOUADE: &str = crate::flottes::ESCOUADE;

pub(crate) fn profil_garde(d: &Donnees) -> Profil {
    let garde = &d.securite.garde;
    Profil {
        missiles: Vec::new(),
        contremesures: Vec::new(),
        armes: vec![Arme {
            puissance: garde.puissance * d.flottes.combat.puissance_par_point,
            attaque: garde.attaque,
            contre: garde.contre.clone(),
            concentre: false,
        }],
        armure: garde.armure,
        blindage: garde.blindage,
        vole: false,
        kamikaze: false,
        pv: 1.0,
    }
}

/// D1112 (Preda, 15/12 : « ses hordes, quand elles se constituent et n'attaquent pas, sont automatiquement en
/// couverture sur la couvée ») : les hordes de la couvée restées chez elle, son nombre de hordes moins celles en marche.
pub fn hordes_presentes(
    d: &Donnees,
    etat: &EtatBase,
    ruche: usize,
    niveau: usize,
    instant: i64,
) -> usize {
    let parties = etat
        .hordes
        .iter()
        .filter(|h| h.ruche == ruche && h.arrivee > instant)
        .count();
    crate::couvees::hordes_max(d, niveau).saturating_sub(parties)
}

/// Joue le combat de `flotte` contre la ruche `ruche` ; ne change rien à l'état. D1112 : la couvée se bat comme un
/// bastion : elle-même (le modèle commun des structures, à la somme des niveaux de ses bâtiments), ses tourelles, et
/// ses `presentes` hordes restées chez elle.
#[allow(clippy::too_many_arguments)]
pub fn jouer(
    d: &Donnees,
    flotte: &Flotte,
    numero: usize,
    ruche: usize,
    niveau: usize,
    entamee: f64,
    presentes: usize,
    instant: i64,
) -> Combat {
    jouer_defendue(
        d,
        flotte,
        (numero, ruche, niveau),
        entamee,
        (presentes, None, None),
        instant,
    )
}

/// D1321 (lot L2) : comme `jouer`, la garde (`presentes` hordes chez elle) bornée aux unités prêtes de son stock, et ses
/// tourelles à celles qu'elle a debout (aucune borne : celles de son niveau).
pub fn jouer_defendue(
    d: &Donnees,
    flotte: &Flotte,
    (numero, ruche, niveau): (usize, usize, usize),
    entamee: f64,
    (presentes, garde, tourelles): (usize, Option<f64>, Option<usize>),
    instant: i64,
) -> Combat {
    let r = &d.flottes.combat;
    let (unites, profils, sante) = camps_ruche(
        d,
        flotte,
        (ruche, niveau),
        entamee,
        (presentes, garde, tourelles),
    );
    let regle = Cible {
        genre: "ruche",
        gardes: &r.gardes,
        gardes_max: r.gardes_max,
    };
    let meteo = crate::dangers::meteo(d, flotte.position_a(instant), instant);
    let (sante, salves) = echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, ruche, numero),
        meteo.as_ref(),
    );
    let fin = sante.last().cloned().unwrap_or_default();
    let ruche_detruite = unites
        .iter()
        .zip(&fin)
        .any(|(u, &h)| u.genre == "ruche" && h <= 0.0);
    let flotte_detruite = !debout(&unites, &fin, Camp::Assaillant);
    Combat {
        instant,
        ruche,
        niveau,
        flotte: numero,
        unites,
        sante,
        salves,
        ruche_detruite,
        lieu: None,
        flotte_detruite,
        defense: None,
        raid: None,
        interception: None,
        train: None,
        camp: None,
        horde: None,
        structure: None,
        meteo,
        modeles: Vec::new(),
        tranchees: None,
    }
}

/// Les deux camps d'un combat contre une ruche, avant la première salve : la flotte, la couvée, sa garde et ses
/// tourelles debout. Le combat (`jouer_defendue`) et son estimation (`estimer`, D1432) partent des mêmes.
fn camps_ruche(
    d: &Donnees,
    flotte: &Flotte,
    (ruche, niveau): (usize, usize),
    entamee: f64,
    (presentes, garde, tourelles): (usize, Option<f64>, Option<usize>),
) -> (Vec<UniteCombat>, Vec<Profil>, Vec<f64>) {
    let mut unites = Vec::new();
    let mut profils = Vec::new();
    let mut sante = Vec::new();
    let mut soute = flotte.reserve();
    for i in combattants(d, flotte) {
        let v = &flotte.vaisseaux[i];
        unites.push(UniteCombat {
            camp: Camp::Assaillant,
            genre: "tank".into(),
            vaisseau: Some(i),
            modele: Some(v.modele.clone()),
        });
        profils.push(soute.profil(d, v));
        sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
    }
    // Ses hordes chez elle : la garde entière quand aucune n'est partie, d'autant moins qu'elles sont parties ; D1321 :
    // jamais plus que les unités prêtes de son stock.
    let max = crate::couvees::hordes_max(d, niveau).max(1);
    let gardes: Vec<(String, usize)> = horde(d, niveau)
        .into_iter()
        .filter(|(g, _)| g != "ruche")
        .map(|(g, n)| (g, (n * presentes.min(max)).div_ceil(max)))
        .collect();
    let gardes = match garde {
        Some(g) => crate::hordes::ramener(&gardes, g.floor().max(0.0) as usize),
        None => gardes,
    };
    let structure = horde(d, niveau)
        .into_iter()
        .filter(|(g, _)| g == "ruche")
        .map(|(g, _)| (g, 1));
    for (genre, n) in structure.chain(gardes) {
        for _ in 0..n {
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                vaisseau: None,
                genre: genre.clone(),
                modele: None,
            });
            if genre == "ruche" {
                profils.push(Profil::structure(
                    d,
                    crate::structures::COUVEE,
                    crate::couvees::niveau_structure(d, niveau),
                ));
            } else {
                profils.push(profil_essaim(d, &genre));
            }
            sante.push(if genre == "ruche" { entamee } else { 1.0 });
        }
    }
    // D902 : la Frontière de la couvée, ses Aiguillons (contre ce qui roule) et ses Sporuleurs (contre ce qui vole) ;
    // D903 : ceux encore debout, selon ses dégâts ; D1109 : des tourelles du système terran, Fortifiées.
    let mut toutes = crate::couvees::tourelles(d, ruche, niveau);
    // D1321 : celles qu'elle a debout (refaites avec sa biomasse).
    if let Some(n) = tourelles {
        toutes.truncate(n);
    }
    for genre in ["aiguillon", "sporuleur"] {
        let siennes: Vec<&String> = toutes
            .iter()
            .filter(|(g, _)| *g == genre)
            .map(|(_, o)| o)
            .collect();
        let n = crate::couvees::debout(d, siennes.len(), entamee);
        for objet in siennes.into_iter().take(n) {
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                vaisseau: None,
                genre: genre.into(),
                modele: None,
            });
            profils.push(profil_tourelle_couvee(d, objet));
            sante.push(1.0);
        }
    }
    (unites, profils, sante)
}

/// D1432 : ce qu'une attaque de ruche a de chances de donner, lu avant de la lancer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AvisAttaque {
    Perdu,
    Serre,
    Favorable,
}

/// D1432 : l'estimation d'une attaque : les deux camps tels qu'ils se battraient, et l'issue moyenne de `TIRAGES` combats
/// joués à blanc par les règles du combat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Estimation {
    /// Les véhicules qui se battraient.
    pub vehicules: usize,
    /// Les défenseurs, par genre (la ruche, sa garde, ses Aiguillons et Sporuleurs debout).
    pub ennemis: Vec<(String, usize)>,
    /// Les points de puissance tirés à chaque salve par chaque camp, munitions comptées.
    pub puissance: f64,
    pub puissance_ennemie: f64,
    /// Les PV de chaque camp au départ (dégâts et blessures déduits, sans le blindage).
    pub pv: f64,
    pub pv_ennemis: f64,
    /// La part des tirages où la ruche tombe, et celle où toute la flotte tombe.
    pub victoires_pct: f64,
    pub defaites_pct: f64,
    /// Les véhicules mis à 0 % et ce qui reste de santé à la ruche, en moyenne.
    pub perdus: f64,
    pub reste_ruche_pct: f64,
    pub avis: AvisAttaque,
}

/// D1432 : le nombre de combats joués à blanc : la part de victoires est connue à une dizaine de points près, ce qui
/// suffit à trois avis, sans attente dans le navigateur.
pub(crate) const TIRAGES: usize = 40;
/// D1432 : à partir de cette part de victoires, l'attaque est « favorable ».
const FAVORABLE_PCT: f64 = 70.0;
/// D1432 : sous cette part de victoires, si la flotte tombe au moins une fois sur deux, c'est « perdu d'avance ».
const PERDU_PCT: f64 = 10.0;

/// D1432 : l'estimation de l'attaque de la ruche par la flotte `numero`, comme si elle y était à cet instant. Ne change
/// rien. Ses tirages ne sont pas ceux du vrai combat (tiré de son heure) : elle dit les chances, jamais l'issue.
pub fn estimer(
    d: &Donnees,
    etat: &EtatBase,
    numero: usize,
    ruche: usize,
    instant: i64,
) -> Option<Estimation> {
    let lieu = lieu_ruche(d, etat, ruche)?;
    let flotte = etat.flottes.get(numero)?;
    if repousse(d, etat, ruche, instant) {
        return None;
    }
    let r = &d.flottes.combat;
    let niveau = niveau_ruche(d, etat, ruche, instant);
    let couvee = etat.couvees.get(&ruche);
    let entamee = couvee.map_or(1.0, |c| c.sante.clamp(0.0, 1.0));
    let stock = (
        hordes_presentes(d, etat, ruche, niveau, instant),
        couvee.and_then(|c| c.garde),
        couvee.and_then(|c| c.tourelles),
    );
    let (unites, profils, sante) = camps_ruche(d, flotte, (ruche, niveau), entamee, stock);
    let regle = Cible {
        genre: "ruche",
        gardes: &r.gardes,
        gardes_max: r.gardes_max,
    };
    let meteo = crate::dangers::meteo(d, lieu, instant);
    let (mut victoires, mut defaites, mut perdus, mut reste) = (0, 0, 0, 0.0);
    for tirage in 0..TIRAGES {
        let (santes, _) = echanger(
            d,
            &unites,
            &profils,
            sante.clone(),
            &regle,
            Hasard::nouveau(tirage as i64, ruche, numero),
            meteo.as_ref(),
        );
        let fin = santes.last().cloned().unwrap_or_default();
        let ruche_a = unites
            .iter()
            .zip(&fin)
            .find(|(u, _)| u.genre == "ruche")
            .map_or(0.0, |(_, &h)| h);
        victoires += usize::from(ruche_a <= 0.0);
        defaites += usize::from(!debout(&unites, &fin, Camp::Assaillant));
        perdus += unites
            .iter()
            .zip(&fin)
            .filter(|(u, &h)| u.camp == Camp::Assaillant && h <= 0.0)
            .count();
        reste += ruche_a;
    }
    let part = |n: usize| n as f64 / TIRAGES as f64;
    let (victoires_pct, defaites_pct) = (part(victoires) * 100.0, part(defaites) * 100.0);
    let puissance = |camp: Camp| {
        let points: f64 = unites
            .iter()
            .zip(&profils)
            .filter(|(u, _)| u.camp == camp)
            .flat_map(|(_, p)| &p.armes)
            .map(|a| a.puissance)
            .sum();
        points / r.puissance_par_point.max(1e-9)
    };
    let pv = |camp: Camp| {
        let sante: f64 = unites
            .iter()
            .zip(&profils)
            .zip(&sante)
            .filter(|((u, _), _)| u.camp == camp)
            .map(|((_, p), h)| p.pv * h)
            .sum();
        sante * r.pv_reference
    };
    let mut ennemis: Vec<(String, usize)> = Vec::new();
    for u in unites.iter().filter(|u| u.camp == Camp::Defenseur) {
        match ennemis.iter_mut().find(|(g, _)| *g == u.genre) {
            Some((_, n)) => *n += 1,
            None => ennemis.push((u.genre.clone(), 1)),
        }
    }
    Some(Estimation {
        vehicules: unites.iter().filter(|u| u.camp == Camp::Assaillant).count(),
        ennemis,
        puissance: puissance(Camp::Assaillant),
        puissance_ennemie: puissance(Camp::Defenseur),
        pv: pv(Camp::Assaillant),
        pv_ennemis: pv(Camp::Defenseur),
        victoires_pct,
        defaites_pct,
        perdus: part(perdus),
        reste_ruche_pct: reste / TIRAGES as f64 * 100.0,
        avis: if victoires_pct >= FAVORABLE_PCT {
            AvisAttaque::Favorable
        } else if victoires_pct < PERDU_PCT && defaites_pct >= 50.0 {
            AvisAttaque::Perdu
        } else {
            AvisAttaque::Serre
        },
    })
}

/// D1110 : le combat d'une flotte contre une infrastructure de ravitaillement (un Superviseur, un fort, une Métropole,
/// la Capitale, un bastion) : la structure, Fortifiée, de `pv` véhicules de référence de santé, et ses tourelles qui la
/// défendent (abattues d'abord). Rend les points d'état qu'elle perd (au plus `degats_max_pct`) et la santé finale
/// (0 à 1) de chaque véhicule armé de la flotte (par numéro de véhicule). Ne change rien : il se rejoue à l'identique à
/// l'arrivée, avec la même graine (instant d'arrivée, rang de la cible, numéro de flotte).
/// D1122 : l'issue d'un combat contre une infrastructure : les points d'état perdus, la santé finale des véhicules de
/// la flotte qui attaque, et celle de chaque flotte en soutien.
pub type IssueInfra = (f64, Vec<(usize, f64)>, Vec<Vec<(usize, f64)>>);

pub fn infrastructure(
    d: &Donnees,
    flotte: &Flotte,
    cible: &crate::superviseurs::CibleInfra,
    quand: (i64, usize),
) -> IssueInfra {
    infrastructure_pertes(d, flotte, cible, quand).0
}

/// D1304 : le même combat, et les escouades de la structure mortes (à 0 %) ; D1431 : ou blessées ; D1463 : et de quoi le
/// rejouer (rien sans véhicule armé).
pub(crate) fn infrastructure_pertes(
    d: &Donnees,
    flotte: &Flotte,
    cible: &crate::superviseurs::CibleInfra,
    (instant, numero): (i64, usize),
) -> (IssueInfra, crate::rations::Pertes, Option<Trace>) {
    let rang = cible.graine;
    let r = &d.flottes.combat.sabotage;
    let mut unites = Vec::new();
    let mut profils = Vec::new();
    let mut sante = Vec::new();
    let mut soute = flotte.reserve();
    let siens = combattants(d, flotte);
    for &i in &siens {
        let v = &flotte.vaisseaux[i];
        unites.push(UniteCombat {
            camp: Camp::Assaillant,
            genre: "tank".into(),
            vaisseau: Some(i),
            modele: Some(v.modele.clone()),
        });
        profils.push(soute.profil(d, v));
        sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
    }
    if siens.is_empty() {
        return ((0.0, Vec::new(), Vec::new()), Default::default(), None);
    }
    let fiche = crate::structures::fiche(d, &cible.sorte);
    let tourelles = if cible.tourelles.is_empty() {
        // D1303 : moins celles que son gérant a rangées au Dépôt.
        let mut t = fiche.map(|f| f.tourelles.clone()).unwrap_or_default();
        t.truncate(t.len().saturating_sub(cible.tourelles_rangees));
        t
    } else {
        cible.tourelles.clone()
    };
    for objet in &tourelles {
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: "tour".into(),
            vaisseau: None,
            modele: None,
        });
        profils.push(profil_tourelle_louee(d, objet));
        sante.push(1.0);
    }
    // D1114 : les escouades de Prédaciens de la structure (un bastion : celles de sa Caserne ; D1121 : aguerries).
    let blesses = cible.blesses.map_or(0.0, |b| b.a(d, instant));
    let mut escouade = profil_escouade_aguerrie(d, cible.combats_escouades, blesses);
    nourrir(d, cible, &mut escouade);
    let premiere_escouade = unites.len();
    for _ in 0..cible.escouades {
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: ESCOUADE.into(),
            vaisseau: None,
            modele: None,
        });
        profils.push(escouade.clone());
        sante.push(1.0 - blesses / 100.0);
    }
    let aides = soutiens(d, cible, &mut unites, &mut profils, &mut sante);
    let structure = unites.len();
    unites.push(UniteCombat {
        camp: Camp::Defenseur,
        genre: "bat".into(),
        vaisseau: None,
        modele: None,
    });
    let mut batiment = Profil::structure(d, &cible.sorte, cible.niveau);
    batiment.contremesures.clone_from(&cible.contremesures);
    profils.push(batiment);
    sante.push(1.0);
    let gardes = [
        "tour".to_string(),
        ESCOUADE.to_string(),
        SOUTIEN.to_string(),
    ];
    let regle = Cible {
        genre: "bat",
        gardes: &gardes,
        gardes_max: 0,
    };
    let (santes, salves) = echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, rang, numero),
        None,
    );
    let fin = santes.last().cloned().unwrap_or_default();
    let perdu = (1.0 - fin.get(structure).copied().unwrap_or(1.0)) * 100.0;
    let vehicules = siens
        .iter()
        .enumerate()
        .map(|(k, &i)| (i, fin.get(k).copied().unwrap_or(1.0)))
        .collect();
    // D1304 : les escouades de la structure à 0 % sont mortes.
    let escouades: Vec<f64> = (premiere_escouade..premiere_escouade + cible.escouades)
        .map(|k| fin.get(k).copied().unwrap_or(1.0))
        .collect();
    let mortes = crate::rations::Pertes::compter(&escouades, instant);
    (
        (
            perdu.min(r.degats_max_pct),
            vehicules,
            sante_soutiens(&aides, &fin),
        ),
        mortes,
        Some((unites, santes, salves)),
    )
}

/// D1122 : le genre des véhicules des flottes en soutien d'une structure (des gardes : on les abat d'abord).
pub(crate) const SOUTIEN: &str = "soutien";

/// D1122 : les flottes en soutien de la structure (`cible.soutiens`) rejoignent ses défenseurs, avec la santé de leurs
/// véhicules ; rend, par flotte, le numéro de chaque véhicule et son rang au combat.
fn soutiens(
    d: &Donnees,
    cible: &crate::superviseurs::CibleInfra,
    unites: &mut Vec<UniteCombat>,
    profils: &mut Vec<Profil>,
    sante: &mut Vec<f64>,
) -> Vec<Vec<(usize, usize)>> {
    cible
        .soutiens
        .iter()
        .map(|flotte| {
            let mut soute = flotte.reserve();
            combattants(d, flotte)
                .into_iter()
                .map(|i| {
                    let v = &flotte.vaisseaux[i];
                    unites.push(UniteCombat {
                        camp: Camp::Defenseur,
                        genre: SOUTIEN.into(),
                        vaisseau: Some(i),
                        modele: Some(v.modele.clone()),
                    });
                    profils.push(soute.profil(d, v));
                    sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
                    (i, unites.len() - 1)
                })
                .collect()
        })
        .collect()
}

/// D1122 : la santé finale (0 à 1) des véhicules de chaque flotte en soutien, par numéro de véhicule.
fn sante_soutiens(aides: &[Vec<(usize, usize)>], fin: &[f64]) -> Vec<Vec<(usize, f64)>> {
    aides
        .iter()
        .map(|f| {
            f.iter()
                .map(|&(i, k)| (i, fin.get(k).copied().unwrap_or(1.0)))
                .collect()
        })
        .collect()
}

/// D1320 : l'issue d'une horde contre une structure : points ôtés, escouades perdues, santé des soutiens, unités de
/// la horde encore debout.
/// D1833 : et le combat à revoir, si une flotte était en soutien.
pub(crate) type IssueStructure = (
    f64,
    crate::rations::Pertes,
    Vec<Vec<(usize, f64)>>,
    usize,
    Option<(Trace, HordeGardee)>,
);

/// D1113 (Preda, 15/12 : « enlève tous les calculs fixes du jeu, les combats doivent se faire avec des flottes ») :
/// une horde de l'Essaim (`unites`) attaque une structure (un bastion, un Superviseur) : un vrai combat contre la
/// structure à son niveau, ses tourelles (si `armee` : un bastion à sec ne tire plus) et ses `gardes` (les Prédaciens
/// de la Caserne d'un bastion). Renvoie les points d'état qu'elle perd, `plafond` au plus.
pub(crate) fn horde_contre_structure(
    d: &Donnees,
    unites_horde: &[(String, usize)],
    cible: &crate::superviseurs::CibleInfra,
    armee: bool,
    instant: i64,
    plafond: f64,
) -> IssueStructure {
    let escouades = cible.escouades;
    let mut unites = Vec::new();
    let mut profils = Vec::new();
    for (genre, n) in unites_horde {
        for _ in 0..*n {
            unites.push(UniteCombat {
                camp: Camp::Assaillant,
                genre: genre.clone(),
                vaisseau: None,
                modele: None,
            });
            profils.push(profil_essaim(d, genre));
        }
    }
    if unites.is_empty() {
        return (0.0, Default::default(), Vec::new(), 0, None);
    }
    let betes = unites.len();
    let tourelles = if !armee {
        Vec::new()
    } else if cible.tourelles.is_empty() {
        let mut t = crate::structures::fiche(d, &cible.sorte)
            .map(|f| f.tourelles.clone())
            .unwrap_or_default();
        t.truncate(t.len().saturating_sub(cible.tourelles_rangees));
        t
    } else {
        cible.tourelles.clone()
    };
    for objet in &tourelles {
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: "tour".into(),
            vaisseau: None,
            modele: None,
        });
        profils.push(profil_tourelle_louee(d, objet));
    }
    let blesses = cible.blesses.map_or(0.0, |b| b.a(d, instant));
    if escouades > 0 {
        let mut escouade = profil_escouade_aguerrie(d, cible.combats_escouades, blesses);
        nourrir(d, cible, &mut escouade);
        for _ in 0..escouades {
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                genre: ESCOUADE.into(),
                vaisseau: None,
                modele: None,
            });
            profils.push(escouade.clone());
        }
    }
    let mut sante: Vec<f64> = unites
        .iter()
        .map(|u| {
            if u.genre == ESCOUADE {
                1.0 - blesses / 100.0
            } else {
                1.0
            }
        })
        .collect();
    let aides = soutiens(d, cible, &mut unites, &mut profils, &mut sante);
    let structure = unites.len();
    unites.push(UniteCombat {
        camp: Camp::Defenseur,
        genre: "bat".into(),
        vaisseau: None,
        modele: None,
    });
    profils.push(Profil::structure(d, &cible.sorte, cible.niveau));
    sante.push(1.0);
    let gardiens = [
        "tour".to_string(),
        ESCOUADE.to_string(),
        SOUTIEN.to_string(),
    ];
    let regle = Cible {
        genre: "bat",
        gardes: &gardiens,
        gardes_max: 0,
    };
    let (santes, salves) = echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, cible.graine, 7_717),
        None,
    );
    let fin = santes.last().cloned().unwrap_or_default();
    // D1115 : les escouades à 0 % sont mortes.
    let escouades: Vec<f64> = unites
        .iter()
        .zip(&fin)
        .filter(|(u, _)| u.genre == ESCOUADE)
        .map(|(_, &h)| h)
        .collect();
    let mortes = crate::rations::Pertes::compter(&escouades, instant);
    // D1320 : les unités de la horde encore debout, qui rentrent à leur couvée.
    let survivantes = unites
        .iter()
        .zip(&fin)
        .filter(|(u, &h)| u.camp == Camp::Assaillant && h > 1e-9)
        .count();
    let soutiens = sante_soutiens(&aides, &fin);
    let vue = (!aides.is_empty()).then(|| condenser(betes, (unites, santes, salves)));
    (
        ((1.0 - fin.get(structure).copied().unwrap_or(1.0)) * 100.0).clamp(0.0, plafond),
        mortes,
        soutiens,
        survivantes,
        vue,
    )
}

/// D1113 : une flotte nettoie un bastion infecté : un vrai combat contre l'infection, une horde d'une couvée de ce
/// niveau et son nid naissant (la structure d'une couvée de niveau 1, sans tourelle). Vrai si la flotte abat le nid ;
/// la santé de chacun de ses véhicules (rang dans la flotte) à la fin.
pub(crate) fn infection(
    d: &Donnees,
    flotte: &Flotte,
    niveau: usize,
    graine: (i64, usize, usize),
) -> (bool, Vec<(usize, f64)>) {
    let (abattu, _, vehicules) = infection_depuis(d, flotte, niveau, graine, 1.0);
    (abattu, vehicules)
}

/// D1181 (Q-K212, Q-K275 : « la prime est partagée selon l'infection enlevée ») : le même combat contre une infection
/// déjà entamée : la horde et le nid entrent à `depart` (de 0 à 1, ce qu'il reste de l'infection). Rend : le nid abattu,
/// ce qu'il reste de l'infection à la fin (la santé moyenne de la horde et du nid ; 0 si le nid est abattu), et la santé
/// de chaque véhicule de la flotte.
/// D1322 (lot L3) : une flotte attaque la garnison d'un bastion infecté (`garnison` : la horde qui l'a pris, restée là) et
/// son nid naissant. Vrai si elle abat le nid ; la santé de chacun de ses véhicules à la fin.
pub(crate) fn infection_garnison(
    d: &Donnees,
    flotte: &Flotte,
    garnison: &[(String, usize)],
    graine: (i64, usize, usize),
) -> (bool, Vec<(usize, f64)>) {
    let (abattu, _, vehicules, _) = assaut_camp(
        d,
        flotte,
        garnison,
        |g| profil_essaim(d, g),
        graine,
        (1.0, 1.0),
    );
    (abattu, vehicules)
}

pub(crate) fn infection_depuis(
    d: &Donnees,
    flotte: &Flotte,
    niveau: usize,
    graine: (i64, usize, usize),
    depart: f64,
) -> (bool, f64, Vec<(usize, f64)>) {
    let horde = horde_vague(d, niveau);
    let (abattu, reste, vehicules, _) = assaut_camp(
        d,
        flotte,
        &horde,
        |g| profil_essaim(d, g),
        graine,
        (depart, depart),
    );
    (abattu, reste, vehicules)
}

/// D1186 (Preda, 18/12, Q-K279 : « oui un vrai combat … juste des camps de bandits à nettoyer proportionnellement au
/// niveau de capacité que peut remporter une colonie ») : une flotte attaque un camp de bandits de ce niveau : ses
/// pillards (`[[combat.bandits]]` de `flottes.toml`) et sa palissade. Vrai si elle abat la palissade ; la santé de
/// chacun de ses véhicules à la fin. D2070 (Preda, 31/12 : « principalement que des units et de temps en temps un ou deux
/// véhicules ») : `camp` tire ses véhicules, les mêmes à chaque assaut de ce camp.
pub(crate) fn bandits(
    d: &Donnees,
    flotte: &Flotte,
    niveau: usize,
    force: f64,
    camp: i64,
    graine: (i64, usize, usize),
) -> (bool, f64, Vec<(usize, f64)>, Trace) {
    let r = &d.flottes.combat;
    let horde: Vec<(String, usize)> = r
        .bandits
        .iter()
        .filter(|g| crate::flottes::tirage(camp, &format!("camp:{}", g.genre), 0) < g.chance_pct)
        .map(|g| (g.genre.clone(), g.nombre_au(niveau)))
        .filter(|(_, n)| *n > 0)
        .collect();
    let profil = |g: &str| profil_fiche(r.bandits.iter().find(|f| f.genre == g));
    let palissade = r.palissade_bandits;
    // D2071 : un camp entamé a perdu des hommes ; ceux qui restent sont valides.
    let debout: Vec<(String, usize)> = horde
        .iter()
        .map(|(g, n)| {
            (
                g.clone(),
                ((*n as f64 * force - 1e-9).ceil() as usize).max(1),
            )
        })
        .collect();
    let depart = (1.0, palissade * force);
    let (abattu, reste, vehicules, trace) = assaut_camp(d, flotte, &debout, profil, graine, depart);
    // La part de ce qu'il a entier : ses pillards et sa palissade ensemble.
    let compte = |h: &[(String, usize)]| h.iter().map(|(_, n)| *n).sum::<usize>() as f64;
    let part = reste * (compte(&debout) + 1.0) / (compte(&horde) + palissade);
    (abattu, part.clamp(0.0, force), vehicules, trace)
}

/// D1875 : une flotte coupe la route d'un fugitif : un seul véhicule de pillard, déjà abîmé (`sante`), sans camp autour.
pub(crate) fn fugitif(
    d: &Donnees,
    flotte: &Flotte,
    niveau: usize,
    sante: f64,
    graine: (i64, usize, usize),
) -> (bool, Vec<(usize, f64)>, Trace) {
    let r = &d.flottes.combat;
    // Le plus lourd que les pillards alignent à ce niveau.
    let Some(genre) = r.bandits.iter().rev().find(|g| g.nombre_au(niveau) > 0) else {
        return (true, Vec::new(), Trace::default());
    };
    let horde = [(genre.genre.clone(), 1)];
    let profil = |_: &str| profil_fiche(Some(genre));
    let (abattu, _, vehicules, trace) =
        assaut_camp(d, flotte, &horde, profil, graine, (sante, 0.0));
    (abattu, vehicules, trace)
}

/// Une flotte contre des défenseurs (`horde` : genre, nombre) et leur structure (la structure d'une couvée de niveau 1 :
/// un nid naissant, ou la palissade d'un camp) ; `depart` : la santé à laquelle entrent les défenseurs, puis la structure.
fn assaut_camp(
    d: &Donnees,
    flotte: &Flotte,
    horde: &[(String, usize)],
    profil: impl Fn(&str) -> Profil,
    (instant, bastion, numero): (i64, usize, usize),
    (depart, structure): (f64, f64),
) -> (bool, f64, Vec<(usize, f64)>, Trace) {
    let depart = depart.clamp(0.01, 1.0);
    let structure = structure.clamp(0.01, 1.0);
    let mut unites = Vec::new();
    let mut profils = Vec::new();
    let mut sante = Vec::new();
    let mut soute = flotte.reserve();
    let siens = combattants(d, flotte);
    for &i in &siens {
        let v = &flotte.vaisseaux[i];
        unites.push(UniteCombat {
            camp: Camp::Assaillant,
            genre: "tank".into(),
            vaisseau: Some(i),
            modele: Some(v.modele.clone()),
        });
        profils.push(soute.profil(d, v));
        sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
    }
    if siens.is_empty() {
        return (false, depart, Vec::new(), Trace::default());
    }
    for (genre, n) in horde {
        for _ in 0..*n {
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                genre: genre.clone(),
                vaisseau: None,
                modele: None,
            });
            profils.push(profil(genre));
            sante.push(depart);
        }
    }
    let nid = unites.len();
    unites.push(UniteCombat {
        camp: Camp::Defenseur,
        genre: "bat".into(),
        vaisseau: None,
        modele: None,
    });
    profils.push(Profil::structure(
        d,
        crate::structures::NID,
        crate::couvees::niveau_structure(d, 1),
    ));
    sante.push(structure);
    let gardes: Vec<String> = horde.iter().map(|(g, _)| g.clone()).collect();
    let regle = Cible {
        genre: "bat",
        gardes: &gardes,
        gardes_max: 0,
    };
    let (santes, salves) = echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, bastion, numero),
        None,
    );
    let fin = santes.last().cloned().unwrap_or_default();
    let vehicules = siens
        .iter()
        .enumerate()
        .map(|(k, &i)| (i, fin.get(k).copied().unwrap_or(1.0)))
        .collect();
    let abattu = fin.get(nid).copied().unwrap_or(1.0) <= 0.0;
    let defenseurs = &fin[siens.len().min(fin.len())..];
    let reste = if abattu || defenseurs.is_empty() {
        0.0
    } else {
        (defenseurs.iter().sum::<f64>() / defenseurs.len() as f64).clamp(0.0, depart)
    };
    (abattu, reste, vehicules, (unites, santes, salves))
}

/// Le profil d'un genre de l'Essaim.
pub(crate) fn profil_essaim(d: &Donnees, genre: &str) -> Profil {
    profil_fiche(d.flottes.combat.essaim.iter().find(|g| g.genre == genre))
}

/// Le profil d'une fiche d'unité (de l'Essaim ou, D1186, des bandits).
fn profil_fiche(fiche: Option<&crate::donnees::GenreEssaim>) -> Profil {
    let mut armes = Vec::new();
    if let Some(g) = fiche {
        crate::armes::cumuler(
            &mut armes,
            Arme {
                puissance: g.puissance,
                attaque: g.attaque,
                contre: g.portee.vise(g.vole),
                concentre: false,
            },
        );
    }
    Profil {
        missiles: Vec::new(),
        contremesures: Vec::new(),
        armes,
        armure: fiche.map_or(Armure::Legere, |g| g.armure),
        blindage: fiche.map_or(0.0, |g| g.blindage),
        vole: fiche.is_some_and(|g| g.vole),
        kamikaze: fiche.is_some_and(|g| g.classe == crate::armes::ClasseEssaim::Kamikaze),
        pv: 1.0,
    }
}

/// Vrai si une unité de ce camp est encore debout.
pub(crate) fn debout(unites: &[UniteCombat], sante: &[f64], camp: Camp) -> bool {
    unites
        .iter()
        .zip(sante)
        .any(|(u, &h)| u.camp == camp && h > 0.0)
}

/// Ce que le défenseur protège : le combat finit quand il tombe. Tant que plus de `gardes_max`
/// de ses `gardes` tiennent, on l'atteint mal.
pub(crate) struct Cible<'a> {
    pub(crate) genre: &'a str,
    pub(crate) gardes: &'a [String],
    pub(crate) gardes_max: usize,
}

/// D1728 (Preda, 24/12 : « si la colonie possède des unités terrestres et des véhicules terrestres, ils doivent être derrière
/// le bouclier ; ils ne prennent pas de dégâts tant que le bouclier est actif ») : tant que la colonie (l'unité `base`) a plus
/// que sa propre santé `sans`, son bouclier dôme tient : ses défenseurs au sol, à l'abri derrière, tirent sans être touchés. Ce
/// qui vole passe au-dessus : on l'atteint toujours. D1847 (Preda, 24/12 : une flotte placée en support par un autre joueur
/// « n'est pas dans le bouclier mais à l'extérieur ») : les unités `dehors` (de la première à celle d'après la dernière) ne
/// sont jamais à l'abri. D1879 (Preda, 26/12 : « les flottes du joueur sur sa colonie sont considérées comme rentrées, elles ne
/// peuvent pas être prises pour cible par un joueur d'une autre planète ») : les unités `rentrees` le sont toujours.
#[derive(Clone, Copy)]
pub(crate) struct Abri {
    pub(crate) base: usize,
    pub(crate) sans: f64,
    pub(crate) dehors: [usize; 2],
    pub(crate) rentrees: [usize; 2],
}

impl Abri {
    /// Vrai si le bouclier couvre l'unité `t` en ce moment.
    pub(crate) fn couvre(
        self,
        unites: &[UniteCombat],
        profils: &[Profil],
        sante: &[f64],
        t: usize,
    ) -> bool {
        (self.rentrees[0]..self.rentrees[1]).contains(&t)
            || t != self.base
                && unites[t].camp == Camp::Defenseur
                && !profils[t].vole
                && !(self.dehors[0]..self.dehors[1]).contains(&t)
                && sante[self.base] > self.sans + 1e-9
    }
}

/// Les salves, jusqu'à ce que l'assaillant ou la cible tombe (au plus `salves_max`) : la santé avant
/// la première salve puis après chacune, et les tirs.
/// La chance de toucher, selon le temps qu'il fait (D810).
pub(crate) fn precision(d: &Donnees, meteo: Option<&crate::dangers::Meteo>) -> f64 {
    d.flottes.combat.precision * (1.0 - meteo.map_or(0.0, |m| m.tirs_pct) / 100.0)
}

pub(crate) fn echanger(
    d: &Donnees,
    unites: &[UniteCombat],
    profils: &[Profil],
    sante: Vec<f64>,
    cible: &Cible,
    hasard: Hasard,
    meteo: Option<&crate::dangers::Meteo>,
) -> (Vec<Vec<f64>>, Vec<Vec<Tir>>) {
    echanger_abrites(d, unites, profils, sante, cible, hasard, meteo, None)
}

/// D1728 : le même échange, contre une colonie dont le bouclier dôme abrite les défenseurs au sol.
#[allow(clippy::too_many_arguments)]
pub(crate) fn echanger_abrites(
    d: &Donnees,
    unites: &[UniteCombat],
    profils: &[Profil],
    sante: Vec<f64>,
    cible: &Cible,
    mut hasard: Hasard,
    meteo: Option<&crate::dangers::Meteo>,
    abri: Option<Abri>,
) -> (Vec<Vec<f64>>, Vec<Vec<Tir>>) {
    let r = &d.flottes.combat;
    let chance = precision(d, meteo);
    let couvert =
        |sante: &[f64], t: usize| abri.is_some_and(|a| a.couvre(unites, profils, sante, t));
    // D982 : les missiles d'assaut partent avant le premier échange.
    let (apres, missiles) = crate::missiles::salve(d, unites, profils, &sante, &mut hasard, abri);
    let mut toutes = vec![sante];
    let mut salves = Vec::new();
    if !missiles.is_empty() {
        toutes.push(apres);
        salves.push(missiles);
    }
    for _ in 0..r.salves_max {
        let avant = toutes.last().cloned().unwrap_or_default();
        let cible_debout = unites.iter().zip(&avant).any(|(u, &h)| {
            // D1420 : sans cible nommée, tout le camp se défend.
            u.camp == Camp::Defenseur
                && (cible.genre.is_empty() || u.genre == cible.genre)
                && h > 0.0
        });
        if !debout(unites, &avant, Camp::Assaillant) || !cible_debout {
            break;
        }
        // À l'abri, un garde ne s'interpose plus : c'est le bouclier qu'on frappe.
        let gardes = (0..unites.len())
            .filter(|&t| {
                avant[t] > 0.0 && cible.gardes.contains(&unites[t].genre) && !couvert(&avant, t)
            })
            .count();
        let mut apres = avant.clone();
        let mut tirs = Vec::new();
        for (de, u) in unites.iter().enumerate() {
            if avant[de] <= 0.0 {
                continue;
            }
            for arme in &profils[de].armes {
                let cibles: Vec<usize> = (0..unites.len())
                    .filter(|&t| {
                        unites[t].camp != u.camp
                            && avant[t] > 0.0
                            && arme.vise(profils[t].vole)
                            && !couvert(&avant, t)
                    })
                    .collect();
                if cibles.is_empty() {
                    continue;
                }
                let poids: Vec<f64> = cibles
                    .iter()
                    .map(|&t| {
                        let m = r.part(arme.attaque, profils[t].armure);
                        let garde = if unites[t].genre == cible.genre && gardes > cible.gardes_max {
                            r.ruche_gardee
                        } else {
                            1.0
                        };
                        m * m * m * garde
                    })
                    .collect();
                let mut s = poids.iter().sum::<f64>() * hasard.suivant();
                let mut j = 0;
                while j + 1 < cibles.len() {
                    s -= poids[j];
                    if s <= 0.0 {
                        break;
                    }
                    j += 1;
                }
                let mut vers = cibles[j];
                // D1548 : le Tir concentré, d'un module de ligne du Périmètre.
                if arme.concentre {
                    vers = concentrer(r, arme, profils, &cibles, &apres).unwrap_or(vers);
                }
                let touche = hasard.suivant() < chance;
                let alea = hasard.suivant();
                let degats = if touche {
                    arme.puissance
                        * r.part(arme.attaque, profils[vers].armure)
                        * (0.7 + 0.6 * alea)
                        * (1.0 - profils[vers].blindage)
                        * r.facteur_degats
                        / profils[vers].pv.max(1e-9)
                } else {
                    0.0
                };
                apres[vers] -= degats;
                // D842 : le kamikaze explose sur sa cible.
                if touche && profils[de].kamikaze {
                    apres[de] = 0.0;
                }
                tirs.push(Tir {
                    de,
                    vers,
                    touche,
                    degats,
                    missile: false,
                    contremesure: None,
                });
            }
        }
        // Plus personne ne peut atteindre personne (D842 : ce qui vole hors de portée) : le combat s'arrête.
        if tirs.is_empty() {
            break;
        }
        for h in &mut apres {
            *h = h.max(0.0);
        }
        toutes.push(apres);
        salves.push(tirs);
    }
    (toutes, salves)
}

/// D1548 : « Tir concentré » : la cible la plus dangereuse encore debout dans cette salve, celle qui est déjà entamée
/// d'abord ; aucune si toutes sont tombées.
fn concentrer(
    r: &crate::donnees::ReglesCombat,
    arme: &Arme,
    profils: &[Profil],
    cibles: &[usize],
    apres: &[f64],
) -> Option<usize> {
    let note = |t: usize| {
        let menace: f64 = profils[t].armes.iter().map(|a| a.puissance).sum();
        let entamee = if apres[t] < 1.0 { 1.0 } else { 0.0 };
        (entamee + menace) * r.part(arme.attaque, profils[t].armure)
    };
    cibles
        .iter()
        .copied()
        .filter(|&t| apres[t] > 0.0)
        .max_by(|&a, &b| note(a).total_cmp(&note(b)).then(b.cmp(&a)))
}

/// Vrai si une unité debout de ce camp peut encore atteindre un ennemi debout (D842).
pub(crate) fn menace(
    unites: &[UniteCombat],
    profils: &[Profil],
    sante: &[f64],
    camp: Camp,
) -> bool {
    (0..unites.len()).any(|de| {
        unites[de].camp == camp
            && sante[de] > 0.0
            && profils[de].armes.iter().any(|arme| {
                (0..unites.len())
                    .any(|t| unites[t].camp != camp && sante[t] > 0.0 && arme.vise(profils[t].vole))
            })
    })
}

/// La ruche debout la plus proche de la base à cet instant : d'où partent les vagues (D607).
pub fn ruche_proche(d: &Donnees, etat: &EtatBase, instant: i64) -> Option<usize> {
    let base = etat.position(d);
    toutes_ruches(d, etat)
        .into_iter()
        .filter(|&i| !repousse(d, etat, i, instant))
        .filter_map(|i| lieu_ruche(d, etat, i).map(|p| (i, crate::trajets::distance(base, p))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// La horde d'une vague : une part de celle de sa couvée, sans la couvée (D607).
pub fn horde_vague(d: &Donnees, niveau: usize) -> Vec<(String, usize)> {
    let part = d.flottes.combat.defense.part_horde;
    horde(d, niveau)
        .into_iter()
        .filter(|(g, _)| g != "ruche")
        .map(|(g, n)| (g, (n as f64 * part - 1e-9).ceil() as usize))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// La vague d'une ruche contre la base : sa horde (sans la ruche) contre la base et ses tourelles, d'un seul bloc (D1454) ; ne change rien à l'état (D607).
pub fn jouer_vague(d: &Donnees, etat: &EtatBase, ruche: usize, instant: i64) -> Combat {
    let horde = horde_vague(d, niveau_ruche(d, etat, ruche, instant));
    jouer_horde(d, etat, ruche, &horde, instant)
}

/// D896 : une horde donnée (ses unités) contre la base, comme une vague.
pub fn jouer_horde(
    d: &Donnees,
    etat: &EtatBase,
    ruche: usize,
    horde: &[(String, usize)],
    instant: i64,
) -> Combat {
    let r = &d.flottes.combat;
    let mut unites = Vec::new();
    let mut profils = Vec::new();
    let niveau = niveau_ruche(d, etat, ruche, instant);
    for (genre, n) in horde.iter().cloned() {
        for _ in 0..n {
            unites.push(UniteCombat {
                camp: Camp::Assaillant,
                genre: genre.clone(),
                vaisseau: None,
                modele: None,
            });
            profils.push(profil_essaim(d, &genre));
        }
    }
    // Un Périmètre corrompu (D694) : ses tourelles ne tirent plus.
    let tourelles: &[String] = if etat.corrompu(crate::types::IdBatiment::Perimetre) {
        &[]
    } else {
        &etat.tourelles
    };
    let mut stock = munitions_perimetre(etat);
    let mut tours = profils_tourelles(d, etat, tourelles, &mut stock);
    // D1548 : les modules de tir des lignes.
    crate::perimetre::regler(d, etat, &mut tours);
    // D986 : les tourelles louées à Open Security, armées par l'enseigne.
    tours.extend(
        crate::locations::tourelles(etat, instant)
            .iter()
            .map(|objet| profil_tourelle_louee(d, objet)),
    );
    let nombre = tours.len();
    let attaques = attaques(&tours);
    // Les gardes d'Open Security en poste (D647).
    for _ in 0..crate::securite::en_poste(etat, instant) {
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: "garde".into(),
            vaisseau: None,
            modele: None,
        });
        profils.push(profil_garde(d));
    }
    unites.push(UniteCombat {
        camp: Camp::Defenseur,
        genre: "bat".into(),
        vaisseau: None,
        modele: None,
    });
    // D1112 : la colonie, au modèle commun des structures, à son niveau (celui de la base) et dans son état.
    let mut colonie = Profil::structure(d, crate::structures::COLONIE, etat.niveau_base());
    colonie.souder(d, tours, 1.0);
    if !tourelles.is_empty() {
        colonie.pv /= crate::perimetre::recu(d, etat);
    }
    // D1339 : les missiles de son Lance-missiles partent au début du combat. Une horde n'en tire pas : le système
    // contre-mesure du Périmètre (D1817) n'a rien à y faire.
    colonie.missiles = crate::missiles::colonie::arsenal(d, etat);
    profils.push(colonie);
    let gardes = ["garde".to_string()];
    let regle = Cible {
        genre: "bat",
        gardes: &gardes,
        gardes_max: 0,
    };
    let avant = crate::raids::etat_base_pct(etat) / 100.0;
    let mut sante = vec![1.0; unites.len()];
    let devant = crate::dome::devant(etat);
    if let Some(s) = sante.last_mut() {
        *s = avant + devant;
    }
    let meteo = crate::dangers::meteo(d, etat.position(d), instant);
    let abri = Abri {
        base: unites.len() - 1,
        sans: avant,
        dehors: [0, 0],
        rentrees: [0, 0],
    };
    let (mut sante, salves) = echanger_abrites(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, ruche, 255),
        meteo.as_ref(),
        Some(abri),
    );
    let fin = sante.last().cloned().unwrap_or_default();
    let base = fin.last().copied().unwrap_or(avant + devant);
    crate::dome::sans_bouclier(&mut sante, devant);
    // D1112 : la colonie perd ce que le combat lui ôte (comme dans un raid), au plus degats_max_pct par vague. D974 : le
    // bouclier dôme allumé prend les dégâts avant la base, tant qu'il a des PV.
    let brut = ((avant + devant - base).max(0.0) * 100.0).min(r.defense.degats_max_pct);
    let bouclier_pct = crate::dome::absorbe(etat, brut);
    let degats_pct = brut - bouclier_pct;
    // D842 : plus rien de la horde ne peut l'atteindre (ce qui vole et ne frappe que dans les airs passe au-dessus).
    let nette = base > 0.0 && !menace(&unites, &profils, &fin, Camp::Assaillant);
    let horde: usize = horde.iter().map(|(_, n)| *n).sum();
    let tombees = (0..horde).filter(|&i| fin[i] <= 1e-9).count();
    let repoussee = nette
        || (base > 0.0
            && (degats_pct < r.defense.tenue_degats_pct
                || tombees as f64 >= r.defense.tenue_part * horde as f64));
    Combat {
        instant,
        ruche,
        niveau,
        flotte: 0,
        flotte_detruite: false,
        ruche_detruite: false,
        lieu: lieu_ruche(d, etat, ruche),
        defense: Some(Defense {
            repoussee,
            nette,
            degats_pct,
            corrompus: Vec::new(),
            bouclier_pct,
            bouclier: crate::dome::au_combat(d, etat),
            tourelles: nombre,
            attaques,
            biomasse_kg: 0.0,
            tutoriel: false,
            toxine: None,
        }),
        raid: None,
        interception: None,
        train: None,
        camp: None,
        horde: None,
        structure: None,
        meteo,
        modeles: Vec::new(),
        tranchees: None,
        unites,
        sante,
        salves,
    }
}

/// La horde a atteint la base : elle prend des bâtiments (D694). Ils tombent à 0 % et ne fonctionnent
/// plus ; aucun n'est détruit. Elle choisit parmi les bâtiments construits et pas encore pris, au
/// hasard (le même pour une même vague). Rend ceux qu'elle a pris.
pub fn corrompre(
    d: &Donnees,
    etat: &mut EtatBase,
    ruche: usize,
    instant: i64,
) -> Vec<crate::types::IdBatiment> {
    let regles = &d.flottes.combat.defense;
    let mut pris = Vec::new();
    let mut hasard = Hasard::nouveau(instant, ruche, 254);
    for _ in 0..regles.corrompus_par_vague {
        let libres: Vec<crate::types::IdBatiment> = regles
            .corruptibles
            .iter()
            .copied()
            .filter(|id| etat.niveau(*id) > 0 && !etat.corrompu(*id))
            .collect();
        if libres.is_empty() {
            break;
        }
        let choisi =
            libres[((hasard.suivant() * libres.len() as f64) as usize).min(libres.len() - 1)];
        if let Some(b) = etat.batiments.get_mut(&choisi) {
            b.corrompu = true;
            b.integrite = 0.0;
        }
        pris.push(choisi);
    }
    pris
}

/// D1437 : ce que la défense de la base vaut contre la vague annoncée, joué à blanc `TIRAGES` fois.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EstimationVague {
    /// La part des tirages où la vague est repoussée.
    pub repoussee_pct: f64,
    /// L'état que la base perd, en moyenne (points).
    pub degats_pct: f64,
    /// D1793 : la part où plus rien ne la menace à la fin (la mesure des hordes, pas ce que voit le joueur).
    #[serde(skip)]
    #[ts(skip)]
    pub nette_pct: f64,
}

/// D1437 : les chances de la base contre sa vague, avec ce qui la défendra encore à son arrivée. Aucune sans vague, ou si sa
/// ruche est tombée. Les tirages évitent l'heure d'arrivée, dont le vrai combat est tiré : des chances, jamais l'issue.
pub fn estimer_vague(d: &Donnees, etat: &EtatBase) -> Option<EstimationVague> {
    let vague = etat.vague.as_ref()?;
    if repousse(d, etat, vague.ruche, vague.arrivee) {
        return None;
    }
    let horde = if vague.unites.is_empty() {
        horde_vague(d, niveau_ruche(d, etat, vague.ruche, vague.arrivee))
    } else {
        vague.unites.clone()
    };
    Some(estimer_horde(
        d,
        etat,
        vague.ruche,
        &horde,
        vague.arrivee,
        TIRAGES,
    ))
}

/// Les chances de la base contre cette horde, sur `tirages` combats joués à blanc avant l'heure `arrivee`.
pub(crate) fn estimer_horde(
    d: &Donnees,
    etat: &EtatBase,
    ruche: usize,
    horde: &[(String, usize)],
    arrivee: i64,
    tirages: usize,
) -> EstimationVague {
    let (mut repoussees, mut nettes, mut degats) = (0, 0, 0.0);
    let vague = etat.vague.as_ref().filter(|v| v.ruche == ruche);
    let depuis = vague.and_then(|v| v.depuis);
    // D2061 : une bataille de tranchées est longue à calculer : quelques-unes suffisent.
    let ouvertes = etat.tranchees.ouvertes;
    let tirages = if ouvertes {
        tirages.min(d.tranchees.horde.tirages)
    } else {
        tirages
    };
    for k in 1..=tirages {
        let instant = arrivee - k as i64;
        let combat = if ouvertes {
            crate::tranchees::assaut::jouer_horde(d, etat, ruche, horde, instant, depuis).0
        } else {
            jouer_horde(d, etat, ruche, horde, instant)
        };
        if let Some(x) = combat.defense {
            repoussees += usize::from(x.repoussee);
            nettes += usize::from(x.nette);
            degats += x.degats_pct;
        }
    }
    let n = tirages.max(1) as f64;
    EstimationVague {
        repoussee_pct: repoussees as f64 / n * 100.0,
        degats_pct: degats / n,
        nette_pct: nettes as f64 / n * 100.0,
    }
}

/// La vague arrive : si sa ruche a été détruite entre-temps, elle ne vient pas ; sinon le combat, et
/// les dégâts généraux de la base montent (D531). D896 : la suivante viendra d'une horde que le serveur lance.
pub fn arrivee_vague(d: &Donnees, etat: &mut EtatBase) {
    let Some(vague) = etat.vague.take() else {
        return;
    };
    if !repousse(d, etat, vague.ruche, vague.arrivee) {
        // D2061 : hors de la prise en main, la horde passe par les tranchées.
        let dehors = etat.tranchees.ouvertes && !vague.tutoriel;
        let mut issue = None;
        let mut combat = if dehors {
            let unites = if vague.unites.is_empty() {
                horde_vague(d, niveau_ruche(d, etat, vague.ruche, vague.arrivee))
            } else {
                vague.unites.clone()
            };
            let (combat, i) = crate::tranchees::assaut::jouer_horde(
                d,
                etat,
                vague.ruche,
                &unites,
                vague.arrivee,
                vague.depuis,
            );
            issue = Some(i);
            combat
        } else if vague.unites.is_empty() {
            jouer_vague(d, etat, vague.ruche, vague.arrivee)
        } else {
            jouer_horde(d, etat, vague.ruche, &vague.unites, vague.arrivee)
        };
        // D1320 : les unités de la horde encore debout rentreront à leur couvée (le serveur les lui rend).
        if !vague.unites.is_empty() && !vague.tutoriel {
            let fin = combat.sante.last().cloned().unwrap_or_default();
            let debout = combat
                .unites
                .iter()
                .zip(&fin)
                .filter(|(u, &h)| u.camp == Camp::Assaillant && h > 1e-9)
                .count();
            let parties = crate::hordes::total(&vague.unites) as f64;
            etat.survivantes_hordes
                .push((vague.ruche, vague.arrivee, parties, debout as f64));
        }
        if let (Some(i), Some(s)) = (&issue, &combat.tranchees) {
            crate::tranchees::assaut::appliquer(d, etat, i, s, vague.arrivee);
        } else if !etat.corrompu(crate::types::IdBatiment::Perimetre) {
            consommer_tourelles(d, etat);
        }
        // D1339 : les missiles tirés par le Lance-missiles de la colonie. D2061 : contre une horde dans les tranchées, il se tait.
        if issue.is_none() {
            crate::missiles::colonie::depenser(d, etat, &combat);
        }
        // D1426 : la biomasse des unités tuées, dans la place libre de l'Entrepôt (pas pendant la prise en main).
        let tuees = crate::restes::biomasse_kg(d, &combat, Camp::Assaillant);
        let biomasse = if etat.tutoriel >= crate::etat::TUTO_LIBRE {
            let restes = [(crate::restes::BIOMASSE.to_string(), tuees)].into();
            crate::restes::a_l_entrepot(d, etat, &restes).values().sum()
        } else {
            0.0
        };
        if let Some(defense) = combat.defense.as_mut() {
            defense.tutoriel = vague.tutoriel;
            defense.toxine = vague.toxine.clone();
            defense.biomasse_kg = biomasse;
            etat.degats_pct = (etat.degats_pct + defense.degats_pct).min(100.0);
            etat.bouclier_pv = (etat.bouclier_pv - defense.bouclier_pct).max(0.0);
            crate::perimetre::user(d, etat);
            // La horde qui atteint la base prend des bâtiments (D694). D1127 : seulement si la colonie tombe à 0 %.
            if !defense.repoussee && etat.degats_pct >= 100.0 - 1e-9 {
                defense.corrompus = corrompre(d, etat, vague.ruche, vague.arrivee);
            }
            let issue = crate::journal::Evenement::Vague {
                repoussee: defense.repoussee,
                degats_pct: defense.degats_pct,
                corrompus: defense.corrompus.clone(),
                biomasse_kg: biomasse,
            };
            let repoussee = defense.repoussee;
            crate::journal::noter(etat, vague.arrivee, issue);
            // D1748 : Sous cloche, une vague repoussée derrière un bouclier allumé et chargé.
            if defense.nette && defense.bouclier.is_some() && !vague.tutoriel {
                crate::capitale::accorder(d, etat, "sous_cloche", vague.arrivee);
            }
            // D1588 : la horde d'un nid réveillé par la toxine : l'étape est faite si elle est repoussée.
            if let Some(toxine) = &vague.toxine {
                crate::toxine::conclure(d, etat, toxine, repoussee, vague.arrivee);
            }
        }
        garder(d, etat, combat, Camp::Defenseur);
    } else {
        let arretee = crate::journal::Evenement::VagueArretee { ruche: vague.ruche };
        crate::journal::noter(etat, vague.arrivee, arretee);
    }
}

/// Pour les essais : chaque véhicule ou escouade sans arme en reçoit une que son châssis porte, et la soute des munitions.
#[cfg(test)]
pub(crate) fn armer_essai(d: &Donnees, f: &mut Flotte) {
    for v in &mut f.vaisseaux {
        if v.arme(d) {
            continue;
        }
        let (place, sorte) = if v.est_unite(d) {
            (crate::flottes::ARMEMENT, "arme")
        } else {
            ("veh_combat", "tourelle")
        };
        if !v.equipements.iter().any(|e| e == place) {
            v.equipements.push(place.into());
        }
        let arme = ["normale", "percante", "magique", "siege"]
            .iter()
            .map(|t| format!("{sorte}_{t}_1"))
            .find(|a| v.porte(d, a))
            .expect("une arme que porte ce châssis");
        v.contenus
            .entry(place.into())
            .or_default()
            .insert(arme, 1.0);
    }
    for t in ["normale", "percante", "magique", "siege"] {
        *f.soute.entry(format!("munitions_{t}")).or_default() += 100.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::Vaisseau;

    /// Une flotte de `n` véhicules terrestres, chacun avec `tourelles` tourelles.
    fn flotte(n: usize, tourelles: usize) -> Flotte {
        let d = donnees();
        let mut f = Flotte::vide([0.0, 0.0]);
        for _ in 0..n {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.equipements.push("veh_combat".into());
            if tourelles > 0 {
                v.contenus.insert(
                    "veh_combat".into(),
                    [(crate::armes::VIEUX_STOCK.to_string(), tourelles as f64)].into(),
                );
            }
            f.vaisseaux.push(v);
        }
        // D862 : leurs munitions.
        f.soute.insert("munitions_magique".into(), 1_000.0);
        f
    }

    /// D842 : au corps à corps on ne frappe qu'à sa hauteur ; le kamikaze explose en touchant.
    #[test]
    fn les_unites_de_l_essaim() {
        use crate::armes::Contre;
        let d = donnees();
        let vise = |genre: &str| profil_essaim(d, genre).armes[0].contre.clone();
        assert_eq!(vise("gru"), [Contre::Sol]);
        assert_eq!(vise("gru_aile"), [Contre::Air]);
        assert_eq!(vise("cra_aile"), [Contre::Sol, Contre::Air]);
        assert!(profil_essaim(d, "vermine").vole && profil_essaim(d, "vermine").kamikaze);
        // Des chancres dès le niveau 2 : chacun qui touche tombe aussitôt.
        assert!(horde(d, crate::couvees::niveau_min())
            .iter()
            .all(|(g, _)| g != "chancre"));
        let mut explosions = 0;
        for k in 0..10 {
            let c = jouer(d, &flotte(3, 2), 0, 0, 10, 1.0, 1, 1_000 + k * 7919);
            for (i, salve) in c.salves.iter().enumerate() {
                for tir in salve
                    .iter()
                    .filter(|t| t.touche && c.unites[t.de].genre == "chancre")
                {
                    assert_eq!(c.sante[i + 1][tir.de], 0.0);
                    explosions += 1;
                }
            }
        }
        assert!(explosions > 0);
    }

    /// D1432 : l'estimation compte les défenseurs que le combat emploie, et son avis suit la force de la flotte.
    #[test]
    fn l_estimation_d_une_attaque_vient_du_combat() {
        let d = donnees();
        let mut etat = EtatBase::neuve(1_000);
        let ruche = 0;
        let lieu = lieu_ruche(d, &etat, ruche).unwrap();
        let poser = |etat: &mut EtatBase, n: usize, sante: f64, tourelles: usize| {
            let mut f = flotte(n, 2);
            f.position = lieu;
            etat.flottes = vec![f];
            etat.couvees.insert(
                ruche,
                Couvee {
                    nee_le: 1_000,
                    sante,
                    point: None,
                    essaim: None,
                    gestion: None,
                    garde: None,
                    tourelles: Some(tourelles),
                    detruite: false,
                },
            );
        };
        // Un seul véhicule contre une couvée entière et ses tourelles : perdu d'avance, et l'état ne change pas.
        poser(&mut etat, 1, 1.0, 99);
        let avant = etat.clone();
        let faible = estimer(d, &etat, 0, ruche, 1_000).unwrap();
        assert_eq!(etat, avant);
        assert_eq!(faible.avis, AvisAttaque::Perdu, "{faible:?}");
        assert_eq!(faible.vehicules, 1);
        assert!(
            faible.perdus > 0.5 && faible.pv < faible.pv_ennemis,
            "{faible:?}"
        );
        // Les mêmes défenseurs que le vrai combat, tourelles vivantes comprises.
        livrer(d, &mut etat, 0, ruche, 1_000);
        let combat = etat.combats.last().unwrap();
        let compte = |genre: &str| combat.unites.iter().filter(|u| u.genre == genre).count();
        assert!(compte("aiguillon") + compte("sporuleur") > 0);
        for (genre, n) in &faible.ennemis {
            assert_eq!(*n, compte(genre), "{genre}");
        }
        assert_eq!(
            faible.ennemis.iter().map(|(_, n)| n).sum::<usize>() + 1,
            combat.unites.len()
        );
        // Une grosse flotte contre une couvée presque morte : favorable.
        poser(&mut etat, 8, 0.01, 0);
        let forte = estimer(d, &etat, 0, ruche, 1_000).unwrap();
        assert_eq!(forte.avis, AvisAttaque::Favorable, "{forte:?}");
        assert!(forte.victoires_pct > faible.victoires_pct);
        // Sans personne pour se battre, on voit quand même qui est en face ; ruche détruite, plus rien à estimer.
        etat.flottes[0].vaisseaux.clear();
        let vide = estimer(d, &etat, 0, ruche, 1_000).unwrap();
        assert_eq!((vide.vehicules, vide.avis), (0, AvisAttaque::Perdu));
        assert!(!vide.ennemis.is_empty());
        etat.ruches_detruites.insert(ruche, 1_000);
        assert_eq!(estimer(d, &etat, 0, ruche, 1_000), None);
    }

    #[test]
    fn equilibre_contre_les_ruches() {
        let d = donnees();
        for (n, t) in [(1, 1), (1, 2), (2, 2), (3, 2)] {
            for ruche in 0..3 {
                let mut gagne = 0;
                let essais = 20;
                for k in 0..essais {
                    let c = jouer(
                        d,
                        &flotte(n, t),
                        0,
                        ruche,
                        1 + ruche,
                        1.0,
                        1,
                        1_000 + k * 7919,
                    );
                    gagne += usize::from(c.ruche_detruite);
                }
                println!(
                    "{n} véhicule(s) × {t} tourelle(s), ruche niveau {} : {gagne}/{essais}",
                    1 + ruche
                );
            }
        }
    }

    #[test]
    fn equilibre_des_vagues_contre_la_base() {
        let d = donnees();
        for tourelles in [0, 3, 4, 6, 9] {
            for ruche in 0..3 {
                let mut etat = EtatBase::neuve(0);
                etat.tourelles = vec![crate::armes::VIEUX_STOCK.to_string(); tourelles];
                let (mut repoussees, mut degats) = (0, 0.0);
                let essais = 20;
                for k in 0..essais {
                    let c = jouer_vague(d, &etat, ruche, 1_000 + k * 7919);
                    let issue = c.defense.unwrap();
                    repoussees += usize::from(issue.repoussee);
                    degats += issue.degats_pct;
                }
                println!(
                    "{tourelles} tourelle(s), ruche niveau {} : {repoussees}/{essais} repoussées, {:.1} % de dégâts en moyenne",
                    niveau_ruche(d, &etat, ruche, 1_000),
                    degats / essais as f64
                );
            }
        }
    }

    /// D1454 : le banc des hordes à la mesure du colon : leur force, combien sont repoussées, ce que chacune ôte.
    #[test]
    #[ignore]
    fn banc_des_hordes_a_sa_mesure() {
        let d = donnees();
        let (depart, t) = crate::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
        let places = |n: u32| d.production.perimetre.places(n);
        let mut cas = vec![(0, "tourelle_magique_0", 3)];
        for n in [0, 5, 10, 20, 30, 50] {
            let objet = if n < 8 {
                "tourelle_normale_1"
            } else {
                "tourelle_normale_2"
            };
            cas.extend([
                (n, objet, 0),
                (n, objet, places(n) / 2),
                (n, objet, places(n)),
            ]);
        }
        for (niveau, objet, nombre) in cas {
            let mut etat = depart.clone();
            etat.vague = None;
            if niveau > 0 {
                for b in etat.batiments.values_mut() {
                    b.niveau = niveau;
                }
            }
            etat.tourelles = vec![objet.to_string(); nombre];
            for f in ["magique", "normale"] {
                etat.ajouter(&format!("perimetre:munitions_{f}"), 3_000.0);
            }
            let (mut force, mut tenues, mut degats) = (0.0, 0, 0.0);
            for k in 0..20 {
                let i = t + 40 * 86_400 + k * 7_919;
                let melange = crate::hordes::unites(d, 18, false);
                let horde = crate::hordes::a_sa_mesure(d, &etat, &melange, i);
                force += crate::hordes::force(d, &horde);
                let x = jouer_horde(d, &etat, 0, &horde, i + 9_000).defense.unwrap();
                tenues += usize::from(x.repoussee);
                degats += x.degats_pct + x.bouclier_pct;
            }
            println!(
                "niveau {:>3}, {nombre:>2} × {objet} : force {:>6.1}, {tenues}/20 repoussées, {:.2} % par horde",
                etat.niveau_base(),
                force / 20.0,
                degats / 20.0
            );
        }
    }

    /// D1454 : la base et ses tourelles ne font qu'un : rien d'autre à viser, chaque tourelle la rend plus solide, et toutes
    /// tirent jusqu'à la dernière salve.
    #[test]
    fn la_base_et_ses_tourelles_ne_font_qu_un() {
        let d = donnees();
        let combat = |n: usize| {
            let mut etat = EtatBase::neuve(0);
            etat.tourelles = vec!["tourelle_normale_1".to_string(); n];
            etat.ajouter("perimetre:munitions_normale", 3_000.0);
            jouer_horde(d, &etat, 0, &[("cra".into(), 12), ("beh".into(), 4)], 4_242)
        };
        let c = combat(4);
        assert_eq!(c.defense.as_ref().unwrap().tourelles, 4);
        assert!(c.unites.iter().all(|u| u.genre != "tour"));
        let bat = c.unites.len() - 1;
        for (s, tirs) in c.sante.iter().zip(&c.salves) {
            if s[bat] > 0.0 {
                assert!(tirs.iter().filter(|t| t.de == bat).count() >= 4);
            }
        }
        // Un même coup l'entame moins avec des tourelles (elle est plus solide).
        let coup = |c: &Combat| {
            let bat = c.unites.len() - 1;
            1.0 - c.sante[1][bat]
        };
        assert!(coup(&c) < coup(&combat(0)));
    }

    /// D627, D974 : le bouclier dôme allumé prend les dégâts d'une vague avant la base, tant qu'il a des PV (ceux de
    /// ses générateurs) ; il consomme ce que consomment ses générateurs et se recharge allumé.
    #[test]
    fn le_bouclier_amortit_la_vague() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        assert_eq!(etat.dome, vec!["gen_bouclier_1".to_string()]);
        let sans = jouer_vague(d, &etat, 0, 4_242).defense.unwrap().degats_pct;
        assert!(sans > 0.0);
        let avant = crate::bilan::calculer_avec(d, &etat).consommation_mw
            [&crate::types::IdBatiment::Perimetre];
        crate::actions::jouer_avec(
            d,
            &mut etat,
            &crate::actions::Action::Bouclier { actif: true },
            0,
        )
        .unwrap();
        assert!(etat.bouclier);
        // Allumé mais vide : rien n'est arrêté ; il se recharge.
        assert_eq!(
            jouer_vague(d, &etat, 0, 4_242).defense.unwrap().degats_pct,
            sans
        );
        crate::dome::recharger(d, &mut etat, 100.0);
        let max = crate::dome::pv_max(d, &etat);
        assert!(max > 0.0 && (etat.bouclier_pv - max).abs() < 1e-9);
        let defense = jouer_vague(d, &etat, 0, 4_242).defense.unwrap();
        assert!((defense.bouclier_pct - sans.min(max)).abs() < 1e-9);
        // D1445 : le replay sait combien le bouclier avait au début.
        assert_eq!(defense.bouclier, Some((max, max)));
        assert!((defense.degats_pct - (sans - sans.min(max))).abs() < 1e-9);
        // D1454 : une base presque à terre ne tombe pas derrière un bouclier plein.
        let mut basse = etat.clone();
        basse.degats_pct = 99.0;
        let tenue = jouer_vague(d, &basse, 0, 4_242).defense.unwrap();
        assert!(tenue.bouclier_pct > 1.0 && tenue.degats_pct < 1e-9);
        let apres = crate::bilan::calculer_avec(d, &etat).consommation_mw
            [&crate::types::IdBatiment::Perimetre];
        assert!((apres - avant - crate::dome::mw(d, &etat)).abs() < 1e-9);
        // Un second générateur : plus de PV, plus de consommation.
        etat.ajouter("gen_bouclier_2", 1.0);
        crate::actions::jouer_avec(
            d,
            &mut etat,
            &crate::actions::Action::PoserGenerateur {
                objet: "gen_bouclier_2".into(),
            },
            0,
        )
        .unwrap();
        assert!(crate::dome::pv_max(d, &etat) > max);
    }

    /// D1748 : Sous cloche, une vague repoussée derrière un bouclier allumé et chargé, pas derrière un bouclier éteint.
    #[test]
    fn une_vague_repoussee_derriere_le_bouclier_vaut_sous_cloche() {
        let d = donnees();
        let badge = |bouclier: bool, tourelles: usize| {
            let mut etat = EtatBase::neuve(0);
            etat.tutoriel = crate::etat::TUTO_LIBRE;
            crate::temps::avancer_avec(d, &mut etat, 4_990);
            etat.bouclier = bouclier;
            etat.dome = vec!["gen_bouclier_1".into()];
            etat.bouclier_pv = crate::dome::pv_max(d, &etat);
            etat.tourelles = vec![crate::armes::VIEUX_STOCK.to_string(); tourelles];
            etat.ajouter("perimetre:munitions_magique", 1_000.0);
            etat.vague = Some(Vague {
                ruche: 0,
                arrivee: 5_000,
                unites: vec![(crate::hordes::unites(d, 1, false)[0].0.clone(), 1)],
                aerienne: false,
                tutoriel: false,
                toxine: None,
                depuis: None,
            });
            arrivee_vague(d, &mut etat);
            let repoussee = etat
                .combats
                .last()
                .unwrap()
                .defense
                .as_ref()
                .unwrap()
                .repoussee;
            let tenu = etat.hauts_faits.iter().any(|h| h.id == "sous_cloche");
            (repoussee, tenu)
        };
        assert_eq!(badge(true, 6), (true, true));
        assert_eq!(badge(false, 6), (true, false));
        // D2061 : sans tourelle ni piège, rien n'arrête la horde : le bouclier finit par tomber.
        assert_eq!(badge(true, 0), (false, false));
    }

    /// D1437 : sans vague, rien à estimer ; avec des gardes en poste à son arrivée, la base fait au moins aussi bien, et
    /// l'estimation ne change rien à l'état.
    #[test]
    fn les_chances_contre_la_vague() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        assert!(estimer_vague(d, &etat).is_none());
        etat.vague = Some(Vague {
            ruche: 0,
            arrivee: 5_000,
            unites: crate::hordes::unites(d, 2, false),
            aerienne: false,
            tutoriel: false,
            toxine: None,
            depuis: None,
        });
        let avant = etat.clone();
        let nue = estimer_vague(d, &etat).unwrap();
        assert_eq!(etat, avant);
        let poster = |etat: &mut EtatBase, fin| {
            etat.securite = Some(crate::securite::Gardes { gardes: 5, fin });
        };
        // Un contrat fini avant l'arrivée ne compte pas.
        poster(&mut etat, 4_000);
        assert_eq!(estimer_vague(d, &etat), Some(nue));
        poster(&mut etat, 9_000);
        let gardee = estimer_vague(d, &etat).unwrap();
        assert!(gardee.repoussee_pct >= nue.repoussee_pct);
        assert!(gardee.degats_pct < nue.degats_pct, "{gardee:?} {nue:?}");
    }

    /// D607, D896 : la vague (une horde lancée par le serveur) arrive et frappe la base ; détruire sa ruche avant
    /// l'arrivée l'arrête. Le moteur ne prévoit plus de vague tout seul.
    #[test]
    fn la_vague_arrive_ou_s_arrete() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.batiments
            .get_mut(&crate::types::IdBatiment::Foreuse)
            .unwrap()
            .niveau = 1;
        crate::temps::avancer_avec(d, &mut etat, 10);
        assert!(etat.vague.is_none(), "le serveur lance les hordes");
        let horde = crate::hordes::unites(d, 2, false);
        etat.vague = Some(Vague {
            ruche: 0,
            arrivee: 5_000,
            unites: horde.clone(),
            aerienne: false,
            tutoriel: false,
            toxine: None,
            depuis: None,
        });
        // D1127 : la colonie est déjà presque à 0 %, la vague l'y fait tomber.
        crate::temps::avancer_avec(d, &mut etat, 4_990);
        etat.degats_pct = 99.99;
        // Sans tourelle, la horde atteint la base.
        crate::temps::avancer_avec(d, &mut etat, 5_060);
        let c = etat.combats.last().expect("la vague a frappé");
        let assaillants = c
            .unites
            .iter()
            .filter(|u| u.camp == Camp::Assaillant)
            .count();
        assert_eq!(assaillants, horde.iter().map(|(_, n)| n).sum::<usize>());
        assert!(c
            .defense
            .as_ref()
            .is_some_and(|x| !x.repoussee && x.degats_pct > 0.0));
        assert!(etat.degats_pct > 0.0);
        // D1320 : les unités de la horde encore debout sont notées pour rentrer à leur couvée.
        let debout = c
            .unites
            .iter()
            .zip(c.sante.last().unwrap())
            .filter(|(u, &h)| u.camp == Camp::Assaillant && h > 1e-9)
            .count() as f64;
        assert_eq!(
            etat.survivantes_hordes,
            vec![(0, 5_000, assaillants as f64, debout)]
        );
        assert!(debout > 0.0);
        // D694, D1127 : la colonie à 0 %, elle infeste un bâtiment, qui reste à 0 % et ne tourne plus.
        let pris = c.defense.as_ref().unwrap().corrompus.clone();
        assert_eq!(pris.len(), 1);
        assert!(etat.corrompu(pris[0]) && !etat.connecte(pris[0]));
        assert!(d.flottes.combat.defense.corruptibles.contains(&pris[0]));
        assert!(etat.vague.is_none());
        // Sa ruche détruite avant qu'elle arrive : pas de combat.
        etat.vague = Some(Vague {
            ruche: 0,
            arrivee: 9_000,
            unites: horde,
            aerienne: false,
            tutoriel: false,
            toxine: None,
            depuis: None,
        });
        etat.ruches_detruites.insert(0, 8_990);
        let avant = etat.combats.len();
        crate::temps::avancer_avec(d, &mut etat, 9_060);
        assert_eq!(etat.combats.len(), avant);
    }

    /// D1322 (lot L3) : détruite pour le serveur, une couvée ne repousse plus d'elle-même : elle attend un essaimage.
    #[test]
    fn une_couvee_detruite_attend_un_essaimage() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.ruches_detruites.insert(2, 1_000);
        let apres = 1_000 + d.flottes.combat.repousse_s + 10;
        assert!(!repousse(d, &etat, 2, apres), "sans le serveur : repoussée");
        etat.couvees.insert(
            2,
            Couvee {
                nee_le: 0,
                sante: 1.0,
                point: None,
                essaim: None,
                gestion: None,
                garde: None,
                tourelles: None,
                detruite: true,
            },
        );
        assert!(repousse(d, &etat, 2, apres));
        assert!(repousse(d, &etat, 2, apres + 365 * 86_400));
    }

    /// D1322 : la garnison d'un bastion infecté : une poignée se nettoie, une masse non.
    #[test]
    fn la_garnison_d_un_bastion_se_nettoie() {
        let d = donnees();
        let f = flotte(2, 2);
        let petite = vec![("gru".to_string(), 1)];
        let masse = vec![("gru".to_string(), 2_000)];
        assert!(infection_garnison(d, &f, &petite, (1, 0, 0)).0);
        assert!(!infection_garnison(d, &f, &masse, (1, 0, 0)).0);
    }

    /// D1321 (lot L2) : la garde d'une couvée est prise sur son stock, ses tourelles sont celles qu'elle a debout.
    #[test]
    fn la_garde_vient_du_stock() {
        let d = donnees();
        let f = flotte(2, 2);
        let compte = |c: &Combat, genres: &[&str]| {
            c.unites
                .iter()
                .filter(|u| u.camp == Camp::Defenseur && genres.contains(&u.genre.as_str()))
                .count()
        };
        let tourelles = ["aiguillon", "sporuleur"];
        let pleine = jouer_defendue(d, &f, (0, 1, 4), 1.0, (1, None, None), 42);
        let vide = jouer_defendue(d, &f, (0, 1, 4), 1.0, (1, Some(0.0), Some(0)), 42);
        let gardes = |c: &Combat| {
            c.unites
                .iter()
                .filter(|u| {
                    u.camp == Camp::Defenseur
                        && u.genre != "ruche"
                        && !tourelles.contains(&u.genre.as_str())
                })
                .count()
        };
        assert!(gardes(&pleine) > 0 && compte(&pleine, &tourelles) > 0);
        assert_eq!((gardes(&vide), compte(&vide, &tourelles)), (0, 0));
        assert_eq!(compte(&vide, &["ruche"]), 1);
        let deux = jouer_defendue(d, &f, (0, 1, 4), 1.0, (1, Some(2.0), Some(1)), 42);
        assert!(gardes(&deux) <= 2 && compte(&deux, &tourelles) <= 1);
    }

    /// D694 : la horde qui atteint la base prend un bâtiment ; il ne fonctionne plus jusqu'à la reprise.
    #[test]
    fn la_horde_corrompt_un_batiment_qu_on_reprend() {
        use crate::types::IdBatiment;
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_FINI;
        for b in etat.batiments.values_mut() {
            b.niveau = 3;
        }
        // Rien à prendre que la Foreuse : les autres sont déjà pris ou pas construits.
        for id in &d.flottes.combat.defense.corruptibles {
            if *id != IdBatiment::Foreuse {
                etat.batiments.get_mut(id).unwrap().niveau = 0;
            }
        }
        let pris = corrompre(d, &mut etat, 0, 1_000);
        assert_eq!(pris, vec![IdBatiment::Foreuse]);
        assert!(etat.corrompu(IdBatiment::Foreuse));
        assert!(!etat.connecte(IdBatiment::Foreuse));
        assert!(etat.relie(IdBatiment::Foreuse));
        assert_eq!(etat.integrite(IdBatiment::Foreuse), 0.0);
        // Plus rien à prendre : il n'est pris qu'une fois.
        assert!(corrompre(d, &mut etat, 0, 2_000).is_empty());
        // Jamais le Commandement, la Centrale ni l'Entrepôt.
        assert!(!etat.corrompu(IdBatiment::Commandement));
    }

    /// D696, D1127 : l'équipe de maintenance remet d'abord la base en état, puis désinfecte le bâtiment pris, sans un TX.
    #[test]
    fn l_equipe_de_maintenance_purge_sans_payer() {
        use crate::types::IdBatiment;
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_FINI;
        etat.batiments.get_mut(&IdBatiment::Foreuse).unwrap().niveau = 2;
        etat.batiments
            .get_mut(&IdBatiment::Foreuse)
            .unwrap()
            .corrompu = true;
        etat.batiments
            .get_mut(&IdBatiment::Foreuse)
            .unwrap()
            .integrite = 0.0;
        etat.degats_pct = 10.0;
        etat.entretenir(40.0);
        assert!(etat.corrompu(IdBatiment::Foreuse));
        assert_eq!(etat.degats_pct, 0.0, "la remise en état d'abord");
        assert_eq!(etat.integrite(IdBatiment::Foreuse), 30.0);
        etat.entretenir(75.0);
        assert!(!etat.corrompu(IdBatiment::Foreuse));
        assert_eq!(etat.integrite(IdBatiment::Foreuse), 100.0);
        // Par le temps : l'ordre de réparer, des robots, et la Foreuse repart sans un TX.
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = crate::etat::TUTO_FINI;
        etat.degats_pct = 0.0;
        etat.batiments
            .get_mut(&IdBatiment::Foreuse)
            .unwrap()
            .corrompu = true;
        etat.batiments
            .get_mut(&IdBatiment::Foreuse)
            .unwrap()
            .integrite = 0.0;
        etat.commandement.maintenance = vec![0, 0];
        crate::actions::jouer(&mut etat, &crate::actions::Action::ReparerBase, 0).unwrap();
        let tx = etat.tx;
        let heures = 100.0 / (2.0 * d.production.commandement.purge_pct_h);
        let rendu = |e: &EtatBase| e.hauts_faits.iter().any(|h| h.id == "etat_des_lieux");
        crate::temps::avancer_avec(d, &mut etat, (heures * 1800.0) as i64);
        assert!(etat.corrompu(IdBatiment::Foreuse) && !rendu(&etat));
        crate::temps::avancer_avec(d, &mut etat, (heures * 3600.0) as i64 + 120);
        assert!(!etat.corrompu(IdBatiment::Foreuse) && rendu(&etat), "D1748");
        assert!(!etat.commandement.reparation);
        assert!(etat.tx >= tx);
    }

    /// D1127 : une vague qui ne fait pas tomber la colonie à 0 % n'infeste aucun bâtiment.
    #[test]
    fn une_colonie_debout_n_est_pas_infestee() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.batiments
            .get_mut(&crate::types::IdBatiment::Foreuse)
            .unwrap()
            .niveau = 1;
        crate::temps::avancer_avec(d, &mut etat, 10);
        etat.vague = Some(Vague {
            ruche: 0,
            arrivee: 5_000,
            unites: crate::hordes::unites(d, 2, false),
            aerienne: false,
            tutoriel: false,
            toxine: None,
            depuis: None,
        });
        crate::temps::avancer_avec(d, &mut etat, 5_060);
        let c = etat.combats.last().expect("la vague a frappé");
        assert!(c.defense.as_ref().is_some_and(|x| !x.repoussee));
        assert!(etat.degats_pct < 100.0);
        assert!(c.defense.as_ref().unwrap().corrompus.is_empty());
        assert!(etat.batiments.values().all(|b| !b.corrompu));
    }

    /// D694 : une Foreuse corrompue ne fore plus ; un Périmètre corrompu ne tire plus.
    #[test]
    fn un_batiment_corrompu_ne_fonctionne_plus() {
        use crate::types::IdBatiment;
        let d = donnees();
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = crate::etat::TUTO_FINI;
        etat.batiments.get_mut(&IdBatiment::Foreuse).unwrap().niveau = 1;
        let avant = crate::bilan::calculer_avec(d, &etat).machines[&IdBatiment::Foreuse].debit_h;
        assert!(avant > 0.0, "la Foreuse fore");
        etat.batiments
            .get_mut(&IdBatiment::Foreuse)
            .unwrap()
            .corrompu = true;
        let apres = crate::bilan::calculer_avec(d, &etat).machines[&IdBatiment::Foreuse].debit_h;
        assert_eq!(apres, 0.0);
        // Le Périmètre corrompu : ses tourelles restent muettes.
        etat.tourelles = vec!["tourelle_percante_3".to_string(); 4];
        let ruche = ruche_proche(d, &etat, 0).unwrap();
        let avec = jouer_vague(d, &etat, ruche, 5_000);
        etat.batiments
            .get_mut(&IdBatiment::Perimetre)
            .unwrap()
            .corrompu = true;
        let sans = jouer_vague(d, &etat, ruche, 5_000);
        let tours = |c: &Combat| c.defense.as_ref().unwrap().tourelles;
        assert_eq!(tours(&avec), 4);
        assert_eq!(tours(&sans), 0);
    }

    /// D975 (Preda, Q3 : « le chasseur doit prendre facilement l'ascendant sur cargo, ravitailleur, réparateur…
    /// l'intercepteur doit être son contre ») : en duel, les armes du châssis seules,
    /// sur 20 tirages.
    #[test]
    fn les_contres_de_la_nomenclature() {
        let d = donnees();
        let duel = |a: &str, b: &str| -> usize {
            let mut gagne = 0;
            for graine in 0..20u64 {
                let mut profils = Vec::new();
                let mut unites = Vec::new();
                for (modele, camp) in [(a, Camp::Assaillant), (b, Camp::Defenseur)] {
                    let mut v = Vaisseau::d_usine(d, modele);
                    v.equipements.push("veh_combat".into());
                    profils.push(profil_fourni(d, &v));
                    unites.push(UniteCombat {
                        camp,
                        genre: "tank".into(),
                        vaisseau: None,
                        modele: None,
                    });
                }
                let regle = Cible {
                    genre: "tank",
                    gardes: &[],
                    gardes_max: 0,
                };
                let (sante, _) = echanger(
                    d,
                    &unites,
                    &profils,
                    vec![1.0, 1.0],
                    &regle,
                    Hasard::nouveau(graine as i64, 7, 7),
                    None,
                );
                let fin = sante.last().unwrap();
                if fin[0] > fin[1] {
                    gagne += 1;
                }
            }
            gagne
        };
        // D1108 : le contre se lit à prix égal (l'Intercepteur coûte moins cher, ils sont plus nombreux).
        let prix_egal = super::tests::duel(
            d,
            "buggy",
            "chasseur",
            crate::donnees::Domaine::Terre,
            60_000.0,
            10,
        );
        assert!(
            prix_egal > 0.8,
            "l'intercepteur contre le chasseur : {prix_egal}"
        );
        for proie in ["cargo", "ravitailleur", "reparateur"] {
            let n = duel("chasseur", proie);
            assert!(n >= 15, "le chasseur contre {proie} : {n} / 20");
        }
    }

    /// D1108 : les classes qui se battent (les classes de soutien n'ont pas d'arme).
    const CLASSES: [&str; 10] = [
        "buggy",
        "chasseur",
        "maraudeur",
        "destroyer",
        "bombardier",
        "cuirasse",
        // D1114 : l'escouade de Prédaciens, à pied (au sol seulement).
        "predaciens",
        "furtif",
        "eclaireur",
        "porte_vaisseaux",
    ];

    /// D1108 : un véhicule de la classe monté pour son domaine (un Moteur au sol, un Propulseur en l'air), avec son Poste
    /// de combat ; il se bat avec les armes de son châssis seules.
    fn monte(d: &Donnees, modele: &str, domaine: crate::donnees::Domaine) -> Vaisseau {
        // D1116 : une unité est formée avec ses Bâtiments-Unités (son Armement : l'attaque de son châssis).
        if d.flottes.vaisseau(modele).is_some_and(|f| f.unite) {
            return Vaisseau::d_usine(d, modele);
        }
        let mut v = Vaisseau::carcasse(modele);
        for e in d
            .flottes
            .equipements
            .iter()
            .filter(|e| !e.unite && (e.requis || e.propulsion == Some(domaine)))
        {
            v.equipements.push(e.id.clone());
            v.contenus.insert(e.id.clone(), e.origine.clone());
        }
        v.equipements.push("veh_combat".into());
        v
    }

    /// Son prix chez AstroCasse : le châssis et ses équipements.
    fn cout(d: &Donnees, v: &Vaisseau) -> f64 {
        let prix = |o: &str| {
            d.metropole
                .articles
                .iter()
                .find(|a| a.objet == o)
                .and_then(|a| a.achat)
                .unwrap_or(0.0)
        };
        prix(&v.modele) + v.equipements.iter().map(|e| prix(e)).sum::<f64>()
    }

    /// Autant de véhicules de la classe que le budget en paie (un au moins).
    fn escadre(
        d: &Donnees,
        modele: &str,
        domaine: crate::donnees::Domaine,
        budget: f64,
    ) -> Vec<Profil> {
        let v = monte(d, modele, domaine);
        let n = ((budget / cout(d, &v)).floor() as usize).max(1);
        vec![profil_fourni(d, &v); n]
    }

    /// La part des combats que `a` gagne contre `b` (celui à qui il reste le plus de santé par véhicule), chacun tour à
    /// tour assaillant, sur `tirages` tirages.
    fn duel(
        d: &Donnees,
        a: &str,
        b: &str,
        domaine: crate::donnees::Domaine,
        budget: f64,
        tirages: u64,
    ) -> f64 {
        let mut score = 0.0;
        for (premier, second, sens) in [(a, b, 1.0), (b, a, -1.0)] {
            let (pa, pb) = (
                escadre(d, premier, domaine, budget),
                escadre(d, second, domaine, budget),
            );
            let mut unites = Vec::new();
            for (camp, n) in [(Camp::Assaillant, pa.len()), (Camp::Defenseur, pb.len())] {
                for _ in 0..n {
                    unites.push(UniteCombat {
                        camp,
                        genre: "tank".into(),
                        vaisseau: None,
                        modele: None,
                    });
                }
            }
            let profils: Vec<Profil> = pa.iter().chain(&pb).cloned().collect();
            let regle = Cible {
                genre: "tank",
                gardes: &[],
                gardes_max: 0,
            };
            for graine in 0..tirages {
                let (sante, _) = echanger(
                    d,
                    &unites,
                    &profils,
                    vec![1.0; unites.len()],
                    &regle,
                    Hasard::nouveau(graine as i64, 7, 7),
                    None,
                );
                let fin = sante.last().unwrap();
                let reste = |c: Camp, n: usize| -> f64 {
                    unites
                        .iter()
                        .zip(fin)
                        .filter(|(u, _)| u.camp == c)
                        .map(|(_, &h)| h.max(0.0))
                        .sum::<f64>()
                        / n as f64
                };
                let ecart =
                    (reste(Camp::Assaillant, pa.len()) - reste(Camp::Defenseur, pb.len())) * sens;
                score += if ecart > 1e-9 {
                    1.0
                } else if ecart.abs() <= 1e-9 {
                    0.5
                } else {
                    0.0
                };
            }
        }
        score / (2 * tirages) as f64
    }

    /// `m[a][b]` : la part des combats que `a` gagne contre `b`, dans un domaine, en moyenne sur les budgets.
    fn matrice(
        d: &Donnees,
        classes: &[&str],
        domaine: crate::donnees::Domaine,
        budgets: &[f64],
        tirages: u64,
    ) -> Vec<Vec<f64>> {
        classes
            .iter()
            .map(|a| {
                classes
                    .iter()
                    .map(|b| {
                        if a == b {
                            0.5
                        } else {
                            budgets
                                .iter()
                                .map(|&x| duel(d, a, b, domaine, x, tirages))
                                .sum::<f64>()
                                / budgets.len() as f64
                        }
                    })
                    .collect()
            })
            .collect()
    }

    /// D1108 : les dégâts qu'une escadre de `budget` TX fait à un bâtiment (armure fortifiée, blindage 30 %) en un combat
    /// entier, comptés en santé d'un véhicule de référence par 10 000 TX : ce qui compte pour saboter ou piller.
    fn siege(d: &Donnees, modele: &str, domaine: crate::donnees::Domaine, budget: f64) -> f64 {
        let mut profils = escadre(d, modele, domaine, budget);
        let n = profils.len();
        let mut batiment = Profil::batiment(d, 0.3);
        batiment.pv = 10_000.0;
        profils.push(batiment);
        let mut unites: Vec<UniteCombat> = (0..n)
            .map(|_| UniteCombat {
                camp: Camp::Assaillant,
                genre: "tank".into(),
                vaisseau: None,
                modele: None,
            })
            .collect();
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: "bat".into(),
            vaisseau: None,
            modele: None,
        });
        let regle = Cible {
            genre: "bat",
            gardes: &[],
            gardes_max: 0,
        };
        let (sante, _) = echanger(
            d,
            &unites,
            &profils,
            vec![1.0; n + 1],
            &regle,
            Hasard::nouveau(1, 7, 7),
            None,
        );
        (1.0 - sante.last().unwrap()[n].max(0.0)) * 10_000.0 / (budget / 10_000.0)
    }

    /// Les données, avec les classes d'essai de `CLASSES_ESSAI=maraudeur:magique/moyenne/4/5,…` (attaque, armure, points
    /// d'attaque, points de défense).
    fn donnees_d_essai() -> Donnees {
        let mut d = donnees().clone();
        for p in std::env::var("CLASSES_ESSAI")
            .unwrap_or_default()
            .split(',')
        {
            let Some((id, reste)) = p.split_once(':') else {
                continue;
            };
            let champs: Vec<&str> = reste.split('/').collect();
            let Some(f) = d.flottes.vaisseaux.iter_mut().find(|v| v.id == id) else {
                continue;
            };
            if let [attaque, armure, att, def] = champs[..] {
                f.attaque = serde_json::from_str(&format!("\"{attaque}\"")).unwrap();
                f.armure = serde_json::from_str(&format!("\"{armure}\"")).unwrap();
                f.attaque_points = att.parse().unwrap();
                f.defense_points = def.parse().unwrap();
            }
        }
        d
    }

    /// D1108 : le banc d'équilibrage (Preda, 15/12 : « les affrontements doivent être équilibrés entre véhicules de même
    /// type, air contre air ou sol contre sol » ; « oui, fais le second banc », contre les bâtiments).
    /// `cargo test -p moteur --lib banc_des_classes -- --ignored --nocapture`, avec CLASSES_ESSAI pour essayer.
    #[test]
    #[ignore]
    fn banc_des_classes() {
        use crate::donnees::Domaine;
        let d = donnees_d_essai();
        let budgets = [30_000.0, 60_000.0, 120_000.0];
        for (nom, domaine) in [("SOL", Domaine::Terre), ("AIR", Domaine::Air)] {
            let classes: Vec<&str> = CLASSES
                .iter()
                .copied()
                .filter(|c| domaine == Domaine::Terre || !d.flottes.vaisseau(c).unwrap().unite)
                .collect();
            let m = matrice(&d, &classes, domaine, &budgets, 20);
            println!("{nom}");
            print!("{:>16}", "");
            for c in &classes {
                print!(" {:>5}", &c[..5.min(c.len())]);
            }
            println!("  moy.  siège");
            for (a, ligne) in classes.iter().zip(&m) {
                print!("{a:>16}");
                for p in ligne {
                    print!(" {:>5.0}", p * 100.0);
                }
                let s = budgets
                    .iter()
                    .map(|&b| siege(&d, a, domaine, b))
                    .sum::<f64>()
                    / budgets.len() as f64;
                println!(
                    "  {:>4.0}  {:>6.0}",
                    ligne.iter().sum::<f64>() / ligne.len() as f64 * 100.0,
                    s * 100.0
                );
            }
        }
    }

    /// D1108 : à budget égal, sol contre sol et air contre air, chaque classe de combat gagne entre 35 et 65 % de ses combats
    /// contre les autres classes de combat ; chacune a une proie (plus de 60 %) et un prédateur (moins de 40 %). Le Siège ne
    /// tire pas en l'air (D975) : en l'air, le Bombardier et le Cuirassé ne comptent que contre les bâtiments, où le
    /// Bombardier fait bien plus de dégâts pour son prix que les classes qui ne sont pas de siège.
    #[test]
    fn les_classes_s_equilibrent() {
        use crate::donnees::Domaine;
        let d = donnees();
        // D1114 : l'escouade de Prédaciens compte au sol.
        let combat = &CLASSES[..7];
        for domaine in [Domaine::Terre, Domaine::Air] {
            let classes: Vec<&str> = combat
                .iter()
                .copied()
                .filter(|c| {
                    let f = d.flottes.vaisseau(c).unwrap();
                    domaine == Domaine::Terre || (f.attaque != Attaque::Siege && !f.unite)
                })
                .collect();
            let m = matrice(d, &classes, domaine, &[30_000.0, 60_000.0, 120_000.0], 6);
            for (i, a) in classes.iter().enumerate() {
                let moyenne = m[i].iter().sum::<f64>() / m[i].len() as f64;
                assert!(
                    (0.35..=0.65).contains(&moyenne),
                    "{domaine:?} {a} : {moyenne:.2} {:?}",
                    m[i]
                );
                let autres = || {
                    m[i].iter()
                        .enumerate()
                        .filter(|&(j, _)| j != i)
                        .map(|(_, &p)| p)
                };
                assert!(
                    autres().any(|p| p > 0.6),
                    "{domaine:?} {a} sans proie {:?}",
                    m[i]
                );
                assert!(
                    autres().any(|p| p < 0.4),
                    "{domaine:?} {a} sans prédateur {:?}",
                    m[i]
                );
            }
        }
        let degats = |c| siege(d, c, Domaine::Air, 60_000.0);
        for c in ["buggy", "chasseur", "maraudeur", "destroyer"] {
            assert!(degats("bombardier") > 1.5 * degats(c), "{c}");
        }
        // D1111 : le Bombardier est le meilleur contre l'infrastructure pour son prix, devant le Cuirassé.
        assert!(degats("bombardier") > degats("cuirasse"));
    }

    /// D1417 : la même unité marche avec des bottes, vole avec un réacteur dorsal, ne part pas sans l'un ni l'autre ; son
    /// sac à dos fait sa soute.
    #[test]
    fn un_marine_marche_ou_vole_selon_son_equipement() {
        let d = donnees();
        let mut v = Vaisseau::recrue(d, ESCOUADE);
        assert!(v.est_unite(d) && !v.complet(d));
        assert_eq!((v.domaine(d), v.soute_max_kg(d)), (None, 0.0));
        assert_eq!(v.experience(d), 1.0);
        v.ranger(d, "reacteur_dorsal").unwrap();
        // Un seul des deux.
        assert!(v.ranger(d, "bottes").is_err());
        assert_eq!(v.domaine(d), Some(crate::donnees::Domaine::Air));
        assert_eq!(v.vitesse_kmh(d), 40.0);
        v.ranger(d, "sac_dos_1").unwrap();
        assert!(v.ranger(d, "sac_dos_2").is_err());
        assert_eq!(v.soute_max_kg(d), 200.0);
        let mut f = Flotte::vide([0.0, 0.0]);
        f.vaisseaux.push(v.clone());
        assert_eq!(f.depart_possible(d), Ok(()));
        assert!(f.vole(d));
        v.sortir(crate::flottes::DEPLACEMENT, "reacteur_dorsal")
            .unwrap();
        f.vaisseaux[0] = v.clone();
        assert!(f.depart_possible(d).is_err());
        v.ranger(d, "bottes").unwrap();
        assert_eq!(v.domaine(d), Some(crate::donnees::Domaine::Terre));
        assert_eq!(v.vitesse_kmh(d), 15.0);
    }

    /// D1114 : une escouade de Prédaciens marche : au sol sans propulsion, complète avec ses équipements requis ; elle porte
    /// son équipement, et une flotte d'escouades part. Au combat, elle tire au sol.
    #[test]
    fn une_escouade_de_predaciens_marche() {
        let d = donnees();
        let v = Vaisseau::d_usine(d, ESCOUADE);
        assert_eq!(v.domaine(d), Some(crate::donnees::Domaine::Terre));
        assert!(v.equipements.iter().all(|e| d
            .flottes
            .equipement(e)
            .is_none_or(|f| f.propulsion.is_none())));
        assert!(v.complet(d));
        let mut f = Flotte::vide([0.0, 0.0]);
        f.vaisseaux.push(v.clone());
        f.vaisseaux.push(v);
        assert_eq!(f.depart_possible(d), Ok(()));
        let p = profil_escouade_aguerrie(d, 0, 0.0);
        assert!(!p.vole && !p.armes.is_empty());
    }

    /// D1115 : une unité à 0 % meurt et quitte sa flotte (le combat garde les modèles d'avant pour le replay) ; un véhicule
    /// à 0 % reste ; une flotte qui n'a plus rien redevient vide, et le journal le dit.
    #[test]
    fn une_unite_a_zero_meurt() {
        let d = donnees();
        let mut etat = EtatBase::neuve_avec(d, 0);
        let mut mixte = Flotte::vide([0.0, 0.0]);
        for modele in [ESCOUADE, "buggy", ESCOUADE] {
            let mut v = Vaisseau::d_usine(d, modele);
            v.degats_pct = 100.0;
            mixte.vaisseaux.push(v);
        }
        mixte.vaisseaux[2].degats_pct = 40.0;
        let mut seule = Flotte::vide([0.0, 0.0]);
        let mut v = Vaisseau::d_usine(d, ESCOUADE);
        v.degats_pct = 100.0;
        seule.vaisseaux.push(v);
        etat.flottes = vec![mixte, seule];
        let combat = jouer_vague(d, &etat, 0, 1_000);
        garder(d, &mut etat, combat, Camp::Defenseur);
        let restes: Vec<&str> = etat.flottes[0]
            .vaisseaux
            .iter()
            .map(|v| v.modele.as_str())
            .collect();
        assert_eq!(restes, ["buggy", ESCOUADE]);
        assert!(etat.flottes[1].vaisseaux.is_empty());
        let garde = etat.combats.last().unwrap();
        assert_eq!(garde.modeles[0], [ESCOUADE, "buggy", ESCOUADE]);
        assert_eq!(
            etat.journal
                .iter()
                .filter(|m| matches!(m.quoi, crate::journal::Evenement::UnitesMortes { .. }))
                .count(),
            2
        );
    }

    /// D1116 : une unité est formée avec ses Bâtiments-Unités (Armement, Structure, Expérience « Recrue »), sans MW ni CPU ;
    /// on n'y monte ni Moteur ni Poste de combat de véhicule ; ses armes et ses armures d'infanterie s'y posent ; son
    /// Expérience monte avec les combats survécus et multiplie ses dégâts et sa défense.
    #[test]
    fn une_unite_a_ses_batiments_unites() {
        let d = donnees();
        let mut v = Vaisseau::d_usine(d, ESCOUADE);
        assert_eq!(
            v.equipements,
            [
                "uni_armement",
                "uni_structure",
                "uni_sac",
                "uni_deplacement",
                "uni_experience"
            ]
        );
        assert_eq!(v.besoins(d), (0, 0.0));
        assert_eq!(v.fonctionne(d), Ok(()));
        assert!(v.porte(d, "arme_percante_1") && v.porte(d, "armure_inf_lourde"));
        let recrue = profil_vehicule(d, &v, &mut BTreeMap::new());
        let mut stock = BTreeMap::from([("munitions_percante".to_string(), 100.0)]);
        v.contenus
            .entry("uni_armement".into())
            .or_default()
            .insert("arme_percante_1".into(), 1.0);
        v.contenus
            .entry("uni_structure".into())
            .or_default()
            .insert("armure_inf_moyenne".into(), 1.0);
        let armee = profil_vehicule(d, &v, &mut stock);
        assert!(armee.armes.len() > recrue.armes.len() && armee.blindage > recrue.blindage);
        assert_eq!(armee.armure, crate::armes::Armure::Moyenne);
        assert!(stock["munitions_percante"] < 100.0);
        for _ in 0..3 {
            v.aguerrir(d);
        }
        assert_eq!(v.experience(d), 1.15);
        let veteran = profil_vehicule(d, &v, &mut stock);
        assert!(veteran.blindage > armee.blindage);
        for _ in 0..5 {
            v.aguerrir(d);
        }
        assert_eq!(v.experience(d), 1.3);
    }

    /// D1110 : attaquer une infrastructure est un vrai combat. Ses tourelles ripostent, elle est Fortifiée (le Siège y
    /// fait plus que la Normale, à points égaux), sa solidité la protège, une attaque lui ôte au plus `degats_max_pct`, et le
    /// combat se rejoue à l'identique.
    #[test]
    fn une_infrastructure_se_defend() {
        let d = donnees();
        let r = &d.flottes.combat.sabotage;
        let flotte = |modele: &str, n: usize| {
            let mut f = Flotte::vide([0.0, 0.0]);
            for _ in 0..n {
                let mut v = Vaisseau::d_usine(d, modele);
                v.equipements.push("veh_combat".into());
                f.vaisseaux.push(v);
            }
            armer_essai(d, &mut f);
            f
        };
        let cible = |sorte: &str, niveau| crate::superviseurs::CibleInfra {
            sorte: sorte.into(),
            niveau,
            tourelles: Vec::new(),
            tourelles_rangees: 0,
            escouades: 0,
            combats_escouades: 0,
            blesses: None,
            nourries: false,
            graine: 2,
            soutiens: Vec::new(),
            contremesures: Vec::new(),
        };
        let sup = cible(crate::structures::SUPERVISEUR, 30);
        let chasseurs = flotte("bombardier", 8);
        let (degats, santes, _) = infrastructure(d, &chasseurs, &sup, (1, 3));
        assert!(degats > 1.0 && degats < r.degats_max_pct, "{degats}");
        assert_eq!(santes.len(), 8);
        assert!(santes.iter().any(|&(_, s)| s < 1.0), "{santes:?}");
        assert_eq!(
            infrastructure(d, &chasseurs, &sup, (1, 3)),
            (degats, santes, Vec::new())
        );
        // D1122 : une flotte en soutien défend la structure : elle prend des coups, la structure moins.
        let mut soutenu = sup.clone();
        soutenu.soutiens = vec![flotte("cuirasse", 8)];
        let (moins, _, aides) = infrastructure(d, &chasseurs, &soutenu, (1, 3));
        assert!(moins < degats, "{moins} contre {degats}");
        assert_eq!(aides.len(), 1);
        assert_eq!(aides[0].len(), 8);
        assert!(aides[0].iter().any(|&(_, s)| s < 1.0), "{aides:?}");
        // D1112 : plus haut dans la hiérarchie (une Métropole), ou à plus haut niveau : moins de dégâts.
        let metropole = cible(crate::structures::METROPOLE, 20);
        assert!(infrastructure(d, &chasseurs, &metropole, (1, 3)).0 < degats);
        let haut = cible(crate::structures::SUPERVISEUR, 300);
        assert!(infrastructure(d, &chasseurs, &haut, (1, 3)).0 < degats);
        // Des Cuirassés font plus.
        let cuirasses = infrastructure(d, &flotte("cuirasse", 8), &sup, (1, 3)).0;
        assert!(cuirasses > degats);
        // D1125 (Preda, Q-K96 : pas de valeur fixe ; Q-K202 : il faut plusieurs flottes) : pas de plafond, mais même
        // une flotte forte n'ôte qu'une petite part d'un Superviseur.
        assert!(cuirasses < 20.0, "{cuirasses}");
        assert_eq!(
            infrastructure(d, &Flotte::vide([0.0, 0.0]), &sup, (1, 3)),
            (0.0, Vec::new(), Vec::new())
        );
    }

    /// D1125 : le banc des structures : ce qu'une flotte ôte (sans plafond) à chaque structure d'État, à son niveau de
    /// départ et à son niveau max. `cargo test -p moteur --lib banc_des_structures -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn banc_des_structures() {
        let d = donnees();
        let flotte = |modele: &str, n: usize| {
            let mut f = Flotte::vide([0.0, 0.0]);
            for _ in 0..n {
                let mut v = Vaisseau::d_usine(d, modele);
                v.equipements.push("veh_combat".into());
                f.vaisseaux.push(v);
            }
            f
        };
        let flottes = [
            ("5 chasseurs", flotte("chasseur", 5)),
            ("8 bombardiers", flotte("bombardier", 8)),
            ("8 cuirassés", flotte("cuirasse", 8)),
        ];
        for s in &d.flottes.combat.structures {
            for niveau in [s.niveaux[0], s.niveaux[1]] {
                let cible = crate::superviseurs::CibleInfra {
                    sorte: s.id.clone(),
                    niveau,
                    tourelles: Vec::new(),
                    tourelles_rangees: 0,
                    escouades: 0,
                    combats_escouades: 0,
                    blesses: None,
                    nourries: false,
                    graine: 2,
                    soutiens: Vec::new(),
                    contremesures: Vec::new(),
                };
                let mut ligne = format!("{:<12} niv {:>4} :", s.id, niveau);
                for (nom, f) in &flottes {
                    let moy: f64 = (0..10)
                        .map(|g| infrastructure(d, f, &cible, (g, 3)).0)
                        .sum::<f64>()
                        / 10.0;
                    ligne += &format!("  {nom} {moy:.1} %");
                }
                println!("{ligne}");
            }
        }
    }

    /// D1112 : le banc des vagues : ce qu'une vague ôte en moyenne à des colonies types (niveau de base, tourelles), selon
    /// le niveau de la couvée. `cargo test -p moteur --lib banc_des_vagues -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn banc_des_vagues() {
        let d = donnees();
        let n = crate::types::IdBatiment::TOUS.len() as u32;
        let colonies: [(u32, &str, usize); 4] = [
            (1, "tourelle_magique_0", 2),
            (2, "tourelle_normale_1", 3),
            (4, "tourelle_normale_1", 6),
            (7, "tourelle_normale_2", 8),
        ];
        for (par_batiment, tourelle, nombre) in colonies {
            let mut etat = EtatBase::neuve(1_797_206_400);
            for b in etat.batiments.values_mut() {
                b.niveau = par_batiment;
            }
            etat.tourelles = vec![tourelle.to_string(); nombre];
            for f in ["magique", "normale", "percante", "siege"] {
                etat.entrepot
                    .insert(format!("perimetre:munitions_{f}"), 1e6);
            }
            print!(
                "niveau {:>3}, {nombre} × {tourelle:<24}",
                etat.niveau_base()
            );
            let _ = n;
            for ruche in 1..=5 {
                let horde = horde_vague(d, ruche);
                let mut total = 0.0;
                for k in 0..20 {
                    let c = jouer_horde(d, &etat, 0, &horde, 1_797_206_400 + k * 7919);
                    total += c.defense.map_or(0.0, |x| x.degats_pct);
                }
                print!("  couvée {ruche} : {:>5.1} %", total / 20.0);
            }
            println!();
        }
    }

    #[test]
    fn le_combat_se_rejoue_a_l_identique() {
        let d = donnees();
        let f = flotte(2, 2);
        assert_eq!(
            jouer(d, &f, 0, 1, 2, 1.0, 1, 42),
            jouer(d, &f, 0, 1, 2, 1.0, 1, 42)
        );
        // D1792 : sans tourelle, ou sans munitions à la famille de ses tourelles, personne ne se bat.
        use crate::actions::Refus;
        assert_eq!(prete_a_tirer(d, &f), Ok(()));
        assert_eq!(prete_a_tirer(d, &flotte(2, 0)), Err(Refus::SansArme));
        let mut a_sec = f.clone();
        a_sec.soute = BTreeMap::from([("munitions_percante".to_string(), 500.0)]);
        assert_eq!(prete_a_tirer(d, &a_sec), Err(Refus::SansMunitions));
        assert!(jouer(d, &a_sec, 0, 1, 2, 1.0, 1, 42)
            .unites
            .iter()
            .all(|u| u.camp == Camp::Defenseur));
        let c = jouer(d, &f, 0, 1, 2, 1.0, 1, 42);
        assert_eq!(c.sante.len(), c.salves.len() + 1);
        assert!(c.salves.len() <= d.flottes.combat.salves_max);
    }

    #[test]
    fn les_couvees_grandissent_et_renaissent_jeunes() {
        let d = donnees();
        let r = &d.flottes.combat;
        let mut etat = EtatBase::neuve(1_000_000);
        // À l'arrivée du colon, des jeunes et des anciennes.
        let niveaux: Vec<usize> = (0..r.niveaux)
            .map(|k| niveau_ruche(d, &etat, k, 1_000_000))
            .collect();
        assert_eq!(niveaux.iter().min(), Some(&crate::couvees::niveau_min()));
        // La plus vieille a (niveaux - 1) paliers.
        let vieille = crate::couvees::niveau_min() * r.niveaux;
        assert_eq!(niveaux.iter().max(), Some(&vieille));
        // Un palier plus tard, chaque bâtiment de la jeune a pris un niveau (D1152 : à tour de rôle) ; D1193 : la plus
        // vieille aussi (plus de plafond à 5).
        let plus_tard = 1_000_000 + r.palier_s;
        assert_eq!(
            niveau_ruche(d, &etat, 0, plus_tard),
            crate::couvees::niveau_min() * 2
        );
        assert_eq!(
            niveau_ruche(d, &etat, 0, 1_000_000 + r.palier_s / 5),
            crate::couvees::niveau_min() + 1
        );
        assert_eq!(
            niveau_ruche(d, &etat, r.niveaux - 1, plus_tard),
            vieille + crate::couvees::niveau_min()
        );
        // Elle s'arrête au plus haut niveau de ses bâtiments.
        assert_eq!(
            crate::couvees::niveau_age(d, i64::MAX / 8),
            crate::couvees::niveau_max(d)
        );
        // Sa horde grossit avec le niveau.
        let total = |n| horde(d, n).iter().map(|(_, k)| k).sum::<usize>();
        assert!(total(vieille) > total(crate::couvees::niveau_min()));
        // Détruite, elle renaît au niveau 1 à sa repousse.
        etat.ruches_detruites.insert(r.niveaux - 1, plus_tard);
        assert_eq!(
            niveau_ruche(d, &etat, r.niveaux - 1, plus_tard + r.repousse_s),
            crate::couvees::niveau_min()
        );
    }

    #[test]
    fn une_couvee_entamee_par_les_uns_tombe_plus_vite_pour_les_autres() {
        let d = donnees();
        // Des colons frappent tour à tour une jeune couvée : chaque coup est noté pour le serveur.
        let mut a = EtatBase::neuve(0);
        a.couvees.insert(
            2,
            Couvee {
                nee_le: 0,
                sante: 1.0,
                point: None,
                essaim: None,
                gestion: None,
                garde: None,
                tourelles: None,
                detruite: false,
            },
        );
        let mut coups = 0;
        for k in 0..20 {
            a.flottes = vec![flotte(3, 2)];
            livrer(d, &mut a, 0, 2, 1_000 + k * 7919);
            coups = a.coups_couvees.len();
            if coups > 0 {
                break;
            }
        }
        let coup = a.coups_couvees.last().cloned().expect("un coup noté");
        assert_eq!(coup.ruche, 2);
        if coup.detruite {
            assert_eq!(
                a.couvees[&2].nee_le,
                coup.instant + d.flottes.combat.repousse_s
            );
        } else {
            assert!((1.0 - a.couvees[&2].sante - coup.degats).abs() < 1e-9);
        }
        assert_eq!(coups, 1);
        // La santé partagée sert de départ au combat des autres : entamée, elle tombe plus souvent.
        let (mut pleine, mut entamee) = (0, 0);
        for k in 0..20 {
            let i = 5_000 + k * 7919;
            pleine += usize::from(jouer(d, &flotte(1, 1), 0, 2, 3, 1.0, 1, i).ruche_detruite);
            let c = jouer(d, &flotte(1, 1), 0, 2, 3, 0.05, 1, i);
            let r = c.unites.iter().position(|u| u.genre == "ruche").unwrap();
            assert_eq!(c.sante[0][r], 0.05);
            entamee += usize::from(c.ruche_detruite);
        }
        assert!(entamee >= pleine);
    }

    #[test]
    fn un_nid_eclos_donne_une_couvee_qu_on_peut_raser() {
        let d = donnees();
        let mut a = EtatBase::neuve(0);
        a.tutoriel = crate::etat::TUTO_LIBRE;
        let ruche = ruche_du_nid(d, "nid-6123-0");
        assert!(ruche >= d.carte.ruches.len());
        assert_eq!(ruche, ruche_du_nid(d, "nid-6123-0"));
        let point = d.carte.ruches[0];
        let point = [point[0] + 30.0, point[1] + 30.0];
        a.couvees.insert(
            ruche,
            Couvee {
                nee_le: 0,
                sante: 1.0,
                point: Some(point),
                essaim: None,
                gestion: None,
                garde: None,
                tourelles: None,
                detruite: false,
            },
        );
        assert_eq!(lieu_ruche(d, &a, ruche), Some(point));
        assert!(toutes_ruches(d, &a).contains(&ruche));
        let mut f = flotte(3, 2);
        f.position = point;
        a.flottes = vec![f];
        let attaque = crate::actions::Action::Attaquer { flotte: 0, ruche };
        crate::actions::jouer(&mut a, &attaque, 1_000).expect("on attaque la couvée du nid");
        let combat = a.combats.last().expect("un combat");
        assert_eq!(combat.lieu, Some(point));
        // La couvée garde sa place après le combat.
        assert_eq!(a.couvees[&ruche].point, Some(point));
    }

    /// D1435 : les tourelles tirent les munitions du Périmètre, jamais celles de l'Entrepôt.
    #[test]
    fn les_munitions_du_perimetre() {
        use crate::actions::{jouer, Action, Refus};
        let d = crate::donnees::donnees();
        let mut e = EtatBase::neuve(0);
        e.tutoriel = crate::etat::TUTO_LIBRE;
        e.tourelles = vec!["tourelle_magique_1".into(), "tourelle_percante_1".into()];
        assert_eq!(
            jouer(&mut e, &Action::ChargerMunitions, 1),
            Err(Refus::ObjetAbsent)
        );
        e.ajouter("munitions_magique", 5_000.0);
        e.ajouter("munitions_percante", 20.0);
        e.ajouter("munitions_chaos", 50.0);
        // À l'Entrepôt, elles ne servent pas.
        assert!(munitions_perimetre(&e).is_empty());
        jouer(&mut e, &Action::ChargerMunitions, 1).unwrap();
        // Les familles posées seulement ; la mieux fournie prend la place que l'autre laisse.
        let m = munitions_perimetre(&e);
        assert_eq!(m["munitions_percante"], 20.0);
        let place = crate::stockage::capacite_kg(d, &e, crate::types::IdBatiment::Perimetre);
        assert!((m["munitions_magique"] - (place - 20.0)).abs() < 1e-6);
        assert!(!m.contains_key("munitions_chaos"));
        let entrepot = e.stock("munitions_magique");
        consommer_tourelles(d, &mut e);
        let tire = d.flottes.tourelles.munitions_kg;
        assert_eq!(munitions_perimetre(&e)["munitions_percante"], 20.0 - tire);
        assert_eq!(e.stock("munitions_magique"), entrepot);
        // Une base d'avant : ses munitions passent de l'Entrepôt au Périmètre.
        let mut vieille = EtatBase::neuve(0);
        vieille.tourelles = vec!["tourelle_magique_1".into()];
        vieille.ajouter("munitions_magique", 100.0);
        vieille.version = 23;
        vieille.mettre_a_jour();
        assert_eq!(munitions_perimetre(&vieille)["munitions_magique"], 100.0);
    }

    /// D862 : une tourelle sans sa munition ne tire pas ; avec, elle la prend dans le stock.
    #[test]
    fn une_tourelle_sans_munitions_ne_tire_pas() {
        let d = donnees();
        let laser = crate::armes::objet("percante", 1);
        let mut stock = BTreeMap::new();
        assert!(profil_tourelle(d, &laser, &mut stock).armes.is_empty());
        stock.insert("munitions_magique".to_string(), 100.0);
        assert!(profil_tourelle(d, &laser, &mut stock).armes.is_empty());
        stock.insert("munitions_percante".to_string(), 15.0);
        assert_eq!(profil_tourelle(d, &laser, &mut stock).armes.len(), 1);
        assert_eq!(stock.get("munitions_percante"), Some(&5.0));
        // La moitié de ce qu'il faut : elle tire à moitié.
        let p = profil_tourelle(d, &laser, &mut stock);
        let pleine = profil_tourelle(
            d,
            &laser,
            &mut BTreeMap::from([("munitions_percante".to_string(), 99.0)]),
        );
        assert!((p.armes[0].puissance * 2.0 - pleine.armes[0].puissance).abs() < 1e-9);
        assert!(!stock.contains_key("munitions_percante"));
    }
}
