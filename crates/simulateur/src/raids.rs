//! D1319 (Preda, 19/12 : « le pillage, pas entre colons de la même planète, seulement avec ceux des autres
//! planètes ») : les raids d'un joueur « pillard » sur les colons d'une autre planète (BIBLE §11.2 ter, D35, D685).
//!
//! Le combat et ses effets sont ceux du moteur (`raids::jouer`, `subir`, `mener`) ; ce que le serveur tient entre
//! les bases est refait ici en plus simple : la cible doit être Major (D687) et pas sécurisée (D35), le pillage d'un
//! raid est plafonné à une part du minerai stocké, une base tombée est sécurisée `securisee_s`.
//!
//! Simplifications (rappelées dans D1319) : le saut n'est pas joué sur la carte. La flotte armée du pillard est
//! supposée pouvoir sauter (un Buggy ne vole pas : il lui faudrait un Cargo pour le porter) ; le carburant du saut
//! aller-retour est pris dans sa soute, et elle reste occupée le temps du voyage. Le raid se joue au départ, à
//! l'heure de la cible. Un raid par jour au plus ; pas de couvertures (D689) ni d'interception (D688).
//!
//! `SIM_SONDE=1` : à chaque raid, la même attaque avec 2, 4, 8 et 16 fois son premier véhicule (sur la sortie d'erreur).

use std::collections::BTreeMap;

use moteur::donnees::Donnees;
use moteur::etat::{EtatBase, TUTO_LIBRE};
use moteur::temps::avancer_avec;
use moteur::vue::{grade, Grade};

use crate::joueur::Joueur;
use crate::mesure::Suivi;

pub type Colon = (Joueur, EtatBase, Suivi, String);

const JOUR: i64 = 86_400;

