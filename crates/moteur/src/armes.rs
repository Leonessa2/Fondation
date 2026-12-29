//! Les armes et les armures (D841). Preda, 08/12 : « il faut qu'il n'y ait que 2 catégories de
//! tourelle (tourelle contre Sol / tourelle contre Air) et qu'il y ait différents types de tourelle,
//! Laser, UV, etc., sur le même principe que celui de Warcraft 3 Frozen Throne […] je veux exactement le
//! même système ». Chaque arme a un type d'attaque, chaque unité un type d'armure ; le tableau
//! `[combat.degats]` dit quelle part des dégâts passe (100 % = tous). Les points d'armure réduisent
//! ensuite les dégâts de 0,06 × a / (1 + 0,06 × a) : c'est notre blindage, b / (b + 100), où 1 point
//! d'armure vaut 6 de blindage (100 / 6 ≈ 16,7 points pour la moitié).
//!
//! Une tourelle (`tourelle_{famille}_{génération}`) est d'une famille (son type d'attaque) et d'une génération
//! (I et II ; 0 = les tourelles UV du vieux stock trouvé à l'arrivée). D1326 (Preda, 20/12 : « désormais toutes les
//! tourelles peuvent attaquer sol et air, pas besoin de faire de distinction ») : plus de catégorie contre Sol / contre
//! Air ; les anciens identifiants (`tourelle_{famille}_{sol|air}_{génération}`) se lisent encore (structures d'État). Les objets, leurs apports et les articles de
//! Defense Steel sont tirés de `[tourelles]` à la lecture des données ([`deployer`]).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Apport, Article, Donnees, FicheObjet};

/// Le type d'attaque d'une arme (les noms de la page de Warcraft 3 : Normale, Perçante, Siège,
/// Magique, Chaos, Sorts, Héros).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Attaque {
    Normale,
    Percante,
    Siege,
    Magique,
    Chaos,
    Sorts,
    Heros,
}

/// Le type d'armure d'une unité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Armure {
    Legere,
    Moyenne,
    Lourde,
    Fortifiee,
    Heros,
    SansArmure,
}

/// Ce qu'une arme peut viser : ce qui est au sol, ce qui vole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Contre {
    Sol,
    Air,
}

impl Contre {
    pub const TOUS: [Contre; 2] = [Contre::Sol, Contre::Air];

    pub fn nom(self) -> &'static str {
        match self {
            Contre::Sol => "sol",
            Contre::Air => "air",
        }
    }

    /// Ce qui vise une unité qui vole, ou non.
    pub fn de(vole: bool) -> Contre {
        if vole {
            Contre::Air
        } else {
            Contre::Sol
        }
    }
}

/// D842 : la classe d'une unité de l'Essaim (Preda, 08/12 : Kamikaze, Masse, Artilleur, Assaut, Tank),
/// et la ruche elle-même.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ClasseEssaim {
    Kamikaze,
    Masse,
    Artilleur,
    Assaut,
    Tank,
    Ruche,
}

/// D842 : au corps à corps, une unité ne frappe que ce qui est à sa hauteur (au sol si elle roule ou rampe,
/// dans les airs si elle vole) ; à distance, elle vise le sol et les airs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Portee {
    Cac,
    Distance,
}

impl Portee {
    /// Ce que vise une unité de cette portée, selon qu'elle vole.
    pub fn vise(self, vole: bool) -> Vec<Contre> {
        match self {
            Portee::Cac => vec![Contre::de(vole)],
            Portee::Distance => Contre::TOUS.to_vec(),
        }
    }
}

/// Une arme au combat : sa puissance (déjà multipliée par `puissance_par_point`), son type d'attaque
/// et ce qu'elle vise.
#[derive(Debug, Clone, PartialEq)]
pub struct Arme {
    pub puissance: f64,
    pub attaque: Attaque,
    pub contre: Vec<Contre>,
    /// D1548 : elle vise la même cible que les autres armes concentrées, jusqu'à ce qu'elle tombe.
    pub concentre: bool,
}

impl Arme {
    pub fn vise(&self, vole: bool) -> bool {
        self.contre.contains(&Contre::de(vole))
    }
}

/// Ajoute une arme à une liste, en cumulant la puissance de celles qui tirent pareil.
pub fn cumuler(armes: &mut Vec<Arme>, arme: Arme) {
    if arme.puissance <= 0.0 {
        return;
    }
    match armes
        .iter_mut()
        .find(|a| a.attaque == arme.attaque && a.contre == arme.contre)
    {
        Some(a) => a.puissance += arme.puissance,
        None => armes.push(arme),
    }
}

