//! L'état des Superviseurs (BIBLE §12.2 « un Superviseur peut être endommagé, état jusqu'à 0 % », D817).
//!
//! Les Superviseurs sont l'infrastructure de la carte que l'autre planète peut attaquer (Jonathan, 07/12) :
//! une flotte armée en escale dans une Métropole d'une autre planète part en saboter un, comme un raid
//! (D685) ; arrivée, elle lui ôte des points d'état selon ses armes, puis rentre à son escale. Le
//! Superviseur se répare ensuite de lui-même, sauf tombé à 0 % : il reste alors en panne un temps. Tant
//! qu'il est à 0 %, les colons dont la base est dans son rayon ne reçoivent plus les infos de la planète et
//! ne peuvent plus parler sur son tchat. Le serveur garde les coups portés ; ce module en tire l'état.
//!
//! D829 : les autres **structures d'État**, les **Métropoles** et la **Capitale**, se sabotent de la même façon,
//! plus solides encore. Elles suivent les Superviseurs dans la liste des structures de la planète (même rang
//! pour un Superviseur que dans la carte). Les forts ne sont pas encore sur la carte (leur dessin est en création).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;
use crate::trajets;

/// Les chiffres des Superviseurs (les mêmes sur toutes les planètes). PROVISOIRE (Q-K92).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesSuperviseurs {
    /// Le rayon d'un Superviseur : les bases qu'il couvre.
    pub rayon_u: f64,
    /// Un sabotage ôte tant de points d'état par véhicule armé, au plus `degats_max_pct`.
    pub degats_par_arme_pct: f64,
    pub degats_max_pct: f64,
    /// Il se répare de tant de points par heure…
    pub reparation_pct_h: f64,
    /// … sauf tombé à 0 % : il reste en panne tant de secondes avant que la réparation commence.
    #[ts(type = "number")]
    pub panne_s: i64,
    /// Le globe à son sommet riposte : chaque véhicule de la flotte qui le sabote perd tant de points d'état (D822).
    pub riposte_pct: f64,
    /// D829 : un coup n'ôte que cette part des points à une Métropole, à la Capitale.
    pub solidite_metropole: f64,
    pub solidite_capitale: f64,
}

/// Les structures d'État d'une planète qu'on peut saboter (D822, D829), par rang : ses Superviseurs (`superviseur:N`),
/// puis ses Métropoles (`metropole:ID`), puis sa Capitale (`capitale`), avec leur place sur la carte.
pub fn structures(ici: &Donnees) -> Vec<(String, Point)> {
    let mut liste: Vec<(String, Point)> = ici
        .carte
        .superviseurs
        .iter()
        .enumerate()
        .map(|(rang, &p)| (cible(rang), p))
        .collect();
    liste.extend(
        ici.carte
            .villes
            .iter()
            .map(|(id, &p)| (format!("metropole:{id}"), p)),
    );
    liste.push((CAPITALE.to_string(), ici.carte.capitale));
    liste
}

/// L'identifiant de la Capitale parmi les structures d'État.
pub const CAPITALE: &str = "capitale";

/// L'identifiant d'une Métropole parmi les structures d'État.
pub fn metropole(ville: &str) -> String {
    format!("metropole:{ville}")
}

/// Le rang d'une structure d'État de la planète, d'après son identifiant.
pub fn rang_de(ici: &Donnees, id: &str) -> Option<usize> {
    structures(ici).iter().position(|(s, _)| s == id)
}

/// La part des points qu'un coup ôte à cette structure (D829).
pub fn solidite(r: &ReglesSuperviseurs, id: &str) -> f64 {
    if id == CAPITALE {
        r.solidite_capitale
    } else if id.starts_with("metropole:") {
        r.solidite_metropole
    } else {
        1.0
    }
}

/// Un coup porté à un Superviseur : à `instant` (temps universel, secondes), `degats_pct` points d'état
/// en moins.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coup {
    pub instant: i64,
    pub degats_pct: f64,
}

/// L'état d'un Superviseur à un instant.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatSuperviseur {
    /// En %, de 0 à 100.
    pub pct: f64,
    /// Tombé à 0 % : en panne jusqu'à cette heure (temps universel), puis il se répare.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub panne_jusqu_a: Option<i64>,
}

impl EtatSuperviseur {
    pub const NEUF: EtatSuperviseur = EtatSuperviseur {
        pct: 100.0,
        panne_jusqu_a: None,
    };

    /// À 0 % : plus d'infos ni de tchat dans son rayon.
    pub fn hors_service(&self) -> bool {
        self.pct <= 0.0
    }
}

