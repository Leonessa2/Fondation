//! D1865 (« fait 1 & 3 » de Preda le 25/12) : l'argent confié à un Trader.
//!
//! Un colon place des TX chez un Trader de sa planète pour une semaine. Son placement suit ce que la Bourse du Trader gagne ou
//! perd vraiment, rapporté au portefeuille que son niveau permet : un Trader qui ne place qu'un quart de ce qu'il peut ne
//! fait gagner (ou perdre) qu'un quart. Il n'en suit que la moitié, et le gain a un plafond (`suivi_pct`, `gain_max_pct`) :
//! c'est le Trader qui joue, le colon attend. À la fin, le Trader garde une part du gain ; sur une perte, il ne touche rien.
//!
//! Le Trader ne touche jamais à l'argent du colon. Son résultat compte ses actions au cours de tous, sans ce que ses propres
//! ordres y ajoutent encore (D1855) : gonfler un cours juste avant une sortie ne rapporte rien.
//!
//! Le serveur tient les placements (table `placements`) ; ici, les règles et les comptes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::bourse::{noter, plafond_tx, valeur_commune, GenreGeste, GesteBourse};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::journal::Evenement;
use crate::metiers::est;
use crate::types::{IdBatiment, Ligue};

/// `metiers.toml [trader.placements]`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPlacements {
    /// La durée d'un placement, et le temps avant de pouvoir le reprendre.
    #[ts(type = "number")]
    pub jours: i64,
    #[ts(type = "number")]
    pub avant_reprise_h: i64,
    /// Ce que l'argent confié suit de la Bourse du Trader, en gain comme en perte, et ce qu'il gagne au plus, en %.
    pub suivi_pct: f64,
    pub gain_max_pct: f64,
    /// La part du gain que garde le Trader, en %.
    pub part_pct: f64,
    /// Les colons qu'il peut avoir, et un de plus tous les tant de niveaux de sa Bourse.
    pub places: u32,
    pub places_tous_les: u32,
    /// Ce qu'un colon peut placer : au moins, au plus, et en plus par niveau de la Bourse du Trader, jusqu'à
    /// `niveau_plein` : au-delà, deux Traders complices y gagneraient trop.
    #[ts(type = "number")]
    pub min_tx: i64,
    pub max_tx: f64,
    pub max_par_niveau_tx: f64,
    pub niveau_plein: u32,
}

/// Peut-il tenir l'argent des autres : un Trader, avec sa Bourse.
pub fn peut_tenir(etat: &EtatBase) -> bool {
    etat.tutoriel >= TUTO_LIBRE && est(etat, Ligue::Trader) && etat.installe(IdBatiment::Bourse)
}

/// Combien de colons ce Trader peut avoir.
pub fn places(d: &Donnees, etat: &EtatBase) -> usize {
    if !peut_tenir(etat) {
        return 0;
    }
    let r = &d.metiers.trader.placements;
    (r.places + etat.niveau(IdBatiment::Bourse) / r.places_tous_les.max(1)) as usize
}

/// Ce qu'un colon peut lui confier au plus.
pub fn montant_max(d: &Donnees, etat: &EtatBase) -> i64 {
    let r = &d.metiers.trader.placements;
    let n = etat.niveau(IdBatiment::Bourse).min(r.niveau_plein);
    (r.max_tx + r.max_par_niveau_tx * f64::from(n)) as i64
}

/// `Action::OuvrirPlacements` : il prend l'argent des colons, ou n'en prend plus (les placements en cours vont à leur fin).
pub fn ouvrir(etat: &mut EtatBase, oui: bool) -> Result<(), Refus> {
    if oui && !est(etat, Ligue::Trader) {
        return Err(Refus::LigueRequise);
    }
    if oui && !peut_tenir(etat) {
        return Err(Refus::PasInstalle);
    }
    etat.placements_ouverts = oui;
    Ok(())
}

/// Où en est un Trader : ce que sa Bourse a rapporté depuis toujours (en TX de sa planète), et le portefeuille qu'elle permet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub resultat: f64,
    pub plafond: f64,
}

/// Le point du Trader à cet instant ; `None` s'il n'a pas lu le marché ou n'est plus Trader. Sa Bourse rangée à l'Entrepôt
/// n'y change rien : on n'efface pas une perte en la démontant.
pub fn point(d: &Donnees, etat: &EtatBase, instant: i64) -> Option<Point> {
    if !est(etat, Ligue::Trader) || etat.marche.le == 0 {
        return None;
    }
    Some(Point {
        resultat: etat.flux_bourse + valeur_commune(d, etat, instant),
        plafond: plafond_tx(d, etat),
    })
}

