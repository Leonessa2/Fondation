//! Les prêts (D985 ; Jonathan, 14/12, N4 et N7 : « Floresance : prêt de TX à taux d'intérêt variable ; le joueur devra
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
const SEMAINE_S: i64 = 7 * JOUR_S;

/// Une durée proposée par Floresance et son taux de référence.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct DureeFloresance {
    pub jours: u32,
    /// L'intérêt de tout le prêt, en % du capital (avant la variation de la semaine).
    pub taux_pct: f64,
}

/// Les règles des prêts. PROVISOIRE (Q-K183) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPrets {
    pub durees: Vec<DureeFloresance>,
    /// Le taux de la semaine s'écarte de la référence d'au plus tant de % (de la référence).
    pub variation_pct: f64,
    /// Le plus que Floresance prête : plafond_base_tx + plafond_par_niveau_tx × le niveau de la base.
    pub plafond_base_tx: f64,
    pub plafond_par_niveau_tx: f64,
    /// La part de chaque vente encaissée qui rembourse, en %.
    pub part_ventes_pct: f64,
    /// Passé l'échéance : le dû augmente de tant de %, une fois, et toute la vente rembourse.
    pub penalite_pct: f64,
    /// Le prêt de départ de la prise en main (chez Floresance).
    #[ts(type = "number")]
    pub depart_tx: i64,
    pub depart_taux_pct: f64,
    pub depart_jours: u32,
    /// Les offres des Traders : taux (jamais 0 %), durée, montant.
    pub trader_taux_min_pct: f64,
    pub trader_taux_max_pct: f64,
    pub trader_jours_max: u32,
    #[ts(type = "number")]
    pub trader_montant_max_tx: i64,
    pub trader_offres_max: usize,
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
    #[ts(type = "number")]
    pub echeance: i64,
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

