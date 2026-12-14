//! La Bourse des Traders (D983 ; Jonathan, 14/12, N4 : « un bâtiment Bourse qui permet de suivre le cours de chaque
//! action d'entreprise de la Métropole, d'acheter et vendre ; il y a un genre de S&NP 500 des entreprises de Teide,
//! pareil pour les autres planètes »).
//!
//! Chaque compagnie des Métropoles a une action sur chaque planète. Son cours suit une marche au hasard déterministe
//! (le même partout, serveur comme client) : chaque jour réel, il bouge d'au plus `volatilite_pct` autour de sa
//! tendance, avec un rappel vers son prix de référence ; entre deux jours, il glisse en ligne droite. L'indice d'une
//! planète (le « S&NP ») est la moyenne de ses actions, en base 1 000. La Bourse (bâtiment en kit, Traders) achète et
//! vend, avec des frais qui baissent avec son niveau.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::types::IdBatiment;

const JOUR_S: i64 = 86_400;

/// Une compagnie cotée et son prix de référence (TX par action).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Cotee {
    pub id: String,
    pub prix: f64,
}

/// Les règles de la Bourse. PROVISOIRE (Q-K182) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBourse {
    /// Le premier jour de cotation (secondes Unix) : avant, chaque action est à son prix de référence.
    #[ts(type = "number")]
    pub epoque: i64,
    /// L'écart d'un jour sur l'autre, au plus (en % de la tendance).
    pub volatilite_pct: f64,
    /// Le rappel quotidien vers le prix de référence (0 à 1).
    pub rappel: f64,
    /// D996 : le frémissement d'heure en heure, au plus (en %), pour qu'un graphique sur 24 h ne soit pas une droite.
    #[serde(default)]
    pub horaire_pct: f64,
    /// D996 : les gestes gardés dans l'historique de la Bourse.
    #[serde(default = "historique_max")]
    pub historique_max: usize,
    /// Les frais d'un achat ou d'une vente avec une Bourse au niveau 0, en %.
    pub frais_pct: f64,
    /// En moins par niveau de la Bourse.
    pub frais_par_niveau: f64,
    /// Jamais moins.
    pub frais_min_pct: f64,
    #[serde(rename = "compagnie")]
    pub compagnies: Vec<Cotee>,
}

fn historique_max() -> usize {
    200
}

/// D996 : la sorte d'un geste à la Bourse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum GenreGeste {
    Achat,
    Vente,
    /// Une offre de prêt mise chez Floresance (le montant quitte la base).
    PretOffert,
    /// Une offre reprise avant que personne ne la prenne.
    PretRetire,
    /// Ce que les emprunteurs ont remboursé, versé au Trader.
    Remboursement,
    /// Un change fait à la Bourse.
    Change,
}

/// D996 (Jonathan : « un historique des actions entreprises » ; réponse : ses ordres et ses autres gestes de Trader) :
/// un geste à la Bourse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GesteBourse {
    #[ts(type = "number")]
    pub le: i64,
    pub genre: GenreGeste,
    /// La planète de l'action ; pour un change, la monnaie donnée.
    #[serde(default)]
    pub planete: String,
    /// La compagnie ; pour un change, la monnaie reçue.
    #[serde(default)]
    pub compagnie: String,
    /// Le nombre d'actions ; pour un change, ce qui a été reçu.
    #[serde(default)]
    pub nombre: f64,
    /// Le cours d'une action au moment de l'ordre.
    #[serde(default)]
    pub prix: f64,
    /// Ce qui est payé (achat, prêt offert, change) ou reçu (vente, prêt repris, remboursement), en TX de la planète
    /// (ou dans la monnaie donnée, pour un change).
    #[ts(type = "number")]
    pub montant_tx: i64,
    #[serde(default)]
    #[ts(type = "number")]
    pub frais_tx: i64,
    /// Une vente : ce qu'elle rapporte de plus (ou de moins) que le prix payé pour ces actions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub gain_tx: Option<i64>,
    /// Une offre de prêt : son taux et sa durée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub taux_pct: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub jours: Option<u32>,
}

