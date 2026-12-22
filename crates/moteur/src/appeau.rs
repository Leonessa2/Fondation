//! D1502 : l'Appeau, une balise du Périmètre qui imite une couvée en détresse. Le joueur y appelle une horde quand il veut,
//! palier après palier, avec les ordres de tir qu'il a choisis pour elle (D1500). Le combat se joue aussitôt et se regarde en
//! replay. Chaque palier a sa composition et ses manœuvres, fixes et les mêmes pour tous : on apprend d'une défaite. Une
//! étoile ne paie qu'une fois : l'Appeau n'est pas une rente.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{Camp, Combat, EstimationVague};
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::journal::{noter, Evenement};
use crate::plan_defense::{
    manoeuvres, manoeuvres_vues, ordres_pour, Manoeuvre, Ordres, Plan, TEMPS,
};
use crate::types::IdBatiment;

/// Une sorte de horde : de quoi elle est faite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct HordeAppeau {
    pub id: String,
    /// La part de la force du palier que prend chaque genre.
    pub parts: BTreeMap<String, f64>,
}

/// Les règles de l'Appeau (bloc `[appeau]` de `donnees/plan_defense.toml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAppeau {
    pub tourelles_min: usize,
    pub force: f64,
    pub croissance: f64,
    /// Les coups reçus au plus (points, bouclier compris) pour une, deux et trois étoiles.
    pub etoiles: [f64; 3],
    #[ts(type = "number")]
    pub prime_tx: i64,
    #[ts(type = "number")]
    pub prime_par_palier_tx: i64,
    #[serde(rename = "horde")]
    pub hordes: Vec<HordeAppeau>,
}

/// Où en est le joueur à l'Appeau.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatAppeau {
    /// Les étoiles de chaque palier, du premier au dernier essayé (0 : essayé, pas réussi).
    #[serde(default)]
    pub etoiles: Vec<u8>,
}

/// Une horde contre la base (celle de l'Essaim qui arrive, ou un palier de l'Appeau), et ce que la défense en sait : pour
/// l'interface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Annonce {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub palier: Option<u32>,
    #[ts(type = "number")]
    pub arrivee: i64,
    pub unites: Vec<(String, usize)>,
    /// Les manœuvres connues ; au-delà, on ne sait pas encore.
    pub manoeuvres: Vec<Manoeuvre>,
    pub ordres: Ordres,
    pub chances: EstimationVague,
    /// Les coups qu'elle porte en moyenne, bouclier compris (ce que comptent les étoiles).
    pub coups_pct: f64,
    /// D1536 : la machine que la horde vise (la plus bruyante) ; aucune pour l'Appeau.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub vise: Option<crate::types::IdBatiment>,
    /// L'Appeau : ce que chaque étoile encore à gagner rapporterait.
    #[ts(type = "number")]
    pub prime_tx: i64,
}

impl EtatAppeau {
    /// Le plus haut palier qu'on peut appeler : le premier pas encore réussi.
    pub fn ouvert(&self) -> u32 {
        self.etoiles.iter().take_while(|&&e| e > 0).count() as u32 + 1
    }
    pub fn etoiles_de(&self, palier: u32) -> u8 {
        (palier as usize)
            .checked_sub(1)
            .and_then(|i| self.etoiles.get(i))
            .copied()
            .unwrap_or(0)
    }
}

fn regles(d: &Donnees) -> &ReglesAppeau {
    &d.plan_defense.appeau
}

/// La horde d'un palier : la même pour tous les joueurs.
pub fn horde(d: &Donnees, palier: u32) -> Vec<(String, usize)> {
    let r = regles(d);
    let rang = palier.max(1) as usize - 1;
    let Some(sorte) = r.hordes.get(rang % r.hordes.len().max(1)) else {
        return Vec::new();
    };
    let force = r.force * r.croissance.powi(rang as i32);
    sorte
        .parts
        .iter()
        .map(|(genre, part)| {
            let une = crate::hordes::force(d, &[(genre.clone(), 1)]).max(1e-9);
            (
                genre.clone(),
                ((force * part / une).round() as usize).max(1),
            )
        })
        .collect()
}

/// Les manœuvres d'un palier : les mêmes à chaque essai.
pub fn manoeuvres_palier(d: &Donnees, palier: u32) -> [Manoeuvre; TEMPS] {
    manoeuvres(d, &horde(d, palier), (1_502_000 + i64::from(palier), 7))
}

