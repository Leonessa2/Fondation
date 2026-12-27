//! L'approvisionnement de la Capitale (D864, Preda, 09/12).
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
    /// D1331 : la part de leur besoin que reçoivent les Relais énergétiques des structures (sous 1 : elles tournent au
    /// ralenti), de 0 à 1.
    #[serde(default = "un")]
    pub part_relais: f64,
    /// La part de leur demande que reçoivent les abonnés de chaque réseau (sous 1 : délestage).
    #[ts(type = "Record<string, number>")]
    pub parts: BTreeMap<String, f64>,
    /// D1156 : les bâtiments de la Capitale (Raffinerie, Fonderie, Façonneuse, Assembleuse) réglés par le décideur.
    #[serde(default)]
    pub capitale: crate::capitale_production::PlanCapitale,
    /// D1156 : son stock (objet → quantité) : la matière brute reçue, ce qu'elle a fabriqué.
    #[serde(default)]
    #[ts(type = "Record<string, number>")]
    pub stock: BTreeMap<String, f64>,
    /// D1165 (lot T8) : la réserve visée de chaque objet de sa chaîne (quantité : `reserve_h` heures de son flux), pour la
    /// page de son Entrepôt. Le serveur la remplit à la lecture.
    #[serde(default)]
    #[ts(type = "Record<string, number>")]
    pub reserves: BTreeMap<String, f64>,
    /// D1165 : ses envois pas encore livrés (à la Capitale, à une gare, dans un train), pour sa Caserne et son Entrepôt.
    #[serde(default)]
    pub en_route: Vec<EnvoiVu>,
}

/// D1165 : un envoi de la Capitale vers un bastion, tel que le montrent ses pages.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EnvoiVu {
    /// Le rang du bastion qu'il ravitaille ; aucun : il va au stock de son lieu d'arrivée (une gare).
    pub bastion: Option<usize>,
    /// Où il est : `capitale`, `gare:N`, `train:K`.
    pub lieu: String,
    /// Où il va.
    pub vers: String,
    #[ts(type = "Record<string, number>")]
    pub contenu: BTreeMap<String, f64>,
    /// L'instant où le convoi de sa gare l'apporte au bastion (une fois parti de la gare).
    #[ts(type = "number | null")]
    pub livre_le: Option<i64>,
}

/// D1331 (Preda, 20/12 : « le Relais énergétique reçoit le courant de la Capitale ; la Capitale produit le courant et
/// l'envoie directement aux relais, qui consomment les MW pour le bon fonctionnement de leur infrastructure ») : ce que
/// consomme le Relais de chaque sorte de structure. PROVISOIRE (Q-K325).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRelais {
    pub metropole_mw: f64,
    pub bastion_mw: f64,
    pub superviseur_mw: f64,
    pub infrastructure_mw: f64,
}

impl Default for ReglesRelais {
    fn default() -> Self {
        ReglesRelais {
            metropole_mw: 60.0,
            bastion_mw: 20.0,
            superviseur_mw: 10.0,
            infrastructure_mw: 10.0,
        }
    }
}

/// D1331 : les MW que demandent les Relais de la planète : ses Métropoles, ses bastions en service, ses Superviseurs et
/// ses infrastructures.
pub fn mw_relais(d: &Donnees, bastions: usize, superviseurs: usize, infrastructures: usize) -> f64 {
    let r = &d.capitale.relais;
    d.carte.villes.len().saturating_sub(1) as f64 * r.metropole_mw
        + bastions as f64 * r.bastion_mw
        + superviseurs as f64 * r.superviseur_mw
        + infrastructures as f64 * r.infrastructure_mw
}

fn capacite(d: &Donnees, niveaux: &Niveaux, produit: &str, f: f64) -> f64 {
    d.capitale
        .usines
        .iter()
        .filter(|u| u.produit == produit)
        .map(|u| u.quantite_h * production_usine(d, niveaux, &u.id) * f)
        .sum()
}

use crate::batiments_etat::{production_usine, Niveaux};