/// Le tableau des dégâts : la part qui passe, selon l'attaque et l'armure (1 si rien n'est dit).
pub type TableDegats = BTreeMap<Attaque, BTreeMap<Armure, f64>>;

pub fn part(table: &TableDegats, attaque: Attaque, armure: Armure) -> f64 {
    table
        .get(&attaque)
        .and_then(|l| l.get(&armure))
        .copied()
        .unwrap_or(1.0)
}

/// Les tourelles (D841) : leurs chiffres par génération, et leurs familles.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesTourelles {
    /// La compagnie qui les vend (D643).
    pub compagnie: String,
    /// Par génération, de 0 (le vieux stock) à V.
    pub puissance: Vec<f64>,
    /// D941 : par génération, les tirs d'une tourelle posée au Périmètre à chaque salve (1 sans valeur).
    #[serde(default)]
    pub tirs: Vec<u32>,
    pub poids_kg: Vec<f64>,
    /// Le prix d'achat de la Gen I à la Gen V (le vieux stock ne se vend pas neuf).
    pub achat: Vec<f64>,
    /// Ce que la compagnie en rachète, en % du prix d'achat (le vieux stock : celui de la Gen I).
    pub rachat_pct: f64,
    /// D862 : ce qu'une tourelle tire de munitions (kg, de sa famille) par combat ; sans, elle ne tire pas.
    pub munitions_kg: f64,
    /// D862 : le prix des munitions de tourelle chez la compagnie (TX/kg) ; les Workers les fabriquent moins cher.
    pub munitions_achat: f64,
    #[serde(rename = "famille")]
    pub familles: Vec<FamilleTourelle>,
}

/// Une famille de tourelles : un type d'attaque (D1326 : elle vise le sol et l'air).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FamilleTourelle {
    pub id: String,
    pub attaque: Attaque,
    /// Elle existe aussi en génération 0 : le vieux stock de l'arrivée.
    #[serde(default)]
    pub vieux_stock: bool,
    /// D1799 : le prix de ses munitions, s'il n'est pas celui des autres (TX/kg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub munitions_achat: Option<f64>,
}

/// Une tourelle lue de son identifiant.
#[derive(Debug, Clone, Copy)]
pub struct Tourelle<'a> {
    pub famille: &'a FamilleTourelle,
    pub generation: u8,
}

/// L'identifiant d'une tourelle : `tourelle_magique_1`.
pub fn objet(famille: &str, generation: u8) -> String {
    format!("tourelle_{famille}_{generation}")
}

/// D1326 : le nouvel identifiant d'une tourelle d'avant (`tourelle_magique_sol_1` → `tourelle_magique_1`), s'il en
/// est une ; les clés « bâtiment:objet » gardent leur bâtiment.
pub fn sans_contre(id: &str) -> Option<String> {
    let (avant, seul) = match id.rsplit_once(':') {
        Some((b, o)) => (format!("{b}:"), o),
        None => (String::new(), id),
    };
    let (prefixe, reste) = seul.split_once("tourelle_")?;
    let (corps, generation) = reste.rsplit_once('_')?;
    generation.parse::<u8>().ok()?;
    let famille = corps
        .strip_suffix("_sol")
        .or_else(|| corps.strip_suffix("_air"))?;
    Some(format!("{avant}{prefixe}tourelle_{famille}_{generation}"))
}

/// Les tourelles UV du vieux stock trouvé à l'arrivée (Preda, 08/12 : « des tourelles de type UV
/// retrouvées dans un vieux stock, afin de faire face à la première attaque de zerg »).
pub const VIEUX_STOCK: &str = "tourelle_magique_0";

/// La tourelle d'un identifiant, s'il en est une (D1326 : les anciens `…_sol_1`, `…_air_1` aussi).
pub fn lire<'a>(r: &'a ReglesTourelles, id: &str) -> Option<Tourelle<'a>> {
    let reste = id.strip_prefix("tourelle_")?;
    let (avant, generation) = reste.rsplit_once('_')?;
    let famille = avant
        .strip_suffix("_sol")
        .or_else(|| avant.strip_suffix("_air"))
        .unwrap_or(avant);
    let generation: u8 = generation.parse().ok()?;
    let famille = r.familles.iter().find(|f| f.id == famille)?;
    let existe = (1..r.puissance.len() as u8).contains(&generation)
        || generation == 0 && famille.vieux_stock;
    existe.then_some(Tourelle {
        famille,
        generation,
    })
}

