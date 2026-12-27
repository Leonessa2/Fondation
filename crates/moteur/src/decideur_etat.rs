//! D1161 (lot T7, PLAN-ECONOMIE-TERRAN § 3.7, ETUDE-ECONOMIES-CAMPS § 7 et § 8) : le décideur de l'État, par règles,
//! sans Claude. À chaque passage du front, il dit :
//! - dans quel ordre les trains servent les bastions (le plus entamé d'abord, ou le secteur que le Parlement a voté) ;
//! - ce que la Capitale envoie à chaque bastion (ce qui manque à son dépôt, moins ce qui est en route, par lots) et aux
//!   gares des Superviseurs (leurs plaques de réparation) ;
//! - quel atelier elle sert d'abord quand elle manque (la loi `priorite_capitale`, lue par `capitale_production`) ;
//! - ses besoins du jour, publiés pour les colons avec une prime du Trésor (la loi `budget_front`).
//!
//! Le serveur et le banc de 90 jours l'appellent de la même façon. Claude (plus tard) ne fera que choisir à la place de
//! ces règles, dans les mêmes bornes.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::front::{EtatBastion, ReglesFront};
use crate::superviseurs::ReglesSuperviseurs;
use crate::trains_etat::{DemandeEnvoi, ReseauEtat};

/// L'atelier que la Capitale sert d'abord quand elle manque (la loi `priorite_capitale`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Priorite {
    /// La règle d'avant : les tourelles, puis les munitions, puis la Caserne.
    #[default]
    Munitions,
    /// Sa Raffinerie traite le pétrole et le charbon avant la roche.
    Carburant,
    /// Sa Façonneuse fait les plaques avant les vis ; ses munitions et sa Caserne laissent les plaques des envois.
    Plaques,
    /// Comme `Plaques`, et ses trains servent les gares des Superviseurs avant les bastions.
    Reparations,
    /// Elle forme ses escouades avant de faire des munitions.
    Caserne,
}

impl Priorite {
    /// L'option votée (0 à 4).
    pub fn de_loi(v: u32) -> Self {
        match v {
            1 => Priorite::Carburant,
            2 => Priorite::Plaques,
            3 => Priorite::Reparations,
            4 => Priorite::Caserne,
            _ => Priorite::Munitions,
        }
    }

    /// Elle garde les plaques de ses envois avant de les assembler.
    pub fn garde_plaques(self) -> bool {
        matches!(self, Priorite::Plaques | Priorite::Reparations)
    }
}

/// Les règles des besoins du jour de la Capitale (`capitale.toml [ateliers_capitale.besoins]`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBesoins {
    /// Au plus tant de besoins par jour.
    pub nombre: usize,
    /// Un produit dont le stock est sous ce % de sa réserve visée.
    pub seuil_pct: f64,
    /// Elle en demande ce % du manque, au plus `max_kg`.
    pub part_pct: f64,
    pub max_kg: f64,
    /// D1460 : pour les rations, au plus tant (en rations simples).
    pub max_rations: f64,
    /// La prime du Trésor par unité, au plus ce % du prix.
    pub prime_max_pct: f64,
    /// Ce qu'elle peut demander, et ce qu'elle en paie (TX par unité de l'objet).
    pub prix: BTreeMap<String, f64>,
}

/// Un besoin du jour de la Capitale, publié pour les colons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BesoinCapitale {
    /// `besoin-<période>-<planète>-<objet>`, le même pour tout le monde.
    pub id: String,
    pub objet: String,
    /// En unités de l'objet (comme les stocks).
    pub quantite: f64,
    /// Ce qu'elle paie l'unité (une vente), et la prime du Trésor par unité en plus.
    pub prix_tx: f64,
    pub prime_tx: f64,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

/// Le secteur d'un bastion vu de la Capitale (l'axe le plus marqué ; le nord en haut de la carte) : 1 nord, 2 est,
/// 3 sud, 4 ouest ; 0 s'il n'existe pas.
pub fn secteur(d: &Donnees, bastion: usize) -> u32 {
    let Some(b) = d.carte.bastions.get(bastion) else {
        return 0;
    };
    let (dx, dy) = (
        b.point[0] - d.carte.capitale[0],
        b.point[1] - d.carte.capitale[1],
    );
    if dx.abs() >= dy.abs() {
        if dx >= 0.0 {
            2
        } else {
            4
        }
    } else if dy < 0.0 {
        1
    } else {
        3
    }
}

