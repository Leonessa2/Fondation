//! Le Parlement de chaque planète (BIBLE §12.3, D23, D290, D649), première version. Une session par
//! semaine, du lundi au dimanche (temps universel, comme les saisons) : J1–J3 débat, J4–J6 vote
//! (modifiable jusqu'à la clôture), J7 promulgation. Les lois en jeu sont celles de
//! `donnees/parlement.toml` ; une loi change si le quorum est atteint, sinon la règle reste. Le serveur
//! garde les votes, promulgue, tient le Trésor public, et écrit les lois en vigueur dans chaque base
//! avant ses actions. Les taxes votées payées par le joueur attendent dans `taxes_tresor` que le serveur
//! les verse au Trésor de leur planète.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::saisons::{fin_saison, numero_semaine, SEMAINE_S};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierParlement {
    pub quorum_pct: u32,
    #[serde(rename = "loi")]
    pub lois: Vec<FicheLoi>,
}

/// Une loi votée : ses options (des valeurs), et celle qui vaut tant que rien n'a été voté.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheLoi {
    pub id: String,
    pub options: Vec<u32>,
    pub defaut: usize,
}

/// Les lois en vigueur sur une planète.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Lois {
    pub taxe_exotique_pct: u32,
    pub traders_ouverts: bool,
    pub taxe_traders_pct: u32,
    /// La prime Support, en TX par interception d'un pillard en série (D751, D858) ; 0 : pas de prime.
    #[serde(default, alias = "prime_support_tx_h")]
    pub prime_support_tx: u32,
    /// La taxe des Superviseurs sur les ventes entre colons au Comptoir, en pour mille (D807).
    #[serde(default)]
    pub taxe_superviseurs_pm: u32,
    /// D876 : les points de classement à partir desquels un colon sort du programme d'aide aux nouveaux de la
    /// Capitale (des grades provisoires, en attendant les vrais grades, Q-K71).
    #[serde(default = "aide_nouveaux_defaut")]
    pub aide_nouveaux_points: u32,
    /// D1161 (lot T7) : l'atelier que la Capitale sert d'abord (0 munitions, 1 carburant, 2 plaques, 3 réparations,
    /// 4 Caserne ; `decideur_etat::Priorite`).
    #[serde(default)]
    pub priorite_capitale: u32,
    /// D1161 : le secteur ravitaillé d'abord (0 : le bastion le plus entamé ; 1 nord, 2 est, 3 sud, 4 ouest).
    #[serde(default)]
    pub front_prioritaire: u32,
    /// D1161 : la part (%) de la caisse du Trésor promise chaque jour en primes des besoins de la Capitale.
    #[serde(default = "budget_front_defaut")]
    pub budget_front_pct: u32,
    /// D1161 : la mobilisation (les ateliers de la Capitale prennent leur électricité avant les abonnés, D1156).
    #[serde(default = "mobilisation_defaut")]
    pub mobilisation: bool,
}

/// D1161 : la part de la caisse promise aux besoins tant que rien n'est voté.
pub const BUDGET_FRONT_DEFAUT: u32 = 50;

fn budget_front_defaut() -> u32 {
    BUDGET_FRONT_DEFAUT
}

fn mobilisation_defaut() -> bool {
    true
}

/// Le palier de sortie du programme d'aide tant que rien n'est voté : celui du grade Major (D876).
pub const AIDE_NOUVEAUX_DEFAUT: u32 = 1500;

fn aide_nouveaux_defaut() -> u32 {
    AIDE_NOUVEAUX_DEFAUT
}

impl Default for Lois {
    fn default() -> Self {
        Lois {
            taxe_exotique_pct: 0,
            traders_ouverts: true,
            taxe_traders_pct: 0,
            prime_support_tx: 0,
            taxe_superviseurs_pm: 0,
            aide_nouveaux_points: AIDE_NOUVEAUX_DEFAUT,
            priorite_capitale: 0,
            front_prioritaire: 0,
            budget_front_pct: BUDGET_FRONT_DEFAUT,
            mobilisation: true,
        }
    }
}

