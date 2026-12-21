//! D1156 (lot T3, PLAN-ECONOMIE-TERRAN § 3.4 bis) puis D1157 (§ 3.4 ter ; Preda, 17/12) : la Capitale fabrique les
//! munitions, le carburant et les plaques de ses bastions avec les bâtiments d'une colonie, de très haut niveau et aux
//! meilleures recettes, sur son stock :
//!
//! ```text
//! sol (plusieurs km) ─ Foreuse ─→ roche profonde
//! roche profonde ─ Raffinerie ─→ ferrite, charbon, pétrole (+ teidite, cuprite, scories, vendues)
//! pétrole, charbon ─ Raffinerie ─→ carburant
//! ferrite ─ Fonderie ─→ lingots de fer (32 kg → 16 kg)
//! lingots ─ Façonneuse ─→ plaques et vis (les montages de la maquette qui tirent le plus d'un lingot)
//! 1 plaque + 2 vis ─ Assembleuse ─→ 20 kg de munitions
//! 6 plaques + 12 vis ─ Assembleuse ─→ 1 tourelle de garnison (D1158, avant les munitions)
//! Résidence ─→ habitants (D1159, à la productivité de ses habitations)
//! 10 habitants + 300 kg de munitions + 1,25 plaque ─ Caserne ─→ 1 escouade de Prédaciens (D1159)
//! ```
//!
//! D1157 : « la Capitale extrait du sol ses ressources, comme la colonie » ; les infrastructures de la carte règlent sa
//! productivité (une mine à 0 % : −20 % sur sa Foreuse) ; « toujours un ou deux jours de réserve » ; « le niveau de
//! départ ne doit pas permettre d'alimenter tous les bastions actifs » : chaque atelier part sous le besoin et la
//! Capitale se développe d'un niveau à la fois, dans l'atelier le plus en retard.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{debit_au_niveau, Donnees};

/// Le niveau le plus haut d'un bâtiment de la Capitale (Q-TER18).
pub const NIVEAU_MAX: u32 = 500;
pub const CHARBON: &str = "charbon";
pub const PETROLE: &str = "petrole";
const FERRITE: &str = "ferrite";
const LINGOT: &str = "lingot_fer";
const PLAQUE: &str = "plaque";
const VIS: &str = "vis";
const MUNITIONS: &str = "munitions";
const CARBURANT: &str = "carburant";
/// Ce que la Capitale vend aux Métropoles (ses sous-produits, et ce qui dépasse sa réserve).
pub const EXPORT: &str = "export";

/// Ses ateliers, de l'amont à l'aval.
pub const ATELIERS: [&str; 5] = [
    "foreuse",
    "raffinerie",
    "fonderie",
    "faconneuse",
    "assembleuse",
];

/// D1157 : les réglages de ses ateliers (`capitale.toml [ateliers_capitale]`). PROVISOIRE (Q-K248, Q-K251).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAteliersCapitale {
    /// La roche que tire sa Foreuse.
    pub roche: String,
    pub foreuse_base_kg_h: f64,
    pub foreuse_par_niveau: f64,
    pub foreuse_lignes_tous_les: u32,
    /// La réserve qu'elle vise de chaque flux de sa chaîne (heures de besoin), et celle qu'elle garde avant d'ajouter
    /// la marge à ses envois.
    pub reserve_h: f64,
    pub reserve_min_h: f64,
    pub marge_pct: f64,
    /// Ses ateliers au départ : entre ces parts du besoin.
    pub depart_min_pct: f64,
    pub depart_max_pct: f64,
    /// Un niveau de plus toutes les `developpement_s` secondes réelles, jusqu'à `objectif_pct` % du besoin.
    #[ts(type = "number")]
    pub developpement_s: i64,
    pub objectif_pct: f64,
    /// D1158 : les tourelles de garnison des bastions (l'objet, sa recette en plaques et vis, son temps en assemblages,
    /// et ce qu'elle en prévoit par jour et par bastion en service). PROVISOIRE (Q-K254).
    pub tourelle: String,
    pub tourelle_plaques: f64,
    pub tourelle_vis: f64,
    pub tourelle_assemblages: f64,
    pub tourelles_jour_par_bastion: f64,
    /// D1159 : sa population (Résidence) et sa Caserne.
    pub population: ReglesPopulation,
    /// D1161 (lot T7) : ses besoins du jour, publiés pour les colons.
    pub besoins: crate::decideur_etat::ReglesBesoins,
    #[serde(rename = "infrastructure", default)]
    pub infrastructures: Vec<InfraAteliers>,
    /// D1166 : la réparation de ses infrastructures, et ce que leur font les dangers de la planète.
    pub reparation: ReglesReparationInfra,
    /// D1168 : son Constructeur, qui fabrique les robots ouvriers des Chantiers de l'État.
    pub constructeur: ReglesConstructeur,
    /// D1169 : les Réparateurs de l'État (sa recette au Constructeur, ses flottes).
    pub reparateurs: crate::reparateurs_etat::ReglesReparateursEtat,
}

/// D1168 (Preda, 17/12) : le Constructeur de la Capitale (`capitale.toml [ateliers_capitale.constructeur]`).
/// PROVISOIRE (Q-K262).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesConstructeur {
    /// L'objet robot ouvrier, et sa recette.
    pub robot: String,
    pub robot_plaques: f64,
    pub robot_vis: f64,
    /// Au plus tant de robots par heure.
    pub robots_h: f64,
    /// Il en fabrique tant que sa réserve n'en a pas tant.
    pub reserve: f64,
    /// Les robots au plus par structure, et par lot d'un bastion.
    pub robots_max: u32,
    pub robots_par_lot: f64,
}

/// D1166 (D1164) : la réparation des infrastructures de la carte (`capitale.toml [ateliers_capitale.reparation]`).
/// PROVISOIRE (Q-K260).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesReparationInfra {
    /// Les plaques posées par point d'état (par les robots de son Chantier, D1167).
    pub plaques_par_pct: f64,
    /// La Capitale garde tant de % de sa réserve visée de plaques (pour le front).
    pub garde_pct: f64,
    /// Un danger de la planète qui la couvre lui ôte tant de % par heure.
    pub evenement_pct_h: f64,
    /// Les sortes de dangers qui l'abîment.
    pub evenements: Vec<String>,
}

/// D1159 (lot T5, PLAN § 3.6) : la Résidence et la Caserne de la Capitale (`capitale.toml [ateliers_capitale.population]`).
/// PROVISOIRE (Q-TER11, Q-TER12, Q-K255).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPopulation {
    pub habitant: String,
    pub escouade: String,
    pub habitants_base: f64,
    pub habitants_par_niveau: f64,
    pub naissances_h: f64,
    pub naissances_par_niveau: f64,
    pub habitants_depart: f64,
    pub escouade_habitants: f64,
    pub escouade_munitions_kg: f64,
    pub escouade_plaques: f64,
    #[ts(type = "number")]
    pub escouade_s: i64,
    pub caserne_lignes: u32,
    pub escouades_jour_par_bastion: f64,
    pub escouades_par_lot: f64,
}

impl ReglesPopulation {
    /// Les habitants que loge sa Résidence à ce niveau (son chantier).
    pub fn habitants_max(&self, residence: f64) -> f64 {
        self.habitants_base + self.habitants_par_niveau * residence.max(0.0)
    }

    /// Ses naissances par heure à ce niveau, à pleine productivité.
    pub fn naissances(&self, residence: f64) -> f64 {
        self.naissances_h + self.naissances_par_niveau * residence.max(0.0)
    }

