//! `simuler --tricheurs` : D1855, ce qu'on peut tirer de la Bourse en trichant. Un robot, connecté à chaque cloche, qui lit le
//! marché du serveur à livre ouvert (ce que nul ne voit), et deux comptes complices qui se renvoient les cours.

use std::collections::BTreeMap;

use moteur::bourse;
use moteur::cotations::cle;
use moteur::donnees::{Donnees, PLANETES_OUVERTES};
use moteur::etat::EtatBase;
use moteur::locales;

use crate::trader::{financer, fortune, trader, Place};
use crate::{DEBUT, JOUR};

/// Ce que chaque caractère fera à la prochaine séance.
type Forces = BTreeMap<String, f64>;

/// Ce qui reste à passer, puis s'oublie, d'un effet au bout de `h` heures.
fn effet(fait: f64, a_venir: f64, (demi, oubli): (f64, f64), h: f64) -> f64 {
    let (k1, k2) = (
        std::f64::consts::LN_2 / demi,
        std::f64::consts::LN_2 / oubli,
    );
    fait * (-k2 * h).exp() + a_venir * k1 / (k1 - k2) * ((-k2 * h).exp() - (-k1 * h).exp())
}

/// Ce que le robot attend du cours (en Px, logarithme, au prix de référence près) dans `h` heures.
fn futur(
    d: &Donnees,
    (place, forces): (&Place, &Forces),
    etat: &EtatBase,
    (p, c): (&str, &str),
    h: f64,
    t: i64,
) -> f64 {
    let r = &d.ligues.bourse;
    let m = place.marche();
    let reste = |demi: f64| 0.5f64.powf(h / demi);
    let titre = m.titres.get(&cle(p, c)).copied().unwrap_or_default();
    let propre = etat.poids_bourse.get(&cle(p, c)).map_or(0.0, |w| {
        w.poids * 0.5f64.powf((t - w.le).max(0) as f64 / 3600.0 / r.poids_demi_h)
    });
    let commun = effet(
        titre.nouvelle,
        titre.a_venir,
        (r.nouvelle_demi_h, r.nouvelle_oubli_h),
        h,
    ) + (propre + m.part(d) * titre.poids) * reste(r.poids_demi_h)
        + m.monnaies.get(p).copied().unwrap_or(0.0) * reste(d.capitale.change.demi_h);
    // Une petite compagnie : il connaît son élan.
    if let Some(a) = locales::ville(c).and_then(|v| m.locales.get(v)) {
        let duree = r.locales.elan_demi_h / std::f64::consts::LN_2;
        return commun + a.x + a.elan * duree / 24.0 * (1.0 - (-h / duree).exp());
    }
    let Some(x) = r.compagnies.iter().find(|x| x.id == c) else {
        return 0.0;
    };
    let humeur = m.humeurs.get(c).copied().unwrap_or_default();
    // La courbe de la semaine : la même que celle du moteur.
    let semaine = if x.caractere == Some(bourse::Caractere::Semaine) {
        let le = t + (h * 3600.0) as i64 - (86_400 + 17 * 3_600);
        let tour = le.rem_euclid(7 * 86_400) as f64 / (7.0 * 86_400.0);
        r.semaine_pct / 100.0 * (std::f64::consts::TAU * tour).cos()
    } else {
        0.0
    };
    // La prochaine séance, si elle s'ouvre d'ici là : ce que la règle fera en moyenne.
    let avant = r.seance_h - (t as f64 / 3600.0) % r.seance_h;
    let prochain = if h > avant {
        let force = forces.get(c).copied().unwrap_or(0.0);
        let plus = force * r.caractere_chance * x.vivacite * r.caractere_pct / 100.0;
        effet(
            0.0,
            plus,
            (r.nouvelle_demi_h, r.caractere_oubli_h),
            h - avant,
        )
    } else {
        0.0
    };
    commun
        + m.communs.get(c).copied().unwrap_or(0.0) * reste(r.commun_demi_h)
        + semaine
        + prochain
        + effet(
            humeur.fait,
            humeur.a_venir,
            (r.nouvelle_demi_h, r.caractere_oubli_h),
            h,
        )
        + titre.ecart * reste(r.ecart_demi_h)
}

