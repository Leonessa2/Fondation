//! Le panneau admin des serveurs d'essai (D830) : quand viennent les prochains événements de la planète, pour
//! pouvoir y sauter et les tester. Tous les événements du jeu sont tirés au sort d'après l'heure (D615) : pour en
//! voir un, on avance l'horloge de la base d'essai jusqu'à lui. Jamais en production (le serveur le garde).

use serde::Serialize;
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;

/// Jusqu'où chercher le prochain événement : 30 jours.
const HORIZON_S: i64 = 30 * 86_400;

/// Un événement à venir (ou en cours) de la planète.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Prochain {
    /// `tempete_solaire`, `blackout`, `saison`, `maree`, ou la sorte d'un danger de la carte (`tempete`, `vers`…).
    pub sorte: String,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fin: Option<i64>,
    /// Il dure déjà.
    pub en_cours: bool,
    /// Un danger de la carte : sa place, et sa distance à la base (unités).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point: Option<Point>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_u: Option<f64>,
}

impl Prochain {
    fn simple(sorte: &str, (debut, fin): (i64, i64), t: i64) -> Prochain {
        Prochain {
            sorte: sorte.to_string(),
            debut,
            fin: Some(fin),
            en_cours: debut <= t && t < fin,
            point: None,
            distance_u: None,
        }
    }
}

/// D1117 (Jonathan, 16/12 : « ajoute une option dans le panneau admin pour changer de ligue ») : pour les essais, la base
/// change de ligue (ou n'en a plus) tout de suite : ni délai de changement, ni niveau de Commandement. Les cadeaux
/// d'adhésion restent une fois par compte et par ligue, comme en jeu.
pub fn changer_ligue(
    d: &Donnees,
    etat: &mut EtatBase,
    ligue: Option<crate::types::Ligue>,
    maintenant: i64,
) {
    etat.ligue = ligue;
    etat.ligue_depuis = maintenant;
    crate::sommeil::appliquer(d, etat);
    let Some(ligue) = ligue else {
        return;
    };
    if etat.cadeaux_ligue.contains(&ligue) {
        return;
    }
    etat.cadeaux_ligue.push(ligue);
    if let Some(fiche) = d.ligue(ligue) {
        for c in &fiche.cadeaux {
            etat.ranger(d, &c.objet, c.quantite);
        }
    }
}

/// D924 : pour les essais, lève les délais de réglage de la base : nappe et part d'eau des lignes de la Centrale (D917),
/// source des lignes de l'Excavation (D838), charge de la Centrale.
pub fn lever_delais(etat: &mut EtatBase) {
    for ligne in &mut etat.centrale.lignes {
        ligne.nappe_fin = 0;
        ligne.abo_eau_fin = 0;
    }
    etat.foreuse.changements.iter_mut().for_each(|fin| *fin = 0);
    etat.centrale.fin_verrou = 0;
}

/// Les prochains événements de la planète après `t` : un par sorte, le plus proche dans le temps (pour un danger
/// de la carte, à égalité, le plus proche de la base).
pub fn prochains(d: &Donnees, etat: &EtatBase, t: i64) -> Vec<Prochain> {
    let mut liste = Vec::new();
    if let Some(p) = crate::dangers::solaires_entre(d, t, t + HORIZON_S)
        .into_iter()
        .find(|&(_, fin)| fin > t)
    {
        liste.push(Prochain::simple("tempete_solaire", p, t));
    }
    let blackout = crate::reseaux::blackout(d, t).or_else(|| {
        crate::reseaux::blackouts_entre(d, t, t + HORIZON_S)
            .into_iter()
            .next()
    });
    if let Some(p) = blackout {
        liste.push(Prochain::simple("blackout", p, t));
    }
    let saison = crate::saisons::fin_saison(t);
    liste.push(Prochain::simple("saison", (saison, saison), t));
    let maree = crate::marees::fin_maree(t);
    liste.push(Prochain::simple("maree", (maree, maree), t));
    // Les dangers de la carte : en cours, ou le premier à naître dans les 3 jours, par sorte.
    let base = etat.position(d);
    let mut dangers: Vec<Prochain> = Vec::new();
    for g in crate::dangers::entre(d, t, t + 3 * 86_400) {
        let distance = crate::trajets::distance(g.point, base);
        let candidat = Prochain {
            sorte: g.sorte.clone(),
            debut: g.debut,
            fin: Some(g.fin),
            en_cours: g.debut <= t && t < g.fin,
            point: Some(g.point),
            distance_u: Some(distance),
        };
        let cle = |p: &Prochain| (p.debut.max(t), p.distance_u.unwrap_or(f64::MAX));
        match dangers.iter_mut().find(|p| p.sorte == g.sorte) {
            Some(p) => {
                let (a, b) = (cle(&candidat), cle(p));
                if a.0 < b.0 || (a.0 == b.0 && a.1 < b.1) {
                    *p = candidat;
                }
            }
            None => dangers.push(candidat),
        }
    }
    dangers.sort_by(|a, b| a.sorte.cmp(&b.sorte));
    liste.extend(dangers);
    liste
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D1117 : le panneau change de ligue tout de suite, sans délai ; les cadeaux d'adhésion une fois par ligue.
    #[test]
    fn le_panneau_change_de_ligue() {
        use crate::types::Ligue;
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        changer_ligue(d, &mut etat, Some(Ligue::Raider), 10);
        assert_eq!((etat.ligue, etat.ligue_depuis), (Some(Ligue::Raider), 10));
        changer_ligue(d, &mut etat, Some(Ligue::Trader), 11);
        changer_ligue(d, &mut etat, None, 12);
        assert_eq!(etat.ligue, None);
        let avant = etat.entrepot.clone();
        changer_ligue(d, &mut etat, Some(Ligue::Raider), 13);
        assert_eq!(etat.entrepot, avant);
        assert_eq!(etat.cadeaux_ligue, [Ligue::Raider, Ligue::Trader]);
    }

    /// D924 : le panneau lève tous les délais de réglage.
    #[test]
    fn le_panneau_leve_les_delais() {
        let mut etat = EtatBase::neuve(0);
        etat.centrale.lignes[0].nappe_fin = 500;
        etat.centrale.lignes[0].abo_eau_fin = 500;
        etat.centrale.fin_verrou = 500;
        etat.foreuse.changements = vec![500, 700];
        lever_delais(&mut etat);
        assert_eq!(etat.centrale.lignes[0].nappe_fin, 0);
        assert_eq!(etat.centrale.lignes[0].abo_eau_fin, 0);
        assert_eq!(etat.centrale.fin_verrou, 0);
        assert!(etat.foreuse.changements.iter().all(|&f| f == 0));
    }

    /// D830 : la saison, la marée, une Tempête solaire et des dangers de la carte sont trouvés, dans l'avenir ou
    /// en cours.
    #[test]
    fn le_panneau_trouve_les_prochains_evenements() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let t = 1_796_700_000;
        let liste = prochains(d, &etat, t);
        for sorte in ["saison", "maree", "tempete_solaire"] {
            let p = liste.iter().find(|p| p.sorte == sorte).expect(sorte);
            assert!(p.en_cours || p.debut > t, "{p:?}");
        }
        assert!(liste.iter().any(|p| p.point.is_some()));
        assert!(liste
            .iter()
            .filter(|p| p.point.is_some())
            .all(|p| p.fin.unwrap() > t));
    }
}