    /// Les escouades que sa Caserne forme par heure, à pleine allure.
    pub fn caserne_h(&self) -> f64 {
        f64::from(self.caserne_lignes) * 3600.0 / self.escouade_s.max(1) as f64
    }
}

/// D1157 : ce que sert une sorte d'infrastructure de la carte.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct InfraAteliers {
    pub sorte: String,
    pub ateliers: Vec<String>,
    pub part_pct: f64,
}

/// La meilleure façon de faire une pièce à la Façonneuse : un montage de la maquette (`exemples.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct Montage {
    pub exemple: String,
    /// Les pièces qu'un lingot donne.
    pub pieces_par_lingot: f64,
    /// Le temps d'une pièce au niveau 1 (s) : celui de la pièce × (1 + cases / 100), comme une ligne de colon.
    pub temps_piece_s: f64,
}

/// Le montage le plus efficace pour cette pièce en fer : le plus de pièces par lingot, puis le plus rapide.
pub fn montage(d: &Donnees, piece: &str) -> Option<Montage> {
    static CACHE: OnceLock<BTreeMap<String, Montage>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            #[derive(Deserialize)]
            struct Ex {
                id: String,
                piece: String,
                metal: String,
            }
            let liste: Vec<Ex> =
                serde_json::from_str(include_str!("faconneuse/exemples.json")).unwrap_or_default();
            let mut meilleurs: BTreeMap<String, Montage> = BTreeMap::new();
            for ex in liste.into_iter().filter(|e| e.metal == "fer") {
                let Some(m) = crate::faconneuse::exemple(&ex.id) else {
                    continue;
                };
                let Some(mesures) = crate::faconneuse::tester(&d.faconneuse_lignes, &m) else {
                    continue;
                };
                let pieces = f64::from(mesures.produits.get(&ex.piece).copied().unwrap_or(0));
                if !mesures.conforme() || pieces <= 0.0 || mesures.coulees == 0 {
                    continue;
                }
                let base = d
                    .faconneuse_lignes
                    .piece(&ex.piece)
                    .map_or(10.0, |p| p.base_s);
                let candidat = Montage {
                    exemple: ex.id.clone(),
                    pieces_par_lingot: pieces / f64::from(mesures.coulees),
                    temps_piece_s: base * (1.0 + f64::from(mesures.cases) / 100.0),
                };
                let mieux = meilleurs.get(&ex.piece).is_none_or(|a| {
                    candidat.pieces_par_lingot > a.pieces_par_lingot + 1e-9
                        || ((candidat.pieces_par_lingot - a.pieces_par_lingot).abs() < 1e-9
                            && candidat.temps_piece_s < a.temps_piece_s)
                });
                if mieux {
                    meilleurs.insert(ex.piece, candidat);
                }
            }
            meilleurs
        })
        .get(piece)
        .cloned()
}

/// Ce que donne 1 kg de cet objet à la Raffinerie (part de `sortie`).
fn part(d: &Donnees, entree: &str, sortie: &str) -> f64 {
    d.production
        .raffinerie
        .sorties_de(&d.roches, entree)
        .and_then(|s| s.iter().find(|p| p.objet == sortie))
        .map_or(0.0, |p| p.part)
}

/// La recette des munitions de l'Assembleuse : (munitions par assemblage, plaques, vis).
fn recette_munitions(d: &Donnees) -> (f64, f64, f64) {
    d.production
        .assembleuse
        .recettes
        .iter()
        .find(|r| r.sortie == MUNITIONS)
        .map_or((20.0, 1.0, 2.0), |r| {
            let q = |o: &str| {
                r.entrees
                    .iter()
                    .find(|i| i.objet == o)
                    .map_or(0.0, |i| i.quantite)
            };
            (r.quantite, q(PLAQUE), q(VIS))
        })
}

/// Foreuse : la roche qu'elle tire par heure au niveau `n` (comme la Raffinerie : ses lignes, chacune au débit du niveau).
pub fn foreuse_kg_h(d: &Donnees, n: u32) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let r = &d.capitale.ateliers_capitale;
    let lignes = 1 + n / r.foreuse_lignes_tous_les.max(1);
    f64::from(lignes) * debit_au_niveau(r.foreuse_base_kg_h, r.foreuse_par_niveau, n)
}

/// Raffinerie : la matière qu'elle traite par heure au niveau `n`.
pub fn raffinerie_kg_h(d: &Donnees, n: u32) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let r = &d.production.raffinerie;
    let lignes = 1 + n / r.lignes_tous_les.max(1);
    f64::from(lignes) * debit_au_niveau(r.base_kg_h, r.par_niveau, n)
}

/// Fonderie : le minerai qu'elle fond par heure au niveau `n` (D1153 : 1 + n/10 lignes).
pub fn fonderie_kg_h(d: &Donnees, n: u32) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let f = &d.production.fonderie;
    f.lignes(n) as f64 * debit_au_niveau(f.base_kg_h, f.par_niveau, n)
}

/// Façonneuse : les lignes au niveau `n` (D339 : une tous les 10 niveaux, 11 au plus).
pub fn faconneuse_lignes(n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        crate::faconneuse::nb_lignes(n) as u32
    }
}

/// Façonneuse : les pièces qu'une ligne de ce montage fait par heure au niveau `n` (D356, D1153).
pub fn faconneuse_pieces_h(m: &Montage, n: u32) -> f64 {
    3600.0 / (m.temps_piece_s * crate::faconneuse::facteur_niveau(n)).max(1e-6)
}

/// Assembleuse : ses assemblages par heure au niveau `n` (D1157 : une ligne de plus tous les 10 niveaux, dès le début,
/// comme celle des colons).
pub fn assembleuse_h(d: &Donnees, n: u32) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let a = &d.production.assembleuse;
    a.lignes(n) as f64 * debit_au_niveau(a.base_par_h, a.par_niveau, n)
}

/// Ce qu'il faut à la Capitale par heure pour ses bastions en service.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Besoins {
    pub en_service: usize,
    pub munitions_kg_h: f64,
    pub carburant_kg_h: f64,
    /// Dont les plaques des bastions (D1158 : envoyées par ses trains).
    pub plaques_bastions_h: f64,
    /// D1158 : les tourelles de garnison qu'elle prévoit pour ses bastions.
    pub tourelles_h: f64,
    /// D1159 : les escouades qu'elle prévoit de former pour eux.
    pub escouades_h: f64,
    pub assemblages_h: f64,
    pub plaques_h: f64,
    pub vis_h: f64,
    pub lingots_h: f64,
    pub ferrite_kg_h: f64,
    /// La roche que sa Foreuse doit tirer, et le pétrole et le charbon qu'elle en raffine pour le carburant.
    pub roche_kg_h: f64,
    pub petrole_kg_h: f64,
    pub charbon_kg_h: f64,
    /// Ce que sa Raffinerie traite en tout.
    pub raffinerie_kg_h: f64,
}

