//! Le bouclier dôme du Périmètre (D627, D974). Preda, 14/12 : « les stats du dôme dépendent des générateurs de
//! bouclier qu'on met dans sa ligne » : chaque générateur posé donne des PV au bouclier, une vitesse de recharge et une
//! consommation. Allumé, le bouclier prend les dégâts d'une vague ou d'un raid avant la base, tant qu'il a des PV ; il
//! se recharge, plus vite éteint (D1475). Ses PV se comptent en points de dégâts de la base (1 PV = 1 % de dégâts évité).

use crate::donnees::{Donnees, GenerateurBouclier, RadarPerimetre};
use crate::etat::EtatBase;

/// La fiche d'un générateur de bouclier, s'il en est un.
pub fn generateur<'a>(d: &'a Donnees, objet: &str) -> Option<&'a GenerateurBouclier> {
    d.production
        .perimetre
        .generateurs
        .iter()
        .find(|g| g.id == objet)
}

/// Les PV du bouclier plein : la somme de ses générateurs.
pub fn pv_max(d: &Donnees, etat: &EtatBase) -> f64 {
    etat.dome
        .iter()
        .filter_map(|g| generateur(d, g))
        .map(|g| g.pv)
        .sum()
}

/// Ce qu'il regagne par heure, allumé.
pub fn recharge_pv_h(d: &Donnees, etat: &EtatBase) -> f64 {
    etat.dome
        .iter()
        .filter_map(|g| generateur(d, g))
        .map(|g| g.recharge_pv_h)
        .sum()
}

/// Ce qu'il consomme, allumé (MW).
pub fn mw(d: &Donnees, etat: &EtatBase) -> f64 {
    if !etat.bouclier {
        return 0.0;
    }
    etat.dome
        .iter()
        .filter_map(|g| generateur(d, g))
        .map(|g| g.mw)
        .sum()
}

/// Ce que le bouclier allumé arrête de `degats_pct` (points de dégâts de la base) : ses PV du moment, au plus.
pub fn absorbe(etat: &EtatBase, degats_pct: f64) -> f64 {
    if etat.bouclier {
        degats_pct.min(etat.bouclier_pv.max(0.0)).max(0.0)
    } else {
        0.0
    }
}

/// D1454 : ce que le bouclier ajoute devant la santé de la base pendant le combat (1 PV = 1 point d'état) : il est touché
/// le premier, et la base ne tombe pas tant qu'il tient.
pub fn devant(etat: &EtatBase) -> f64 {
    absorbe(etat, f64::MAX) / 100.0
}

/// D1454 : le combat fini, la santé de la base (la dernière unité) se note sans son bouclier (le replay le montre à part).
pub fn sans_bouclier(sante: &mut [Vec<f64>], devant: f64) {
    for s in sante {
        if let Some(base) = s.last_mut() {
            *base = (*base - devant).max(0.0);
        }
    }
}

/// D1445 : le bouclier au début d'un combat, s'il est allumé et chargé : ses PV du moment et ses PV pleins.
pub fn au_combat(d: &Donnees, etat: &EtatBase) -> Option<(f64, f64)> {
    let max = pv_max(d, etat);
    (etat.bouclier && etat.bouclier_pv > 0.0 && max > 0.0).then(|| (etat.bouclier_pv.min(max), max))
}

/// Le bouclier se recharge pendant `heures`, jusqu'à ses PV pleins ; D1475 : `recharge_eteint` fois plus vite éteint.
pub fn recharger(d: &Donnees, etat: &mut EtatBase, heures: f64) {
    let max = pv_max(d, etat);
    if etat.connecte(crate::types::IdBatiment::Perimetre)
        && !etat.corrompu(crate::types::IdBatiment::Perimetre)
    {
        let vitesse = if etat.bouclier {
            1.0
        } else {
            d.production.perimetre.recharge_eteint
        };
        etat.bouclier_pv = (etat.bouclier_pv + recharge_pv_h(d, etat) * vitesse * heures).min(max);
    }
    etat.bouclier_pv = etat.bouclier_pv.clamp(0.0, max);
}

/// D1189 : la fiche d'un radar du Périmètre, s'il en est un.
pub fn fiche_radar<'a>(d: &'a Donnees, objet: &str) -> Option<&'a RadarPerimetre> {
    d.production.perimetre.radars.iter().find(|r| r.id == objet)
}

/// D1189 (Q-K268) : le radar posé dans le Périmètre, s'il marche (Périmètre relié, pas pris par l'Essaim).
pub fn radar<'a>(d: &'a Donnees, etat: &EtatBase) -> Option<&'a RadarPerimetre> {
    if !etat.connecte(crate::types::IdBatiment::Perimetre) {
        return None;
    }
    etat.radar_perimetre
        .as_deref()
        .and_then(|r| fiche_radar(d, r))
}

/// Le rayon (u) où la colonie repère sûrement les pillards avec le radar de son Périmètre : sa vue, multipliée par lui (D1794),
/// et encore pour un Support (D1839) ; 0 sans radar qui marche.
pub fn rayon_radar(d: &Donnees, etat: &EtatBase) -> f64 {
    let vue = d.production.perimetre.vue_u;
    radar(d, etat).map_or(0.0, |r| vue * r.vue_x * crate::veille::portee_x(d, etat))
}

/// D1300 (Preda, 18/12 : « il faut une portée de vue, les vaisseaux ennemis qui traversent le cercle ont une chance
/// d'être vus et donc détectés ») : le rayon (u) où la colonie voit passer les pillards, et la chance (%) qu'elle voie
/// celui qui y passe : avec un radar du Périmètre qui marche, sûrement ; sinon, à l'œil nu.
pub fn vue(d: &Donnees, etat: &EtatBase) -> (f64, f64) {
    let p = &d.production.perimetre;
    let radar = rayon_radar(d, etat);
    if radar > 0.0 {
        (radar, 100.0)
    } else {
        (p.vue_u, p.vue_chance_pct)
    }
}

/// Les places de générateurs du Dôme (D1120 : une de plus tous les 10 niveaux du Périmètre).
pub fn places(d: &Donnees, etat: &EtatBase) -> usize {
    d.production
        .perimetre
        .places_dome(etat.niveau(crate::types::IdBatiment::Perimetre))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D1475 : éteint, le bouclier se recharge plus vite qu'allumé, jamais au-delà de ses PV.
    #[test]
    fn eteint_le_bouclier_se_recharge_plus_vite() {
        let d = crate::donnees::donnees();
        let mut etat = EtatBase::neuve(0);
        etat.dome = vec!["gen_bouclier_1".into()];
        let regagne = |allume: bool| {
            let mut e = etat.clone();
            e.bouclier = allume;
            recharger(d, &mut e, 1.0);
            e.bouclier_pv
        };
        assert!(
            (regagne(false) - regagne(true) * d.production.perimetre.recharge_eteint).abs() < 1e-9
        );
        assert!(regagne(false) > regagne(true) && regagne(true) > 0.0);
        recharger(d, &mut etat, 1000.0);
        assert_eq!(etat.bouclier_pv, pv_max(d, &etat));
    }
}