/// Le pillard `i`, à sa connexion qui finit à `t`, part raider la base la plus riche en minerai d'une autre planète.
/// Rend l'heure où sa flotte est de retour (ou `t` s'il ne part pas).
pub fn raider(
    planetes: &BTreeMap<String, Donnees>,
    colons: &mut [Colon],
    i: usize,
    t: i64,
    securisee: &mut [i64],
) -> i64 {
    let d = &planetes[&colons[i].3];
    {
        let (j, e, _, _) = &colons[i];
        if !j.profil.pillard || t < j.dernier_raid + JOUR || grade(e) != Grade::Major {
            return t;
        }
        let Some(f) = e.flottes.first() else {
            return t;
        };
        let a_la_base =
            moteur::trajets::distance(f.position, e.position(d)) <= d.flottes.regles.portee_u;
        if !a_la_base
            || f.saut.is_some()
            || f.trajet.as_ref().is_some_and(|tr| tr.arrivee > t)
            || moteur::combat::combattants(d, f).is_empty()
            || f.vaisseaux.iter().any(|v| v.degats_pct > 0.0)
        {
            return t;
        }
    }
    // La cible : un colon Major d'une autre planète, pas sécurisé, le plus riche en minerai.
    let Some(c) = (0..colons.len())
        .filter(|&k| {
            k != i
                && colons[k].3 != colons[i].3
                && securisee[k] <= t
                && colons[k].1.tutoriel >= TUTO_LIBRE
                && grade(&colons[k].1) == Grade::Major
        })
        .max_by(|&a, &b| {
            let kg =
                |k: usize| moteur::raids::minerai_stocke_kg(&planetes[&colons[k].3], &colons[k].1);
            kg(a).total_cmp(&kg(b))
        })
    else {
        return t;
    };
    let ici = &planetes[&colons[c].3];
    let Some(destination) = d.flottes.saut.destination(&ici.planete) else {
        return t;
    };
    let saut = d.flottes.saut.charge_s + destination.duree_s(t) + d.flottes.saut.approche_s;
    let (attaquant, cible) = if i < c {
        let (a, b) = colons.split_at_mut(c);
        (&mut a[i], &mut b[0])
    } else {
        let (a, b) = colons.split_at_mut(i);
        (&mut b[0], &mut a[c])
    };
    // Le carburant de l'aller et du retour.
    let carburant = 2.0 * attaquant.1.flottes[0].carburant_saut_kg(d, saut);
    let a_bord = attaquant.1.flottes[0]
        .soute
        .get("carburant")
        .copied()
        .unwrap_or(0.0);
    if a_bord < carburant {
        return t;
    }
    let instant = t.max(cible.1.calcule_le);
    avancer_avec(ici, &mut cible.1, instant);
    let r = &ici.flottes.combat.raid;
    let plafond = moteur::raids::minerai_stocke_kg(ici, &cible.1) * r.plafond_pillage_pct / 100.0;
    let butin_pct = attaquant.1.fiche_ligue(d).map_or(0.0, |l| l.butin_pct);
    // D1528 : chacun donne ses ordres sans voir ceux de l'autre : trois ordres différents, tirés du moment et du colon.
    let commandee = EtatBase {
        plan_defense: ordres_au_hasard(instant, c),
        ..cible.1.clone()
    };
    attaquant.1.flottes[0].assaut = ordres_au_hasard(instant, i + 100);
    let mut combat = moteur::raids::jouer(
        ici,
        &attaquant.1.flottes[0],
        0,
        &commandee,
        plafond,
        instant,
        &[],
        butin_pct,
    );
    if std::env::var("SIM_SONDE").is_ok() {
        for n in [2usize, 4, 8, 16] {
            let mut grande = attaquant.1.flottes[0].clone();
            let v = grande.vaisseaux[0].clone();
            for _ in 1..n {
                grande.vaisseaux.push(v.clone());
            }
            *grande
                .soute
                .entry("munitions_percante".into())
                .or_insert(0.0) += 10.0 * n as f64;
            let c =
                moteur::raids::jouer(ici, &grande, 0, &cible.1, plafond, instant, &[], butin_pct);
            let x = c.raid.as_ref();
            eprintln!(
                "SONDE {} buggys → {} : base {:.0} → {:.0} %, pillé {:.0} kg, détruite {}",
                n,
                cible.0.profil.nom,
                x.map_or(0.0, |x| x.base_avant_pct),
                x.map_or(0.0, |x| x.base_apres_pct),
                x.map_or(0.0, |x| moteur::raids::kg_pille(ici, &x.pille))
                    .max(0.0),
                c.flotte_detruite
            );
        }
    }
    let Some(issue) = combat.raid.as_mut() else {
        return t;
    };
    issue.attaquant.clone_from(&attaquant.0.profil.nom);
    issue.cible.clone_from(&cible.0.profil.nom);
    let kg = moteur::raids::kg_pille(ici, &issue.pille);
    let tombee = issue.tombee;
    moteur::raids::subir(ici, &mut cible.1, &combat);
    moteur::raids::mener(d, &mut attaquant.1, 0, &combat, None);
    if let Some(q) = attaquant.1.flottes[0].soute.get_mut("carburant") {
        *q = (*q - carburant).max(0.0);
    }
    if tombee {
        securisee[c] = instant + r.securisee_s;
    }
    attaquant.0.dernier_raid = t;
    attaquant.0.raids += 1;
    attaquant.0.pille_kg += kg;
    attaquant.0.flottes_perdues += u32::from(combat.flotte_detruite);
    cible.0.subis += 1;
    cible.0.perdu_kg += kg;
    cible.0.tombee += u32::from(tombee);
    if std::env::var("SIM_TRACE")
        .is_ok_and(|n| n == attaquant.0.profil.nom || n == cible.0.profil.nom)
    {
        eprintln!(
            "RAID j{:.2} {} → {} : base {:.0} % → {:.0} %, pillé {:.0} kg, flotte détruite {}",
            (t - crate::DEBUT) as f64 / 86_400.0,
            attaquant.0.profil.nom,
            cible.0.profil.nom,
            combat.raid.as_ref().map_or(0.0, |x| x.base_avant_pct),
            combat.raid.as_ref().map_or(0.0, |x| x.base_apres_pct),
            kg.max(0.0),
            combat.flotte_detruite
        );
    }
    t + 2 * saut
}

/// Trois ordres différents parmi les quatre qui ne sont pas « Feu à volonté ».
fn ordres_au_hasard(instant: i64, qui: usize) -> moteur::plan_defense::Ordres {
    use moteur::plan_defense::OrdreTir::{Barrage, Concentre, Rempart, Surcharge};
    let mut restants = vec![Barrage, Concentre, Rempart, Surcharge];
    let mut graine =
        (instant as u64).wrapping_mul(0x9e37_79b9) ^ (qui as u64).wrapping_mul(0x85eb_ca6b);
    std::array::from_fn(|_| {
        graine = graine
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        restants.remove((graine >> 33) as usize % restants.len())
    })
}
