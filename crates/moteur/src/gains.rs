//! D1459 : ce qu'un niveau de plus apporte à un bâtiment, avec les mêmes règles que le jeu. La page « Niveau » le montre avant
//! le prix : le joueur sait ce qu'il achète.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::types::IdBatiment;

/// Une valeur qui change avec le niveau.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Gain {
    /// Sa clé dans les textes (`jeu.page_batiment.niveau.gains`), qui en donne le nom et l'unité.
    pub quoi: String,
    pub avant: f64,
    pub apres: f64,
}

/// Le prochain niveau qui ouvre une place ou une ligne, quand le niveau suivant n'en ouvre pas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Palier {
    pub niveau: u32,
    pub gains: Vec<Gain>,
}

/// Ce qui change par paliers : une place, une ligne, une génération.
const PALIERS: [&str; 18] = [
    "robots",
    "lignes",
    "emplacements",
    "outils",
    "generation",
    "cuve_lignes",
    "batiments",
    "personnel",
    "quais",
    "commandes",
    "hangars",
    "flottes",
    "tourelles",
    "generateurs",
    "modules",
    "machines",
    "entrees",
    "recherches",
];

/// Tout ce que donne ce bâtiment à ce niveau.
fn donne(d: &Donnees, id: IdBatiment, n: u32) -> Vec<(&'static str, f64)> {
    let p = &d.production;
    let r = &d.batiments.regles;
    let mut v = match id {
        IdBatiment::Commandement => vec![
            ("batiments", f64::from(r.places(n))),
            ("personnel", p.commandement.places(n) as f64),
        ],
        IdBatiment::Centrale => vec![
            ("lignes", d.centrale.lignes(n) as f64),
            ("emplacements", d.centrale.emplacements_etage(n) as f64),
            ("outils", d.centrale.outils(n) as f64),
            ("generation", f64::from(d.centrale.generation_max(n))),
            ("combustible_kg", d.centrale.capacite_stock_kg(n)),
        ],
        IdBatiment::Entrepot => vec![
            ("capacite_kg", p.entrepot.capacite_kg(n)),
            ("cuve_kg", p.entrepot.cuve_kg(n)),
            ("cuve_lignes", f64::from(p.entrepot.cuve_lignes(n))),
        ],
        IdBatiment::Quai => vec![
            ("quais", f64::from(d.metropole.regles.quais_ouverts(n))),
            ("commandes", f64::from(d.metropole.regles.quais_base + n)),
        ],
        IdBatiment::Spatioport => vec![
            ("hangars", p.spatioport.places(n) as f64),
            ("flottes", f64::from(p.spatioport.flottes(n))),
        ],
        IdBatiment::Foreuse => vec![
            ("robots", p.foreuse.places_robots(n) as f64),
            ("lignes", p.foreuse.lignes(n) as f64),
            // D1557 : ce que tire un ROBX Gen I à ce niveau.
            (
                "robot_kg_h",
                p.foreuse.robx(1).map_or(0.0, |r| r.kg_h) * p.foreuse.facteur_niveau(&p.niveaux, n),
            ),
        ],
        IdBatiment::Raffinerie => vec![
            ("lignes", p.raffinerie.lignes(n) as f64),
            (
                "debit_kg_h",
                p.niveaux
                    .debit(p.raffinerie.base_kg_h, p.raffinerie.par_niveau, n),
            ),
        ],
        IdBatiment::Fonderie => vec![
            ("lignes", p.fonderie.lignes(n) as f64),
            (
                "debit_kg_h",
                p.niveaux
                    .debit(p.fonderie.base_kg_h, p.fonderie.par_niveau, n)
                    * p.fonderie.lignes(n) as f64,
            ),
        ],
        IdBatiment::Faconneuse => vec![
            ("lignes", crate::faconneuse::nb_lignes(n) as f64),
            (
                "vitesse_pct",
                100.0 * (crate::faconneuse::vitesse_niveau(d, n) - 1.0),
            ),
        ],
        IdBatiment::Assembleuse => vec![
            ("lignes", p.assembleuse.lignes(n) as f64),
            ("bras", crate::programmes::bras(d, n) as f64),
            (
                "debit_h",
                p.niveaux
                    .debit(p.assembleuse.base_par_h, p.assembleuse.par_niveau, n)
                    * p.assembleuse.lignes(n) as f64,
            ),
        ],
        IdBatiment::Constructeur => vec![
            ("bras", crate::montages::bras(d, n) as f64),
            (
                "debit_h",
                p.niveaux
                    .debit(p.constructeur.base_par_h, p.constructeur.par_niveau, n),
            ),
        ],
        IdBatiment::Chantier => vec![
            ("modules", p.chantier.places(n) as f64),
            (
                "debit_h",
                p.niveaux
                    .debit(p.chantier.base_par_h, p.chantier.par_niveau, n),
            ),
            (
                "travaux_pct",
                f64::from(n) * r.chantier_vitesse_par_niveau * 100.0,
            ),
            (
                "remise_pct",
                (f64::from(n) * r.chantier_remise_tx_par_niveau).min(r.chantier_remise_tx_max)
                    * 100.0,
            ),
        ],
        IdBatiment::Recycleur => vec![(
            "debit_kg_h",
            p.niveaux
                .debit(p.recycleur.base_kg_h, p.recycleur.par_niveau, n),
        )],
        IdBatiment::Bourse => {
            let b = &d.ligues.bourse;
            vec![(
                "frais_pct",
                (b.frais_pct - f64::from(n) * b.frais_par_niveau).max(b.frais_min_pct),
            )]
        }
        IdBatiment::Perimetre => vec![
            ("tourelles", p.perimetre.places(n) as f64),
            ("generateurs", p.perimetre.places_dome(n) as f64),
        ],
        IdBatiment::Caserne => vec![
            (
                "recrues_jour",
                24.0 * r.caserne_recrues_h * (1.0 + r.caserne_recrues_par_niveau * f64::from(n)),
            ),
            (
                "recrues_max",
                r.caserne_recrues_max + r.caserne_recrues_max_par_niveau * f64::from(n),
            ),
        ],
        // D1794 : un multiplicateur, pas une portée.
        IdBatiment::Radar => vec![(
            "vue_pct",
            100.0 * (1.0 + r.radar_vue_base + r.radar_vue_par_niveau * f64::from(n)),
        )],
        // D1844, D1845 : les missiles d'une salve, et la portée des courtes distances.
        IdBatiment::LanceMissiles => {
            let (f, t) = (&d.metiers.raider.frappe, &d.metiers.support.tir);
            vec![
                (
                    "salve",
                    (f.salve + n as usize / f.salve_tous_les.max(1)) as f64,
                ),
                (
                    "portee_km",
                    (t.portee_u + t.portee_par_niveau_u * f64::from(n)) / 10.0,
                ),
            ]
        }
        IdBatiment::Cuisine => vec![
            ("lignes", d.cuisine.lignes(n) as f64),
            ("machines", d.cuisine.machines_max(n) as f64),
            ("entrees", d.cuisine.entrees_max(n) as f64),
        ],
        // Les recherches se choisissent dès son niveau 1 (D1332).
        IdBatiment::Labo => vec![("recherches", f64::from(n.min(1)))],
        IdBatiment::Fusionneur
        | IdBatiment::Gare
        | IdBatiment::TourDrones
        | IdBatiment::AtelierVehicules => vec![],
    };
    // L'Entrepôt et la Centrale ont leurs propres capacités, dites plus haut.
    if !matches!(id, IdBatiment::Entrepot | IdBatiment::Centrale) {
        v.push(("stockage_kg", d.batiments.fiche(id).stockage_kg(r, n)));
    }
    v
}

