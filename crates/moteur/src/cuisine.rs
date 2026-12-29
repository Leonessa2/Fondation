//! D1433 (Preda, 21/12 : « Oui, code-la ») : la Cuisine des Workers (maquette v5.4 de l'atelier), un jeu de déduction.
//! - Chaque denrée a un code caché ; chaque machine agit sur les lignes de deux tableaux cachés ; les entrées du plan de
//!   travail se réunissent dans le plat. Un plat dont les signes sont ceux de la ration est la recette.
//! - Goûter prend un échantillon et écrit au carnet ce que donne chaque combinaison. Une recette trouvée s'inscrit au livre,
//!   avec toutes ses versions.
//! - Une fournée prend beaucoup de denrées et donne 1 à 5 rations ; la matière part au lancement, les rations arrivent à la
//!   fin de la série, plus tard si le courant manque.
//! - Les denrées de saison périssent à l'Entrepôt et deviennent du compost ; pas dans les soutes.
//! - Les plats sont des rations (D1431) : un plat fait marcher une escouade bien plus loin que celle de Defense Steel.
//!
//! Le client ne reçoit jamais le code d'une denrée : il ne connaît que ce que son carnet a noté.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, EPSILON, TUTO_LIBRE};
use crate::types::IdBatiment;

const RIEN: f64 = 1e-6;

// ---------------------------------------------------------------------------------------
// La planche des signes : ligne 1 = A B C D | 4 3 2 1, ligne 2 = E F G H | 8 7 6 5, ligne 3 = I J K L | 12 11 10 9.
// ---------------------------------------------------------------------------------------

const PLANCHE: [[&str; 8]; 3] = [
    ["A", "B", "C", "D", "4", "3", "2", "1"],
    ["E", "F", "G", "H", "8", "7", "6", "5"],
    ["I", "J", "K", "L", "12", "11", "10", "9"],
];

/// Un signe : sa ligne et son rang sur la planche.
type Signe = (usize, usize);

fn lire(s: &str) -> Option<Signe> {
    PLANCHE
        .iter()
        .enumerate()
        .find_map(|(l, ligne)| ligne.iter().position(|x| *x == s).map(|c| (l, c)))
}

fn ecrire(code: &[Signe]) -> Vec<String> {
    code.iter()
        .map(|&(l, c)| PLANCHE[l][c].to_string())
        .collect()
}

/// Les saveurs (lettres) d'abord, puis les nutriments (chiffres), ligne par ligne.
fn trier(code: &mut [Signe]) {
    code.sort_by_key(|&(l, c)| (c >= 4, l, c));
}

/// Ce que fait une machine, par fonction : le joueur voit le verbe, jamais l'effet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Fonction {
    Couper,
    Secher,
    Broyer,
    Diluer,
    Cuire,
    Mixer,
    Tamiser,
    Presser,
}

impl Fonction {
    fn cle(self) -> &'static str {
        match self {
            Fonction::Couper => "couper",
            Fonction::Secher => "secher",
            Fonction::Broyer => "broyer",
            Fonction::Diluer => "diluer",
            Fonction::Cuire => "cuire",
            Fonction::Mixer => "mixer",
            Fonction::Tamiser => "tamiser",
            Fonction::Presser => "presser",
        }
    }

    fn agir(self, code: Vec<Signe>) -> Vec<Signe> {
        let garder = |f: fn(&Signe) -> bool| code.iter().copied().filter(f).collect();
        match self {
            // Retire la ligne 1, ou la ligne 3.
            Fonction::Couper => garder(|s| s.0 != 0),
            Fonction::Secher => garder(|s| s.0 != 2),
            Fonction::Broyer => code.iter().flat_map(|s| [*s, *s]).collect(),
            // De l'autre côté du miroir : A ↔ 1.
            Fonction::Diluer => code.iter().map(|&(l, c)| (l, 7 - c)).collect(),
            // Une ligne plus bas ; la ligne 3 brûle.
            Fonction::Cuire => code
                .iter()
                .filter(|s| s.0 < 2)
                .map(|&(l, c)| (l + 1, c))
                .collect(),
            Fonction::Tamiser => garder(|s| s.1 < 4),
            Fonction::Presser => garder(|s| s.1 >= 4),
            // Mixer réunit deux entrées (`calculer`).
            Fonction::Mixer => code,
        }
    }
}