/// D1190 (Preda, 18/12, Q-K252 : « par défaut, la Capitale ravitaille d'abord les bastions les plus proches de la Capitale
/// et des Métropoles, qui sont la fin du jeu ») : la distance (u) d'un bastion à la plus proche de la Capitale et des
/// Métropoles.
pub fn eloignement(d: &Donnees, bastion: usize) -> f64 {
    let Some(b) = d.carte.bastions.get(bastion) else {
        return f64::INFINITY;
    };
    std::iter::once(d.carte.capitale)
        .chain(d.carte.villes.values().copied())
        .map(|p| crate::trajets::distance(b.point, p))
        .fold(f64::INFINITY, f64::min)
}

/// L'ordre dans lequel la Capitale sert ses bastions en service : ceux du secteur voté d'abord (`front_prioritaire`,
/// 0 : aucun), puis les plus proches de la Capitale et des Métropoles (D1190, Q-K252 ; avant : les plus entamés, D1157),
/// le plus entamé d'abord à distance égale. Les ordres du Gouvernement passent juste après le secteur voté (D1179, G1).
pub fn ordre_bastions(
    d: &Donnees,
    en_service: &[usize],
    etat_pct: &dyn Fn(usize) -> f64,
    front_prioritaire: u32,
) -> Vec<usize> {
    let dans = |k: usize| front_prioritaire != 0 && secteur(d, k) == front_prioritaire;
    let mut ordre = en_service.to_vec();
    ordre.sort_by(|&a, &b| {
        dans(b)
            .cmp(&dans(a))
            .then(eloignement(d, a).total_cmp(&eloignement(d, b)))
            .then(etat_pct(a).total_cmp(&etat_pct(b)))
            .then(a.cmp(&b))
    });
    ordre
}

/// D1114, D1158, D1159 : ce que la Capitale envoie à ses bastions, lot après lot : ce qui manque à chaque dépôt
/// (munitions, carburant, plaques, tourelles de garnison, escouades), moins ce qui est déjà en route, au plus un lot par
/// période.
#[derive(Debug, Clone)]
pub struct EnvoisBastions {
    ordre: Vec<usize>,
    manque: BTreeMap<usize, BTreeMap<String, f64>>,
    lots: BTreeMap<String, f64>,
    unites: BTreeSet<String>,
}

impl EnvoisBastions {
    pub fn nouveaux(
        d: &Donnees,
        r: &ReglesFront,
        bastions: &BTreeMap<usize, EtatBastion>,
        ordre: &[usize],
        res: &ReseauEtat,
    ) -> Self {
        let a = &d.capitale.ateliers_capitale;
        let tourelle = a.tourelle.clone();
        let escouade = a.population.escouade.clone();
        // D1168 : ses robots ouvriers, jusqu'à robots_max.
        let robot = a.constructeur.robot.clone();
        let periode_h = r.logistique.lot_toutes_s as f64 / 3600.0;
        let manque = ordre
            .iter()
            .map(|&b| {
                let rb = r.bastion(b);
                let (pm, pc, pp, pt, pe, pr) =
                    bastions
                        .get(&b)
                        .map_or((0.0, 0.0, 0.0, 0.0, 0.0, 0.0), |e| {
                            let (m, c, p) = e.place(rb);
                            (
                                m,
                                c,
                                p,
                                e.tourelles_manquantes(rb),
                                e.escouades_manquantes().floor(),
                                f64::from(
                                    a.constructeur
                                        .robots_max
                                        .saturating_sub(e.robots(rb) + e.gestion.reserve_robots),
                                ),
                            )
                        });
                let en_route = |objet: &str| -> f64 {
                    res.envois
                        .iter()
                        .filter(|e| e.bastion == Some(b) && e.livraison.is_none())
                        .filter_map(|e| e.contenu.get(objet))
                        .sum()
                };
                let manques: BTreeMap<String, f64> = [
                    ("munitions_normale", pm),
                    ("carburant", pc),
                    ("plaque", pp),
                    (tourelle.as_str(), pt),
                    (escouade.as_str(), pe),
                    (robot.as_str(), pr),
                ]
                .into_iter()
                .map(|(o, place)| (o.to_string(), (place - en_route(o)).max(0.0)))
                .collect();
                (b, manques)
            })
            .collect();
        let lots = BTreeMap::from([
            (
                "munitions_normale".to_string(),
                r.munitions_kg_h * periode_h,
            ),
            ("carburant".to_string(), r.carburant_kg_h * periode_h),
            ("plaque".to_string(), r.plaques_capitale_h * periode_h),
            (tourelle.clone(), r.tourelles_par_lot),
            (escouade.clone(), a.population.escouades_par_lot),
            (robot.clone(), a.constructeur.robots_par_lot),
        ]);
        EnvoisBastions {
            ordre: ordre.to_vec(),
            manque,
            lots,
            unites: BTreeSet::from([tourelle, escouade, robot]),
        }
    }