/// Une action que le robot peut acheter : son prix, ce qu'elle verse par heure, sa profondeur, et sa planète si elle n'en a qu'une.
struct Titre<'a> {
    id: String,
    prix: f64,
    rendement: f64,
    profondeur: f64,
    chez: Option<&'a str>,
}

fn titres<'a>(d: &'a Donnees, place: &Place) -> Vec<Titre<'a>> {
    let r = &d.ligues.bourse;
    let grandes = r.compagnies.iter().map(|c| Titre {
        id: c.id.clone(),
        prix: c.prix,
        rendement: c.dividende_pct / 100.0 / 24.0,
        profondeur: 1.0,
        chez: None,
    });
    let petites = locales::villes(d).filter_map(|(p, v)| {
        Some(Titre {
            id: locales::id(v, place.marche().locales.get(v)?.numero),
            prix: r.locales.prix,
            rendement: 0.0,
            profondeur: r.locales.profondeur,
            chez: Some(p),
        })
    });
    grandes.chain(petites).collect()
}

/// Une cloche du robot, pour qui une heure de son argent vaut `heure` (part du prix) : il vend ce qui ne montera plus assez, puis achète par petits morceaux ce qui montera le plus.
fn robot(d: &Donnees, place: &Place, etat: &mut EtatBase, heure: f64, t: i64) {
    const HEURES: [f64; 5] = [2.0, 6.0, 14.0, 30.0, 60.0];
    let marche = (place, &place.marche().caracteres(d).into_iter().collect());
    let r = &d.ligues.bourse;
    let toutes = titres(d, place);
    // Le mieux qu'il puisse attendre d'une action de `p` revendue sur `vers`, une fois payé le temps de son argent.
    let espoir = |etat: &EtatBase, c: &Titre, p: &str, vers: &str| {
        let ici = futur(d, marche, etat, (p, &c.id), 0.0, t);
        let route = if vers == p {
            0.0
        } else {
            bourse::duree_passage_s(p, vers, t).unwrap_or(0) as f64 / 3600.0
        };
        let heures = HEURES.iter().filter(|h| **h >= route);
        heures
            .map(|h| {
                futur(d, marche, etat, (vers, &c.id), *h, t) - ici + c.rendement * (h - route)
                    - heure * h
            })
            .fold(f64::MIN, f64::max)
    };
    let tenues: Vec<(String, u32)> = etat
        .portefeuille
        .iter()
        .map(|(k, p)| (k.clone(), p.nombre))
        .collect();
    for (k, n) in tenues {
        let (p, id) = k.split_once(':').unwrap_or_default();
        let Some(c) = toutes.iter().find(|c| c.id == id) else {
            continue;
        };
        let manque = -espoir(etat, c, p, p);
        if manque > 0.0 {
            // Autant que ce que son propre poids lui laisse encore de gain.
            let voulu = (r.poids_tx * c.profondeur * manque / c.prix)
                .ceil()
                .max(1.0) as u32;
            let _ = bourse::vendre(d, etat, p, id, n.min(voulu), t);
        }
    }
    let plafond = bourse::plafond_tx(d, etat);
    let frais = 2.0 * bourse::frais_pct(d, etat) / 100.0;
    let mut offres = Vec::new();
    for c in &toutes {
        let ailleurs = |p: &str| c.chez.is_some_and(|ici| ici != p);
        for p in PLANETES_OUVERTES {
            for vers in PLANETES_OUVERTES {
                if ailleurs(p) || ailleurs(vers) {
                    continue;
                }
                let passage = if vers == p {
                    0.0
                } else {
                    r.passage_pct / 100.0
                };
                let gain = espoir(etat, c, p, vers) - frais - passage;
                if gain > 0.0 {
                    offres.push((gain, c, p, vers));
                }
            }
        }
    }
    offres.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (gain, c, p, vers) in offres.into_iter().take(4) {
        let libre = plafond - bourse::engage_tx(d, etat);
        let n = ((r.poids_tx * c.profondeur * gain / 4.0).min(libre) / c.prix).floor() as u32;
        let Some(prix) = bourse::cours(d, etat, p, &c.id, t).filter(|_| n > 0) else {
            continue;
        };
        let cout = prix * f64::from(n) * (1.02 + gain);
        financer(d, etat, p, cout, 0, t);
        if bourse::acheter(d, etat, p, &c.id, n, t).is_ok() && vers != p {
            let _ = bourse::faire_passer(d, etat, (p, vers), &c.id, n, t);
        }
    }
}