/// D862 : la munition d'une tourelle, selon sa famille (`munitions_percante`…).
pub fn munition(r: &ReglesTourelles, objet: &str) -> Option<String> {
    lire(r, objet).map(|t| format!("munitions_{}", t.famille.id))
}

/// Vrai si cet objet est une munition de tourelle (de n'importe quelle famille).
pub fn est_munition(r: &ReglesTourelles, objet: &str) -> bool {
    objet
        .strip_prefix("munitions_")
        .is_some_and(|f| r.familles.iter().any(|x| x.id == f))
}

/// Toutes les tourelles, famille par famille : le vieux stock, puis Gen I et II.
pub fn toutes(r: &ReglesTourelles) -> Vec<String> {
    let mut ids = Vec::new();
    for f in &r.familles {
        if f.vieux_stock {
            ids.push(objet(&f.id, 0));
        }
        for g in 1..r.puissance.len() as u8 {
            ids.push(objet(&f.id, g));
        }
    }
    ids
}

/// L'arme d'une tourelle (puissance brute, sans `puissance_par_point`).
pub fn arme(r: &ReglesTourelles, t: &Tourelle) -> Arme {
    Arme {
        puissance: r
            .puissance
            .get(t.generation as usize)
            .copied()
            .unwrap_or_default(),
        attaque: t.famille.attaque,
        // D1326 : le sol et l'air.
        contre: Contre::TOUS.to_vec(),
        concentre: false,
    }
}

/// D941 : les tirs par salve d'une tourelle de cette génération (au moins 1).
pub fn tirs(r: &ReglesTourelles, t: &Tourelle) -> u32 {
    r.tirs
        .get(t.generation as usize)
        .copied()
        .unwrap_or(1)
        .max(1)
}

/// Le marqueur de `accepte` qui veut dire « toutes les tourelles » (le Poste de combat).
pub const TOUTES: &str = "tourelle_*";

/// Ajoute aux données les objets, les apports et les articles des tourelles, et remplace le marqueur
/// [`TOUTES`] dans ce qu'acceptent les équipements de véhicule.
pub fn deployer(d: &mut Donnees) {
    let r = d.flottes.tourelles.clone();
    let ids = toutes(&r);
    for id in &ids {
        let Some(t) = lire(&r, id) else { continue };
        let g = t.generation as usize;
        d.objets.objets.push(FicheObjet {
            id: id.clone(),
            categorie: "defense".into(),
            vrac: false,
            poids_kg: r.poids_kg.get(g).copied().unwrap_or_default(),
            liquide: false,
        });
        d.flottes.apports.push(Apport {
            objet: id.clone(),
            cpu: 0,
            mw: 0.0,
            puissance: r.puissance.get(g).copied().unwrap_or_default(),
        });
        let achat = r.achat.get(g.max(1) - 1).copied().unwrap_or_default();
        d.metropole.articles.push(Article {
            objet: id.clone(),
            compagnie: r.compagnie.clone(),
            ligue: None,
            aussi: Vec::new(),
            // D741 : les Métropoles ne vendent que la Gen I.
            achat: (g == 1).then_some(achat),
            vente: None,
            valeur: Some((achat * r.rachat_pct / 100.0).round()),
            secours: false,
        });
    }
    // D862 : les munitions de chaque famille, en vrac ; la compagnie les vend, les Workers les fabriquent.
    for f in &r.familles {
        let id = format!("munitions_{}", f.id);
        d.objets.objets.push(FicheObjet {
            id: id.clone(),
            categorie: "munition".into(),
            vrac: true,
            poids_kg: 1.0,
            liquide: false,
        });
        d.metropole.articles.push(Article {
            objet: id,
            compagnie: r.compagnie.clone(),
            ligue: None,
            aussi: Vec::new(),
            achat: Some(f.munitions_achat.unwrap_or(r.munitions_achat)),
            vente: None,
            valeur: None,
            secours: false,
        });
    }
    for e in &mut d.flottes.equipements {
        if e.accepte.iter().any(|a| a == TOUTES) {
            e.accepte.retain(|a| a != TOUTES);
            e.accepte.extend(ids.iter().cloned());
        }
    }
}

