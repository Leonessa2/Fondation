//! D1179 (Preda, 18/12 : « pour que tu puisses mener les gouvernements de chaque planète ainsi que les zergs ») : les
//! ordres de chaque camp d'une planète (étude ETUDE-SDK-RUST-ESSAIM.md, § 7 ter, premier lot : E1, E2, E3 ; G1, G7).
//! Un stratège (Claude, un outil, ou personne) les pose à côté du jeu ; le serveur les garde et le moteur les lit comme
//! des données, toujours **bornées** : un ordre hors bornes est ramené dans les bornes, et la correction est dite. Sans
//! ordre, ou un ordre expiré, ce sont les règles d'avant qui jouent : le jeu tourne sans stratège.
//!
//! Interdits (§ 7 ter) : la taille des hordes, les dégâts, la vitesse, la production, l'argent des colons, les combats.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;

/// Un ordre dure au plus ce temps (secondes) ; sans durée, un jour.
pub const DUREE_MAX_S: i64 = 3 * 86_400;
pub const DUREE_DEFAUT_S: i64 = 86_400;
/// Les facteurs des ordres de l'Esprit vont de ×0 à ×2.
pub const FACTEUR_MAX: f64 = 2.0;
/// Le Gouvernement nomme au plus tant de bastions prioritaires.
pub const PRIORITES_MAX: usize = 5;
/// G8 (D1198) : les gestes sur les bastions d'un même ordre, au plus.
pub const GESTES_MAX: usize = 20;
/// Un bulletin du Gouvernement fait au plus tant de caractères.
pub const BULLETIN_MAX: usize = 400;
/// Le motif d'un ordre (gardé pour le relire, jamais montré aux colons).
pub const MOTIF_MAX: usize = 600;
/// D1406 : les bornes des réglages du Gouvernement : le seuil (%) sous lequel la Capitale envoie ses Réparateurs, et la
/// réserve (heures de flux) que vise sa chaîne.
pub const SEUIL_REPARATEURS_PCT: [f64; 2] = [50.0, 95.0];
pub const RESERVE_CAPITALE_H: [f64; 2] = [12.0, 96.0];

fn un() -> f64 {
    1.0
}

/// Les ordres de l'Esprit zerg d'une planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OrdresEsprit {
    /// E1 : le bastion à presser en priorité (son rang). Les couvées qu'il attire pondent plus vite
    /// (`front.toml`, `[hordes] cadence_front`). Ignoré s'il n'est pas en service et debout.
    #[serde(default)]
    pub front_principal: Option<usize>,
    /// E2 : facteur sur la chance qu'une horde qui viserait une base frappe plutôt un Superviseur (×0 à ×2).
    #[serde(default = "un")]
    pub superviseurs: f64,
    /// E3 : facteur sur la part des hordes qui partent par les airs, quand la couvée a des unités volantes (×0 à ×2).
    #[serde(default = "un")]
    pub aerien: f64,
    /// E4 (D1302) : des gestes sur les couvées, les mêmes qu'un compte admin (au plus 20), faits une fois quand l'ordre
    /// est posé, sous le nom « esprit ».
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<GesteCouveeOrdre>>", optional)]
    pub couvees: Vec<GesteCouveeOrdre>,
    /// Pourquoi (pour relire ses ordres ; jamais montré aux colons).
    #[serde(default)]
    pub motif: String,
}

impl Default for OrdresEsprit {
    fn default() -> Self {
        OrdresEsprit {
            front_principal: None,
            superviseurs: 1.0,
            aerien: 1.0,
            couvees: Vec::new(),
            motif: String::new(),
        }
    }
}

