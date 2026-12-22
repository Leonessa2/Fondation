//! D1502 : l'Appeau, une balise du Périmètre qui imite une couvée en détresse. Le joueur y appelle une horde quand il veut,
//! palier après palier : le combat se joue comme celui de toute horde, avec le plan de défense (D1500), et se commande en
//! direct. Chaque palier a sa composition et ses manœuvres, fixes et les mêmes pour tous : on apprend d'une défaite. Une
//! étoile ne paie qu'une fois : l'Appeau n'est pas une rente.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{Camp, Combat, EstimationVague, Vague};
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::journal::{noter, Evenement};
use crate::plan_defense::{
    debut_temps, manoeuvres, manoeuvres_vues, ordres_pour, Manoeuvre, Ordres, Plan, TEMPS,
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
    #[ts(type = "number")]
    pub delai_s: i64,
    #[ts(type = "number")]
    pub ecart_s: i64,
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

/// La horde appelée, en route vers la base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AppelHorde {
    pub palier: u32,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// Les ordres donnés pour elle seule ; sinon, le plan de la base.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ordres: Option<Ordres>,
}

impl AppelHorde {
    pub fn ordres(&self, etat: &EtatBase) -> Ordres {
        self.ordres.unwrap_or(etat.plan_defense)
    }
}

/// Où en est le joueur à l'Appeau.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatAppeau {
    /// Les étoiles de chaque palier, du premier au dernier essayé (0 : essayé, pas réussi).
    #[serde(default)]
    pub etoiles: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub appel: Option<AppelHorde>,
}

/// Une horde qui vient sur la base (celle de l'Essaim, ou celle de l'Appeau), et ce que la défense en sait : pour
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
    /// L'heure où chaque temps commence (son ordre ne change plus).
    #[ts(type = "[number, number, number]")]
    pub debuts: [i64; TEMPS],
    pub chances: EstimationVague,
    /// Les coups qu'elle porte en moyenne, bouclier compris (ce que comptent les étoiles).
    pub coups_pct: f64,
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

/// Allume l'Appeau : la horde de ce palier part vers la base.
pub fn appeler(d: &Donnees, etat: &mut EtatBase, palier: u32, instant: i64) -> Result<(), Refus> {
    let r = regles(d);
    if etat.tutoriel < crate::etat::TUTO_LIBRE
        || !etat.connecte(IdBatiment::Perimetre)
        || etat.corrompu(IdBatiment::Perimetre)
        || palier == 0
        || palier > etat.appeau.ouvert()
    {
        return Err(Refus::DemandeInvalide);
    }
    if etat.tourelles.len() < r.tourelles_min {
        return Err(Refus::SansArme);
    }
    let bientot = etat
        .vague
        .as_ref()
        .is_some_and(|v| v.arrivee - instant < r.ecart_s);
    if etat.appeau.appel.is_some() || bientot {
        return Err(Refus::HordeEnRoute);
    }
    etat.appeau.appel = Some(AppelHorde {
        palier,
        arrivee: instant + r.delai_s,
        ordres: None,
    });
    Ok(())
}

/// Combien de manœuvres de ce palier on connaît : toutes si on l'a déjà essayé.
fn vues(d: &Donnees, etat: &EtatBase, appel: &AppelHorde, instant: i64) -> usize {
    if etat.appeau.etoiles.len() >= appel.palier as usize {
        TEMPS
    } else {
        manoeuvres_vues(d, etat, appel.arrivee, instant)
    }
}

/// La ruche d'où une horde appelée est censée venir (la plus proche encore debout ; sinon la première).
fn ruche(d: &Donnees, etat: &EtatBase, instant: i64) -> usize {
    crate::combat::ruche_proche(d, etat, instant).unwrap_or(0)
}

