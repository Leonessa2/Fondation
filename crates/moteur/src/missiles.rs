//! Les missiles des Raiders (D982 ; Jonathan, 14/12, N6 : « un bâtiment lance-missile qui leur permet de lancer deux
//! types de missiles, assaut ou contre-mesure ; ils sont craftés par les Workers. Les assauts permettent de cibler un
//! ennemi, les contre-mesures peuvent intercepter un missile d'assaut. Différentes générations existent. »).
//!
//! Le Lance-missiles est un équipement de véhicule (un « bâtiment » du véhicule, comme le Réservoir) vendu aux Raiders ;
//! il contient des missiles d'assaut et des contre-mesures, faits au Chantier par les Workers. Au début d'un combat, les
//! missiles d'assaut partent tous, chacun sur l'ennemi debout le plus solide ; une contre-mesure du camp visé tente de
//! l'intercepter (plus sûre si sa génération est plus haute). Un missile qui passe ne rate pas sa cible.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::combat::{Combat, Hasard, Profil, Tir, UniteCombat};
use crate::donnees::Donnees;
use crate::flottes::Vaisseau;

/// Les règles des missiles. PROVISOIRE (Q-K181) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesMissiles {
    /// L'équipement Lance-missiles.
    pub lanceur: String,
    /// Les missiles d'assaut, Gen I d'abord.
    pub assaut: Vec<String>,
    /// Les contre-mesures, Gen I d'abord.
    pub contremesures: Vec<String>,
    /// Les points de dégâts d'un missile d'assaut, par génération.
    pub puissance: Vec<f64>,
    /// Son type d'attaque (tableau des dégâts, D841).
    pub attaque: crate::armes::Attaque,
    /// Chance d'interception d'une contre-mesure de même génération que le missile (%).
    pub interception_pct: f64,
    /// En plus (ou en moins) par génération d'écart entre la contre-mesure et le missile (%).
    pub ecart_pct: f64,
}

/// Les générations (1, 2…) des missiles d'assaut et des contre-mesures que porte le Lance-missiles d'un véhicule, la
/// plus haute d'abord.
pub fn arsenal(d: &Donnees, v: &Vaisseau) -> (Vec<u8>, Vec<u8>) {
    let m = &d.flottes.combat.missiles;
    let Some(contenu) = v
        .equipements
        .contains(&m.lanceur)
        .then(|| v.contenus.get(&m.lanceur))
        .flatten()
    else {
        return (Vec::new(), Vec::new());
    };
    let lire = |objets: &[String]| -> Vec<u8> {
        let mut gens = Vec::new();
        for (i, objet) in objets.iter().enumerate().rev() {
            let n = contenu.get(objet).copied().unwrap_or(0.0).floor().max(0.0) as usize;
            gens.extend(std::iter::repeat_n(i as u8 + 1, n));
        }
        gens
    };
    (lire(&m.assaut), lire(&m.contremesures))
}

/// La salve des missiles, avant le premier échange de tirs : la santé après, et les tirs (vide sans missile).
pub(crate) fn salve(
    d: &Donnees,
    unites: &[UniteCombat],
    profils: &[Profil],
    sante: &[f64],
    hasard: &mut Hasard,
) -> (Vec<f64>, Vec<Tir>) {
    let mut apres = sante.to_vec();
    let mut tirs = Vec::new();
    if profils.iter().all(|p| p.missiles.is_empty()) {
        return (apres, tirs);
    }
    let r = &d.flottes.combat;
    let m = &r.missiles;
    let mut reserve: Vec<Vec<u8>> = profils.iter().map(|p| p.contremesures.clone()).collect();
    for (de, u) in unites.iter().enumerate() {
        if sante[de] <= 0.0 {
            continue;
        }
        for &g in &profils[de].missiles {
            // La cible : l'ennemi debout le plus solide (santé × résistance).
            let solide = |t: usize| apres[t] * profils[t].pv;
            let Some(vers) = (0..unites.len())
                .filter(|&t| unites[t].camp != u.camp && apres[t] > 0.0)
                .max_by(|&a, &b| solide(a).total_cmp(&solide(b)).then(b.cmp(&a)))
            else {
                break;
            };
            // Une contre-mesure du camp visé part à sa rencontre.
            let gardien = (0..unites.len())
                .find(|&t| unites[t].camp != u.camp && sante[t] > 0.0 && !reserve[t].is_empty());
            let mut touche = true;
            if let Some(t) = gardien {
                let gc = reserve[t].remove(0);
                let chance = (m.interception_pct + (f64::from(gc) - f64::from(g)) * m.ecart_pct)
                    .clamp(0.0, 100.0)
                    / 100.0;
                touche = hasard.suivant() >= chance;
            }
            let puissance = m
                .puissance
                .get(usize::from(g).saturating_sub(1))
                .copied()
                .unwrap_or(0.0);
            let degats = if touche {
                puissance
                    * r.part(m.attaque, profils[vers].armure)
                    * (1.0 - profils[vers].blindage)
                    * r.facteur_degats
                    * r.puissance_par_point
                    / profils[vers].pv.max(1e-9)
            } else {
                0.0
            };
            apres[vers] = (apres[vers] - degats).max(0.0);
            tirs.push(Tir {
                de,
                vers,
                touche,
                degats,
                missile: true,
                contremesure: gardien,
            });
        }
    }
    (apres, tirs)
}

