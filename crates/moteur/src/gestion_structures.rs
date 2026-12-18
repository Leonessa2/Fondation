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

/// D1302 (Jonathan : « … couvée … comme si un joueur était en charge ; et l'Esprit zerg se servira de tout ce
/// système ») : une couvée gérée par un compte admin ou l'Esprit. Prise en charge, elle peut retenir ses hordes (la
/// horde prête attend), viser une cible choisie (`bastion:3`, `superviseur:2`, `infra:<id>`, `base:<nom de base>`) et
/// imposer la voie (sol ou air). Sans geste pendant `gestion_abandon_h`, l'automatique reprend.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GestionCouvee {
    /// Ses hordes prêtes attendent au lieu de partir.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub retenue: bool,
    /// La cible de ses prochaines hordes (aucune : celle que choisit l'automatique).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cible: Option<String>,
    /// La voie de ses prochaines hordes : par les airs (vrai) ou au sol (faux) ; aucune : l'automatique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub aerienne: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gerant: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub gere_le: Option<i64>,
}

impl GestionCouvee {
    pub fn vide(&self) -> bool {
        *self == GestionCouvee::default()
    }

    /// Vrai si un gérant s'en occupe encore (un geste depuis moins de `gestion_abandon_h`) : ses choix comptent.
    pub fn manuel(&self, d: &Donnees, instant: i64) -> bool {
        let abandon = (d.front.gestion_abandon_h * 3600.0) as i64;
        self.gerant.is_some() && self.gere_le.is_some_and(|t| instant - t < abandon)
    }

    /// D1302 : un geste du gérant `gerant`. Chaque geste la prend en charge ; « rendre à l'automatique » efface ses
    /// choix. Une cible doit être un bastion, un Superviseur ou une infrastructure de la planète, ou une base nommée
    /// (le serveur la cherche au lancement : introuvable, l'automatique choisit).
    pub fn gerer(
        &mut self,
        d: &Donnees,
        geste: &GesteCouvee,
        gerant: &str,
        instant: i64,
    ) -> Result<(), Refus> {
        match geste {
            GesteCouvee::Retenir => self.retenue = true,
            GesteCouvee::Relacher => self.retenue = false,
            GesteCouvee::Viser { cible } => {
                if !cible_valide(d, cible) {
                    return Err(Refus::DemandeInvalide);
                }
                self.cible = Some(cible.clone());
            }
            GesteCouvee::ViserAuto => self.cible = None,
            GesteCouvee::Voie { aerienne } => self.aerienne = *aerienne,
            GesteCouvee::PrendreEnCharge => {}
            GesteCouvee::RendreAutomatique => {
                *self = GestionCouvee::default();
                return Ok(());
            }
        }
        self.gerant = Some(gerant.to_string());
        self.gere_le = Some(instant);
        Ok(())
    }
}

impl GestionCouvee {
    /// D1302 : pour les rapports de l'Esprit : qui la gère et ses choix (une base visée n'y est jamais nommée).
    pub fn resume(&self) -> String {
        let mut choix = vec![format!(
            "gérée par {}",
            self.gerant.as_deref().unwrap_or("?")
        )];
        if self.retenue {
            choix.push("hordes retenues".into());
        }
        match self.cible.as_deref() {
            Some(c) if c.starts_with("base:") => choix.push("vise une colonie".into()),
            Some(c) => choix.push(format!("vise {c}")),
            None => {}
        }
        match self.aerienne {
            Some(true) => choix.push("par les airs".into()),
            Some(false) => choix.push("au sol".into()),
            None => {}
        }
        choix.join(" · ")
    }
}

/// D1302 : la longueur la plus grande d'un nom de base visé.
pub const NOM_BASE_MAX: usize = 60;

/// D1302 : vrai si `cible` peut être visée par une couvée : `bastion:<rang>`, `superviseur:<rang>`, `infra:<id>`
/// (une infrastructure attaquable) ou `base:<nom>`.
pub fn cible_valide(d: &Donnees, cible: &str) -> bool {
    let rang = |s: &str| s.parse::<usize>().ok();
    match cible.split_once(':') {
        Some(("bastion", k)) => rang(k).is_some_and(|k| k < d.carte.bastions.len()),
        Some(("superviseur", k)) => rang(k).is_some_and(|k| k < d.carte.superviseurs.len()),
        Some(("infra", id)) => crate::infrastructures::attaquables(d).any(|m| m.id == id),
        Some(("base", nom)) => {
            let n = nom.trim().chars().count();
            n > 0 && n <= NOM_BASE_MAX && !nom.chars().any(char::is_control)
        }
        _ => false,
    }
}

