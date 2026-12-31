//! L'Effort de Guerre (BIBLE §13, D699), première version : la course aux drapeaux entre les planètes du
//! système. La semaine va du mardi 0 h au lundi 23:59 (temps universel). Chaque colon Major reçoit son
//! drapeau ; un raid réussi en prend un à la colonie raidée — d'abord le sien, s'il y est, sinon celui de
//! la colonie (de sa planète) — au plus un par planète d'origine. Le drapeau pris voyage dans la soute de
//! la flotte jusqu'à sa base ; si elle tombe à 0 % en chemin, il rentre chez son colon. À la clôture,
//! la planète dont les colons détiennent le plus de drapeaux gagne ; un drapeau d'un autre colon gardé
//! jusqu'au bout rapporte un Flag Point. Le serveur tient les drapeaux (ils lient plusieurs bases) ; le
//! moteur dit les règles.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::saisons::{fin_saison, numero_semaine, SEMAINE_S};

const JOUR_S: i64 = 86_400;

/// Le numéro de la semaine de l'Effort de Guerre à l'instant `t` (elle s'ouvre le mardi).
pub fn semaine(t: i64) -> i64 {
    numero_semaine(t - JOUR_S)
}

/// La clôture de la semaine de `t` : le lundi soir, à minuit.
pub fn cloture(t: i64) -> i64 {
    fin_saison(t - JOUR_S) + JOUR_S
}

/// Les bonus de la planète gagnante (D800, `donnees/capitale.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEffort {
    /// Leur durée, depuis la clôture.
    #[ts(type = "number")]
    pub bonus_s: i64,
    /// Extraction en plus à la Foreuse, en %.
    pub extraction_pct: f64,
    /// Rachat du minerai exotique en plus, en %.
    pub exotique_pct: f64,
    /// D1422 : ce que reçoit le Trésor public de chaque planète à la clôture, de la première à la dernière.
    #[ts(type = "Array<number>")]
    pub gains_tx: Vec<i64>,
}

/// La victoire de la planète du colon à l'Effort de Guerre (D800) : la semaine gagnée, et quand ses
/// bonus commencent et finissent. Le serveur l'écrit dans la base avant chaque action.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Victoire {
    #[ts(type = "number")]
    pub semaine: i64,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

/// La victoire de la semaine close juste avant `t`, tant que ses bonus durent.
pub fn victoire_a(d: &Donnees, t: i64) -> Option<Victoire> {
    let debut = cloture(t) - SEMAINE_S;
    let fin = debut + d.capitale.effort.bonus_s;
    (t < fin).then_some(Victoire {
        semaine: semaine(t) - 1,
        debut,
        fin,
    })
}

/// Vrai si les bonus de la victoire s'appliquent à l'instant `t`.
pub fn bonus_actif(etat: &EtatBase, t: i64) -> bool {
    etat.victoire.is_some_and(|v| v.debut <= t && t < v.fin)
}

/// Le facteur d'extraction de la Foreuse, au début du pas de calcul (D800).
pub fn facteur_extraction(d: &Donnees, etat: &EtatBase) -> f64 {
    if bonus_actif(etat, etat.calcule_le) {
        1.0 + d.capitale.effort.extraction_pct / 100.0
    } else {
        1.0
    }
}

/// Le facteur de rachat d'un objet (D800) : le minerai exotique se vend plus cher pendant la victoire.
pub fn facteur_rachat(d: &Donnees, etat: &EtatBase, objet: &str, t: i64) -> f64 {
    let exotique = d.metropole.planetes.iter().any(|p| p.exotique == objet);
    if exotique && bonus_actif(etat, t) {
        1.0 + d.capitale.effort.exotique_pct / 100.0
    } else {
        1.0
    }
}

/// Les instants où la victoire commence et finit, pour que le calcul s'y arrête.
pub fn bornes(etat: &EtatBase) -> Vec<i64> {
    etat.victoire.map_or(Vec::new(), |v| vec![v.debut, v.fin])
}