impl GesteBourse {
    pub fn simple(le: i64, genre: GenreGeste, montant_tx: i64) -> Self {
        GesteBourse {
            le,
            genre,
            planete: String::new(),
            compagnie: String::new(),
            nombre: 0.0,
            prix: 0.0,
            montant_tx,
            frais_tx: 0,
            gain_tx: None,
            taux_pct: None,
            jours: None,
        }
    }
}

/// Note un geste à l'historique de la Bourse (le plus récent à la fin), qui n'en garde que les derniers.
pub fn noter(d: &Donnees, etat: &mut EtatBase, geste: GesteBourse) {
    etat.historique_bourse.push(geste);
    let max = d.ligues.bourse.historique_max.max(1);
    if etat.historique_bourse.len() > max {
        let trop = etat.historique_bourse.len() - max;
        etat.historique_bourse.drain(..trop);
    }
}

/// Les actions qu'un colon a d'une compagnie sur une planète, et ce qu'elles lui ont coûté.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Position {
    pub nombre: u32,
    /// Le prix payé pour celles qu'il garde (frais compris), en TX.
    pub cout_tx: f64,
}

/// La clé d'une action : « planète:compagnie ».
pub fn cle(planete: &str, compagnie: &str) -> String {
    format!("{planete}:{compagnie}")
}

