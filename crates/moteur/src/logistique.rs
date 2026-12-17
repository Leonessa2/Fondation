//! L'approvisionnement de la Capitale (D864, Jonathan, 09/12).
//!
//! « Il faut que l'électricité, l'eau, le gaz soient produits par un bâtiment de la Capitale. La Capitale produit
//! énormément et alloue en priorité sa production aux bastions en service, puis à son réseau d'abonnés, ce qui peut
//! créer des coupures. Elle envoie son stock par l'intermédiaire des Superviseurs, qui véhiculent entre eux la
//! marchandise : Capitale → Métropole → Superviseur A → Superviseur B → Bastion. »
//!
//! [`repartir`] partage la production des usines de la Capitale : l'Arsenal et la Raffinerie fabriquent ce qu'il faut
//! aux bastions en service (et prennent d'abord l'électricité et le gaz), le reste va aux abonnés des réseaux ; s'il
//! ne suffit pas, chacun n'en reçoit qu'une part. D1155 (lot T2) : ce qu'elle envoie voyage dans ses trains d'État
//! (`trains_etat`), qui remplacent les lots virtuels de D864.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::superviseurs::structures;

/// Les règles de l'acheminement (bloc `[logistique]` de `front.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesLogistique {
    #[ts(type = "number")]
    pub relais_s: i64,
    #[ts(type = "number")]
    pub livraison_s: i64,
    #[ts(type = "number")]
    pub lot_toutes_s: i64,
    pub capacite_lots: usize,
    pub portee_u: f64,
    #[ts(type = "number")]
    pub rattrapage_s: i64,
    #[ts(type = "number")]
    pub pas_s: i64,
    /// D937 : les lots que garde chaque Superviseur, par rang, sa Gare au niveau de sa région (vide : `capacite_lots`).
    /// D1155 : les envois que tient sa gare (un entrepôt de transit), à quai ou en route vers elle.
    #[serde(skip)]
    #[ts(skip)]
    pub lots_par_superviseur: Vec<usize>,
    /// D1155 : la flotte des trains d'État.
    pub trains: crate::trains_etat::ReglesTrainsEtat,
}

impl ReglesLogistique {
    /// D937 : les lots qu'un nœud (`superviseur:N`, D1155 : `gare:N`) peut garder en attente.
    pub fn capacite_de(&self, noeud: &str) -> usize {
        noeud
            .strip_prefix("superviseur:")
            .or_else(|| noeud.strip_prefix("gare:"))
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|k| self.lots_par_superviseur.get(k))
            .copied()
            .unwrap_or(self.capacite_lots)
    }
}

/// Une usine de la Capitale (bloc `[[usine]]` de `capitale.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheUsine {
    pub id: String,
    /// `electricite` (MW), `eau` (m³/h), `gaz` (kg/h), `munitions` ou `carburant` (kg/h).
    pub produit: String,
    pub quantite_h: f64,
    /// L'électricité qu'elle prend par unité fabriquée par heure (MW).
    #[serde(default)]
    pub mw_par_unite: f64,
    /// Le gaz qu'elle prend par unité fabriquée (kg).
    #[serde(default)]
    pub gaz_par_unite: f64,
}

/// Une usine à cet instant : ce qu'elle peut produire, ce qu'elle produit, pour qui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueUsine {
    pub id: String,
    pub produit: String,
    /// Ce qu'elle peut produire par heure, état de la Capitale compris.
    pub capacite_h: f64,
    /// Ce qui part aux bastions (munitions, carburant) ou aux usines qui les fabriquent (électricité, gaz).
    pub bastions_h: f64,
    /// Ce qui part aux abonnés, et ce qu'ils demandent au plus.
    pub abonnes_h: f64,
    pub demande_h: f64,
}

/// La production de la Capitale partagée (D864).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Production {
    #[ts(type = "number")]
    pub instant: i64,
    /// L'état de la Capitale (les sabotages), en %.
    pub etat_pct: f64,
    pub en_service: usize,
    pub abonnes: usize,
    pub usines: Vec<VueUsine>,
    /// La part de leur besoin que reçoivent les bastions (munitions, carburant), de 0 à 1.
    pub part_munitions: f64,
    pub part_carburant: f64,
    /// La part de leur demande que reçoivent les abonnés de chaque réseau (sous 1 : délestage).
    #[ts(type = "Record<string, number>")]
    pub parts: BTreeMap<String, f64>,
}

fn capacite(d: &Donnees, niveaux: &Niveaux, produit: &str, f: f64) -> f64 {
    d.capitale
        .usines
        .iter()
        .filter(|u| u.produit == produit)
        .map(|u| u.quantite_h * production_usine(d, niveaux, &u.id) * f)
        .sum()
}

fn usine_de<'a>(d: &'a Donnees, produit: &str) -> Option<&'a FicheUsine> {
    d.capitale.usines.iter().find(|u| u.produit == produit)
}

use crate::batiments_etat::{production_usine, Niveaux};

