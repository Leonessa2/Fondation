//! Les régions d'une planète (D936, Jonathan, 11/12, Q-K144 : « les Superviseurs sont divisés en régions ; ils
//! contiennent un bâtiment Radar d'un certain niveau au départ, et les projets de la Capitale permettent de monter de 10
//! niveaux le bâtiment Radar de tous les Superviseurs de la région »). D1138 (Jonathan, 16/12, Q-K125, Q-K147, Q-K148 :
//! « une région par Superviseur ») : la région `sup{rang}` est celle du Superviseur de ce rang ; un lieu de la carte (un
//! bastion, une base) est de la région du Superviseur le plus proche. Un chantier de la Capitale « par région »
//! (`par_region` dans `chantiers.toml`) a un avancement par région, rangé sous la clé `{chantier}@{région}`. Les
//! bâtiments des villes (Port des Métropoles, Remparts : `par_ville`) se montent ville par ville, sous la clé
//! `{chantier}@{ville}` (`capitale` ou l'identifiant de la Métropole).

use crate::donnees::{Donnees, Point};
use crate::trajets;

/// La Capitale, pour les bâtiments des villes ; les Métropoles portent leur identifiant.
pub const CAPITALE: &str = "capitale";

/// D1138 : l'identifiant de la région du Superviseur de ce rang.
pub fn id_region(rang: usize) -> String {
    format!("sup{rang}")
}

/// D1138 : le rang du Superviseur d'une région.
pub fn rang_region(region: &str) -> Option<usize> {
    region.strip_prefix("sup")?.parse().ok()
}

/// Les régions de la planète : une par Superviseur, dans l'ordre de leurs rangs (D1138).
pub fn regions(d: &Donnees) -> Vec<String> {
    (0..d.carte.superviseurs.len()).map(id_region).collect()
}

/// Les villes de la planète, pour les bâtiments des villes : la Capitale, puis les Métropoles dans l'ordre de leurs
/// identifiants.
pub fn villes(d: &Donnees) -> Vec<String> {
    std::iter::once(CAPITALE.to_string())
        .chain(d.carte.villes.keys().cloned())
        .collect()
}

/// Le Superviseur qui donne son nom à la région (ou la ville, pour un bâtiment des villes).
pub fn lieu(d: &Donnees, region: &str) -> Option<Point> {
    if let Some(rang) = rang_region(region) {
        return d.carte.superviseurs.get(rang).copied();
    }
    if region == CAPITALE {
        Some(d.carte.capitale)
    } else {
        d.carte.villes.get(region).copied()
    }
}

/// D1138 : la région d'un lieu de la carte : celle du Superviseur le plus proche (le premier en cas d'égalité).
pub fn de_point(d: &Donnees, p: Point) -> String {
    let mut meilleure: Option<(usize, f64)> = None;
    for (rang, &s) in d.carte.superviseurs.iter().enumerate() {
        let e = trajets::distance(p, s);
        if meilleure.is_none_or(|(_, m)| e < m) {
            meilleure = Some((rang, e));
        }
    }
    meilleure.map_or_else(|| CAPITALE.to_string(), |(rang, _)| id_region(rang))
}

/// La ville la plus proche d'un lieu (la Capitale ou une Métropole), pour les bâtiments des villes.
pub fn ville_de_point(d: &Donnees, p: Point) -> String {
    let mut meilleure = (CAPITALE.to_string(), trajets::distance(p, d.carte.capitale));
    for (id, &v) in &d.carte.villes {
        let e = trajets::distance(p, v);
        if e < meilleure.1 {
            meilleure = (id.clone(), e);
        }
    }
    meilleure.0
}

/// D937 : la Métropole la plus proche d'un lieu (sans la Capitale), pour le Port des cargos.
pub fn metropole_proche(d: &Donnees, p: Point) -> Option<String> {
    d.carte
        .villes
        .iter()
        .min_by(|a, b| trajets::distance(p, *a.1).total_cmp(&trajets::distance(p, *b.1)))
        .map(|(id, _)| id.clone())
}

/// La région du Superviseur de ce rang.
pub fn du_superviseur(d: &Donnees, rang: usize) -> Option<String> {
    (rang < d.carte.superviseurs.len()).then(|| id_region(rang))
}

/// La clé de l'avancement d'un chantier dans une région.
pub fn cle(chantier: &str, region: &str) -> String {
    format!("{chantier}@{region}")
}

/// Le chantier et la région d'une clé (`radar@port_selene` → `radar`, `port_selene`).
pub fn decouper(cle: &str) -> (&str, Option<&str>) {
    match cle.split_once('@') {
        Some((c, r)) => (c, Some(r)),
        None => (cle, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn chaque_superviseur_a_une_region_et_chaque_region_ses_superviseurs() {
        let d = donnees();
        let regions = regions(d);
        // D1138 : une région par Superviseur.
        assert_eq!(regions.len(), d.carte.superviseurs.len());
        for (rang, &p) in d.carte.superviseurs.iter().enumerate() {
            assert_eq!(de_point(d, p), id_region(rang));
            assert_eq!(du_superviseur(d, rang), Some(id_region(rang)));
            assert_eq!(rang_region(&id_region(rang)), Some(rang));
            assert_eq!(lieu(d, &id_region(rang)), Some(p));
        }
        assert!(du_superviseur(d, regions.len()).is_none());
        // Les bâtiments des villes gardent leur ville.
        assert_eq!(villes(d).len(), d.carte.villes.len() + 1);
        assert_eq!(ville_de_point(d, d.carte.capitale), CAPITALE);
        for (id, &p) in &d.carte.villes {
            assert_eq!(&ville_de_point(d, p), id);
        }
        assert_eq!(
            decouper(&cle("radar", "hautbourg")),
            ("radar", Some("hautbourg"))
        );
        assert_eq!(decouper("radar"), ("radar", None));
    }
}