/// Ce qu'il faut à la Capitale pour `en_service` bastions (munitions et carburant au plus de ce qu'ils peuvent recevoir
/// par heure, plus les plaques qu'elle leur doit).
pub fn besoins(d: &Donnees, en_service: usize) -> Besoins {
    let n = en_service as f64;
    let munitions = n * d.front.munitions_kg_h;
    let carburant = n * d.front.carburant_kg_h;
    let (par_assemblage, plaques_a, vis_a) = recette_munitions(d);
    let rt = &d.capitale.ateliers_capitale;
    let tourelles = n * rt.tourelles_jour_par_bastion / 24.0;
    // D1159 : ses escouades prennent des munitions et des plaques à la Caserne.
    let pop = &rt.population;
    let escouades = n * pop.escouades_jour_par_bastion / 24.0;
    let assemblages_munitions =
        (munitions + escouades * pop.escouade_munitions_kg) / par_assemblage.max(1e-9);
    let assemblages = assemblages_munitions + tourelles * rt.tourelle_assemblages;
    let plaques_bastions = n * d.front.plaques_capitale_h;
    let plaques = assemblages_munitions * plaques_a
        + plaques_bastions
        + tourelles * rt.tourelle_plaques
        + escouades * pop.escouade_plaques;
    let vis = assemblages_munitions * vis_a + tourelles * rt.tourelle_vis;
    let lingots = montage(d, PLAQUE).map_or(0.0, |m| plaques / m.pieces_par_lingot)
        + montage(d, VIS).map_or(0.0, |m| vis / m.pieces_par_lingot);
    let ferrite = lingots * d.production.fonderie.minerai_par_lingot;
    let roche_id = &d.capitale.ateliers_capitale.roche;
    let pf = part(d, roche_id, FERRITE);
    let (pp, pc) = (part(d, roche_id, PETROLE), part(d, roche_id, CHARBON));
    let (cp, cc) = (part(d, PETROLE, CARBURANT), part(d, CHARBON, CARBURANT));
    // Assez de roche pour la ferrite, et pour le carburant (le pétrole d'abord, il en donne plus).
    let mut roche = if pf > 0.0 { ferrite / pf } else { 0.0 };
    let par_kg_roche = pp * cp + pc * cc;
    if par_kg_roche > 0.0 {
        roche = roche.max(carburant / par_kg_roche);
    }
    let du_petrole = carburant.min(roche * pp * cp);
    let petrole = if cp > 0.0 { du_petrole / cp } else { 0.0 };
    let charbon = if cc > 0.0 {
        (carburant - du_petrole).max(0.0) / cc
    } else {
        0.0
    };
    Besoins {
        en_service,
        munitions_kg_h: munitions,
        carburant_kg_h: carburant,
        plaques_bastions_h: plaques_bastions,
        tourelles_h: tourelles,
        escouades_h: escouades,
        assemblages_h: assemblages,
        plaques_h: plaques,
        vis_h: vis,
        lingots_h: lingots,
        ferrite_kg_h: ferrite,
        roche_kg_h: roche,
        petrole_kg_h: petrole,
        charbon_kg_h: charbon,
        raffinerie_kg_h: roche + petrole + charbon,
    }
}

/// Les lignes de la Façonneuse qu'il faut pour les plaques et pour les vis au niveau `n` (en fractions de ligne).
fn lignes_voulues(d: &Donnees, b: &Besoins, n: u32) -> (f64, f64) {
    let lignes = |piece: &str, voulu: f64| {
        montage(d, piece).map_or(0.0, |m| voulu / faconneuse_pieces_h(&m, n.max(1)))
    };
    (lignes(PLAQUE, b.plaques_h), lignes(VIS, b.vis_h))
}

/// La part du besoin qu'un atelier couvre au niveau `n` (à pleine productivité) ; 1 sans besoin.
pub fn couverture(d: &Donnees, b: &Besoins, atelier: &str, n: u32) -> f64 {
    let ratio = |cap: f64, besoin: f64| {
        if besoin <= 1e-9 {
            1.0
        } else {
            cap / besoin
        }
    };
    match atelier {
        "foreuse" => ratio(foreuse_kg_h(d, n), b.roche_kg_h),
        "raffinerie" => ratio(raffinerie_kg_h(d, n), b.raffinerie_kg_h),
        "fonderie" => ratio(fonderie_kg_h(d, n), b.ferrite_kg_h),
        "faconneuse" => {
            let (lp, lv) = lignes_voulues(d, b, n);
            ratio(f64::from(faconneuse_lignes(n)), lp + lv)
        }
        "assembleuse" => ratio(assembleuse_h(d, n), b.assemblages_h),
        _ => 1.0,
    }
}

/// Le plus petit niveau (1 à 500) qui couvre cette part du besoin.
pub fn niveau_pour(d: &Donnees, b: &Besoins, atelier: &str, part: f64) -> u32 {
    (1..=NIVEAU_MAX)
        .find(|&n| couverture(d, b, atelier, n) + 1e-9 >= part)
        .unwrap_or(NIVEAU_MAX)
}

/// Un nombre de 0 à 1 tiré de la planète et de l'atelier (toujours le même).
fn tirage(planete: &str, atelier: &str) -> f64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for o in planete.bytes().chain(*b"/").chain(atelier.bytes()) {
        h ^= u64::from(o);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    (h % 10_000) as f64 / 10_000.0
}

/// Les niveaux de ses ateliers.
pub type Niveaux = BTreeMap<String, u32>;

/// D1157 (« le niveau de départ ne doit pas permettre d'alimenter tous les bastions actifs ») : chaque atelier part entre
/// `depart_min_pct` et `depart_max_pct` % du besoin, tiré pour la planète et l'atelier : une Capitale forte en munitions
/// peut être à la ramasse ailleurs.
pub fn niveaux_depart(d: &Donnees, b: &Besoins) -> Niveaux {
    let r = &d.capitale.ateliers_capitale;
    ATELIERS
        .iter()
        .map(|&a| {
            let pct =
                r.depart_min_pct + (r.depart_max_pct - r.depart_min_pct) * tirage(&d.planete, a);
            // Le plus haut niveau qui ne dépasse pas cette part (une ligne de plus fait un saut).
            let mut n = niveau_pour(d, b, a, pct / 100.0).max(1);
            while n > 1 && couverture(d, b, a, n) > pct / 100.0 + 1e-9 {
                n -= 1;
            }
            (a.to_string(), n)
        })
        .collect()
}

/// D1157 (« elle fait des choix… ou focalise tout sur un axe le temps de se développer ») : un niveau de plus, dans
/// l'atelier qui couvre le moins son besoin, tant qu'il est sous `objectif_pct` %. Rend l'atelier choisi.
pub fn developper(d: &Donnees, b: &Besoins, niveaux: &mut Niveaux) -> Option<String> {
    let objectif = d.capitale.ateliers_capitale.objectif_pct / 100.0;
    let (a, _) = ATELIERS
        .iter()
        .map(|&a| {
            let n = niveaux.get(a).copied().unwrap_or(0);
            (a, n, couverture(d, b, a, n))
        })
        .filter(|&(_, n, c)| c < objectif && n < NIVEAU_MAX)
        .min_by(|x, y| x.2.total_cmp(&y.2))
        .map(|(a, _, c)| (a, c))?;
    *niveaux.entry(a.to_string()).or_insert(0) += 1;
    Some(a.to_string())
}

/// D1157 : la productivité de chaque atelier (de 0 à 1) d'après l'état (en %) des infrastructures de la carte : chacune
/// ôte `part_pct` % × ce qui lui manque d'état aux ateliers qu'elle sert.
pub fn productivite(d: &Donnees, etats: &BTreeMap<String, f64>) -> BTreeMap<String, f64> {
    let regles = &d.capitale.ateliers_capitale.infrastructures;
    // D1159 : et sa Résidence (ses habitations).
    let mut p: BTreeMap<String, f64> = ATELIERS
        .iter()
        .chain(&["residence"])
        .map(|a| (a.to_string(), 1.0))
        .collect();
    for m in crate::infrastructures::attaquables(d) {
        let manque = 1.0 - etats.get(&m.id).copied().unwrap_or(100.0).clamp(0.0, 100.0) / 100.0;
        if let Some(r) = regles.iter().find(|r| r.sorte == m.sorte()) {
            for a in &r.ateliers {
                if let Some(x) = p.get_mut(a) {
                    *x -= r.part_pct / 100.0 * manque;
                }
            }
        }
    }
    p.values_mut().for_each(|x| *x = x.clamp(0.0, 1.0));
    p
}