// ---------------------------------------------------------------------------------------
// Les données (`donnees/cuisine.toml`)
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CatalogueCuisine {
    pub regles: ReglesCuisine,
    #[serde(rename = "denree")]
    pub denrees: Vec<FicheDenree>,
    #[serde(rename = "machine")]
    pub machines: Vec<MachineCuisine>,
    #[serde(rename = "ration")]
    pub rations: Vec<FicheRation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCuisine {
    pub prepa_s: f64,
    pub dressage_s: f64,
    pub rations_precise: u32,
    pub rations_max: u32,
    pub eau_l: f64,
    pub epluchures_part: f64,
    pub epluchures_max: f64,
    pub machines_base: u32,
    pub machines_niveaux: u32,
    pub entrees_base: u32,
    pub entrees_niveaux: u32,
    pub machines_par_entree: u32,
    pub lignes_niveaux: u32,
    pub lignes_max: u32,
    pub fournees_max: u32,
    pub eau: String,
    pub compost: String,
    pub epluchures: String,
    pub poids_ration_kg: f64,
    /// L'enseigne qui vend les machines, les denrées de synthèse et l'eau aux Workers.
    pub compagnie: String,
}

/// Toujours vrai : ce champ ne s'écrit jamais (`skip_serializing_if` garde sa place dans [`crate::compact`]).
fn cache(_: &[String]) -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheDenree {
    pub objet: String,
    /// Sa fraîcheur en jours de jeu, depuis son arrivée à l'Entrepôt ; aucune : elle ne périt pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub frais_j: Option<f64>,
    /// Son code, caché : il ne part jamais vers le client.
    #[serde(default, skip_serializing_if = "cache")]
    #[ts(skip)]
    pub(crate) code: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct MachineCuisine {
    /// Le nom de son objet à l'Entrepôt.
    pub id: String,
    pub famille: Fonction,
    pub gen: u8,
    pub pertes: f64,
    pub temps_s: f64,
    pub mw: f64,
    /// Son prix à l'Enseigne ; aucun : toutes les Cuisines l'ont (le Couteau).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub achat: Option<f64>,
    /// Ses pièces au Constructeur.
    #[serde(default)]
    pub pieces: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheRation {
    pub id: String,
    /// Les signes que le plat doit avoir (le joueur les voit).
    pub code: Vec<String>,
    /// Ce que prend une fournée, en kg.
    pub fournee: BTreeMap<String, f64>,
    /// La recette précise : ses pertes, ses étapes, son énergie (MJ par ration).
    pub ref_pertes: f64,
    pub ref_etapes: u32,
    pub ref_energie: f64,
    /// Le niveau de la Cuisine où on peut la viser.
    pub niveau: u32,
    /// Ce qu'elle fait marcher une escouade.
    pub km: f64,
}

impl CatalogueCuisine {
    pub fn denree(&self, objet: &str) -> Option<&FicheDenree> {
        self.denrees.iter().find(|x| x.objet == objet)
    }

    pub fn machine(&self, id: &str) -> Option<&MachineCuisine> {
        self.machines.iter().find(|x| x.id == id)
    }

    pub fn ration(&self, id: &str) -> Option<&FicheRation> {
        self.rations.iter().find(|x| x.id == id)
    }

    /// Machines, entrées et lignes que donne le niveau de la Cuisine.
    pub fn machines_max(&self, niveau: u32) -> usize {
        (self.regles.machines_base + niveau / self.regles.machines_niveaux.max(1)) as usize
    }

    pub fn entrees_max(&self, niveau: u32) -> usize {
        (self.regles.entrees_base + niveau / self.regles.entrees_niveaux.max(1)) as usize
    }

    pub fn lignes(&self, niveau: u32) -> usize {
        (1 + niveau / self.regles.lignes_niveaux.max(1)).min(self.regles.lignes_max) as usize
    }
}

impl FicheDenree {
    /// Sa fraîcheur en secondes réelles.
    pub fn frais_s(&self) -> Option<i64> {
        self.frais_j
            .map(|j| (j * 86_400.0 / crate::calendrier::JEU_PAR_REEL).round() as i64)
    }
}

/// Les machines et les plats de la Cuisine : leurs objets, l'Enseigne, le Constructeur, et les rations des unités.
pub fn deployer(d: &mut Donnees) {
    use crate::donnees::{Article, FicheObjet, Ingredient, RecetteFaconneuse};
    use crate::types::Ligue;
    let c = d.cuisine.clone();
    let objet = |id: &str, categorie: &str, poids_kg: f64| FicheObjet {
        id: id.to_string(),
        categorie: categorie.into(),
        vrac: false,
        poids_kg,
        liquide: false,
    };
    for m in &c.machines {
        let Some(prix) = m.achat else { continue };
        d.objets.objets.push(objet(&m.id, "ligne", 0.0));
        d.metropole.articles.push(Article {
            objet: m.id.clone(),
            compagnie: c.regles.compagnie.clone(),
            ligue: Some(Ligue::Worker),
            aussi: Vec::new(),
            achat: Some(prix),
            vente: None,
            valeur: None,
            secours: false,
        });
        d.production.constructeur.recettes.push(RecetteFaconneuse {
            id: m.id.clone(),
            sortie: m.id.clone(),
            quantite: 1.0,
            entrees: m
                .pieces
                .iter()
                .map(|(o, q)| Ingredient {
                    objet: o.clone(),
                    quantite: *q,
                })
                .collect(),
            module: None,
            ligue: Some(Ligue::Worker),
            dechets: Vec::new(),
            duree: None,
            niveau: None,
            rayon: Some("cuisine".into()),
        });
    }
    let mut plats = Vec::new();
    for r in &c.rations {
        d.objets
            .objets
            .push(objet(&r.id, "unite", c.regles.poids_ration_kg));
        plats.push(crate::rations::Plat {
            objet: r.id.clone(),
            km: r.km,
        });
    }
    plats.sort_by(|a, b| a.km.total_cmp(&b.km));
    d.flottes.unites.repas.plats = plats;
}

// ---------------------------------------------------------------------------------------
// L'état
// ---------------------------------------------------------------------------------------

/// Une entrée du plan de travail : une denrée, puis les machines où elle passe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct EntreeCuisine {
    pub objet: String,
    #[serde(default)]
    pub machines: Vec<String>,
}

/// Le plan de travail d'une ligne : la ration visée et ses entrées. (D1435 : plus d'huile ; les
/// recettes déjà enregistrées portent encore ce champ, il est ignoré.)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MontageCuisine {
    pub ration: String,
    pub entrees: Vec<EntreeCuisine>,
}

/// Ce que le carnet sait d'une combinaison (« fraises>secher »), notée par fonctions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NoteCuisine {
    pub cle: String,
    pub code: Vec<String>,
}

