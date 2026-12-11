//! D902 : les bâtiments d'une couvée de l'Essaim (Jonathan, 11/12), sur le modèle de ceux d'une base :
//! - la **Couveuse**, comme l'Excavation : à la place des robots mineurs, des reines. Chaque reine est de l'Essaim de
//!   sa couvée (reine de Teide, d'Aliare…) et pond les larves de cet Essaim ; plus elle est âgée (sa génération, comme
//!   les robots Gen I à V), plus elle pond ;
//! - l'**Essaimoir**, comme le Spatioport : combien de hordes la couvée a en marche en même temps, et combien d'unités
//!   dans chacune ;
//! - la **Frontière**, comme le Périmètre : ses tourelles vivantes, les Aiguillons contre ce qui roule et les
//!   Sporuleurs contre ce qui vole, qui défendent la couvée quand une flotte l'attaque.
//!
//! Les bâtiments sont au niveau de la couvée (elle grandit d'elle-même, D654). Tous les chiffres sont PROVISOIRES
//! (Q-K133), le nom de l'Essaimoir aussi.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::armes::{Armure, Attaque, Contre};
use crate::donnees::Donnees;

/// Une tourelle vivante de la Frontière.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TourelleCouvee {
    /// Sa puissance, en points (comme une tourelle du Périmètre : × `puissance_par_point` au combat).
    pub puissance: f64,
    pub attaque: Attaque,
    pub contre: Vec<Contre>,
    /// Une tourelle vivante : pas l'armure fortifiée des bâtiments.
    pub armure: Armure,
    pub blindage: f64,
}

/// Les règles des bâtiments d'une couvée (bloc `[couvee]` de `donnees/front.toml`). PROVISOIRE (Q-K133).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCouvee {
    /// Couveuse : places de reines, `reines_base` au niveau 1, puis `reines_par_niveau` de plus à chaque niveau.
    pub reines_base: usize,
    pub reines_par_niveau: usize,
    /// Une reine prend une génération tous les `generation_s` (secondes réelles), jusqu'à la dernière de `larves_h`.
    #[ts(type = "number")]
    pub generation_s: i64,
    /// Les larves qu'une reine pond par heure réelle, à chaque génération (I, II…).
    pub larves_h: Vec<f64>,
    /// Essaimoir : hordes en marche en même temps, `hordes_base` puis une de plus tous les `hordes_tous_les` niveaux.
    pub hordes_base: usize,
    pub hordes_tous_les: usize,
    /// Essaimoir : unités dans une horde, `unites_base` au niveau 1, puis `unites_par_niveau` de plus à chaque niveau.
    pub unites_base: usize,
    pub unites_par_niveau: usize,
    /// Frontière : Aiguillons (contre le sol) et Sporuleurs (contre les airs), `…_base` au niveau 1 puis
    /// `…_par_niveau` de plus à chaque niveau.
    pub aiguillons_base: usize,
    pub aiguillons_par_niveau: usize,
    pub sporuleurs_base: usize,
    pub sporuleurs_par_niveau: usize,
    pub aiguillon: TourelleCouvee,
    pub sporuleur: TourelleCouvee,
}

/// Une reine de la Couveuse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Reine {
    /// Sa place dans la Couveuse (à partir de 0).
    pub place: usize,
    /// Quand elle est née (heure du jeu) : avec la couvée, ou quand sa place s'est ouverte.
    #[ts(type = "number")]
    pub nee_le: i64,
    /// Sa génération, à partir de 1.
    pub generation: usize,
    /// Les larves qu'elle pond par heure réelle.
    pub larves_h: f64,
}

fn regles(d: &Donnees) -> &ReglesCouvee {
    &d.front.couvee
}

fn au_niveau(base: usize, par_niveau: usize, niveau: usize) -> usize {
    base + par_niveau * niveau.max(1).saturating_sub(1)
}

/// Les places de reines de la Couveuse à ce niveau.
pub fn places_reines(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    au_niveau(r.reines_base, r.reines_par_niveau, niveau)
}