/// L'état d'un Superviseur à l'instant `t`, d'après les coups qu'il a reçus (dans n'importe quel ordre).
pub fn etat(r: &ReglesSuperviseurs, coups: &[Coup], t: i64) -> EtatSuperviseur {
    let mut recus: Vec<Coup> = coups.iter().filter(|c| c.instant <= t).copied().collect();
    recus.sort_by_key(|c| c.instant);
    let mut pct = 100.0_f64;
    // La réparation court depuis cet instant (après le dernier coup, ou après la panne).
    let mut repare_des: Option<i64> = None;
    let reparer = |pct: f64, des: Option<i64>, jusqu_a: i64| match des {
        Some(des) if jusqu_a > des => {
            (pct + r.reparation_pct_h * (jusqu_a - des) as f64 / 3600.0).min(100.0)
        }
        _ => pct,
    };
    for c in recus {
        pct = reparer(pct, repare_des, c.instant);
        pct = (pct - c.degats_pct).max(0.0);
        repare_des = Some(if pct <= 0.0 {
            c.instant + r.panne_s
        } else {
            c.instant
        });
    }
    let panne_jusqu_a = repare_des.filter(|&des| pct <= 0.0 && t < des);
    EtatSuperviseur {
        pct: if panne_jusqu_a.is_some() {
            0.0
        } else {
            reparer(pct, repare_des, t)
        },
        panne_jusqu_a,
    }
}

/// Les points d'état qu'ôte un sabotage mené avec `armes` véhicules armés.
pub fn degats(r: &ReglesSuperviseurs, armes: usize) -> f64 {
    (armes as f64 * r.degats_par_arme_pct).min(r.degats_max_pct)
}

/// Les Superviseurs dont le rayon couvre `point`, du plus proche au plus loin.
pub fn couvrent(ici: &Donnees, r: &ReglesSuperviseurs, point: Point) -> Vec<usize> {
    let mut liste: Vec<(f64, usize)> = ici
        .carte
        .superviseurs
        .iter()
        .enumerate()
        .map(|(rang, &s)| (trajets::distance(s, point), rang))
        .filter(|&(d, _)| d <= r.rayon_u)
        .collect();
    liste.sort_by(|a, b| a.0.total_cmp(&b.0));
    liste.into_iter().map(|(_, rang)| rang).collect()
}

/// Le Superviseur hors service qui coupe la base au point `point` de la planète `ici` des infos et du
/// tchat ; `etats` : ceux de la planète, par rang.
pub fn coupe(
    ici: &Donnees,
    r: &ReglesSuperviseurs,
    point: Point,
    etats: &[EtatSuperviseur],
) -> Option<usize> {
    couvrent(ici, r, point)
        .into_iter()
        .find(|&rang| etats.get(rang).is_some_and(EtatSuperviseur::hors_service))
}

/// Le sonar (D826) : un Superviseur en service dont le rayon couvre `point` y voit passer les flottes.
pub fn detecte(
    ici: &Donnees,
    r: &ReglesSuperviseurs,
    point: Point,
    etats: &[EtatSuperviseur],
) -> bool {
    couvrent(ici, r, point)
        .into_iter()
        .any(|rang| !etats.get(rang).is_some_and(EtatSuperviseur::hors_service))
}

/// L'identifiant d'un Superviseur comme cible d'une flotte (celui d'une base pour un raid).
pub fn cible(rang: usize) -> String {
    format!("superviseur:{rang}")
}

/// Le rang du Superviseur que vise une flotte en route, si c'est un sabotage.
pub fn rang_vise(base: &str) -> Option<usize> {
    base.strip_prefix("superviseur:")?.parse().ok()
}

/// Envoie la flotte `numero`, en escale sur la planète de `ici`, saboter la structure d'État `rang` (un
/// Superviseur, une Métropole ou la Capitale, D829). Rend l'instant de son arrivée et les points d'état qu'elle
/// lui ôtera.
pub fn partir(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    rang: usize,
    maintenant: i64,
) -> Result<(i64, f64), Refus> {
    let (id, point) = structures(ici)
        .into_iter()
        .nth(rang)
        .ok_or(Refus::DemandeInvalide)?;
    let armes = etat
        .flottes
        .get(numero)
        .map_or(0, |f| crate::combat::combattants(d, f).len());
    let nom = if rang < ici.carte.superviseurs.len() {
        format!("Superviseur {}", rang + 1)
    } else {
        id.clone()
    };
    let arrivee = crate::raids::partir(d, ici, etat, numero, &id, &nom, point, maintenant)?;
    let r = &d.flottes.combat.sabotage;
    Ok((arrivee, degats(r, armes) * solidite(r, &id)))
}