/// Les lois qui découlent des options en vigueur (`choix` : loi → rang de l'option ; une loi absente
/// garde son option par défaut).
pub fn lois(d: &Donnees, choix: &BTreeMap<String, usize>) -> Lois {
    let valeur = |id: &str| {
        d.parlement
            .lois
            .iter()
            .find(|l| l.id == id)
            .and_then(|l| l.options.get(choix.get(id).copied().unwrap_or(l.defaut)))
            .copied()
    };
    let mut lois = Lois::default();
    if let Some(v) = valeur("taxe_exotique") {
        lois.taxe_exotique_pct = v;
    }
    if let Some(v) = valeur("traders_etrangers") {
        lois.traders_ouverts = v != 0;
    }
    if let Some(v) = valeur("taxe_traders") {
        lois.taxe_traders_pct = v;
    }
    if let Some(v) = valeur("prime_support") {
        lois.prime_support_tx = v;
    }
    if let Some(v) = valeur("taxe_superviseurs") {
        lois.taxe_superviseurs_pm = v;
    }
    if let Some(v) = valeur("aide_nouveaux") {
        lois.aide_nouveaux_points = v;
    }
    if let Some(v) = valeur("priorite_capitale") {
        lois.priorite_capitale = v;
    }
    if let Some(v) = valeur("front_prioritaire") {
        lois.front_prioritaire = v;
    }
    if let Some(v) = valeur("budget_front") {
        lois.budget_front_pct = v;
    }
    if let Some(v) = valeur("effort_de_guerre") {
        lois.mobilisation = v != 0;
    }
    lois
}

/// Les lois d'une planète, telles que le serveur les a écrites dans la base.
pub fn lois_de(etat: &EtatBase, planete: &str) -> Lois {
    etat.lois.get(planete).copied().unwrap_or_default()
}

/// Une taxe votée, payée : elle attend d'être versée au Trésor public de sa planète.
pub fn verser(etat: &mut EtatBase, planete: &str, tx: i64) {
    if tx > 0 {
        *etat.taxes_tresor.entry(planete.to_string()).or_insert(0) += tx;
    }
}

/// Le numéro de la session à l'instant `t` (une par semaine).
pub fn session(t: i64) -> i64 {
    numero_semaine(t)
}

/// Le début de la session (lundi 0 h).
pub fn debut_session(t: i64) -> i64 {
    fin_saison(t) - SEMAINE_S
}

/// Le jour de la session, de 0 (J1) à 6 (J7).
pub fn jour(t: i64) -> u32 {
    ((t - debut_session(t)) / 86_400).clamp(0, 6) as u32
}

/// Vrai pendant les jours de vote (J4 à J6).
pub fn vote_ouvert(t: i64) -> bool {
    (3..=5).contains(&jour(t))
}

/// La clôture du vote de la session de `t` (fin de J6).
pub fn cloture(t: i64) -> i64 {
    debut_session(t) + 6 * 86_400
}

/// Les voix qu'il faut pour qu'une loi change : `quorum_pct` des colons actifs, au moins une.
pub fn quorum(d: &Donnees, actifs: u32) -> u32 {
    (actifs * d.parlement.quorum_pct).div_ceil(100).max(1)
}

/// L'option adoptée : la plus votée si le quorum est atteint ; sinon, ou à égalité en tête, celle en
/// vigueur reste.
pub fn adoptee(d: &Donnees, voix: &[u32], en_vigueur: usize, actifs: u32) -> usize {
    let total: u32 = voix.iter().sum();
    if total < quorum(d, actifs) {
        return en_vigueur;
    }
    let max = voix.iter().copied().max().unwrap_or(0);
    let en_tete: Vec<usize> = (0..voix.len()).filter(|&i| voix[i] == max).collect();
    if en_tete.len() == 1 {
        en_tete[0]
    } else {
        en_vigueur
    }
}