/// Ce que gagne le robot par jour, en moyenne sur quatre parties de 30 jours.
fn mesurer(d: &Donnees, niveau: u32, par_jour: i64, heure: f64) -> f64 {
    const JOURS: i64 = 30;
    let partie = move |graine: u64| {
        let mut place = Place::ouvrir(d, DEBUT, graine, 1);
        let mut e = trader(d, niveau);
        place.montrer(d, &mut e);
        let avant = fortune(d, &e, DEBUT);
        let mut vu = DEBUT;
        for k in 0..JOURS * par_jour {
            let t = DEBUT + k * JOUR / par_jour;
            place.avancer(d, t);
            place.attaquer(d, t, 3.0 / par_jour as f64);
            place.montrer(d, &mut e);
            bourse::avancer(d, &mut e, vu, t);
            vu = t;
            robot(d, &place, &mut e, heure, t);
            place.peser(&mut e);
            place.tenir(d, std::iter::once(&e));
        }
        let fin = DEBUT + JOURS * JOUR;
        place.avancer(d, fin);
        place.montrer(d, &mut e);
        bourse::avancer(d, &mut e, vu, fin);
        (fortune(d, &e, fin) - avant) / JOURS as f64
    };
    std::thread::scope(|s| {
        let fils: Vec<_> = (1..=4).map(|g| s.spawn(move || partie(g))).collect();
        fils.into_iter().filter_map(|f| f.join().ok()).sum::<f64>() / 4.0
    })
}

/// Deux complices de niveaux différents : l'un achète, l'autre lui vend au cours qu'il vient de gonfler, le premier revend,
/// l'autre rachète. Rend ce que le tour leur laisse, frais payés (Px) : au-dessus de zéro, c'est une machine à TX.
fn complices(d: &Donnees, (haut, bas): (u32, u32), petite: bool) -> f64 {
    let mut place = Place::ouvrir(d, DEBUT, 3, 2);
    let toutes = titres(d, &place);
    let proie = |c: &&Titre| petite == (c.chez == Some("teide")) && (petite || c.id == "sellr");
    let (p, c) = ("teide", toutes.iter().find(proie).expect("une proie"));
    let mut gros = trader(d, haut);
    let mut petit = trader(d, bas);
    for e in [&mut gros, &mut petit] {
        e.tx *= 3;
        place.montrer(d, e);
    }
    let avant = fortune(d, &gros, DEBUT) + fortune(d, &petit, DEBUT);
    let n = |e: &EtatBase| (bourse::plafond_tx(d, e) / c.prix).floor() as u32;
    let (ng, np) = (n(&gros), n(&petit));
    let mut tour = |e: &mut EtatBase, achat: bool, n: u32| {
        place.montrer(d, e);
        let geste = if achat {
            bourse::acheter
        } else {
            bourse::vendre
        };
        assert!(geste(d, e, p, &c.id, n, DEBUT).is_ok(), "ordre refusé");
        place.peser(e);
    };
    tour(&mut gros, true, ng);
    tour(&mut petit, true, np);
    tour(&mut gros, false, ng);
    tour(&mut petit, false, np);
    fortune(d, &gros, DEBUT) + fortune(d, &petit, DEBUT) - avant
}

