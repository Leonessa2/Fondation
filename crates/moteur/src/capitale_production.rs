//! D1156 (lot T3, PLAN-ECONOMIE-TERRAN § 3.4 bis ; Jonathan, 17/12 : « la Capitale doit fonctionner avec les mêmes
//! bâtiments qu'une colonie de joueur, la seule différence c'est qu'elle est de très haut niveau » ; « les recettes
//! qu'utilise l'État dans ces bâtiments sont les plus optimisées » ; « fournis à l'État tout ce dont il a besoin en
//! matière brute afin qu'il puisse transformer, produire et alimenter tous ses bastions actifs (pas de réserve) »).
//!
//! La Capitale fabrique les munitions et le carburant de ses bastions avec la chaîne d'une colonie, sur son stock :
//!
//! ```text
//! roche brute ─ Raffinerie ─→ ferrite (10 %) + teidite, cuprite, calcaire, scories
//! charbon     ─ Raffinerie ─→ carburant (50 %) + scories
//! ferrite     ─ Fonderie   ─→ lingots de fer (32 kg → 16 kg)
//! lingots     ─ Façonneuse ─→ plaques et vis (les montages de la maquette qui tirent le plus d'un lingot)
//! 1 plaque + 2 vis ─ Assembleuse ─→ 20 kg de munitions
//! ```
//!
//! Les débits sont ceux des formules des colons ([`debit_au_niveau`], lignes de la Raffinerie et de la Fonderie,
//! temps d'une coulée de la Façonneuse), au niveau que le décideur donne à chaque bâtiment : juste ce qu'il faut pour
//! les bastions en service ([`planifier`]). Au-delà du niveau 50, toutes les lignes de la Façonneuse tournent ensemble
//! et l'Assembleuse a une ligne de plus tous les 10 niveaux (Q-TER18, rien ne change pour un colon). Les mines d'État
//! fournissent exactement la roche et le charbon qu'il faut ; sans roche, la Capitale ne fabrique plus rien.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{debit_au_niveau, Donnees};

/// Le niveau le plus haut d'un bâtiment de la Capitale (Q-TER18).
pub const NIVEAU_MAX: u32 = 500;
/// La roche que tirent ses mines, et ce qui donne le carburant.
pub const ROCHE: &str = "roche_brute";
pub const CHARBON: &str = "charbon";
const FERRITE: &str = "ferrite";
const LINGOT: &str = "lingot_fer";
const PLAQUE: &str = "plaque";
const VIS: &str = "vis";
const MUNITIONS: &str = "munitions";
const CARBURANT: &str = "carburant";

/// Les heures de besoin que la Capitale garde au plus de chaque produit avant d'arrêter le bâtiment qui le fait (sa
/// cible de stock, § 3.7). PROVISOIRE (Q-K246).
pub const CIBLE_H: f64 = 3.0;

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

/// Un bâtiment de la Capitale à son niveau : ce qu'il fait par heure, ce qu'il en faut.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BatimentCapitale {
    /// `raffinerie`, `fonderie`, `faconneuse`, `assembleuse`.
    pub id: String,
    pub niveau: u32,
    pub lignes: u32,
    /// Ce qu'il peut faire par heure à ce niveau, et ce qu'il en faut pour les bastions en service (kg de matière
    /// traitée, ou pièces, ou assemblages).
    pub capacite_h: f64,
    pub besoin_h: f64,
    pub unite: String,
    /// Sa consommation à ce niveau (la formule des colons, c0 × (1 + 0,15 (n − 1))).
    pub mw: f64,
}

