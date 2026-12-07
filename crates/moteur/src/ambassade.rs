//! L'Ambassade de chaque planète et les aides publiques (BIBLE §12.3, D23, D650). Un binôme
//! ambassadeur + suppléant, élu par les colons de la planète avec un programme, pour un mandat de
//! quelques sessions du Parlement. L'élection a lieu pendant la dernière session du mandat :
//! candidatures du J1 au J3, vote du J4 au J6, prise de fonction à la clôture. Le binôme en fonction
//! règle les aides publiques (activation, taux, plafond), dans les bornes de `donnees/parlement.toml`.
//! Les aides sont payées par le Trésor public : caisse vide, aides arrêtées. Le serveur garde les
//! candidatures, les votes et les élus ; il écrit les aides de la planète et ce que le Trésor peut
//! payer dans la base avant chaque action, et débite le Trésor de ce qui a été versé après.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::journal::{noter, Evenement};
use crate::parlement::{cloture, debut_session, session};
use crate::saisons::{numero_semaine, SEMAINE_S};

/// Les règles de l'Ambassade.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAmbassade {
    /// La durée d'un mandat, en sessions du Parlement (une par semaine).
    pub mandat_sessions: i64,
    /// La longueur maximale du programme, en caractères.
    pub programme_max: usize,
}

/// Une aide publique et ses bornes : ce que l'Ambassade peut régler.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheAide {
    pub id: String,
    pub taux_max_pct: u32,
    #[ts(type = "number")]
    pub plafond_max_tx: i64,
    /// Le plafond vaut par semaine (sinon : une fois par colon).
    pub par_semaine: bool,
}

/// Le réglage d'une aide.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Aide {
    pub active: bool,
    pub taux_pct: u32,
    #[ts(type = "number")]
    pub plafond_tx: i64,
}

/// Les aides de la planète du joueur et ce que le Trésor peut encore payer : le serveur les écrit
/// avant chaque action, et lit `verse_tx` après pour débiter le Trésor. Jamais enregistré.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AidesPlanete {
    pub implantation: Aide,
    pub transport: Aide,
    pub tresor_tx: i64,
    pub verse_tx: i64,
}

/// Ce que le colon a déjà reçu : l'aide à l'implantation une fois pour toutes, l'aide au transport
/// par semaine.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AidesRecues {
    #[ts(type = "number")]
    pub implantation_tx: i64,
    #[ts(type = "number")]
    pub semaine: i64,
    #[ts(type = "number")]
    pub transport_tx: i64,
}

/// Le mandat en cours à l'instant `t` : il change à la clôture du vote de la dernière session.
pub fn mandat(d: &Donnees, t: i64) -> i64 {
    let n = d.parlement.ambassade.mandat_sessions.max(1);
    let s = session(t);
    let m = s.div_euclid(n);
    if s.rem_euclid(n) == n - 1 && t >= cloture(t) {
        m + 1
    } else {
        m
    }
}

/// Vrai pendant la session où l'on élit le prochain binôme.
pub fn session_electorale(d: &Donnees, t: i64) -> bool {
    let n = d.parlement.ambassade.mandat_sessions.max(1);
    session(t).rem_euclid(n) == n - 1
}

/// Les candidatures se déposent du J1 au J3 de la session électorale.
pub fn candidatures_ouvertes(d: &Donnees, t: i64) -> bool {
    session_electorale(d, t) && crate::parlement::jour(t) <= 2
}

/// On vote du J4 au J6 de la session électorale, comme pour les lois.
pub fn vote_ouvert(d: &Donnees, t: i64) -> bool {
    session_electorale(d, t) && crate::parlement::vote_ouvert(t)
}

/// La fin du mandat en cours (la clôture du vote de sa dernière session), en temps réel.
pub fn fin_mandat(d: &Donnees, t: i64) -> i64 {
    let n = d.parlement.ambassade.mandat_sessions.max(1);
    let derniere = (mandat(d, t) + 1) * n - 1;
    debut_session(t) + (derniere - session(t)) * SEMAINE_S + 6 * 86_400
}

/// L'ouverture des candidatures de la prochaine élection, en temps réel.
pub fn prochaine_election(d: &Donnees, t: i64) -> i64 {
    fin_mandat(d, t) - 6 * 86_400
}