/// Un drapeau, pour la règle de prise : le colon à qui il appartient et sa planète d'origine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drapeau {
    pub colon: String,
    pub origine: String,
}

/// Le drapeau qu'un raid réussi prend parmi `chez_cible` (ceux que la colonie détient, à sa base) :
/// le drapeau du voleur s'il y est ; sinon celui de la colonie elle-même. Jamais un second drapeau d'une
/// planète d'origine dont le voleur en a déjà un (`au_voleur` : à sa base et dans ses soutes).
pub fn a_prendre(
    chez_cible: &[Drapeau],
    voleur: &str,
    cible: &str,
    au_voleur: &[Drapeau],
) -> Option<usize> {
    let libre = |d: &Drapeau| !au_voleur.iter().any(|a| a.origine == d.origine);
    chez_cible
        .iter()
        .position(|d| d.colon == voleur && libre(d))
        .or_else(|| chez_cible.iter().position(|d| d.colon == cible && libre(d)))
}

/// Où en est la flotte `n` qui porte des drapeaux : partie (elle n'existe plus), tombée à 0 %, rentrée
/// à la base (arrêtée sur place, ni en route ni en saut), ou encore en chemin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Porteuse {
    Partie,
    Tombee,
    Rentree,
    EnChemin,
}

pub fn porteuse(d: &Donnees, etat: &EtatBase, n: usize) -> Porteuse {
    let Some(f) = etat.flottes.get(n) else {
        return Porteuse::Partie;
    };
    if f.vaisseaux.is_empty() {
        return Porteuse::Partie;
    }
    if f.vaisseaux.iter().all(|v| v.degats_pct >= 100.0 - 1e-9) {
        return Porteuse::Tombee;
    }
    let base = etat.position(d);
    let arretee = f.saut.is_none()
        && f.trajet
            .as_ref()
            .is_none_or(|t| t.fin().is_some_and(|fin| fin <= etat.calcule_le));
    if arretee && f.position == base {
        Porteuse::Rentree
    } else {
        Porteuse::EnChemin
    }
}

/// Où en est le retour d'une flotte qui porte un drapeau (D805) : en route (saut de retour ou trajet
/// jusqu'à la base, avec son départ et son arrivée), en escale dans une Métropole d'une autre planète
/// (elle attend l'ordre de rentrer), ou arrêtée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Retour {
    EnRoute { depart: i64, arrivee: i64 },
    Escale { ville: String },
    Arretee,
}

pub fn retour(etat: &EtatBase, n: usize, t: i64) -> Retour {
    let Some(f) = etat.flottes.get(n) else {
        return Retour::Arretee;
    };
    if let Some(s) = &f.saut {
        if s.arrivee > t {
            return Retour::EnRoute {
                depart: s.depart,
                arrivee: s.arrivee,
            };
        }
        if !s.retour {
            return Retour::Escale {
                ville: s.ville.clone(),
            };
        }
    }
    match f
        .trajet
        .as_ref()
        .and_then(|tr| tr.fin().map(|fin| (tr.depart, fin)))
    {
        Some((depart, arrivee)) if arrivee > t => Retour::EnRoute { depart, arrivee },
        _ => Retour::Arretee,
    }
}

/// Ce qu'une semaine close donne à chaque planète : ses drapeaux (détenus à la base par ses colons)
/// et la gagnante (la plus haute, seule en tête ; à égalité, personne).
pub fn gagnante(scores: &[(String, u32)]) -> Option<String> {
    let max = scores.iter().map(|s| s.1).max()?;
    let en_tete: Vec<&(String, u32)> = scores.iter().filter(|s| s.1 == max).collect();
    (max > 0 && en_tete.len() == 1).then(|| en_tete[0].0.clone())
}