/// Le plan de la Capitale pour ses bastions en service : ses bâtiments, ce qu'il faut de matière brute.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanCapitale {
    pub en_service: usize,
    pub munitions_kg_h: f64,
    pub carburant_kg_h: f64,
    /// La matière brute qu'il lui faut (kg/h), et ce qu'en tire chaque mine d'État.
    pub roche_kg_h: f64,
    pub charbon_kg_h: f64,
    pub batiments: Vec<BatimentCapitale>,
    /// Les lignes de la Façonneuse qui font des plaques, et celles qui font des vis.
    pub lignes_plaques: u32,
    pub lignes_vis: u32,
    /// Les plaques, les vis, les lingots et la ferrite qu'il faut par heure.
    pub plaques_h: f64,
    /// Dont les plaques des bastions (gardées à la Capitale jusqu'au lot T4, qui les leur envoie par train).
    pub plaques_bastions_h: f64,
    pub vis_h: f64,
    pub lingots_h: f64,
    pub ferrite_kg_h: f64,
    /// Q-TER19 : ce que demande la chaîne à la Centrale de la Capitale (une capacité sans stock).
    pub mw: f64,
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

/// Raffinerie : la matière qu'elle traite par heure au niveau `n` (ses lignes, chacune au débit du niveau).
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

/// Assembleuse : ses lignes au niveau `n` : une, puis une de plus tous les 10 niveaux au-delà du niveau 50 (Q-TER18).
pub fn assembleuse_lignes(n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        1 + n.saturating_sub(50) / 10
    }
}

/// Assembleuse : ses assemblages par heure au niveau `n`.
pub fn assembleuse_h(d: &Donnees, n: u32) -> f64 {
    let a = &d.production.assembleuse;
    f64::from(assembleuse_lignes(n)) * debit_au_niveau(a.base_par_h, a.par_niveau, n.max(1))
}

/// Le plus petit niveau (1 à 500) qui couvre le besoin ; 0 sans besoin.
fn niveau_pour(besoin: f64, capacite: impl Fn(u32) -> f64) -> u32 {
    if besoin <= 1e-9 {
        return 0;
    }
    (1..=NIVEAU_MAX)
        .find(|&n| capacite(n) + 1e-9 >= besoin)
        .unwrap_or(NIVEAU_MAX)
}