/// Un programme acceptable : sans retour à la ligne ni caractère de contrôle, pas trop long.
pub fn programme(d: &Donnees, texte: &str) -> Option<String> {
    let propre: String = texte
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let propre = propre.split_whitespace().collect::<Vec<_>>().join(" ");
    let n = propre.chars().count();
    (n >= 1 && n <= d.parlement.ambassade.programme_max).then_some(propre)
}

/// Vérifie un réglage d'aide demandé par l'Ambassade.
pub fn regler(d: &Donnees, id: &str, aide: Aide) -> Result<(), Refus> {
    let fiche = d
        .parlement
        .aides
        .iter()
        .find(|f| f.id == id)
        .ok_or(Refus::DemandeInvalide)?;
    if aide.taux_pct > fiche.taux_max_pct || !(0..=fiche.plafond_max_tx).contains(&aide.plafond_tx)
    {
        return Err(Refus::DemandeInvalide);
    }
    Ok(())
}

/// Verse une aide : `taux` de `montant`, dans la limite de `reste` et de ce que le Trésor peut payer.
fn verser(etat: &mut EtatBase, aide: Aide, montant: i64, reste: i64) -> i64 {
    if !aide.active || etat.tutoriel < TUTO_LIBRE || montant <= 0 {
        return 0;
    }
    let tx = (montant * i64::from(aide.taux_pct) / 100)
        .min(reste)
        .min(etat.aides.tresor_tx - etat.aides.verse_tx);
    if tx <= 0 {
        return 0;
    }
    etat.tx += tx;
    etat.aides.verse_tx += tx;
    tx
}

/// La prime Support (D804) : les heures de couverture en attente, au taux voté, payées par le Trésor
/// de la planète. Caisse vide ou trop courte : ce qui manque est perdu (« caisse vide, aides
/// arrêtées »). Appelée par le serveur après l'action, la base à l'heure.
pub fn payer_prime_support(etat: &mut EtatBase, instant: i64) {
    let taux = crate::parlement::lois_de(etat, &etat.planete).prime_support_tx_h;
    if taux == 0 {
        etat.prime_support_h = 0.0;
        return;
    }
    let du = etat.prime_support_h * f64::from(taux);
    let entier = du.floor() as i64;
    if entier <= 0 {
        return;
    }
    let caisse = (etat.aides.tresor_tx - etat.aides.verse_tx).max(0);
    let tx = entier.min(caisse);
    // Payée en entier : le reste d'un TX attend ; sinon tout part.
    etat.prime_support_h = if tx == entier {
        (du - entier as f64) / f64::from(taux)
    } else {
        0.0
    };
    if tx <= 0 {
        return;
    }
    etat.tx += tx;
    etat.aides.verse_tx += tx;
    noter(
        etat,
        instant,
        Evenement::AidePublique {
            aide: "prime_support".into(),
            tx,
        },
    );
}

/// L'aide à l'implantation : une part du prix d'un bâtiment, remboursée jusqu'au plafond par colon.
pub fn rembourser_implantation(etat: &mut EtatBase, cout_tx: i64, instant: i64) {
    let aide = etat.aides.implantation;
    let reste = aide.plafond_tx - etat.aides_recues.implantation_tx;
    let tx = verser(etat, aide, cout_tx, reste);
    if tx > 0 {
        etat.aides_recues.implantation_tx += tx;
        noter(
            etat,
            instant,
            Evenement::AidePublique {
                aide: "implantation".into(),
                tx,
            },
        );
    }
}

