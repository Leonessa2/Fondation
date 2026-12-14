//! L'approvisionnement de la Capitale (D864, Jonathan, 09/12).
//!
//! « Il faut que l'électricité, l'eau, le gaz soient produits par un bâtiment de la Capitale. La Capitale produit
//! énormément et alloue en priorité sa production aux bastions en service, puis à son réseau d'abonnés, ce qui peut
//! créer des coupures. Elle envoie son stock par l'intermédiaire des Superviseurs, qui véhiculent entre eux la
//! marchandise : Capitale → Métropole → Superviseur A → Superviseur B → Bastion. »
//!
//! [`repartir`] partage la production des usines de la Capitale : l'Arsenal et la Raffinerie fabriquent ce qu'il faut
//! aux bastions en service (et prennent d'abord l'électricité et le gaz), le reste va aux abonnés des réseaux ; s'il
//! ne suffit pas, chacun n'en reçoit qu'une part. [`avancer`] fait voyager les lots de nœud en nœud : chaque nœud
//! traite un lot à la fois, relayer prend `relais_s`, livrer `livraison_s` ; un Superviseur hors service garde ses
//! lots et n'en reçoit plus ; un Superviseur plein (`capacite_lots`) non plus.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::superviseurs::{structures, CAPITALE};
use crate::trajets::distance;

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
    #[serde(skip)]
    #[ts(skip)]
    pub lots_par_superviseur: Vec<usize>,
}

impl ReglesLogistique {
    /// D937 : les lots qu'un nœud (`superviseur:N`) peut garder en attente.
    pub fn capacite_de(&self, noeud: &str) -> usize {
        noeud
            .strip_prefix("superviseur:")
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

/// Un lot de marchandise en route vers un bastion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Lot {
    #[ts(type = "number")]
    pub id: u64,
    pub bastion: usize,
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    #[serde(default)]
    pub plaques: f64,
    /// Où il est : `capitale`, `metropole:ID` ou `superviseur:N`.
    pub noeud: String,
    /// Où il part (un autre nœud, ou `bastion`) et quand il y sera, s'il est en route.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub vers: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub fini_le: Option<i64>,
    /// La livraison d'un colon qu'il porte (son numéro chez le serveur), sinon un lot de la Capitale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub livraison: Option<i64>,
    #[ts(type = "number")]
    pub depuis: i64,
    /// D958 : pillé en route par une autre planète : il disparaît à cet instant (la rencontre).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub pille_le: Option<i64>,
}

/// L'acheminement d'une planète : les lots en route, le prochain envoi de la Capitale.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Logistique {
    #[ts(type = "number")]
    pub maj_le: i64,
    #[ts(type = "number")]
    pub prochain_envoi: i64,
    #[ts(type = "number")]
    pub prochain_id: u64,
    pub lots: Vec<Lot>,
    /// La dernière répartition de la production, pour la page des usines.
    #[serde(default)]
    pub production: Production,
}

/// Un lot arrivé au bastion.
#[derive(Debug, Clone, PartialEq)]
pub struct Arrivee {
    pub bastion: usize,
    pub instant: i64,
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    pub plaques: f64,
    pub livraison: Option<i64>,
}

impl Logistique {
    pub fn neuve(r: &ReglesLogistique, instant: i64) -> Self {
        let pas = r.lot_toutes_s.max(1);
        Logistique {
            maj_le: instant,
            prochain_envoi: (instant.div_euclid(pas) + 1) * pas,
            ..Logistique::default()
        }
    }

    /// Un lot qui entre au nœud `noeud` à `instant` (la Capitale, ou un dépôt au Superviseur).
    #[allow(clippy::too_many_arguments)]
    pub fn deposer(
        &mut self,
        noeud: String,
        bastion: usize,
        munitions_kg: f64,
        carburant_kg: f64,
        plaques: f64,
        livraison: Option<i64>,
        instant: i64,
    ) {
        self.prochain_id += 1;
        self.lots.push(Lot {
            id: self.prochain_id,
            bastion,
            munitions_kg,
            carburant_kg,
            plaques,
            noeud,
            vers: None,
            fini_le: None,
            livraison,
            depuis: instant,
            pille_le: None,
        });
    }
}

/// La place d'un nœud sur la carte.
pub fn point(d: &Donnees, noeud: &str) -> Option<Point> {
    structures(d)
        .into_iter()
        .find(|(id, _)| id == noeud)
        .map(|(_, p)| p)
}