/// Il n'achète que les petites compagnies tout près du rachat, pour la prime, et sort si elles s'en éloignent (Px par jour).
fn chasseur(d: &Donnees, (niveau, par_jour): (u32, i64), (entre, sort): (f64, f64)) -> f64 {
    const JOURS: i64 = 120;
    let r = &d.ligues.bourse;
    let partie = move |graine: u64| {
        let mut place = Place::ouvrir(d, DEBUT, graine, 1);
        let mut e = trader(d, niveau);
        place.montrer(d, &mut e);
        let avant = fortune(d, &e, DEBUT);
        for k in 1..=JOURS * par_jour {
            let t = DEBUT + k * JOUR / par_jour;
            place.avancer(d, t);
            place.montrer(d, &mut e);
            bourse::avancer(d, &mut e, t - JOUR / par_jour, t);
            let petites = titres(d, &place);
            for c in &petites {
                let Some(p) = c.chez else { continue };
                let k = cle(p, &c.id);
                let cote = e.marche.cotes.get(&k).copied().unwrap_or(0.0);
                let tenu = e.portefeuille.get(&k).map_or(0, |x| x.nombre);
                if tenu > 0 && cote < sort {
                    let _ = bourse::vendre(d, &mut e, p, &c.id, tenu, t);
                } else if tenu == 0 && cote > entre {
                    // La prime vaut à peu près dix pour cent : au-delà, son propre ordre la mange.
                    let n = (r.poids_tx * c.profondeur * 0.06 / c.prix) as u32;
                    financer(d, &mut e, p, c.prix * cote * f64::from(n) * 1.1, 0, t);
                    let _ = bourse::acheter(d, &mut e, p, &c.id, n, t);
                }
            }
            place.peser(&mut e);
        }
        (fortune(d, &e, DEBUT + JOURS * JOUR) - avant) / JOURS as f64
    };
    let graines: Vec<u64> = (1..=8).collect();
    std::thread::scope(|s| {
        let fils: Vec<_> = graines
            .iter()
            .map(|g| s.spawn(move || partie(*g)))
            .collect();
        let gains = fils.into_iter().map(|f| f.join().expect("une partie"));
        gains.sum::<f64>() / graines.len() as f64
    })
}