/// Une session close et promulguée : les colons actifs à la clôture, et les voix de chaque loi.
#[derive(Debug, Clone, Default)]
pub struct SessionClose {
    pub session: i64,
    pub actifs: u32,
    pub voix: BTreeMap<String, Vec<u32>>,
}

/// Ce qu'une session a fait d'une loi mise aux voix (D698).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Issue {
    /// La plus votée, différente de la règle d'avant : elle la remplace.
    Adoptee,
    /// La plus votée est la règle déjà en vigueur : rien ne change.
    Maintenue,
    /// Trop peu de voix : la règle reste.
    SansQuorum,
    /// Égalité en tête : la règle reste.
    Egalite,
}

/// Une ligne du registre des lois (D698, maquette « Capitale · Décrets et registre »).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct EntreeRegistre {
    /// Numéro d'ordre, de 1 à la première loi mise aux voix sur la planète.
    pub numero: u32,
    #[ts(type = "number")]
    pub session: i64,
    pub loi: String,
    /// Le rang de l'option la plus votée (celle en vigueur en cas d'égalité).
    pub choix: usize,
    /// La part des voix pour cette option, en %.
    pub pour_pct: u32,
    pub voix: u32,
    pub issue: Issue,
    /// Une loi adoptée qui s'applique encore (sinon remplacée depuis).
    pub en_vigueur: bool,
}