/// Ce que son argent aurait fait entre deux points (0,05 : 5 % de plus). Le plus grand des deux portefeuilles compte : une
/// Bourse qui monte de niveau ne gonfle pas le rendement.
pub fn rendement(d: &Donnees, avant: Point, apres: Point) -> f64 {
    let regles = &d.metiers.trader.placements;
    let r = (apres.resultat - avant.resultat) / avant.plafond.max(apres.plafond).max(1.0);
    (r * regles.suivi_pct / 100.0).min(regles.gain_max_pct / 100.0)
}

/// Les comptes d'un placement : ce qui revient au colon, et ce que garde le Trader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comptes {
    pub rendu_tx: i64,
    pub part_tx: i64,
}

/// `apres` absent (le Trader est parti, ou n'est plus Trader) : le colon reprend sa mise.
pub fn comptes(d: &Donnees, montant_tx: i64, avant: Point, apres: Option<Point>) -> Comptes {
    let r = apres.map_or(0.0, |a| rendement(d, avant, a));
    let valeur = (montant_tx as f64 * (1.0 + r) + 1e-9).floor().max(0.0) as i64;
    let gain = (valeur - montant_tx).max(0);
    let part_tx = (gain as f64 * d.metiers.trader.placements.part_pct / 100.0).floor() as i64;
    Comptes {
        rendu_tx: valeur - part_tx,
        part_tx,
    }
}

/// Le colon confie son argent ; rend le point de départ de son placement.
pub fn confier(
    d: &Donnees,
    trader: &EtatBase,
    client: &mut EtatBase,
    montant_tx: i64,
    instant: i64,
) -> Result<Point, Refus> {
    if client.tutoriel < TUTO_LIBRE || est(client, Ligue::Trader) {
        return Err(Refus::DemandeInvalide);
    }
    if !trader.placements_ouverts || !peut_tenir(trader) {
        return Err(Refus::DemandeInvalide);
    }
    if montant_tx < d.metiers.trader.placements.min_tx || montant_tx > montant_max(d, trader) {
        return Err(Refus::QuantiteInvalide);
    }
    let depart = point(d, trader, instant).ok_or(Refus::DemandeInvalide)?;
    if client.tx < montant_tx {
        return Err(Refus::TxInsuffisants);
    }
    client.tx -= montant_tx;
    crate::transactions::relever(client, instant, "placement", None);
    Ok(depart)
}

/// Le colon retrouve son argent, à la fin ou quand il le reprend.
pub fn rendre(
    client: &mut EtatBase,
    trader: &str,
    montant_tx: i64,
    comptes: Comptes,
    instant: i64,
) {
    client.tx += comptes.rendu_tx;
    crate::transactions::relever(client, instant, "placement", None);
    crate::journal::noter(
        client,
        instant,
        Evenement::PlacementFini {
            trader: trader.to_string(),
            montant_tx,
            rendu_tx: comptes.rendu_tx,
        },
    );
}