/// D1788 : le blindage des véhicules se vend avec eux, chez Kaross (le Spatioport).
const COMPAGNIE_VEHICULES: &str = "astrocasse";
/// D1788 : ce qui équipe un Marine se vend chez Open Security (la Caserne).
const COMPAGNIE_MARINES: &str = "open_security";

/// D973 : les plaques de blindage deviennent des objets (catégorie « vehicule »), vendus par [`COMPAGNIE_VEHICULES`]. D1798 (Preda,
/// 27/12 : « Armure d'infanterie légère n'a rien à faire là, c'est tout ce qui est véhicule ») : celles des Marines, par
/// [`COMPAGNIE_MARINES`].
pub fn deployer_plaques(d: &mut Donnees) {
    let rachat = d.flottes.tourelles.rachat_pct;
    for p in d.flottes.plaques.clone() {
        d.objets.objets.push(FicheObjet {
            id: p.id.clone(),
            categorie: "vehicule".into(),
            vrac: false,
            poids_kg: p.poids_kg,
            liquide: false,
        });
        d.metropole.articles.push(Article {
            objet: p.id.clone(),
            compagnie: if p.id.starts_with("armure_inf_") {
                COMPAGNIE_MARINES
            } else {
                COMPAGNIE_VEHICULES
            }
            .to_string(),
            ligue: None,
            aussi: Vec::new(),
            achat: Some(p.achat),
            vente: None,
            valeur: Some((p.achat * rachat / 100.0).round()),
            secours: false,
        });
    }
}

/// D1116 (Preda, 16/12 : « le poste de combat est appelé Armement, l'endroit où on met leurs armes (sur les
/// véhicules ce sont des tourelles, là ce seront des armes) » ; « un bâtiment-unité appelé Expérience, qui recevra un
/// item quand il est formé ; ces items serviront de multiplicateur de dommage et de défense, ils représenteront
/// l'expérience acquise de l'unité ») : les armes d'infanterie, une par type d'attaque et par génération
/// (`arme_percante_2`), et les niveaux d'Expérience.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesUnites {
    /// Les familles de tourelles qui ont leur arme d'infanterie (même type d'attaque, mêmes cibles, mêmes munitions).
    pub familles: Vec<String>,
    /// Par génération, de la Gen I à la dernière.
    pub puissance: Vec<f64>,
    pub poids_kg: Vec<f64>,
    pub achat: Vec<f64>,
    /// Ce qu'une arme tire de munitions de sa famille par combat (kg).
    pub munitions_kg: f64,
    /// D2017 : le plein complet met dans son sac des munitions pour tant de combats, et tant de rations.
    pub plein_combats: f64,
    pub plein_rations: f64,
    #[serde(rename = "experience")]
    pub experiences: Vec<NiveauExperience>,
    /// D1417 : les sacs à dos (Bâtiment-Unité Sac).
    #[serde(rename = "sac")]
    pub sacs: Vec<SacUnite>,
    /// D1417 : ce qui fait marcher ou voler une unité (Bâtiment-Unité Sol ou Air).
    #[serde(rename = "deplacement")]
    pub deplacements: Vec<DeplacementUnite>,
    /// D1428 : ce que mange une unité.
    pub repas: crate::rations::ReglesRepas,
}

/// D1417 : un sac à dos : ce que porte l'unité qui l'a.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct SacUnite {
    pub id: String,
    pub soute_kg: f64,
    pub poids_kg: f64,
    pub achat: f64,
}

/// D1417 : des bottes (au sol) ou un réacteur dorsal (en l'air), et leur vitesse.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct DeplacementUnite {
    pub id: String,
    pub domaine: crate::donnees::Domaine,
    pub vitesse_kmh: f64,
    pub poids_kg: f64,
    pub achat: f64,
}

/// D1116 : un niveau d'Expérience : l'objet posé dans le Bâtiment-Unité Expérience, son multiplicateur de dégâts et de
/// défense, et les combats survécus qu'il faut pour l'atteindre.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct NiveauExperience {
    pub id: String,
    pub multiplicateur: f64,
    pub combats: u32,
}

/// Une arme d'infanterie lue de son identifiant (D1116).
#[derive(Debug, Clone, Copy)]
pub struct ArmeUnite<'a> {
    pub famille: &'a FamilleTourelle,
    pub generation: u8,
}