/// Les ordres du Gouvernement terran d'une planète.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OrdresGouvernement {
    /// G1 : les bastions que la Capitale sert d'abord quand elle manque (rangs, au plus 5), après le secteur que le
    /// Parlement a voté : les colons gardent le dernier mot.
    #[serde(default)]
    pub priorites: Vec<usize>,
    /// G7 : un bulletin au Canal Radio de la planète (400 caractères au plus), publié une fois.
    #[serde(default)]
    pub bulletin: Option<String>,
    /// G8 (D1198, Preda : « l'Esprit terran et zerg se serviront de tout ce système ») : des gestes sur les bastions,
    /// les mêmes qu'un compte admin (au plus 20), faits une fois quand l'ordre est posé, sous le nom « gouvernement ».
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<GesteOrdre>>", optional)]
    pub bastions: Vec<GesteOrdre>,
    /// G9 (D1301) : des gestes sur les structures à Chantier (Superviseurs, Métropoles, Capitale, infrastructures), les
    /// mêmes qu'un compte admin (au plus 20), faits une fois quand l'ordre est posé, sous le nom « gouvernement ».
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<GesteStructureOrdre>>", optional)]
    pub structures: Vec<GesteStructureOrdre>,
    #[serde(default)]
    pub motif: String,
    /// D1406 (audit du Gouvernement, recommandation 5) : le seuil (%) sous lequel la Capitale envoie ses Réparateurs à
    /// une structure (sans réglage : `reparateurs.seuil_pct`, 80 %).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub seuil_reparateurs_pct: Option<f64>,
    /// D1406 : la réserve que vise la chaîne de la Capitale, en heures de flux (sans réglage : `reserve_h`, 48 h).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reserve_capitale_h: Option<f64>,
}

/// G8 (D1198) : un geste du Gouvernement sur un bastion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GesteOrdre {
    pub bastion: usize,
    pub geste: crate::front::GesteBastion,
}

/// E4 (D1302) : un geste de l'Esprit sur une couvée (son rang).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GesteCouveeOrdre {
    pub couvee: usize,
    pub geste: crate::gestion_structures::GesteCouvee,
}

/// G9 (D1301) : un geste du Gouvernement sur une structure à Chantier (`superviseur:2`, `metropole:x`, `capitale`,
/// `infra:<id>`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GesteStructureOrdre {
    pub structure: String,
    pub geste: crate::gestion_structures::GesteStructure,
}

/// Le camp d'un ordre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CampOrdres {
    Esprit,
    Gouvernement,
}

/// Un texte nettoyé : sans caractère de contrôle, coupé à `max` caractères.
pub fn texte_borne(t: &str, max: usize) -> String {
    t.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .trim()
        .chars()
        .take(max)
        .collect()
}

fn facteur(nom: &str, v: f64, corrections: &mut Vec<String>) -> f64 {
    if !v.is_finite() {
        corrections.push(format!("{nom} : pas un nombre, ×1 gardé"));
        return 1.0;
    }
    let borne = v.clamp(0.0, FACTEUR_MAX);
    if (borne - v).abs() > 1e-9 {
        corrections.push(format!("{nom} : ×{v} ramené à ×{borne}"));
    }
    borne
}

/// D1179 : les ordres de l'Esprit dans leurs bornes, et ce qui a été corrigé.
pub fn borner_esprit(d: &Donnees, o: &OrdresEsprit) -> (OrdresEsprit, Vec<String>) {
    let mut corrections = Vec::new();
    let front_principal = match o.front_principal {
        Some(b) if b >= d.carte.bastions.len() => {
            corrections.push(format!("front_principal : le bastion {b} n'existe pas"));
            None
        }
        autre => autre,
    };
    let mut couvees = Vec::new();
    for g in &o.couvees {
        if couvees.len() >= GESTES_MAX {
            corrections.push(format!(
                "couvees : {GESTES_MAX} gestes au plus, les suivants sont ignorés"
            ));
            break;
        }
        couvees.push(g.clone());
    }
    let r = OrdresEsprit {
        front_principal,
        superviseurs: facteur("superviseurs", o.superviseurs, &mut corrections),
        aerien: facteur("aerien", o.aerien, &mut corrections),
        couvees,
        motif: texte_borne(&o.motif, MOTIF_MAX),
    };
    (r, corrections)
}

