//! D1545 (Preda, 22/12 : « garder l'Appeau pour des missions de la Capitale, qui consisteraient à réveiller un nid pour
//! subir sa vague afin de soulager un front / des bastions ») : la Capitale propose au colon les bastions les plus abîmés
//! et, pour chacun, le nid qui le presse. Le colon allume l'Appeau de son Périmètre : une partie du nid marche vers sa
//! base, à sa mesure, et le nid ne frappe plus le bastion pendant `repit_h` heures. Rien ne se choisit pendant le combat :
//! il se joue à l'arrivée et se regarde en replay (D1501).
//!
//! Le nid, ses unités et sa marche sont ceux du serveur (`serveur::appeau`) ; ici, les règles, l'aperçu et la récompense.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::combat::{EstimationVague, TIRAGES};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::IdBatiment;

/// Les règles des missions de l'Appeau (bloc `[appeau]` de `donnees/front.toml`). PROVISOIRE.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAppeau {
    /// Les missions proposées à la fois : un bastion chacune.
    pub propositions: usize,
    /// Les tourelles à avoir au Périmètre.
    pub tourelles_min: usize,
    /// Le temps à laisser passer après la dernière horde sur la base (heures réelles).
    pub repos_h: f64,
    /// D1570 : la horde est la plus grande que la base repousse encore au moins ce nombre de fois sur cent.
    pub chances_visees_pct: f64,
    /// Le temps pendant lequel le nid réveillé ne frappe plus le bastion, depuis le départ de sa horde (heures réelles).
    pub repit_h: f64,
    /// Le plus long trajet de la horde (heures réelles) : au sol, sinon par les airs, sinon ce nid ne se propose pas.
    pub trajet_max_h: f64,
    /// La prime, une horde repoussée ; elle monte de `par_niveau` par niveau de la colonie.
    #[ts(type = "number")]
    pub prime_tx: i64,
    pub par_niveau: f64,
    /// La part de la prime payée quand la horde passe : le bastion a soufflé quand même.
    pub part_passee: f64,
    #[ts(type = "number")]
    pub reputation: i64,
}

/// Une mission proposée : un bastion à soulager, le nid à réveiller, et ce que le colon recevrait.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MissionAppeau {
    pub bastion: usize,
    pub etat_pct: f64,
    pub ruche: usize,
    pub niveau: usize,
    pub aerienne: bool,
    pub unites: Vec<(String, usize)>,
    #[ts(type = "number")]
    pub arrivee: i64,
    pub chances: EstimationVague,
    #[ts(type = "number")]
    pub prime_tx: i64,
}

/// Pourquoi la base ne peut pas allumer son Appeau maintenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EmpecheAppeau {
    /// La prise en main, ou la première horde pas encore passée.
    PasEncore,
    /// Le Périmètre absent, coupé ou pris par l'Essaim.
    Perimetre,
    Tourelles,
    /// Elles n'ont pas de quoi tirer : la horde passerait à coup sûr, et la demi-prime serait donnée.
    Munitions,
    /// Une horde vient déjà sur la base.
    Attaque,
    /// La dernière est trop récente (`repos_h`).
    Repos,
}

/// D1570 : les unités ajoutées une par une à une horde, au plus (chacune se rejoue `TIRAGES` fois).
const RENFORTS_MAX: usize = 30;

fn regles(d: &Donnees) -> &ReglesAppeau {
    &d.front.appeau
}

/// Ce qui empêche la base d'allumer son Appeau à cet instant, la dernière horde sur elle étant arrivée à `derniere`.
pub fn empeche(
    d: &Donnees,
    etat: &EtatBase,
    derniere: Option<i64>,
    instant: i64,
) -> Option<EmpecheAppeau> {
    if etat.tutoriel < TUTO_LIBRE || !etat.premiere_horde {
        return Some(EmpecheAppeau::PasEncore);
    }
    if etat.vague.is_some() || derniere.is_some_and(|t| t > instant) {
        return Some(EmpecheAppeau::Attaque);
    }
    if !etat.connecte(IdBatiment::Perimetre) || etat.corrompu(IdBatiment::Perimetre) {
        return Some(EmpecheAppeau::Perimetre);
    }
    if etat.tourelles.len() < regles(d).tourelles_min {
        return Some(EmpecheAppeau::Tourelles);
    }
    let mut stock = crate::combat::munitions_perimetre(etat);
    let armees = etat
        .tourelles
        .iter()
        .filter(|o| {
            !crate::combat::profil_tourelle(d, o, &mut stock)
                .armes
                .is_empty()
        })
        .count();
    if armees < regles(d).tourelles_min {
        return Some(EmpecheAppeau::Munitions);
    }
    if derniere.is_some_and(|t| instant < libre_le(d, t)) {
        return Some(EmpecheAppeau::Repos);
    }
    None
}

