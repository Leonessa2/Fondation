//! D1301 (Jonathan, 18/12 : « en tant que compte admin je dois pouvoir gérer les items dans les Superviseurs / bastions /
//! Métro / Capitale / couvées / infrastructures du gouvernement… comme si un joueur était en charge de ces bâtiments,
//! avec un fonctionnement automatique si personne ne s'en charge » ; la suite de D1198, les bastions) : les structures
//! d'État à Chantier (Superviseurs, Métropoles, Capitale, infrastructures) gérées comme par un joueur. Leur gérant (un
//! compte admin, ou le Gouvernement par ses ordres) range au Dépôt les robots ouvriers de leur Chantier ou les y
//! installe ; tant qu'il gère, ceux que la Capitale envoie restent au Dépôt. Sans geste pendant `gestion_abandon_h`
//! (`front.toml`), l'automatique reprend et installe ce que garde le Dépôt.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::trains_etat::ReseauEtat;

/// D1301 : le Dépôt d'une structure à Chantier (les robots ouvriers qu'il garde sans les installer) et qui la gère.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GestionStructure {
    #[serde(default)]
    pub reserve_robots: u32,
    /// Le pseudo du compte admin, ou « gouvernement ».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gerant: Option<String>,
    /// L'heure de son dernier geste.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub gere_le: Option<i64>,
}

impl GestionStructure {
    /// Rien au Dépôt et personne qui gère.
    pub fn vide(&self) -> bool {
        self.reserve_robots == 0 && self.gerant.is_none()
    }

    /// Vrai si un gérant s'en occupe encore (un geste depuis moins de `gestion_abandon_h`).
    pub fn manuel(&self, d: &Donnees, instant: i64) -> bool {
        let abandon = (d.front.gestion_abandon_h * 3600.0) as i64;
        self.gerant.is_some() && self.gere_le.is_some_and(|t| instant - t < abandon)
    }
}

/// D1301 : un geste du gérant d'une structure à Chantier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "geste", rename_all = "snake_case")]
pub enum GesteStructure {
    /// Installe au Chantier des robots du Dépôt.
    AffecterRobots {
        nombre: u32,
    },
    /// Range au Dépôt des robots du Chantier.
    RetirerRobots {
        nombre: u32,
    },
    PrendreEnCharge,
    RendreAutomatique,
}

/// Les structures à Chantier de la planète : Superviseurs, Métropoles, Capitale (`superviseur:2`, `metropole:x`,
/// `capitale`), puis les infrastructures (`infra:<id>`). Les bastions ont leur propre gestion (D1198).
pub fn structures(d: &Donnees) -> Vec<String> {
    crate::superviseurs::structures(d)
        .into_iter()
        .map(|(id, _)| id)
        .chain(crate::infrastructures::attaquables(d).map(|m| crate::infrastructures::cible(&m.id)))
        .collect()
}

impl ReseauEtat {
    /// D1301 : la gestion de cette structure (vide si personne ne s'en est occupé).
    pub fn gestion(&self, id: &str) -> GestionStructure {
        self.gestions.get(id).cloned().unwrap_or_default()
    }

    /// D1301 : vrai si un gérant s'occupe de cette structure : ce que la Capitale lui envoie reste au Dépôt.
    pub fn geree(&self, d: &Donnees, id: &str, instant: i64) -> bool {
        self.gestions.get(id).is_some_and(|g| g.manuel(d, instant))
    }

    /// D1301 : sans gérant (ou après `gestion_abandon_h` sans geste), le Dépôt installe ses robots au Chantier, jusqu'au
    /// plafond de la Capitale (jamais moins que ce qu'il a déjà).
    pub fn installer_reserves(&mut self, d: &Donnees, instant: i64) {
        let max = d.capitale.ateliers_capitale.constructeur.robots_max;
        let ids: Vec<String> = self.gestions.keys().cloned().collect();
        for id in ids {
            if self.geree(d, &id, instant) {
                continue;
            }
            let avant = self.robots_de(d, &id);
            let Some(g) = self.gestions.get_mut(&id) else {
                continue;
            };
            g.gerant = None;
            g.gere_le = None;
            let apres = (avant + g.reserve_robots).min(max.max(avant));
            g.reserve_robots -= apres - avant;
            if g.vide() {
                self.gestions.remove(&id);
            }
            if apres != avant {
                self.robots.insert(id, apres);
            }
        }
    }

