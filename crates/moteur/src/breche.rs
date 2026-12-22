//! D1536 : la brèche. L'Essaim va au bruit : une horde vise la machine de production qui tire le plus de courant à son
//! arrivée. Si ses coups passent le seuil, elle y ouvre une brèche : la machine s'arrête jusqu'à sa réparation, que la colonie
//! fait seule en une heure, et l'équipe de maintenance bien plus vite. Le bouclier, les ordres et les tourelles l'évitent ; une
//! machine gourmande de peu de valeur sert d'appât. Rien n'est détruit ni perdu. Jamais le Commandement, la Centrale,
//! l'Entrepôt, le Quai ni la défense : la base reste jouable. Une horde de l'Appeau vient à l'Appeau, pas au bruit.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::types::IdBatiment;

/// Les règles de la brèche (`flottes.toml`, `[combat.defense.breche]`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBreche {
    /// À partir de tant de points de coups reçus (bouclier déduit, usure des tourelles à part).
    pub seuil_pct: f64,
    /// Les points à réparer.
    pub points: f64,
    /// Les bâtiments que l'Essaim peut viser.
    pub visables: Vec<IdBatiment>,
}

/// La machine que la horde vise : celle qui tire le plus de courant en ce moment. Aucune si tout est éteint.
pub fn visee(d: &Donnees, etat: &EtatBase) -> Option<IdBatiment> {
    let bilan = crate::bilan::calculer_avec(d, etat);
    let mut plus: Option<(IdBatiment, f64)> = None;
    for id in &d.flottes.combat.defense.breche.visables {
        let mw = bilan.consommation_mw.get(id).copied().unwrap_or(0.0);
        if etat.connecte(*id) && mw > 1e-6 && plus.is_none_or(|(_, m)| mw > m + 1e-9) {
            plus = Some((*id, mw));
        }
    }
    plus.map(|(id, _)| id)
}

/// Les coups d'une horde qui ouvrent une brèche.
pub fn passe(d: &Donnees, defense: &crate::combat::Defense) -> bool {
    let usure = defense.plan.as_ref().map_or(0.0, |p| p.usure_pct);
    defense.degats_pct - usure >= d.flottes.combat.defense.breche.seuil_pct
}

/// La horde ouvre sa brèche, ou un imprévu met la même machine en `panne` (D1543) ; rend le bâtiment touché.
pub fn ouvrir(d: &Donnees, etat: &mut EtatBase, panne: bool) -> Option<IdBatiment> {
    let id = visee(d, etat)?;
    let b = etat.batiments.get_mut(&id)?;
    b.breche = d.flottes.combat.defense.breche.points;
    b.panne = panne;
    Some(id)
}

/// Répare des points de brèche, un bâtiment après l'autre ; rend ce qui reste de travail.
pub fn reparer(etat: &mut EtatBase, points: f64) -> f64 {
    let mut reste = points;
    for b in etat.batiments.values_mut().filter(|b| b.breche > 0.0) {
        let pris = reste.min(b.breche);
        b.breche -= pris;
        reste -= pris;
        if b.breche < 1e-9 {
            b.breche = 0.0;
            b.panne = false;
        }
    }
    reste
}