/// Ce que vaut une étoile de ce palier, la première fois.
pub fn prime(d: &Donnees, palier: u32) -> i64 {
    let r = regles(d);
    r.prime_tx + r.prime_par_palier_tx * (i64::from(palier) - 1)
}

/// Les étoiles d'un combat : la horde repoussée, et les coups reçus (bouclier compris).
pub fn noter_combat(d: &Donnees, repoussee: bool, coups_pct: f64) -> u8 {
    if !repoussee {
        return 0;
    }
    regles(d)
        .etoiles
        .iter()
        .filter(|&&max| coups_pct <= max)
        .count() as u8
}

/// Allume l'Appeau : la horde de ce palier vient, le combat se joue avec ces ordres, l'étoile neuve se paie.
pub fn appeler(
    d: &Donnees,
    etat: &mut EtatBase,
    palier: u32,
    ordres: Ordres,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < crate::etat::TUTO_LIBRE
        || !etat.connecte(IdBatiment::Perimetre)
        || etat.corrompu(IdBatiment::Perimetre)
        || !crate::plan_defense::permis(&ordres)
        || palier == 0
        || palier > etat.appeau.ouvert()
    {
        return Err(Refus::DemandeInvalide);
    }
    if etat.tourelles.len() < regles(d).tourelles_min {
        return Err(Refus::SansArme);
    }
    let mut c = combat(d, etat, palier, ordres, instant);
    crate::combat::regler_defense(d, etat, &mut c);
    let rang = palier as usize;
    if etat.appeau.etoiles.len() < rang {
        etat.appeau.etoiles.resize(rang, 0);
    }
    let (etoiles, degats_pct) = c
        .defense
        .as_ref()
        .map_or((0, 0.0), |x| (x.etoiles, x.degats_pct));
    let avant = etat.appeau.etoiles[rang - 1];
    let tx = prime(d, palier) * i64::from(etoiles.saturating_sub(avant));
    etat.appeau.etoiles[rang - 1] = avant.max(etoiles);
    etat.tx += tx;
    noter(
        etat,
        instant,
        Evenement::Appeau {
            palier,
            etoiles,
            degats_pct,
            tx,
        },
    );
    crate::combat::garder(d, etat, c, Camp::Defenseur);
    Ok(())
}

/// Combien de manœuvres de ce palier on connaît : toutes si on l'a déjà essayé.
fn vues(d: &Donnees, etat: &EtatBase, palier: u32) -> usize {
    if etat.appeau.etoiles.len() >= palier as usize {
        TEMPS
    } else {
        manoeuvres_vues(d, etat)
    }
}

/// La ruche d'où une horde appelée est censée venir (la plus proche encore debout ; sinon la première).
fn ruche(d: &Donnees, etat: &EtatBase, instant: i64) -> usize {
    crate::combat::ruche_proche(d, etat, instant).unwrap_or(0)
}

/// Le combat contre la horde d'un palier.
fn combat(d: &Donnees, etat: &EtatBase, palier: u32, ordres: Ordres, instant: i64) -> Combat {
    let plan = Plan {
        camp: crate::combat::Camp::Defenseur,
        regles: &d.plan_defense,
        ordres,
        manoeuvres: manoeuvres_palier(d, palier),
    };
    let mut c = crate::combat::jouer_au_plan(
        d,
        etat,
        ruche(d, etat, instant),
        &horde(d, palier),
        instant,
        Some(plan),
    );
    if let Some(x) = c.defense.as_mut() {
        x.palier = Some(palier);
        x.etoiles = noter_combat(d, x.repoussee, x.degats_pct + x.bouclier_pct);
    }
    c
}