/// D1341 (Preda, 20/12 : « il fournit moins de MW, donc les bâtiments ne fonctionnent pas à 100 % de leur état, ce qui
/// ralentit leur production ») : la productivité quand les Relais énergétiques ne reçoivent que `part_relais` de leur
/// courant : chaque infrastructure travaille comme si son état baissait d'autant.
pub fn productivite_alimentee(
    d: &Donnees,
    etats: &BTreeMap<String, f64>,
    part_relais: f64,
) -> BTreeMap<String, f64> {
    let part = part_relais.clamp(0.0, 1.0);
    let alimentees: BTreeMap<String, f64> = etats
        .iter()
        .map(|(id, pct)| (id.clone(), pct * part))
        .collect();
    let mut toutes = alimentees.clone();
    // Une infrastructure absente compte à 100 % : sous-alimentée, elle aussi baisse.
    for m in crate::infrastructures::attaquables(d) {
        toutes.entry(m.id.clone()).or_insert(100.0 * part);
    }
    productivite(d, &toutes)
}

/// L'allure de ses ateliers : son état (les sabotages, D822), la productivité que lui laissent les infrastructures de la
/// carte (D1157), et ses chantiers (D892) : la Raffinerie d'État pour la Raffinerie, l'Arsenal pour la Fonderie, la
/// Façonneuse et l'Assembleuse.
#[derive(Debug, Clone, PartialEq)]
pub struct Allure {
    pub etat: f64,
    pub raffinerie: f64,
    pub arsenal: f64,
    pub productivite: BTreeMap<String, f64>,
    /// D1159 : le niveau de sa Résidence (son chantier).
    pub residence: f64,
    /// D1161 : l'atelier qu'elle sert d'abord (la loi `priorite_capitale`).
    pub priorite: crate::decideur_etat::Priorite,
    /// D1406, D1411 : la réserve que vise sa chaîne (heures de flux), réglée par le Gouvernement ; sinon les données.
    pub reserve_h: Option<f64>,
}

impl Default for Allure {
    fn default() -> Self {
        Allure {
            etat: 1.0,
            raffinerie: 1.0,
            arsenal: 1.0,
            productivite: BTreeMap::new(),
            residence: 0.0,
            priorite: Default::default(),
            reserve_h: None,
        }
    }
}

impl Allure {
    /// Le facteur d'un atelier.
    pub fn de(&self, atelier: &str) -> f64 {
        let chantier = match atelier {
            "raffinerie" => self.raffinerie,
            "fonderie" | "faconneuse" | "assembleuse" => self.arsenal,
            _ => 1.0,
        };
        self.etat.clamp(0.0, 1.0)
            * self.productivite.get(atelier).copied().unwrap_or(1.0)
            * chantier.max(0.0)
    }
}

/// Un atelier de la Capitale à son niveau : ce qu'il fait par heure, ce qu'il en faut.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BatimentCapitale {
    /// `foreuse`, `raffinerie`, `fonderie`, `faconneuse`, `assembleuse`.
    pub id: String,
    pub niveau: u32,
    /// Le niveau qui couvrirait tout son besoin.
    pub niveau_voulu: u32,
    pub lignes: u32,
    /// Ce qu'il peut faire par heure à ce niveau (à son allure), et ce qu'il en faut pour les bastions en service (kg
    /// de matière, pièces, ou assemblages).
    pub capacite_h: f64,
    pub besoin_h: f64,
    pub unite: String,
    /// Sa productivité (les infrastructures de la carte) et son allure en tout (état, courant, chantiers), de 0 à 1.
    pub productivite: f64,
    pub allure: f64,
    /// Sa consommation à ce niveau (la formule des colons, c0 × (1 + 0,15 (n − 1))).
    pub mw: f64,
}

/// L'état de la Capitale pour ses bastions en service : ses besoins, ses ateliers.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanCapitale {
    pub besoins: Besoins,
    pub batiments: Vec<BatimentCapitale>,
    /// Les lignes de la Façonneuse qui font des plaques, et celles qui font des vis (en fractions).
    pub lignes_plaques: f64,
    pub lignes_vis: f64,
    /// La réserve qu'elle vise (heures de chaque flux).
    pub reserve_h: f64,
    /// Ce que demandent ses ateliers à la Centrale (Q-TER19 : une capacité sans stock).
    pub mw: f64,
    /// L'atelier où elle met son prochain niveau, et quand.
    #[serde(default)]
    pub prochain: Option<String>,
    #[serde(default)]
    #[ts(type = "number")]
    pub prochain_le: i64,
    /// D1159 : sa Résidence et sa Caserne.
    #[serde(default)]
    pub population: PopulationCapitale,
}

/// D1159 : la Résidence de la Capitale (logement, naissances) et sa Caserne (escouades formées par heure).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PopulationCapitale {
    pub residence: f64,
    pub habitants_max: f64,
    /// Ses naissances par heure, à la productivité de ses habitations.
    pub naissances_h: f64,
    pub productivite: f64,
    /// Les escouades que sa Caserne peut former par heure (à son allure), et ce qu'il en faut.
    pub caserne_h: f64,
    pub escouades_h: f64,
}

fn niveau_de(plan: &PlanCapitale, id: &str) -> u32 {
    plan.batiments
        .iter()
        .find(|b| b.id == id)
        .map_or(0, |b| b.niveau)
}

/// La Capitale à ces niveaux, pour ces besoins et à cette allure.
pub fn planifier(d: &Donnees, b: &Besoins, niveaux: &Niveaux, allure: &Allure) -> PlanCapitale {
    use crate::types::IdBatiment as Id;
    let n = |a: &str| niveaux.get(a).copied().unwrap_or(0);
    let mw = |id, niveau: u32| {
        if niveau == 0 {
            0.0
        } else {
            crate::bilan::consommation_batiment_mw(d, id, niveau)
        }
    };
    let (lp, lv) = lignes_voulues(d, b, n("faconneuse"));
    let total = lp + lv;
    let lignes_f = f64::from(faconneuse_lignes(n("faconneuse")));
    // Ses lignes de la Façonneuse, partagées entre plaques et vis comme le besoin.
    let (lignes_plaques, lignes_vis) = if total > 1e-9 {
        let k = (lignes_f / total).min(1.0);
        (lp * k, lv * k)
    } else {
        (0.0, 0.0)
    };
    let pieces = |lp: f64, lv: f64| {
        montage(d, PLAQUE).map_or(0.0, |m| {
            lp * faconneuse_pieces_h(&m, n("faconneuse").max(1))
        }) + montage(d, VIS).map_or(0.0, |m| {
            lv * faconneuse_pieces_h(&m, n("faconneuse").max(1))
        })
    };
    let fiche = |id: &str, besoin: f64, unite: &str, cap: f64, lignes: u32, batiment| {
        let a = allure.de(id);
        BatimentCapitale {
            id: id.into(),
            niveau: n(id),
            niveau_voulu: if besoin > 1e-9 {
                niveau_pour(d, b, id, 1.0)
            } else {
                0
            },
            lignes,
            capacite_h: cap * a,
            besoin_h: besoin,
            unite: unite.into(),
            productivite: allure.productivite.get(id).copied().unwrap_or(1.0),
            allure: a,
            mw: mw(batiment, n(id)),
        }
    };
    let lignes = |tous: u32, niveau: u32| {
        if niveau == 0 {
            0
        } else {
            1 + niveau / tous.max(1)
        }
    };
    let r = &d.capitale.ateliers_capitale;
    let batiments = vec![
        fiche(
            "foreuse",
            b.roche_kg_h,
            "kg",
            foreuse_kg_h(d, n("foreuse")),
            lignes(r.foreuse_lignes_tous_les, n("foreuse")),
            Id::Foreuse,
        ),
        fiche(
            "raffinerie",
            b.raffinerie_kg_h,
            "kg",
            raffinerie_kg_h(d, n("raffinerie")),
            lignes(d.production.raffinerie.lignes_tous_les, n("raffinerie")),
            Id::Raffinerie,
        ),
        fiche(
            "fonderie",
            b.ferrite_kg_h,
            "kg",
            fonderie_kg_h(d, n("fonderie")),
            if n("fonderie") == 0 {
                0
            } else {
                d.production.fonderie.lignes(n("fonderie")) as u32
            },
            Id::Fonderie,
        ),
        fiche(
            "faconneuse",
            b.plaques_h + b.vis_h,
            "pieces",
            pieces(lignes_plaques, lignes_vis),
            faconneuse_lignes(n("faconneuse")),
            Id::Faconneuse,
        ),
        fiche(
            "assembleuse",
            b.assemblages_h,
            "assemblages",
            assembleuse_h(d, n("assembleuse")),
            if n("assembleuse") == 0 {
                0
            } else {
                d.production.assembleuse.lignes(n("assembleuse")) as u32
            },
            Id::Assembleuse,
        ),
    ];
    PlanCapitale {
        besoins: b.clone(),
        mw: batiments.iter().map(|x| x.mw).sum(),
        batiments,
        lignes_plaques,
        lignes_vis,
        reserve_h: allure.reserve_h.unwrap_or(r.reserve_h),
        prochain: None,
        prochain_le: 0,
        population: {
            let p = &r.population;
            let prod = allure.productivite.get("residence").copied().unwrap_or(1.0);
            PopulationCapitale {
                residence: allure.residence,
                habitants_max: p.habitants_max(allure.residence),
                naissances_h: p.naissances(allure.residence) * prod,
                productivite: prod,
                caserne_h: p.caserne_h() * allure.de("caserne"),
                escouades_h: b.escouades_h,
            }
        },
    }
}

