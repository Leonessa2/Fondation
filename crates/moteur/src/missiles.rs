//! Les missiles des Raiders (D982 ; Preda, 14/12, N6 : « un bâtiment lance-missile qui leur permet de lancer deux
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
    /// D1820 : ce que le Trésor paie au colon par contre-mesure posée sur une structure de l'État, Gen I d'abord.
    #[ts(type = "Array<number>")]
    pub prime_tx: Vec<i64>,
    /// D1820 : ce que les missiles font à chaque sorte de structure de l'État.
    pub cibles: Vec<crate::contremesures_etat::CibleMissile>,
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
    abri: Option<crate::combat::Abri>,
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
            // La cible : l'ennemi debout le plus solide (santé × résistance), hors de l'abri du bouclier (D1728).
            let solide = |t: usize| apres[t] * profils[t].pv;
            let Some(vers) = (0..unites.len())
                .filter(|&t| {
                    unites[t].camp != u.camp
                        && apres[t] > 0.0
                        && !abri.is_some_and(|a| a.couvre(unites, profils, &apres, t))
                })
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
                touche = hasard.suivant() >= crate::contremesures::chance(d, gc, g);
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
            None,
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

/// D1339 (Preda, 20/12 : « le lance-missiles peut frapper une couvée et même une horde ») : le Lance-missiles de la
/// colonie (en kit, aux Raiders). Ses missiles d'assaut, Gen I et Gen II, se chargent dans son stockage
/// (`lance_missiles:<objet>`) ; installé et connecté, il tire. D1818 : plus de contre-mesures ici, elles sont au Périmètre
/// (`contremesures.rs`).
pub mod colonie {
    use crate::actions::Refus;
    use crate::combat::{Camp, Combat, Coup, Profil};
    use crate::donnees::Donnees;
    use crate::etat::EtatBase;
    use crate::types::IdBatiment;

    fn cle(objet: &str) -> String {
        format!("{}:{objet}", IdBatiment::LanceMissiles.cle())
    }

    /// Les générations de ses missiles d'assaut chargés, la plus haute d'abord ; rien s'il n'est pas installé et connecté.
    pub fn arsenal(d: &Donnees, etat: &EtatBase) -> Vec<u8> {
        if !etat.connecte(IdBatiment::LanceMissiles) {
            return Vec::new();
        }
        let mut gens = Vec::new();
        for (i, objet) in d.flottes.combat.missiles.assaut.iter().enumerate().rev() {
            let n = etat.stock(&cle(objet)).floor().max(0.0) as usize;
            gens.extend(std::iter::repeat_n(i as u8 + 1, n));
        }
        gens
    }

    /// D1816 : ceux de la génération choisie ; sans choix, ceux de la plus haute chargée.
    pub fn de_generation(d: &Donnees, etat: &EtatBase, choix: Option<u8>) -> Vec<u8> {
        let mut gens = arsenal(d, etat);
        let voulue = choix.or(gens.first().copied());
        gens.retain(|g| Some(*g) == voulue);
        gens
    }

    /// Vrai si le Lance-missiles accepte cet objet (un missile d'assaut).
    pub fn accepte(d: &Donnees, objet: &str) -> bool {
        d.flottes.combat.missiles.assaut.iter().any(|o| o == objet)
    }

    /// Retire `n` objets de la liste, la plus haute génération d'abord.
    fn retirer(etat: &mut EtatBase, objets: &[String], mut n: usize) {
        for objet in objets.iter().rev() {
            let k = cle(objet);
            let la = etat.stock(&k).floor().max(0.0) as usize;
            let pris = la.min(n);
            if pris > 0 {
                etat.ajouter(&k, -(pris as f64));
                n -= pris;
            }
        }
    }

    /// D1804 : les missiles d'assaut partis (leurs générations) quittent le stockage.
    pub(crate) fn retirer_tires(d: &Donnees, etat: &mut EtatBase, generations: &[u8]) {
        for g in generations {
            let objet = &d.flottes.combat.missiles.assaut[usize::from(*g) - 1];
            etat.ajouter(&cle(objet), -1.0);
        }
    }

    /// Après une vague (unité « bat » de la colonie) : les missiles qu'elle a tirés.
    pub fn depenser(d: &Donnees, etat: &mut EtatBase, combat: &Combat) {
        let Some(bat) = combat
            .unites
            .iter()
            .position(|u| u.camp == Camp::Defenseur && u.genre == "bat")
        else {
            return;
        };
        let tirs = combat.salves.iter().flatten();
        let tires = tirs.filter(|t| t.missile && t.de == bat).count();
        retirer(etat, &d.flottes.combat.missiles.assaut, tires);
    }

    /// Sa portée (unités), à son niveau.
    pub fn portee_u(d: &Donnees, etat: &EtatBase) -> f64 {
        let r = &d.batiments.regles;
        r.lance_missiles_portee_u
            + r.lance_missiles_portee_par_niveau_u * etat.niveau(IdBatiment::LanceMissiles) as f64
    }

    /// Les dégâts (santé, 0 à 1) d'un missile d'assaut de génération `g` sur cette couvée.
    pub fn degats_couvee(d: &Donnees, etat: &EtatBase, ruche: usize, g: u8, instant: i64) -> f64 {
        let r = &d.flottes.combat;
        let m = &r.missiles;
        let niveau = crate::combat::niveau_ruche(d, etat, ruche, instant);
        let p = Profil::structure(
            d,
            crate::structures::COUVEE,
            crate::couvees::niveau_structure(d, niveau),
        );
        let puissance = m
            .puissance
            .get(usize::from(g).saturating_sub(1))
            .copied()
            .unwrap_or(0.0);
        puissance
            * r.part(m.attaque, p.armure)
            * (1.0 - p.blindage)
            * r.facteur_degats
            * r.puissance_par_point
            / p.pv.max(1e-9)
    }