    /// Le prochain lot, dans l'ordre des bastions.
    pub fn lot(&mut self) -> Vec<DemandeEnvoi> {
        let EnvoisBastions {
            ordre,
            manque,
            lots,
            unites,
        } = self;
        ordre
            .iter()
            .map(|&b| {
                let restes = manque.entry(b).or_default();
                let mut contenu = BTreeMap::new();
                for (objet, reste) in restes.iter_mut() {
                    let mut q = lots.get(objet).copied().unwrap_or(0.0).min(*reste);
                    if unites.contains(objet) {
                        q = q.floor();
                    }
                    if q > 1e-9 {
                        *reste -= q;
                        contenu.insert(objet.clone(), q);
                    }
                }
                (b, contenu)
            })
            .filter(|(_, c)| !c.is_empty())
            .collect()
    }
}

/// D1160 : les plaques que la Capitale envoie à chaque gare de Superviseur : de quoi réparer ce qui lui manque et garder
/// sa réserve, moins son stock et ce qui est en route, au plus `plaques_par_lot` par lot.
#[derive(Debug, Clone)]
pub struct PlaquesGares {
    restes: Vec<f64>,
    par_lot: Vec<f64>,
}

impl PlaquesGares {
    /// `superviseurs` : par rang, ses règles, son état (%) et s'il est pris par l'Essaim.
    pub fn nouvelles(res: &ReseauEtat, superviseurs: &[(ReglesSuperviseurs, f64, bool)]) -> Self {
        let restes = superviseurs
            .iter()
            .enumerate()
            .map(|(k, (r, pct, prise))| {
                if r.plaques_par_pct <= 0.0 || *prise {
                    return 0.0;
                }
                let gare = crate::registre::gare(k);
                let voulu = (100.0 - pct + r.plaques_reserve_pct) * r.plaques_par_pct;
                let tient = res
                    .stocks
                    .get(&gare)
                    .and_then(|s| s.get("plaque"))
                    .copied()
                    .unwrap_or(0.0);
                let en_route: f64 = res
                    .envois
                    .iter()
                    .filter(|e| e.bastion.is_none() && e.vers == gare && e.livraison.is_none())
                    .filter_map(|e| e.contenu.get("plaque"))
                    .sum();
                (voulu - tient - en_route).max(0.0)
            })
            .collect();
        PlaquesGares {
            restes,
            par_lot: superviseurs
                .iter()
                .map(|(r, _, _)| r.plaques_par_lot)
                .collect(),
        }
    }

    /// Le prochain lot : (rang du Superviseur, plaques).
    pub fn lot(&mut self) -> Vec<(usize, f64)> {
        let par_lot = &self.par_lot;
        self.restes
            .iter_mut()
            .enumerate()
            .filter_map(|(k, reste)| {
                let q = par_lot.get(k).copied().unwrap_or(0.0).min(*reste);
                (q > 1e-9).then(|| {
                    *reste -= q;
                    (k, q)
                })
            })
            .collect()
    }
}