/// Après le combat : le véhicule (unité `unite` du combat) a tiré ses missiles d'assaut et dépensé ses contre-mesures.
pub(crate) fn depenser(d: &Donnees, v: &mut Vaisseau, combat: &Combat, unite: usize) {
    let m = &d.flottes.combat.missiles;
    let tirs = combat.salves.iter().flatten();
    let tires = tirs.clone().filter(|t| t.missile && t.de == unite).count();
    let parees = tirs.filter(|t| t.contremesure == Some(unite)).count();
    let Some(contenu) = v.contenus.get_mut(&m.lanceur) else {
        return;
    };
    for (objets, mut n) in [(&m.assaut, tires), (&m.contremesures, parees)] {
        for objet in objets.iter().rev() {
            if n == 0 {
                break;
            }
            let Some(q) = contenu.get_mut(objet) else {
                continue;
            };
            let pris = (q.floor().max(0.0) as usize).min(n);
            *q -= pris as f64;
            n -= pris;
            if *q <= 1e-9 {
                contenu.remove(objet);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::Camp;
    use crate::donnees::donnees;

    fn armer(d: &Donnees, modele: &str, assaut: &[(usize, f64)], cm: &[(usize, f64)]) -> Vaisseau {
        let m = &d.flottes.combat.missiles;
        let mut v = Vaisseau::d_usine(d, modele);
        v.equipements.push(m.lanceur.clone());
        let contenu = v.contenus.entry(m.lanceur.clone()).or_default();
        for &(g, n) in assaut {
            contenu.insert(m.assaut[g - 1].clone(), n);
        }
        for &(g, n) in cm {
            contenu.insert(m.contremesures[g - 1].clone(), n);
        }
        v
    }

    #[test]
    fn l_arsenal_se_lit_du_lance_missiles() {
        let d = donnees();
        let v = armer(d, "chasseur", &[(1, 2.0), (2, 1.0)], &[(1, 3.0)]);
        assert_eq!(arsenal(d, &v), (vec![2, 1, 1], vec![1, 1, 1]));
        let nu = Vaisseau::d_usine(d, "chasseur");
        assert_eq!(arsenal(d, &nu), (Vec::new(), Vec::new()));
    }

    /// Deux véhicules face à face : le premier tire `n` missiles Gen `g` ; le second a `cm` contre-mesures Gen `gc`.
    fn duel(g: usize, n: f64, gc: usize, cm: f64, graine: i64) -> (Vec<f64>, Vec<Tir>) {
        let d = donnees();
        let a = armer(d, "chasseur", &[(g, n)], &[]);
        let b = armer(d, "cuirasse", &[], &[(gc, cm)]);
        let unites = vec![
            UniteCombat {
                camp: Camp::Assaillant,
                genre: "tank".into(),
                vaisseau: Some(0),
            },
            UniteCombat {
                camp: Camp::Defenseur,
                genre: "tank".into(),
                vaisseau: Some(0),
            },
        ];
        let mut stock = Default::default();
        let profils = vec![
            crate::combat::profil_vehicule(d, &a, &mut stock),
            crate::combat::profil_vehicule(d, &b, &mut stock),
        ];
        salve(
            d,
            &unites,
            &profils,
            &[1.0, 1.0],
            &mut Hasard::nouveau(graine, 0x3155, 0),
        )
    }

    #[test]
    fn un_missile_touche_sans_contre_mesure() {
        let (sante, tirs) = duel(1, 2.0, 1, 0.0, 1);
        assert_eq!(tirs.len(), 2);
        assert!(tirs.iter().all(|t| t.missile && t.touche && t.vers == 1));
        assert!(sante[1] < 1.0);
        assert_eq!(sante[0], 1.0);
        // Gen II fait plus mal.
        let (forte, _) = duel(2, 2.0, 1, 0.0, 1);
        assert!(forte[1] < sante[1]);
    }

    #[test]
    fn les_contre_mesures_interceptent() {
        // Sur beaucoup de tirages, une contre-mesure Gen II arrête plus de missiles Gen I qu'une Gen I.
        let arretes = |gc: usize| -> usize {
            (0..200)
                .map(|graine| duel(1, 1.0, gc, 1.0, graine).1)
                .filter(|t| !t[0].touche && t[0].contremesure == Some(1))
                .count()
        };
        let pareille = arretes(1);
        let meilleure = arretes(2);
        assert!(pareille > 60 && pareille < 180, "{pareille}");
        assert!(meilleure > pareille, "{meilleure} > {pareille}");
    }

    #[test]
    fn apres_le_combat_les_missiles_sont_partis() {
        let d = donnees();
        let m = &d.flottes.combat.missiles;
        let (_, tirs) = duel(1, 2.0, 1, 1.0, 3);
        let combat = Combat::pour_essai(vec![tirs]);
        let mut a = armer(d, "chasseur", &[(1, 2.0)], &[]);
        let mut b = armer(d, "cuirasse", &[], &[(1, 1.0)]);
        depenser(d, &mut a, &combat, 0);
        depenser(d, &mut b, &combat, 1);
        assert!(!a.contenus[&m.lanceur].contains_key(&m.assaut[0]));
        assert!(!b.contenus[&m.lanceur].contains_key(&m.contremesures[0]));
    }
}
