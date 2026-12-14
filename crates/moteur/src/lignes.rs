//! D953 : les lignes des Superviseurs (cadre D948, Jonathan, 12/12) : « le bon fonctionnement des lignes dépend de
//! l'état du Superviseur : à 75 % de dégâts, aucune ligne de ce Superviseur ne peut être utilisée ; à 0 % de dégâts,
//! fonctionnement normal, donc 10 lignes pour un niveau 10. Les autres planètes peuvent saboter la logistique en
//! s'en prenant aux Superviseurs. Un Superviseur ne peut pas être détruit. » Et (D948) : « un Superviseur de niveau N
//! fait passer N trains à la fois, dont 2 réservés à la Capitale, que les joueurs prennent quand elle n'en a pas
//! besoin ; un train de plus attend » ; « le livreur paie chaque Superviseur utilisé, ou a un abonnement ; le Logistic
//! qui expédie ses propres marchandises paie chaque tronçon avec une réduction ; la Capitale et le service public ne
//! paient pas ».
//!
//! Le niveau d'un Superviseur est celui de sa Gare (le chantier `superviseur_gare` de sa région, D937). Un train va de
//! gare en gare par les Superviseurs, chaque tronçon long d'au plus `portee_u` ; il évite ceux qui n'ont plus de ligne
//! ouverte. Il occupe une ligne de chaque Superviseur de sa route, de son chargement à son arrivée.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::trajets::distance;

/// Les règles des lignes (bloc `[lignes]` de `ligues.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesLignes {
    /// Les lignes d'un Superviseur : `base` + `par_niveau` × le niveau de sa Gare.
    pub lignes_base: u32,
    pub lignes_par_niveau: u32,
    /// À tant de dégâts (%), plus aucune ligne.
    pub coupure_degats_pct: f64,
    /// Celles que la Capitale garde pour ses trains (prises par les joueurs quand elle n'en a pas besoin).
    pub lignes_capitale: u32,
    /// Le plus long tronçon entre deux gares.
    pub portee_u: f64,
    /// Le péage d'un Superviseur traversé.
    #[ts(type = "number")]
    pub peage_tx: i64,
    /// La réduction du Logistic qui porte ses propres colis, en %.
    pub reduction_pct: f64,
    /// L'abonnement : plus de péage pendant `abonnement_jours` jours réels.
    #[ts(type = "number")]
    pub abonnement_tx: i64,
    pub abonnement_jours: f64,
}

/// Le niveau d'un Superviseur : celui de la Gare de sa région.
pub fn niveau(d: &Donnees, niveaux: &crate::batiments_etat::Niveaux, rang: usize) -> u32 {
    let region = crate::regions::du_superviseur(d, rang).unwrap_or_default();
    crate::batiments_etat::projets(d, niveaux, crate::batiments_etat::GARE, &region)
}

/// Ses lignes, en état.
pub fn totales(r: &ReglesLignes, niveau: u32) -> u32 {
    r.lignes_base + r.lignes_par_niveau * niveau
}

/// Ses lignes ouvertes à cet état (%, 100 : neuf) : toutes à 0 % de dégâts, aucune à `coupure_degats_pct`, entre
/// les deux en proportion (arrondi en dessous).
pub fn ouvertes(r: &ReglesLignes, totales: u32, pct: f64) -> u32 {
    if pct <= 0.0 {
        return 0;
    }
    let degats = (100.0 - pct).clamp(0.0, 100.0);
    let part = (1.0 - degats / r.coupure_degats_pct.max(1e-9)).clamp(0.0, 1.0);
    (f64::from(totales) * part + 1e-9).floor() as u32
}

/// D954 : un Superviseur à ce niveau et à cet état (%) n'a plus aucune ligne : les trains de la Capitale non plus n'y
/// passent pas.
pub fn coupe(r: &ReglesLignes, niveau: u32, pct: f64) -> bool {
    ouvertes(r, totales(r, niveau), pct) == 0
}