/// Le décideur (§ 3.7, sans Claude) : les niveaux de la Capitale et la matière brute qu'il faut pour `en_service`
/// bastions en service (munitions et carburant au plus de ce qu'ils peuvent recevoir par heure).
pub fn planifier(d: &Donnees, en_service: usize) -> PlanCapitale {
    let n = en_service as f64;
    let munitions = n * d.front.munitions_kg_h;
    let carburant = n * d.front.carburant_kg_h;
    let (par_assemblage, plaques_a, vis_a) = recette_munitions(d);
    let assemblages = munitions / par_assemblage.max(1e-9);
    let plaques_bastions = n * d.front.plaques_capitale_h;
    let plaques = assemblages * plaques_a + plaques_bastions;
    let vis = assemblages * vis_a;
    let mp = montage(d, PLAQUE);
    let mv = montage(d, VIS);
    let lingots = mp.as_ref().map_or(0.0, |m| plaques / m.pieces_par_lingot)
        + mv.as_ref().map_or(0.0, |m| vis / m.pieces_par_lingot);
    let ferrite = lingots * d.production.fonderie.minerai_par_lingot;
    let roche = ferrite / part(d, ROCHE, FERRITE).max(1e-9);
    let charbon = carburant / part(d, CHARBON, CARBURANT).max(1e-9);
    // Les niveaux, juste ce qu'il faut.
    let nr = niveau_pour(roche + charbon, |k| raffinerie_kg_h(d, k));
    let nf = niveau_pour(ferrite, |k| fonderie_kg_h(d, k));
    let na = niveau_pour(assemblages, |k| assembleuse_h(d, k));
    let lignes_pour = |k: u32| -> (u32, u32) {
        let lp = mp
            .as_ref()
            .map_or(0.0, |m| (plaques / faconneuse_pieces_h(m, k) - 1e-9).ceil());
        let lv = mv
            .as_ref()
            .map_or(0.0, |m| (vis / faconneuse_pieces_h(m, k) - 1e-9).ceil());
        (lp.max(0.0) as u32, lv.max(0.0) as u32)
    };
    let nc = if plaques + vis <= 1e-9 {
        0
    } else {
        (1..=NIVEAU_MAX)
            .find(|&k| {
                let (lp, lv) = lignes_pour(k);
                lp + lv <= faconneuse_lignes(k)
            })
            .unwrap_or(NIVEAU_MAX)
    };
    let (lp, lv) = if nc == 0 { (0, 0) } else { lignes_pour(nc) };
    let faconneuse_h = mp
        .as_ref()
        .map_or(0.0, |m| f64::from(lp) * faconneuse_pieces_h(m, nc))
        + mv.as_ref()
            .map_or(0.0, |m| f64::from(lv) * faconneuse_pieces_h(m, nc));
    let mw = |id, niveau: u32| {
        if niveau == 0 {
            0.0
        } else {
            crate::bilan::consommation_batiment_mw(d, id, niveau)
        }
    };
    let batiments = vec![
        BatimentCapitale {
            id: "raffinerie".into(),
            niveau: nr,
            lignes: if nr == 0 {
                0
            } else {
                1 + nr / d.production.raffinerie.lignes_tous_les.max(1)
            },
            capacite_h: raffinerie_kg_h(d, nr),
            besoin_h: roche + charbon,
            unite: "kg".into(),
            mw: mw(crate::types::IdBatiment::Raffinerie, nr),
        },
        BatimentCapitale {
            id: "fonderie".into(),
            niveau: nf,
            lignes: if nf == 0 {
                0
            } else {
                d.production.fonderie.lignes(nf) as u32
            },
            capacite_h: fonderie_kg_h(d, nf),
            besoin_h: ferrite,
            unite: "kg".into(),
            mw: mw(crate::types::IdBatiment::Fonderie, nf),
        },
        BatimentCapitale {
            id: "faconneuse".into(),
            niveau: nc,
            lignes: lp + lv,
            capacite_h: faconneuse_h,
            besoin_h: plaques + vis,
            unite: "pieces".into(),
            mw: mw(crate::types::IdBatiment::Faconneuse, nc),
        },
        BatimentCapitale {
            id: "assembleuse".into(),
            niveau: na,
            lignes: assembleuse_lignes(na),
            capacite_h: assembleuse_h(d, na),
            besoin_h: assemblages,
            unite: "assemblages".into(),
            mw: mw(crate::types::IdBatiment::Assembleuse, na),
        },
    ];
    PlanCapitale {
        en_service,
        munitions_kg_h: munitions,
        carburant_kg_h: carburant,
        roche_kg_h: roche,
        charbon_kg_h: charbon,
        lignes_plaques: lp,
        lignes_vis: lv,
        plaques_h: plaques,
        plaques_bastions_h: plaques_bastions,
        vis_h: vis,
        lingots_h: lingots,
        ferrite_kg_h: ferrite,
        mw: batiments.iter().map(|b| b.mw).sum(),
        batiments,
    }
}

/// L'allure des bâtiments de la Capitale (1 = leur débit au niveau) : son état (les sabotages, D822) et les chantiers
/// de la Capitale que financent les colons (D892) : la Raffinerie d'État pour la Raffinerie, l'Arsenal pour la Fonderie,
/// la Façonneuse et l'Assembleuse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Allure {
    pub etat: f64,
    pub raffinerie: f64,
    pub arsenal: f64,
}

impl Default for Allure {
    fn default() -> Self {
        Allure {
            etat: 1.0,
            raffinerie: 1.0,
            arsenal: 1.0,
        }
    }
}

/// Ce qu'une fabrication a pris et rendu, par bâtiment : `(bâtiment, objet)` → quantité.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fabrication {
    pub entrees: BTreeMap<(String, String), f64>,
    pub sorties: BTreeMap<(String, String), f64>,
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

    pub fn est_vide(&self) -> bool {
        self.entrees.is_empty() && self.sorties.is_empty()
    }
}

fn niveau_de(plan: &PlanCapitale, id: &str) -> u32 {
    plan.batiments
        .iter()
        .find(|b| b.id == id)
        .map_or(0, |b| b.niveau)
}

