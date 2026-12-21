//! Les prêts (D985 ; Preda, 14/12, N4 et N7 : « Floresance : prêt de TX à taux d'intérêt variable ; le joueur devra
//! en contracter un au tuto ; il se rembourse sur la vente de minerai » ; « le Trader peut prêter ses liquidités via des
//! prêts que le joueur peut contracter, à un taux et un délai variables, pas de 0 % d'intérêt » ; Q12 : deux prêteurs
//! concurrents, le prêt du tuto chez Floresance).
//!
//! Un prêt donne son capital tout de suite ; le colon doit le capital plus l'intérêt. Une part de chaque vente encaissée
//! (cargo de vente arrivé) part au remboursement, le plus ancien prêt d'abord ; passé l'échéance, le dû prend une
//! pénalité une fois et toute la vente y passe. On peut aussi rembourser à la main. Floresance (Capitale) prête à tous,
//! un prêt à la fois, à un taux qui change chaque semaine ; un Trader prête depuis sa Bourse (le serveur tient ses
//! offres) : ce qui lui revient attend dans `versements_traders` que le serveur le lui verse.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::EtatBase;

const JOUR_S: i64 = 86_400;

/// Les règles des prêts. PROVISOIRE (Q-K183) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPrets {
    /// D1191 : le taux de référence de Floresance (intérêt de tout le prêt, en % du capital).
    pub taux_pct: f64,
    /// D1191 : le taux du jour s'écarte de la référence d'au plus tant de % (de la référence).
    pub variation_pct: f64,
    /// D1191 : les montants que Floresance propose, en % du plafond de la base.
    pub propositions_pct: Vec<f64>,
    /// Le plus que Floresance prête : plafond_base_tx + plafond_par_niveau_tx × le niveau de la base.
    pub plafond_base_tx: f64,
    pub plafond_par_niveau_tx: f64,
    /// La part de chaque vente encaissée qui rembourse, en %.
    pub part_ventes_pct: f64,
    /// Passé l'échéance d'un prêt de Trader : le dû augmente de tant de %, une fois, et toute la vente rembourse.
    pub penalite_pct: f64,
    /// Le prêt de départ de la prise en main (chez Floresance, sans échéance).
    #[ts(type = "number")]
    pub depart_tx: i64,
    pub depart_taux_pct: f64,
    /// D1362 : la part de chaque vente qui rembourse un prêt sans intérêt (le crédit de développement), en %.
    pub depart_part_pct: f64,
    /// Les offres des Traders : taux (jamais 0 %), durée, montant.
    pub trader_taux_min_pct: f64,
    pub trader_taux_max_pct: f64,
    pub trader_jours_max: u32,
    #[ts(type = "number")]
    pub trader_montant_max_tx: i64,
    pub trader_offres_max: usize,
    /// D1447 : la prime d'assurance que le Trader paie en offrant un prêt, en % du montant (au Trésor).
    pub assurance_pct: f64,
}

/// Qui a prêté.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "genre", rename_all = "snake_case")]
pub enum Preteur {
    Floresance,
    /// Un Trader (son offre, tenue par le serveur).
    Trader {
        nom: String,
        #[ts(type = "number")]
        offre: i64,
    },
}

/// Un prêt en cours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Pret {
    pub preteur: Preteur,
    #[ts(type = "number")]
    pub capital_tx: i64,
    pub taux_pct: f64,
    /// Ce qui reste à rembourser.
    #[ts(type = "number")]
    pub du_tx: i64,
    #[ts(type = "number")]
    pub debut: i64,
    /// D1191 : l'échéance d'un prêt de Trader ; un prêt de Floresance n'en a pas.
    #[serde(default)]
    #[ts(type = "number | null")]
    pub echeance: Option<i64>,
    /// La pénalité de retard a été appliquée.
    #[serde(default)]
    pub penalite: bool,
}

/// Un remboursement dû à un Trader, que le serveur lui verse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Versement {
    #[ts(type = "number")]
    pub offre: i64,
    #[ts(type = "number")]
    pub tx: i64,
}