/// Partage la production des usines de la Capitale (dans l'état `etat_pct`) : D1156 : ses bâtiments de colonie
/// (`capitale_production`) prennent d'abord `mw_capitale` à sa Centrale ; les abonnés, dont la demande la plus forte
/// par réseau est `demande` (MW, m³/h, kg/h), ont le reste. Les munitions et le carburant ne sont plus des usines : la
/// part qu'en reçoivent les bastions se lit du stock de la Capitale (`trains_etat`).
#[allow(clippy::too_many_arguments)]
pub fn repartir(
    d: &Donnees,
    niveaux: &Niveaux,
    instant: i64,
    etat_pct: f64,
    en_service: usize,
    abonnes: usize,
    demande: &BTreeMap<String, f64>,
    (mw_capitale, mw_relais): (f64, f64),
    mobilisation: bool,
) -> Production {
    let f = (etat_pct / 100.0).clamp(0.0, 1.0);
    let produits = capacite(d, niveaux, "electricite", f);
    // D1331 : les Relais énergétiques d'abord, directement.
    let relais = mw_relais.min(produits).max(0.0);
    let part_relais = if mw_relais > 1e-9 {
        relais / mw_relais
    } else {
        1.0
    };
    let mw = produits - relais;
    let gaz = capacite(d, niveaux, "gaz", f);
    let eau = capacite(d, niveaux, "eau", f);
    // Les bâtiments de la Capitale d'abord (D1161 : en mobilisation ; sinon, les abonnés d'abord).
    let mw_bastions = if mobilisation {
        mw_capitale.min(mw)
    } else {
        let abonnes_mw = demande.get("electricite").copied().unwrap_or(0.0);
        mw_capitale.min((mw - abonnes_mw).max(0.0))
    };
    let reste = |id: &str| match id {
        "electricite" => (mw - mw_bastions).max(0.0),
        "gaz" => gaz,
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
                "electricite" => (mw_bastions + relais, voulu.min(reste("electricite"))),
                "gaz" => (0.0, voulu.min(gaz)),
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
    Production {
        instant,
        etat_pct,
        en_service,
        abonnes,
        usines,
        part_munitions: 1.0,
        part_carburant: 1.0,
        part_relais,
        parts,
        capitale: Default::default(),
        stock: BTreeMap::new(),
        reserves: BTreeMap::new(),
        en_route: Vec::new(),
    }
}

fn un() -> f64 {
    1.0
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

/// D961 (Preda, 14/12 : les trains de la Capitale « à la vitesse d'un train ») : la durée d'une étape d'un train, de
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
        // 2 400 MW ; les bâtiments de la Capitale en prennent 300 : 2 100 MW pour les abonnés, qui en demandent 2 100.
        let demande = BTreeMap::from([("electricite".to_string(), 2100.0)]);
        let p = repartir(
            d,
            &Niveaux::new(),
            0,
            100.0,
            7,
            10,
            &demande,
            (300.0, 0.0),
            true,
        );
        assert_eq!(p.parts["electricite"], 1.0);
        let centrale = p
            .usines
            .iter()
            .find(|u| u.produit == "electricite")
            .unwrap();
        assert_eq!(centrale.bastions_h, 300.0);
        // À 80 %, la Capitale prend encore ses 300 MW ; les abonnés n'ont plus que le reste.
        let p = repartir(
            d,
            &Niveaux::new(),
            0,
            80.0,
            7,
            10,
            &demande,
            (300.0, 0.0),
            true,
        );
        assert!(p.parts["electricite"] < 1.0, "{:?}", p.parts);
        // D1161 : sans mobilisation, les abonnés d'abord : ils demandent 2 300 MW, ils sont servis et la Capitale a le
        // reste (100 MW) ; mobilisée, elle prend ses 300 MW et les abonnés manquent.
        let forte = BTreeMap::from([("electricite".to_string(), 2300.0)]);
        let p = repartir(
            d,
            &Niveaux::new(),
            0,
            100.0,
            7,
            10,
            &forte,
            (300.0, 0.0),
            true,
        );
        assert!(p.parts["electricite"] < 1.0);
        let p = repartir(
            d,
            &Niveaux::new(),
            0,
            100.0,
            7,
            10,
            &forte,
            (300.0, 0.0),
            false,
        );
        assert_eq!(p.parts["electricite"], 1.0);
        let centrale = p
            .usines
            .iter()
            .find(|u| u.produit == "electricite")
            .unwrap();
        assert!(centrale.bastions_h < 300.0, "{centrale:?}");
        let p = repartir(
            d,
            &Niveaux::new(),
            0,
            0.0,
            7,
            10,
            &demande,
            (300.0, 0.0),
            true,
        );
        assert_eq!(p.parts["electricite"], 0.0);
        assert_eq!(p.parts["eau"], 1.0);
        // D1156 : plus d'usine de munitions ni de carburant.
        assert!(p
            .usines
            .iter()
            .all(|u| u.produit != "munitions_normale" && u.produit != "carburant"));
    }

    /// D1331 : la Capitale sert d'abord les Relais énergétiques ; ce qui reste va à ses bâtiments et aux abonnés.
    #[test]
    fn les_relais_passent_d_abord() {
        let d = donnees();
        let demande = BTreeMap::from([("electricite".to_string(), 2000.0)]);
        let relais = mw_relais(d, 7, d.carte.superviseurs.len(), 2);
        assert!(relais > 0.0);
        let p = repartir(
            d,
            &Niveaux::new(),
            0,
            100.0,
            7,
            10,
            &demande,
            (300.0, relais),
            true,
        );
        assert_eq!(p.part_relais, 1.0);
        let sans = repartir(
            d,
            &Niveaux::new(),
            0,
            100.0,
            7,
            10,
            &demande,
            (300.0, 0.0),
            true,
        );
        assert!(p.parts["electricite"] < sans.parts["electricite"]);
        // Une Capitale à 2 % de son état ne les sert qu'en partie.
        let faible = repartir(
            d,
            &Niveaux::new(),
            0,
            2.0,
            7,
            10,
            &demande,
            (300.0, relais * 100.0),
            true,
        );
        assert!(faible.part_relais < 1.0);
    }
}