/// D954 (D948 : « la Capitale a ses propres trains pour ravitailler ses bastions ») : ses trains sont les lots de
/// l'acheminement (D864) en route à l'instant `t` ; chacun occupe une ligne du Superviseur qu'il quitte et de celui
/// qu'il rejoint. Rend, par rang, les lignes qu'ils y prennent.
pub fn trains_capitale(
    log: &crate::logistique::Logistique,
    t: i64,
) -> std::collections::BTreeMap<usize, u32> {
    let mut prises = std::collections::BTreeMap::new();
    for lot in log.lots.iter().filter(|l| l.fini_le.is_some_and(|f| f > t)) {
        for noeud in std::iter::once(&lot.noeud).chain(lot.vers.as_ref()) {
            if let Some(k) = crate::superviseurs::rang_vise(noeud) {
                *prises.entry(k).or_insert(0) += 1;
            }
        }
    }
    prises
}

/// Celles que les joueurs peuvent prendre, quand la Capitale en occupe `capitale` (au plus sa réserve).
pub fn pour_joueurs(r: &ReglesLignes, ouvertes: u32, capitale: u32) -> u32 {
    ouvertes.saturating_sub(capitale.min(r.lignes_capitale))
}

/// La route d'un train de la gare `de` à la gare `vers` : les Superviseurs traversés (par rang, dans l'ordre, gares de
/// départ et d'arrivée comprises si ce sont des Superviseurs), par le plus court chemin de tronçons d'au plus
/// `portee_u`, sans passer par un Superviseur fermé (`ouvert(rang)` faux). Aucune : la ligne est coupée.
pub fn route(
    d: &Donnees,
    r: &ReglesLignes,
    de: &str,
    vers: &str,
    ouvert: &dyn Fn(usize) -> bool,
) -> Option<Vec<usize>> {
    let pa = crate::fret::point(d, de)?;
    let pb = crate::fret::point(d, vers)?;
    let rang = |g: &str| crate::superviseurs::rang_vise(g);
    // Les nœuds : 0 = départ, 1 = arrivée, puis les Superviseurs ouverts.
    let mut noeuds: Vec<(Option<usize>, Point)> = vec![(rang(de), pa), (rang(vers), pb)];
    for (k, &p) in d.carte.superviseurs.iter().enumerate() {
        if Some(k) != rang(de) && Some(k) != rang(vers) && ouvert(k) {
            noeuds.push((Some(k), p));
        }
    }
    for &(k, _) in &noeuds[..2] {
        if k.is_some_and(|k| !ouvert(k)) {
            return None;
        }
    }
    // Dijkstra, sur un petit graphe (les Superviseurs d'une planète).
    let n = noeuds.len();
    let mut dist = vec![f64::INFINITY; n];
    let mut avant = vec![usize::MAX; n];
    let mut fait = vec![false; n];
    dist[0] = 0.0;
    loop {
        let u = (0..n)
            .filter(|&i| !fait[i] && dist[i].is_finite())
            .min_by(|&a, &b| dist[a].total_cmp(&dist[b]))?;
        if u == 1 {
            break;
        }
        fait[u] = true;
        for v in 0..n {
            let l = distance(noeuds[u].1, noeuds[v].1);
            if !fait[v] && l <= r.portee_u && dist[u] + l < dist[v] {
                dist[v] = dist[u] + l;
                avant[v] = u;
            }
        }
    }
    let mut chemin = vec![1];
    while let Some(&u) = chemin.last() {
        if u == 0 {
            break;
        }
        chemin.push(avant[u]);
    }
    chemin.reverse();
    Some(chemin.into_iter().filter_map(|i| noeuds[i].0).collect())
}

/// Le premier instant, pas avant `pas_avant`, où un train qui occupe sa route pendant `duree` secondes trouve une ligne
/// libre à chaque Superviseur de sa route. `occupees` : les trains déjà en route (Superviseur, début, fin).
pub fn premier_depart(
    pas_avant: i64,
    duree: i64,
    route: &[usize],
    occupees: &[(usize, i64, i64)],
    places: &dyn Fn(usize) -> u32,
) -> i64 {
    let libre = |t: i64| {
        route.iter().all(|&s| {
            let pris = occupees
                .iter()
                .filter(|&&(k, debut, fin)| k == s && debut < t + duree && t < fin)
                .count();
            (pris as u32) < places(s)
        })
    };
    let mut essais: Vec<i64> = std::iter::once(pas_avant)
        .chain(
            occupees
                .iter()
                .map(|&(_, _, fin)| fin)
                .filter(|&f| f > pas_avant),
        )
        .collect();
    essais.sort_unstable();
    essais.dedup();
    essais
        .into_iter()
        .find(|&t| libre(t))
        // Toutes les lignes sont prises jusqu'à la fin des trains connus : après le dernier.
        .unwrap_or_else(|| {
            occupees
                .iter()
                .map(|o| o.2)
                .max()
                .unwrap_or(pas_avant)
                .max(pas_avant)
        })
}

