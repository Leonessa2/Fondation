//! D1537 : les imprévus de la colonie. Un au plus par période après la dernière réponse, jamais empilés : le joueur absent en
//! trouve un à son retour. Chaque réponse dit d'avance ce qu'elle coûte, ce qu'elle rapporte et ses chances. Les imprévus, leurs
//! réponses et leurs suites sont dans `donnees/incidents.toml` ; leurs mots, dans les textes du client.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::Hasard;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::IdBatiment;

fn cent() -> f64 {
    100.0
}

/// Ce qui peut arriver après une réponse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct IssueIncident {
    /// Ses chances ; celles d'une réponse font 100.
    #[serde(default = "cent")]
    pub pct: f64,
    #[serde(default)]
    #[ts(type = "number")]
    pub tx: i64,
    #[serde(default)]
    pub objets: BTreeMap<String, f64>,
    /// Points de dégâts pris par la base (négatif : réparés).
    #[serde(default)]
    pub degats_pct: f64,
    /// Une machine s'arrête, comme sous une horde (D1536).
    #[serde(default)]
    pub breche: bool,
    /// La Centrale est remise à neuf.
    #[serde(default)]
    pub centrale: bool,
}

/// Une réponse possible : son prix, et ce qui peut arriver.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct OptionIncident {
    pub id: String,
    #[serde(default)]
    #[ts(type = "number")]
    pub cout_tx: i64,
    #[serde(default)]
    pub cout_objets: BTreeMap<String, f64>,
    pub issue: Vec<IssueIncident>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Incident {
    pub id: String,
    /// Il ne se propose que si la colonie a ce bâtiment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub batiment: Option<IdBatiment>,
    pub option: Vec<OptionIncident>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesIncidents {
    /// Le temps, après une réponse, avant le suivant.
    #[ts(type = "number")]
    pub periode_s: i64,
    /// Un imprévu ne revient pas avant tant d'autres.
    pub souvenir: usize,
    /// Les montants montent de cette part par niveau de la colonie.
    pub par_niveau: f64,
    pub incident: Vec<Incident>,
}

/// Où en est la colonie de ses imprévus.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatIncidents {
    /// L'heure de la dernière réponse.
    #[ts(type = "number")]
    pub le: i64,
    /// Combien ont eu leur réponse.
    pub n: u32,
    /// Les derniers, du plus ancien au plus récent.
    #[serde(default)]
    pub vus: Vec<String>,
}

/// L'imprévu proposé en ce moment, aux montants de la colonie : pour l'interface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IncidentOuvert {
    pub id: String,
    pub option: Vec<OptionIncident>,
}

fn regles(d: &Donnees) -> &ReglesIncidents {
    &d.incidents
}

/// La graine d'un imprévu : la même tant qu'il n'a pas sa réponse.
fn hasard(etat: &EtatBase, sorte: usize) -> Hasard {
    let base = etat.planete.bytes().map(i64::from).sum::<i64>();
    let n = i64::from(etat.incidents.n);
    Hasard::nouveau(n * 7_919 + base, etat.emplacement as usize, sorte)
}

fn propose<'a>(d: &'a Donnees, etat: &EtatBase, maintenant: i64) -> Option<&'a Incident> {
    let r = regles(d);
    let premiere = etat.vague.as_ref().is_some_and(|v| v.premiere);
    if etat.tutoriel < TUTO_LIBRE || premiere || maintenant < etat.incidents.le + r.periode_s {
        return None;
    }
    let siens: Vec<&Incident> = r
        .incident
        .iter()
        .filter(|i| i.batiment.is_none_or(|b| etat.relie(b)))
        .filter(|i| !etat.incidents.vus.contains(&i.id))
        .collect();
    let rang = (hasard(etat, 120).suivant() * siens.len() as f64) as usize;
    siens.get(rang.min(siens.len().checked_sub(1)?)).copied()
}