/// La flotte arrivée a saboté le Superviseur `rang`, laissé à `pct` % : le globe a riposté (chaque véhicule
/// perd `riposte` points d'état, D822) et elle rentre à son escale.
pub fn rentrer(
    etat: &mut EtatBase,
    numero: usize,
    (rang, cible): (usize, Option<String>),
    pct: f64,
    riposte: f64,
    instant: i64,
) {
    if let Some(flotte) = etat.flottes.get_mut(numero) {
        for v in &mut flotte.vaisseaux {
            v.degats_pct = (v.degats_pct + riposte).min(100.0);
        }
    }
    crate::raids::rentrer(etat, numero);
    let quoi = crate::journal::Evenement::Sabotage {
        flotte: numero,
        superviseur: rang,
        etat_pct: pct.round() as u32,
        riposte_pct: riposte.round() as u32,
        cible,
    };
    crate::journal::noter(etat, instant, quoi);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};

    fn regles() -> &'static ReglesSuperviseurs {
        &donnees().flottes.combat.sabotage
    }

    /// D817 : les coups l'abîment, il se répare, et tombé à 0 % il reste en panne un temps.
    #[test]
    fn un_superviseur_s_abime_et_se_repare() {
        let r = regles();
        assert_eq!(etat(r, &[], 1000), EtatSuperviseur::NEUF);
        let coup = Coup {
            instant: 1000,
            degats_pct: 40.0,
        };
        assert_eq!(etat(r, &[coup], 999), EtatSuperviseur::NEUF);
        assert_eq!(etat(r, &[coup], 1000).pct, 60.0);
        let une_heure = etat(r, &[coup], 4600).pct;
        assert!(
            (une_heure - (60.0 + r.reparation_pct_h)).abs() < 1e-9,
            "{une_heure}"
        );
        // Trois coups de suite : à 0 %, en panne, puis il se répare.
        let coups = [
            coup,
            Coup {
                instant: 1100,
                ..coup
            },
            Coup {
                instant: 1200,
                ..coup
            },
        ];
        let tombe = etat(r, &coups, 1300);
        assert!(tombe.hors_service());
        assert_eq!(tombe.panne_jusqu_a, Some(1200 + r.panne_s));
        let apres = etat(r, &coups, 1200 + r.panne_s + 3600);
        assert!(!apres.hors_service());
        assert!((apres.pct - r.reparation_pct_h).abs() < 1e-9);
    }

    /// D817 : à 0 %, il coupe les bases dans son rayon, pas les autres.
    #[test]
    fn un_superviseur_hors_service_coupe_son_rayon() {
        let r = regles();
        let ici = donnees_de("teide");
        let s = ici.carte.superviseurs[2];
        let mut etats = vec![EtatSuperviseur::NEUF; ici.carte.superviseurs.len()];
        assert_eq!(coupe(ici, r, s, &etats), None);
        etats[2] = EtatSuperviseur {
            pct: 0.0,
            panne_jusqu_a: Some(10),
        };
        assert_eq!(
            coupe(ici, r, [s[0] + r.rayon_u / 2.0, s[1]], &etats),
            Some(2)
        );
        assert_eq!(
            coupe(ici, r, [s[0] + r.rayon_u * 1.5, s[1] + r.rayon_u], &etats),
            None
        );
        assert_eq!(degats(r, 1), r.degats_par_arme_pct);
        assert_eq!(degats(r, 100), r.degats_max_pct);
        assert_eq!(rang_vise(&cible(7)), Some(7));
        assert_eq!(rang_vise("1234-abcd"), None);
    }

    /// D829 : les Métropoles et la Capitale suivent les Superviseurs, plus solides.
    #[test]
    fn metropoles_et_capitale_se_sabotent_aussi() {
        let r = regles();
        let ici = donnees_de("teide");
        let liste = structures(ici);
        let n = ici.carte.superviseurs.len();
        assert_eq!(liste.len(), n + ici.carte.villes.len() + 1);
        assert_eq!(rang_de(ici, &cible(1)), Some(1));
        let ville = ici.carte.villes.keys().next().unwrap();
        assert_eq!(rang_de(ici, &metropole(ville)), Some(n));
        assert_eq!(rang_de(ici, CAPITALE), Some(liste.len() - 1));
        assert!(solidite(r, CAPITALE) < solidite(r, &metropole(ville)));
        assert!(solidite(r, &metropole(ville)) < solidite(r, &cible(0)));
    }
}