/// Les chances de la défense contre une horde aux manœuvres connues ou non : les coups et les chances, sur des combats
/// joués à blanc (jamais à l'heure du vrai).
fn estimer(
    d: &Donnees,
    etat: &EtatBase,
    unites: &[(String, usize)],
    (connues, ordres): (&[Manoeuvre], Ordres),
    (ruche, arrivee): (usize, i64),
) -> (EstimationVague, f64) {
    let essais = crate::combat::TIRAGES;
    let (mut tenues, mut degats, mut coups, mut breches) = (0, 0.0, 0.0, 0);
    for k in 1..=essais as i64 {
        let mut m = manoeuvres(d, unites, (arrivee - k, ruche));
        m[..connues.len()].copy_from_slice(connues);
        let plan = Plan {
            camp: crate::combat::Camp::Defenseur,
            regles: &d.plan_defense,
            ordres,
            manoeuvres: m,
        };
        let c = crate::combat::jouer_au_plan(d, etat, ruche, unites, arrivee - k, Some(plan));
        if let Some(x) = c.defense {
            tenues += usize::from(x.repoussee);
            degats += x.degats_pct;
            coups += x.degats_pct + x.bouclier_pct;
            breches += usize::from(crate::breche::passe(d, &x));
        }
    }
    let n = essais.max(1) as f64;
    (
        EstimationVague {
            repoussee_pct: 100.0 * tenues as f64 / n,
            degats_pct: degats / n,
            breche_pct: 100.0 * breches as f64 / n,
        },
        coups / n,
    )
}

/// Ce qu'il reste à gagner à ce palier, en Tx.
fn reste(d: &Donnees, etat: &EtatBase, palier: u32) -> i64 {
    prime(d, palier) * i64::from(3 - etat.appeau.etoiles_de(palier).min(3))
}

/// Un palier de l'Appeau vu avant de l'appeler, avec ces ordres.
pub fn apercu(d: &Donnees, etat: &EtatBase, palier: u32, ordres: Ordres, instant: i64) -> Annonce {
    let n = vues(d, etat, palier);
    annonce_de(
        d,
        etat,
        horde(d, palier),
        &manoeuvres_palier(d, palier)[..n],
        ordres,
        (ruche(d, etat, instant), instant),
        Some(palier),
    )
}

fn annonce_de(
    d: &Donnees,
    etat: &EtatBase,
    unites: Vec<(String, usize)>,
    connues: &[Manoeuvre],
    ordres: Ordres,
    ou: (usize, i64),
    palier: Option<u32>,
) -> Annonce {
    let (chances, coups_pct) = estimer(d, etat, &unites, (connues, ordres), ou);
    Annonce {
        palier,
        arrivee: ou.1,
        unites,
        manoeuvres: connues.to_vec(),
        ordres,
        chances,
        coups_pct,
        vise: if palier.is_none() {
            crate::breche::visee(d, etat)
        } else {
            None
        },
        prime_tx: palier.map_or(0, |p| reste(d, etat, p)),
    }
}