/// Les montants d'une réponse, à la mesure de la colonie. Ce qui se compte à l'unité ne change pas.
fn a_la_mesure(d: &Donnees, etat: &EtatBase, option: &OptionIncident) -> OptionIncident {
    let k = 1.0 + regles(d).par_niveau * f64::from(etat.niveau_base());
    let tx = |n: i64| ((n as f64 * k) / 10.0).round() as i64 * 10;
    let objets = |l: &BTreeMap<String, f64>| {
        l.iter()
            .map(|(o, q)| {
                let vrac = d.objet(o).is_some_and(|f| f.vrac);
                let q = if vrac {
                    ((q * k) / 10.0).round() * 10.0
                } else {
                    *q
                };
                (o.clone(), q)
            })
            .collect()
    };
    let mut o = option.clone();
    o.cout_tx = tx(o.cout_tx);
    o.cout_objets = objets(&o.cout_objets);
    for i in &mut o.issue {
        i.tx = tx(i.tx);
        i.objets = objets(&i.objets);
    }
    o
}

/// L'imprévu qui attend le joueur (aucun : rien ne se passe).
pub fn ouvert(d: &Donnees, etat: &EtatBase, maintenant: i64) -> Option<IncidentOuvert> {
    let i = propose(d, etat, maintenant)?;
    Some(IncidentOuvert {
        id: i.id.clone(),
        option: i.option.iter().map(|o| a_la_mesure(d, etat, o)).collect(),
    })
}

