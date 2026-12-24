//! D1804 (Preda, 23/12 : le Raider « dispose d'un bâtiment lance-missiles pour affaiblir le bouclier des colonies ou les
//! flottes en support ») : ce que fait une salve de missiles longue distance à son arrivée (son vol : `tirs.rs`, D1844). Les
//! missiles entament le bouclier dôme allumé, ou les flottes venues en renfort, jamais la colonie elle-même : pour la piller,
//! il faut y aller. D1817 : le système contre-mesure du Périmètre visé tire sur chaque missile qui arrive, tant qu'il est armé
//! et chargé. D1821 : la salve peut viser aussi une structure de l'État ennemi, avec ou sans contre-mesures
//! (`contremesures_etat.rs`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::combat::{Hasard, Profil};
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::flottes::Flotte;
use crate::types::IdBatiment;

/// Ce que vise la salve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CibleFrappe {
    Bouclier,
    Renforts,
}

/// Ce qu'a fait la salve.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IssueFrappe {
    pub tires: usize,
    /// D1816 : la génération des missiles tirés (0 : une salve d'avant).
    #[serde(default)]
    pub generation: u8,
    /// D1817 : les contre-mesures parties à leur rencontre, et les missiles qu'elles ont arrêtés.
    #[serde(default)]
    pub contremesures: usize,
    pub interceptes: usize,
    /// Les PV ôtés au bouclier.
    pub bouclier_pv: f64,
    /// Les points de dégâts faits aux véhicules en renfort, tous ensemble.
    pub renforts_pct: f64,
    /// D1821 : les points d'état ôtés à une structure de l'État, et l'état où la salve la laisse.
    #[serde(default)]
    pub structure_pct: f64,
    #[serde(default)]
    pub etat_pct: f64,
    /// D1720, pour le replay de la salve : la planète visée, le bouclier avant elle (ses PV, et ses PV pleins) et le nombre de
    /// véhicules en renfort. Rien : une salve d'avant.
    #[serde(default)]
    pub planete: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bouclier: Option<(f64, f64)>,
    #[serde(default)]
    pub vehicules: usize,
}

/// Un véhicule en renfort n'est jamais mis hors de combat par des missiles tirés de loin : il garde ces points d'état.
const RESTE_PCT: f64 = 5.0;

/// Les missiles d'une salve, à son niveau.
pub fn missiles_par_salve(d: &Donnees, etat: &EtatBase) -> usize {
    let r = &d.metiers.raider.frappe;
    r.salve + etat.niveau(IdBatiment::LanceMissiles) as usize / r.salve_tous_les.max(1)
}

/// Une flotte de ce colon en escale sur cette planète : ses yeux là-bas.
pub fn observe(d: &Donnees, etat: &EtatBase, planete: &str, instant: i64) -> bool {
    etat.flottes.iter().any(|f| {
        !f.vaisseaux.is_empty()
            && f.escale(instant)
                .and_then(|v| d.planete_de_ville(v))
                .is_some_and(|p| p.id == planete)
    })
}

/// D1821 : `n` missiles de génération `g` arrivent sur une structure de l'État de la planète de `ici`, à `etat_pct` % : `fiche`
/// dit ce qu'un missile lui ôte et jusqu'où, `magasin` ses contre-mesures, qui partent une par missile.
pub fn sur_structure(
    ici: &Donnees,
    fiche: &crate::contremesures_etat::CibleMissile,
    magasin: &mut BTreeMap<String, f64>,
    etat_pct: f64,
    (g, n): (u8, usize),
    instant: i64,
) -> IssueFrappe {
    let par_missile = fiche.pct.get(usize::from(g) - 1).copied().unwrap_or(0.0);
    let mut hasard = Hasard::nouveau(instant, 0xf1a9, n);
    let mut issue = IssueFrappe {
        tires: n,
        generation: g,
        etat_pct,
        planete: ici.planete.clone(),
        ..Default::default()
    };
    for _ in 0..n {
        // Au plancher, les missiles suivants n'ôtent plus rien.
        if issue.etat_pct <= fiche.plancher_pct + 1e-9 {
            break;
        }
        if let Some(gc) = crate::contremesures::sortir(&ici.flottes.combat.missiles, magasin) {
            issue.contremesures += 1;
            if hasard.suivant() < crate::contremesures::chance(ici, gc, g) {
                issue.interceptes += 1;
                continue;
            }
        }
        issue.etat_pct = (issue.etat_pct - par_missile).max(fiche.plancher_pct);
    }
    issue.structure_pct = (etat_pct - issue.etat_pct).max(0.0);
    issue
}