/// Où un nœud envoie un lot pour ce bastion : `Some(LIVRER)` s'il le livre lui-même, `Some(nœud)` pour le relayer,
/// `None` s'il doit attendre (ceux par où passer sont hors service ou pleins).
pub fn suivant(
    d: &Donnees,
    noeud: &str,
    bastion: Point,
    bloque: &mut dyn FnMut(&str) -> bool,
) -> Option<String> {
    let r = &d.front.logistique;
    let ici = point(d, noeud)?;
    let reste = distance(ici, bastion);
    if noeud != CAPITALE && reste <= r.portee_u {
        return Some(LIVRER.to_string());
    }
    if noeud == CAPITALE {
        // La Capitale passe par la Métropole la plus proche du bastion qui tient.
        let mut villes: Vec<(&String, Point)> =
            d.carte.villes.iter().map(|(id, &p)| (id, p)).collect();
        villes.sort_by(|a, b| distance(a.1, bastion).total_cmp(&distance(b.1, bastion)));
        return villes
            .into_iter()
            .map(|(id, _)| crate::superviseurs::metropole(id))
            .find(|id| !bloque(id));
    }
    // Un Métropole ou un Superviseur : le Superviseur le plus proche parmi ceux plus près du bastion.
    let mut proches: Vec<(usize, f64)> = d
        .carte
        .superviseurs
        .iter()
        .enumerate()
        .filter(|(_, &p)| distance(p, bastion) < reste - 1e-6)
        .map(|(rang, &p)| (rang, distance(ici, p)))
        .collect();
    if proches.is_empty() {
        return Some(LIVRER.to_string());
    }
    proches.sort_by(|a, b| a.1.total_cmp(&b.1));
    proches
        .into_iter()
        .map(|(rang, _)| crate::superviseurs::cible(rang))
        .find(|id| !bloque(id))
}

/// La route d'un lot qui part de `depuis`, sans panne ni bouchon : les nœuds traversés, `depuis` compris.
pub fn route(d: &Donnees, depuis: &str, bastion: Point) -> Vec<String> {
    let mut chemin = vec![depuis.to_string()];
    while chemin.len() < 64 {
        let ici = chemin.last().cloned().unwrap_or_default();
        match suivant(d, &ici, bastion, &mut |_| false) {
            Some(n) if n == LIVRER => break,
            Some(n) if !chemin.contains(&n) => chemin.push(n),
            _ => break,
        }
    }
    chemin
}

/// Le temps qu'il faut à un lot qui part de `depuis` pour arriver au bastion, sans panne ni bouchon.
pub fn duree_route(d: &Donnees, depuis: &str, bastion: Point) -> i64 {
    let r = &d.front.logistique;
    let chemin = route(d, depuis, bastion);
    // D961 : chaque étape au pas d'un train, puis la livraison du dernier nœud.
    let relais: i64 = chemin
        .windows(2)
        .map(|p| duree_etape(d, r, &p[0], &p[1], bastion))
        .sum();
    let dernier = chemin.last().map_or(depuis, String::as_str);
    relais + duree_etape(d, r, dernier, LIVRER, bastion)
}

