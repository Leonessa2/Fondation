//! D1431 (Preda, 21/12 : « on va plutôt utiliser les rations comme carburant pour les units » ; remplace D1428) :
//! - en marche au sol, une unité (une escouade de dix Marines) consomme une ration tous les `km` ;
//! - sans ration, elle marche moins vite (`allure_sans_pct`) et son état baisse au kilomètre, jusqu'à `etat_min_pct` ; là,
//!   épuisée, elle se traîne (`allure_epuise_pct`). La marche ne tue pas : à 100 % de dégâts, elle meurt au combat ;
//! - arrêtée, ses dégâts baissent avec le temps, bien plus vite avec des rations ;
//! - à la colonie et près des infrastructures de l'État, elle est soignée, sans ration ;
//! - ses tirs suivent son état.
//!
//! Les unités de l'État gardent leurs blessures d'un combat à l'autre et guérissent au même rythme (`Blessures`).
//! En soute d'un véhicule qui vole, elle ne marche pas. Rien pendant la prise en main.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::{Flotte, Vaisseau};

const RIEN: f64 = 1e-6;

/// La ration entamée d'une unité.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Repas {
    /// Ce que sa ration entamée lui fait encore marcher, en km.
    #[serde(default)]
    pub reste_km: f64,
    /// Elle a marché sans ration (le Canal Radio l'a dit).
    #[serde(default)]
    pub a_jeun: bool,
}

/// Les règles des rations (`[unites.repas]`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRepas {
    pub objet: String,
    pub poids_kg: f64,
    pub achat: f64,
    /// Une ration fait marcher une unité tant de km.
    pub km: f64,
    /// Sans ration, son allure, en % de sa vitesse.
    pub allure_sans_pct: f64,
    /// Sans ration et épuisée (à `etat_min_pct`), son allure.
    pub allure_epuise_pct: f64,
    /// Sans ration, elle perd tant de points d'état par km, jusqu'à ce que son état tombe à `etat_min_pct`.
    pub perte_pct_km: f64,
    pub etat_min_pct: f64,
    /// Arrêtée, elle guérit de tant de points par heure réelle, seule.
    pub repos_pct_h: f64,
    /// Avec des rations ; une ration rend `ration_pct` points.
    pub ration_pct_h: f64,
    pub ration_pct: f64,
    /// Soignée à la colonie ou près d'une infrastructure de l'État, sans ration.
    pub soin_pct_h: f64,
    /// D1433 : les plats de la Cuisine, du moins nourrissant au plus nourrissant (`cuisine::deployer`).
    #[serde(default)]
    pub plats: Vec<Plat>,
}

/// D1433 : un plat de la Cuisine, qui sert de ration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Plat {
    pub objet: String,
    /// Ce qu'il fait marcher une unité, en km.
    pub km: f64,
}

impl ReglesRepas {
    /// Tout ce qui nourrit une unité, et ce que ça lui fait marcher ; le moins nourrissant se mange d'abord.
    pub fn aliments(&self) -> impl Iterator<Item = (&str, f64)> {
        std::iter::once((self.objet.as_str(), self.km))
            .chain(self.plats.iter().map(|p| (p.objet.as_str(), p.km)))
    }
}

/// Les blessures des unités de l'État dans une structure : leur moyenne, au moment du dernier combat.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Blessures {
    pub degats_pct: f64,
    #[ts(type = "number")]
    pub le: i64,
}

impl Blessures {
    /// Leurs dégâts à cet instant : elles sont soignées sur place.
    pub fn a(&self, d: &Donnees, instant: i64) -> f64 {
        let h = (instant - self.le).max(0) as f64 / 3600.0;
        (self.degats_pct - d.flottes.unites.repas.soin_pct_h * h).clamp(0.0, 100.0)
    }
}

/// Ce qu'un combat a coûté aux unités d'une structure : les mortes, et les dégâts des survivantes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pertes {
    pub mortes: usize,
    pub blesses: Option<Blessures>,
}