/// Le marqueur de `accepte` qui veut dire « toutes les armes d'infanterie » (l'Armement).
pub const TOUTES_ARMES: &str = "arme_*";
/// D1417 : de même pour les sacs à dos (le Sac) et pour les bottes et réacteurs dorsaux (Sol ou Air).
pub const TOUS_SACS: &str = "sac_*";
pub const TOUS_DEPLACEMENTS: &str = "deplacement_*";

/// L'arme d'infanterie d'un identifiant (`arme_normale_1`), s'il en est une.
pub fn lire_arme<'a>(d: &'a Donnees, id: &str) -> Option<ArmeUnite<'a>> {
    let (famille, generation) = id.strip_prefix("arme_")?.rsplit_once('_')?;
    let generation: u8 = generation.parse().ok()?;
    let r = &d.flottes.unites;
    let ok = r.familles.iter().any(|f| f == famille)
        && (1..=r.puissance.len() as u8).contains(&generation);
    let famille = d
        .flottes
        .tourelles
        .familles
        .iter()
        .find(|f| f.id == famille)?;
    ok.then_some(ArmeUnite {
        famille,
        generation,
    })
}

/// D1116 : le multiplicateur d'Expérience de cet objet, s'il en est un.
pub fn experience(d: &Donnees, objet: &str) -> Option<f64> {
    d.flottes
        .unites
        .experiences
        .iter()
        .find(|e| e.id == objet)
        .map(|e| e.multiplicateur)
}

/// D1116 : ajoute aux données les objets, les apports et les articles des armes d'infanterie (Open Security, la Gen I en
/// Métropole comme les tourelles) et les objets d'Expérience (jamais vendus) ; remplace le marqueur [`TOUTES_ARMES`].
pub fn deployer_unites(d: &mut Donnees) {
    let r = d.flottes.unites.clone();
    let compagnie = COMPAGNIE_MARINES.to_string();
    let rachat = d.flottes.tourelles.rachat_pct;
    let mut ids = Vec::new();
    for f in &r.familles {
        for g in 1..=r.puissance.len() {
            let id = format!("arme_{f}_{g}");
            d.objets.objets.push(FicheObjet {
                id: id.clone(),
                categorie: "unite".into(),
                vrac: false,
                poids_kg: r.poids_kg.get(g - 1).copied().unwrap_or_default(),
                liquide: false,
            });
            d.flottes.apports.push(Apport {
                objet: id.clone(),
                cpu: 0,
                mw: 0.0,
                puissance: r.puissance.get(g - 1).copied().unwrap_or_default(),
            });
            let achat = r.achat.get(g - 1).copied().unwrap_or_default();
            d.metropole.articles.push(Article {
                objet: id.clone(),
                compagnie: compagnie.clone(),
                ligue: None,
                aussi: Vec::new(),
                achat: (g == 1).then_some(achat),
                vente: None,
                valeur: Some((achat * rachat / 100.0).round()),
                secours: false,
            });
            ids.push(id);
        }
    }
    for e in &r.experiences {
        d.objets.objets.push(FicheObjet {
            id: e.id.clone(),
            categorie: "unite".into(),
            vrac: false,
            poids_kg: 0.0,
            liquide: false,
        });
    }
    // D1417 : les sacs à dos, les bottes et les réacteurs dorsaux.
    let sacs = r.sacs.iter().map(|s| (&s.id, s.poids_kg, s.achat));
    let pas = r.deplacements.iter().map(|p| (&p.id, p.poids_kg, p.achat));
    for (id, poids_kg, achat) in sacs.chain(pas) {
        d.objets.objets.push(FicheObjet {
            id: id.clone(),
            categorie: "unite".into(),
            vrac: false,
            poids_kg,
            liquide: false,
        });
        d.metropole.articles.push(Article {
            objet: id.clone(),
            compagnie: compagnie.clone(),
            ligue: None,
            aussi: Vec::new(),
            achat: Some(achat),
            vente: None,
            valeur: Some((achat * rachat / 100.0).round()),
            secours: false,
        });
    }
    // D1428 : les rations, qui se mangent et ne se reprennent pas.
    d.objets.objets.push(FicheObjet {
        id: r.repas.objet.clone(),
        categorie: "unite".into(),
        vrac: false,
        poids_kg: r.repas.poids_kg,
        liquide: false,
    });
    d.metropole.articles.push(Article {
        objet: r.repas.objet.clone(),
        compagnie: compagnie.clone(),
        ligue: None,
        aussi: Vec::new(),
        achat: Some(r.repas.achat),
        vente: None,
        valeur: None,
        secours: false,
    });
    let listes = [
        (TOUTES_ARMES, ids),
        (TOUS_SACS, r.sacs.iter().map(|s| s.id.clone()).collect()),
        (
            TOUS_DEPLACEMENTS,
            r.deplacements.iter().map(|p| p.id.clone()).collect(),
        ),
    ];
    for e in &mut d.flottes.equipements {
        for (marque, liste) in &listes {
            if e.accepte.iter().any(|a| a == marque) {
                e.accepte.retain(|a| a != marque);
                e.accepte.extend(liste.iter().cloned());
            }
        }
    }
}