/// La part du Trader sur le gain du colon.
pub fn toucher(d: &Donnees, trader: &mut EtatBase, comptes: Comptes, instant: i64) {
    if comptes.part_tx <= 0 {
        return;
    }
    trader.tx += comptes.part_tx;
    crate::transactions::relever(trader, instant, "placement", None);
    let geste = GesteBourse::simple(instant, GenreGeste::Placement, comptes.part_tx);
    noter(d, trader, geste);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bourse::{acheter, avancer, vendre};
    use crate::cotations::cle;
    use crate::donnees::donnees;

    const PETIT: &str = "sellr";

    fn monter(e: &mut EtatBase, niveau: u32) {
        let b = crate::etat::EtatBatiment {
            niveau,
            integrite: 100.0,
            fin_recharge: 0,
            corrompu: false,
        };
        e.batiments.insert(IdBatiment::Bourse, b);
    }

    fn trader(niveau: u32) -> EtatBase {
        let d = donnees();
        let mut e = EtatBase::neuve(0);
        e.tutoriel = TUTO_LIBRE;
        e.ligue = Some(Ligue::Trader);
        e.installes.push(IdBatiment::Bourse);
        monter(&mut e, niveau);
        e.tx = 100_000;
        e.marche.le = 1;
        e.marche.part = 0.1;
        for p in crate::donnees::PLANETES_OUVERTES {
            for c in &d.ligues.bourse.compagnies {
                e.marche.cotes.insert(cle(p, &c.id), 1.0);
            }
        }
        e.placements_ouverts = true;
        e
    }

    fn client() -> EtatBase {
        let mut e = EtatBase::neuve(0);
        e.tutoriel = TUTO_LIBRE;
        e.tx = 5_000;
        e
    }

    #[test]
    fn le_placement_suit_le_trader_et_lui_laisse_sa_part() {
        let d = donnees();
        let (mut t, mut c) = (trader(10), client());
        let depart = confier(d, &t, &mut c, 1_000, 10).unwrap();
        assert_eq!(c.tx, 4_000);
        let prix = d.ligues.bourse.compagnies.iter().find(|x| x.id == PETIT);
        let n = (plafond_tx(d, &t) / 2.0 / prix.unwrap().prix) as u32;
        acheter(d, &mut t, "teide", PETIT, n, 10).unwrap();
        let achete = point(d, &t, 10).unwrap();
        assert!(achete.resultat < depart.resultat, "les frais se paient");
        // Le cours prend 20 % : la moitié de son portefeuille y était.
        *t.marche.cotes.get_mut(&cle("teide", PETIT)).unwrap() *= 1.2;
        let r = rendement(d, depart, point(d, &t, 20).unwrap());
        assert!((0.02..0.065).contains(&r), "{r}");
        let k = comptes(d, 1_000, depart, point(d, &t, 20));
        let gain = k.rendu_tx + k.part_tx - 1_000;
        assert!(gain > 20 && k.part_tx == gain * 3 / 10, "{k:?}");
        rendre(&mut c, "Lyra", 1_000, k, 20);
        assert_eq!(c.tx, 4_000 + k.rendu_tx);
        let avant = t.tx;
        toucher(d, &mut t, k, 20);
        assert_eq!(t.tx, avant + k.part_tx);
        // Un cours multiplié par dix ne rapporte pas plus que le plafond.
        let r = &d.metiers.trader.placements;
        let folie = Point {
            resultat: depart.resultat + 10.0 * depart.plafond,
            ..depart
        };
        assert_eq!(rendement(d, depart, folie), r.gain_max_pct / 100.0);
        // Le cours s'effondre : le colon perd, le Trader ne touche rien.
        *t.marche.cotes.get_mut(&cle("teide", PETIT)).unwrap() = 0.5;
        let k = comptes(d, 1_000, depart, point(d, &t, 20));
        assert!(k.rendu_tx < 1_000 && k.part_tx == 0, "{k:?}");
        // Le Trader n'est plus là : la mise revient.
        t.ligue = None;
        let k = comptes(d, 1_000, depart, point(d, &t, 20));
        assert_eq!((k.rendu_tx, k.part_tx), (1_000, 0));
    }

    /// Acheter, vendre ou toucher un dividende ne change pas le résultat au moment où cela arrive, frais mis à part.
    #[test]
    fn un_ordre_ne_fait_pas_de_resultat() {
        let d = donnees();
        let mut t = trader(10);
        let r = |t: &EtatBase| point(d, t, 90_000).unwrap().resultat;
        let zero = r(&t);
        crate::change::crediter(&mut t, "aliare", 50_000);
        acheter(d, &mut t, "aliare", PETIT, 100, 10).unwrap();
        let achete = r(&t);
        assert!(achete < zero && achete > zero - 300.0, "{achete}");
        avancer(d, &mut t, 10, 86_399);
        let veille = r(&t);
        assert!(veille > achete, "le dividende compte à mesure");
        avancer(d, &mut t, 86_399, 86_401);
        assert!((r(&t) - veille).abs() < 1.0, "le versement n'y ajoute rien");
        vendre(d, &mut t, "aliare", PETIT, 100, 90_000).unwrap();
        assert!(r(&t) < veille);
        assert!(t.portefeuille.is_empty());
    }

    /// Gonfler un cours juste avant la sortie d'un complice coûte plus que cela ne lui rapporte.
    #[test]
    fn gonfler_un_cours_ne_paie_pas() {
        let d = donnees();
        for niveau in [1, 10, 30, 60] {
            let mut t = trader(niveau);
            let prix = d.ligues.bourse.compagnies.iter().find(|x| x.id == PETIT);
            let prix = prix.unwrap().prix;
            let tout = plafond_tx(d, &t) / prix;
            t.tx = 10_000_000;
            for part in [0.1, 0.3, 0.5, 0.8] {
                let mut t = t.clone();
                let gros = (tout * (1.0 - part)) as u32;
                let petit = (tout * part) as u32;
                if gros > 0 {
                    acheter(d, &mut t, "teide", PETIT, gros, 0).unwrap();
                }
                let calme = 10 * 86_400;
                let (avant, tx) = (point(d, &t, calme).unwrap(), t.tx);
                if petit == 0 {
                    continue;
                }
                acheter(d, &mut t, "teide", PETIT, petit, calme).unwrap();
                let r = rendement(d, avant, point(d, &t, calme).unwrap());
                let complices = places(d, &t) as f64 * montant_max(d, &t) as f64 * r.max(0.0);
                vendre(d, &mut t, "teide", PETIT, petit, calme).unwrap();
                let coute = (tx - t.tx) as f64;
                assert!(
                    complices <= coute,
                    "niveau {niveau}, {part} : {complices} pour {coute}"
                );
            }
        }
    }

    /// Un second Trader complice qui gonfle le cours du premier : ce que cela rapporte à tous leurs clients ne vaut pas les
    /// comptes qu'il y faut (moins de 100 TX par jour et par compte ; un placement se reprend après trois jours).
    #[test]
    fn deux_traders_complices_gagnent_peu() {
        let d = donnees();
        for niveau in [1, 10, 30, 60] {
            let (mut a, mut b) = (trader(niveau), trader(niveau));
            for t in [&mut a, &mut b] {
                t.tx = 10_000_000;
                t.marche.part = d.ligues.bourse.poids_commun / 4.0;
            }
            let prix = d.ligues.bourse.compagnies.iter().find(|x| x.id == PETIT);
            let n = (plafond_tx(d, &a) / prix.unwrap().prix) as u32;
            acheter(d, &mut a, "teide", PETIT, n, 0).unwrap();
            let calme = 10 * 86_400;
            let avant = point(d, &a, calme).unwrap();
            let tx = b.tx;
            acheter(d, &mut b, "teide", PETIT, n, calme).unwrap();
            for (k, poids) in std::mem::take(&mut b.mouvements_bourse) {
                *a.marche.cotes.get_mut(&k).unwrap() += a.marche.part * poids;
            }
            let r = rendement(d, avant, point(d, &a, calme).unwrap());
            let gagne = places(d, &a) as f64 * montant_max(d, &a) as f64 * r;
            vendre(d, &mut b, "teide", PETIT, n, calme).unwrap();
            let net = gagne - (tx - b.tx) as f64;
            println!("niveau {niveau} : {r:.3}, {gagne:.0} gagnés, {net:.0} net");
            assert!(
                net / (3 * (2 + places(d, &a))) as f64 <= 100.0,
                "niveau {niveau} : {net}"
            );
        }
    }

    #[test]
    fn un_placement_a_ses_bornes() {
        let d = donnees();
        let (mut t, mut c) = (trader(0), client());
        let r = &d.metiers.trader.placements;
        assert_eq!(places(d, &t), r.places as usize);
        let max = montant_max(d, &t);
        assert_eq!(
            confier(d, &t, &mut c, max + 1, 0),
            Err(Refus::QuantiteInvalide)
        );
        assert_eq!(
            confier(d, &t, &mut c, r.min_tx - 1, 0),
            Err(Refus::QuantiteInvalide)
        );
        c.tx = 10;
        assert_eq!(confier(d, &t, &mut c, max, 0), Err(Refus::TxInsuffisants));
        c.tx = 5_000;
        c.ligue = Some(Ligue::Trader);
        assert_eq!(confier(d, &t, &mut c, max, 0), Err(Refus::DemandeInvalide));
        c.ligue = Some(Ligue::Raider);
        ouvrir(&mut t, false).unwrap();
        assert_eq!(confier(d, &t, &mut c, max, 0), Err(Refus::DemandeInvalide));
        assert_eq!(ouvrir(&mut c, true), Err(Refus::LigueRequise));
        // Passer du niveau 0 au niveau 10 dans la semaine ne multiplie pas le gain.
        let avant = point(d, &t, 0).unwrap();
        monter(&mut t, 10);
        t.flux_bourse += 1_000.0;
        assert!(rendement(d, avant, point(d, &t, 0).unwrap()) < 0.015);
    }
}