/// Les bâtiments de la Capitale tournent `secondes` sur son stock (`stock` : objet → quantité), chacun au débit de son
/// niveau, tant qu'il a ses entrées et que son produit est sous sa cible ([`CIBLE_H`] heures de besoin). Chaque étape
/// prend ce que la précédente vient de faire.
pub fn produire(
    d: &Donnees,
    plan: &PlanCapitale,
    stock: &mut BTreeMap<String, f64>,
    secondes: i64,
    allure: Allure,
    fab: &mut Fabrication,
) {
    let h = secondes.max(0) as f64 / 3600.0 * allure.etat.clamp(0.0, 1.0);
    if h <= 0.0 {
        return;
    }
    let ha = h * allure.arsenal.max(0.0);
    let a = |s: &BTreeMap<String, f64>, o: &str| s.get(o).copied().unwrap_or(0.0).max(0.0);
    // La place qui reste sous la cible d'un produit (son besoin par heure × CIBLE_H).
    let place =
        |s: &BTreeMap<String, f64>, o: &str, besoin_h: f64| (besoin_h * CIBLE_H - a(s, o)).max(0.0);
    let (par_assemblage, plaques_a, vis_a) = recette_munitions(d);

    // Raffinerie : la roche (pour la ferrite) et le charbon (pour le carburant), en partageant ses lignes.
    let cap = raffinerie_kg_h(d, niveau_de(plan, "raffinerie")) * h * allure.raffinerie.max(0.0);
    let p_fer = part(d, ROCHE, FERRITE).max(1e-9);
    let p_carb = part(d, CHARBON, CARBURANT).max(1e-9);
    let roche_voulue = (place(stock, FERRITE, plan.ferrite_kg_h) / p_fer).min(a(stock, ROCHE));
    let charbon_voulu =
        (place(stock, CARBURANT, plan.carburant_kg_h) / p_carb).min(a(stock, CHARBON));
    let total = roche_voulue + charbon_voulu;
    let f = if total > cap { cap / total } else { 1.0 };
    for (entree, q) in [(ROCHE, roche_voulue * f), (CHARBON, charbon_voulu * f)] {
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
            fab.rendre(stock, "raffinerie", &objet, q * part);
        }
    }

    // Fonderie : la ferrite en lingots (32 kg → 16 kg et des scories).
    let fo = &d.production.fonderie;
    let ferrite = (fonderie_kg_h(d, niveau_de(plan, "fonderie")) * ha)
        .min(a(stock, FERRITE))
        .min(place(stock, LINGOT, plan.lingots_h) * fo.minerai_par_lingot);
    if ferrite > 1e-12 {
        let lingots = ferrite / fo.minerai_par_lingot.max(1e-9);
        fab.prendre(stock, "fonderie", FERRITE, ferrite);
        fab.rendre(stock, "fonderie", LINGOT, lingots);
        fab.rendre(
            stock,
            "fonderie",
            &fo.dechets,
            lingots * fo.dechets_par_lingot,
        );
    }

    // Façonneuse : ses lignes de plaques et de vis, sur les lingots.
    let nc = niveau_de(plan, "faconneuse");
    let mut voulu = Vec::new();
    for (piece, lignes, besoin) in [
        (PLAQUE, plan.lignes_plaques, plan.plaques_h),
        (VIS, plan.lignes_vis, plan.vis_h),
    ] {
        if let Some(m) = montage(d, piece) {
            let q = (f64::from(lignes) * faconneuse_pieces_h(&m, nc) * ha)
                .min(place(stock, piece, besoin));
            voulu.push((piece, q, m.pieces_par_lingot));
        }
    }
    let lingots_voulus: f64 = voulu.iter().map(|(_, q, ppl)| q / ppl.max(1e-9)).sum();
    let f = if lingots_voulus > a(stock, LINGOT) && lingots_voulus > 0.0 {
        a(stock, LINGOT) / lingots_voulus
    } else {
        1.0
    };
    for (piece, q, ppl) in voulu {
        let q = q * f;
        if q > 1e-12 {
            fab.prendre(stock, "faconneuse", LINGOT, q / ppl.max(1e-9));
            fab.rendre(stock, "faconneuse", piece, q);
        }
    }

    // Assembleuse : 1 plaque + 2 vis → 20 kg de munitions.
    let assemblages = (assembleuse_h(d, niveau_de(plan, "assembleuse")) * ha)
        .min(a(stock, PLAQUE) / plaques_a.max(1e-9))
        .min(a(stock, VIS) / vis_a.max(1e-9))
        .min(place(stock, MUNITIONS, plan.munitions_kg_h) / par_assemblage.max(1e-9));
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

    /// Le plan de Teide pour 7 bastions en service (§ 3.4 bis, choix B) : 140 assemblages, 227,5 plaques (dont 87,5 pour
    /// les bastions) et 280 vis par heure, ≈ 151 t de roche ; chaque bâtiment couvre son besoin, à « très haut niveau ».
    #[test]
    fn le_plan_de_teide() {
        let d = donnees();
        let p = planifier(d, 7);
        assert!((p.roche_kg_h - 151_200.0).abs() < 1.0, "{p:?}");
        assert!((p.plaques_h - 227.5).abs() < 1e-6, "{p:?}");
        assert!(p.mw > 0.0, "{p:?}");
        assert_eq!(p.charbon_kg_h, 7.0 * d.front.carburant_kg_h * 2.0);
        for b in &p.batiments {
            assert!(b.capacite_h + 1e-6 >= b.besoin_h, "{b:?}");
            assert!(b.niveau > 0 && b.niveau <= NIVEAU_MAX, "{b:?}");
        }
        let niveau = |id: &str| p.batiments.iter().find(|b| b.id == id).unwrap().niveau;
        assert!((140..=170).contains(&niveau("raffinerie")), "{p:?}");
        assert!((80..=130).contains(&niveau("fonderie")), "{p:?}");
        assert!(niveau("assembleuse") > 50, "{p:?}");
        // Sans bastion en service, rien.
        let rien = planifier(d, 0);
        assert_eq!(rien.roche_kg_h, 0.0);
        assert!(rien.batiments.iter().all(|b| b.niveau == 0));
    }

    /// De la roche et du charbon aux munitions et au carburant ; sans roche ni charbon, rien.
    #[test]
    fn la_capitale_fabrique_depuis_la_roche() {
        let d = donnees();
        let plan = planifier(d, 7);
        let mut stock = BTreeMap::from([
            (ROCHE.to_string(), plan.roche_kg_h * 6.0),
            (CHARBON.to_string(), plan.charbon_kg_h * 6.0),
        ]);
        let mut fab = Fabrication::default();
        for _ in 0..6 {
            produire(d, &plan, &mut stock, 3600, Allure::default(), &mut fab);
        }
        let q = |o: &str| stock.get(o).copied().unwrap_or(0.0);
        assert!(q(MUNITIONS) > plan.munitions_kg_h, "{stock:?}");
        assert!(q(CARBURANT) > plan.carburant_kg_h, "{stock:?}");
        // Le fer ne se perd pas : ce qui est entré dans chaque bâtiment est sorti de son amont.
        assert!(fab.entrees[&("raffinerie".to_string(), ROCHE.to_string())] > 0.0);
        assert!(fab.sorties[&("assembleuse".to_string(), MUNITIONS.to_string())] > 0.0);
        // Sans matière brute, plus rien ne se fait.
        let mut vide = BTreeMap::new();
        let mut fab = Fabrication::default();
        produire(d, &plan, &mut vide, 3600, Allure::default(), &mut fab);
        assert!(fab.est_vide());
        // Une Capitale hors service (état 0) ne fabrique rien non plus.
        let mut plein = BTreeMap::from([(ROCHE.to_string(), 1e6), (CHARBON.to_string(), 1e6)]);
        let arret = Allure {
            etat: 0.0,
            ..Allure::default()
        };
        produire(d, &plan, &mut plein, 3600, arret, &mut fab);
        assert!(fab.est_vide());
    }
}