/// Tout ce qui reste à réparer.
pub fn restant(etat: &EtatBase) -> f64 {
    etat.batiments.values().map(|b| b.breche).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::TUTO_LIBRE;

    /// Une base en jeu libre, sa Foreuse qui creuse avec trois robots.
    fn base() -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat.degats_pct = 0.0;
        etat.foreuse.robots = vec![1, 1, 1];
        etat
    }

    #[test]
    fn l_essaim_vise_la_machine_la_plus_gourmande() {
        let d = donnees();
        let etat = base();
        assert_eq!(visee(d, &etat), Some(IdBatiment::Foreuse));
    }

    #[test]
    fn une_breche_arrete_la_machine_et_se_repare_seule() {
        let d = donnees();
        let mut etat = base();
        assert_eq!(ouvrir(d, &mut etat, false), Some(IdBatiment::Foreuse));
        assert!(!etat.connecte(IdBatiment::Foreuse) && !etat.corrompu(IdBatiment::Foreuse));
        assert_eq!(
            crate::bilan::calculer_avec(d, &etat)
                .machines
                .get(&IdBatiment::Foreuse)
                .map_or(0.0, |m| m.debit_h),
            0.0
        );
        let r = &d.flottes.combat.defense.breche;
        let h = r.points / d.production.commandement.reparation_seule_pct_h;
        crate::temps::avancer_avec(d, &mut etat, (h * 3600.0) as i64 - 60);
        assert!(!etat.connecte(IdBatiment::Foreuse));
        crate::temps::avancer_avec(d, &mut etat, (h * 3600.0) as i64 + 1);
        assert!(etat.connecte(IdBatiment::Foreuse) && restant(&etat) == 0.0);
    }

    /// Le banc de la brèche : contre des hordes à la mesure de la base, la part qui passe le seuil, sans ordre et avec le
    /// meilleur plan (manœuvres connues). À lancer à la main.
    #[test]
    #[ignore]
    fn banc_de_la_breche() {
        use crate::plan_defense::{manoeuvres, OrdreTir::*, Plan};
        let d = donnees();
        let (depart, t) = crate::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
        let tous = [Volonte, Barrage, Concentre, Surcharge, Rempart];
        let mut plans = Vec::new();
        for a in tous {
            for b in tous {
                for c in tous {
                    let double = (a == b || a == c) && a != Volonte || b == c && b != Volonte;
                    if !double {
                        plans.push([a, b, c]);
                    }
                }
            }
        }
        std::thread::scope(|s| {
            for (niveau, objet, nombre) in [
                (0, "tourelle_magique_0", 3),
                (4, "tourelle_magique_0", 4),
                (0, "tourelle_normale_1", 6),
                (8, "tourelle_normale_1", 6),
                (14, "tourelle_normale_2", 10),
            ] {
                let (depart, plans) = (&depart, &plans);
                s.spawn(move || {
                    let mut etat = depart.clone();
                    etat.vague = None;
                    if niveau > 0 {
                        for b in etat.batiments.values_mut() {
                            b.niveau = niveau;
                        }
                    }
                    etat.tourelles = vec![objet.to_string(); nombre];
                    for f in ["magique", "normale"] {
                        etat.ajouter(&format!("perimetre:munitions_{f}"), 3_000.0);
                    }
                    let (mut sans, mut mieux) = (Vec::new(), Vec::new());
                    for g in 0..24 {
                        let i = t + 40 * 86_400 + g * 7_919;
                        let melange = crate::hordes::unites(d, 18, false);
                        let horde = crate::hordes::a_sa_mesure(d, &etat, 0, &melange, i);
                        let m = manoeuvres(d, &horde, (i, 0));
                        let coups = |ordres, instant| {
                            let plan = Plan {
                                regles: &d.plan_defense,
                                camp: crate::combat::Camp::Defenseur,
                                ordres,
                                manoeuvres: m,
                            };
                            let c = crate::combat::jouer_au_plan(
                                d,
                                &etat,
                                0,
                                &horde,
                                instant,
                                Some(plan),
                            );
                            let x = c.defense.unwrap();
                            x.degats_pct + x.bouclier_pct - x.plan.map_or(0.0, |p| p.usure_pct)
                        };
                        let moyenne = |o| (1..=8).map(|k| coups(o, i - k)).sum::<f64>();
                        let meilleur = *plans
                            .iter()
                            .min_by(|a, b| moyenne(**a).total_cmp(&moyenne(**b)))
                            .unwrap();
                        sans.push(coups([Volonte; 3], i + 9_000));
                        mieux.push(coups(meilleur, i + 9_000));
                    }
                    let part = |v: &[f64], seuil: f64| {
                        100 * v.iter().filter(|x| **x >= seuil).count() / v.len()
                    };
                    let moy = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
                    let l: Vec<String> = [1.0, 1.5, 2.0, 2.5]
                        .iter()
                        .map(|&s| format!("{s} : {} % / {} %", part(&sans, s), part(&mieux, s)))
                        .collect();
                    println!(
                        "niv {niveau:>2} {nombre:>2} × {objet} : coups {:.1} / {:.1} ; seuil {}",
                        moy(&sans),
                        moy(&mieux),
                        l.join(" ; ")
                    );
                });
            }
        });
    }

    #[test]
    fn l_equipe_de_maintenance_ferme_la_breche_plus_vite() {
        let d = donnees();
        let mut etat = base();
        ouvrir(d, &mut etat, false);
        etat.commandement.maintenance = vec![1, 1, 1];
        etat.commandement.reparation = true;
        crate::temps::avancer_avec(d, &mut etat, 1_000);
        assert!(etat.connecte(IdBatiment::Foreuse));
    }
}