/// Un tirage uniforme entre -1 et 1, toujours le même pour cette action et ce jour (D987 : aussi pour les monnaies).
pub(crate) fn tirage(planete: &str, compagnie: &str, jour: i64) -> f64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in planete.bytes().chain(*b":").chain(compagnie.bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut x = h ^ (jour as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// L'écart (logarithme) d'une action à son prix de référence, au début du jour `jour` de cotation.
fn ecart(r: &ReglesBourse, planete: &str, compagnie: &str, jour: i64) -> f64 {
    let mut x = 0.0;
    for j in 0..jour.max(0) {
        x = (1.0 - r.rappel) * x + r.volatilite_pct / 100.0 * tirage(planete, compagnie, j);
    }
    x
}

/// Le cours d'une action à cet instant, en TX (None : compagnie non cotée).
pub fn cours(d: &Donnees, planete: &str, compagnie: &str, instant: i64) -> Option<f64> {
    let r = &d.ligues.bourse;
    let base = r.compagnies.iter().find(|c| c.id == compagnie)?.prix;
    let depuis = (instant - r.epoque).max(0);
    let jour = depuis / JOUR_S;
    let part = (depuis % JOUR_S) as f64 / JOUR_S as f64;
    let a = ecart(r, planete, compagnie, jour);
    let b = (1.0 - r.rappel) * a + r.volatilite_pct / 100.0 * tirage(planete, compagnie, jour);
    Some(base * (a + (b - a) * part + fremissement(r, planete, compagnie, instant)).exp())
}

/// D996 : le frémissement d'heure en heure (nul avant la première cotation), en ligne droite d'une heure à l'autre.
fn fremissement(r: &ReglesBourse, planete: &str, compagnie: &str, instant: i64) -> f64 {
    if instant <= r.epoque || r.horaire_pct <= 0.0 {
        return 0.0;
    }
    let depuis = instant - r.epoque;
    let heure = depuis / 3600;
    let part = (depuis % 3600) as f64 / 3600.0;
    let cle = format!("{compagnie}#h");
    let h = |n: i64| {
        if n == 0 {
            0.0
        } else {
            tirage(planete, &cle, n)
        }
    };
    r.horaire_pct / 100.0 * (h(heure) + (h(heure + 1) - h(heure)) * part)
}

/// D996 : la courbe d'une action (ou de l'indice de la planète, sans compagnie) de `debut` à `fin`, en `points`
/// points : [instant, valeur].
pub fn serie(
    d: &Donnees,
    planete: &str,
    compagnie: Option<&str>,
    debut: i64,
    fin: i64,
    points: usize,
) -> Vec<[f64; 2]> {
    let n = points.clamp(2, 500);
    (0..n)
        .filter_map(|i| {
            let t = debut + ((fin - debut) as f64 * i as f64 / (n - 1) as f64).round() as i64;
            let v = match compagnie {
                Some(c) => cours(d, planete, c, t)?,
                None => indice(d, planete, t),
            };
            Some([t as f64, v])
        })
        .collect()
}

/// L'indice d'une planète (le « S&NP ») : la moyenne de ses actions rapportées à leur prix de référence, base 1 000.
pub fn indice(d: &Donnees, planete: &str, instant: i64) -> f64 {
    let r = &d.ligues.bourse;
    let n = r.compagnies.len().max(1) as f64;
    let somme: f64 = r
        .compagnies
        .iter()
        .filter_map(|c| cours(d, planete, &c.id, instant).map(|p| p / c.prix))
        .sum();
    1000.0 * somme / n
}

/// Les frais d'un ordre à la Bourse de ce colon, en %.
pub fn frais_pct(d: &Donnees, etat: &EtatBase) -> f64 {
    let r = &d.ligues.bourse;
    let n = f64::from(etat.niveau(IdBatiment::Bourse));
    (r.frais_pct - n * r.frais_par_niveau).max(r.frais_min_pct)
}

fn verifier(etat: &EtatBase, planete: &str, nombre: u32) -> Result<(), Refus> {
    if !etat.connecte(IdBatiment::Bourse) || !etat.installe(IdBatiment::Bourse) {
        return Err(Refus::PasInstalle);
    }
    if nombre == 0 || !crate::donnees::PLANETES_OUVERTES.contains(&planete) {
        return Err(Refus::DemandeInvalide);
    }
    Ok(())
}

/// Acheter `nombre` actions : leur cours, plus les frais.
pub fn acheter(
    d: &Donnees,
    etat: &mut EtatBase,
    planete: &str,
    compagnie: &str,
    nombre: u32,
    instant: i64,
) -> Result<(), Refus> {
    verifier(etat, planete, nombre)?;
    let prix = cours(d, planete, compagnie, instant).ok_or(Refus::DemandeInvalide)?;
    let cout = (prix * f64::from(nombre) * (1.0 + frais_pct(d, etat) / 100.0) - 1e-9).ceil() as i64;
    // D987 : les actions d'une autre planète se paient dans sa monnaie.
    crate::change::debiter(etat, planete, cout)?;
    let p = etat
        .portefeuille
        .entry(cle(planete, compagnie))
        .or_default();
    p.nombre += nombre;
    p.cout_tx += cout as f64;
    noter(
        d,
        etat,
        GesteBourse {
            planete: planete.to_string(),
            compagnie: compagnie.to_string(),
            nombre: f64::from(nombre),
            prix,
            frais_tx: cout - (prix * f64::from(nombre)).round() as i64,
            ..GesteBourse::simple(instant, GenreGeste::Achat, cout)
        },
    );
    Ok(())
}

/// Vendre `nombre` actions : leur cours, moins les frais.
pub fn vendre(
    d: &Donnees,
    etat: &mut EtatBase,
    planete: &str,
    compagnie: &str,
    nombre: u32,
    instant: i64,
) -> Result<(), Refus> {
    verifier(etat, planete, nombre)?;
    let prix = cours(d, planete, compagnie, instant).ok_or(Refus::DemandeInvalide)?;
    let frais = frais_pct(d, etat);
    let k = cle(planete, compagnie);
    let p = etat.portefeuille.get_mut(&k).ok_or(Refus::ObjetAbsent)?;
    if p.nombre < nombre {
        return Err(Refus::ObjetAbsent);
    }
    // Le coût de celles qui partent, au prorata.
    let cout_part = p.cout_tx * f64::from(nombre) / f64::from(p.nombre);
    p.cout_tx -= cout_part;
    p.nombre -= nombre;
    if p.nombre == 0 {
        etat.portefeuille.remove(&k);
    }
    let gain = (prix * f64::from(nombre) * (1.0 - frais / 100.0) + 1e-9).floor() as i64;
    crate::change::crediter(etat, planete, gain);
    noter(
        d,
        etat,
        GesteBourse {
            planete: planete.to_string(),
            compagnie: compagnie.to_string(),
            nombre: f64::from(nombre),
            prix,
            frais_tx: (prix * f64::from(nombre)).round() as i64 - gain,
            gain_tx: Some(gain - cout_part.round() as i64),
            ..GesteBourse::simple(instant, GenreGeste::Vente, gain)
        },
    );
    Ok(())
}

/// Une action vue à la Bourse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CoursVu {
    pub planete: String,
    pub compagnie: String,
    pub prix: f64,
    /// L'écart avec il y a 24 h, en %.
    pub variation_pct: f64,
}

/// Ce que montre la Bourse : les cours de chaque planète, les indices et les frais.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueBourse {
    /// Les planètes ouvertes, la sienne d'abord.
    pub planetes: Vec<String>,
    pub cours: Vec<CoursVu>,
    pub indices: BTreeMap<String, f64>,
    /// L'écart de chaque indice avec il y a 24 h, en %.
    pub variations_indices: BTreeMap<String, f64>,
    pub frais_pct: f64,
}

