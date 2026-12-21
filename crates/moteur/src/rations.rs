//! D1428 (Preda, 21/12 : « les rations doivent être le consommable des units, sans quoi leur barre d'état diminue et sont
//! donc moins efficaces en combat ») : une unité (une escouade de dix Marines) mange une ration toutes les 24 h réelles.
//! - Arrêtée à la base, elle se sert à l'Entrepôt ; ailleurs, dans les sacs et les soutes de sa flotte (dans son seul sac
//!   si « Équilibrer le chargement » est coupé, D1425).
//! - Sans ration, son état baisse d'heure en heure, jusqu'à un plancher : la faim ne tue pas. Ses tirs faiblissent d'autant.
//! - Nourrie de nouveau, elle regagne ce que la faim lui a pris.
//!
//! Rien pendant la prise en main, ni pour une unité rangée au Spatioport.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::Vaisseau;

/// Les repas d'une unité.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Repas {
    /// Elle est nourrie jusqu'à cet instant.
    #[ts(type = "number")]
    pub jusqu_a: i64,
    /// Compté jusqu'à cet instant.
    #[ts(type = "number")]
    pub compte_le: i64,
    /// Les points d'état que la faim lui a pris (compris dans `degats_pct`).
    pub faim_pct: f64,
}

/// Les règles des repas (`[unites.repas]`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRepas {
    pub objet: String,
    pub poids_kg: f64,
    pub achat: f64,
    /// Une ration nourrit une unité tant de secondes réelles.
    #[ts(type = "number")]
    pub duree_s: i64,
    /// Affamée, elle perd tant de points d'état par heure, jusqu'à ce que son état tombe à `etat_min_pct`.
    pub faim_pct_h: f64,
    pub etat_min_pct: f64,
    /// Nourrie, elle en regagne tant par heure.
    pub regain_pct_h: f64,
}

/// Ce qui reste de sa force de tir : la faim l'affaiblit (1 : bien nourrie).
pub fn force(v: &Vaisseau) -> f64 {
    let faim = v.repas.map_or(0.0, |r| r.faim_pct.min(v.degats_pct));
    1.0 - faim.clamp(0.0, 100.0) / 100.0
}

/// Fait passer le temps de ce repas jusqu'à `t`, ou jusqu'à ce qu'il lui faille une ration.
fn digerer(r: &ReglesRepas, repas: &mut Repas, degats: &mut f64, t: i64) {
    let fin = repas.jusqu_a.min(t);
    if fin > repas.compte_le {
        let regain = (r.regain_pct_h * (fin - repas.compte_le) as f64 / 3600.0).min(repas.faim_pct);
        repas.faim_pct -= regain;
        *degats = (*degats - regain).max(0.0);
        repas.compte_le = fin;
    }
}

/// Sans ration jusqu'à `t` : son état baisse, sans jamais passer sous le plancher.
fn jeuner(r: &ReglesRepas, repas: &mut Repas, degats: &mut f64, t: i64) {
    let heures = (t - repas.compte_le).max(0) as f64 / 3600.0;
    let place = (100.0 - r.etat_min_pct - *degats).max(0.0);
    let perte = (r.faim_pct_h * heures).min(place);
    repas.faim_pct += perte;
    *degats += perte;
    repas.compte_le = t;
}

/// Prend une ration pour l'unité `v` de la flotte `f` ; faux s'il n'y en a pas à sa portée.
fn manger(d: &Donnees, etat: &mut EtatBase, f: usize, v: usize) -> bool {
    let objet = &d.flottes.unites.repas.objet;
    let base = etat.position(d);
    if etat.flottes[f].est_a(d, base) && etat.stock(objet) >= 1.0 - 1e-9 {
        etat.ajouter(objet, -1.0);
        return true;
    }
    let flotte = &mut etat.flottes[f];
    let tout = flotte.soute.get(objet).copied().unwrap_or(0.0);
    let seule = !flotte.repartir && flotte.vaisseaux.len() > 1;
    let sienne = flotte.vaisseaux[v].soute.get(objet).copied().unwrap_or(0.0);
    if (if seule { sienne.min(tout) } else { tout }) < 1.0 - 1e-9 {
        return false;
    }
    // Prise dans son sac d'abord ; sinon `ranger` la prend à celui qui en porte.
    for (soute, q) in [
        (&mut flotte.soute, tout),
        (&mut flotte.vaisseaux[v].soute, sienne),
    ] {
        if q <= 1.0 + 1e-9 {
            soute.remove(objet);
        } else {
            soute.insert(objet.clone(), q - 1.0);
        }
    }
    flotte.ranger(d);
    true
}