/// Le joueur répond : il paie, et ce qui arrive est tiré au sort.
pub fn repondre(
    d: &Donnees,
    etat: &mut EtatBase,
    incident: &str,
    option: &str,
    maintenant: i64,
) -> Result<(), Refus> {
    let pose = propose(d, etat, maintenant)
        .filter(|i| i.id == incident)
        .ok_or(Refus::DemandeInvalide)?;
    let (rang, choisie) = pose
        .option
        .iter()
        .enumerate()
        .find(|(_, o)| o.id == option)
        .ok_or(Refus::DemandeInvalide)?;
    let o = a_la_mesure(d, etat, choisie);
    if etat.tx < o.cout_tx {
        return Err(Refus::TxInsuffisants);
    }
    if o.cout_objets.iter().any(|(x, q)| etat.stock(x) + 1e-9 < *q) {
        return Err(Refus::ObjetAbsent);
    }
    let mut tirage = hasard(etat, 121 + rang).suivant() * 100.0;
    let mut issue = o.issue.len() - 1;
    for (k, i) in o.issue.iter().enumerate() {
        tirage -= i.pct;
        if tirage < 0.0 {
            issue = k;
            break;
        }
    }
    etat.tx -= o.cout_tx;
    for (x, q) in &o.cout_objets {
        etat.ajouter(x, -q);
    }
    let i = &o.issue[issue];
    etat.tx += i.tx;
    for (x, q) in &i.objets {
        etat.ajouter(x, *q);
    }
    etat.degats_pct = (etat.degats_pct + i.degats_pct).clamp(0.0, 95.0_f64.max(etat.degats_pct));
    if i.centrale {
        if let Some(c) = etat.batiments.get_mut(&IdBatiment::Centrale) {
            c.integrite = 100.0;
        }
    }
    let breche = if i.breche {
        crate::breche::ouvrir(d, etat, true)
    } else {
        None
    };
    let fait = crate::journal::Evenement::Incident {
        id: incident.to_string(),
        option: option.to_string(),
        issue,
        tx: i.tx - o.cout_tx,
        breche,
    };
    crate::journal::noter(etat, maintenant, fait);
    let e = &mut etat.incidents;
    e.le = maintenant;
    e.n += 1;
    e.vus.push(incident.to_string());
    let trop = e.vus.len().saturating_sub(regles(d).souvenir);
    e.vus.drain(..trop);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    const T: i64 = 1_800_000_000;

    fn base() -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat.degats_pct = 0.0;
        etat.vague = None;
        etat.tx = 5_000;
        for o in ["carburant", "charbon", "plaque", "munitions_magique"] {
            etat.ajouter(o, 1_000.0);
        }
        etat
    }

    /// Les données tiennent debout : des chances qui font 100, des objets connus, et toujours une réponse gratuite.
    #[test]
    fn les_imprevus_sont_bien_ecrits() {
        let d = donnees();
        let r = regles(d);
        assert!(r.incident.len() > r.souvenir + 2);
        for i in &r.incident {
            assert!((2..=3).contains(&i.option.len()), "{}", i.id);
            assert!(
                i.option
                    .iter()
                    .any(|o| o.cout_tx == 0 && o.cout_objets.is_empty()),
                "{} : aucune réponse gratuite",
                i.id
            );
            for o in &i.option {
                let somme: f64 = o.issue.iter().map(|x| x.pct).sum();
                assert!((somme - 100.0).abs() < 1e-9, "{} {}", i.id, o.id);
                for x in o
                    .cout_objets
                    .keys()
                    .chain(o.issue.iter().flat_map(|x| x.objets.keys()))
                {
                    assert!(d.objet(x).is_some(), "{x}");
                }
            }
        }
    }

    #[test]
    fn un_seul_imprevu_attend_au_retour() {
        let d = donnees();
        let mut etat = base();
        let vu = ouvert(d, &etat, T).unwrap();
        // Tant qu'il n'a pas sa réponse, c'est le même, même des jours plus tard.
        assert_eq!(ouvert(d, &etat, T + 5 * 86_400).unwrap().id, vu.id);
        let o = &vu.option[0];
        repondre(d, &mut etat, &vu.id, &o.id, T).unwrap();
        assert!(ouvert(d, &etat, T + 3_600).is_none());
        assert_eq!(
            repondre(d, &mut etat, &vu.id, &o.id, T + 1),
            Err(Refus::DemandeInvalide)
        );
        let suivant = ouvert(d, &etat, T + regles(d).periode_s).unwrap();
        assert_ne!(suivant.id, vu.id);
    }

    #[test]
    fn rien_pendant_la_prise_en_main_ni_avant_la_premiere_horde() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE - 1;
        assert!(ouvert(d, &etat, T).is_none());
        etat.tutoriel = TUTO_LIBRE;
        etat.vague = Some(crate::combat::Vague {
            ruche: 0,
            arrivee: T + 1_800,
            unites: Vec::new(),
            aerienne: false,
            tutoriel: true,
            premiere: true,
        });
        assert!(ouvert(d, &etat, T).is_none());
        etat.vague = None;
        assert!(ouvert(d, &etat, T).is_some());
    }

    #[test]
    fn une_reponse_se_paie_et_rapporte() {
        let d = donnees();
        let mut vus = std::collections::BTreeSet::new();
        let mut etat = base();
        for k in 0..60 {
            let t = T + k * regles(d).periode_s;
            etat.tx = 5_000;
            let i = ouvert(d, &etat, t).unwrap();
            vus.insert(i.id.clone());
            let o = i.option[k as usize % i.option.len()].clone();
            let avant = etat.tx;
            repondre(d, &mut etat, &i.id, &o.id, t).unwrap();
            let possibles: Vec<i64> = o.issue.iter().map(|x| x.tx - o.cout_tx).collect();
            assert!(possibles.contains(&(etat.tx - avant)), "{} {}", i.id, o.id);
            for objet in ["carburant", "charbon", "plaque", "munitions_magique"] {
                etat.ajouter(objet, 1_000.0);
            }
            for b in etat.batiments.values_mut() {
                // D1543 : un imprévu met en panne, il n'ouvre pas de brèche.
                assert!(b.breche == 0.0 || b.panne);
                b.breche = 0.0;
                b.panne = false;
            }
            etat.degats_pct = 0.0;
        }
        assert_eq!(
            vus.len(),
            regles(d).incident.len(),
            "tous finissent par venir"
        );
    }

    #[test]
    fn sans_de_quoi_payer_la_reponse_est_refusee() {
        let d = donnees();
        let mut etat = base();
        etat.tx = 0;
        etat.entrepot.clear();
        for k in 0..20 {
            let t = T + k * regles(d).periode_s;
            let i = ouvert(d, &etat, t).unwrap();
            for o in &i.option {
                if o.cout_tx > 0 || !o.cout_objets.is_empty() {
                    assert!(repondre(d, &mut etat, &i.id, &o.id, t).is_err());
                }
            }
            let gratuite = i
                .option
                .iter()
                .rfind(|o| o.cout_tx == 0 && o.cout_objets.is_empty())
                .unwrap();
            repondre(d, &mut etat, &i.id, &gratuite.id, t).unwrap();
            etat.tx = 0;
            etat.entrepot.clear();
        }
    }
}