    /// D1301 : un geste du gérant `gerant` sur la structure `id`. Chaque geste la prend en charge (jusqu'à
    /// `gestion_abandon_h` sans geste) ; « rendre à l'automatique » installe aussitôt ce que garde le Dépôt.
    pub fn gerer(
        &mut self,
        d: &Donnees,
        id: &str,
        geste: &GesteStructure,
        gerant: &str,
        instant: i64,
    ) -> Result<(), Refus> {
        if !structures(d).iter().any(|s| s == id) {
            return Err(Refus::DemandeInvalide);
        }
        let robots = self.robots_de(d, id);
        let g = self.gestions.entry(id.to_string()).or_default();
        let assez = |dispo: u32, n: u32| {
            if n == 0 || n > dispo {
                Err(Refus::QuantiteInvalide)
            } else {
                Ok(n)
            }
        };
        match geste {
            GesteStructure::AffecterRobots { nombre } => {
                let n = assez(g.reserve_robots, *nombre)?;
                g.reserve_robots -= n;
                self.robots.insert(id.to_string(), robots + n);
            }
            GesteStructure::RetirerRobots { nombre } => {
                let n = assez(robots, *nombre)?;
                g.reserve_robots += n;
                self.robots.insert(id.to_string(), robots - n);
            }
            GesteStructure::PrendreEnCharge => {}
            GesteStructure::RendreAutomatique => {
                g.gerant = None;
                g.gere_le = None;
                self.installer_reserves(d, instant);
                return Ok(());
            }
        }
        let g = self.gestions.entry(id.to_string()).or_default();
        g.gerant = Some(gerant.to_string());
        g.gere_le = Some(instant);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D1301 : un gérant range des robots au Dépôt d'un Superviseur ; ceux que la Capitale envoie y restent tant qu'il
    /// gère ; 48 h sans geste, l'automatique les installe au Chantier.
    #[test]
    fn un_gerant_range_les_robots_puis_l_automatique_reprend() {
        let d = donnees();
        let mut res = ReseauEtat::neuf(&d.front.logistique, 0);
        let id = structures(d).into_iter().next().unwrap();
        let depart = res.robots_de(d, &id);
        assert!(depart >= 1);
        assert_eq!(
            res.gerer(
                d,
                &id,
                &GesteStructure::RetirerRobots { nombre: 0 },
                "admin",
                10
            ),
            Err(Refus::QuantiteInvalide)
        );
        assert_eq!(
            res.gerer(
                d,
                "superviseur:9999",
                &GesteStructure::PrendreEnCharge,
                "admin",
                10
            ),
            Err(Refus::DemandeInvalide)
        );
        res.gerer(
            d,
            &id,
            &GesteStructure::RetirerRobots { nombre: 1 },
            "admin",
            10,
        )
        .unwrap();
        assert_eq!(res.robots_de(d, &id), depart - 1);
        assert_eq!(res.gestion(&id).reserve_robots, 1);
        assert!(res.geree(d, &id, 20));
        // Géré : un robot de la Capitale reste au Dépôt (les autres structures sont pleines).
        let max = d.capitale.ateliers_capitale.constructeur.robots_max;
        for autre in structures(d).into_iter().filter(|s| *s != id) {
            res.robots.insert(autre, max);
        }
        let robot = d.capitale.ateliers_capitale.constructeur.robot.clone();
        res.ajouter(crate::registre::CAPITALE, &robot, 1.0);
        crate::trains_etat::installer_robots(d, &mut res, 20);
        let total = |res: &ReseauEtat| res.robots_de(d, &id) + res.gestion(&id).reserve_robots;
        assert_eq!(
            res.robots_de(d, &id),
            depart - 1,
            "rien d'installé à la main"
        );
        assert_eq!(res.gestion(&id).reserve_robots, 2);
        // Remis au Chantier à la main.
        res.gerer(
            d,
            &id,
            &GesteStructure::AffecterRobots { nombre: 1 },
            "admin",
            30,
        )
        .unwrap();
        assert_eq!(res.robots_de(d, &id), depart);
        assert_eq!(
            res.gerer(
                d,
                &id,
                &GesteStructure::AffecterRobots { nombre: 9 },
                "admin",
                30
            ),
            Err(Refus::QuantiteInvalide)
        );
        let avant = total(&res);
        // 48 h sans geste : l'automatique installe le Dépôt.
        let plus_tard = 30 + (d.front.gestion_abandon_h * 3600.0) as i64;
        assert!(!res.geree(d, &id, plus_tard));
        res.installer_reserves(d, plus_tard);
        assert_eq!(res.gestion(&id).reserve_robots, 0);
        assert_eq!(res.robots_de(d, &id), avant);
        assert!(res.gestion(&id).gerant.is_none());
    }

    /// D1301 : rendre à l'automatique installe aussitôt ce que garde le Dépôt.
    #[test]
    fn rendre_a_l_automatique_installe_le_depot() {
        let d = donnees();
        let mut res = ReseauEtat::neuf(&d.front.logistique, 0);
        let id = structures(d).into_iter().last().unwrap();
        let depart = res.robots_de(d, &id);
        res.gerer(
            d,
            &id,
            &GesteStructure::RetirerRobots { nombre: 1 },
            "gouvernement",
            5,
        )
        .unwrap();
        res.gerer(
            d,
            &id,
            &GesteStructure::RendreAutomatique,
            "gouvernement",
            6,
        )
        .unwrap();
        assert_eq!(res.robots_de(d, &id), depart);
        assert!(res.gestion(&id).vide());
    }
}