/// Fait voyager les lots jusqu'à `a`. `hs(nœud, t)` : le nœud est-il hors service à `t` ? `envoi(t)` : les lots
/// que la Capitale envoie à `t` (bastion, munitions, carburant). Rend les lots arrivés, dans l'ordre.
pub fn avancer(
    d: &Donnees,
    r: &ReglesLogistique,
    log: &mut Logistique,
    a: i64,
    hs: &dyn Fn(&str, i64) -> bool,
    envoi: &dyn Fn(i64) -> Vec<(usize, f64, f64)>,
) -> Vec<Arrivee> {
    let mut arrivees = Vec::new();
    if a <= log.maj_le {
        return arrivees;
    }
    if a - log.maj_le > r.rattrapage_s {
        log.maj_le = a - r.rattrapage_s;
        log.prochain_envoi = log.prochain_envoi.max(log.maj_le);
    }
    let mut t = log.maj_le;
    let pas = r.pas_s.max(1);
    loop {
        // La Capitale envoie ses lots.
        while log.prochain_envoi <= t {
            let quand = log.prochain_envoi;
            for (bastion, m, c) in envoi(quand) {
                if m + c > 1e-9 {
                    log.deposer(CAPITALE.to_string(), bastion, m, c, 0.0, None, quand);
                }
            }
            log.prochain_envoi += r.lot_toutes_s.max(1);
        }
        // D958 : les lots pillés en route disparaissent à la rencontre.
        log.lots.retain(|l| l.pille_le.is_none_or(|p| p > t));
        // Les lots qui finissent leur étape.
        let mut i = 0;
        while i < log.lots.len() {
            let lot = &mut log.lots[i];
            match (lot.fini_le, lot.vers.clone()) {
                (Some(fin), Some(vers)) if fin <= t => {
                    if vers == LIVRER {
                        let lot = log.lots.remove(i);
                        arrivees.push(Arrivee {
                            bastion: lot.bastion,
                            instant: fin,
                            munitions_kg: lot.munitions_kg,
                            carburant_kg: lot.carburant_kg,
                            plaques: lot.plaques,
                            livraison: lot.livraison,
                        });
                        continue;
                    }
                    lot.noeud = vers;
                    lot.vers = None;
                    lot.fini_le = None;
                }
                _ => {}
            }
            i += 1;
        }
        // Chaque Superviseur libre et en service prend le premier lot qu'il peut faire partir ; la Capitale et les
        // Métropoles, plus grandes, font partir tous les leurs à la fois.
        let mut cache: BTreeMap<String, bool> = BTreeMap::new();
        let mut en_panne = |id: &str| *cache.entry(id.to_string()).or_insert_with(|| hs(id, t));
        let occupes: BTreeSet<String> = log
            .lots
            .iter()
            .filter(|l| l.fini_le.is_some() && un_a_la_fois(&l.noeud))
            .map(|l| l.noeud.clone())
            .collect();
        let mut noeuds: Vec<String> = Vec::new();
        for l in log.lots.iter().filter(|l| l.vers.is_none()) {
            if !noeuds.contains(&l.noeud) && !occupes.contains(&l.noeud) {
                noeuds.push(l.noeud.clone());
            }
        }
        let mut attente = false;
        for noeud in noeuds {
            if en_panne(&noeud) {
                attente = true;
                continue;
            }
            let ids: Vec<usize> = (0..log.lots.len())
                .filter(|&k| log.lots[k].noeud == noeud && log.lots[k].vers.is_none())
                .collect();
            let mut parti = false;
            let mut reste = false;
            for k in ids {
                let Some(cible) = d.carte.bastions.get(log.lots[k].bastion).map(|b| b.point) else {
                    continue;
                };
                let charges: BTreeMap<String, usize> =
                    log.lots.iter().fold(BTreeMap::new(), |mut m, l| {
                        *m.entry(l.vers.clone().unwrap_or_else(|| l.noeud.clone()))
                            .or_default() += 1;
                        m
                    });
                let mut bloque = |id: &str| {
                    en_panne(id)
                        || (id.starts_with("superviseur:")
                            && charges.get(id).copied().unwrap_or(0) >= r.capacite_de(id))
                };
                if let Some(vers) = suivant(d, &noeud, cible, &mut bloque) {
                    let duree = duree_etape(d, r, &noeud, &vers, cible);
                    log.lots[k].vers = Some(vers);
                    log.lots[k].fini_le = Some(t + duree);
                    parti = true;
                    if un_a_la_fois(&noeud) {
                        break;
                    }
                } else {
                    reste = true;
                }
            }
            if !parti || reste {
                attente = true;
            }
        }
        if t >= a {
            break;
        }
        // Le prochain moment où il se passe quelque chose.
        let mut suite = log.prochain_envoi.min(a);
        for l in &log.lots {
            if let Some(f) = l.fini_le {
                suite = suite.min(f);
            }
            if let Some(p) = l.pille_le {
                suite = suite.min(p);
            }
        }
        if attente {
            suite = suite.min(t + pas);
        }
        t = suite.max(t + 1).min(a);
    }
    log.maj_le = a;
    arrivees
}

/// D961 (Jonathan, 14/12 : les trains de la Capitale « à la vitesse d'un train ») : la durée d'une étape d'un lot, de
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

/// Un Superviseur traite un lot à la fois ; la Capitale et les Métropoles les font tous partir ensemble.
fn un_a_la_fois(noeud: &str) -> bool {
    noeud.starts_with("superviseur:")
}