/// D973 : l'armure la plus lourde, pour choisir celle que donne une plaque.
pub fn rang_armure(a: Armure) -> u8 {
    match a {
        Armure::SansArmure => 0,
        Armure::Legere => 1,
        Armure::Moyenne => 2,
        Armure::Lourde => 3,
        Armure::Fortifiee => 4,
        Armure::Heros => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn les_tourelles_se_lisent_de_leur_nom() {
        let d = donnees();
        let r = &d.flottes.tourelles;
        let t = lire(r, "tourelle_magique_0").unwrap();
        assert_eq!(t.famille.attaque, Attaque::Magique);
        assert_eq!(t.generation, 0);
        // D1326 : elles visent le sol et l'air ; les anciens noms se lisent encore.
        assert_eq!(arme(r, &t).contre, Contre::TOUS);
        assert_eq!(
            lire(r, "tourelle_percante_air_2").map(|t| (t.famille.id.as_str(), t.generation)),
            Some(("percante", 2))
        );
        assert_eq!(
            sans_contre("faconneuse:tourelle_siege_sol_1").as_deref(),
            Some("faconneuse:tourelle_siege_1")
        );
        assert_eq!(sans_contre("tourelle_siege_1"), None);
        // Pas de Gen III (D904 : Gen. II au plus), pas de vieux stock laser.
        assert!(lire(r, "tourelle_magique_3").is_none());
        assert!(lire(r, "tourelle_percante_0").is_none());
        for id in toutes(r) {
            assert!(d.objet(&id).is_some(), "{id}");
            assert!(d.flottes.apport(&id).is_some(), "{id}");
            assert!(lire(r, &id).is_some(), "{id}");
        }
        // Le Poste de combat les accepte toutes ; Defense Steel les vend toutes, sauf le vieux stock.
        let poste = d.flottes.equipement("veh_combat").unwrap();
        assert!(poste.accepte.iter().any(|a| a == "tourelle_normale_2"));
        assert!(!poste.accepte.iter().any(|a| a == TOUTES));
        let vendue = |id: &str| {
            d.metropole
                .articles
                .iter()
                .any(|a| a.objet == id && a.achat.is_some())
        };
        assert!(vendue("tourelle_magique_1"));
        assert!(!vendue(VIEUX_STOCK));
    }

    /// Le tableau de la page : quelques cases.
    #[test]
    fn le_tableau_des_degats() {
        let t = &donnees().flottes.combat.degats;
        assert_eq!(part(t, Attaque::Normale, Armure::Moyenne), 1.5);
        assert_eq!(part(t, Attaque::Percante, Armure::Legere), 2.0);
        assert_eq!(part(t, Attaque::Siege, Armure::Fortifiee), 1.5);
        assert_eq!(part(t, Attaque::Magique, Armure::Lourde), 2.0);
        assert_eq!(part(t, Attaque::Magique, Armure::Fortifiee), 0.35);
        assert_eq!(part(t, Attaque::Chaos, Armure::Fortifiee), 1.0);
        assert_eq!(part(t, Attaque::Sorts, Armure::Heros), 0.7);
        assert_eq!(part(t, Attaque::Heros, Armure::Fortifiee), 0.5);
    }

    /// D1120 (Q-K152) : une Gen II est un peu plus forte qu'une Gen I : un tir chacune, une puissance plus haute.
    #[test]
    fn la_gen_ii_est_un_peu_plus_forte() {
        let r = &crate::donnees::donnees().flottes.tourelles;
        let gen1 = lire(r, &objet("magique", 1)).unwrap();
        let gen2 = lire(r, &objet("magique", 2)).unwrap();
        assert_eq!((tirs(r, &gen1), tirs(r, &gen2)), (1, 1));
        let rapport = arme(r, &gen2).puissance / arme(r, &gen1).puissance;
        assert!(rapport > 1.0 && rapport <= 1.5, "{rapport}");
    }
}