/// Quand l'Appeau se rallume après une horde arrivée à `derniere` : plus tôt qu'une horde ordinaire (D1368), puisque c'est
/// le colon qui l'appelle.
pub fn libre_le(d: &Donnees, derniere: i64) -> i64 {
    derniere + (regles(d).repos_h * 3600.0) as i64
}

/// Vrai si un nid réveillé par une horde partie à `depart` laisse encore son bastion tranquille.
pub fn en_repit(d: &Donnees, depart: i64, instant: i64) -> bool {
    depart <= instant && instant < depart + (regles(d).repit_h * 3600.0) as i64
}

/// La prime d'une mission pour cette colonie, sa horde repoussée.
pub fn prime(d: &Donnees, etat: &EtatBase) -> i64 {
    let r = regles(d);
    (r.prime_tx as f64 * (1.0 + r.par_niveau * f64::from(etat.niveau_base()))).round() as i64
}

/// La horde d'un nid réveillé (D1570) : la plus grande que cette base repousse encore `chances_visees_pct` fois sur cent, telle
/// qu'elle est à cet instant. Le colon l'appelle lui-même : elle n'est pas réduite pour un nouveau joueur (D1368). Avant, ses
/// chances étaient de 100 % : la mission n'était plus un choix. `dispo` : les unités prêtes du nid.
pub fn horde(
    d: &Donnees,
    etat: &EtatBase,
    ruche: usize,
    unites: &[(String, usize)],
    instant: i64,
    dispo: usize,
) -> Vec<(String, usize)> {
    let visees = regles(d).chances_visees_pct;
    let tenue = |h: &[(String, usize)]| chances(d, etat, ruche, h, instant).repoussee_pct >= visees;
    let k = crate::hordes::la_plus_grande(unites, tenue);
    let mut horde = crate::hordes::a_l_echelle(d, unites, k);
    // Les gros monstres d'un vieux nid entrent d'un bloc : entre deux échelles, la horde passait de « sans danger » à
    // « perdu ». Elle se complète avec les plus faibles du nid, une par une.
    let Some(g) = crate::hordes::plus_faible_frappeur(d, unites) else {
        return horde;
    };
    for _ in 0..RENFORTS_MAX {
        if crate::hordes::total(&horde) >= dispo {
            break;
        }
        let mut plus = horde.clone();
        match plus.iter_mut().find(|(u, _)| u == g) {
            Some((_, n)) => *n += 1,
            None => plus.push((g.clone(), 1)),
        }
        if !tenue(&plus) {
            break;
        }
        horde = plus;
    }
    horde
}

/// Les chances de la base contre cette horde, comme pour une vague annoncée (D1437).
pub fn chances(
    d: &Donnees,
    etat: &EtatBase,
    ruche: usize,
    unites: &[(String, usize)],
    arrivee: i64,
) -> EstimationVague {
    crate::combat::estimer_horde(d, etat, ruche, unites, arrivee, TIRAGES)
}

