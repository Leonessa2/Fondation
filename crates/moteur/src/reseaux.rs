//! Les réseaux de la Capitale (D697) : électricité, eau et gaz de ville, par abonnement à la semaine.
//! Le confort contre la marge (idée principale du jeu) : brancher sa Centrale au réseau évite d'acheter
//! des pièces et du combustible, mais revient plus cher que de produire soi-même. L'abonnement se
//! range parmi les contrats (`contrats`, clé `reseau_<id>`) ; prolonger ajoute une semaine.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::energie::Reseaux;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::Piece;

pub const SEMAINE_S: i64 = 7 * 86_400;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheReseau {
    pub id: String,
    /// Le prix fixe d'une semaine, en TX.
    #[ts(type = "number")]
    pub tx_semaine: i64,
    /// En plus, par t/h de chaudières installées (le gaz).
    #[serde(default)]
    pub tx_par_th: f64,
    /// L'électricité livrée à la base, en MW.
    #[serde(default)]
    pub mw: f64,
    /// L'eau ajoutée à l'étage des pompes de chaque ligne, en m³/h.
    #[serde(default)]
    pub m3h_par_ligne: f64,
}

/// Le Blackout (BIBLE §14, D811) : un jour sur quelques-uns, les structures énergétiques de la Capitale
/// tombent quelques heures.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBlackout {
    pub chance_pct: f64,
    #[ts(type = "number")]
    pub duree_s: i64,
}

/// Le Blackout du jour `jour` (jours depuis l'origine, temps universel) sur la planète, s'il y en a un :
/// (début, fin).
fn blackout_du_jour(d: &Donnees, jour: i64) -> Option<(i64, i64)> {
    let r = &d.capitale.blackout;
    let cle = format!("blackout-{}", d.planete);
    if crate::flottes::tirage(jour, &cle, 0) >= r.chance_pct {
        return None;
    }
    let debut = jour * 86_400 + (crate::flottes::tirage(jour, &cle, 1) / 100.0 * 86_400.0) as i64;
    Some((debut, debut + r.duree_s))
}

/// Le Blackout en cours à l'instant `t` : (début, fin).
pub fn blackout(d: &Donnees, t: i64) -> Option<(i64, i64)> {
    let jour = t.div_euclid(86_400);
    let plus_long = d.capitale.blackout.duree_s.div_euclid(86_400) + 1;
    (jour - plus_long..=jour)
        .rev()
        .filter_map(|j| blackout_du_jour(d, j))
        .find(|&(debut, fin)| debut <= t && t < fin)
}

/// Les Blackouts qui commencent dans (`de`, `a`].
pub fn blackouts_entre(d: &Donnees, de: i64, a: i64) -> Vec<(i64, i64)> {
    (de.div_euclid(86_400)..=a.div_euclid(86_400))
        .filter_map(|j| blackout_du_jour(d, j))
        .filter(|&(debut, _)| debut > de && debut <= a)
        .collect()
}

/// La clé de l'abonnement parmi les contrats.
pub fn cle(id: &str) -> String {
    format!("reseau_{id}")
}

/// Vrai si l'abonnement à ce réseau court à cet instant.
pub fn actif(etat: &EtatBase, id: &str, instant: i64) -> bool {
    etat.tutoriel >= TUTO_LIBRE && etat.contrat_actif(&cle(id), instant)
}

/// La capacité des chaudières installées, en t/h (celles d'origine comprises).
pub fn chaudieres_th(d: &Donnees, etat: &EtatBase) -> f64 {
    etat.centrale
        .lignes
        .iter()
        .flat_map(|l| l.pieces(Piece::Chaudiere))
        .filter_map(|g| d.centrale.generations.get(g as usize))
        .map(|g| g.chaudiere_th)
        .sum()
}

/// Le prix d'une semaine de ce réseau pour cette base.
pub fn prix(d: &Donnees, etat: &EtatBase, fiche: &FicheReseau) -> i64 {
    fiche.tx_semaine + (fiche.tx_par_th * chaudieres_th(d, etat)).round() as i64
}

/// S'abonner, ou prolonger d'une semaine.
pub fn abonner(d: &Donnees, etat: &mut EtatBase, id: &str, maintenant: i64) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let fiche = d
        .capitale
        .reseaux
        .iter()
        .find(|r| r.id == id)
        .ok_or(Refus::DemandeInvalide)?;
    let prix = prix(d, etat, fiche);
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= prix;
    let fin = etat
        .contrats
        .get(&cle(id))
        .copied()
        .unwrap_or(0)
        .max(maintenant);
    etat.contrats.insert(cle(id), fin + SEMAINE_S);
    Ok(())
}

/// Ce que les réseaux apportent à la Centrale à cet instant. Pendant un Blackout (D811), ni
/// électricité ni gaz.
pub fn branches(d: &Donnees, etat: &EtatBase, instant: i64) -> Reseaux {
    let mut r = Reseaux::default();
    let coupe = blackout(d, instant).is_some();
    for fiche in &d.capitale.reseaux {
        if !actif(etat, &fiche.id, instant) || (coupe && fiche.id != "eau") {
            continue;
        }
        match fiche.id.as_str() {
            "electricite" => r.mw += fiche.mw,
            "eau" => r.eau_m3h_par_ligne += fiche.m3h_par_ligne,
            "gaz" => r.gaz = true,
            _ => {}
        }
    }
    r
}