/// Une façon trouvée de faire une ration, inscrite au livre de recettes (l'écran en tire ses étoiles).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VersionRecette {
    pub entrees: Vec<EntreeCuisine>,
    #[ts(type = "number")]
    pub le: i64,
}

/// Une série de fournées en cours : la matière est déjà prise, les rations arrivent à la fin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SerieCuisine {
    /// L'objet produit (la ration, ou sa version supérieure).
    pub objet: String,
    pub fournees: u32,
    pub rations: u32,
    pub epluchures: f64,
    pub mw: f64,
    pub duree_s: f64,
    pub reste_s: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LigneCuisine {
    /// La recette que suit la production.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub recette: Option<MontageCuisine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub serie: Option<SerieCuisine>,
}

/// Des denrées arrivées ensemble : elles périssent ensemble.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LotDenree {
    pub kg: f64,
    #[ts(type = "number")]
    pub perit_le: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatCuisine {
    #[serde(default)]
    pub lignes: Vec<LigneCuisine>,
    /// Les combinaisons goûtées, dans l'ordre.
    #[serde(default)]
    pub carnet: Vec<NoteCuisine>,
    #[serde(default)]
    pub gouts: u32,
    #[serde(default)]
    pub livre: BTreeMap<String, Vec<VersionRecette>>,
    /// La fraîcheur des denrées de l'Entrepôt, le lot le plus près de périr d'abord.
    #[serde(default)]
    pub lots: BTreeMap<String, Vec<LotDenree>>,
}

impl EtatCuisine {
    pub fn vide(&self) -> bool {
        *self == EtatCuisine::default()
    }

    fn connait(&self, cle: &str) -> bool {
        self.carnet.iter().any(|n| n.cle == cle)
    }
}

// ---------------------------------------------------------------------------------------
// Le calcul du plan de travail
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Resultat {
    code: Vec<Signe>,
    temps_s: f64,
    mw: f64,
    eau: u32,
    cle: String,
    /// Prise par la machine à mixer de l'entrée du dessus : elle ne va pas au plat.
    absorbee: bool,
}

/// Ce que donne chaque entrée ; rien si un nom est inconnu ou si une machine à mixer n'a pas d'entrée au-dessous.
fn calculer(c: &CatalogueCuisine, entrees: &[EntreeCuisine]) -> Option<Vec<Resultat>> {
    let mut sorties: Vec<Resultat> = Vec::new();
    // De la dernière à la première : une entrée peut prendre celle du dessous, déjà calculée.
    for e in entrees.iter().rev() {
        let denree = c.denree(&e.objet)?;
        let mut code: Vec<Signe> = denree.code.iter().filter_map(|s| lire(s)).collect();
        let (mut temps_s, mut mw, mut eau) = (c.regles.prepa_s, 0.0, 0);
        let mut cle = e.objet.clone();
        for id in &e.machines {
            let m = c.machine(id)?;
            if m.famille == Fonction::Mixer {
                let dessous = sorties.last_mut()?;
                dessous.absorbee = true;
                code.extend(dessous.code.iter().copied());
                mw += dessous.mw;
                eau += dessous.eau;
                temps_s = temps_s.max(dessous.temps_s);
                cle.push_str(&format!(">mixer({})", dessous.cle));
            } else {
                code = m.famille.agir(code);
                cle.push('>');
                cle.push_str(m.famille.cle());
            }
            temps_s += m.temps_s;
            mw += m.mw;
            eau += u32::from(m.famille == Fonction::Diluer);
        }
        trier(&mut code);
        sorties.push(Resultat {
            code,
            temps_s,
            mw,
            eau,
            cle,
            absorbee: false,
        });
    }
    sorties.reverse();
    Some(sorties)
}

