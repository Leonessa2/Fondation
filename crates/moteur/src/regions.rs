//! Les régions d'une planète (D936, Jonathan, 11/12, Q-K144 : « les Superviseurs sont divisés en régions ; ils
//! contiennent un bâtiment Radar d'un certain niveau au départ, et les projets de la Capitale permettent de monter de 10
//! niveaux le bâtiment Radar de tous les Superviseurs de la région »). Une région par ville : la Capitale et chaque
//! Métropole ; un lieu de la carte (un Superviseur, un bastion, une base) est de la région de la ville la plus proche
//! (choix PROVISOIRE, Q-K147). Un chantier de la Capitale « par région » (`par_region` dans `chantiers.toml`) a un
//! avancement par région, rangé sous la clé `{chantier}@{région}`.

use crate::donnees::{Donnees, Point};
use crate::trajets;

/// La région de la Capitale ; les autres portent l'identifiant de leur Métropole.
pub const CAPITALE: &str = "capitale";

/// Les régions de la planète : la Capitale, puis les Métropoles dans l'ordre de leurs identifiants.
pub fn regions(d: &Donnees) -> Vec<String> {
    std::iter::once(CAPITALE.to_string())
        .chain(d.carte.villes.keys().cloned())
        .collect()
}

/// La ville qui donne son nom à la région.
pub fn lieu(d: &Donnees, region: &str) -> Option<Point> {
    if region == CAPITALE {
        Some(d.carte.capitale)
    } else {
        d.carte.villes.get(region).copied()
    }
}

/// La région d'un lieu de la carte : celle de la ville la plus proche (la première en cas d'égalité).
pub fn de_point(d: &Donnees, p: Point) -> String {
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
    d.carte.superviseurs.get(rang).map(|&p| de_point(d, p))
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
        assert_eq!(regions.len(), d.carte.villes.len() + 1);
        assert_eq!(de_point(d, d.carte.capitale), CAPITALE);
        for (id, &p) in &d.carte.villes {
            assert_eq!(&de_point(d, p), id);
        }
        for r in &regions {
            assert!(lieu(d, r).is_some());
            let n = (0..d.carte.superviseurs.len())
                .filter(|&k| du_superviseur(d, k).as_deref() == Some(r.as_str()))
                .count();
            assert!(n > 0, "{r}");
        }
        assert_eq!(
            decouper(&cle("radar", "hautbourg")),
            ("radar", Some("hautbourg"))
        );
        assert_eq!(decouper("radar"), ("radar", None));
    }
}