/// Un tirage entre -1 et 1, le même pour un jour donné.
fn tirage(jour: i64) -> f64 {
    let mut x = (jour as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0xf10e_5a4c;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// D1191 : le taux de Floresance du jour (jour réel, temps universel), en % du capital.
pub fn taux_floresance(d: &Donnees, instant: i64) -> f64 {
    let r = &d.capitale.prets;
    let variation = r.variation_pct / 100.0 * tirage(instant.div_euclid(JOUR_S));
    (r.taux_pct * (1.0 + variation) * 10.0).round() / 10.0
}

/// D1191 : les montants que Floresance propose à cette base (selon son niveau), du plus petit au plus grand.
pub fn propositions_floresance(d: &Donnees, etat: &EtatBase) -> Vec<i64> {
    let plafond = plafond_floresance(d, etat);
    let mut liste: Vec<i64> = d
        .capitale
        .prets
        .propositions_pct
        .iter()
        .map(|p| ((plafond as f64 * p / 100.0) / 50.0).round() as i64 * 50)
        .filter(|&m| m > 0)
        .collect();
    liste.dedup();
    liste
}

/// Le plus que Floresance prête à cette base.
pub fn plafond_floresance(d: &Donnees, etat: &EtatBase) -> i64 {
    let r = &d.capitale.prets;
    (r.plafond_base_tx + r.plafond_par_niveau_tx * f64::from(etat.niveau_base())) as i64
}

/// Le dû d'un prêt : le capital plus l'intérêt, arrondi au TX supérieur.
pub fn du(capital_tx: i64, taux_pct: f64) -> i64 {
    (capital_tx as f64 * (1.0 + taux_pct / 100.0) - 1e-9).ceil() as i64
}

fn accorder(
    etat: &mut EtatBase,
    preteur: Preteur,
    capital_tx: i64,
    taux_pct: f64,
    jours: Option<u32>,
    instant: i64,
) {
    etat.tx += capital_tx;
    etat.prets.push(Pret {
        preteur,
        capital_tx,
        taux_pct,
        du_tx: du(capital_tx, taux_pct),
        debut: instant,
        echeance: jours.map(|j| instant + i64::from(j) * JOUR_S),
        penalite: false,
    });
}

/// D1362 : le crédit de développement (sans intérêt) n'empêche pas d'emprunter chez Floresance.
fn chez_floresance(etat: &EtatBase) -> bool {
    etat.prets
        .iter()
        .any(|p| p.preteur == Preteur::Floresance && p.taux_pct > 0.0)
}

/// Emprunter à Floresance `montant` TX, au taux du jour, sans échéance (D1191). Un prêt Floresance à la fois ; pas
/// pendant la prise en main (seul le prêt de départ).
pub fn emprunter_floresance(
    d: &Donnees,
    etat: &mut EtatBase,
    montant: i64,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let taux = taux_floresance(d, instant);
    if montant <= 0 || montant > plafond_floresance(d, etat) {
        return Err(Refus::QuantiteInvalide);
    }
    if chez_floresance(etat) {
        return Err(Refus::PretEnCours);
    }
    accorder(etat, Preteur::Floresance, montant, taux, None, instant);
    Ok(())
}

/// Le crédit de développement de la prise en main (D1362), chez Floresance : une fois par colon, sans intérêt.
pub fn emprunter_depart(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Result<(), Refus> {
    if etat.pret_depart {
        return Err(Refus::PretEnCours);
    }
    let r = &d.capitale.prets;
    accorder(
        etat,
        Preteur::Floresance,
        r.depart_tx,
        r.depart_taux_pct,
        None,
        instant,
    );
    etat.pret_depart = true;
    Ok(())
}

/// D1447 : la prime d'assurance d'un prêt de Trader, arrondie au TX supérieur.
pub fn prime_assurance(d: &Donnees, montant: i64) -> i64 {
    (montant as f64 * d.capitale.prets.assurance_pct / 100.0 - 1e-9).ceil() as i64
}

/// D1447 : ce que l'assurance rend au Trader : le capital que l'emprunteur n'a pas versé, sans l'intérêt, moins ce qu'elle
/// a déjà rendu, dans la limite du Trésor.
pub fn indemnite(montant: i64, verse: i64, deja: i64, tresor: i64) -> i64 {
    (montant - verse - deja).max(0).min(tresor.max(0))
}

/// Vérifie une offre de prêt d'un Trader (le serveur la tient) et prend le montant de sa base, prime d'assurance comprise.
pub fn preter(
    d: &Donnees,
    etat: &mut EtatBase,
    montant: i64,
    taux_pct: f64,
    jours: u32,
) -> Result<(), Refus> {
    let r = &d.capitale.prets;
    if etat.ligue != Some(crate::types::Ligue::Trader) {
        return Err(Refus::LigueRequise);
    }
    if montant <= 0
        || montant > r.trader_montant_max_tx
        || !(r.trader_taux_min_pct..=r.trader_taux_max_pct).contains(&taux_pct)
        || jours == 0
        || jours > r.trader_jours_max
    {
        return Err(Refus::DemandeInvalide);
    }
    let total = montant + prime_assurance(d, montant);
    if etat.tx < total {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= total;
    Ok(())
}

/// Le colon emprunte l'offre `offre` d'un Trader.
pub fn emprunter_trader(
    etat: &mut EtatBase,
    nom: &str,
    offre: i64,
    montant: i64,
    taux_pct: f64,
    jours: u32,
    instant: i64,
) {
    let preteur = Preteur::Trader {
        nom: nom.to_string(),
        offre,
    };
    accorder(etat, preteur, montant, taux_pct, Some(jours), instant);
}

/// Verse `tx` au remboursement du prêt `i` (un Trader : le serveur le lui reversera).
fn verser(etat: &mut EtatBase, i: usize, tx: i64) {
    let pret = &mut etat.prets[i];
    pret.du_tx -= tx;
    if let Preteur::Trader { offre, .. } = pret.preteur {
        match etat
            .versements_traders
            .iter_mut()
            .find(|v| v.offre == offre)
        {
            Some(v) => v.tx += tx,
            None => etat.versements_traders.push(Versement { offre, tx }),
        }
    }
}

/// Retire les prêts soldés et le note au journal.
fn solder(etat: &mut EtatBase, instant: i64) {
    let (soldes, restent): (Vec<Pret>, Vec<Pret>) = std::mem::take(&mut etat.prets)
        .into_iter()
        .partition(|p| p.du_tx <= 0);
    etat.prets = restent;
    for p in soldes {
        let preteur = match p.preteur {
            Preteur::Floresance => "Floresance".to_string(),
            Preteur::Trader { nom, .. } => nom,
        };
        crate::journal::noter(
            etat,
            instant,
            crate::journal::Evenement::PretRembourse {
                preteur,
                capital_tx: p.capital_tx,
            },
        );
    }
}

/// Une vente encaissée (`net_tx`, à `instant`) : la part qui rembourse les prêts, retirée de ce que reçoit le colon.
pub fn sur_vente(d: &Donnees, etat: &mut EtatBase, net_tx: i64, instant: i64) -> i64 {
    if net_tx <= 0 || etat.prets.is_empty() {
        return net_tx;
    }
    let r = &d.capitale.prets;
    let mut reste = net_tx;
    for i in 0..etat.prets.len() {
        if reste <= 0 {
            break;
        }
        let en_retard = etat.prets[i].echeance.is_some_and(|e| instant > e);
        if en_retard && !etat.prets[i].penalite {
            let p = &mut etat.prets[i];
            p.du_tx = du(p.du_tx, r.penalite_pct);
            p.penalite = true;
        }
        let part = if en_retard {
            reste
        } else {
            let part_pct = if etat.prets[i].taux_pct > 0.0 {
                r.part_ventes_pct
            } else {
                r.depart_part_pct
            };
            ((net_tx as f64 * part_pct / 100.0).floor() as i64).min(reste)
        };
        let pris = part.min(etat.prets[i].du_tx).max(0);
        verser(etat, i, pris);
        reste -= pris;
    }
    solder(etat, instant);
    reste
}

/// Rembourser à la main `tx` TX du prêt de rang `pret`.
pub fn rembourser(etat: &mut EtatBase, pret: usize, tx: i64, instant: i64) -> Result<(), Refus> {
    let du_tx = etat.prets.get(pret).ok_or(Refus::DemandeInvalide)?.du_tx;
    let tx = tx.min(du_tx);
    if tx <= 0 {
        return Err(Refus::QuantiteInvalide);
    }
    if etat.tx < tx {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= tx;
    verser(etat, pret, tx);
    solder(etat, instant);
    Ok(())
}

/// Ce que montre Floresance (D1191) : le taux du jour, les montants proposés à cette base, le plafond, et quand le taux
/// change (demain).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueFloresance {
    pub taux_pct: f64,
    #[ts(type = "number[]")]
    pub propositions_tx: Vec<i64>,
    #[ts(type = "number")]
    pub plafond_tx: i64,
    /// Quand le taux change.
    #[ts(type = "number")]
    pub fin_jour: i64,
}

pub fn vue(d: &Donnees, etat: &EtatBase, instant: i64) -> VueFloresance {
    VueFloresance {
        taux_pct: taux_floresance(d, instant),
        propositions_tx: propositions_floresance(d, etat),
        plafond_tx: plafond_floresance(d, etat),
        fin_jour: (instant.div_euclid(JOUR_S) + 1) * JOUR_S,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    const T: i64 = 1_797_206_400;

    fn colon() -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.tx = 1_000;
        etat
    }

    /// D1191 : le taux change chaque jour, autour de la référence ; les montants proposés suivent le niveau de la base.
    #[test]
    fn le_taux_de_floresance_change_chaque_jour() {
        let d = donnees();
        let r = &d.capitale.prets;
        let a = taux_floresance(d, T);
        assert_eq!(taux_floresance(d, T + 3600), a);
        assert!(a > 0.0 && (a - r.taux_pct).abs() <= r.taux_pct * r.variation_pct / 100.0 + 0.1);
        let autres: Vec<f64> = (1..6).map(|k| taux_floresance(d, T + k * JOUR_S)).collect();
        assert!(autres.iter().any(|&b| (b - a).abs() > 1e-9));
        let mut petite = colon();
        let petites = propositions_floresance(d, &petite);
        assert_eq!(petites.len(), r.propositions_pct.len());
        assert_eq!(*petites.last().unwrap(), plafond_floresance(d, &petite));
        petite
            .batiments
            .get_mut(&crate::types::IdBatiment::Commandement)
            .unwrap()
            .niveau = 20;
        assert!(propositions_floresance(d, &petite)[0] > petites[0]);
    }

    #[test]
    fn un_pret_se_rembourse_sur_les_ventes() {
        let d = donnees();
        let r = &d.capitale.prets;
        let mut etat = colon();
        emprunter_floresance(d, &mut etat, 500, T).unwrap();
        assert_eq!(etat.tx, 1_500);
        assert_eq!(etat.prets[0].echeance, None);
        assert_eq!(
            emprunter_floresance(d, &mut etat, 100, T),
            Err(Refus::PretEnCours)
        );
        let du0 = etat.prets[0].du_tx;
        assert!(du0 > 500);
        // Une vente de 1 000 TX : la part prévue rembourse.
        let recu = sur_vente(d, &mut etat, 1_000, T + 10);
        let part = (1_000.0 * r.part_ventes_pct / 100.0) as i64;
        assert_eq!(recu, 1_000 - part);
        assert_eq!(etat.prets[0].du_tx, du0 - part);
        // Le reste à la main : le prêt est soldé.
        let reste = etat.prets[0].du_tx;
        rembourser(&mut etat, 0, 1_000_000, T + 20).unwrap();
        assert!(etat.prets.is_empty());
        assert_eq!(etat.tx, 1_500 - reste);
    }

    /// Un prêt de Trader en retard : toute la vente rembourse ; un prêt de Floresance n'est jamais en retard (D1191).
    #[test]
    fn en_retard_toute_la_vente_rembourse() {
        let d = donnees();
        let mut etat = colon();
        emprunter_trader(&mut etat, "Trader", 7, 500, 5.0, 3, T);
        let du0 = etat.prets[0].du_tx;
        let apres = etat.prets[0].echeance.unwrap() + 1;
        let recu = sur_vente(d, &mut etat, 100, apres);
        assert_eq!(recu, 0);
        assert!(etat.prets[0].penalite);
        assert!(etat.prets[0].du_tx > du0 - 100);
        let mut etat = colon();
        emprunter_floresance(d, &mut etat, 500, T).unwrap();
        let recu = sur_vente(d, &mut etat, 100, T + 3_650 * JOUR_S);
        assert!(recu > 0);
        assert!(!etat.prets[0].penalite);
        // Pas d'autre prêt pendant la prise en main.
        let mut neuf = colon();
        neuf.tutoriel = crate::etat::TUTO_OUVRIR_ANNONCES;
        assert_eq!(
            emprunter_floresance(d, &mut neuf, 100, T),
            Err(Refus::DemandeInvalide)
        );
    }

    #[test]
    fn le_pret_de_depart_une_seule_fois() {
        let d = donnees();
        let mut etat = colon();
        emprunter_depart(d, &mut etat, T).unwrap();
        assert_eq!(etat.tx, 1_000 + d.capitale.prets.depart_tx);
        // D1362 : sans intérêt, une petite part de chaque vente, et il n'empêche pas un prêt de Floresance.
        let r = &d.capitale.prets;
        assert_eq!(etat.prets[0].du_tx, r.depart_tx);
        let part = (1_000.0 * r.depart_part_pct / 100.0) as i64;
        assert_eq!(sur_vente(d, &mut etat, 1_000, T + 1), 1_000 - part);
        let montant = propositions_floresance(d, &etat)[0];
        emprunter_floresance(d, &mut etat, montant, T + 2).unwrap();
        let du0 = etat.prets[0].du_tx;
        rembourser(&mut etat, 0, du0, T + 5).unwrap();
        assert_eq!(emprunter_depart(d, &mut etat, T), Err(Refus::PretEnCours));
    }

    #[test]
    fn la_prise_en_main_prend_le_pret_de_depart() {
        let (etat, _) = crate::actions::prise_en_main_jouee("teide", T).unwrap();
        assert!(etat.pret_depart);
    }

    #[test]
    fn un_trader_prete_et_recoit_ses_remboursements() {
        let d = donnees();
        let mut trader = colon();
        trader.tx = 10_000;
        assert_eq!(
            preter(d, &mut trader, 1_000, 5.0, 7),
            Err(Refus::LigueRequise)
        );
        trader.ligue = Some(crate::types::Ligue::Trader);
        assert_eq!(
            preter(d, &mut trader, 1_000, 0.0, 7),
            Err(Refus::DemandeInvalide)
        );
        preter(d, &mut trader, 1_000, 5.0, 7).unwrap();
        // D1447 : avec sa prime d'assurance (2 %).
        assert_eq!(trader.tx, 8_980);
        // L'assurance rend le capital qui manque, jamais l'intérêt, dans la limite du Trésor.
        assert_eq!(indemnite(1_000, 300, 0, 5_000), 700);
        assert_eq!(indemnite(1_000, 300, 0, 200), 200);
        assert_eq!(indemnite(1_000, 300, 700, 5_000), 0);
        assert_eq!(indemnite(1_000, 1_050, 0, 5_000), 0);
        let mut colon = colon();
        emprunter_trader(&mut colon, "Trader", 42, 1_000, 5.0, 7, T);
        // Un prêt de Trader n'empêche pas celui de Floresance (deux prêteurs concurrents).
        emprunter_floresance(d, &mut colon, 100, T).unwrap();
        sur_vente(d, &mut colon, 2_000, T + 10);
        assert_eq!(colon.versements_traders.len(), 1);
        assert_eq!(colon.versements_traders[0].offre, 42);
        assert!(colon.versements_traders[0].tx > 0);
    }
}