/// Les chiffres d'un montage, par fournée.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesures {
    pub temps_s: f64,
    pub mw: f64,
    pub pertes: f64,
    pub rations: u32,
    pub eau_l: f64,
    pub epluchures: f64,
}

pub fn mesurer(c: &CatalogueCuisine, m: &MontageCuisine) -> Option<Mesures> {
    let r = &c.regles;
    let fiche = c.ration(&m.ration)?;
    let servies: Vec<Resultat> = calculer(c, &m.entrees)?
        .into_iter()
        .filter(|x| !x.absorbee)
        .collect();
    let pertes: f64 = m
        .entrees
        .iter()
        .flat_map(|e| &e.machines)
        .filter_map(|id| c.machine(id))
        .map(|x| x.pertes)
        .sum();
    let en_trop = (pertes - fiche.ref_pertes - RIEN).ceil();
    let rations = (f64::from(r.rations_precise) - en_trop).clamp(1.0, f64::from(r.rations_max));
    let longue = servies.iter().map(|x| x.temps_s).fold(0.0, f64::max);
    let kg: f64 = fiche.fournee.values().sum();
    let mw: f64 = servies.iter().map(|x| x.mw).sum();
    Some(Mesures {
        temps_s: longue + r.dressage_s,
        mw: (mw * 10.0).round() / 10.0,
        pertes,
        rations: rations as u32,
        eau_l: r.eau_l * f64::from(servies.iter().map(|x| x.eau).sum::<u32>()),
        epluchures: (kg * (pertes * r.epluchures_part).min(r.epluchures_max)).round(),
    })
}

/// Vrai si le plat a exactement les signes de la ration, avec toutes ses denrées et rien d'autre.
fn conforme(c: &CatalogueCuisine, m: &MontageCuisine) -> bool {
    let (Some(fiche), Some(sorties)) = (c.ration(&m.ration), calculer(c, &m.entrees)) else {
        return false;
    };
    let mut plat: Vec<Signe> = sorties
        .iter()
        .filter(|x| !x.absorbee)
        .flat_map(|x| x.code.iter().copied())
        .collect();
    let mut voulu: Vec<Signe> = fiche.code.iter().filter_map(|s| lire(s)).collect();
    trier(&mut plat);
    trier(&mut voulu);
    let posees: BTreeSet<&String> = m.entrees.iter().map(|e| &e.objet).collect();
    plat == voulu && posees == fiche.fournee.keys().collect()
}

// ---------------------------------------------------------------------------------------
// Les gestes
// ---------------------------------------------------------------------------------------

/// Vrai si le colon a cette machine : une suffit, elle se pose partout (Preda, 16/12).
pub fn possede(c: &CatalogueCuisine, etat: &EtatBase, id: &str) -> bool {
    c.machine(id)
        .is_some_and(|m| m.achat.is_none() || etat.stock(id) >= 1.0 - EPSILON)
}

/// Le plan tient dans la Cuisine : la ration, les places, les machines possédées.
fn verifier(d: &Donnees, etat: &EtatBase, m: &MontageCuisine) -> Result<(), Refus> {
    if !etat.connecte(IdBatiment::Cuisine) {
        return Err(Refus::PasInstalle);
    }
    let c = &d.cuisine;
    let niveau = etat.niveau(IdBatiment::Cuisine);
    let fiche = c.ration(&m.ration).ok_or(Refus::RecetteInconnue)?;
    if fiche.niveau > niveau {
        return Err(Refus::DemandeInvalide);
    }
    let posees: usize = m.entrees.iter().map(|e| e.machines.len()).sum();
    if m.entrees.len() > c.entrees_max(niveau) || posees > c.machines_max(niveau) {
        return Err(Refus::PlusDePlace);
    }
    let longue = |e: &EntreeCuisine| e.machines.len() > c.regles.machines_par_entree as usize;
    if m.entrees.is_empty() || m.entrees.iter().any(longue) || calculer(c, &m.entrees).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    if m.entrees
        .iter()
        .flat_map(|e| &e.machines)
        .any(|id| !possede(c, etat, id))
    {
        return Err(Refus::ObjetAbsent);
    }
    Ok(())
}

/// Inscrit la façon de faire au livre, si elle n'y est pas.
fn inscrire(etat: &mut EtatBase, m: &MontageCuisine, instant: i64) {
    let versions = etat.cuisine.livre.entry(m.ration.clone()).or_default();
    if versions.iter().all(|v| v.entrees != m.entrees) {
        versions.push(VersionRecette {
            entrees: m.entrees.clone(),
            le: instant,
        });
    }
}