/// Un tirage entre -1 et 1, le même pour une semaine donnée.
fn tirage(semaine: i64) -> f64 {
    let mut x = (semaine as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0xf10e_5a4c;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// Le taux de Floresance cette semaine pour cette durée (son rang dans `durees`), en % du capital.
pub fn taux_floresance(d: &Donnees, duree: usize, instant: i64) -> Option<f64> {
    let r = &d.capitale.prets;
    let base = r.durees.get(duree)?.taux_pct;
    let variation = r.variation_pct / 100.0 * tirage(instant.div_euclid(SEMAINE_S));
    Some((base * (1.0 + variation) * 10.0).round() / 10.0)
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
    jours: u32,
    instant: i64,
) {
    etat.tx += capital_tx;
    etat.prets.push(Pret {
        preteur,
        capital_tx,
        taux_pct,
        du_tx: du(capital_tx, taux_pct),
        debut: instant,
        echeance: instant + i64::from(jours) * JOUR_S,
        penalite: false,
    });
}

fn chez_floresance(etat: &EtatBase) -> bool {
    etat.prets.iter().any(|p| p.preteur == Preteur::Floresance)
}

/// Emprunter à Floresance : `montant` TX sur la durée de rang `duree`. Un prêt Floresance à la fois.
pub fn emprunter_floresance(
    d: &Donnees,
    etat: &mut EtatBase,
    montant: i64,
    duree: usize,
    instant: i64,
) -> Result<(), Refus> {
    let taux = taux_floresance(d, duree, instant).ok_or(Refus::DemandeInvalide)?;
    if montant <= 0 || montant > plafond_floresance(d, etat) {
        return Err(Refus::QuantiteInvalide);
    }
    if chez_floresance(etat) {
        return Err(Refus::PretEnCours);
    }
    let jours = d.capitale.prets.durees[duree].jours;
    accorder(etat, Preteur::Floresance, montant, taux, jours, instant);
    Ok(())
}

/// Le prêt de départ de la prise en main, chez Floresance : une fois par colon.
pub fn emprunter_depart(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Result<(), Refus> {
    if etat.pret_depart || chez_floresance(etat) {
        return Err(Refus::PretEnCours);
    }
    let r = &d.capitale.prets;
    accorder(
        etat,
        Preteur::Floresance,
        r.depart_tx,
        r.depart_taux_pct,
        r.depart_jours,
        instant,
    );
    etat.pret_depart = true;
    Ok(())
}

/// Vérifie une offre de prêt d'un Trader (le serveur la tient) et prend le montant de sa base.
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
    if etat.tx < montant {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= montant;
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
    accorder(etat, preteur, montant, taux_pct, jours, instant);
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
        let en_retard = instant > etat.prets[i].echeance;
        if en_retard && !etat.prets[i].penalite {
            let p = &mut etat.prets[i];
            p.du_tx = du(p.du_tx, r.penalite_pct);
            p.penalite = true;
        }
        let part = if en_retard {
            reste
        } else {
            ((net_tx as f64 * r.part_ventes_pct / 100.0).floor() as i64).min(reste)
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

/// Ce que montre Floresance : le taux de la semaine pour chaque durée, le plafond, la fin de la semaine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueFloresance {
    pub taux_pct: Vec<f64>,
    #[ts(type = "number")]
    pub plafond_tx: i64,
    /// Quand les taux changent.
    #[ts(type = "number")]
    pub fin_semaine: i64,
}

pub fn vue(d: &Donnees, etat: &EtatBase, instant: i64) -> VueFloresance {
    VueFloresance {
        taux_pct: (0..d.capitale.prets.durees.len())
            .filter_map(|i| taux_floresance(d, i, instant))
            .collect(),
        plafond_tx: plafond_floresance(d, etat),
        fin_semaine: (instant.div_euclid(SEMAINE_S) + 1) * SEMAINE_S,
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

    #[test]
    fn le_taux_de_floresance_change_chaque_semaine() {
        let d = donnees();
        let r = &d.capitale.prets;
        let a = taux_floresance(d, 0, T).unwrap();
        assert_eq!(taux_floresance(d, 0, T + 3600), Some(a));
        let base = r.durees[0].taux_pct;
        assert!(a > 0.0 && (a - base).abs() <= base * r.variation_pct / 100.0 + 0.1);
        let autres: Vec<f64> = (1..6)
            .filter_map(|k| taux_floresance(d, 0, T + k * SEMAINE_S))
            .collect();
        assert!(autres.iter().any(|&b| (b - a).abs() > 1e-9));
        assert!(taux_floresance(d, 99, T).is_none());
    }

    #[test]
    fn un_pret_se_rembourse_sur_les_ventes() {
        let d = donnees();
        let r = &d.capitale.prets;
        let mut etat = colon();
        emprunter_floresance(d, &mut etat, 500, 0, T).unwrap();
        assert_eq!(etat.tx, 1_500);
        assert_eq!(
            emprunter_floresance(d, &mut etat, 100, 0, T),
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

    #[test]
    fn en_retard_toute_la_vente_rembourse() {
        let d = donnees();
        let mut etat = colon();
        emprunter_floresance(d, &mut etat, 500, 0, T).unwrap();
        let du0 = etat.prets[0].du_tx;
        let apres = etat.prets[0].echeance + 1;
        let recu = sur_vente(d, &mut etat, 100, apres);
        assert_eq!(recu, 0);
        assert!(etat.prets[0].penalite);
        assert!(etat.prets[0].du_tx > du0 - 100);
    }

    #[test]
    fn le_pret_de_depart_une_seule_fois() {
        let d = donnees();
        let mut etat = colon();
        emprunter_depart(d, &mut etat, T).unwrap();
        assert_eq!(etat.tx, 1_000 + d.capitale.prets.depart_tx);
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
        assert_eq!(trader.tx, 9_000);
        let mut colon = colon();
        emprunter_trader(&mut colon, "Trader", 42, 1_000, 5.0, 7, T);
        // Un prêt de Trader n'empêche pas celui de Floresance (deux prêteurs concurrents).
        emprunter_floresance(d, &mut colon, 100, 0, T).unwrap();
        sur_vente(d, &mut colon, 2_000, T + 10);
        assert_eq!(colon.versements_traders.len(), 1);
        assert_eq!(colon.versements_traders[0].offre, 42);
        assert!(colon.versements_traders[0].tx > 0);
    }
}