/// Ce qu'une fabrication a pris et rendu, par atelier : `(atelier, objet)` → quantité ; `exportees` : les sous-produits
/// qu'elle ne garde pas (vendus aux Métropoles).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fabrication {
    pub entrees: BTreeMap<(String, String), f64>,
    pub sorties: BTreeMap<(String, String), f64>,
    pub exportees: BTreeMap<(String, String), f64>,
}

impl Fabrication {
    fn prendre(&mut self, stock: &mut BTreeMap<String, f64>, bat: &str, objet: &str, q: f64) {
        if q <= 1e-12 {
            return;
        }
        *stock.entry(objet.to_string()).or_insert(0.0) -= q;
        *self
            .entrees
            .entry((bat.to_string(), objet.to_string()))
            .or_insert(0.0) += q;
    }

    fn rendre(&mut self, stock: &mut BTreeMap<String, f64>, bat: &str, objet: &str, q: f64) {
        if q <= 1e-12 {
            return;
        }
        *stock.entry(objet.to_string()).or_insert(0.0) += q;
        *self
            .sorties
            .entry((bat.to_string(), objet.to_string()))
            .or_insert(0.0) += q;
    }

    fn exporter(&mut self, bat: &str, objet: &str, q: f64) {
        if q > 1e-12 {
            *self
                .exportees
                .entry((bat.to_string(), objet.to_string()))
                .or_insert(0.0) += q;
        }
    }

    pub fn est_vide(&self) -> bool {
        self.entrees.is_empty() && self.sorties.is_empty() && self.exportees.is_empty()
    }
}

/// La réserve visée de chaque objet de sa chaîne (quantité) : `reserve_h` heures de son flux.
pub fn reserves(d: &Donnees, b: &Besoins, heures: f64) -> BTreeMap<String, f64> {
    [
        (d.capitale.ateliers_capitale.roche.as_str(), b.roche_kg_h),
        (PETROLE, b.petrole_kg_h),
        (CHARBON, b.charbon_kg_h),
        (FERRITE, b.ferrite_kg_h),
        (LINGOT, b.lingots_h),
        (PLAQUE, b.plaques_h),
        (VIS, b.vis_h),
        (MUNITIONS, b.munitions_kg_h),
        (CARBURANT, b.carburant_kg_h),
        (
            d.capitale.ateliers_capitale.tourelle.as_str(),
            b.tourelles_h,
        ),
        (
            d.capitale.ateliers_capitale.population.escouade.as_str(),
            b.escouades_h,
        ),
    ]
    .into_iter()
    .map(|(o, q)| (o.to_string(), q * heures))
    // D1460 : les rations de ses garnisons.
    .chain(std::iter::once((
        d.flottes.unites.repas.objet.clone(),
        crate::vivres::place_max(&d.front.vivres, b.en_service as f64 * d.front.escouades),
    )))
    .chain(std::iter::once((
        d.capitale.ateliers_capitale.constructeur.robot.clone(),
        d.capitale.ateliers_capitale.constructeur.reserve,
    )))
    .chain(std::iter::once((
        d.capitale.ateliers_capitale.reparateurs.vaisseau.clone(),
        d.capitale.ateliers_capitale.reparateurs.reserve,
    )))
    .collect()
}