impl Pertes {
    /// D'après la santé finale (0 à 1) de chacune.
    pub fn compter(sante: &[f64], instant: i64) -> Pertes {
        let vivantes: Vec<f64> = sante.iter().copied().filter(|&h| h > 1e-9).collect();
        let degats: f64 = vivantes.iter().map(|h| 100.0 * (1.0 - h)).sum();
        Pertes {
            mortes: sante.len() - vivantes.len(),
            blesses: (degats > RIEN).then(|| Blessures {
                degats_pct: degats / vivantes.len() as f64,
                le: instant,
            }),
        }
    }
}

/// La force de tir d'une unité suit son état (jamais sous `etat_min_pct`) ; un véhicule garde la sienne.
pub fn force(d: &Donnees, v: &Vaisseau) -> f64 {
    if v.degats_pct <= 0.0 || !v.est_unite(d) {
        return 1.0;
    }
    ((100.0 - v.degats_pct) / 100.0).max(d.flottes.unites.repas.etat_min_pct / 100.0)
}

fn entamee(v: &Vaisseau) -> f64 {
    v.repas.map_or(0.0, |r| r.reste_km)
}

fn unites(d: &Donnees, f: &Flotte) -> Vec<usize> {
    (0..f.vaisseaux.len())
        .filter(|&k| f.vaisseaux[k].est_unite(d))
        .collect()
}

/// Celles qui marchent : les unités d'une flotte qui ne vole pas.
fn marcheurs(d: &Donnees, f: &Flotte) -> Vec<usize> {
    let qui = unites(d, f);
    if qui.is_empty() || f.vaisseaux.iter().any(|v| v.vole(d)) {
        return Vec::new();
    }
    qui
}

fn commune(f: &Flotte) -> bool {
    f.repartir || f.vaisseaux.len() < 2
}

/// Ce qu'elle peut prendre de cet aliment : dans sa flotte, ou dans son sac si « Équilibrer le chargement » est coupé.
fn a_portee(objet: &str, f: &Flotte, k: usize) -> f64 {
    let tout = f.soute.get(objet).copied().unwrap_or(0.0);
    if commune(f) {
        tout
    } else {
        let sienne = f.vaisseaux[k].soute.get(objet).copied().unwrap_or(0.0);
        sienne.min(tout)
    }
}

/// Celles qui n'ont plus de ration entamée en prennent une, si elles peuvent.
fn nourrir(d: &Donnees, f: &mut Flotte, qui: &[usize]) {
    let r = &d.flottes.unites.repas;
    for &k in qui {
        if entamee(&f.vaisseaux[k]) > RIEN {
            continue;
        }
        let Some((objet, km)) = r.aliments().find(|(o, _)| a_portee(o, f, k) >= 1.0 - RIEN) else {
            continue;
        };
        // Dans son sac d'abord ; sinon `ranger` la prend à celui qui en porte.
        for soute in [&mut f.soute, &mut f.vaisseaux[k].soute] {
            if let Some(q) = soute.get_mut(objet) {
                *q -= 1.0;
                if *q <= RIEN {
                    soute.remove(objet);
                }
            }
        }
        f.ranger(d);
        f.vaisseaux[k].repas = Some(Repas {
            reste_km: km,
            a_jeun: false,
        });
    }
}

fn allure_de(r: &ReglesRepas, v: &Vaisseau, nourrie: bool) -> f64 {
    if nourrie {
        1.0
    } else if 100.0 - v.degats_pct > r.etat_min_pct + RIEN {
        r.allure_sans_pct / 100.0
    } else {
        r.allure_epuise_pct / 100.0
    }
}

/// L'allure de chaque membre de la flotte si elle partait maintenant (1 : pleine vitesse ; toujours 1 pour un véhicule).
pub fn allures(d: &Donnees, f: &Flotte) -> Vec<f64> {
    let r = &d.flottes.unites.repas;
    let mut sorties = vec![1.0; f.vaisseaux.len()];
    let entieres = |q: f64| (q + RIEN).floor();
    let mut reste: f64 = r
        .aliments()
        .map(|(o, _)| entieres(f.soute.get(o).copied().unwrap_or(0.0)))
        .sum();
    for k in marcheurs(d, f) {
        let v = &f.vaisseaux[k];
        let mut nourrie = entamee(v) > RIEN;
        if !nourrie {
            let q = if commune(f) {
                reste
            } else {
                r.aliments().map(|(o, _)| entieres(a_portee(o, f, k))).sum()
            };
            nourrie = q >= 1.0 - RIEN;
            if nourrie {
                reste -= 1.0;
            }
        }
        sorties[k] = allure_de(r, v, nourrie);
    }
    sorties
}