/// D1161 (Q-ECO14) : les besoins du jour de la Capitale : au plus `nombre` produits de son stock sous `seuil_pct` % de
/// leur réserve visée (`visees`), les plus bas d'abord ; `part_pct` % du manque chacun (au plus `max_kg`). La prime du
/// Trésor se partage la part votée de sa caisse (`budget_pct`), au plus `prime_max_pct` % du prix.
#[allow(clippy::too_many_arguments)]
pub fn besoins_du_jour(
    d: &Donnees,
    planete: &str,
    periode: i64,
    stock: &BTreeMap<String, f64>,
    visees: &BTreeMap<String, f64>,
    caisse_tx: i64,
    budget_pct: u32,
) -> Vec<BesoinCapitale> {
    let rb = &d.capitale.ateliers_capitale.besoins;
    let mut bas: Vec<(f64, String, f64)> = rb
        .prix
        .keys()
        .filter_map(|o| {
            let v = visees.get(o).copied().unwrap_or(0.0);
            if v <= 1e-9 {
                return None;
            }
            let s = stock.get(o).copied().unwrap_or(0.0).max(0.0);
            (s / v < rb.seuil_pct / 100.0).then(|| (s / v, o.clone(), v - s))
        })
        .collect();
    bas.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    bas.truncate(rb.nombre);
    let lignes: Vec<(String, f64, f64)> = bas
        .into_iter()
        .filter_map(|(_, o, manque)| {
            let poids = d.poids_kg(&o);
            let max = if o == d.flottes.unites.repas.objet {
                rb.max_rations
            } else if poids > 0.0 {
                rb.max_kg / poids
            } else {
                rb.max_kg
            };
            let q = (manque * rb.part_pct / 100.0).min(max).ceil();
            let prix = rb.prix.get(&o).copied().unwrap_or(0.0);
            (q >= 1.0).then_some((o, q, prix))
        })
        .collect();
    let valeur: f64 = lignes.iter().map(|(_, q, p)| q * p).sum();
    let caisse = caisse_tx.max(0) as f64 * f64::from(budget_pct) / 100.0;
    let x = if valeur > 1e-9 {
        (caisse / valeur).min(rb.prime_max_pct / 100.0)
    } else {
        0.0
    };
    let debut = crate::commandes_metropoles::debut(d, periode);
    let fin = debut + d.metropole.commandes.periode_s;
    lignes
        .into_iter()
        .map(|(objet, quantite, prix)| BesoinCapitale {
            id: format!("besoin-{periode}-{planete}-{objet}"),
            prime_tx: (prix * x * 100.0).floor() / 100.0,
            objet,
            quantite,
            prix_tx: prix,
            debut,
            fin,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Les quatre lois du front : leurs options votées, et la règle d'avant tant que rien n'est voté.
    #[test]
    fn les_lois_du_front() {
        let d = donnees();
        let rien = crate::parlement::lois(d, &BTreeMap::new());
        assert_eq!(
            Priorite::de_loi(rien.priorite_capitale),
            Priorite::Munitions
        );
        assert_eq!(rien.front_prioritaire, 0);
        assert_eq!(rien.budget_front_pct, 50);
        assert!(rien.mobilisation);
        let choix = BTreeMap::from([
            ("priorite_capitale".to_string(), 3),
            ("front_prioritaire".to_string(), 2),
            ("budget_front".to_string(), 2),
            ("effort_de_guerre".to_string(), 1),
        ]);
        let l = crate::parlement::lois(d, &choix);
        assert_eq!(Priorite::de_loi(l.priorite_capitale), Priorite::Reparations);
        assert!(Priorite::de_loi(l.priorite_capitale).garde_plaques());
        assert_eq!(l.front_prioritaire, 2);
        assert_eq!(l.budget_front_pct, 75);
        assert!(!l.mobilisation);
    }

    /// D1190 (Q-K252) : le plus proche de la Capitale ou d'une Métropole d'abord ; avec un secteur voté, ceux de ce
    /// secteur passent devant.
    #[test]
    fn l_ordre_des_bastions() {
        let d = donnees();
        let tous: Vec<usize> = (0..d.carte.bastions.len()).collect();
        let pct = |k: usize| 100.0 - k as f64;
        let ordre = ordre_bastions(d, &tous, &pct, 0);
        assert!(ordre
            .windows(2)
            .all(|w| eloignement(d, w[0]) <= eloignement(d, w[1])));
        assert!(eloignement(d, ordre[0]) < eloignement(d, *ordre.last().unwrap()));
        for s in 1..=4u32 {
            let ordre = ordre_bastions(d, &tous, &pct, s);
            let n = tous.iter().filter(|&&k| secteur(d, k) == s).count();
            assert!(ordre[..n].iter().all(|&k| secteur(d, k) == s), "{s}");
            assert!(ordre[n..].iter().all(|&k| secteur(d, k) != s), "{s}");
        }
    }

    /// Au plus quatre besoins, les plus bas d'abord ; la prime se partage la part votée de la caisse, sans dépasser le
    /// prix ; un stock assez plein ne demande rien.
    #[test]
    fn les_besoins_du_jour() {
        let d = donnees();
        let rb = &d.capitale.ateliers_capitale.besoins;
        let visees: BTreeMap<String, f64> = rb.prix.keys().map(|o| (o.clone(), 1000.0)).collect();
        let mut stock: BTreeMap<String, f64> = visees.clone();
        assert!(besoins_du_jour(d, "teide", 3, &stock, &visees, 0, 50).is_empty());
        stock.insert("plaque".into(), 0.0);
        stock.insert("munitions_normale".into(), 100.0);
        stock.insert("ferrite".into(), 300.0);
        stock.insert("carburant".into(), 450.0);
        let b = besoins_du_jour(d, "teide", 3, &stock, &visees, 0, 50);
        let objets: Vec<&str> = b.iter().map(|x| x.objet.as_str()).collect();
        assert_eq!(
            objets,
            ["plaque", "munitions_normale", "ferrite", "carburant"]
        );
        assert!(b.iter().all(|x| x.prime_tx == 0.0 && x.fin > x.debut));
        assert_eq!(b[0].quantite, 500.0);
        assert!(b[0].id.starts_with("besoin-3-teide-"));
        // Une caisse énorme : la prime plafonne au prix.
        let riche = besoins_du_jour(d, "teide", 3, &stock, &visees, i64::MAX / 4, 50);
        assert!(riche.iter().all(|x| (x.prime_tx - x.prix_tx).abs() < 0.011));
        // Une petite caisse : les primes promises tiennent dans la part votée.
        let pauvre = besoins_du_jour(d, "teide", 3, &stock, &visees, 1000, 50);
        let promis: f64 = pauvre.iter().map(|x| x.quantite * x.prime_tx).sum();
        assert!(promis <= 500.0 + 1e-6 && promis > 0.0, "{promis}");
    }

    /// D1161 (lot T7, critère du plan ; PLAN-ECONOMIE-TERRAN § 6) : la planète, 90 jours, sans Claude. Chaque heure, le
    /// décideur choisit ce que la Capitale envoie, ses trains roulent, ses ateliers produisent, ses bastions consomment et
    /// se battent contre leurs couvées (comme le banc du déclin), les replis prennent la relève. `joueurs` colons actifs
    /// livrent chacun `PLAQUES_COLON_JOUR` plaques par jour aux bastions les plus entamés et, s'il y en a au moins un,
    /// remplissent chaque jour les besoins de la Capitale. Rend le nombre de bastions tombés à la fin, et imprime l'état
    /// tous les 10 jours.
    fn quatre_vingt_dix_jours(joueurs: usize, priorite: Priorite) -> usize {
        use crate::front::{self, LivraisonBastion, Voie};
        use crate::trains_etat::{self, Contexte};
        use std::cell::RefCell;
        // Ce qu'un colon actif livre aux bastions par jour (le banc du déclin : 500 plaques par joueur et par jour).
        const PLAQUES_COLON_JOUR: f64 = 500.0;
        let d = donnees();
        let niveaux = crate::batiments_etat::Niveaux::new();
        let r = crate::batiments_etat::regles_front(d, &niveaux);
        let h = crate::hordes::regles(d);
        let t0 = 1_797_206_400;
        let n = d.carte.bastions.len();
        let mut res = ReseauEtat::neuf(&r.logistique, 0);
        let mut bastions: BTreeMap<usize, EtatBastion> = (0..n)
            .map(|k| (k, EtatBastion::neuf(r.bastion(k), 0)))
            .collect();
        let mut prochaine = vec![0i64; n];
        let superviseurs: Vec<(ReglesSuperviseurs, f64, bool)> = (0..d.carte.superviseurs.len())
            .map(|k| {
                (
                    crate::batiments_etat::regles_structure(d, &niveaux, k),
                    100.0,
                    false,
                )
            })
            .collect();
        let places = |k: usize, _t: i64| {
            crate::lignes::totales(&d.ligues.lignes, crate::lignes::niveau(d, &niveaux, k))
        };
        let hs = |_: &str, _: i64| false;
        let periode_s = d.metropole.commandes.periode_s.max(1);
        let mut periode_faite = -1i64;
        let mut besoins_livres = 0usize;
        println!("{joueurs} colons, priorité {priorite:?}");
        let livraison = |bastion: usize, instant: i64, voie: Voie| LivraisonBastion {
            bastion,
            instant,
            arrivee: instant,
            munitions_kg: 0.0,
            carburant_kg: 0.0,
            plaques: 0.0,
            voie,
            prime_tx: 0,
            civisme: 0,
            acheminement_tx: 0,
            nettoyage: false,
            superviseur: None,
        };
        for heure in 1..=90 * 24i64 {
            let t = heure * 3600;
            let en_service: Vec<usize> = (0..n)
                .filter(|&k| {
                    front::en_service(d, &bastions, k)
                        && bastions.get(&k).is_some_and(|b| b.tombe_le.is_none())
                })
                .collect();
            let ordre = ordre_bastions(d, &en_service, &|k| bastions[&k].etat_pct, 0);
            // Les colons remplissent les besoins du jour de la Capitale (le premier qui les livre).
            if joueurs > 0 && res.dote && t / periode_s != periode_faite {
                periode_faite = t / periode_s;
                let plan = &res.production.capitale;
                let visees = crate::capitale_production::reserves(d, &plan.besoins, plan.reserve_h);
                let stock = res
                    .stocks
                    .get(crate::registre::CAPITALE)
                    .cloned()
                    .unwrap_or_default();
                for b in besoins_du_jour(d, "teide", periode_faite, &stock, &visees, 0, 50) {
                    *res.stocks
                        .entry(crate::registre::CAPITALE.to_string())
                        .or_default()
                        .entry(b.objet)
                        .or_insert(0.0) += b.quantite;
                    besoins_livres += 1;
                }
            }
            let envois = RefCell::new(EnvoisBastions::nouveaux(d, &r, &bastions, &ordre, &res));
            let gares = RefCell::new(PlaquesGares::nouvelles(&res, &superviseurs));
            let envoi = |_t: i64| envois.borrow_mut().lot();
            let aux_gares = |_t: i64| gares.borrow_mut().lot();
            let ctx = Contexte {
                hs: &hs,
                places: &places,
                joueurs: &[],
                envoi: &envoi,
                gares: &aux_gares,
                en_service: ordre.len(),
                allure: crate::capitale_production::Allure {
                    priorite,
                    ..Default::default()
                },
            };
            let passage = trains_etat::avancer(d, &r.logistique, &mut res, t, &ctx);
            let mut arrivees = passage.arrivees;
            arrivees.sort_by_key(|a| a.instant);
            for a in arrivees {
                let service = front::en_service(d, &bastions, a.bastion);
                let Some(b) = bastions.get_mut(&a.bastion) else {
                    continue;
                };
                let rb = r.bastion(a.bastion);
                front::avancer(rb, b, a.instant, service);
                let l = LivraisonBastion {
                    munitions_kg: a.munitions_kg,
                    carburant_kg: a.carburant_kg,
                    plaques: a.plaques,
                    ..livraison(a.bastion, a.instant, Voie::Superviseur)
                };
                front::recevoir(rb, b, &l);
                b.poser_tourelles(rb, a.tourelles);
                b.recevoir_escouades(rb, a.escouades);
            }
            // Les plaques des colons, aux plus entamés d'abord.
            let mut plaques = joueurs as f64 * PLAQUES_COLON_JOUR / 24.0;
            for &k in &ordre {
                if plaques <= 1e-9 {
                    break;
                }
                let service = front::en_service(d, &bastions, k);
                let rb = r.bastion(k);
                let b = bastions.get_mut(&k).unwrap();
                front::avancer(rb, b, t, service);
                let l = LivraisonBastion {
                    plaques,
                    ..livraison(k, t, Voie::Moi)
                };
                let (_, _, entre) = front::recevoir(rb, b, &l);
                plaques -= entre;
            }
            for (k, suivante) in prochaine.iter_mut().enumerate() {
                let service = front::en_service(d, &bastions, k);
                let rb = r.bastion(k);
                let cible = front::cible_infra(d, &niveaux, k);
                let b = bastions.get_mut(&k).unwrap();
                while service && *suivante <= t {
                    let quand = (*suivante).max(b.maj_le);
                    front::avancer(rb, b, quand, service);
                    let par_jour = 86_400.0 * h.cadence_bastion
                        / crate::couvees::remplissage_s(d, t0, 1.0, t0 + quand).max(1) as f64;
                    *suivante = quand + (86_400.0 / par_jour.max(0.01)) as i64;
                    if quand == 0 || b.tombe_le.is_some() {
                        continue;
                    }
                    if let Some(c) = &cible {
                        let niveau = crate::hordes::niveau(d, t0, t0 + quand);
                        let gros = crate::hordes::contre_bastion(
                            d,
                            &crate::hordes::unites(d, niveau, false),
                        );
                        let coup = crate::hordes::degats_bastion(d, rb, b, &gros, c, t0 + quand);
                        front::subir(b, coup, quand);
                    }
                }
                front::avancer(rb, b, t, service);
            }
            if heure % (10 * 24) == 0 {
                let debout: Vec<&EtatBastion> = ordre.iter().map(|k| &bastions[k]).collect();
                let tombes = bastions.values().filter(|b| b.tombe_le.is_some()).count();
                let moyen = debout.iter().map(|b| b.etat_pct).sum::<f64>()
                    / debout.len().max(1) as f64
                    + 0.0;
                let q = |o: &str| {
                    res.stocks
                        .get(crate::registre::CAPITALE)
                        .and_then(|s| s.get(o))
                        .copied()
                        .unwrap_or(0.0)
                };
                let a = &d.capitale.ateliers_capitale;
                println!(
                    "jour {:>2} : {} en service (état moyen {:.0} %), {} tombés ; Capitale : {:.0} kg de munitions, {:.0} plaques, {:.0} escouades, {:.0} habitants ; {} besoins livrés",
                    heure / 24,
                    debout.len(),
                    moyen,
                    tombes,
                    q("munitions_normale"),
                    q("plaque"),
                    q(&a.population.escouade),
                    q(&a.population.habitant),
                    besoins_livres,
                );
            }
        }
        assert!(res.dote);
        bastions.values().filter(|b| b.tombe_le.is_some()).count()
    }

    fn priorite_de_l_environnement() -> Priorite {
        Priorite::de_loi(
            std::env::var("PRIORITE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
        )
    }

    /// Sans colons : la planète tourne seule 90 jours sans blocage ; le front tombe, comme le prévoit le banc du déclin.
    /// `cargo test -q -p moteur --release --lib banc_l_etat_seul -- --ignored --nocapture` ; PRIORITE=0..4 pour la loi.
    #[test]
    #[ignore]
    fn banc_l_etat_seul_90_jours() {
        quatre_vingt_dix_jours(0, priorite_de_l_environnement());
    }

    /// Le banc d'abondance (PLAN-ECONOMIE-TERRAN § 6) : avec des colons actifs qui livrent et remplissent les besoins,
    /// le front tient. JOUEURS="3,10,30" pour d'autres nombres de colons.
    /// `cargo test -q -p moteur --release --lib banc_d_abondance -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn banc_d_abondance() {
        let joueurs: Vec<usize> = std::env::var("JOUEURS")
            .ok()
            .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_else(|| vec![3, 10, 30]);
        for j in joueurs {
            let tombes = quatre_vingt_dix_jours(j, priorite_de_l_environnement());
            println!("→ {j} colons : {tombes} bastions tombés en 90 jours\n");
        }
    }
}