/// Ses ateliers tournent `secondes` sur son stock (`stock` : objet → quantité), chacun au débit de son niveau et à son
/// allure, tant qu'il a ses entrées et que son produit est sous sa réserve visée. Chaque étape prend ce que la
/// précédente vient de faire. La Foreuse tire la roche du sol (sans entrée).
pub fn produire(
    d: &Donnees,
    plan: &PlanCapitale,
    stock: &mut BTreeMap<String, f64>,
    secondes: i64,
    allure: &Allure,
    fab: &mut Fabrication,
) {
    let h = secondes.max(0) as f64 / 3600.0;
    if h <= 0.0 {
        return;
    }
    let b = &plan.besoins;
    let visees = reserves(d, b, plan.reserve_h);
    let a = |s: &BTreeMap<String, f64>, o: &str| s.get(o).copied().unwrap_or(0.0).max(0.0);
    let place = |s: &BTreeMap<String, f64>, o: &str| {
        (visees.get(o).copied().unwrap_or(0.0) - a(s, o)).max(0.0)
    };
    let (par_assemblage, plaques_a, vis_a) = recette_munitions(d);
    let roche = d.capitale.ateliers_capitale.roche.as_str();

    // Foreuse : la roche profonde, du sol.
    let q = (foreuse_kg_h(d, niveau_de(plan, "foreuse")) * h * allure.de("foreuse"))
        .min(place(stock, roche));
    fab.rendre(stock, "foreuse", roche, q);

    // Raffinerie : la roche (pour la ferrite), puis le pétrole et le charbon (pour le carburant), sur ses lignes.
    let cap = raffinerie_kg_h(d, niveau_de(plan, "raffinerie")) * h * allure.de("raffinerie");
    let pf = part(d, roche, FERRITE).max(1e-9);
    let (cp, cc) = (part(d, PETROLE, CARBURANT), part(d, CHARBON, CARBURANT));
    let roche_voulue = (place(stock, FERRITE) / pf).min(a(stock, roche));
    let mut carb = place(stock, CARBURANT);
    let petrole_voulu = if cp > 0.0 {
        (carb / cp).min(a(stock, PETROLE))
    } else {
        0.0
    };
    carb -= petrole_voulu * cp;
    let charbon_voulu = if cc > 0.0 {
        (carb.max(0.0) / cc).min(a(stock, CHARBON))
    } else {
        0.0
    };
    let total = roche_voulue + petrole_voulu + charbon_voulu;
    let f = if total > cap { cap / total } else { 1.0 };
    // D1161 : priorité au carburant : le pétrole et le charbon d'abord, la roche a le reste de ses lignes.
    let (fr, fc) = if allure.priorite == crate::decideur_etat::Priorite::Carburant {
        let carb = petrole_voulu + charbon_voulu;
        let fc = if carb > cap { cap / carb } else { 1.0 };
        let reste = (cap - carb * fc).max(0.0);
        let fr = if roche_voulue > reste {
            reste / roche_voulue
        } else {
            1.0
        };
        (fr, fc)
    } else {
        (f, f)
    };
    let gardes = [FERRITE, PETROLE, CHARBON, CARBURANT];
    for (entree, q) in [
        (roche, roche_voulue * fr),
        (PETROLE, petrole_voulu * fc),
        (CHARBON, charbon_voulu * fc),
    ] {
        if q <= 1e-12 {
            continue;
        }
        fab.prendre(stock, "raffinerie", entree, q);
        let sorties: Vec<(String, f64)> = d
            .production
            .raffinerie
            .sorties_de(&d.roches, entree)
            .map(|s| s.iter().map(|p| (p.objet.clone(), p.part)).collect())
            .unwrap_or_default();
        for (objet, part) in sorties {
            if gardes.contains(&objet.as_str()) {
                fab.rendre(stock, "raffinerie", &objet, q * part);
            } else {
                fab.exporter("raffinerie", &objet, q * part);
            }
        }
    }
    // Le pétrole et le charbon au-delà de sa réserve sont vendus.
    for o in [PETROLE, CHARBON] {
        let trop = a(stock, o)
            - visees.get(o).copied().unwrap_or(0.0).max(
                // ce que contient la roche de sa réserve, au moins
                visees.get(roche).copied().unwrap_or(0.0) * part(d, roche, o),
            );
        if trop > 1e-9 {
            fab.prendre(stock, EXPORT, o, trop);
        }
    }

    // Fonderie : la ferrite en lingots (32 kg → 16 kg et des scories, vendues).
    let fo = &d.production.fonderie;
    let ferrite = (fonderie_kg_h(d, niveau_de(plan, "fonderie")) * h * allure.de("fonderie"))
        .min(a(stock, FERRITE))
        .min(place(stock, LINGOT) * fo.minerai_par_lingot);
    if ferrite > 1e-12 {
        let lingots = ferrite / fo.minerai_par_lingot.max(1e-9);
        fab.prendre(stock, "fonderie", FERRITE, ferrite);
        fab.rendre(stock, "fonderie", LINGOT, lingots);
        fab.exporter("fonderie", &fo.dechets, lingots * fo.dechets_par_lingot);
    }

    // Façonneuse : ses lignes de plaques et de vis, sur les lingots.
    let nc = niveau_de(plan, "faconneuse");
    let mut voulu = Vec::new();
    for (piece, lignes) in [(PLAQUE, plan.lignes_plaques), (VIS, plan.lignes_vis)] {
        if let Some(m) = montage(d, piece) {
            let q = (lignes * faconneuse_pieces_h(&m, nc.max(1)) * h * allure.de("faconneuse"))
                .min(place(stock, piece));
            voulu.push((piece, q, m.pieces_par_lingot));
        }
    }
    let lingots_voulus: f64 = voulu.iter().map(|(_, q, ppl)| q / ppl.max(1e-9)).sum();
    let f = if lingots_voulus > a(stock, LINGOT) && lingots_voulus > 0.0 {
        a(stock, LINGOT) / lingots_voulus
    } else {
        1.0
    };
    // D1161 : priorité aux plaques (ou aux réparations) : les plaques d'abord, les vis ont le reste des lingots.
    let mut lingots_libres = a(stock, LINGOT);
    let garde = allure.priorite.garde_plaques();
    for (piece, q, ppl) in voulu {
        let q = if garde {
            let q = q.min(lingots_libres * ppl);
            lingots_libres -= q / ppl.max(1e-9);
            q
        } else {
            q * f
        };
        if q > 1e-12 {
            fab.prendre(stock, "faconneuse", LINGOT, q / ppl.max(1e-9));
            fab.rendre(stock, "faconneuse", piece, q);
        }
    }

    // Assembleuse : d'abord les tourelles de garnison (D1158), puis 1 plaque + 2 vis → 20 kg de munitions.
    let mut capacite =
        assembleuse_h(d, niveau_de(plan, "assembleuse")) * h * allure.de("assembleuse");
    let rt = &d.capitale.ateliers_capitale;
    let tourelles = (capacite / rt.tourelle_assemblages.max(1e-9))
        .min(a(stock, PLAQUE) / rt.tourelle_plaques.max(1e-9))
        .min(a(stock, VIS) / rt.tourelle_vis.max(1e-9))
        .min(place(stock, &rt.tourelle));
    if tourelles > 1e-12 {
        fab.prendre(
            stock,
            "assembleuse",
            PLAQUE,
            tourelles * rt.tourelle_plaques,
        );
        fab.prendre(stock, "assembleuse", VIS, tourelles * rt.tourelle_vis);
        fab.rendre(stock, "assembleuse", &rt.tourelle, tourelles);
        capacite -= tourelles * rt.tourelle_assemblages;
    }
    // D1168 : le Constructeur, ses robots ouvriers pour les Chantiers de l'État, jusqu'à sa réserve.
    let rc = &rt.constructeur;
    let robots = (rc.robots_h * h * allure.de("constructeur"))
        .min(a(stock, PLAQUE) / rc.robot_plaques.max(1e-9))
        .min(a(stock, VIS) / rc.robot_vis.max(1e-9))
        .min(place(stock, &rc.robot));
    if robots > 1e-12 {
        fab.prendre(stock, "constructeur", PLAQUE, robots * rc.robot_plaques);
        fab.prendre(stock, "constructeur", VIS, robots * rc.robot_vis);
        fab.rendre(stock, "constructeur", &rc.robot, robots);
    }
    // D1169 : puis ses Réparateurs, jusqu'à sa réserve à quai.
    let rr = &rt.reparateurs;
    let vaisseaux = (rr.vaisseaux_h * h * allure.de("constructeur"))
        .min(a(stock, PLAQUE) / rr.vaisseau_plaques.max(1e-9))
        .min(a(stock, VIS) / rr.vaisseau_vis.max(1e-9))
        .min(place(stock, &rr.vaisseau));
    if vaisseaux > 1e-12 {
        fab.prendre(
            stock,
            "constructeur",
            PLAQUE,
            vaisseaux * rr.vaisseau_plaques,
        );
        fab.prendre(stock, "constructeur", VIS, vaisseaux * rr.vaisseau_vis);
        fab.rendre(stock, "constructeur", &rr.vaisseau, vaisseaux);
    }
    // D1161 : la Caserne d'abord, si le Parlement l'a voté.
    let caserne_d_abord = allure.priorite == crate::decideur_etat::Priorite::Caserne;
    if caserne_d_abord {
        former(d, plan, stock, h, allure, fab, 0.0);
    }
    // D1161 : priorité aux plaques : ses munitions laissent celles qu'elle garde pour ses envois.
    let garde_plaques = if allure.priorite.garde_plaques() {
        b.plaques_bastions_h * d.capitale.ateliers_capitale.reserve_min_h
    } else {
        0.0
    };
    let plaques_libres = (a(stock, PLAQUE) - garde_plaques).max(0.0);
    let assemblages = capacite
        .max(0.0)
        .min(plaques_libres / plaques_a.max(1e-9))
        .min(a(stock, VIS) / vis_a.max(1e-9))
        .min(place(stock, MUNITIONS) / par_assemblage.max(1e-9));
    if assemblages > 1e-12 {
        fab.prendre(stock, "assembleuse", PLAQUE, assemblages * plaques_a);
        fab.prendre(stock, "assembleuse", VIS, assemblages * vis_a);
        fab.rendre(
            stock,
            "assembleuse",
            MUNITIONS,
            assemblages * par_assemblage,
        );
    }

    // D1159 : la Résidence fait naître ses habitants (jusqu'à ce qu'elle loge), la Caserne forme ses escouades.
    let pop = &d.capitale.ateliers_capitale.population;
    let p = &plan.population;
    let naissances = (p.naissances_h * h * allure.etat.clamp(0.0, 1.0))
        .min((p.habitants_max - a(stock, &pop.habitant)).max(0.0));
    if naissances > 1e-12 {
        fab.rendre(stock, "residence", &pop.habitant, naissances);
    }
    if !caserne_d_abord {
        former(d, plan, stock, h, allure, fab, garde_plaques);
    }
}