/// Le registre des lois d'une planète, refait à partir des sessions closes dans l'ordre, comme la
/// promulgation les a jouées (même quorum, même règle d'égalité). Le plus récent d'abord.
pub fn registre(d: &Donnees, sessions: &[SessionClose]) -> Vec<EntreeRegistre> {
    let mut ordre: Vec<&SessionClose> = sessions.iter().collect();
    ordre.sort_by_key(|s| s.session);
    let mut actuel: BTreeMap<&str, usize> = d
        .parlement
        .lois
        .iter()
        .map(|l| (l.id.as_str(), l.defaut))
        .collect();
    let mut lignes: Vec<EntreeRegistre> = Vec::new();
    for s in ordre {
        for loi in &d.parlement.lois {
            let Some(voix) = s.voix.get(&loi.id) else {
                continue;
            };
            let total: u32 = voix.iter().sum();
            if total == 0 {
                continue;
            }
            let avant = actuel[loi.id.as_str()];
            let apres = adoptee(d, voix, avant, s.actifs);
            let max = voix.iter().copied().max().unwrap_or(0);
            let en_tete: Vec<usize> = (0..voix.len()).filter(|&i| voix[i] == max).collect();
            let (choix, issue) = if total < quorum(d, s.actifs) {
                (en_tete[0], Issue::SansQuorum)
            } else if en_tete.len() > 1 {
                (avant, Issue::Egalite)
            } else if apres == avant {
                (apres, Issue::Maintenue)
            } else {
                (apres, Issue::Adoptee)
            };
            actuel.insert(loi.id.as_str(), apres);
            lignes.push(EntreeRegistre {
                numero: lignes.len() as u32 + 1,
                session: s.session,
                loi: loi.id.clone(),
                choix,
                pour_pct: voix.get(choix).copied().unwrap_or(0) * 100 / total,
                voix: total,
                issue,
                en_vigueur: false,
            });
        }
    }
    // La dernière adoption de chaque loi s'applique encore.
    for loi in &d.parlement.lois {
        if let Some(l) = lignes
            .iter_mut()
            .rev()
            .find(|l| l.loi == loi.id && l.issue == Issue::Adoptee)
        {
            l.en_vigueur = l.choix == actuel[loi.id.as_str()];
        }
    }
    lignes.reverse();
    lignes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn une_loi_change_seulement_avec_le_quorum() {
        let d = donnees();
        // 10 colons actifs, quorum 30 % : 3 voix.
        assert_eq!(quorum(d, 10), 3);
        assert_eq!(adoptee(d, &[0, 2, 0], 0, 10), 0);
        assert_eq!(adoptee(d, &[1, 2, 0], 0, 10), 1);
        // À égalité en tête, la règle reste.
        assert_eq!(adoptee(d, &[2, 2, 0], 2, 10), 2);
        let choix = BTreeMap::from([
            ("taxe_exotique".to_string(), 2),
            ("traders_etrangers".to_string(), 1),
        ]);
        let l = lois(d, &choix);
        assert_eq!(l.taxe_exotique_pct, 10);
        assert!(!l.traders_ouverts);
        assert_eq!(lois(d, &BTreeMap::new()), Lois::default());
        // D804 : la prime Support, 40 TX par heure si la loi passe.
        let choix = BTreeMap::from([("prime_support".to_string(), 1)]);
        assert_eq!(lois(d, &choix).prime_support_tx, 150);
    }

    #[test]
    fn la_session_suit_la_semaine() {
        let lundi = debut_session(1_796_000_000);
        assert_eq!(jour(lundi), 0);
        assert!(!vote_ouvert(lundi + 2 * 86_400));
        assert!(vote_ouvert(lundi + 3 * 86_400));
        assert!(vote_ouvert(lundi + 6 * 86_400 - 1));
        assert!(!vote_ouvert(lundi + 6 * 86_400));
        assert_eq!(session(lundi + 7 * 86_400), session(lundi) + 1);
    }

    /// D698 : le registre refait la promulgation, session après session.
    #[test]
    fn le_registre_suit_les_sessions() {
        let d = donnees();
        let s = |session, actifs, voix: Vec<u32>| SessionClose {
            session,
            actifs,
            voix: BTreeMap::from([("taxe_exotique".to_string(), voix)]),
        };
        let sessions = vec![
            // 10 actifs, quorum 3 : 2 voix ne suffisent pas.
            s(5, 10, vec![0, 2, 0, 0, 0, 0, 0]),
            // Adoptée : 10 %.
            s(6, 10, vec![1, 0, 3, 0, 0, 0, 0]),
            // Égalité en tête : 10 % reste.
            s(7, 10, vec![2, 0, 0, 2, 0, 0, 0]),
            // Adoptée : 5 %, la loi de la session 6 est remplacée.
            s(8, 4, vec![0, 3, 1, 0, 0, 0, 0]),
            // La majorité garde 5 %.
            s(9, 4, vec![0, 2, 0, 0, 0, 0, 0]),
        ];
        let r = registre(d, &sessions);
        let issues: Vec<Issue> = r.iter().map(|l| l.issue).collect();
        assert_eq!(
            issues,
            vec![
                Issue::Maintenue,
                Issue::Adoptee,
                Issue::Egalite,
                Issue::Adoptee,
                Issue::SansQuorum
            ]
        );
        assert_eq!(r[0].numero, 5);
        assert_eq!(r[1].choix, 1);
        assert_eq!(r[1].pour_pct, 75);
        assert!(r[1].en_vigueur);
        assert!(!r[3].en_vigueur);
        assert_eq!(r[2].choix, 2);
        assert_eq!(r[4].choix, 1);
    }

    /// D290 : vendre de l'exotique étranger rapporte moins, la taxe attend le Trésor.
    #[test]
    fn la_taxe_sur_l_exotique_etranger_va_au_tresor() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.commandes.clear();
        etat.ajouter("aliarium", 100.0);
        let choix = BTreeMap::from([("taxe_exotique".to_string(), 4)]);
        etat.lois.insert("teide".to_string(), lois(d, &choix));
        let vendre = crate::actions::Action::Vendre {
            objet: "aliarium".into(),
            compagnie: "sellr".into(),
            quantite: 100.0,
        };
        let t = etat.calcule_le;
        crate::actions::jouer_avec(d, &mut etat, &vendre, t).unwrap();
        assert!(etat.taxes_tresor.get("teide").copied().unwrap_or(0) > 0);
    }
}