/// Goûter le plat : un échantillon de chaque entrée ; le carnet garde ce que donne chaque combinaison.
pub fn gouter(
    d: &Donnees,
    etat: &mut EtatBase,
    m: &MontageCuisine,
    instant: i64,
) -> Result<(), Refus> {
    verifier(d, etat, m)?;
    let c = &d.cuisine;
    for e in &m.entrees {
        crate::actions::prendre(etat, &e.objet, 1.0)?;
        for id in &e.machines {
            if c.machine(id).is_some_and(|x| x.famille == Fonction::Diluer) {
                crate::actions::prendre(etat, &c.regles.eau, 1.0)?;
            }
        }
    }
    for x in calculer(c, &m.entrees).unwrap_or_default() {
        if !x.absorbee && !etat.cuisine.connait(&x.cle) {
            etat.cuisine.carnet.push(NoteCuisine {
                code: ecrire(&x.code),
                cle: x.cle,
            });
        }
    }
    etat.cuisine.gouts += 1;
    if conforme(c, m) {
        inscrire(etat, m, instant);
    }
    Ok(())
}

/// Sauvegarder la recette d'une ligne : elle doit être la bonne, et chaque combinaison déjà goûtée.
pub fn sauvegarder(
    d: &Donnees,
    etat: &mut EtatBase,
    ligne: usize,
    m: &MontageCuisine,
    instant: i64,
) -> Result<(), Refus> {
    verifier(d, etat, m)?;
    let c = &d.cuisine;
    if ligne >= c.lignes(etat.niveau(IdBatiment::Cuisine)) {
        return Err(Refus::DemandeInvalide);
    }
    let goutee = calculer(c, &m.entrees)
        .unwrap_or_default()
        .iter()
        .all(|x| x.absorbee || etat.cuisine.connait(&x.cle));
    if !goutee {
        return Err(Refus::PlatPasGoute);
    }
    if !conforme(c, m) {
        return Err(Refus::PasLaRecette);
    }
    if etat.cuisine.lignes.len() <= ligne {
        etat.cuisine
            .lignes
            .resize_with(ligne + 1, LigneCuisine::default);
    }
    if etat.cuisine.lignes[ligne].serie.is_some() {
        return Err(Refus::LigneEnProduction);
    }
    etat.cuisine.lignes[ligne].recette = Some(m.clone());
    inscrire(etat, m, instant);
    Ok(())
}

/// Ce que prend une fournée : les denrées de la ration et l'eau.
pub fn besoins(c: &CatalogueCuisine, m: &MontageCuisine) -> BTreeMap<String, f64> {
    let (Some(fiche), Some(x)) = (c.ration(&m.ration), mesurer(c, m)) else {
        return BTreeMap::new();
    };
    let mut b = fiche.fournee.clone();
    if x.eau_l > 0.0 {
        b.insert(c.regles.eau.clone(), x.eau_l);
    }
    b
}

/// Lancer une série de fournées de la recette d'une ligne.
pub fn lancer(d: &Donnees, etat: &mut EtatBase, ligne: usize, fournees: u32) -> Result<(), Refus> {
    let c = &d.cuisine;
    if ligne >= c.lignes(etat.niveau(IdBatiment::Cuisine)) {
        return Err(Refus::DemandeInvalide);
    }
    let l = etat.cuisine.lignes.get(ligne).cloned().unwrap_or_default();
    let m = l.recette.ok_or(Refus::RecetteInconnue)?;
    if l.serie.is_some() {
        return Err(Refus::LigneEnProduction);
    }
    if fournees == 0 || fournees > c.regles.fournees_max {
        return Err(Refus::QuantiteInvalide);
    }
    verifier(d, etat, &m)?;
    let x = mesurer(c, &m).ok_or(Refus::DemandeInvalide)?;
    let n = f64::from(fournees);
    for (objet, q) in besoins(c, &m) {
        crate::actions::prendre(etat, &objet, q * n)?;
    }
    etat.cuisine.lignes[ligne].serie = Some(SerieCuisine {
        objet: m.ration.clone(),
        fournees,
        rations: x.rations * fournees,
        epluchures: x.epluchures * n,
        mw: x.mw,
        duree_s: x.temps_s * n,
        reste_s: x.temps_s * n,
    });
    Ok(())
}

// ---------------------------------------------------------------------------------------
// Le temps
// ---------------------------------------------------------------------------------------

fn series(etat: &EtatBase) -> impl Iterator<Item = &SerieCuisine> {
    let branchee = etat.connecte(IdBatiment::Cuisine);
    etat.cuisine
        .lignes
        .iter()
        .filter(move |_| branchee)
        .filter_map(|l| l.serie.as_ref())
}