/// Le nom des lots qui sont bloqués à un nœud hors service, par bastion.
pub fn coinces(log: &Logistique, hs: &dyn Fn(&str) -> bool) -> BTreeSet<usize> {
    log.lots
        .iter()
        .filter(|l| l.vers.is_none() && hs(&l.noeud))
        .map(|l| l.bastion)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    fn bastion_loin(d: &Donnees) -> usize {
        (0..d.carte.bastions.len())
            .max_by(|&a, &b| {
                let da = route(d, CAPITALE, d.carte.bastions[a].point).len();
                let db = route(d, CAPITALE, d.carte.bastions[b].point).len();
                da.cmp(&db)
            })
            .unwrap()
    }

    /// Capitale → Métropole → Superviseurs → bastion : une minute par relais, deux pour livrer.
    #[test]
    fn un_lot_va_de_superviseur_en_superviseur() {
        let d = donnees();
        let b = bastion_loin(d);
        let chemin = route(d, CAPITALE, d.carte.bastions[b].point);
        assert!(chemin.len() >= 3, "{chemin:?}");
        assert_eq!(chemin[0], CAPITALE);
        assert!(chemin[1].starts_with("metropole:"));
        assert!(chemin[2..].iter().all(|n| n.starts_with("superviseur:")));
        let r = &d.front.logistique;
        let mut log = Logistique::neuve(r, 0);
        log.deposer(CAPITALE.into(), b, 400.0, 200.0, 0.0, None, 0);
        let arrivees = avancer(
            d,
            &d.front.logistique,
            &mut log,
            3 * 3600 - 1,
            &|_, _| false,
            &|_| Vec::new(),
        );
        assert_eq!(arrivees.len(), 1);
        assert_eq!(
            arrivees[0].instant,
            duree_route(d, CAPITALE, d.carte.bastions[b].point)
        );
        assert!(log.lots.is_empty());
    }

    /// Un Superviseur en panne garde le lot qu'il a, et ne reçoit plus rien, le temps des réparations.
    #[test]
    fn un_superviseur_en_panne_bloque_le_lot() {
        let d = donnees();
        let b = bastion_loin(d);
        let chemin = route(d, CAPITALE, d.carte.bastions[b].point);
        let dernier = chemin.last().unwrap().clone();
        let r = &d.front.logistique;
        // Le dernier Superviseur tombe dès qu'il a reçu le lot, jusqu'à t = 10 000.
        let pb = d.carte.bastions[b].point;
        let arrive_chez_lui =
            duree_route(d, CAPITALE, pb) - duree_etape(d, r, &dernier, LIVRER, pb);
        let panne = |id: &str, t: i64| id == dernier && t >= arrive_chez_lui && t < 10_000;
        let mut log = Logistique::neuve(r, 0);
        log.deposer(CAPITALE.into(), b, 400.0, 200.0, 0.0, None, 0);
        let arrivees = avancer(d, &d.front.logistique, &mut log, 9_000, &panne, &|_| {
            Vec::new()
        });
        assert!(arrivees.is_empty());
        assert_eq!(log.lots[0].noeud, dernier);
        assert_eq!(coinces(&log, &|id| panne(id, 9_000)), BTreeSet::from([b]));
        let arrivees = avancer(d, &d.front.logistique, &mut log, 20_000, &panne, &|_| {
            Vec::new()
        });
        assert_eq!(arrivees.len(), 1);
        assert!(arrivees[0].instant >= 10_000 + r.livraison_s);
    }

    /// La Capitale envoie un lot par heure à chaque bastion en service.
    #[test]
    fn la_capitale_envoie_ses_lots() {
        let d = donnees();
        let r = &d.front.logistique;
        let mut log = Logistique::neuve(r, 0);
        let arrivees = avancer(
            d,
            &d.front.logistique,
            &mut log,
            5 * 3600 + 1800,
            &|_, _| false,
            &|_| vec![(0, 400.0, 200.0), (1, 400.0, 200.0)],
        );
        assert_eq!(arrivees.len(), 10, "{arrivees:?}");
        // La Capitale les fait partir ensemble : chacun arrive en même temps que s'il était seul.
        let b0 = d.carte.bastions[0].point;
        assert_eq!(arrivees[0].instant, 3600 + duree_route(d, CAPITALE, b0));
        assert!(arrivees.iter().all(|a| a.munitions_kg == 400.0));
    }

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