/// D1302 : le point d'une cible de couvée qui n'est pas une base (`bastion:`, `superviseur:`, `infra:`).
pub fn point_cible(d: &Donnees, cible: &str) -> Option<crate::donnees::Point> {
    let rang = |s: &str| s.parse::<usize>().ok();
    match cible.split_once(':')? {
        ("bastion", k) => d.carte.bastions.get(rang(k)?).map(|b| b.point),
        ("superviseur", k) => d.carte.superviseurs.get(rang(k)?).copied(),
        ("infra", id) => crate::infrastructures::attaquables(d)
            .find(|m| m.id == id)
            .and_then(|m| crate::infrastructures::point_mine(d, m)),
        _ => None,
    }
}

/// D1302 : la voie d'une horde : celle qu'impose le gérant si la couvée a des unités pour elle, sinon l'automatique
/// (`hordes::aerienne_pct`).
pub fn voie(
    d: &Donnees,
    ruche: usize,
    instant: i64,
    niveau: usize,
    part_pct: f64,
    voulue: Option<bool>,
) -> bool {
    match voulue {
        Some(a) if !crate::hordes::unites(d, niveau, a).is_empty() => a,
        _ => crate::hordes::aerienne_pct(d, ruche, instant, niveau, part_pct),
    }
}

/// D1302 : un geste du gérant d'une couvée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "geste", rename_all = "snake_case")]
pub enum GesteCouvee {
    /// Ses hordes prêtes attendent.
    Retenir,
    /// Ses hordes repartent dès qu'elles sont prêtes.
    Relacher,
    /// Ses prochaines hordes vont là.
    Viser {
        cible: String,
    },
    /// L'automatique choisit de nouveau la cible.
    ViserAuto,
    /// La voie de ses prochaines hordes (aucune : l'automatique).
    Voie {
        #[serde(default)]
        #[ts(optional)]
        aerienne: Option<bool>,
    },
    PrendreEnCharge,
    RendreAutomatique,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D1302 : un gérant retient la couvée, vise un bastion, impose les airs ; une cible inconnue est refusée ; 48 h
    /// sans geste, ses choix ne comptent plus ; rendue à l'automatique, ils s'effacent.
    #[test]
    fn un_gerant_retient_et_vise_puis_l_automatique_reprend() {
        let d = donnees();
        let mut g = GestionCouvee::default();
        assert!(!g.manuel(d, 0));
        g.gerer(d, &GesteCouvee::Retenir, "esprit", 100).unwrap();
        assert!(g.retenue && g.manuel(d, 200));
        g.gerer(
            d,
            &GesteCouvee::Viser {
                cible: "bastion:0".into(),
            },
            "esprit",
            100,
        )
        .unwrap();
        assert_eq!(g.cible.as_deref(), Some("bastion:0"));
        for mauvaise in [
            "bastion:99999",
            "superviseur:x",
            "lune:1",
            "base:",
            "infra:nulle",
        ] {
            assert_eq!(
                g.gerer(
                    d,
                    &GesteCouvee::Viser {
                        cible: mauvaise.into()
                    },
                    "esprit",
                    100
                ),
                Err(Refus::DemandeInvalide),
                "{mauvaise}"
            );
        }
        assert!(cible_valide(d, "superviseur:0"));
        assert_eq!(
            point_cible(d, "superviseur:0"),
            Some(d.carte.superviseurs[0])
        );
        assert_eq!(point_cible(d, "bastion:0"), Some(d.carte.bastions[0].point));
        assert_eq!(point_cible(d, "base:Varek"), None);
        assert!(cible_valide(d, "base:Avant-poste de Varek"));
        g.gerer(
            d,
            &GesteCouvee::Voie {
                aerienne: Some(true),
            },
            "esprit",
            100,
        )
        .unwrap();
        assert_eq!(g.aerienne, Some(true));
        g.cible = Some("base:Varek".into());
        assert_eq!(
            g.resume(),
            "gérée par esprit · hordes retenues · vise une colonie · par les airs"
        );
        let plus_tard = 100 + (d.front.gestion_abandon_h * 3600.0) as i64;
        assert!(!g.manuel(d, plus_tard));
        g.gerer(d, &GesteCouvee::RendreAutomatique, "esprit", 200)
            .unwrap();
        assert!(g.vide());
    }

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