/// D1179 : les ordres du Gouvernement dans leurs bornes, et ce qui a été corrigé.
pub fn borner_gouvernement(
    d: &Donnees,
    o: &OrdresGouvernement,
) -> (OrdresGouvernement, Vec<String>) {
    let mut corrections = Vec::new();
    let mut priorites = Vec::new();
    for &b in &o.priorites {
        if b >= d.carte.bastions.len() {
            corrections.push(format!("priorites : le bastion {b} n'existe pas"));
        } else if priorites.contains(&b) {
            corrections.push(format!("priorites : le bastion {b} est en double"));
        } else if priorites.len() >= PRIORITES_MAX {
            corrections.push(format!(
                "priorites : {PRIORITES_MAX} au plus, le bastion {b} est ignoré"
            ));
        } else {
            priorites.push(b);
        }
    }
    let bulletin = o.bulletin.as_deref().and_then(|t| {
        let propre = texte_borne(t, BULLETIN_MAX);
        if propre.chars().count() < t.trim().chars().count() {
            corrections.push(format!("bulletin : coupé à {BULLETIN_MAX} caractères"));
        }
        (!propre.is_empty()).then_some(propre)
    });
    let mut bastions = Vec::new();
    for g in &o.bastions {
        if g.bastion >= d.carte.bastions.len() {
            corrections.push(format!("bastions : le bastion {} n'existe pas", g.bastion));
        } else if bastions.len() >= GESTES_MAX {
            corrections.push(format!(
                "bastions : {GESTES_MAX} gestes au plus, les suivants sont ignorés"
            ));
            break;
        } else {
            bastions.push(g.clone());
        }
    }
    let connues = crate::gestion_structures::structures(d);
    let mut structures = Vec::new();
    for g in &o.structures {
        if !connues.contains(&g.structure) {
            corrections.push(format!(
                "structures : « {} » n'est pas une structure à Chantier",
                texte_borne(&g.structure, 40)
            ));
        } else if structures.len() >= GESTES_MAX {
            corrections.push(format!(
                "structures : {GESTES_MAX} gestes au plus, les suivants sont ignorés"
            ));
            break;
        } else {
            structures.push(g.clone());
        }
    }
    // D1406 : ses réglages, ramenés dans leurs bornes.
    let mut borner = |nom: &str, v: Option<f64>, [min, max]: [f64; 2]| {
        v.filter(|x| x.is_finite()).map(|x| {
            let b = x.clamp(min, max);
            if (b - x).abs() > 1e-9 {
                corrections.push(format!("{nom} : ramené entre {min} et {max}"));
            }
            b
        })
    };
    let seuil_reparateurs_pct = borner(
        "seuil_reparateurs_pct",
        o.seuil_reparateurs_pct,
        SEUIL_REPARATEURS_PCT,
    );
    let reserve_capitale_h = borner(
        "reserve_capitale_h",
        o.reserve_capitale_h,
        RESERVE_CAPITALE_H,
    );
    let r = OrdresGouvernement {
        priorites,
        bulletin,
        bastions,
        structures,
        motif: texte_borne(&o.motif, MOTIF_MAX),
        seuil_reparateurs_pct,
        reserve_capitale_h,
    };
    (r, corrections)
}

/// La durée d'un ordre, bornée (secondes).
pub fn duree(voulue: Option<i64>) -> i64 {
    voulue.unwrap_or(DUREE_DEFAUT_S).clamp(60, DUREE_MAX_S)
}

/// E2 : la chance (%) qu'une horde vise un Superviseur, avec l'ordre de l'Esprit.
pub fn superviseur_pct(d: &Donnees, o: &OrdresEsprit) -> f64 {
    (d.front.hordes.superviseur_pct * o.superviseurs).clamp(0.0, 100.0)
}

/// E3 : la part (%) des hordes qui partent par les airs, avec l'ordre de l'Esprit.
pub fn part_aerienne_pct(d: &Donnees, o: &OrdresEsprit) -> f64 {
    (d.front.hordes.part_aerienne_pct * o.aerien).clamp(0.0, 100.0)
}