/// Les fins d'abonnement à venir, et le début ou la fin du Blackout pour un abonné (D811), pour que le
/// temps s'y arrête.
pub fn fins(d: &Donnees, etat: &EtatBase) -> Vec<i64> {
    let mut fins: Vec<i64> = d
        .capitale
        .reseaux
        .iter()
        .filter_map(|r| etat.contrats.get(&cle(&r.id)).copied())
        .filter(|&fin| fin > etat.calcule_le)
        .collect();
    let t = etat.calcule_le;
    if actif(etat, "electricite", t) || actif(etat, "gaz", t) {
        if let Some((_, fin)) = blackout(d, t) {
            fins.push(fin);
        }
        fins.extend(
            blackouts_entre(d, t, t + 86_400)
                .into_iter()
                .map(|(debut, _)| debut),
        );
    }
    fins
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::TUTO_FINI;
    use crate::types::Combustible;

    /// D811 : le Blackout coupe l'électricité et le gaz, pas l'eau ; le même pour toute la planète.
    #[test]
    fn le_blackout_coupe_le_courant() {
        let d = donnees();
        let (debut, fin) = (0..400)
            .find_map(|j| blackout_du_jour(d, j))
            .expect("un blackout en 400 jours");
        assert_eq!(fin - debut, d.capitale.blackout.duree_s);
        assert_eq!(blackout(d, debut), Some((debut, fin)));
        assert_eq!(blackout(d, fin - 1), Some((debut, fin)));
        assert_ne!(blackout(d, fin), Some((debut, fin)));
        assert_eq!(blackouts_entre(d, debut - 1, debut), vec![(debut, fin)]);
        // Environ chance_pct jours sur 100.
        let n = (0..1000).filter_map(|j| blackout_du_jour(d, j)).count();
        assert!((60..=200).contains(&n), "{n}");
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_FINI;
        for id in ["electricite", "eau", "gaz"] {
            etat.contrats.insert(cle(id), fin + 1);
        }
        let r = branches(d, &etat, debut);
        assert_eq!(r.mw, 0.0);
        assert!(!r.gaz);
        assert!(r.eau_m3h_par_ligne > 0.0);
        assert!(branches(d, &etat, fin).mw > 0.0);
    }

    /// D697 : brancher la base au réseau soulage la Centrale ; produire soi-même reste moins cher.
    #[test]
    fn les_reseaux_de_la_capitale() {
        let d = donnees();
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_FINI;
        let avant = crate::bilan::calculer_avec(d, &etat);
        etat.tx = 100_000;
        abonner(d, &mut etat, "electricite", 0).unwrap();
        assert_eq!(etat.tx, 100_000 - 1500);
        assert_eq!(etat.contrats[&cle("electricite")], SEMAINE_S);
        let apres = crate::bilan::calculer_avec(d, &etat);
        assert_eq!(apres.reseau_mw, 20.0);
        assert!(apres.alimentation >= avant.alimentation);
        // Prolonger ajoute une semaine.
        abonner(d, &mut etat, "electricite", 10).unwrap();
        assert_eq!(etat.contrats[&cle("electricite")], 2 * SEMAINE_S);
        // L'abonnement fini, plus de réseau.
        etat.calcule_le = 2 * SEMAINE_S + 1;
        assert_eq!(crate::bilan::calculer_avec(d, &etat).reseau_mw, 0.0);
        assert_eq!(
            abonner(d, &mut etat, "inconnu", 0),
            Err(Refus::DemandeInvalide)
        );
        etat.tx = 0;
        assert_eq!(abonner(d, &mut etat, "eau", 0), Err(Refus::TxInsuffisants));
    }

    /// D697 : le gaz de ville fait tourner les chaudières sans stock, et ne se retire pas du stock.
    #[test]
    fn le_gaz_de_ville() {
        let d = donnees();
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_FINI;
        etat.centrale.stock.clear();
        etat.centrale.priorites = vec![Combustible::Gaz];
        for l in &mut etat.centrale.lignes {
            l.priorites = None;
        }
        let r = Reseaux {
            gaz: true,
            ..Reseaux::default()
        };
        let sans = crate::energie::calculer(&d.centrale, &etat.centrale, 100.0, 1.0);
        let avec = crate::energie::calculer_avec(&d.centrale, &etat.centrale, 100.0, 1.0, &r);
        assert!(avec.gaz_reseau_kg_h >= 0.0);
        assert_eq!(avec.combustibles_kg_h.get(&Combustible::Gaz), None);
        assert!(avec.net_mw >= sans.net_mw);
        // L'eau du réseau : les pompes travaillent moins.
        let eau = Reseaux {
            eau_m3h_par_ligne: 20.0,
            ..Reseaux::default()
        };
        let mouille = crate::energie::calculer_avec(&d.centrale, &etat.centrale, 100.0, 1.0, &eau);
        assert!(mouille.pompes_mw <= sans.pompes_mw + 1e-9);
        assert!(mouille.net_mw >= sans.net_mw - 1e-9);
    }
}