/// L'aide au transport local : une part des frais de livraison, jusqu'au plafond de la semaine.
pub fn rembourser_transport(etat: &mut EtatBase, frais_tx: i64, instant: i64) {
    let semaine = numero_semaine(instant);
    if etat.aides_recues.semaine != semaine {
        etat.aides_recues.semaine = semaine;
        etat.aides_recues.transport_tx = 0;
    }
    let aide = etat.aides.transport;
    let reste = aide.plafond_tx - etat.aides_recues.transport_tx;
    let tx = verser(etat, aide, frais_tx, reste);
    if tx > 0 {
        etat.aides_recues.transport_tx += tx;
        noter(
            etat,
            instant,
            Evenement::AidePublique {
                aide: "transport".into(),
                tx,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D804 : la prime Support se paie au taux voté, dans la limite du Trésor ; le reste est perdu.
    #[test]
    fn la_prime_support_se_paie_sur_le_tresor() {
        let mut etat = EtatBase::neuve(0);
        let planete = etat.planete.clone();
        etat.prime_support_h = 2.5;
        // Pas de loi : pas de prime, et les heures partent.
        payer_prime_support(&mut etat, 10);
        assert_eq!(etat.prime_support_h, 0.0);
        let lois = crate::parlement::Lois {
            prime_support_tx_h: 40,
            ..Default::default()
        };
        etat.lois.insert(planete, lois);
        etat.prime_support_h = 2.51;
        etat.aides.tresor_tx = 1000;
        let avant = etat.tx;
        payer_prime_support(&mut etat, 10);
        assert_eq!(etat.tx - avant, 100);
        assert_eq!(etat.aides.verse_tx, 100);
        assert!(
            (etat.prime_support_h - 0.01).abs() < 1e-9,
            "le reste d'un TX attend"
        );
        // Caisse trop courte : elle paie ce qu'elle a, le reste est perdu.
        etat.prime_support_h = 30.0;
        payer_prime_support(&mut etat, 20);
        assert_eq!(etat.tx - avant, 1000);
        assert_eq!(etat.prime_support_h, 0.0);
    }

    #[test]
    fn le_mandat_change_a_la_cloture_de_la_session_electorale() {
        let d = donnees();
        let n = d.parlement.ambassade.mandat_sessions;
        // Un lundi au début d'une session électorale.
        let mut t = debut_session(1_796_000_000);
        while !session_electorale(d, t) {
            t += SEMAINE_S;
        }
        let m = mandat(d, t);
        assert!(candidatures_ouvertes(d, t));
        assert!(!vote_ouvert(d, t));
        assert!(vote_ouvert(d, t + 3 * 86_400));
        assert_eq!(fin_mandat(d, t), t + 6 * 86_400);
        assert_eq!(mandat(d, t + 6 * 86_400 - 1), m);
        assert_eq!(mandat(d, t + 6 * 86_400), m + 1);
        // Le mandat suivant dure `n` sessions.
        assert_eq!(
            fin_mandat(d, t + 6 * 86_400),
            t + 6 * 86_400 + n * SEMAINE_S
        );
        assert!(!candidatures_ouvertes(d, t + SEMAINE_S));
    }

    #[test]
    fn un_programme_est_nettoye_et_borne() {
        let d = donnees();
        assert_eq!(
            programme(d, "  Moins de\npaperasse.  ").as_deref(),
            Some("Moins de paperasse.")
        );
        assert!(programme(d, "   ").is_none());
        assert!(programme(d, &"a".repeat(d.parlement.ambassade.programme_max + 1)).is_none());
    }

    #[test]
    fn les_aides_sont_payees_par_le_tresor_et_plafonnees() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        let tx = etat.tx;
        etat.aides = AidesPlanete {
            implantation: Aide {
                active: true,
                taux_pct: 15,
                plafond_tx: 200,
            },
            transport: Aide {
                active: true,
                taux_pct: 10,
                plafond_tx: 500,
            },
            tresor_tx: 1_000,
            verse_tx: 0,
        };
        rembourser_implantation(&mut etat, 1_000, 0);
        assert_eq!(etat.tx, tx + 150);
        // Le plafond par colon : 50 TX de plus seulement.
        rembourser_implantation(&mut etat, 1_000, 0);
        assert_eq!(etat.tx, tx + 200);
        rembourser_implantation(&mut etat, 1_000, 0);
        assert_eq!(etat.aides.verse_tx, 200);
        // Caisse presque vide : l'aide s'arrête à ce que le Trésor a.
        etat.aides.tresor_tx = 230;
        rembourser_transport(&mut etat, 1_000, 0);
        assert_eq!(etat.aides.verse_tx, 230);
        rembourser_transport(&mut etat, 1_000, 0);
        assert_eq!(etat.aides.verse_tx, 230);
        assert!(regler(d, "implantation", etat.aides.implantation).is_ok());
        let trop = Aide {
            active: true,
            taux_pct: 99,
            plafond_tx: 0,
        };
        assert!(regler(d, "implantation", trop).is_err());
        assert!(regler(d, "inconnue", Aide::default()).is_err());
    }
}