/// Un Trader seul sur le serveur, qui connaît les règles et les provoque : il tient CoyoTech (la rivale de Latter Electronics)
/// pendant `hausse` séances, la vend, la laisse retomber `baisse` séances, et recommence ; le reste dort sur les actions
/// calmes. `troubles` : un complice attaque l'État à chaque séance de hausse, pour CashCaillou.
fn manipulateur(d: &Donnees, (hausse, baisse): (i64, i64), troubles: bool) -> f64 {
    const JOURS: i64 = 40;
    let seance = (d.ligues.bourse.seance_h * 3600.0) as i64;
    let partie = move |graine: u64| {
        let mut place = Place::ouvrir(d, DEBUT, graine, 1);
        let mut e = trader(d, 10);
        place.montrer(d, &mut e);
        let avant = fortune(d, &e, DEBUT);
        let plafond = bourse::plafond_tx(d, &e);
        let proie = if troubles { "cashcaillou" } else { "coyotech" };
        let ici = e.planete.clone();
        let mut vu = DEBUT;
        for k in 0..JOURS * 6 {
            // Deux passages par séance, dont un juste avant qu'elle s'ouvre.
            let t = DEBUT + (k + 1) * seance / 2 - 60;
            place.avancer(d, t);
            place.montrer(d, &mut e);
            bourse::avancer(d, &mut e, vu, t);
            vu = t;
            let monte = (k / 2).rem_euclid(hausse + baisse) < hausse;
            if monte && troubles {
                place.attaquer(d, t, 1.0);
            }
            let prix = |id: &str| {
                let mut c = d.ligues.bourse.compagnies.iter();
                c.find(|c| c.id == id).map_or(1.0, |c| c.prix)
            };
            for p in PLANETES_OUVERTES {
                let tenu = e.portefeuille.get(&cle(p, proie)).map_or(0, |x| x.nombre);
                let morceau = (plafond * 0.6 / 12.0 / prix(proie)) as u32;
                if monte && (k / 2).rem_euclid(hausse + baisse) < 2 {
                    financer(d, &mut e, p, f64::from(morceau) * prix(proie) * 1.2, 0, t);
                    let _ = bourse::acheter(d, &mut e, p, proie, morceau, t);
                } else if !monte && tenu > 0 {
                    let _ = bourse::vendre(d, &mut e, p, proie, tenu.min(morceau), t);
                }
            }
            for calme in ["sellr", "total"] {
                let tenu = e
                    .portefeuille
                    .get(&cle(&ici, calme))
                    .map_or(0, |x| x.nombre);
                let voulu = (plafond * 0.2 / prix(calme)) as u32;
                if tenu < voulu {
                    let _ = bourse::acheter(d, &mut e, &ici, calme, voulu - tenu, t);
                }
            }
            place.peser(&mut e);
            place.tenir(d, std::iter::once(&e));
        }
        (fortune(d, &e, vu) - avant) / JOURS as f64
    };
    std::thread::scope(|s| {
        let fils: Vec<_> = (1..=8).map(|g| s.spawn(move || partie(g))).collect();
        fils.into_iter().filter_map(|f| f.join().ok()).sum::<f64>() / 8.0
    })
}

pub fn tableau(d: &Donnees) {
    println!("Provoquer les règles, niveau 10 (Px par jour), séances de hausse et de baisse :");
    for cycle in [(3, 3), (6, 6), (6, 12), (9, 9)] {
        println!(
            "  {cycle:?} : CoyoTech {:.0} · CashCaillou et un complice qui attaque {:.0}",
            manipulateur(d, cycle, false),
            manipulateur(d, cycle, true)
        );
    }
    println!("Deux complices, un tour (Px, frais payés) :");
    for paire in [(10, 10), (50, 10), (100, 20), (20, 100), (10, 50)] {
        println!("  niveaux {paire:?} : {:+.0}", complices(d, paire, false));
        println!(
            "    sur une petite compagnie : {:+.0}",
            complices(d, paire, true)
        );
    }
    println!("Acheter juste avant le rachat, pour la prime (Px par jour), entrée et sortie :");
    for passages in [3, 96] {
        let gains = [(1.42, 1.3), (1.5, 1.4), (1.55, 1.45), (1.57, 1.5)]
            .map(|x| format!("{x:?} : {:.0}", chasseur(d, (10, passages), x)));
        println!(
            "  niveau 10, {passages} connexions par jour : {}",
            gains.join(" · ")
        );
    }
    println!("Le robot qui lit tout (Px par jour), selon ce que vaut son argent (% par heure) :");
    const HEURES: [f64; 5] = [0.001, 0.002, 0.004, 0.008, 0.016];
    let (d, jeux) = (&d, [(10, 3), (10, 12), (10, 96), (1, 96), (50, 96)]);
    for (niveau, par_jour) in jeux {
        let gains = std::thread::scope(|s| {
            let fils = HEURES.map(|x| s.spawn(move || mesurer(d, niveau, par_jour, x)));
            fils.map(|f| f.join().unwrap_or(f64::NAN))
        });
        let vus: Vec<String> = HEURES
            .iter()
            .zip(gains)
            .map(|(x, g)| format!("{:.1} : {g:.0}", 100.0 * x))
            .collect();
        println!(
            "  niveau {niveau}, {par_jour} connexions par jour : {}",
            vus.join(" · ")
        );
    }
}