/// Ce que la défense sait de la horde de l'Essaim qui vient (aucune : rien ne vient).
pub fn annonce(d: &Donnees, etat: &EtatBase) -> Option<Annonce> {
    let vague = crate::plan_defense::vague_a_commander(etat)?;
    if crate::combat::repousse(d, etat, vague.ruche, vague.arrivee) {
        return None;
    }
    let unites = crate::combat::unites_vague(d, etat, vague);
    let toutes = crate::plan_defense::manoeuvres_vague(d, vague, &unites);
    let n = manoeuvres_vues(d, etat);
    Some(annonce_de(
        d,
        etat,
        unites,
        &toutes[..n],
        ordres_pour(etat, vague.arrivee),
        (vague.ruche, vague.arrivee),
        None,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::plan_defense::OrdreTir;

    fn base(objet: &str, nombre: usize, niveau: u32) -> (EtatBase, i64) {
        let (mut etat, t) = crate::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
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
        (etat, t)
    }

    /// Un appel complet : le combat est gardé, avec le plan et les étoiles ; une étoile ne se paie qu'une fois.
    #[test]
    fn un_palier_se_joue_et_ne_paie_qu_une_fois() {
        let d = donnees();
        let libre = [OrdreTir::Volonte; 3];
        let (mut etat, t) = base("tourelle_normale_1", 6, 0);
        assert_eq!(
            appeler(d, &mut etat, 2, libre, t),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            appeler(d, &mut etat, 1, [OrdreTir::Rempart; 3], t),
            Err(Refus::DemandeInvalide)
        );
        let vu = apercu(d, &etat, 1, libre, t);
        assert_eq!(vu.palier, Some(1));
        assert_eq!(vu.manoeuvres.len(), d.plan_defense.vus_sans_radar);
        assert_eq!(vu.prime_tx, 3 * prime(d, 1));
        let (tx, n) = (etat.tx, etat.combats.len());
        appeler(d, &mut etat, 1, libre, t).unwrap();
        assert_eq!(etat.combats.len(), n + 1);
        let c = etat.combats.last().unwrap();
        assert_eq!(c.instant, t);
        let x = c.defense.as_ref().unwrap();
        assert_eq!(x.palier, Some(1));
        assert!(x.repoussee && x.etoiles > 0, "{x:?}");
        assert_eq!(x.plan.as_ref().unwrap().ordres, libre);
        let etoiles = x.etoiles;
        assert_eq!(etat.tx, tx + prime(d, 1) * i64::from(etoiles));
        assert_eq!(etat.appeau.ouvert(), 2);
        // D1543 : ce n'est pas « une vraie vague » du carnet.
        let vagues = crate::carnet::MesureCarnet::VaguesRepoussees;
        assert_eq!(crate::carnet::mesurer(&etat, vagues), 0.0);
        // Le palier essayé se connaît en entier ; rejoué, il ne paie que ses étoiles neuves.
        assert_eq!(apercu(d, &etat, 1, libre, t + 1).manoeuvres.len(), TEMPS);
        let avant = etat.tx;
        appeler(d, &mut etat, 1, libre, t + 1).unwrap();
        let neuves = etat.appeau.etoiles_de(1) - etoiles;
        assert_eq!(etat.tx, avant + prime(d, 1) * i64::from(neuves));
    }

    /// Les ordres comptent : le même palier, à la même heure, ne finit pas pareil avec un autre plan ; les salves d'un temps
    /// ne dépendent pas des ordres d'après.
    #[test]
    fn les_ordres_changent_le_combat() {
        use OrdreTir::*;
        let d = donnees();
        let (etat, t) = base("tourelle_normale_1", 4, 0);
        let a = combat(d, &etat, 1, [Volonte, Volonte, Volonte], t);
        let b = combat(d, &etat, 1, [Volonte, Rempart, Surcharge], t);
        let premier = d.plan_defense.salves_par_temps[0];
        assert_eq!(a.salves[..premier], b.salves[..premier]);
        assert_ne!(a.salves[premier], b.salves[premier]);
    }

    /// Le banc de l'Appeau : jusqu'où montent des bases de plus en plus fortes, sans plan et avec le meilleur. À la main.
    #[test]
    #[ignore]
    fn banc_de_l_appeau() {
        use OrdreTir::*;
        let d = donnees();
        let ordres = [Volonte, Barrage, Concentre, Surcharge, Rempart];
        let mut plans = Vec::new();
        for a in ordres {
            for b in ordres {
                for c in ordres {
                    if crate::plan_defense::permis(&[a, b, c]) {
                        plans.push([a, b, c]);
                    }
                }
            }
        }
        for n in 1..=6 {
            println!(
                "palier {n} : {:?} {:?}",
                horde(d, n),
                manoeuvres_palier(d, n)
            );
        }
        std::thread::scope(|s| {
            for (objet, nombre, niveau) in [
                ("tourelle_magique_0", 3, 0),
                ("tourelle_magique_0", 6, 0),
                ("tourelle_normale_1", 6, 0),
                ("tourelle_normale_1", 10, 5),
                ("tourelle_normale_2", 10, 14),
                ("tourelle_normale_2", 20, 30),
            ] {
                let plans = &plans;
                s.spawn(move || {
                    let (etat, t) = base(objet, nombre, niveau);
                    let mut lignes = String::new();
                    for palier in 1..=30 {
                        let h = horde(d, palier);
                        let m = manoeuvres_palier(d, palier);
                        let (mut def, mut best) = (0.0, f64::MAX);
                        for o in plans {
                            let (e, coups) = estimer(d, &etat, &h, (&m, *o), (0, t + 9_000));
                            let note = if e.repoussee_pct >= 50.0 { coups } else { 9.0 };
                            if *o == [Volonte; 3] {
                                def = note;
                            }
                            best = best.min(note);
                        }
                        lignes += &format!(" {palier}:{def:.1}/{best:.1}");
                        if best > 5.0 - 1e-6 {
                            break;
                        }
                    }
                    println!("{nombre} × {objet} niv {niveau} (coups sans plan / meilleur plan) :{lignes}");
                });
            }
        });
    }
}
