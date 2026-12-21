//! D1301 (Preda, 18/12 : « en tant que compte admin je dois pouvoir gérer les items dans les Superviseurs / bastions /
//! Métro / Capitale / couvées / infrastructures du gouvernement… comme si un joueur était en charge de ces bâtiments,
//! avec un fonctionnement automatique si personne ne s'en charge » ; la suite de D1198, les bastions) : les structures
//! d'État à Chantier (Superviseurs, Métropoles, Capitale, infrastructures) gérées comme par un joueur. Leur gérant (un
//! compte admin, ou le Gouvernement par ses ordres) range au Dépôt les robots ouvriers de leur Chantier ou les y
//! installe ; D1406 : ceux que la Capitale envoie s'installent quand même (son Dépôt ne garde que ce qu'il y range). Sans geste pendant `gestion_abandon_h`
//! (`front.toml`), l'automatique reprend et installe ce que garde le Dépôt.
//!
//! D1303 (Preda, 19/12, Q-K302 : « Contenus des villes ») : une Métropole et la Capitale ont aussi le contenu de leur
//! Enceinte (les tourelles de leur fiche de combat) et de leur Caserne (`escouades_villes`, `front.toml`) : leur gérant
//! les range au Dépôt ou les réinstalle, et un sabotage ne trouve que ce qui est en place.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::trains_etat::ReseauEtat;

/// D1301 : le Dépôt d'une structure à Chantier (les robots ouvriers qu'il garde sans les installer) et qui la gère.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GestionStructure {
    #[serde(default)]
    pub reserve_robots: u32,
    /// D1303 : les tourelles de l'Enceinte d'une ville rangées au Dépôt (les dernières de sa fiche).
    #[serde(default, skip_serializing_if = "est_zero")]
    #[ts(as = "Option<u32>", optional)]
    pub reserve_tourelles: u32,
    /// D1303 : les escouades de la Caserne d'une ville rangées au Dépôt.
    #[serde(default, skip_serializing_if = "est_zero")]
    #[ts(as = "Option<u32>", optional)]
    pub reserve_escouades: u32,
    /// D1304, D1305 : les escouades de la ville mortes au combat, pas encore remplacées par de nouvelles.
    #[serde(default, skip_serializing_if = "est_nul")]
    #[ts(as = "Option<f64>", optional)]
    pub escouades_perdues: f64,
    /// D1431 : les blessures de ses escouades au dernier combat (elles guérissent sur place).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub blesses: Option<crate::rations::Blessures>,
    /// D1460 : ses rations (comptées en rations simples).
    #[serde(default, skip_serializing_if = "est_nul")]
    #[ts(as = "Option<f64>", optional)]
    pub vivres: f64,
    /// Le pseudo du compte admin, ou « gouvernement ».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gerant: Option<String>,
    /// L'heure de son dernier geste.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub gere_le: Option<i64>,
}

fn est_zero(n: &u32) -> bool {
    *n == 0
}

fn est_nul(x: &f64) -> bool {
    *x <= 1e-9
}

impl GestionStructure {
    /// Rien au Dépôt et personne qui gère.
    pub fn vide(&self) -> bool {
        self.reserve_robots == 0
            && self.reserve_tourelles == 0
            && self.reserve_escouades == 0
            && self.escouades_perdues <= 1e-9
            && self.blesses.is_none()
            && self.vivres <= 1e-9
            && self.gerant.is_none()
    }

    /// D1305 : les escouades mortes pas encore remplacées (une morte est morte : seule une nouvelle, envoyée par la
    /// Capitale, prend sa place).
    pub fn perdues(&self) -> f64 {
        self.escouades_perdues.max(0.0)
    }

    /// Vrai si un gérant s'en occupe encore (un geste depuis moins de `gestion_abandon_h`).
    pub fn manuel(&self, d: &Donnees, instant: i64) -> bool {
        let abandon = (d.front.gestion_abandon_h * 3600.0) as i64;
        self.gerant.is_some() && self.gere_le.is_some_and(|t| instant - t < abandon)
    }
}