/// `n` missiles de génération `g` arrivent sur la colonie `cible` (de la planète de `ici`). `renforts` : les flottes d'autres
/// colons qui la couvrent, sur place. Le bouclier tombé, ou les renforts partis, les missiles suivants se perdent. D1847 (la
/// règle de Preda, D1728) : tant que le bouclier tient, il prend les missiles qui visaient les renforts au sol ; ce qui vole
/// reste atteignable.
pub fn sur_colonie(
    ici: &Donnees,
    cible: &mut EtatBase,
    renforts: &mut [&mut Flotte],
    sur: CibleFrappe,
    (g, n): (u8, usize),
    instant: i64,
) -> IssueFrappe {
    let mut hasard = Hasard::nouveau(instant, 0xf1a9, n);
    let mut issue = IssueFrappe {
        tires: n,
        generation: g,
        planete: ici.planete.clone(),
        bouclier: crate::dome::au_combat(ici, cible),
        vehicules: renforts.iter().map(|f| f.vaisseaux.len()).sum(),
        ..Default::default()
    };
    let allume = crate::dome::devant(cible) > 0.0;
    for _ in 0..n {
        let tient = allume && cible.bouclier_pv > 1e-9;
        // Un véhicule (sa flotte, son rang), ou le bouclier (`None`).
        let vise = match sur {
            CibleFrappe::Bouclier => tient.then_some(None),
            CibleFrappe::Renforts if tient => match plus_solide(ici, renforts, true) {
                Some(v) => Some(Some(v)),
                None => plus_solide(ici, renforts, false).map(|_| None),
            },
            CibleFrappe::Renforts => plus_solide(ici, renforts, false).map(Some),
        };
        let Some(vise) = vise else { break };
        // D1817 : le système contre-mesure de la colonie part à sa rencontre, qu'il vise le bouclier ou les renforts.
        if let Some(gc) = crate::contremesures::riposter(ici, cible) {
            issue.contremesures += 1;
            if hasard.suivant() < crate::contremesures::chance(ici, gc, g) {
                issue.interceptes += 1;
                continue;
            }
        }
        match vise {
            None => {
                let ote = (puissance(ici, g) * ici.metiers.raider.frappe.bouclier_par_puissance)
                    .min(cible.bouclier_pv);
                cible.bouclier_pv -= ote;
                issue.bouclier_pv += ote;
            }
            Some((f, i)) => {
                issue.renforts_pct += toucher(ici, &mut renforts[f].vaisseaux[i], g, 1.0);
            }
        }
    }
    issue
}

/// Les points de dégâts d'un missile de cette génération.
pub(crate) fn puissance(d: &Donnees, g: u8) -> f64 {
    d.flottes
        .combat
        .missiles
        .puissance
        .get(usize::from(g).saturating_sub(1))
        .copied()
        .unwrap_or(0.0)
}

/// Un missile touche ce véhicule de plein fouet (`part` : 1) ou en partie, sans jamais le mettre hors de combat. Rend les
/// points d'état ôtés.
pub(crate) fn toucher(d: &Donnees, v: &mut crate::flottes::Vaisseau, g: u8, part: f64) -> f64 {
    let r = &d.flottes.combat;
    let p = profil(d, v);
    let degats = puissance(d, g)
        * part
        * r.part(r.missiles.attaque, p.armure)
        * (1.0 - p.blindage)
        * r.facteur_degats
        * r.puissance_par_point
        / p.pv.max(1e-9)
        * 100.0;
    let avant = v.degats_pct;
    v.degats_pct = (avant + degats).min(100.0 - RESTE_PCT).max(avant);
    v.degats_pct - avant
}

fn profil(d: &Donnees, v: &crate::flottes::Vaisseau) -> Profil {
    crate::combat::profil_vehicule(d, v, &mut Default::default())
}