/// Les reines d'une couvée née à `nee_le`, à cet instant : une par place ouverte. La place `k` s'ouvre au niveau où
/// la Couveuse en a assez ; sa reine y naît, puis prend une génération tous les `generation_s`.
pub fn reines(d: &Donnees, nee_le: i64, instant: i64) -> Vec<Reine> {
    let r = regles(d);
    let palier = d.flottes.combat.palier_s.max(1);
    let niveau = crate::hordes::niveau(d, nee_le, instant);
    let derniere = r.larves_h.len().max(1);
    (0..places_reines(d, niveau))
        .map(|place| {
            // Le premier niveau où la place existe.
            let ouverte = if place < r.reines_base {
                1
            } else {
                1 + (place + 1 - r.reines_base).div_ceil(r.reines_par_niveau.max(1))
            };
            let nee = nee_le + palier * (ouverte as i64 - 1);
            let age = (instant - nee).max(0);
            let generation = (1 + (age / r.generation_s.max(1)) as usize).min(derniere);
            Reine {
                place,
                nee_le: nee,
                generation,
                larves_h: r.larves_h.get(generation - 1).copied().unwrap_or(0.0),
            }
        })
        .collect()
}

/// Les larves que pond toute la Couveuse par heure réelle.
pub fn larves_h(d: &Donnees, nee_le: i64, instant: i64) -> f64 {
    reines(d, nee_le, instant).iter().map(|r| r.larves_h).sum()
}

/// Essaimoir : les hordes que la couvée peut avoir en marche en même temps.
pub fn hordes_max(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    r.hordes_base + niveau.max(1).saturating_sub(1) / r.hordes_tous_les.max(1)
}

/// Essaimoir : les unités d'une horde à ce niveau.
pub fn capacite(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    au_niveau(r.unites_base, r.unites_par_niveau, niveau)
}

/// Frontière : ses Aiguillons et ses Sporuleurs à ce niveau.
pub fn aiguillons(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    au_niveau(r.aiguillons_base, r.aiguillons_par_niveau, niveau)
}

pub fn sporuleurs(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    au_niveau(r.sporuleurs_base, r.sporuleurs_par_niveau, niveau)
}

/// Le temps qu'il faut à la Couveuse, au rythme de ses reines à cet instant, pour pondre une horde complète de
/// l'Essaimoir (en secondes réelles).
pub fn remplissage_s(d: &Donnees, nee_le: i64, instant: i64) -> i64 {
    let niveau = crate::hordes::niveau(d, nee_le, instant);
    let rythme = larves_h(d, nee_le, instant).max(0.01);
    (capacite(d, niveau) as f64 / rythme * 3600.0).round() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D902 : une couvée jeune a une reine de génération I ; en grandissant, elle en a d'autres, et les plus
    /// anciennes ont pris des générations : elle pond de plus en plus vite.
    #[test]
    fn les_reines_vieillissent_et_pondent_plus() {
        let d = donnees();
        let palier = d.flottes.combat.palier_s;
        let jeunes = reines(d, 0, 0);
        assert_eq!(jeunes.len(), places_reines(d, 1));
        assert!(jeunes.iter().all(|r| r.generation == 1 && r.nee_le == 0));
        let vieilles = reines(d, 0, palier * 10);
        assert_eq!(
            vieilles.len(),
            places_reines(d, d.flottes.combat.niveaux.max(1))
        );
        assert!(vieilles.len() > jeunes.len());
        // La première est la plus âgée, donc de la plus haute génération ; les autres sont nées après.
        assert!(vieilles
            .windows(2)
            .all(|w| w[0].generation >= w[1].generation && w[0].nee_le <= w[1].nee_le));
        assert!(vieilles[0].generation > 1);
        assert!(larves_h(d, 0, palier * 10) > larves_h(d, 0, 0));
        // Une horde complète vient plus vite, et elle est plus grande.
        assert!(remplissage_s(d, 0, palier * 10) < remplissage_s(d, 0, 0));
        assert!(capacite(d, 5) > capacite(d, 1));
        assert!(hordes_max(d, 5) > hordes_max(d, 1));
        assert!(aiguillons(d, 5) > aiguillons(d, 1));
    }
}