/// D1301 : un geste du gérant d'une structure à Chantier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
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
    /// D1303 : réinstalle à l'Enceinte d'une ville des tourelles du Dépôt.
    PoserTourelles {
        nombre: u32,
    },
    /// D1303 : range au Dépôt des tourelles de l'Enceinte d'une ville.
    RetirerTourelles {
        nombre: u32,
    },
    /// D1304 : fait venir au Dépôt d'une Métropole `quantite` d'un objet du stock de la Capitale (`vers_ville`), ou l'y
    /// renvoie. Les liquides vont dans sa Cuve.
    Transferer {
        objet: String,
        quantite: f64,
        vers_ville: bool,
    },
    /// D1303 : réinstalle à la Caserne d'une ville des escouades du Dépôt.
    AffecterEscouades {
        nombre: u32,
    },
    /// D1303 : range au Dépôt des escouades de la Caserne d'une ville.
    RetirerEscouades {
        nombre: u32,
    },
    PrendreEnCharge,
    RendreAutomatique,
}

/// D1303 : vrai si cette structure à Chantier est une ville (une Métropole ou la Capitale) : elle a une Enceinte et une
/// Caserne à gérer.
pub fn est_ville(id: &str) -> bool {
    id == crate::superviseurs::CAPITALE || id.starts_with("metropole:")
}

/// D1303 : les tourelles de l'Enceinte d'une ville (celles de sa fiche de combat ; rien pour une autre structure).
pub fn tourelles_ville(d: &Donnees, id: &str) -> u32 {
    if !est_ville(id) {
        return 0;
    }
    crate::structures::fiche(d, crate::superviseurs::sorte_de(id))
        .map_or(0, |f| f.tourelles.len() as u32)
}

/// D1303 : les escouades de la Caserne d'une ville (`escouades_villes` ; rien pour une autre structure).
pub fn escouades_ville(d: &Donnees, id: &str) -> u32 {
    if !est_ville(id) {
        return 0;
    }
    d.front
        .escouades_villes
        .get(crate::superviseurs::sorte_de(id))
        .copied()
        .unwrap_or(0)
}