/// Partage la production de la Capitale (dans l'état `etat_pct`) entre ses `en_service` bastions, puis les abonnés
/// dont la demande la plus forte par réseau est `demande` (MW, m³/h, kg/h).
pub fn repartir(
    d: &Donnees,
    niveaux: &Niveaux,
    instant: i64,
    etat_pct: f64,
    en_service: usize,
    abonnes: usize,
    demande: &BTreeMap<String, f64>,
) -> Production {
    let f = (etat_pct / 100.0).clamp(0.0, 1.0);
    let n = en_service as f64;
    let besoin_m = n * d.front.munitions_kg_h;
    let besoin_c = n * d.front.carburant_kg_h;
    let mut m = besoin_m.min(capacite(d, niveaux, "munitions", f));
    let mut c = besoin_c.min(capacite(d, niveaux, "carburant", f));
    let mw_m = usine_de(d, "munitions").map_or(0.0, |u| u.mw_par_unite);
    let mw_c = usine_de(d, "carburant").map_or(0.0, |u| u.mw_par_unite);
    let gaz_c = usine_de(d, "carburant").map_or(0.0, |u| u.gaz_par_unite);
    let mw = capacite(d, niveaux, "electricite", f);
    let gaz = capacite(d, niveaux, "gaz", f);
    let eau = capacite(d, niveaux, "eau", f);
    // Les usines des bastions d'abord : sans assez de courant ou de gaz, elles ralentissent.
    let mw_voulu = m * mw_m + c * mw_c;
    let s = if mw_voulu > mw { mw / mw_voulu } else { 1.0 };
    let g = if c * gaz_c > gaz {
        gaz / (c * gaz_c)
    } else {
        1.0
    };
    m *= s;
    c *= s.min(g);
    let mw_bastions = m * mw_m + c * mw_c;
    let gaz_bastions = c * gaz_c;
    let reste = |id: &str| match id {
        "electricite" => (mw - mw_bastions).max(0.0),
        "gaz" => (gaz - gaz_bastions).max(0.0),
        "eau" => eau,
        _ => 0.0,
    };
    let mut parts = BTreeMap::new();
    for id in ["electricite", "eau", "gaz"] {
        let voulu = demande.get(id).copied().unwrap_or(0.0);
        let part = if voulu > 1e-9 {
            (reste(id) / voulu).clamp(0.0, 1.0)
        } else {
            1.0
        };
        parts.insert(id.to_string(), part);
    }
    let usines = d
        .capitale
        .usines
        .iter()
        .map(|u| {
            let voulu = demande.get(&u.produit).copied().unwrap_or(0.0);
            let (bastions_h, abonnes_h) = match u.produit.as_str() {
                "munitions" => (m, 0.0),
                "carburant" => (c, 0.0),
                "electricite" => (mw_bastions, voulu.min(reste("electricite"))),
                "gaz" => (gaz_bastions, voulu.min(reste("gaz"))),
                "eau" => (0.0, voulu.min(eau)),
                _ => (0.0, 0.0),
            };
            VueUsine {
                id: u.id.clone(),
                produit: u.produit.clone(),
                capacite_h: u.quantite_h * production_usine(d, niveaux, &u.id) * f,
                bastions_h,
                abonnes_h,
                demande_h: voulu,
            }
        })
        .collect();
    let part = |fait: f64, besoin: f64| {
        if besoin > 1e-9 {
            (fait / besoin).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    Production {
        instant,
        etat_pct,
        en_service,
        abonnes,
        usines,
        part_munitions: part(m, besoin_m),
        part_carburant: part(c, besoin_c),
        parts,
    }
}

/// Le nœud où un lot est livré au bastion (pas un nœud du réseau).
pub const LIVRER: &str = "bastion";

/// La place d'une structure d'État sur la carte (`capitale`, `metropole:ID`, `superviseur:N`).
pub fn point(d: &Donnees, noeud: &str) -> Option<Point> {
    structures(d)
        .into_iter()
        .find(|(id, _)| id == noeud)
        .map(|(_, p)| p)
}

/// D961 (Jonathan, 14/12 : les trains de la Capitale « à la vitesse d'un train ») : la durée d'une étape d'un train, de
/// `noeud` à `vers` (un autre nœud, ou `LIVRER` au bastion en `bastion`) : le temps du train à vide entre les deux,
/// au moins `relais_s` (ou `livraison_s` pour livrer).
pub fn duree_etape(
    d: &Donnees,
    r: &ReglesLogistique,
    noeud: &str,
    vers: &str,
    bastion: Point,
) -> i64 {
    let (de, a, plancher) = match (point(d, noeud), vers == LIVRER) {
        (Some(de), true) => (de, Some(bastion), r.livraison_s),
        (Some(de), false) => (de, point(d, vers), r.relais_s),
        (None, livrer) => return if livrer { r.livraison_s } else { r.relais_s },
    };
    a.map_or(plancher, |a| {
        crate::fret::duree_points_s(d, de, a).max(plancher)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Les bastions d'abord, puis les abonnés : une Capitale abîmée coupe les abonnés avant les bastions.
    #[test]
    fn les_bastions_avant_les_abonnes() {
        let d = donnees();
        // 2 400 MW ; 19 bastions en service en prennent 190 : 2 210 MW pour les abonnés, qui en demandent 2 100.
        let demande = BTreeMap::from([("electricite".to_string(), 2100.0)]);
        let p = repartir(d, &Niveaux::new(), 0, 100.0, 19, 10, &demande);
        assert_eq!(p.part_munitions, 1.0);
        assert_eq!(p.parts["electricite"], 1.0);
        // À 80 %, les usines des bastions tournent encore à plein ; les abonnés n'ont plus que le reste.
        let p = repartir(d, &Niveaux::new(), 0, 80.0, 19, 10, &demande);
        assert_eq!(p.part_munitions, 1.0);
        assert_eq!(p.part_carburant, 1.0);
        assert!(p.parts["electricite"] < 1.0, "{:?}", p.parts);
        let p = repartir(d, &Niveaux::new(), 0, 0.0, 19, 10, &demande);
        assert_eq!(p.part_munitions, 0.0);
        assert_eq!(p.parts["electricite"], 0.0);
        assert_eq!(p.parts["eau"], 1.0);
    }
}