/// D1159 : la Caserne forme ses escouades, sur ses habitants, ses munitions et ses plaques (moins `garde_plaques`,
/// celles que la Capitale garde pour ses envois, D1161).
fn former(
    d: &Donnees,
    plan: &PlanCapitale,
    stock: &mut BTreeMap<String, f64>,
    h: f64,
    allure: &Allure,
    fab: &mut Fabrication,
    garde_plaques: f64,
) {
    let visees = reserves(d, &plan.besoins, plan.reserve_h);
    let a = |s: &BTreeMap<String, f64>, o: &str| s.get(o).copied().unwrap_or(0.0).max(0.0);
    let pop = &d.capitale.ateliers_capitale.population;
    let escouades = (pop.caserne_h() * h * allure.de("caserne"))
        .min(a(stock, &pop.habitant) / pop.escouade_habitants.max(1e-9))
        .min(a(stock, MUNITIONS) / pop.escouade_munitions_kg.max(1e-9))
        .min((a(stock, PLAQUE) - garde_plaques).max(0.0) / pop.escouade_plaques.max(1e-9))
        .min(
            (visees.get(&pop.escouade).copied().unwrap_or(0.0) - a(stock, &pop.escouade)).max(0.0),
        );
    if escouades > 1e-12 {
        fab.prendre(
            stock,
            "caserne",
            &pop.habitant,
            escouades * pop.escouade_habitants,
        );
        fab.prendre(
            stock,
            "caserne",
            MUNITIONS,
            escouades * pop.escouade_munitions_kg,
        );
        fab.prendre(stock, "caserne", PLAQUE, escouades * pop.escouade_plaques);
        fab.rendre(stock, "caserne", &pop.escouade, escouades);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Les montages de la maquette qui tirent le plus d'un lingot : deux lingots par plaque, seize vis par lingot.
    #[test]
    fn les_meilleurs_montages() {
        let d = donnees();
        let p = montage(d, PLAQUE).expect("plaque");
        let v = montage(d, VIS).expect("vis");
        assert!((p.pieces_par_lingot - 0.5).abs() < 1e-9, "{p:?}");
        assert!((v.pieces_par_lingot - 16.0).abs() < 1e-9, "{v:?}");
    }

    /// Teide, 7 bastions en service (choix B) : 140 assemblages, 227,5 plaques (dont 87,5 pour les bastions) et 280 vis
    /// par heure ; D1158 : plus 7 tourelles par jour (6 plaques, 12 vis et 10 assemblages chacune). La roche profonde
    /// (25 % de ferrite) suffit au carburant.
    #[test]
    fn les_besoins_de_teide() {
        let d = donnees();
        let b = besoins(d, 7);
        // D1159 : et 7 escouades par jour (300 kg de munitions, soit 15 assemblages, et 1,25 plaque chacune).
        let t = 7.0 / 24.0;
        assert!((b.tourelles_h - t).abs() < 1e-9, "{b:?}");
        assert!((b.escouades_h - t).abs() < 1e-9, "{b:?}");
        let assemblages = 140.0 + 15.0 * t;
        assert!(
            (b.assemblages_h - (assemblages + 10.0 * t)).abs() < 1e-6,
            "{b:?}"
        );
        assert!(
            (b.plaques_h - (assemblages + 87.5 + 6.0 * t + 1.25 * t)).abs() < 1e-6,
            "{b:?}"
        );
        assert!(
            (b.vis_h - (2.0 * assemblages + 12.0 * t)).abs() < 1e-6,
            "{b:?}"
        );
        assert!((b.ferrite_kg_h - 15_560.0).abs() < 1.0, "{b:?}");
        assert!((b.roche_kg_h - 62_239.0).abs() < 1.0, "{b:?}");
        // Le pétrole d'abord : 60,5 t de roche en donnent 3 t, soit 2,4 t de carburant pour 1,4 t voulue.
        assert!(
            (b.petrole_kg_h * 0.8 - b.carburant_kg_h).abs() < 1e-6,
            "{b:?}"
        );
        assert_eq!(b.charbon_kg_h, 0.0);
        assert_eq!(besoins(d, 0), Besoins::default());
    }

    /// D1157 : au départ, aucun atelier ne couvre tout son besoin ; elle se développe d'un niveau à la fois, toujours dans
    /// le plus en retard, jusqu'à son objectif.
    #[test]
    fn la_capitale_part_sous_le_besoin_et_se_developpe() {
        let d = donnees();
        let b = besoins(d, 7);
        let mut niveaux = niveaux_depart(d, &b);
        let r = &d.capitale.ateliers_capitale;
        for a in ATELIERS {
            let c = couverture(d, &b, a, niveaux[a]);
            assert!(c <= r.depart_max_pct / 100.0 + 1e-9, "{a} : {c}");
        }
        let le_pire = ATELIERS
            .iter()
            .min_by(|x, y| {
                couverture(d, &b, x, niveaux[**x]).total_cmp(&couverture(d, &b, y, niveaux[**y]))
            })
            .unwrap()
            .to_string();
        assert_eq!(developper(d, &b, &mut niveaux), Some(le_pire));
        let mut tours = 0;
        while developper(d, &b, &mut niveaux).is_some() {
            tours += 1;
            assert!(tours < 5_000);
        }
        for a in ATELIERS {
            assert!(
                couverture(d, &b, a, niveaux[a]) >= r.objectif_pct / 100.0,
                "{a}"
            );
        }
    }

    /// D1157 : une mine à 0 % ôte 20 % à la Foreuse ; une usine de munitions à moitié, 10 % à la Fonderie, la Façonneuse
    /// et l'Assembleuse.
    #[test]
    fn les_infrastructures_reglent_la_productivite() {
        let d = donnees();
        let p = productivite(d, &BTreeMap::new());
        assert!(p.values().all(|&x| x == 1.0));
        let mine = crate::infrastructures::attaquables(d)
            .find(|m| m.sorte() == "mine")
            .unwrap();
        let usine = crate::infrastructures::attaquables(d)
            .find(|m| m.sorte() == "usine_munitions")
            .unwrap();
        let etats = BTreeMap::from([(mine.id.clone(), 0.0), (usine.id.clone(), 50.0)]);
        let p = productivite(d, &etats);
        assert!((p["foreuse"] - 0.8).abs() < 1e-9, "{p:?}");
        assert!((p["assembleuse"] - 0.9).abs() < 1e-9, "{p:?}");
        assert_eq!(p["raffinerie"], 1.0);
        // D1402 : l'Arsenal de la carte à 0 % ôte 20 % à la Fonderie, la Façonneuse et l'Assembleuse.
        let arsenal = crate::infrastructures::attaquables(d)
            .find(|m| m.sorte() == "arsenal")
            .expect("un Arsenal sur la carte");
        let p = productivite(d, &BTreeMap::from([(arsenal.id.clone(), 0.0)]));
        assert!((p["fonderie"] - 0.8).abs() < 1e-9, "{p:?}");
        assert_eq!(p["foreuse"], 1.0);
        // D1404 : trois Résidences ; l'Arsenal vend des munitions.
        let mines = &d.capitale.mines;
        assert_eq!(
            mines.iter().filter(|m| m.sorte() == "habitation").count(),
            3
        );
        assert!(arsenal.article.iter().any(|a| a.objet == "munitions"));
    }

    /// Du sol aux munitions et au carburant, à des niveaux qui couvrent le besoin ; hors service, rien.
    #[test]
    fn la_capitale_fabrique_depuis_le_sol() {
        let d = donnees();
        let b = besoins(d, 7);
        let niveaux: Niveaux = ATELIERS
            .iter()
            .map(|a| (a.to_string(), niveau_pour(d, &b, a, 1.2)))
            .collect();
        let allure = Allure::default();
        let plan = planifier(d, &b, &niveaux, &allure);
        for x in &plan.batiments {
            assert!(x.capacite_h + 1e-6 >= x.besoin_h, "{x:?}");
        }
        let mut stock = BTreeMap::new();
        let mut fab = Fabrication::default();
        for _ in 0..12 {
            produire(d, &plan, &mut stock, 3600, &allure, &mut fab);
        }
        let q = |o: &str| stock.get(o).copied().unwrap_or(0.0);
        assert!(q(MUNITIONS) > b.munitions_kg_h, "{stock:?}");
        assert!(q(CARBURANT) > b.carburant_kg_h, "{stock:?}");
        // D1158 : ses tourelles de garnison, avant ses munitions.
        assert!(q(&d.capitale.ateliers_capitale.tourelle) > 1.0, "{stock:?}");
        // D1159 : sa Résidence fait naître ses habitants, sa Caserne en forme des escouades.
        let pop = &d.capitale.ateliers_capitale.population;
        assert!(q(&pop.escouade) > 0.0, "{stock:?}");
        // D1168 : son Constructeur, des robots ouvriers pour les Chantiers de l'État, jusqu'à sa réserve.
        let rc = &d.capitale.ateliers_capitale.constructeur;
        assert!(
            q(&rc.robot) > 1.0 && q(&rc.robot) <= rc.reserve + 1e-9,
            "{stock:?}"
        );
        assert!(fab.sorties[&("constructeur".to_string(), rc.robot.clone())] > 1.0);
        assert!(fab.sorties[&("foreuse".to_string(), "roche_profonde".to_string())] > 0.0);
        assert!(fab
            .exportees
            .contains_key(&("raffinerie".to_string(), "teidite".to_string())));
        // Rien ne dépasse sa réserve visée (le pétrole et le charbon : ce que contient la roche de sa réserve).
        for (o, v) in reserves(d, &b, plan.reserve_h) {
            if o == PETROLE || o == CHARBON {
                continue;
            }
            assert!(q(&o) <= v + 1e-6, "{o} : {} > {v}", q(&o));
        }
        let arret = Allure {
            etat: 0.0,
            ..Allure::default()
        };
        let mut vide = BTreeMap::new();
        let mut fab = Fabrication::default();
        produire(d, &plan, &mut vide, 3600, &arret, &mut fab);
        assert!(fab.est_vide());
    }

    /// D1161 : la loi priorite_capitale : une Capitale trop petite (la moitié de ses besoins) fait plus de carburant
    /// quand le carburant passe d'abord, garde plus de plaques quand ce sont les plaques, forme plus d'escouades quand
    /// c'est la Caserne.
    #[test]
    fn la_priorite_votee_passe_d_abord() {
        use crate::decideur_etat::Priorite;
        let d = donnees();
        let b = besoins(d, 7);
        let niveaux: Niveaux = ATELIERS
            .iter()
            .map(|a| (a.to_string(), niveau_pour(d, &b, a, 0.5)))
            .collect();
        let tourner = |priorite: Priorite| {
            let allure = Allure {
                priorite,
                ..Allure::default()
            };
            let plan = planifier(d, &b, &niveaux, &allure);
            let mut stock = BTreeMap::from([(
                d.capitale.ateliers_capitale.population.habitant.clone(),
                300.0,
            )]);
            let mut fab = Fabrication::default();
            for _ in 0..24 {
                produire(d, &plan, &mut stock, 3600, &allure, &mut fab);
            }
            stock
        };
        let q = |s: &BTreeMap<String, f64>, o: &str| s.get(o).copied().unwrap_or(0.0);
        let escouade = d.capitale.ateliers_capitale.population.escouade.as_str();
        let base = tourner(Priorite::Munitions);
        let carb = tourner(Priorite::Carburant);
        let plaques = tourner(Priorite::Plaques);
        let caserne = tourner(Priorite::Caserne);
        assert!(
            q(&carb, CARBURANT) > q(&base, CARBURANT),
            "{carb:?} {base:?}"
        );
        assert!(
            q(&plaques, PLAQUE) > q(&base, PLAQUE),
            "{plaques:?} {base:?}"
        );
        assert!(
            q(&caserne, escouade) >= q(&base, escouade),
            "{caserne:?} {base:?}"
        );
        assert!(q(&caserne, MUNITIONS) <= q(&base, MUNITIONS) + 1e-6);
    }

    /// D1159 : une Capitale sans population ne forme plus personne, même avec munitions et plaques ; ses habitations
    /// tombées ralentissent ses naissances.
    #[test]
    fn sans_population_la_caserne_ne_forme_personne() {
        let d = donnees();
        let pop = &d.capitale.ateliers_capitale.population;
        let b = besoins(d, 7);
        let niveaux = niveaux_depart(d, &b);
        let mut plan = planifier(d, &b, &niveaux, &Allure::default());
        plan.population.naissances_h = 0.0;
        let mut stock = BTreeMap::from([
            (MUNITIONS.to_string(), 10_000.0),
            (PLAQUE.to_string(), 100.0),
        ]);
        let mut fab = Fabrication::default();
        produire(d, &plan, &mut stock, 6 * 3600, &Allure::default(), &mut fab);
        assert_eq!(stock.get(&pop.escouade).copied().unwrap_or(0.0), 0.0);
        // Ses habitations à 0 % : −20 % de naissances.
        let etats = BTreeMap::from([("habitations_nord".to_string(), 0.0)]);
        let allure = Allure {
            productivite: productivite(d, &etats),
            ..Allure::default()
        };
        let p = planifier(d, &b, &niveaux, &allure).population;
        assert!(
            (p.naissances_h - 0.8 * pop.naissances_h).abs() < 1e-9,
            "{p:?}"
        );
        assert_eq!(p.habitants_max, pop.habitants_base);
    }

    /// D1341 : des Relais sous-alimentés ralentissent les ateliers que les infrastructures nourrissent.
    #[test]
    fn des_relais_sous_alimentes_ralentissent() {
        let d = donnees();
        let etats = BTreeMap::new();
        let plein = productivite_alimentee(d, &etats, 1.0);
        let moitie = productivite_alimentee(d, &etats, 0.5);
        assert_eq!(plein, productivite(d, &etats));
        assert!(plein.iter().all(|(a, x)| moitie[a] <= *x));
        assert!(plein.iter().any(|(a, x)| moitie[a] < *x));
    }
}