/// Les unités du joueur mangent, ou ont faim, jusqu'à `t`.
pub fn avancer(d: &Donnees, etat: &mut EtatBase, t: i64) {
    let r = &d.flottes.unites.repas;
    let neuf = |t: i64| Repas {
        jusqu_a: t + r.duree_s,
        compte_le: t,
        faim_pct: 0.0,
    };
    let libre = etat.tutoriel >= TUTO_LIBRE;
    // Au repos (Spatioport, prise en main) : le temps ne compte pas, le repas en cours l'attend.
    let suspendre = |v: &mut Vaisseau| {
        let repas = v.repas.get_or_insert(neuf(t));
        let passe = (t - repas.compte_le).max(0);
        repas.jusqu_a = repas.jusqu_a.max(repas.compte_le) + passe;
        repas.compte_le += passe;
    };
    for v in etat.hangar.iter_mut().filter(|v| v.est_unite(d)) {
        suspendre(v);
    }
    let mut a_table = Vec::new();
    for (f, flotte) in etat.flottes.iter_mut().enumerate() {
        for (k, v) in flotte.vaisseaux.iter_mut().enumerate() {
            if !v.est_unite(d) {
                continue;
            }
            if !libre {
                suspendre(v);
                continue;
            }
            let repas = v.repas.get_or_insert(neuf(t));
            // Soignée entre-temps : la faim n'a pris que ce qui manque encore.
            repas.faim_pct = repas.faim_pct.min(v.degats_pct);
            a_table.push((f, k, repas.jusqu_a >= repas.compte_le));
        }
    }
    // Chacune son tour, une ration à la fois : celles qui restent se partagent.
    let mut attendent = a_table.clone();
    while !attendent.is_empty() {
        let mut encore = Vec::new();
        for (f, k, nourrie) in attendent {
            let v = &mut etat.flottes[f].vaisseaux[k];
            let Some(mut repas) = v.repas else { continue };
            digerer(r, &mut repas, &mut v.degats_pct, t);
            v.repas = Some(repas);
            if repas.compte_le >= t {
                continue;
            }
            if manger(d, etat, f, k) {
                if let Some(x) = etat.flottes[f].vaisseaux[k].repas.as_mut() {
                    x.jusqu_a = x.compte_le + r.duree_s;
                }
                encore.push((f, k, nourrie));
            } else {
                let v = &mut etat.flottes[f].vaisseaux[k];
                jeuner(r, &mut repas, &mut v.degats_pct, t);
                v.repas = Some(repas);
            }
        }
        attendent = encore;
    }
    // Le Canal Radio le dit une fois, quand les vivres viennent à manquer.
    let mut affamees = std::collections::BTreeMap::new();
    for (f, k, nourrie) in a_table {
        let faim = etat.flottes[f].vaisseaux[k]
            .repas
            .is_some_and(|x| x.jusqu_a < x.compte_le);
        if nourrie && faim {
            *affamees.entry(f).or_insert(0) += 1;
        }
    }
    for (flotte, n) in affamees {
        crate::journal::noter(etat, t, crate::journal::Evenement::Affamees { flotte, n });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::{Flotte, ESCOUADE};

    const JOUR: i64 = 86_400;

    fn base(n: usize, a_la_base: bool) -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat.entrepot.clear();
        let ici = etat.position(d);
        let mut f = Flotte::vide(if a_la_base {
            ici
        } else {
            [ici[0] + 300.0, ici[1]]
        });
        for _ in 0..n {
            f.vaisseaux.push(Vaisseau::d_usine(d, ESCOUADE));
        }
        etat.flottes = vec![f];
        avancer(d, &mut etat, 0);
        etat
    }

    #[test]
    fn a_la_base_elle_mange_a_l_entrepot() {
        let d = donnees();
        let mut etat = base(2, true);
        etat.ajouter("ration", 10.0);
        avancer(d, &mut etat, 3 * JOUR + 10);
        // Le premier jour est offert, puis une ration par jour et par escouade.
        assert_eq!(etat.stock("ration"), 4.0);
        assert!(etat.flottes[0]
            .vaisseaux
            .iter()
            .all(|v| v.degats_pct == 0.0));
    }

    #[test]
    fn sans_ration_l_etat_baisse_puis_remonte() {
        let d = donnees();
        let r = &d.flottes.unites.repas;
        let mut etat = base(1, false);
        avancer(d, &mut etat, JOUR + 10 * 3600);
        let v = &etat.flottes[0].vaisseaux[0];
        assert!((v.degats_pct - 10.0 * r.faim_pct_h).abs() < 1e-6);
        assert!((force(v) - (1.0 - v.degats_pct / 100.0)).abs() < 1e-9);
        assert_eq!(
            etat.journal
                .iter()
                .filter(|e| matches!(e.quoi, crate::journal::Evenement::Affamees { .. }))
                .count(),
            1
        );
        // La faim ne tue pas.
        avancer(d, &mut etat, 30 * JOUR);
        assert_eq!(
            etat.flottes[0].vaisseaux[0].degats_pct,
            100.0 - r.etat_min_pct
        );
        // Une ration : elle reprend des forces.
        etat.flottes[0].soute.insert("ration".into(), 1.0);
        avancer(d, &mut etat, 30 * JOUR + 3600);
        let v = &etat.flottes[0].vaisseaux[0];
        assert!((v.degats_pct - (100.0 - r.etat_min_pct - r.regain_pct_h)).abs() < 1e-6);
        assert!(!etat.flottes[0].soute.contains_key("ration"));
    }

    /// D'un coup ou en cent fois, le résultat est le même ; les rations se partagent.
    #[test]
    fn d_un_coup_ou_en_cent_fois() {
        let d = donnees();
        let fin = 3 * JOUR + JOUR / 2;
        let mut un = base(3, false);
        un.flottes[0].soute.insert("ration".into(), 4.0);
        let mut cent = un.clone();
        avancer(d, &mut un, fin);
        for i in 1..=100 {
            avancer(d, &mut cent, fin * i / 100);
        }
        let etats = |e: &EtatBase| {
            e.flottes[0]
                .vaisseaux
                .iter()
                .map(|v| v.degats_pct)
                .collect::<Vec<_>>()
        };
        for (a, b) in etats(&un).iter().zip(etats(&cent)) {
            assert!((a - b).abs() < 1e-6, "{a} {b}");
        }
        // Quatre rations pour trois : la première en a eu deux.
        assert!(etats(&un)[0] < etats(&un)[1] && etats(&un)[1] == etats(&un)[2]);
    }

    #[test]
    fn chacune_son_sac_si_l_equilibre_est_coupe() {
        let d = donnees();
        let mut etat = base(2, false);
        etat.flottes[0].vaisseaux[1]
            .soute
            .insert("ration".into(), 1.0);
        etat.flottes[0].soute.insert("ration".into(), 1.0);
        etat.flottes[0].repartir = false;
        avancer(d, &mut etat, JOUR + 3600);
        assert!(etat.flottes[0].vaisseaux[0].degats_pct > 0.0);
        assert_eq!(etat.flottes[0].vaisseaux[1].degats_pct, 0.0);
    }

    #[test]
    fn au_spatioport_elle_ne_mange_pas() {
        let d = donnees();
        let mut etat = base(1, true);
        let v = etat.flottes[0].vaisseaux.remove(0);
        etat.hangar.push(v);
        avancer(d, &mut etat, 10 * JOUR);
        let v = &etat.hangar[0];
        assert_eq!(v.degats_pct, 0.0);
        assert_eq!(v.repas.unwrap().jusqu_a, 11 * JOUR);
    }
}