/// G1 : l'ordre des bastions servis, avec les priorités du Gouvernement placées juste après le secteur voté. `ordre`
/// est celui du décideur par règles (`decideur_etat::ordre_bastions`) ; `vote` dit si un bastion est du secteur voté.
pub fn avec_priorites(
    ordre: &[usize],
    priorites: &[usize],
    vote: &dyn Fn(usize) -> bool,
) -> Vec<usize> {
    let rang = |b: usize| {
        let p = priorites
            .iter()
            .position(|&x| x == b)
            .unwrap_or(PRIORITES_MAX);
        (!vote(b), p)
    };
    let mut v = ordre.to_vec();
    // Tri stable : à rang égal, l'ordre du décideur reste.
    v.sort_by_key(|&b| rang(b));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn les_ordres_de_l_esprit_sont_bornes() {
        let d = donnees();
        let (o, c) = borner_esprit(
            d,
            &OrdresEsprit {
                front_principal: Some(10_000),
                superviseurs: 9.0,
                aerien: -1.0,
                couvees: vec![
                    GesteCouveeOrdre {
                        couvee: 0,
                        geste: crate::gestion_structures::GesteCouvee::Retenir,
                    };
                    GESTES_MAX + 1
                ],
                motif: "presser\nle nord".into(),
            },
        );
        assert_eq!(o.front_principal, None);
        assert_eq!((o.superviseurs, o.aerien), (2.0, 0.0));
        assert_eq!(o.motif, "presser le nord");
        assert_eq!(o.couvees.len(), GESTES_MAX);
        assert_eq!(c.len(), 4, "{c:?}");
        let (o, c) = borner_esprit(d, &OrdresEsprit::default());
        assert!(c.is_empty());
        assert_eq!(superviseur_pct(d, &o), d.front.hordes.superviseur_pct);
        assert_eq!(part_aerienne_pct(d, &o), d.front.hordes.part_aerienne_pct);
    }

    #[test]
    fn les_ordres_du_gouvernement_sont_bornes() {
        let d = donnees();
        let (o, c) = borner_gouvernement(
            d,
            &OrdresGouvernement {
                priorites: vec![3, 3, 1, 9_999, 2, 4, 5, 6],
                bulletin: Some("x".repeat(500)),
                bastions: vec![
                    GesteOrdre {
                        bastion: 0,
                        geste: crate::front::GesteBastion::RetirerTourelles { nombre: 1 },
                    },
                    GesteOrdre {
                        bastion: 9_999,
                        geste: crate::front::GesteBastion::PrendreEnCharge,
                    },
                ],
                structures: vec![
                    GesteStructureOrdre {
                        structure: "capitale".into(),
                        geste: crate::gestion_structures::GesteStructure::PrendreEnCharge,
                    },
                    GesteStructureOrdre {
                        structure: "nulle-part".into(),
                        geste: crate::gestion_structures::GesteStructure::PrendreEnCharge,
                    },
                ],
                motif: String::new(),
                seuil_reparateurs_pct: Some(10.0),
                reserve_capitale_h: Some(24.0),
            },
        );
        assert_eq!(o.priorites, vec![3, 1, 2, 4, 5]);
        // D1406 : le seuil ramené dans ses bornes, la réserve gardée.
        assert_eq!(o.seuil_reparateurs_pct, Some(SEUIL_REPARATEURS_PCT[0]));
        assert_eq!(o.reserve_capitale_h, Some(24.0));
        // G8 : le bastion qui n'existe pas est écarté.
        assert_eq!(o.bastions.len(), 1);
        // G9 : la structure qui n'existe pas est écartée.
        assert_eq!(o.structures.len(), 1);
        assert_eq!(
            o.bulletin.as_ref().map(|b| b.chars().count()),
            Some(BULLETIN_MAX)
        );
        assert_eq!(c.len(), 7, "{c:?}");
        assert_eq!(duree(None), DUREE_DEFAUT_S);
        assert_eq!(duree(Some(10 * 86_400)), DUREE_MAX_S);
    }

    /// G1 : le secteur voté d'abord, puis les priorités du Gouvernement dans leur ordre, puis le reste du décideur.
    #[test]
    fn les_priorites_passent_apres_le_vote() {
        let ordre = [5, 2, 7, 1, 3];
        let vote = |b: usize| b == 3;
        assert_eq!(avec_priorites(&ordre, &[1, 7], &vote), vec![3, 1, 7, 5, 2]);
        assert_eq!(avec_priorites(&ordre, &[], &|_| false), ordre.to_vec());
    }
}