/// Le véhicule le plus solide encore debout (comme au combat, D982) ; `en_vol` : parmi ceux qui volent seulement.
pub(crate) fn plus_solide(
    d: &Donnees,
    renforts: &[&mut Flotte],
    en_vol: bool,
) -> Option<(usize, usize)> {
    renforts
        .iter()
        .enumerate()
        .flat_map(|(f, flotte)| {
            flotte
                .vaisseaux
                .iter()
                .enumerate()
                .map(move |(i, v)| (f, i, v))
        })
        .filter(|(_, _, v)| v.degats_pct < 100.0 - RESTE_PCT - 1e-9)
        .map(|(f, i, v)| (f, i, v, profil(d, v)))
        .filter(|(_, _, _, p)| !en_vol || p.vole)
        .map(|(f, i, v, p)| (f, i, (1.0 - v.degats_pct / 100.0) * p.pv))
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(f, i, _)| (f, i))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};
    use crate::etat::TUTO_FINI;
    use crate::flottes::Vaisseau;

    const SALVE: usize = 4;

    fn colonie(pv: f64) -> EtatBase {
        let mut cible = EtatBase::neuve(0);
        cible.planete = "aliare".into();
        cible.tutoriel = TUTO_FINI;
        cible.bouclier = pv > 0.0;
        cible.bouclier_pv = pv;
        cible
    }

    /// D1804 : la salve entame le bouclier, jamais la colonie ; bouclier tombé, le reste se perd.
    #[test]
    fn une_salve_entame_le_bouclier() {
        let ici = donnees_de("aliare");
        let mut cible = colonie(60.0);
        let tir = |cible: &mut EtatBase| {
            sur_colonie(ici, cible, &mut [], CibleFrappe::Bouclier, (1, SALVE), 100)
        };
        let issue = tir(&mut cible);
        assert_eq!((issue.tires, issue.interceptes), (SALVE, 0));
        assert!((cible.bouclier_pv - (60.0 - 12.0 * SALVE as f64)).abs() < 1e-9);
        assert_eq!(cible.degats_pct, 0.0);
        cible.bouclier_pv = 5.0;
        assert_eq!(tir(&mut cible).bouclier_pv, 5.0);
        assert_eq!((cible.bouclier_pv, tir(&mut cible).bouclier_pv), (0.0, 0.0));
        // Une Gen II entame davantage.
        let mut c = colonie(500.0);
        let deux = sur_colonie(ici, &mut c, &mut [], CibleFrappe::Bouclier, (2, SALVE), 100);
        assert!(deux.bouclier_pv > issue.bouclier_pv);
    }

    /// Les renforts sont blessés, jamais mis hors de combat.
    #[test]
    fn les_renforts_encaissent() {
        let ici = donnees_de("aliare");
        let mut renfort = Flotte::vide([0.0, 0.0]);
        renfort.vaisseaux.push(Vaisseau::d_usine(ici, "buggy"));
        let sur = CibleFrappe::Renforts;
        let mut c = colonie(0.0);
        let issue = sur_colonie(ici, &mut c, &mut [&mut renfort], sur, (1, SALVE), 100);
        let v = &renfort.vaisseaux[0];
        assert!(
            issue.renforts_pct > 0.0 && v.degats_pct <= 95.0,
            "{issue:?}"
        );
        // D1720 : ce que le replay montre.
        assert_eq!((issue.planete.as_str(), issue.vehicules), ("aliare", 1));
        // Partis entre-temps : la salve se perd.
        let vide = sur_colonie(ici, &mut c, &mut [], sur, (1, SALVE), 100);
        assert_eq!((vide.tires, vide.renforts_pct), (SALVE, 0.0));
    }

    /// D1847 : le bouclier abrite les renforts au sol tant qu'il tient, puis ils encaissent ; ce qui vole n'est jamais à l'abri.
    #[test]
    fn le_bouclier_abrite_les_renforts_au_sol() {
        let ici = donnees_de("aliare");
        let salve = |pv: f64, modeles: &[&str]| {
            let mut renfort = Flotte::vide([0.0, 0.0]);
            for m in modeles {
                renfort.vaisseaux.push(Vaisseau::d_usine(ici, m));
            }
            let mut c = colonie(pv);
            let sur = CibleFrappe::Renforts;
            let issue = sur_colonie(ici, &mut c, &mut [&mut renfort], sur, (1, SALVE), 100);
            let blesses: Vec<bool> = renfort
                .vaisseaux
                .iter()
                .map(|v| v.degats_pct > 0.0)
                .collect();
            (issue, blesses)
        };
        // Quatre missiles Gen I ôtent 48 PV : le bouclier tient, le Buggy n'a rien.
        let (issue, blesses) = salve(60.0, &["buggy"]);
        assert!((issue.bouclier_pv - 48.0).abs() < 1e-9, "{issue:?}");
        assert_eq!((issue.renforts_pct, blesses), (0.0, vec![false]));
        // Deux suffisent à le faire tomber : les suivants touchent le Buggy.
        let (issue, blesses) = salve(20.0, &["buggy"]);
        assert_eq!((issue.bouclier_pv, blesses), (20.0, vec![true]));
        // Un Chasseur vole : il encaisse, à la place du Buggy et du bouclier.
        let (issue, blesses) = salve(60.0, &["buggy", "chasseur"]);
        assert!(issue.renforts_pct > 0.0, "{issue:?}");
        assert_eq!(blesses, vec![false, true]);
        // Personne en renfort : la salve se perd, le bouclier n'a rien.
        assert_eq!(salve(60.0, &[]).0.bouclier_pv, 0.0);
    }

    /// D1817 : le système contre-mesure de la colonie part à la rencontre de chaque missile, qu'il vise le bouclier ou les
    /// renforts ; vide ou désarmé, tout passe.
    #[test]
    fn le_systeme_contre_mesure_defend_la_colonie() {
        let ici = donnees_de("aliare");
        let m = &ici.flottes.combat.missiles;
        let salve = |cible: &mut EtatBase, sur: CibleFrappe, t: i64| {
            let mut renfort = Flotte::vide([0.0, 0.0]);
            renfort.vaisseaux.push(Vaisseau::d_usine(ici, "cuirasse"));
            sur_colonie(ici, cible, &mut [&mut renfort], sur, (1, SALVE), t)
        };
        let armee = |n: f64| {
            let mut c = colonie(500.0);
            c.contremesures = [(m.contremesures[1].clone(), n)].into();
            c
        };
        for sur in [CibleFrappe::Bouclier, CibleFrappe::Renforts] {
            let mut arretes = 0;
            for t in 0..50 {
                let mut cible = armee(20.0);
                let issue = salve(&mut cible, sur, 100 + t);
                assert_eq!(issue.contremesures, issue.tires);
                assert_eq!(
                    crate::contremesures::charges(&cible),
                    20 - issue.contremesures
                );
                arretes += issue.interceptes;
            }
            // Gen II contre Gen I : 85 % à peu près.
            assert!(arretes > 150 && arretes < 190, "{arretes}");
        }
        // Un magasin presque vide ne couvre que le début de la salve.
        let mut cible = armee(1.0);
        let issue = salve(&mut cible, CibleFrappe::Bouclier, 100);
        assert_eq!((issue.contremesures, issue.tires), (1, SALVE));
        assert!(cible.contremesures.is_empty());
        let mut cible = armee(20.0);
        cible.contremesures_coupees = true;
        let issue = salve(&mut cible, CibleFrappe::Bouclier, 100);
        assert_eq!((issue.contremesures, issue.interceptes), (0, 0));
        assert_eq!(crate::contremesures::charges(&cible), 20);
    }

    /// D1821 : une mine sans protection encaisse toute la salve ; la Capitale armée en arrête la plupart. Un missile n'achève
    /// jamais une structure, et ne fait jamais céder un barrage.
    #[test]
    fn des_cibles_faciles_et_des_cibles_difficiles() {
        use crate::contremesures_etat::fiche;
        let (d, ici) = (donnees(), donnees_de("aliare"));
        let contre = &d.flottes.combat.missiles.contremesures[1];
        let salve = |cible: &str, armes: f64, etat_pct: f64, t: i64| {
            let mut magasin: BTreeMap<String, f64> = [(contre.clone(), armes)].into();
            let f = fiche(ici, cible).unwrap();
            let issue = sur_structure(ici, f, &mut magasin, etat_pct, (1, SALVE), t);
            (
                issue,
                crate::contremesures::total(&d.flottes.combat.missiles, &magasin),
            )
        };
        let mine = crate::infrastructures::cible(
            &crate::infrastructures::attaquables(ici).next().unwrap().id,
        );
        let (facile, _) = salve(&mine, 0.0, 100.0, 100);
        assert_eq!((facile.tires, facile.contremesures), (SALVE, 0));
        assert!((facile.structure_pct - 1.2 * SALVE as f64).abs() < 1e-9);
        assert!((facile.etat_pct + facile.structure_pct - 100.0).abs() < 1e-9);
        let mut ote = 0.0;
        for t in 0..50 {
            let (issue, reste) = salve("capitale", 18.0, 100.0, 100 + t);
            assert_eq!((issue.contremesures, reste), (SALVE, 18 - SALVE));
            ote += issue.structure_pct;
        }
        assert!(ote / 50.0 < facile.structure_pct / 10.0, "{ote}");
        // Le plancher : la salve s'y arrête.
        assert_eq!(salve("superviseur:0", 0.0, 25.5, 100).0.etat_pct, 25.0);
        assert_eq!(salve("superviseur:0", 0.0, 25.0, 100).0.structure_pct, 0.0);
        let barrage = crate::infrastructures::cible(&crate::barrages::id(1));
        let (b, _) = salve(&barrage, 0.0, 50.3, 100);
        assert!(b.etat_pct >= crate::barrages::RUPTURE_PCT);
    }
}