/// La puissance des machines qui tournent.
pub fn mw(etat: &EtatBase) -> f64 {
    series(etat).map(|s| s.mw).sum()
}

/// Rations par heure à plein régime, toutes lignes ensemble.
pub fn rations_h(etat: &EtatBase) -> f64 {
    series(etat)
        .map(|s| f64::from(s.rations) / s.duree_s.max(RIEN) * 3600.0)
        .sum()
}

/// La prochaine série finie, en heures, à ce régime.
pub fn prochaine_h(etat: &EtatBase, regime: f64) -> Option<f64> {
    if regime <= 0.0 {
        return None;
    }
    series(etat)
        .map(|s| s.reste_s / 3600.0 / regime)
        .min_by(f64::total_cmp)
}

/// Les fournées avancent de `h` heures ; une série finie se range à l'Entrepôt.
pub fn cuire(d: &Donnees, etat: &mut EtatBase, regime: f64, h: f64, instant: i64) {
    if regime <= 0.0 || !etat.connecte(IdBatiment::Cuisine) {
        return;
    }
    let mut finies = Vec::new();
    for (ligne, l) in etat.cuisine.lignes.iter_mut().enumerate() {
        if let Some(s) = l.serie.as_mut() {
            s.reste_s -= h * 3600.0 * regime;
            if s.reste_s <= RIEN {
                finies.extend(l.serie.take().map(|s| (ligne, s)));
            }
        }
    }
    for (ligne, s) in finies {
        etat.ajouter(&s.objet, f64::from(s.rations));
        etat.ajouter(&d.cuisine.regles.epluchures, s.epluchures);
        etat.pieces_fabriquees += f64::from(s.rations);
        crate::journal::noter(
            etat,
            instant,
            crate::journal::Evenement::RationsPretes {
                ligne,
                objet: s.objet,
                n: s.rations,
            },
        );
    }
}