/// Marche jusqu'au prochain changement (une ration finie, une unité épuisée), au plus `km` ; rend les km faits.
fn marcher(d: &Donnees, f: &mut Flotte, qui: &[usize], km: f64) -> f64 {
    let r = &d.flottes.unites.repas;
    nourrir(d, f, qui);
    let mut pas = km;
    for &k in qui {
        let v = &f.vaisseaux[k];
        let place = 100.0 - v.degats_pct - r.etat_min_pct;
        if entamee(v) > RIEN {
            pas = pas.min(entamee(v));
        } else if place > RIEN && r.perte_pct_km > 0.0 {
            pas = pas.min(place / r.perte_pct_km);
        }
    }
    for &k in qui {
        let v = &mut f.vaisseaux[k];
        let mut repas = v.repas.unwrap_or_default();
        if repas.reste_km > RIEN {
            repas.reste_km -= pas;
            if repas.reste_km <= RIEN {
                repas.reste_km = 0.0;
            }
        } else {
            let place = (100.0 - v.degats_pct - r.etat_min_pct).max(0.0);
            v.degats_pct += (r.perte_pct_km * pas).min(place);
        }
        v.repas = Some(repas);
    }
    pas
}

/// Les allures du trajet à venir : (fin du morceau, en unités de carte ; vitesse, en unités par seconde). Une flotte sans
/// unité à pied garde la même tout du long.
pub(crate) fn etapes(d: &Donnees, f: &Flotte, tutoriel: u8, longueur: f64) -> Vec<(f64, f64)> {
    let qui = marcheurs(d, f);
    if qui.is_empty() || tutoriel < TUTO_LIBRE {
        return vec![(longueur, f.vitesse_u_s(d, tutoriel))];
    }
    let r = &d.flottes.unites.repas;
    let par_u = d.flottes.regles.km_par_u;
    let mut f = f.clone();
    let mut morceaux: Vec<(f64, f64)> = Vec::new();
    let mut avant = Vec::new();
    let mut x = 0.0;
    loop {
        nourrir(d, &mut f, &qui);
        let ici: Vec<f64> = qui
            .iter()
            .map(|&k| allure_de(r, &f.vaisseaux[k], entamee(&f.vaisseaux[k]) > RIEN))
            .collect();
        if ici != avant {
            morceaux.push((x, f.vitesse_u_s(d, tutoriel)));
            avant = ici;
        }
        x += marcher(d, &mut f, &qui, (longueur - x) * par_u) / par_u;
        let fini = x >= longueur - RIEN;
        if let Some(m) = morceaux.last_mut() {
            m.0 = if fini { longueur } else { x };
        }
        if fini {
            return morceaux;
        }
    }
}

/// Guérit jusqu'au prochain changement, au plus `h` heures ; rend les heures passées.
fn guerir(d: &Donnees, f: &mut Flotte, qui: &[usize], soignees: bool, h: f64) -> f64 {
    let r = &d.flottes.unites.repas;
    let blessees: Vec<usize> = qui
        .iter()
        .copied()
        .filter(|&k| f.vaisseaux[k].degats_pct > 0.0)
        .collect();
    if !soignees {
        nourrir(d, f, &blessees);
    }
    // Ce que la ration entamée rend encore, en points.
    let points = |v: &Vaisseau| entamee(v) / r.km.max(RIEN) * r.ration_pct;
    let rythme = |v: &Vaisseau| {
        if soignees {
            r.soin_pct_h
        } else if entamee(v) > RIEN {
            r.ration_pct_h
        } else {
            r.repos_pct_h
        }
    };
    let mut pas = h;
    for &k in &blessees {
        let v = &f.vaisseaux[k];
        let mut place = v.degats_pct;
        if !soignees && entamee(v) > RIEN {
            place = place.min(points(v));
        }
        pas = pas.min(place / rythme(v).max(RIEN));
    }
    for &k in &blessees {
        let gain = rythme(&f.vaisseaux[k]) * pas;
        let v = &mut f.vaisseaux[k];
        if let Some(repas) = v.repas.as_mut().filter(|x| !soignees && x.reste_km > RIEN) {
            repas.reste_km -= gain / r.ration_pct.max(RIEN) * r.km;
            if repas.reste_km <= RIEN {
                repas.reste_km = 0.0;
            }
        }
        v.degats_pct -= gain;
        if v.degats_pct <= RIEN {
            v.degats_pct = 0.0;
        }
    }
    pas
}