/// Le combat de la horde appelée, tel qu'il se jouera à son arrivée avec les ordres du moment.
pub fn combat(d: &Donnees, etat: &EtatBase, appel: &AppelHorde) -> Combat {
    let plan = Plan {
        regles: &d.plan_defense,
        ordres: appel.ordres(etat),
        manoeuvres: manoeuvres_palier(d, appel.palier),
    };
    let mut c = crate::combat::jouer_au_plan(
        d,
        etat,
        ruche(d, etat, appel.arrivee),
        &horde(d, appel.palier),
        appel.arrivee,
        Some(plan),
    );
    if let Some(x) = c.defense.as_mut() {
        x.palier = Some(appel.palier);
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
    let (mut tenues, mut degats, mut coups) = (0, 0.0, 0.0);
    for k in 1..=essais as i64 {
        let mut m = manoeuvres(d, unites, (arrivee - k, ruche));
        m[..connues.len()].copy_from_slice(connues);
        let plan = Plan {
            regles: &d.plan_defense,
            ordres,
            manoeuvres: m,
        };
        let c = crate::combat::jouer_au_plan(d, etat, ruche, unites, arrivee - k, Some(plan));
        if let Some(x) = c.defense {
            tenues += usize::from(x.repoussee);
            degats += x.degats_pct;
            coups += x.degats_pct + x.bouclier_pct;
        }
    }
    let n = essais.max(1) as f64;
    (
        EstimationVague {
            repoussee_pct: 100.0 * tenues as f64 / n,
            degats_pct: degats / n,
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
    let appel = AppelHorde {
        palier,
        arrivee: instant + regles(d).delai_s,
        ordres: None,
    };
    let n = vues(d, etat, &appel, instant);
    let toutes = manoeuvres_palier(d, palier);
    annonce_de(
        d,
        etat,
        horde(d, palier),
        &toutes[..n],
        ordres,
        (ruche(d, etat, instant), appel.arrivee),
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
        debuts: std::array::from_fn(|k| debut_temps(d, ou.1, k)),
        chances,
        coups_pct,
        prime_tx: palier.map_or(0, |p| reste(d, etat, p)),
    }
}

/// La horde contre laquelle on donne des ordres, son arrivée et ses ordres du moment : celle de l'Appeau d'abord, sinon
/// celle de l'Essaim.
pub fn a_commander(etat: &EtatBase) -> Option<(i64, Ordres)> {
    match &etat.appeau.appel {
        Some(a) => Some((a.arrivee, a.ordres(etat))),
        None => vague_a_commander(etat).map(|v| (v.arrivee, ordres_pour(etat, v.arrivee))),
    }
}

/// Donne ses ordres à cette horde seule.
pub(crate) fn commander(etat: &mut EtatBase, arrivee: i64, ordres: Ordres) {
    match etat.appeau.appel.as_mut() {
        Some(a) => a.ordres = Some(ordres),
        None => etat.ordres_horde = Some(crate::plan_defense::OrdresHorde { arrivee, ordres }),
    }
}

fn vague_a_commander(etat: &EtatBase) -> Option<&Vague> {
    etat.vague.as_ref().filter(|v| !v.tutoriel || v.premiere)
}

/// Ce que la défense sait de la horde annoncée, à cet instant (aucune : rien ne vient).
pub fn annonce(d: &Donnees, etat: &EtatBase, instant: i64) -> Option<Annonce> {
    if let Some(appel) = &etat.appeau.appel {
        let n = vues(d, etat, appel, instant);
        let toutes = manoeuvres_palier(d, appel.palier);
        return Some(annonce_de(
            d,
            etat,
            horde(d, appel.palier),
            &toutes[..n],
            appel.ordres(etat),
            (ruche(d, etat, instant), appel.arrivee),
            Some(appel.palier),
        ));
    }
    let vague = vague_a_commander(etat)?;
    if crate::combat::repousse(d, etat, vague.ruche, vague.arrivee) {
        return None;
    }
    let unites = crate::combat::unites_vague(d, etat, vague);
    let toutes = crate::plan_defense::manoeuvres_vague(d, vague, &unites);
    let n = manoeuvres_vues(d, etat, vague.arrivee, instant);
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

/// Le combat de la horde annoncée tel qu'il se jouera, pour le montrer pendant qu'il se commande.
pub fn combat_annonce(d: &Donnees, etat: &EtatBase) -> Option<Combat> {
    if let Some(appel) = &etat.appeau.appel {
        return Some(combat(d, etat, appel));
    }
    let vague = vague_a_commander(etat)?;
    (!crate::combat::repousse(d, etat, vague.ruche, vague.arrivee))
        .then(|| crate::combat::combat_annonce(d, etat, vague))
}

/// La horde appelée arrive : le combat, ce qu'il coûte, ce qu'il rapporte.
pub fn arrivee(d: &Donnees, etat: &mut EtatBase) {
    let Some(appel) = etat.appeau.appel.take() else {
        return;
    };
    let mut c = combat(d, etat, &appel);
    crate::combat::regler_defense(d, etat, &mut c);
    let rang = appel.palier as usize;
    while etat.appeau.etoiles.len() < rang {
        etat.appeau.etoiles.push(0);
    }
    let Some(x) = c.defense.as_ref() else {
        return;
    };
    let avant = etat.appeau.etoiles[rang - 1];
    let gagnees = x.etoiles.saturating_sub(avant);
    let tx = prime(d, appel.palier) * i64::from(gagnees);
    etat.appeau.etoiles[rang - 1] = avant.max(x.etoiles);
    etat.tx += tx;
    noter(
        etat,
        appel.arrivee,
        Evenement::Appeau {
            palier: appel.palier,
            etoiles: x.etoiles,
            degats_pct: x.degats_pct,
            tx,
        },
    );
    crate::combat::garder(d, etat, c, Camp::Defenseur);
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

    /// Un appel complet : la horde arrive à l'heure, le combat est gardé, l'étoile payée une seule fois.
    #[test]
    fn un_palier_se_joue_et_ne_paie_qu_une_fois() {
        let d = donnees();
        let (mut etat, t) = base("tourelle_normale_1", 6, 0);
        assert_eq!(appeler(d, &mut etat, 2, t), Err(Refus::DemandeInvalide));
        appeler(d, &mut etat, 1, t).unwrap();
        assert_eq!(appeler(d, &mut etat, 1, t), Err(Refus::HordeEnRoute));
        let vu = annonce(d, &etat, t).unwrap();
        assert_eq!(vu.palier, Some(1));
        assert!(vu.prime_tx > 0 && !vu.unites.is_empty());
        let (tx, n) = (etat.tx, etat.combats.len());
        let fin = t + regles(d).delai_s;
        let montre = combat_annonce(d, &etat).unwrap();
        crate::temps::avancer(&mut etat, fin + 1);
        assert!(etat.appeau.appel.is_none());
        assert_eq!(etat.combats.len(), n + 1);
        let c = etat.combats.last().unwrap();
        // Ce que l'interface a montré pendant le combat est ce qui s'est joué.
        assert_eq!((&c.salves, &c.sante), (&montre.salves, &montre.sante));
        let x = c.defense.as_ref().unwrap();
        assert_eq!(x.palier, Some(1));
        assert!(x.repoussee && x.etoiles > 0, "{x:?}");
        assert!(etat.tx >= tx + prime(d, 1) * i64::from(x.etoiles));
        assert_eq!(etat.appeau.ouvert(), 2);
        // Rejoué : pas de seconde prime pour la même étoile.
        let (avant, deja) = (etat.tx, etat.appeau.etoiles_de(1));
        appeler(d, &mut etat, 1, fin + 1).unwrap();
        crate::temps::avancer(&mut etat, fin + 200);
        let gagnees = etat.appeau.etoiles_de(1) - deja;
        assert!(etat.tx - avant < prime(d, 1) * i64::from(gagnees) + 50);
    }

    /// Changer l'ordre d'un temps à venir ne change rien aux salves déjà jouées ; un temps commencé est figé.
    #[test]
    fn le_combat_se_commande_en_direct() {
        let d = donnees();
        let (mut etat, t) = base("tourelle_normale_1", 4, 0);
        appeler(d, &mut etat, 1, t).unwrap();
        let arrivee = a_commander(&etat).unwrap().0;
        let avant = combat_annonce(d, &etat).unwrap();
        let au_choc = debut_temps(d, arrivee, 1) - 5;
        let regler = |etat: &mut EtatBase, o: Ordres, i: i64| {
            crate::plan_defense::regler(d, etat, o, false, i)
        };
        use OrdreTir::*;
        assert_eq!(
            regler(&mut etat, [Rempart, Volonte, Volonte], au_choc),
            Err(Refus::TropTard)
        );
        regler(&mut etat, [Volonte, Rempart, Surcharge], au_choc).unwrap();
        let apres = combat_annonce(d, &etat).unwrap();
        let premier = d.plan_defense.salves_par_temps[0];
        assert_eq!(avant.salves[..premier], apres.salves[..premier]);
        assert_ne!(avant.salves[premier], apres.salves[premier]);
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