/// D1422 : ce que chaque planète reçoit de l'Imperium à la clôture, selon son rang. À égalité, les planètes se partagent
/// les sommes de leurs rangs ; si personne n'a rien marqué, la semaine n'a pas été jouée : rien. D1550 : la même règle pour les
/// drapeaux (`capitale.toml`) et pour les étoiles des épreuves de ligue (`epreuves_ligue.toml`), chacun avec ses sommes.
pub fn gains(sommes: &[i64], scores: &[(String, u32)]) -> Vec<(String, i64)> {
    if scores.iter().all(|s| s.1 == 0) {
        return Vec::new();
    }
    scores
        .iter()
        .map(|(planete, n)| {
            let devant = scores.iter().filter(|s| s.1 > *n).count();
            let egales = scores.iter().filter(|s| s.1 == *n).count();
            let total: i64 = sommes.iter().skip(devant).take(egales).sum();
            (planete.clone(), total / egales as i64)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_planete_recoit_selon_son_rang() {
        let d = crate::donnees::donnees();
        let s = |a, b, c| {
            let l = [("teide", a), ("aliare", b), ("celean", c)];
            gains(
                &d.capitale.effort.gains_tx,
                &l.map(|(p, n)| (p.to_string(), n)),
            )
            .into_iter()
            .map(|g| g.1)
            .collect::<Vec<_>>()
        };
        assert_eq!(s(2, 5, 0), [6_000, 10_000, 4_000]);
        assert_eq!(s(3, 3, 1), [8_000, 8_000, 4_000]);
        assert_eq!(s(1, 0, 0), [10_000, 5_000, 5_000]);
        assert_eq!(s(0, 0, 0), Vec::<i64>::new());
    }

    fn dr(colon: &str, origine: &str) -> Drapeau {
        Drapeau {
            colon: colon.into(),
            origine: origine.into(),
        }
    }

    #[test]
    fn la_semaine_va_du_mardi_au_lundi() {
        // Lundi 23 novembre 2026, 0 h : encore la semaine d'avant.
        let lundi = 1_795_392_000;
        let mardi = lundi + JOUR_S;
        assert_eq!(semaine(lundi), semaine(mardi) - 1);
        assert_eq!(semaine(mardi), semaine(lundi + 7 * JOUR_S));
        assert_eq!(cloture(mardi), mardi + 7 * JOUR_S);
        assert_eq!(cloture(lundi + 7 * JOUR_S), mardi + 7 * JOUR_S);
    }

    #[test]
    fn un_raid_prend_d_abord_le_sien() {
        // La colonie de Teide détient son drapeau et celui du voleur, d'Aliare.
        let chez = [dr("Hélia", "teide"), dr("Korvin", "aliare")];
        assert_eq!(a_prendre(&chez, "Korvin", "Hélia", &[]), Some(1));
        // Le voleur a déjà le sien : il prend celui de la colonie.
        let chez = [dr("Hélia", "teide")];
        assert_eq!(
            a_prendre(&chez, "Korvin", "Hélia", &[dr("Korvin", "aliare")]),
            Some(0)
        );
        // Il a déjà un drapeau de Teide : rien.
        assert_eq!(
            a_prendre(&chez, "Korvin", "Hélia", &[dr("Lysandre", "teide")]),
            None
        );
        // La colonie n'a plus son drapeau, et celui d'un tiers ne se prend pas.
        let chez = [dr("Vasco", "celean")];
        assert_eq!(a_prendre(&chez, "Korvin", "Hélia", &[]), None);
    }

    /// D800 : la planète gagnante extrait plus et vend son exotique plus cher, jusqu'au jeudi soir. D859 : les
    /// bonus sont à 0 dans les données (retirés, idée gardée) ; le test les remet à 10 % et 8 %.
    #[test]
    fn la_victoire_donne_ses_bonus_jusqu_au_jeudi() {
        let mut donnees = crate::donnees::donnees().clone();
        donnees.capitale.effort.extraction_pct = 10.0;
        donnees.capitale.effort.exotique_pct = 8.0;
        let d = &donnees;
        let mardi = 1_795_392_000 + 8 * JOUR_S;
        let v = victoire_a(d, mardi + 3600).unwrap();
        assert_eq!(v.debut, mardi);
        assert_eq!(v.fin, mardi + 3 * JOUR_S);
        assert_eq!(v.semaine, semaine(mardi) - 1);
        assert_eq!(victoire_a(d, mardi + 3 * JOUR_S), None);
        let mut etat = EtatBase::neuve(mardi + 3600);
        assert_eq!(facteur_extraction(d, &etat), 1.0);
        etat.victoire = Some(v);
        assert!((facteur_extraction(d, &etat) - 1.1).abs() < 1e-9);
        assert!((facteur_rachat(d, &etat, "teidite", mardi + 3600) - 1.08).abs() < 1e-9);
        assert_eq!(facteur_rachat(d, &etat, "ferrite", mardi + 3600), 1.0);
        assert_eq!(facteur_rachat(d, &etat, "teidite", v.fin), 1.0);
    }

    /// D859 : avec les données du jeu, la victoire ne donne plus de bonus.
    #[test]
    fn la_victoire_ne_donne_plus_de_bonus() {
        let d = crate::donnees::donnees();
        let mardi = 1_795_392_000 + 8 * JOUR_S;
        let mut etat = EtatBase::neuve(mardi + 3600);
        etat.victoire = victoire_a(d, mardi + 3600);
        assert_eq!(facteur_extraction(d, &etat), 1.0);
        assert_eq!(facteur_rachat(d, &etat, "teidite", mardi + 3600), 1.0);
    }

    #[test]
    fn la_planete_seule_en_tete_gagne() {
        let s = |t, a, c| {
            vec![
                ("teide".into(), t),
                ("aliare".into(), a),
                ("celean".into(), c),
            ]
        };
        assert_eq!(gagnante(&s(14, 11, 3)), Some("teide".into()));
        assert_eq!(gagnante(&s(4, 4, 1)), None);
        assert_eq!(gagnante(&s(0, 0, 0)), None);
    }

    /// D805 : le retour d'une porteuse, en escale puis en saut de retour.
    #[test]
    fn le_retour_de_la_porteuse() {
        let d = crate::donnees::donnees();
        let mut etat = EtatBase::neuve(0);
        let base = etat.position(d);
        etat.flottes.clear();
        etat.flottes.push(crate::flottes::Flotte::vide(base));
        assert_eq!(retour(&etat, 0, 100), Retour::Arretee);
        assert_eq!(retour(&etat, 4, 100), Retour::Arretee);
        let ville = d.metropole.villes[0].id.clone();
        etat.flottes[0].saut = Some(crate::flottes::Saut {
            ville: ville.clone(),
            depart: 0,
            arrivee: 50,
            retour: false,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            zone: None,
            raid: None,
            pillage: None,
            iris: false,
        });
        assert_eq!(retour(&etat, 0, 100), Retour::Escale { ville });
        let s = etat.flottes[0].saut.as_mut().unwrap();
        s.retour = true;
        s.depart = 100;
        s.arrivee = 400;
        assert_eq!(
            retour(&etat, 0, 200),
            Retour::EnRoute {
                depart: 100,
                arrivee: 400
            }
        );
    }

    #[test]
    fn la_flotte_qui_rentre_depose_les_drapeaux() {
        let d = crate::donnees::donnees();
        let mut etat = EtatBase::neuve(0);
        let base = etat.position(d);
        let mut f = crate::flottes::Flotte::vide(base);
        f.vaisseaux.push(crate::flottes::Vaisseau {
            modele: "buggy".into(),
            equipements: vec![],
            degats_pct: 0.0,
            contenus: Default::default(),
            niveaux: Default::default(),
            recharges: Default::default(),
            soute: Default::default(),
            combats: 0,
            nom: None,
            repas: None,
            quai: None,
            poste: None,
        });
        etat.flottes.clear();
        etat.flottes.push(f);
        assert_eq!(porteuse(d, &etat, 0), Porteuse::Rentree);
        assert_eq!(porteuse(d, &etat, 3), Porteuse::Partie);
        etat.flottes[0].position[0] += 50.0;
        assert_eq!(porteuse(d, &etat, 0), Porteuse::EnChemin);
        etat.flottes[0].tomber(d, base);
        assert_eq!(porteuse(d, &etat, 0), Porteuse::Tombee);
    }
}