fn ecart(d: &Donnees, id: IdBatiment, de: u32, a: u32) -> Vec<Gain> {
    donne(d, id, de)
        .into_iter()
        .zip(donne(d, id, a))
        .filter(|((_, x), (_, y))| (x - y).abs() > 1e-9)
        .map(|((quoi, avant), (_, apres))| Gain {
            quoi: quoi.to_string(),
            avant,
            apres,
        })
        .collect()
}

fn ouvre(gains: &[Gain]) -> bool {
    gains.iter().any(|g| PALIERS.contains(&g.quoi.as_str()))
}

/// Ce que le niveau suivant apporte, la santé de la base comprise : chaque niveau de bâtiment la renforce.
pub fn suivant(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> Vec<Gain> {
    let n = etat.niveau(id);
    if n >= d.batiments.regles.niveau_max {
        return Vec::new();
    }
    let mut gains = ecart(d, id, n, n + 1);
    // D1839 : le Radar d'un Support fait aussi porter plus loin tous ses radars.
    if id == IdBatiment::Radar && crate::metiers::est(etat, crate::types::Ligue::Support) {
        let portee = |n| crate::veille::portee_au_niveau(d, n);
        if portee(n + 1) > portee(n) + 1e-9 {
            gains.push(Gain {
                quoi: "portee_radars".to_string(),
                avant: 100.0 * portee(n),
                apres: 100.0 * portee(n + 1),
            });
        }
    }
    if let Some(f) = crate::structures::fiche(d, crate::structures::COLONIE) {
        let base = etat.niveau_base();
        let pv = |n| f.pv(n) * d.flottes.combat.pv_reference;
        let (avant, apres) = (pv(base), pv(base + 1));
        if apres - avant > 1e-9 {
            gains.push(Gain {
                quoi: "sante_base".to_string(),
                avant,
                apres,
            });
        }
    }
    gains
}

/// Le prochain niveau qui ouvre une place ou une ligne ; rien si c'est déjà le niveau suivant.
pub fn palier(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> Option<Palier> {
    let n = etat.niveau(id);
    let max = d.batiments.regles.niveau_max;
    if n >= max || ouvre(&ecart(d, id, n, n + 1)) {
        return None;
    }
    (n + 2..=max).find_map(|vise| {
        let mut gains = ecart(d, id, n, vise);
        gains.retain(|g| PALIERS.contains(&g.quoi.as_str()));
        (!gains.is_empty()).then_some(Palier {
            niveau: vise,
            gains,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> (Donnees, EtatBase) {
        let d = crate::donnees::donnees().clone();
        let etat = EtatBase::neuve_avec(&d, 0);
        (d, etat)
    }

    /// L'Excavation (D1557) : retapée au niveau 1, son robot creuse deux fois plus vite ; ensuite la page dit à quel niveau
    /// vient la place suivante.
    #[test]
    fn l_excavation_dit_ses_gains_et_son_palier() {
        let (d, mut etat) = base();
        let id = IdBatiment::Foreuse;
        etat.batiments.get_mut(&id).unwrap().niveau = 0;
        let gains = suivant(&d, &etat, id);
        let robot = gains.iter().find(|g| g.quoi == "robot_kg_h").unwrap();
        assert_eq!((robot.avant, robot.apres), (60.0, 120.0));
        assert!(!gains.iter().any(|g| g.quoi == "robots"));

        etat.batiments.get_mut(&id).unwrap().niveau = 1;
        assert!(!suivant(&d, &etat, id).iter().any(|g| g.quoi == "robots"));
        let p = palier(&d, &etat, id).unwrap();
        let robots = p.gains.iter().find(|g| g.quoi == "robots").unwrap();
        assert_eq!(
            robots.apres,
            d.production.foreuse.places_robots(p.niveau) as f64
        );
        assert!(robots.apres > robots.avant);
        assert_eq!(d.production.foreuse.places_robots(p.niveau - 1), 1);
    }

    /// Chaque niveau dit ce qu'il apporte, ou le prochain niveau qui ouvre quelque chose (sauf tout en haut de l'échelle).
    #[test]
    fn chaque_niveau_dit_ce_qu_il_vaut() {
        let (d, mut etat) = base();
        // Les frais de la Bourse touchent leur plancher ; la Gare ne change pas avec son niveau.
        let sans = [IdBatiment::Bourse, IdBatiment::Gare];
        for fiche in d
            .batiments
            .batiments
            .iter()
            .filter(|f| !sans.contains(&f.id))
        {
            for niveau in 0..d.batiments.regles.niveau_max - 10 {
                if let Some(b) = etat.batiments.get_mut(&fiche.id) {
                    b.niveau = niveau;
                    assert!(
                        !suivant(&d, &etat, fiche.id).is_empty()
                            || palier(&d, &etat, fiche.id).is_some(),
                        "{:?} niveau {niveau}",
                        fiche.id
                    );
                }
            }
        }
    }

    /// L'énergie annoncée pour le niveau suivant est celle qu'on constate après l'achat, robots compris.
    #[test]
    fn l_energie_annoncee_est_celle_du_niveau_suivant() {
        let (d, mut etat) = base();
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let id = IdBatiment::Foreuse;
        etat.batiments.get_mut(&id).unwrap().niveau = 1;
        etat.foreuse.robots = vec![1];
        let lire = |e: &EtatBase| {
            let v = crate::vue::construire_avec(&d, e, e.calcule_le);
            v.batiments.iter().find(|b| b.id == id).unwrap().clone()
        };
        let avant = lire(&etat);
        etat.batiments.get_mut(&id).unwrap().niveau = 2;
        let apres = lire(&etat);
        let annonce = avant.consommation_suivante_mw.unwrap();
        assert!((annonce - apres.consommation_mw).abs() < 1e-9);
        assert!(annonce > avant.consommation_mw);
    }
}