/// La Bourse à cet instant (None si la base n'en a pas).
pub fn vue(d: &Donnees, etat: &EtatBase, instant: i64) -> Option<VueBourse> {
    if !etat.installe(IdBatiment::Bourse) {
        return None;
    }
    let mut cours_vus = Vec::new();
    let mut indices = BTreeMap::new();
    let mut variations_indices = BTreeMap::new();
    // Les planètes ouvertes (D893), la sienne d'abord.
    let mut planetes: Vec<String> = vec![d.planete.clone()];
    planetes.extend(
        crate::donnees::PLANETES_OUVERTES
            .iter()
            .filter(|&&p| p != d.planete)
            .map(|p| p.to_string()),
    );
    for p in &planetes {
        for c in &d.ligues.bourse.compagnies {
            let prix = cours(d, p, &c.id, instant).unwrap_or(c.prix);
            let hier = cours(d, p, &c.id, instant - JOUR_S).unwrap_or(c.prix);
            cours_vus.push(CoursVu {
                planete: p.clone(),
                compagnie: c.id.clone(),
                prix,
                variation_pct: (prix / hier.max(1e-9) - 1.0) * 100.0,
            });
        }
        let i = indice(d, p, instant);
        let hier = indice(d, p, instant - JOUR_S);
        indices.insert(p.clone(), i);
        variations_indices.insert(p.clone(), (i / hier.max(1e-9) - 1.0) * 100.0);
    }
    Some(VueBourse {
        planetes,
        cours: cours_vus,
        indices,
        variations_indices,
        frais_pct: frais_pct(d, etat),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    const T: i64 = 1_797_206_400;

    fn trader() -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.ligue = Some(crate::types::Ligue::Trader);
        etat.installes.push(IdBatiment::Bourse);
        etat.tx = 100_000;
        etat
    }

    #[test]
    fn le_cours_bouge_peu_et_reste_le_meme() {
        let d = donnees();
        let r = &d.ligues.bourse;
        let c = &r.compagnies[0];
        assert_eq!(cours(d, "teide", &c.id, r.epoque - 10), Some(c.prix));
        let a = cours(d, "teide", &c.id, T).unwrap();
        assert_eq!(cours(d, "teide", &c.id, T), Some(a));
        // D'un jour sur l'autre, au plus la volatilité (et deux frémissements horaires, D996).
        let b = cours(d, "teide", &c.id, T + JOUR_S).unwrap();
        assert!(
            (b / a - 1.0).abs() <= (r.volatilite_pct + 2.0 * r.horaire_pct) / 100.0 * 1.2,
            "{a} → {b}"
        );
        // Pas le même cours sur une autre planète.
        assert_ne!(cours(d, "aliare", &c.id, T), Some(a));
        // Sur un an, il reste autour de sa référence (le rappel).
        let loin = cours(d, "teide", &c.id, T + 365 * JOUR_S).unwrap();
        assert!(loin > c.prix * 0.5 && loin < c.prix * 2.0, "{loin}");
        assert!(cours(d, "teide", "inconnue", T).is_none());
        let i = indice(d, "teide", T);
        assert!(i > 700.0 && i < 1400.0, "{i}");
    }

    #[test]
    fn la_courbe_fremit_d_heure_en_heure() {
        let d = donnees();
        let c = &d.ligues.bourse.compagnies[0].id;
        let s = serie(d, "teide", Some(c), T, T + JOUR_S, 25);
        assert_eq!(s.len(), 25);
        assert_eq!(s[0][1], cours(d, "teide", c, T).unwrap());
        // Pas une droite sur 24 h : les pentes changent d'une heure à l'autre.
        let pentes: Vec<f64> = s.windows(2).map(|w| w[1][1] - w[0][1]).collect();
        assert!(pentes.windows(2).any(|p| (p[0] - p[1]).abs() > 1e-6));
        let i = serie(d, "teide", None, T, T + 7 * JOUR_S, 8);
        assert_eq!(i[7][1], indice(d, "teide", T + 7 * JOUR_S));
        // L'historique ne garde que les derniers gestes.
        let mut etat = trader();
        for k in 0..d.ligues.bourse.historique_max + 5 {
            noter(
                d,
                &mut etat,
                GesteBourse::simple(k as i64, GenreGeste::Remboursement, 1),
            );
        }
        assert_eq!(etat.historique_bourse.len(), d.ligues.bourse.historique_max);
        assert_eq!(etat.historique_bourse[0].le, 5);
    }

    #[test]
    fn acheter_et_revendre_des_actions() {
        let d = donnees();
        let c = d.ligues.bourse.compagnies[0].id.clone();
        let mut etat = trader();
        etat.installes.retain(|b| *b != IdBatiment::Bourse);
        assert_eq!(
            acheter(d, &mut etat, "teide", &c, 10, T),
            Err(Refus::PasInstalle)
        );
        etat.installes.push(IdBatiment::Bourse);
        let avant = etat.tx;
        acheter(d, &mut etat, "teide", &c, 10, T).unwrap();
        let paye = avant - etat.tx;
        let prix = cours(d, "teide", &c, T).unwrap();
        assert!(paye as f64 > prix * 10.0);
        assert_eq!(etat.portefeuille[&cle("teide", &c)].nombre, 10);
        assert_eq!(
            vendre(d, &mut etat, "teide", &c, 11, T),
            Err(Refus::ObjetAbsent)
        );
        vendre(d, &mut etat, "teide", &c, 10, T).unwrap();
        // Acheter et revendre aussitôt coûte les frais.
        assert!(etat.tx < avant);
        // D996 : les deux ordres sont à l'historique ; la vente dit sa perte (les frais).
        let h = &etat.historique_bourse;
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].genre, GenreGeste::Achat);
        assert_eq!(h[0].montant_tx, paye);
        assert_eq!(h[1].genre, GenreGeste::Vente);
        assert!(h[1].gain_tx.unwrap() < 0);
        assert_eq!(
            h[1].montant_tx + h[1].frais_tx,
            (prix * 10.0).round() as i64
        );
        assert!(etat.portefeuille.is_empty());
        let vue = vue(d, &etat, T).unwrap();
        assert_eq!(
            vue.cours.len(),
            crate::donnees::PLANETES_OUVERTES.len() * d.ligues.bourse.compagnies.len()
        );
    }
}