/// D1305 : ce que tiennent le Dépôt (objets) et la Cuve (liquides) d'une Métropole, en kg : `depot_ville_kg` et
/// `cuve_ville_kg` (`front.toml`) au taux de son Dépôt d'État (`etat_depot`, 100 % + 25 % par niveau).
pub fn capacites_ville(
    d: &Donnees,
    niveaux: &crate::batiments_etat::Niveaux,
    id: &str,
) -> (f64, f64) {
    let taux = crate::superviseurs::rang_de(d, id)
        .map(|rang| crate::batiments_etat::region_structure(d, rang))
        .and_then(|region| {
            crate::batiments_etat::effet_dans(
                d,
                niveaux,
                crate::batiments_etat::DEPOT_ETAT,
                &region,
            )
        })
        .unwrap_or(100.0)
        / 100.0;
    (d.front.depot_ville_kg * taux, d.front.cuve_ville_kg * taux)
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

    /// D1303 : une ville au combat n'a que ce qui est en place : ses tourelles moins celles rangées au Dépôt, ses
    /// escouades moins celles rangées. Rien à faire pour une autre structure.
    /// D1304, D1305 : moins ses escouades mortes pas encore remplacées.
    pub fn equiper(&self, d: &Donnees, id: &str, cible: &mut crate::superviseurs::CibleInfra) {
        if !est_ville(id) {
            return;
        }
        let g = self.gestion(id);
        cible.tourelles_rangees = g.reserve_tourelles as usize;
        cible.escouades = escouades_ville(d, id)
            .saturating_sub(g.reserve_escouades)
            .saturating_sub(g.perdues().ceil() as u32) as usize;
        cible.blesses = g.blesses;
        cible.nourries = g.vivres > 0.0;
    }

    /// D1305 : ce que pèsent le stock d'une Métropole et ce qui est en route vers elle : (objets, liquides), en kg.
    pub fn charge_ville(&self, d: &Donnees, id: &str) -> (f64, f64) {
        let mut tout = self.en_route_vers(id);
        for (o, q) in self.stocks.get(id).into_iter().flatten() {
            *tout.entry(o.clone()).or_insert(0.0) += q;
        }
        let mut charge = (0.0, 0.0);
        for (o, q) in tout {
            let kg = q.max(0.0) * d.poids_kg(&o).max(0.0);
            if d.liquide(&o) {
                charge.1 += kg;
            } else {
                charge.0 += kg;
            }
        }
        charge
    }

    /// D1304 : des escouades de la ville sont mortes au combat : elles manquent à sa Caserne jusqu'à ce qu'elle les
    /// reforme. D1431 : les autres gardent leurs blessures.
    pub fn perdre_escouades(&mut self, id: &str, pertes: crate::rations::Pertes) {
        if !est_ville(id) || (pertes.mortes == 0 && pertes.blesses == self.gestion(id).blesses) {
            return;
        }
        let g = self.gestions.entry(id.to_string()).or_default();
        g.escouades_perdues = g.perdues() + pertes.mortes as f64;
        g.blesses = pertes.blesses;
    }

    /// D1305 : de nouvelles escouades arrivent à la ville `id` : chacune prend la place d'une morte, à la Caserne
    /// (D1406 : même si un gérant s'en occupe). Rend celles qui n'ont pas de place (elles restent au stock).
    pub fn recevoir_escouades_ville(
        &mut self,
        _d: &Donnees,
        id: &str,
        n: f64,
        _instant: i64,
    ) -> f64 {
        let g = self.gestions.entry(id.to_string()).or_default();
        let entrent = n.min(g.escouades_perdues.floor()).max(0.0).floor();
        g.escouades_perdues -= entrent;
        n - entrent
    }

    /// D1301 : vrai si un gérant s'occupe de cette structure (D1406 : ce que la Capitale envoie s'installe quand même).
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
            // D1303 : l'Enceinte et la Caserne reprennent ce que garde le Dépôt.
            g.reserve_tourelles = 0;
            g.reserve_escouades = 0;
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
        niveaux: &crate::batiments_etat::Niveaux,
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
            GesteStructure::PoserTourelles { nombre }
            | GesteStructure::RetirerTourelles { nombre }
            | GesteStructure::AffecterEscouades { nombre }
            | GesteStructure::RetirerEscouades { nombre } => {
                if !est_ville(id) {
                    return Err(Refus::DemandeInvalide);
                }
                let perdues = g.perdues().ceil() as u32;
                let (reserve, total) = match geste {
                    GesteStructure::PoserTourelles { .. }
                    | GesteStructure::RetirerTourelles { .. } => {
                        (&mut g.reserve_tourelles, tourelles_ville(d, id))
                    }
                    // D1304 : les mortes ne sont ni en place ni au Dépôt.
                    _ => (
                        &mut g.reserve_escouades,
                        escouades_ville(d, id).saturating_sub(perdues),
                    ),
                };
                let en_place = total.saturating_sub(*reserve);
                match geste {
                    GesteStructure::PoserTourelles { .. }
                    | GesteStructure::AffecterEscouades { .. } => {
                        *reserve -= assez(*reserve, *nombre)?;
                    }
                    _ => *reserve += assez(en_place, *nombre)?,
                }
            }
            GesteStructure::Transferer {
                objet,
                quantite,
                vers_ville,
            } => {
                if !id.starts_with("metropole:") || d.objet(objet).is_none() {
                    return Err(Refus::DemandeInvalide);
                }
                let capitale = crate::superviseurs::CAPITALE;
                let de = if *vers_ville { capitale } else { id };
                let dispo = self
                    .stocks
                    .get(de)
                    .and_then(|s| s.get(objet))
                    .copied()
                    .unwrap_or(0.0);
                if !quantite.is_finite() || *quantite <= 1e-9 || *quantite > dispo + 1e-9 {
                    return Err(Refus::QuantiteInvalide);
                }
                let q = quantite.min(dispo);
                let contenu = std::collections::BTreeMap::from([(objet.clone(), q)]);
                // D1305 : rien n'arrive aussitôt : un train et un convoi routier, dans la place du Dépôt ou de la Cuve.
                if *vers_ville {
                    let (depot, cuve) = capacites_ville(d, niveaux, id);
                    let (solides, liquides) = self.charge_ville(d, id);
                    let kg = q * d.poids_kg(objet).max(0.0);
                    if d.liquide(objet) {
                        if liquides + kg > cuve + 1e-6 {
                            return Err(Refus::CuvePleine);
                        }
                    } else if solides + kg > depot + 1e-6 {
                        return Err(Refus::DepotPlein);
                    }
                    self.envoyer_ville(d, id, contenu, instant);
                } else {
                    self.renvoyer_ville(d, id, contenu, instant);
                }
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

/// D1302 (Preda : « … couvée … comme si un joueur était en charge ; et l'Esprit zerg se servira de tout ce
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

    /// D1303 : le gérant d'une ville range des tourelles et des escouades au Dépôt ; un sabotage ne trouve que ce qui
    /// est en place ; un Superviseur n'en a pas ; rendue à l'automatique, tout se réinstalle.
    #[test]
    fn une_ville_range_ses_tourelles_et_ses_escouades() {
        let d = donnees();
        let mut res = ReseauEtat::default();
        let id = crate::superviseurs::CAPITALE;
        let tourelles = tourelles_ville(d, id);
        let escouades = escouades_ville(d, id);
        assert!(tourelles > 2 && escouades > 0, "{tourelles} {escouades}");
        res.gerer(
            d,
            &crate::batiments_etat::Niveaux::new(),
            id,
            &GesteStructure::RetirerTourelles { nombre: 2 },
            "Helia",
            10,
        )
        .unwrap();
        res.gerer(
            d,
            &crate::batiments_etat::Niveaux::new(),
            id,
            &GesteStructure::RetirerEscouades { nombre: escouades },
            "Helia",
            10,
        )
        .unwrap();
        assert_eq!(
            res.gerer(
                d,
                &crate::batiments_etat::Niveaux::new(),
                id,
                &GesteStructure::RetirerEscouades { nombre: 1 },
                "Helia",
                10
            ),
            Err(Refus::QuantiteInvalide)
        );
        assert_eq!(
            res.gerer(
                d,
                &crate::batiments_etat::Niveaux::new(),
                "superviseur:0",
                &GesteStructure::RetirerTourelles { nombre: 1 },
                "Helia",
                10
            ),
            Err(Refus::DemandeInvalide)
        );
        let rang = crate::superviseurs::rang_de(d, id).unwrap();
        let mut cible =
            crate::superviseurs::cible_infra(d, &crate::batiments_etat::Niveaux::new(), rang)
                .unwrap();
        res.equiper(d, id, &mut cible);
        assert_eq!((cible.tourelles_rangees, cible.escouades), (2, 0));
        res.gerer(
            d,
            &crate::batiments_etat::Niveaux::new(),
            id,
            &GesteStructure::PoserTourelles { nombre: 1 },
            "Helia",
            10,
        )
        .unwrap();
        assert_eq!(res.gestion(id).reserve_tourelles, 1);
        res.gerer(
            d,
            &crate::batiments_etat::Niveaux::new(),
            id,
            &GesteStructure::RendreAutomatique,
            "Helia",
            20,
        )
        .unwrap();
        let g = res.gestion(id);
        assert_eq!((g.reserve_tourelles, g.reserve_escouades), (0, 0));
        res.equiper(d, id, &mut cible);
        assert_eq!(
            (cible.tourelles_rangees, cible.escouades as u32),
            (0, escouades)
        );
        // D1305 : deux escouades meurent ; une morte est morte : seule une nouvelle prend sa place.
        let deux = crate::rations::Pertes {
            mortes: 2,
            blesses: None,
        };
        res.perdre_escouades(id, deux);
        res.equiper(d, id, &mut cible);
        assert_eq!(cible.escouades as u32, escouades - 2);
        res.equiper(d, id, &mut cible);
        assert_eq!(cible.escouades as u32, escouades - 2);
        assert_eq!(res.recevoir_escouades_ville(d, id, 3.0, 200), 1.0);
        res.equiper(d, id, &mut cible);
        assert_eq!(cible.escouades as u32, escouades);
        // D1304 : une Métropole fait venir un objet du stock de la Capitale, puis le renvoie.
        let m = structures(d)
            .into_iter()
            .find(|s| s.starts_with("metropole:"))
            .unwrap();
        res.stocks
            .entry(id.to_string())
            .or_default()
            .insert("plaque".into(), 10.0);
        let venir = |q: f64, vers_ville: bool| GesteStructure::Transferer {
            objet: "plaque".into(),
            quantite: q,
            vers_ville,
        };
        assert_eq!(
            res.gerer(
                d,
                &crate::batiments_etat::Niveaux::new(),
                &m,
                &venir(11.0, true),
                "Helia",
                30
            ),
            Err(Refus::QuantiteInvalide)
        );
        // D1305 : rien n'arrive aussitôt : un train jusqu'à la gare la plus proche, puis un convoi routier.
        res.gerer(
            d,
            &crate::batiments_etat::Niveaux::new(),
            &m,
            &venir(4.0, true),
            "Helia",
            30,
        )
        .unwrap();
        assert_eq!(res.stocks[id]["plaque"], 6.0);
        assert!(res.stocks.get(&m).and_then(|s| s.get("plaque")).is_none());
        assert_eq!(res.en_route_vers(&m)["plaque"], 4.0);
        // Le train l'a déposé à la gare : le convoi part, puis arrive.
        for e in res.envois.iter_mut() {
            e.lieu = e.vers.clone();
        }
        let mut bilan = crate::trains_etat::Bilan::default();
        crate::trains_etat::convoyer_villes(d, &d.front.logistique, &mut res, 40, &mut bilan);
        let arrivee = res.envois[0].livre_le.unwrap();
        assert!(arrivee > 40);
        crate::trains_etat::convoyer_villes(d, &d.front.logistique, &mut res, arrivee, &mut bilan);
        assert_eq!(res.stocks[&m]["plaque"], 4.0);
        assert!(res.envois.is_empty());
        // Le renvoi : un convoi jusqu'à la gare, où il attend le train de la Capitale.
        res.gerer(
            d,
            &crate::batiments_etat::Niveaux::new(),
            &m,
            &venir(1.0, false),
            "Helia",
            50,
        )
        .unwrap();
        assert_eq!(res.stocks[&m]["plaque"], 3.0);
        let a_la_gare = res.envois[0].livre_le.unwrap();
        crate::trains_etat::convoyer_villes(
            d,
            &d.front.logistique,
            &mut res,
            a_la_gare,
            &mut bilan,
        );
        assert!(res.envois[0].lieu.starts_with("gare:"));
        assert_eq!(res.envois[0].vers, crate::superviseurs::CAPITALE);
        // D1305 : la place du Dépôt.
        res.stocks
            .entry(id.to_string())
            .or_default()
            .insert("plaque".into(), 1e12);
        assert_eq!(
            res.gerer(
                d,
                &crate::batiments_etat::Niveaux::new(),
                &m,
                &venir(1e11, true),
                "Helia",
                60
            ),
            Err(Refus::DepotPlein)
        );
        assert_eq!(
            res.gerer(
                d,
                &crate::batiments_etat::Niveaux::new(),
                id,
                &venir(1.0, true),
                "Helia",
                30
            ),
            Err(Refus::DemandeInvalide)
        );
    }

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
                &crate::batiments_etat::Niveaux::new(),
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
                &crate::batiments_etat::Niveaux::new(),
                "superviseur:9999",
                &GesteStructure::PrendreEnCharge,
                "admin",
                10
            ),
            Err(Refus::DemandeInvalide)
        );
        res.gerer(
            d,
            &crate::batiments_etat::Niveaux::new(),
            &id,
            &GesteStructure::RetirerRobots { nombre: 1 },
            "admin",
            10,
        )
        .unwrap();
        assert_eq!(res.robots_de(d, &id), depart - 1);
        assert_eq!(res.gestion(&id).reserve_robots, 1);
        assert!(res.geree(d, &id, 20));
        // D1406 : même géré, un robot de la Capitale s'installe au Chantier (les autres structures sont pleines).
        let max = d.capitale.ateliers_capitale.constructeur.robots_max;
        for autre in structures(d).into_iter().filter(|s| *s != id) {
            res.robots.insert(autre, max);
        }
        let robot = d.capitale.ateliers_capitale.constructeur.robot.clone();
        res.ajouter(crate::registre::CAPITALE, &robot, 1.0);
        crate::trains_etat::installer_robots(d, &mut res, 20);
        let total = |res: &ReseauEtat| res.robots_de(d, &id) + res.gestion(&id).reserve_robots;
        assert_eq!(res.robots_de(d, &id), depart, "installé quand même");
        assert_eq!(res.gestion(&id).reserve_robots, 1);
        // Remis au Chantier à la main.
        res.gerer(
            d,
            &crate::batiments_etat::Niveaux::new(),
            &id,
            &GesteStructure::AffecterRobots { nombre: 1 },
            "admin",
            30,
        )
        .unwrap();
        assert_eq!(res.robots_de(d, &id), depart + 1);
        assert_eq!(
            res.gerer(
                d,
                &crate::batiments_etat::Niveaux::new(),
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
            &crate::batiments_etat::Niveaux::new(),
            &id,
            &GesteStructure::RetirerRobots { nombre: 1 },
            "gouvernement",
            5,
        )
        .unwrap();
        res.gerer(
            d,
            &crate::batiments_etat::Niveaux::new(),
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
