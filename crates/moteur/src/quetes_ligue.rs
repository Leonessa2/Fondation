//! D2053 : la quête de métier de chaque ligue (`donnees/quetes.toml`, `[[metier]]`). Trois étapes qui font pratiquer ce que la
//! ligue fait mieux que les autres : attaquer, financer, fabriquer, protéger, livrer. Elle court à côté des autres quêtes, ne
//! bloque rien, et le Trésor en paie les primes (D2034). Une seule fois par ligue.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::badges::{mesurer, MesureBadge};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::journal::{noter, Evenement};
use crate::types::Ligue;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct QueteLigue {
    pub ligue: Ligue,
    #[serde(rename = "etape")]
    pub etapes: Vec<EtapeLigue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct EtapeLigue {
    /// Le nom de ses textes.
    pub id: String,
    pub mesure: MesureBadge,
    /// Combien, depuis le début de l'étape…
    pub cible: f64,
    /// … ou au même moment (des actions en portefeuille).
    #[serde(default)]
    pub tenu: bool,
    #[ts(type = "number")]
    pub tx: i64,
    #[serde(default)]
    pub objets: BTreeMap<String, f64>,
}

/// La quête de métier en cours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatQueteLigue {
    pub ligue: Ligue,
    pub etape: usize,
    /// Ce que la mesure valait au début de l'étape.
    pub depart: f64,
    /// Où elle en est.
    pub fait: f64,
}

fn fiche(d: &Donnees, ligue: Ligue) -> Option<&QueteLigue> {
    d.quetes.metiers.iter().find(|q| q.ligue == ligue)
}

/// Après une action : commence la quête de la ligue, compte, et paie l'étape faite.
pub fn suivre(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    if etat.tutoriel < TUTO_LIBRE {
        return;
    }
    let voulue = etat
        .ligue
        .filter(|l| !etat.quetes_ligue_faites.contains(l))
        .and_then(|l| fiche(d, l));
    let Some(quete) = voulue else {
        etat.quete_ligue = None;
        return;
    };
    let depart = |etat: &EtatBase, e: &EtapeLigue| {
        if e.tenu {
            0.0
        } else {
            mesurer(d, etat, e.mesure, instant)
        }
    };
    let mut q = match etat.quete_ligue.take() {
        Some(q) if q.ligue == quete.ligue && q.etape < quete.etapes.len() => q,
        _ => EtatQueteLigue {
            ligue: quete.ligue,
            etape: 0,
            depart: depart(etat, &quete.etapes[0]),
            fait: 0.0,
        },
    };
    let e = &quete.etapes[q.etape];
    q.fait = (mesurer(d, etat, e.mesure, instant) - q.depart).clamp(0.0, e.cible);
    if q.fait < e.cible {
        etat.quete_ligue = Some(q);
        return;
    }
    crate::tresor::devoir(etat, "quete_ligue", e.tx);
    for (objet, n) in &e.objets {
        etat.ajouter(objet, *n);
    }
    noter(
        etat,
        instant,
        Evenement::QueteLigue {
            ligue: quete.ligue,
            etape: e.id.clone(),
            tx: e.tx,
            objets: e.objets.clone(),
        },
    );
    match quete.etapes.get(q.etape + 1) {
        Some(suivante) => {
            etat.quete_ligue = Some(EtatQueteLigue {
                ligue: quete.ligue,
                etape: q.etape + 1,
                depart: depart(etat, suivante),
                fait: 0.0,
            });
        }
        None => etat.quetes_ligue_faites.push(quete.ligue),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn chaque_ligue_a_sa_quete() {
        let d = donnees();
        for l in &d.ligues.ligues {
            let q = fiche(d, l.id).unwrap();
            assert_eq!(q.etapes.len(), 3, "{:?}", l.id);
            for e in &q.etapes {
                assert!(e.cible > 0.0 && e.tx > 0);
                assert!(e.objets.keys().all(|o| d.objet(o).is_some()), "{}", e.id);
            }
        }
    }

    #[test]
    fn une_quete_se_compte_depuis_son_debut_et_paie_une_fois() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat.pieces_fabriquees = 500.0;
        suivre(d, &mut etat, 10);
        assert_eq!(etat.quete_ligue, None, "pas de ligue, pas de quête");
        etat.ligue = Some(Ligue::Worker);
        suivre(d, &mut etat, 20);
        let q = fiche(d, Ligue::Worker).unwrap();
        assert_eq!(etat.quete_ligue.as_ref().unwrap().fait, 0.0);
        assert!(etat.primes_dues.is_empty());
        etat.pieces_fabriquees += q.etapes[0].cible;
        suivre(d, &mut etat, 30);
        assert_eq!(etat.quete_ligue.as_ref().unwrap().etape, 1);
        assert_eq!(etat.primes_dues["quete_ligue"], q.etapes[0].tx);
        suivre(d, &mut etat, 40);
        assert_eq!(etat.primes_dues["quete_ligue"], q.etapes[0].tx);
        // Changer de ligue commence l'autre ; une quête finie ne revient pas.
        etat.ligue = Some(Ligue::Trader);
        suivre(d, &mut etat, 50);
        assert_eq!(etat.quete_ligue.as_ref().unwrap().ligue, Ligue::Trader);
        etat.quetes_ligue_faites.push(Ligue::Trader);
        suivre(d, &mut etat, 60);
        assert_eq!(etat.quete_ligue, None);
    }
}