/// La fraîcheur des denrées de l'Entrepôt : ce qui vient d'arriver fait un nouveau lot, ce qui est parti sort des plus
/// vieux, et un lot trop vieux devient du compost.
pub fn conserver(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    if etat.tutoriel < TUTO_LIBRE {
        return;
    }
    for x in &d.cuisine.denrees {
        let Some(frais) = x.frais_s() else { continue };
        let stock = etat.stock(&x.objet);
        let mut lots = etat.cuisine.lots.remove(&x.objet).unwrap_or_default();
        let mut parti = lots.iter().map(|l| l.kg).sum::<f64>() - stock;
        if parti < -RIEN {
            lots.push(LotDenree {
                kg: -parti,
                perit_le: instant + frais,
            });
        }
        for l in &mut lots {
            let q = parti.clamp(0.0, l.kg);
            l.kg -= q;
            parti -= q;
        }
        let perdu: f64 = lots
            .iter()
            .filter(|l| l.perit_le <= instant)
            .map(|l| l.kg)
            .sum();
        lots.retain(|l| l.perit_le > instant && l.kg > RIEN);
        if !lots.is_empty() {
            etat.cuisine.lots.insert(x.objet.clone(), lots);
        }
        if perdu > RIEN {
            etat.ajouter(&x.objet, -perdu);
            etat.ajouter(&d.cuisine.regles.compost, perdu);
            crate::journal::noter(
                etat,
                instant,
                crate::journal::Evenement::DenreesPerimees {
                    objet: x.objet.clone(),
                    kg: perdu,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::donnees::donnees;
    use crate::types::Ligue;

    const T: i64 = 1_797_206_400;
    const HEURE: i64 = 3600;
    const TARTE: &str = "fraises, fraises deshydrateur, fraises deshydrateur";

    /// Les recettes précises (outils/recherche.js de la maquette).
    const PRECISES: [(&str, &str); 6] = [
        ("tarte_fraises", TARTE),
        ("galette_racines", "racines four deshydrateur, racines couteau, racines couteau"),
        ("barre_proteinee", "proteine, proteine four four, proteine couteau"),
        ("compote_poires", "poires, poires couteau, poires diluteur four"),
        ("poelee_forestiere", "champignons_verts, champignons_verts deshydrateur, champignons_rouges mixeur couteau four, champignons_verts"),
        ("bouillon", "racines couteau diluteur four, gel_nutritif, gel_nutritif"),
    ];

    /// « fraises deshydrateur, fraises » : une entrée par virgule.
    fn montage(ration: &str, texte: &str) -> MontageCuisine {
        let entree = |e: &str| {
            let mut mots = e.split_whitespace();
            EntreeCuisine {
                objet: mots.next().unwrap().into(),
                machines: mots.map(|m| format!("cuisine_{m}")).collect(),
            }
        };
        MontageCuisine {
            ration: ration.into(),
            entrees: texte.split(',').map(entree).collect(),
        }
    }

    fn rations(texte: &str) -> u32 {
        mesurer(&donnees().cuisine, &montage("tarte_fraises", texte))
            .unwrap()
            .rations
    }

    /// Une colonie de Worker avec une Cuisine au niveau voulu, un Déshydrateur et du courant.
    fn cuisine(niveau: u32) -> EtatBase {
        let mut e = EtatBase::neuve(T);
        e.tutoriel = TUTO_LIBRE;
        e.ligue = Some(Ligue::Worker);
        if !e.installes.contains(&IdBatiment::Cuisine) {
            e.installes.push(IdBatiment::Cuisine);
        }
        e.batiments.get_mut(&IdBatiment::Cuisine).unwrap().niveau = niveau;
        e.ajouter("cuisine_deshydrateur", 1.0);
        e
    }

    fn gouter_(m: &MontageCuisine) -> Action {
        Action::GouterPlat { montage: m.clone() }
    }

    fn sauver(m: &MontageCuisine) -> Action {
        Action::SauvegarderCuisine {
            ligne: 0,
            montage: m.clone(),
        }
    }

    fn lancer_(fournees: u32) -> Action {
        Action::LancerCuisine { ligne: 0, fournees }
    }

    #[test]
    fn les_machines_agissent_comme_dans_la_maquette() {
        let c = &donnees().cuisine;
        for (texte, attendu) in [
            ("fraises couteau", "9"),
            ("racines couteau", "6"),
            ("fraises deshydrateur", "A"),
            ("fraises lyophilisateur", "A"),
            ("fraises four", "E"),
            ("fraises micro_ondes", "E"),
            ("fraises tamis", "A"),
            ("fraises presse", "9"),
            ("fraises broyeur", "A A 9 9"),
            ("fraises diluteur", "I 1"),
            ("fraises mixeur deshydrateur, fraises", "A A"),
        ] {
            let m = montage("tarte_fraises", texte);
            let code = ecrire(&calculer(c, &m.entrees).unwrap()[0].code).join(" ");
            assert_eq!(code, attendu, "{texte}");
        }
        assert!(calculer(c, &montage("tarte_fraises", "fraises mixeur").entrees).is_none());
    }

    #[test]
    fn chaque_ration_a_sa_recette_precise() {
        let c = &donnees().cuisine;
        for (id, texte) in PRECISES {
            let r = c.ration(id).unwrap();
            let m = montage(id, texte);
            assert!(conforme(c, &m), "{id}");
            let x = mesurer(c, &m).unwrap();
            assert_eq!((x.pertes, x.rations), (r.ref_pertes, 3), "{id}");
            let etapes: usize = m.entrees.iter().map(|e| e.machines.len()).sum();
            assert_eq!(etapes, r.ref_etapes as usize, "{id}");
            // Son énergie est celle de la fiche, à l'arrondi près.
            let e = x.mw * x.temps_s / 3.0;
            assert!((e - r.ref_energie).abs() < 1.0, "{id} : {e}");
            // Elle tient dans une Cuisine du niveau où on la vise (la galette demande le niveau 5).
            assert!(m.entrees.len() <= c.entrees_max(r.niveau), "{id}");
            assert!(etapes <= c.machines_max(r.niveau.max(5)), "{id}");
        }
    }

    #[test]
    fn les_detours_perdent_et_les_gen_2_gagnent() {
        assert_eq!(rations(TARTE), 3);
        assert_eq!(rations("fraises, fraises moulin tamis"), 2);
        assert_eq!(rations("fraises moulin moulin tamis"), 1);
        assert_eq!(
            rations("fraises, fraises lyophilisateur, fraises lyophilisateur"),
            4
        );
        assert_eq!(
            rations("fraises, fraises lyophilisateur, fraises deshydrateur"),
            3
        );
    }

    #[test]
    fn gouter_puis_sauvegarder_puis_produire() {
        let d = donnees();
        let mut e = cuisine(1);
        e.ajouter("fraises", 160.0);
        let m = montage("tarte_fraises", TARTE);
        assert_eq!(jouer(&mut e, &sauver(&m), T), Err(Refus::PlatPasGoute));
        jouer(&mut e, &gouter_(&m), T).unwrap();
        assert_eq!(e.stock("fraises"), 157.0);
        assert_eq!(e.cuisine.carnet.len(), 2);
        assert_eq!(e.cuisine.livre["tarte_fraises"].len(), 1);
        jouer(&mut e, &sauver(&m), T).unwrap();
        assert_eq!(e.cuisine.livre["tarte_fraises"].len(), 1);
        assert_eq!(jouer(&mut e, &lancer_(4), T), Err(Refus::ObjetAbsent));
        jouer(&mut e, &lancer_(3), T).unwrap();
        assert_eq!(e.stock("fraises"), 7.0);
        assert_eq!(jouer(&mut e, &lancer_(1), T), Err(Refus::LigneEnProduction));
        let bilan = crate::bilan::calculer(&e);
        assert!(bilan.consommation_mw[&IdBatiment::Cuisine] > 1.0);
        assert!(bilan.regime_cuisine > 0.0);
        // Trois fournées de 51 s : tout arrive à la fin de la série.
        crate::temps::avancer(&mut e, T + 60);
        assert_eq!(e.stock("tarte_fraises"), 0.0);
        crate::temps::avancer(&mut e, T + HEURE);
        assert_eq!(e.stock("tarte_fraises"), 9.0);
        assert!(e.stock(&d.cuisine.regles.epluchures) > 0.0);
        assert!(e.cuisine.lignes[0].serie.is_none());
    }

    #[test]
    fn un_mauvais_plat_apprend_mais_ne_se_sauvegarde_pas() {
        let mut e = cuisine(1);
        e.ajouter("fraises", 10.0);
        let m = montage("tarte_fraises", "fraises couteau");
        jouer(&mut e, &gouter_(&m), T).unwrap();
        assert_eq!(e.cuisine.carnet[0].cle, "fraises>couper");
        assert_eq!(e.cuisine.carnet[0].code, ["9"]);
        assert!(e.cuisine.livre.is_empty());
        assert_eq!(jouer(&mut e, &sauver(&m), T), Err(Refus::PasLaRecette));
        // Une machine qu'on n'a pas, une ration d'un niveau plus haut, trop de machines.
        for (r, t, refus) in [
            ("tarte_fraises", "fraises four", Refus::ObjetAbsent),
            ("bouillon", "racines", Refus::DemandeInvalide),
            (
                "tarte_fraises",
                "fraises couteau couteau, fraises couteau couteau",
                Refus::PlusDePlace,
            ),
        ] {
            assert_eq!(
                jouer(&mut e, &gouter_(&montage(r, t)), T),
                Err(refus),
                "{t}"
            );
        }
    }

    #[test]
    fn sans_courant_la_serie_attend() {
        let mut e = cuisine(1);
        e.ajouter("fraises", 200.0);
        let m = montage("tarte_fraises", TARTE);
        for a in [gouter_(&m), sauver(&m), lancer_(1)] {
            jouer(&mut e, &a, T).unwrap();
        }
        e.centrale.stock.clear();
        crate::temps::avancer(&mut e, T + 2 * HEURE);
        assert!(e.cuisine.lignes[0].serie.is_some());
        assert_eq!(e.stock("tarte_fraises"), 0.0);
    }

    #[test]
    fn les_denrees_perissent_le_lot_le_plus_vieux_d_abord() {
        let frais = donnees()
            .cuisine
            .denree("fraises")
            .and_then(FicheDenree::frais_s)
            .unwrap();
        // Trois jours de jeu : un peu moins de six heures réelles.
        assert_eq!(frais, 20_160);
        let mut e = cuisine(1);
        e.ajouter("fraises", 30.0);
        e.ajouter("proteine", 5.0);
        crate::temps::avancer(&mut e, T + 1);
        e.ajouter("fraises", 50.0);
        crate::temps::avancer(&mut e, T + 2 * HEURE);
        // Quarante de moins : les trente vieilles, puis dix nouvelles.
        e.ajouter("fraises", -40.0);
        crate::temps::avancer(&mut e, T + 1 + frais);
        assert_eq!((e.stock("fraises"), e.stock("compost")), (40.0, 0.0));
        crate::temps::avancer(&mut e, T + 2 * HEURE + frais);
        assert_eq!((e.stock("fraises"), e.stock("compost")), (0.0, 40.0));
        assert_eq!(e.stock("proteine"), 5.0);
        assert!(e.cuisine.lots.is_empty());
    }

    #[test]
    fn le_client_ne_recoit_pas_les_codes() {
        let texte = serde_json::to_string(&donnees().cuisine.denrees).unwrap();
        assert!(texte.contains("fraises") && !texte.contains("code"));
    }

    /// D1435 : l'huile est retirée ; une base qui en avait, et ses rations « supérieures », la retrouvent sans perte.
    #[test]
    fn l_huile_retiree_est_remboursee() {
        let d = donnees();
        let vieux = r#"{"ration":"tarte_fraises","entrees":[],"huile":true}"#;
        assert!(serde_json::from_str::<MontageCuisine>(vieux).is_ok());
        let mut e = EtatBase::neuve(0);
        e.version = 23;
        let tx = e.tx;
        e.ajouter("huile", 4.0);
        e.ajouter("tarte_fraises_sup", 2.0);
        e.mettre_a_jour();
        assert_eq!(e.tx, tx + 40);
        assert_eq!((e.stock("huile"), e.stock("tarte_fraises")), (0.0, 2.0));
        assert!(d.objet("huile").is_none() && d.objet("tarte_fraises_sup").is_none());
    }
}