    /// Tire un missile d'assaut sur une couvée à portée (D1816 : de la génération choisie ; sans choix, le plus fort
    /// chargé) : elle perd de la santé, sans tomber (il faut des troupes pour la raser). Le coup est noté pour le serveur,
    /// qui l'applique à la couvée de toute la planète.
    pub fn tirer(
        d: &Donnees,
        etat: &mut EtatBase,
        ruche: usize,
        generation: Option<u8>,
        instant: i64,
    ) -> Result<f64, Refus> {
        if !etat.connecte(IdBatiment::LanceMissiles) {
            return Err(Refus::LanceMissilesRequis);
        }
        let Some(&g) = de_generation(d, etat, generation).first() else {
            return Err(Refus::MissileManquant);
        };
        let lieu = crate::combat::lieu_ruche(d, etat, ruche).ok_or(Refus::DemandeInvalide)?;
        let couvee = etat.couvees.get(&ruche).cloned();
        // Une couvée rasée, qui n'a pas encore repoussé, n'est pas une cible.
        if couvee.as_ref().is_some_and(|c| c.nee_le > instant) {
            return Err(Refus::DemandeInvalide);
        }
        if crate::trajets::distance(etat.position(d), lieu) > portee_u(d, etat) {
            return Err(Refus::HorsDePortee);
        }
        let sante = couvee.as_ref().map_or(1.0, |c| c.sante);
        let degats = degats_couvee(d, etat, ruche, g, instant).min((sante - 0.01).max(0.0));
        let m = d.flottes.combat.missiles.clone();
        let objet = m.assaut[usize::from(g) - 1].clone();
        etat.ajouter(&cle(&objet), -1.0);
        etat.coups_couvees.push(Coup {
            ruche,
            instant,
            degats,
            detruite: false,
            garde_mortes: 0.0,
            tourelles_perdues: 0,
        });
        if let Some(c) = etat.couvees.get_mut(&ruche) {
            c.sante = (c.sante - degats).max(0.01);
        }
        Ok(degats)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::actions::{jouer_avec, Action};
        use crate::donnees::donnees;
        use crate::etat::TUTO_FINI;

        fn base_armee() -> EtatBase {
            let d = donnees();
            let mut etat = EtatBase::neuve(0);
            etat.tutoriel = TUTO_FINI;
            etat.ajouter(&cle(&d.flottes.combat.missiles.assaut[0]), 3.0);
            etat
        }

        /// D1339 : un missile tiré sur une couvée à portée lui ôte de la santé et note un coup ; hors de portée, ou
        /// sans Lance-missiles, refusé.
        #[test]
        fn un_missile_frappe_une_couvee() {
            let d = donnees();
            let mut etat = base_armee();
            let ici = etat.position(d);
            let proche = (0..d.carte.ruches.len())
                .min_by(|&a, &b| {
                    crate::trajets::distance(ici, d.carte.ruches[a])
                        .total_cmp(&crate::trajets::distance(ici, d.carte.ruches[b]))
                })
                .unwrap();
            let loin = crate::trajets::distance(ici, d.carte.ruches[proche]);
            // Le Lance-missiles porte jusqu'à elle (son niveau).
            let par = d
                .batiments
                .regles
                .lance_missiles_portee_par_niveau_u
                .max(1.0);
            let niveau = ((loin - d.batiments.regles.lance_missiles_portee_u) / par)
                .ceil()
                .max(0.0) as u32;
            etat.batiments
                .get_mut(&IdBatiment::LanceMissiles)
                .unwrap()
                .niveau = niveau;
            let tir = Action::TirerMissile {
                ruche: proche,
                generation: None,
            };
            // D1816 : la génération demandée n'est pas chargée.
            let gen_2 = Action::TirerMissile {
                ruche: proche,
                generation: Some(2),
            };
            assert_eq!(
                jouer_avec(d, &mut etat, &gen_2, 10),
                Err(Refus::MissileManquant)
            );
            jouer_avec(d, &mut etat, &tir, 10).unwrap();
            let coup = etat.coups_couvees.last().expect("un coup noté");
            assert!(coup.degats > 0.0 && !coup.detruite);
            assert_eq!(etat.stock(&cle(&d.flottes.combat.missiles.assaut[0])), 2.0);
            etat.batiments
                .get_mut(&IdBatiment::LanceMissiles)
                .unwrap()
                .niveau = 0;
            if loin > portee_u(d, &etat) {
                assert_eq!(jouer_avec(d, &mut etat, &tir, 10), Err(Refus::HorsDePortee));
            }
            etat.installes.retain(|b| *b != IdBatiment::LanceMissiles);
            assert_eq!(
                jouer_avec(d, &mut etat, &tir, 10),
                Err(Refus::LanceMissilesRequis)
            );
        }

        /// D1339 : contre une horde, les missiles chargés partent au début du combat, et sont dépensés.
        #[test]
        fn les_missiles_partent_sur_la_horde() {
            let d = donnees();
            let mut etat = base_armee();
            let combat = crate::combat::jouer_vague(d, &etat, 0, 1_000);
            let tires = combat.salves.iter().flatten().filter(|t| t.missile).count();
            assert_eq!(tires, 3);
            depenser(d, &mut etat, &combat);
            assert_eq!(arsenal(d, &etat).len(), 0);
        }
    }
}