/// Vrai si une unité posée là est soignée : à la colonie, près d'un Superviseur, d'une Métropole, de la Capitale, de
/// l'Iris, d'une infrastructure de la carte (D1435) ou d'un bastion debout.
fn lieu_de_soin(d: &Donnees, etat: &EtatBase, f: &Flotte, t: i64) -> bool {
    if f.saut.is_some() {
        return f.escale(t).is_some();
    }
    // En poste auprès d'une structure ou de la colonie d'un allié (D689, D1122).
    if f.couverture.is_some() {
        return true;
    }
    let ici = f.position_a(t);
    let pres = |p| crate::trajets::distance(ici, p) <= d.flottes.regles.portee_u;
    pres(etat.position(d))
        || crate::superviseurs::structures(d)
            .iter()
            .any(|(_, p)| pres(*p))
        || pres(crate::infrastructures::point_iris(d))
        || d.capitale
            .mines
            .iter()
            .filter_map(|m| crate::infrastructures::point_mine(d, m))
            .any(pres)
        || d.carte.bastions.iter().enumerate().any(|(n, b)| {
            pres(b.point) && etat.bastions.get(&n).is_none_or(|b| b.tombe_le.is_none())
        })
}

/// Les unités du joueur marchent, ou guérissent, de `depuis` à `t`.
pub fn avancer(d: &Donnees, etat: &mut EtatBase, depuis: i64, t: i64) {
    if etat.tutoriel < TUTO_LIBRE {
        return;
    }
    let r = &d.flottes.unites.repas;
    let heures = |de: i64| (t - de).max(0) as f64 / 3600.0;
    // Rangées au Spatioport, elles sont soignées à la colonie.
    for v in &mut etat.hangar {
        if v.degats_pct > 0.0 && v.est_unite(d) {
            v.degats_pct = (v.degats_pct - r.soin_pct_h * heures(depuis)).max(0.0);
        }
    }
    let mut affamees = Vec::new();
    for n in 0..etat.flottes.len() {
        let qui = unites(d, &etat.flottes[n]);
        if qui.is_empty() {
            continue;
        }
        let f = &mut etat.flottes[n];
        let mut repos = Some(depuis);
        if let Some(trajet) = f.trajet.as_mut() {
            let fait = trajet.parcouru(t as f64);
            let mut km = (fait - trajet.marche_u).max(0.0) * d.flottes.regles.km_par_u;
            trajet.marche_u = trajet.marche_u.max(fait);
            repos = trajet
                .fin()
                .filter(|&fin| fin <= t)
                .map(|fin| fin.max(depuis));
            let marchent = marcheurs(d, f);
            let mut sans = 0;
            while km > RIEN && !marchent.is_empty() {
                nourrir(d, f, &marchent);
                for &k in &marchent {
                    let repas = f.vaisseaux[k].repas.get_or_insert_with(Repas::default);
                    if repas.reste_km <= RIEN && !repas.a_jeun {
                        repas.a_jeun = true;
                        sans += 1;
                    }
                }
                km -= marcher(d, f, &marchent, km);
            }
            if sans > 0 {
                affamees.push((n, sans));
            }
        }
        let Some(de) = repos else { continue };
        let mut h = heures(de);
        let blessee = |f: &Flotte| qui.iter().any(|&k| f.vaisseaux[k].degats_pct > 0.0);
        if h <= 0.0 || !blessee(&etat.flottes[n]) {
            continue;
        }
        let soignees = lieu_de_soin(d, etat, &etat.flottes[n], t);
        let f = &mut etat.flottes[n];
        while h > 1e-9 && blessee(f) {
            h -= guerir(d, f, &qui, soignees, h);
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
    use crate::donnees::Point;
    use crate::flottes::{preparer, ESCOUADE};
    use crate::trajets::distance;

    /// Une flotte de `n` escouades prêtes à marcher, à la base (ou loin de tout), avec tant de rations.
    fn base(n: usize, rations: f64, a_la_base: bool) -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        let ici = etat.position(d);
        let mut f = Flotte::vide(ici);
        for _ in 0..n {
            f.vaisseaux.push(Vaisseau::d_usine(d, ESCOUADE));
        }
        if rations > 0.0 {
            f.soute.insert("ration".into(), rations);
            f.ranger(d);
        }
        etat.flottes = vec![f];
        if !a_la_base {
            let mut f = etat.flottes[0].clone();
            let loin = (0..400)
                .map(|i| {
                    [
                        ici[0] + 10.0 * f64::from(i % 20),
                        ici[1] + 10.0 * f64::from(i / 20),
                    ]
                })
                .find(|&p| {
                    f.position = p;
                    !lieu_de_soin(d, &etat, &f, 0)
                });
            etat.flottes[0].position = loin.unwrap();
        }
        etat
    }

    fn etats(e: &EtatBase) -> Vec<f64> {
        let v = &e.flottes[0].vaisseaux;
        v.iter().map(|v| v.degats_pct).collect()
    }

    /// Les trois allures d'un long trajet : pleine vitesse, sans ration, épuisée ; l'état s'arrête au plancher.
    #[test]
    fn trois_allures_au_fil_du_trajet() {
        let d = donnees();
        let r = &d.flottes.unites.repas;
        let par_u = d.flottes.regles.km_par_u;
        let etat = base(1, 2.0, true);
        let long = 400.0 / par_u;
        let e = etapes(d, &etat.flottes[0], TUTO_LIBRE, long);
        assert_eq!(e.len(), 3, "{e:?}");
        let plein = 2.0 * r.km;
        let tient = plein + (100.0 - r.etat_min_pct) / r.perte_pct_km;
        assert!((e[0].0 * par_u - plein).abs() < 1e-6);
        assert!((e[1].0 * par_u - tient).abs() < 1e-6);
        assert_eq!(e[2].0, long);
        assert!((e[1].1 / e[0].1 - r.allure_sans_pct / 100.0).abs() < 0.03);
        assert!((e[2].1 / e[0].1 - r.allure_epuise_pct / 100.0).abs() < 0.03);
    }

    fn superviseur_loin(d: &Donnees, ici: Point) -> Point {
        let mut s: Vec<Point> = d.carte.superviseurs.clone();
        s.sort_by(|a, b| distance(ici, *a).total_cmp(&distance(ici, *b)));
        s[2.min(s.len() - 1)]
    }

    /// Sur la carte : elle part même sans ration, arrive plus tard, abîmée ; d'un coup ou en cent fois, pareil.
    #[test]
    fn sans_ration_elle_part_quand_meme() {
        let d = donnees();
        let aller = |rations: f64| {
            let mut etat = base(3, rations, true);
            let but = superviseur_loin(d, etat.flottes[0].position);
            let t = preparer(d, &etat, 0, but, 0).expect("elle part");
            let fin = t.arrivee;
            etat.flottes[0].partir(t, 0);
            (etat, fin)
        };
        let (mut un, fin) = aller(0.0);
        let (_, nourrie) = aller(60.0);
        assert!(fin > nourrie, "{fin} {nourrie}");
        let mut cent = un.clone();
        avancer(d, &mut un, 0, fin);
        for i in 0..100 {
            avancer(d, &mut cent, fin * i / 100, fin * (i + 1) / 100);
        }
        assert!(etats(&un)[0] > 0.0);
        assert!(etats(&un)[0] <= 100.0 - d.flottes.unites.repas.etat_min_pct + 1e-9);
        for (a, b) in etats(&un).iter().zip(etats(&cent)) {
            assert!((a - b).abs() < 1e-3, "{a} {b}");
        }
        for e in [&un, &cent] {
            let dits = e
                .journal
                .iter()
                .filter(|e| matches!(e.quoi, crate::journal::Evenement::Affamees { .. }));
            assert_eq!(dits.count(), 1);
        }
    }

    /// Chacune son sac si « Équilibrer le chargement » est coupé : celle qui a des rations garde son état.
    #[test]
    fn chacune_son_sac_si_l_equilibre_est_coupe() {
        let d = donnees();
        let mut etat = base(2, 0.0, false);
        let f = &mut etat.flottes[0];
        f.vaisseaux[1].soute.insert("ration".into(), 1.0);
        f.soute.insert("ration".into(), 1.0);
        f.repartir = false;
        let mut reste = 30.0;
        while reste > RIEN {
            reste -= marcher(d, f, &[0, 1], reste);
        }
        assert!(f.vaisseaux[0].degats_pct > 0.0);
        assert_eq!(f.vaisseaux[1].degats_pct, 0.0);
        let km = d.flottes.unites.repas.km;
        assert!(f.soute.is_empty() && (entamee(&f.vaisseaux[1]) - (km - 30.0)).abs() < 1e-6);
    }

    /// Blessée : elle guérit seule, bien plus vite avec des rations, et mieux encore là où on la soigne.
    #[test]
    fn elle_guerit_seule_nourrie_ou_soignee() {
        let d = donnees();
        let r = &d.flottes.unites.repas;
        let apres = |rations: f64, a_la_base: bool| {
            let mut etat = base(1, rations, a_la_base);
            etat.flottes[0].vaisseaux[0].degats_pct = 60.0;
            avancer(d, &mut etat, 0, 4 * 3600);
            let q = etat.flottes[0].soute.get("ration").copied().unwrap_or(0.0);
            (etats(&etat)[0], q)
        };
        assert!((apres(0.0, false).0 - (60.0 - 4.0 * r.repos_pct_h)).abs() < 1e-6);
        let (nourrie, q) = apres(10.0, false);
        assert!((nourrie - (60.0 - 4.0 * r.ration_pct_h)).abs() < 1e-6);
        assert_eq!(q, 10.0 - (4.0 * r.ration_pct_h / r.ration_pct).ceil());
        let (soignee, q) = apres(10.0, true);
        assert!((soignee - (60.0 - 4.0 * r.soin_pct_h)).abs() < 1e-6);
        assert_eq!(q, 10.0, "les soins ne coûtent pas de ration");
        assert!(r.repos_pct_h * 4.0 <= r.ration_pct_h && r.ration_pct_h < r.soin_pct_h);
    }

    /// Ses tirs suivent son état ; un véhicule garde sa force.
    #[test]
    fn ses_tirs_suivent_son_etat() {
        let d = donnees();
        let mut v = Vaisseau::d_usine(d, ESCOUADE);
        assert_eq!(force(d, &v), 1.0);
        v.degats_pct = 40.0;
        assert!((force(d, &v) - 0.6).abs() < 1e-9);
        let mut c = Vaisseau::d_usine(d, "cuirasse");
        c.degats_pct = 40.0;
        assert_eq!(force(d, &c), 1.0);
    }

    /// Les unités de l'État : les mortes comptées à part, les autres guérissent au rythme des soins.
    #[test]
    fn les_unites_de_l_etat_gardent_leurs_blessures() {
        let d = donnees();
        let p = Pertes::compter(&[0.0, 0.5, 1.0], 100);
        assert_eq!(p.mortes, 1);
        let b = p.blesses.unwrap();
        assert!((b.a(d, 100) - 25.0).abs() < 1e-9);
        let h = d.flottes.unites.repas.soin_pct_h;
        assert!((b.a(d, 3_700) - (25.0 - h)).abs() < 1e-9);
        assert_eq!(b.a(d, 100 + 86_400), 0.0);
        assert_eq!(Pertes::compter(&[1.0, 1.0], 0), Pertes::default());
    }
}