/// Le péage d'une route : chaque Superviseur traversé, rien pour un abonné ; le Logistic qui porte son propre colis a sa
/// réduction.
pub fn peage(r: &ReglesLignes, route: &[usize], abonne: bool, propre: bool) -> i64 {
    if abonne {
        return 0;
    }
    let plein = r.peage_tx * route.len() as i64;
    if propre {
        (plein as f64 * (1.0 - r.reduction_pct / 100.0)).round() as i64
    } else {
        plein
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn les_lignes_selon_les_degats() {
        let d = donnees();
        let r = &d.ligues.lignes;
        let n = totales(r, 3);
        assert_eq!(n, r.lignes_base + 3 * r.lignes_par_niveau);
        assert_eq!(ouvertes(r, n, 100.0), n);
        // À 75 % de dégâts (25 % d'état), plus rien ; ni au-delà, ni en panne.
        assert_eq!(ouvertes(r, n, 100.0 - r.coupure_degats_pct), 0);
        assert_eq!(ouvertes(r, n, 10.0), 0);
        assert_eq!(ouvertes(r, n, 0.0), 0);
        // Entre les deux, en proportion.
        let moitie = ouvertes(r, 10, 100.0 - r.coupure_degats_pct / 2.0);
        assert_eq!(moitie, 5);
        // La Capitale garde sa réserve quand elle s'en sert.
        assert_eq!(pour_joueurs(r, 10, 0), 10);
        assert_eq!(pour_joueurs(r, 10, 5), 10 - r.lignes_capitale);
        assert_eq!(pour_joueurs(r, 1, 5), 0);
    }

    #[test]
    fn la_route_evite_les_superviseurs_coupes() {
        let d = donnees();
        let r = &d.ligues.lignes;
        let gares = crate::fret::gares(d);
        // Deux Superviseurs éloignés.
        let (de, vers) = (
            crate::superviseurs::cible(0),
            crate::superviseurs::cible(d.carte.superviseurs.len() - 1),
        );
        let tout = route(d, r, &de, &vers, &|_| true).expect("une route");
        assert_eq!(tout.first(), Some(&0));
        assert_eq!(tout.last(), Some(&(d.carte.superviseurs.len() - 1)));
        assert!(tout.len() >= 2);
        // Chaque tronçon tient dans la portée.
        for paire in tout.windows(2) {
            let (a, b) = (
                d.carte.superviseurs[paire[0]],
                d.carte.superviseurs[paire[1]],
            );
            assert!(distance(a, b) <= r.portee_u + 1e-6);
        }
        // Un Superviseur du milieu coupé : une autre route, sans lui.
        if tout.len() > 2 {
            let coupe = tout[1];
            let autre = route(d, r, &de, &vers, &|k| k != coupe).expect("un détour");
            assert!(!autre.contains(&coupe));
        }
        // La gare de départ coupée : pas de route.
        assert!(route(d, r, &de, &vers, &|k| k != 0).is_none());
        // Tout coupé sauf les deux bouts, trop loin l'un de l'autre : pas de route.
        let (a, b) = (
            d.carte.superviseurs[0],
            d.carte.superviseurs[d.carte.superviseurs.len() - 1],
        );
        if distance(a, b) > r.portee_u {
            let bouts = d.carte.superviseurs.len() - 1;
            assert!(route(d, r, &de, &vers, &|k| k == 0 || k == bouts).is_none());
        }
        // Toutes les gares sont reliées quand tout est ouvert.
        for (g, _) in &gares {
            assert!(route(d, r, &gares[0].0, g, &|_| true).is_some(), "{g}");
        }
    }

    /// D954 : les lots en route de la Capitale prennent une ligne à chaque Superviseur de leur étape.
    #[test]
    fn les_trains_de_la_capitale() {
        let d = donnees();
        let r = &d.ligues.lignes;
        let mut log = crate::logistique::Logistique::default();
        log.deposer("superviseur:2".into(), 0, 100.0, 0.0, 0.0, None, 0);
        log.deposer("capitale".into(), 0, 100.0, 0.0, 0.0, None, 0);
        log.deposer("superviseur:2".into(), 0, 100.0, 0.0, 0.0, None, 0);
        log.lots[0].vers = Some("superviseur:5".into());
        log.lots[0].fini_le = Some(500);
        log.lots[1].vers = Some("metropole:hautbourg".into());
        log.lots[1].fini_le = Some(500);
        // Le troisième attend au Superviseur 2 : il ne roule pas.
        let prises = trains_capitale(&log, 100);
        assert_eq!(prises.get(&2), Some(&1));
        assert_eq!(prises.get(&5), Some(&1));
        assert_eq!(prises.len(), 2);
        assert!(trains_capitale(&log, 500).is_empty());
        // Sa réserve prise, les joueurs ont moins de lignes.
        assert_eq!(pour_joueurs(r, 6, prises[&2]), 5);
        assert!(coupe(r, 0, 100.0 - r.coupure_degats_pct));
        assert!(!coupe(r, 0, 100.0));
    }

    /// D958 : un lot pillé en route disparaît à la rencontre : le bastion ne le reçoit pas.
    #[test]
    fn un_lot_pille_n_arrive_pas() {
        let d = donnees();
        let r = &d.front.logistique;
        let mut log = crate::logistique::Logistique::neuve(r, 0);
        log.prochain_envoi = i64::MAX / 4;
        log.deposer("superviseur:0".into(), 0, 100.0, 0.0, 0.0, None, 0);
        log.deposer("superviseur:0".into(), 0, 100.0, 0.0, 0.0, None, 0);
        log.lots[0].pille_le = Some(5);
        let arrivees =
            crate::logistique::avancer(d, r, &mut log, 100_000, &|_, _| false, &|_| Vec::new());
        assert_eq!(arrivees.len(), 1);
        assert!(log.lots.is_empty());
        // Le train d'un lot en route : sa ligne, ses tourelles, ce qu'il porte.
        let mut lot = crate::logistique::Logistique::default();
        lot.deposer("superviseur:0".into(), 0, 80.0, 20.0, 3.0, None, 0);
        lot.lots[0].vers = Some("superviseur:1".into());
        lot.lots[0].fini_le = Some(1_000);
        let (train, contenu) = crate::pillages::train_capitale(d, &lot.lots[0]).unwrap();
        assert_eq!(train.arrivee, 1_000);
        // D961 : l'étape dure le temps d'un train entre les deux Superviseurs, au moins le relais.
        let duree =
            crate::fret::duree_points_s(d, d.carte.superviseurs[0], d.carte.superviseurs[1])
                .max(r.relais_s);
        assert_eq!(train.depart, 1_000 - duree);
        assert!(duree >= r.relais_s);
        assert_eq!(train.tourelles, d.ligues.train.capitale_tourelles);
        assert_eq!(contenu["munitions"], 80.0);
        assert_eq!(contenu["plaque"], 3.0);
    }

    #[test]
    fn un_train_de_trop_attend_une_ligne() {
        // Le Superviseur 4 n'a qu'une ligne, prise de 100 à 200.
        let occupees = [(4, 100, 200), (7, 0, 1_000)];
        let places = |s: usize| if s == 4 { 1 } else { 5 };
        assert_eq!(premier_depart(50, 30, &[4], &occupees, &places), 50);
        assert_eq!(premier_depart(50, 80, &[4], &occupees, &places), 200);
        assert_eq!(premier_depart(150, 10, &[3, 4], &occupees, &places), 200);
        assert_eq!(premier_depart(150, 10, &[7], &occupees, &places), 150);
    }

    #[test]
    fn le_peage() {
        let d = donnees();
        let r = &d.ligues.lignes;
        assert_eq!(peage(r, &[1, 2, 3], false, false), 3 * r.peage_tx);
        assert_eq!(peage(r, &[1, 2, 3], true, false), 0);
        assert!(peage(r, &[1, 2, 3], false, true) < 3 * r.peage_tx);
    }
}