/// Le bastion est soulagé : la prime (entière si la horde est repoussée), la réputation, le compte des nids réveillés.
/// Rend la prime.
pub fn recompenser(
    d: &Donnees,
    etat: &mut EtatBase,
    bastion: usize,
    repoussee: bool,
    instant: i64,
) -> i64 {
    let r = regles(d);
    let entiere = prime(d, etat);
    let tx = if repoussee {
        entiere
    } else {
        (entiere as f64 * r.part_passee).round() as i64
    };
    etat.tx += tx;
    etat.nids_reveilles += 1;
    crate::capitale::reputation(etat, "appeau", r.reputation, instant);
    let fait = crate::journal::Evenement::NidReveille {
        bastion,
        repoussee,
        tx,
    };
    crate::journal::noter(etat, instant, fait);
    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{arrivee_vague, Vague};
    use crate::donnees::donnees;

    fn base(tourelles: usize) -> EtatBase {
        let mut e = EtatBase::arrivee_sur("teide", 0);
        e.tutoriel = TUTO_LIBRE;
        e.premiere_horde = true;
        e.vague = None;
        e.tourelles = vec!["tourelle_magique_0".into(); tourelles];
        e.installes.push(IdBatiment::Perimetre);
        for b in e.batiments.values_mut() {
            b.integrite = 100.0;
        }
        e.entrepot
            .insert("perimetre:munitions_magique".into(), 5_000.0);
        e
    }

    #[test]
    fn l_appeau_attend_que_la_base_soit_prete() {
        let d = donnees();
        let t = 1_000_000;
        assert_eq!(empeche(d, &base(3), None, t), None);
        assert_eq!(
            empeche(d, &base(0), None, t),
            Some(EmpecheAppeau::Tourelles)
        );
        assert_eq!(
            empeche(d, &base(3), Some(t + 60), t),
            Some(EmpecheAppeau::Attaque)
        );
        assert_eq!(
            empeche(d, &base(3), Some(t - 60), t),
            Some(EmpecheAppeau::Repos)
        );
        assert_eq!(empeche(d, &base(3), Some(t), libre_le(d, t)), None);
        let mut e = base(3);
        e.tutoriel = 0;
        assert_eq!(empeche(d, &e, None, t), Some(EmpecheAppeau::PasEncore));
        let mut vide = base(3);
        vide.entrepot.remove("perimetre:munitions_magique");
        assert_eq!(empeche(d, &vide, None, t), Some(EmpecheAppeau::Munitions));
    }

    #[test]
    fn le_nid_reveille_laisse_le_bastion_tranquille_un_temps() {
        let d = donnees();
        let fin = (d.front.appeau.repit_h * 3600.0) as i64;
        assert!(en_repit(d, 100, 100));
        assert!(en_repit(d, 100, 99 + fin));
        assert!(!en_repit(d, 100, 100 + fin));
    }

    /// La vague d'une mission se joue comme une autre, puis la Capitale paie : une fois, et moins si elle passe.
    #[test]
    fn la_capitale_paie_quand_la_horde_est_passee() {
        let d = donnees();
        for (n, k) in [(4, 1), (0, 400)] {
            let mut e = base(n);
            let (tx, rep) = (e.tx, e.reputation);
            e.vague = Some(Vague {
                ruche: 0,
                arrivee: 10,
                unites: vec![("gru".into(), k)],
                aerienne: false,
                tutoriel: false,
                premiere: false,
                appeau: Some(2),
            });
            let entiere = prime(d, &e);
            arrivee_vague(d, &mut e);
            let x = e.combats[0].defense.clone().unwrap();
            assert_eq!(x.repoussee, n > 0);
            assert_eq!(x.appeau, Some(2));
            let attendu = if n > 0 {
                entiere
            } else {
                (entiere as f64 * d.front.appeau.part_passee).round() as i64
            };
            assert_eq!((x.prime_tx, e.tx - tx), (attendu, attendu));
            assert_eq!(e.reputation - rep, d.front.appeau.reputation);
            assert_eq!(e.nids_reveilles, 1);
        }
    }

    /// La horde d'un nid réveillé contre des défenses de plusieurs tailles, à la part `ratio` : repoussées et dégâts.
    fn mesurer(
        d: &Donnees,
        n: usize,
        (niveau, air): (usize, bool),
        essais: i64,
    ) -> (f64, f64, f64) {
        let mut e = base(n);
        // En pleine montée des nouveaux joueurs (D1368) : elle ne réduit pas ces hordes (D1570).
        e.premiere_horde_le = Some(100 * 86_400 - 3_600);
        let nid = crate::hordes::unites(d, niveau, air);
        let (mut tenues, mut degats, mut force) = (0.0, 0.0, 0.0);
        for k in 0..essais {
            let t = 100 * 86_400 + k * 7_919;
            let h = horde(d, &e, 0, &nid, t, 200);
            let c = chances(d, &e, 0, &h, t + 9_000);
            tenues += c.repoussee_pct;
            degats += c.degats_pct;
            force += crate::hordes::force(d, &h);
        }
        let n = essais as f64;
        (tenues / n, degats / n, force / n)
    }

    /// D1368 : « toujours gérable » : tenue plus d'une fois sur deux dès les tourelles qu'elle demande, et de quoi réparer
    /// dans l'heure quand elle passe.
    #[test]
    fn la_horde_reveillee_reste_gerable() {
        let d = donnees();
        for (tourelles, niveau) in [(d.front.appeau.tourelles_min, 1), (6, 3)] {
            let (tenues, degats, _) = mesurer(d, tourelles, (niveau, false), 6);
            assert!(tenues >= 50.0, "{tourelles} tourelles : {tenues} %");
            assert!(degats <= d.front.hordes.degats_geres_pct);
        }
    }

    #[test]
    #[ignore = "banc de mesure"]
    fn banc_de_l_appeau() {
        for ratio in [65.0, 75.0, 85.0] {
            let mut d = donnees().clone();
            d.front.appeau.chances_visees_pct = ratio;
            for (n, niveau) in [
                (3, 1),
                (3, 10),
                (3, 20),
                (4, 20),
                (6, 20),
                (10, 20),
                (16, 25),
            ] {
                for air in [false, true] {
                    let (t, g, f) = mesurer(&d, n, (niveau, air), 6);
                    println!("visées {ratio} · {n} tourelles, nid {niveau}, air {air} : {t:.0} % repoussées, {g:.2} points, force {f:.1}");
                }
            }
        }
    }
}
