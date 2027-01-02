//! D2061 : les chiffres des tranchées (`donnees/tranchees.toml`), et les pièges au catalogue.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::terrain::{Piege, Sorte};
use crate::donnees::{Article, Donnees, FicheObjet, Ingredient, RecetteFaconneuse};
use crate::types::Ligue;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesTranchees {
    /// Une tuile : tant d'heures d'un Robx Gen I.
    pub tuile_h: f64,
    pub equipe: usize,
    pub monteurs: usize,
    pub robx_max: usize,
    /// Monter un piège, selon sa génération.
    pub pose_h: Vec<f64>,
    /// D2082 : monter une tourelle, la démonter (heures d'un Robx Gen I), et fabriquer un piège (fois la durée de sa recette).
    pub tourelle_h: f64,
    pub demonte_h: f64,
    pub fabrique_h: f64,
    /// Les pièges que l'on peut commander d'avance au Chantier.
    pub atelier_max: usize,
    pub prevu_max: usize,
    pub depart: Vec<(String, u32)>,
    pub bunker: ReglesBunker,
    pub horde: ReglesHordeEcran,
    pub raid: ReglesRaidEcran,
    pub terrier: ReglesTerrier,
    pub atelier: ReglesPieges,
    #[serde(rename = "piege")]
    pub pieges: Vec<FichePiege>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBunker {
    pub objet: String,
    pub pose: f64,
    pub mieux: Vec<f64>,
    pub repare_par_objet: f64,
    pub bras: usize,
    pub mieux_h: f64,
    pub repare_h: f64,
    pub use_jour: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesHordeEcran {
    pub gru_par_force: Vec<[f64; 2]>,
    pub cuir: Vec<[f64; 2]>,
    pub colosse_des: f64,
    pub foule_max: f64,
    pub tenue_x: f64,
    pub passee_x: f64,
    pub moral: [f64; 2],
    pub munitions_x: f64,
    pub tirages: usize,
}

/// D2084 : ce que valent, dans les tranchées, la solidité et les armes d'une flotte qui attaque.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRaidEcran {
    pub pv: f64,
    pub coup: f64,
    pub tir: f64,
    pub base: f64,
    /// Une colonie déjà à terre demande encore les coups que valent tant de points : ceux qui la gardent ont le temps de tirer.
    pub plancher: f64,
    pub en_vol: [f64; 2],
    pub colonnes_des: usize,
}

/// D2089 : les terriers qui tiennent les mines.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesTerrier {
    /// Combien de vagues dans chacun, une mine par ligne.
    pub vagues: Vec<usize>,
    /// Le premier : les petites bêtes de chaque vague.
    pub premier: Vec<f64>,
    /// Les suivants, à la mesure d'une base de tant de niveaux par ligne, de la première vague à la dernière.
    pub niveau_par_ligne: u32,
    pub rampe: [f64; 2],
    pub cracheurs_des: usize,
    pub part_cracheurs: f64,
    pub ailes_des: usize,
    pub part_ailes: f64,
    pub colosse_des: usize,
    pub part_colosse: f64,
    pub deux_entrees: f64,
    pub degats_x: f64,
    pub degats_max: f64,
    pub jamais_plus_de: f64,
    pub biomasse_par_bete: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPieges {
    pub mieux_x: Vec<f64>,
    pub niveau: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichePiege {
    pub id: String,
    pub poids_kg: f64,
    pub valeur: f64,
    pub duree: f64,
    pub entrees: Vec<Ingredient>,
}

const RACINE: &str = "piege_";

/// L'objet de l'Entrepôt qui donne ce piège : `piege_pics_2`.
pub fn objet(p: Piege) -> String {
    format!("{RACINE}{}_{}", p.k.nom(), p.n)
}
/// Le piège que donne cet objet.
pub fn piege(objet: &str) -> Option<Piege> {
    let (nom, n) = objet.strip_prefix(RACINE)?.rsplit_once('_')?;
    let p = Piege {
        k: Sorte::lue(nom)?,
        n: n.parse().ok()?,
    };
    (p.n >= 1 && p.n <= generations(p.k)).then_some(p)
}
/// La barricade n'a qu'une génération.
fn generations(k: Sorte) -> u8 {
    if k == Sorte::Barricade {
        1
    } else {
        3
    }
}

/// Une valeur en ligne droite entre deux points d'une table (niveau, valeur).
pub fn entre(table: &[[f64; 2]], x: f64) -> f64 {
    let Some(i) = table.iter().position(|p| p[0] >= x) else {
        return table.last().map_or(0.0, |p| p[1]);
    };
    let [b, vb] = table[i];
    match i.checked_sub(1).map(|j| table[j]) {
        Some([a, va]) => va + (vb - va) * (x - a) / (b - a).max(1e-9),
        None => vb,
    }
}

/// Les pièges deviennent des objets : un Worker les fabrique au Constructeur, les autres les trouvent ou les lui achètent. L'État
/// vend cher la première génération tant que personne n'en propose (D2045).
pub fn deployer(d: &mut Donnees) {
    let r = d.tranchees.clone();
    let compagnie = d.flottes.tourelles.compagnie.clone();
    let secours = d.metropole.regles.secours_x;
    for f in &r.pieges {
        let Some(k) = Sorte::lue(&f.id) else {
            continue;
        };
        let (mut valeur, mut avant) = (f.valeur, None::<String>);
        for n in 1..=generations(k) {
            let id = objet(Piege { k, n });
            let x = if n == 1 {
                1.0
            } else {
                r.atelier.mieux_x[n as usize - 2]
            };
            if n > 1 {
                valeur += f.valeur * x;
            }
            d.objets.objets.push(FicheObjet {
                id: id.clone(),
                categorie: "defense".into(),
                vrac: false,
                poids_kg: f.poids_kg,
                liquide: false,
            });
            d.metropole.articles.push(Article {
                objet: id.clone(),
                compagnie: compagnie.clone(),
                ligue: None,
                aussi: Vec::new(),
                achat: (n == 1).then(|| (f.valeur * secours).round()),
                vente: None,
                valeur: Some(valeur.round()),
                secours: n == 1,
            });
            let mut entrees: Vec<Ingredient> = f
                .entrees
                .iter()
                .map(|e| Ingredient {
                    objet: e.objet.clone(),
                    quantite: (e.quantite * x).ceil(),
                })
                .collect();
            entrees.extend(avant.take().map(|objet| Ingredient {
                objet,
                quantite: 1.0,
            }));
            let niveau = r.atelier.niveau[n as usize - 1];
            d.production.constructeur.recettes.push(RecetteFaconneuse {
                id: id.clone(),
                sortie: id.clone(),
                quantite: 1.0,
                entrees,
                module: None,
                ligue: Some(Ligue::Worker),
                dechets: Vec::new(),
                duree: Some(f.duree * x),
                niveau: (niveau > 0).then_some(niveau),
                rayon: Some("pieges".into()),
            });
            avant = Some(id);
        }
    }
}
