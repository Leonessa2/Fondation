//! D2089 (Preda, 02/01 : « l'utilisation d'une autre mine nécessite de détruire le nid qui s'y trouve ») : une mine par ligne de
//! l'Excavation, dehors, de plus en plus loin. Un terrier de l'Essaim dort dans chacune : le joueur le réveille quand il veut,
//! vague après vague ; vidé, il laisse la mine aux Robx.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::assaut::{self, GroupeEcran, HordeEcran, Scene};
use super::calcul::{atan2, PI};
use super::chantier::Tranchees;
use super::regles::{entre, ReglesTerrier};
use super::terrain::{anneau, mil, valide, Terrain, BASE_X, BASE_Z, NB};
use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::types::IdBatiment;

/// La mine d'une ligne : sa case, et les vagues de son terrier déjà tenues.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Mine {
    pub c: usize,
    pub tenues: usize,
}
/// La dernière vague réveillée, telle que l'écran la rejoue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SortieTerrier {
    /// Combien de vagues ont été réveillées depuis le début : l'écran sait ainsi qu'elle est nouvelle.
    pub numero: u32,
    pub ligne: usize,
    /// La vague jouée, à partir de 0.
    pub vague: usize,
    pub tenue: bool,
    /// Le terrier vient d'être vidé.
    pub videe: bool,
    pub degats_pct: f64,
    pub biomasse_kg: f64,
    pub scene: Box<Scene>,
}
/// Une mine telle que l'écran la montre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MineEcran {
    pub c: usize,
    pub tenues: usize,
    pub vagues: usize,
    pub videe: bool,
    /// Le niveau de l'Excavation qui ouvre sa ligne.
    pub niveau: u32,
    /// Ses Robx peuvent y aller.
    pub ouverte: bool,
}

fn vagues(r: &ReglesTerrier, ligne: usize) -> usize {
    r.vagues.get(ligne).copied().unwrap_or(1)
}
fn videe(r: &ReglesTerrier, t: &Tranchees, ligne: usize) -> bool {
    t.mines
        .get(ligne)
        .is_some_and(|m| m.tenues >= vagues(r, ligne))
}
/// Les terriers se vident dans l'ordre : combien le sont.
pub fn videes(d: &Donnees, t: &Tranchees) -> usize {
    (0..t.mines.len())
        .take_while(|&i| videe(&d.tranchees.terrier, t, i))
        .count()
}
/// Les lignes de l'Excavation qui marchent : son niveau les ouvre, et leur terrier est vidé.
pub fn lignes(d: &Donnees, etat: &EtatBase) -> usize {
    let l = d
        .production
        .foreuse
        .lignes(etat.niveau(IdBatiment::Foreuse));
    // Avant la fin de la prise en main, les mines ne sont pas encore repérées.
    if etat.tranchees.mines.is_empty() {
        l
    } else {
        l.min(videes(d, &etat.tranchees))
    }
}
/// Les Robx que l'Excavation peut recevoir.
pub fn places_robots(d: &Donnees, etat: &EtatBase) -> usize {
    let f = &d.production.foreuse;
    let niveau = etat.niveau(IdBatiment::Foreuse);
    f.places_robots(niveau)
        .min(lignes(d, etat) * f.par_ligne(niveau).max(1))
}

/// Un nombre entre 0 et 1, toujours le même pour cette base et cette case.
fn sort(graine: i64, c: usize) -> f64 {
    let n = (graine.wrapping_mul(2_654_435_761) ^ (c as i64).wrapping_mul(40_503)).rem_euclid(9973);
    n as f64 / 9973.0
}
/// Où sont les mines : deux hexagones plus loin à chaque ligne, bien réparties tout autour, hors de ce qui est creusé ou prévu.
fn choisir(t: &Terrain, graine: i64, n: usize) -> Vec<usize> {
    const TOUR: f64 = 2.0 * PI;
    const OR: f64 = 2.399_963;
    let angle = |c: usize| {
        let (x, z) = mil(c);
        atan2(z - BASE_Z, x - BASE_X)
    };
    let a0 = sort(graine, 7) * TOUR;
    let mut pris: Vec<usize> = Vec::new();
    for i in 0..n {
        let but = a0 + i as f64 * OR;
        let premier = 2 * i as i32 + 3;
        let ecart = |c: usize| {
            let a = (angle(c) - but).rem_euclid(TOUR);
            a.min(TOUR - a)
        };
        let loin = |c: usize| {
            let (x, z) = mil(c);
            pris.iter().all(|&p| {
                let (u, v) = mil(p);
                (x - u).hypot(z - v) > 2.5 * super::terrain::P
            })
        };
        // Sa place est à deux anneaux près ; une base très creusée la repousse un peu.
        let c = (0..12).find_map(|k| {
            let ici = if k == 0 {
                premier..=premier + i32::from(i > 0)
            } else {
                premier..=premier + 1 + k
            };
            (0..NB)
                .filter(|&c| valide(c) && ici.contains(&anneau(c)) && t.minable(c) && loin(c))
                .min_by(|&a, &b| {
                    (ecart(a) + sort(graine, a) * 0.3)
                        .total_cmp(&(ecart(b) + sort(graine, b) * 0.3))
                })
        });
        pris.extend(c);
    }
    pris
}
/// Les mines sont repérées quand la défense s'ouvre. Une base d'avant garde celles où travaillent déjà ses Robx, avec les
/// profondeurs qu'elle a payées.
pub fn reperer(d: &Donnees, etat: &mut EtatBase) {
    if !etat.tranchees.ouvertes || !etat.tranchees.mines.is_empty() {
        return;
    }
    let r = &d.tranchees.terrier;
    let f = &d.production.foreuse;
    let par = f.par_ligne(etat.niveau(IdBatiment::Foreuse)).max(1);
    let deja = etat.foreuse.robots.len().div_ceil(par);
    let t = &etat.tranchees;
    let places = choisir(&t.projet(), t.graine, r.vagues.len());
    etat.tranchees.mines = places
        .into_iter()
        .enumerate()
        .map(|(i, c)| Mine {
            c,
            tenues: if i < deja { vagues(r, i) } else { 0 },
        })
        .collect();
    let payees: Vec<String> = etat
        .recherches
        .iter()
        .filter(|id| crate::recherches::ligne_de(id) == 0 && crate::recherches::par_mine(d, id))
        .cloned()
        .collect();
    for ligne in 1..deja {
        for id in &payees {
            etat.recherches
                .insert(crate::recherches::dans_la_mine(id, ligne));
        }
    }
}

/// Ce qui sort d'un terrier à cette vague.
pub fn betes(d: &Donnees, ligne: usize, vague: usize, c: usize, ciel: String) -> HordeEcran {
    let r = &d.tranchees.terrier;
    let n = f64::from(r.niveau_par_ligne) * ligne as f64;
    let h = &d.tranchees.horde;
    let total = vagues(r, ligne);
    let (mut poids, mut cuir) = if ligne == 0 {
        (
            r.premier.get(vague).copied().unwrap_or(1.0),
            entre(&h.cuir, 0.0),
        )
    } else {
        let u = if total > 1 {
            vague as f64 / (total - 1) as f64
        } else {
            1.0
        };
        let force = entre(&d.front.hordes.force_niveau, n) * entre(&h.gru_par_force, n);
        (
            force * (r.rampe[0] + (r.rampe[1] - r.rampe[0]) * u),
            entre(&h.cuir, n),
        )
    };
    let trop = (poids / h.foule_max).max(1.0);
    poids /= trop;
    cuir *= trop;
    // Chaque terrier ajoute une sorte de bête ; les plus grosses ferment la marche.
    let derniere = vague + 1 == total;
    let compte = |des: usize, part: f64, sorte: &str| {
        let p = super::bataille::troupe(sorte).map_or(1.0, |i| super::bataille::TROUPES[i].poids);
        if ligne + 1 >= des {
            (poids * part / p).round() as usize
        } else {
            0
        }
    };
    let beh = if derniere {
        compte(r.colosse_des, r.part_colosse, "beh").max(usize::from(ligne + 1 >= r.colosse_des))
    } else {
        0
    };
    let cra = compte(r.cracheurs_des, r.part_cracheurs, "cra");
    let ail = if vague > 0 {
        compte(r.ailes_des, r.part_ailes, "ail")
    } else {
        0
    };
    let pese = |k: usize, s: &str| {
        k as f64 * super::bataille::troupe(s).map_or(1.0, |i| super::bataille::TROUPES[i].poids)
    };
    let reste = poids - pese(beh, "beh") - pese(cra, "cra") - pese(ail, "ail");
    let gru = (reste.round() as i64).max(2) as usize;
    let dure = |n: usize, v: f64| ((n as f64 / v).clamp(1.0, 20.0) * 1000.0).round() / 1000.0;
    // Une foule nombreuse se partage entre deux entrées.
    let cote = if poids > r.deux_entrees { gru / 3 } else { 0 };
    let mut g = Vec::new();
    let mut groupe = |l: &[(&str, usize, f64, f64)]| {
        let l: Vec<_> = l
            .iter()
            .filter(|q| q.1 > 0)
            .map(|q| (q.0.to_string(), q.1, q.2, q.3))
            .collect();
        if !l.is_empty() {
            g.push(GroupeEcran {
                gal: false,
                l,
                x: Vec::new(),
            });
        }
    };
    let devant = gru - cote;
    // Elles sortent par la gueule du terrier, quelques-unes à la fois.
    if cote > 0 {
        groupe(&[
            ("gru", devant, 0.0, dure(devant, 5.0)),
            ("beh", beh, 2.0, dure(beh, 0.8)),
        ]);
        groupe(&[
            ("cra", cra, 3.0, dure(cra, 2.5)),
            ("gru", cote, 4.0, dure(cote, 5.0)),
        ]);
    } else {
        groupe(&[
            ("gru", devant, 0.0, dure(devant, 5.0)),
            ("cra", cra, 3.0, dure(cra, 2.5)),
            ("beh", beh, 4.0, dure(beh, 0.8)),
        ]);
    }
    groupe(&[("ail", ail, 5.0, dure(ail, 2.0))]);
    let (x, z) = mil(c);
    HordeEcran {
        cuir: (cuir * 1000.0).round() / 1000.0,
        graine: c as i64 * 31 + ligne as i64 * 977 + vague as i64 * 7919,
        ciel,
        cote: super::bataille::vers_ou(x, z),
        g,
        raid: None,
        terrier: Some(c),
    }
}
/// Ce que pèse une vague, en petites bêtes.
fn poids(h: &HordeEcran) -> f64 {
    let p = |s: &str| super::bataille::troupe(s).map_or(1.0, |i| super::bataille::TROUPES[i].poids);
    h.g.iter()
        .flat_map(|g| &g.l)
        .map(|q| p(&q.0) * q.1 as f64)
        .sum()
}
/// La prochaine vague : celle du premier terrier qui n'est pas vidé.
pub fn prochaine(d: &Donnees, etat: &EtatBase, instant: i64) -> Option<(usize, HordeEcran)> {
    let ligne = videes(d, &etat.tranchees);
    let m = etat.tranchees.mines.get(ligne)?;
    let ciel = assaut::temps_qu_il_fait(d, etat, instant);
    Some((ligne, betes(d, ligne, m.tenues, m.c, ciel)))
}
/// Réveiller le terrier : sa vague sort, et la colonie se défend telle qu'elle est.
pub fn reveiller(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Result<(), Refus> {
    if !etat.tranchees.ouvertes {
        return Err(Refus::DemandeInvalide);
    }
    let (ligne, h) = prochaine(d, etat, instant).ok_or(Refus::EmplacementVide)?;
    let r = &d.tranchees.terrier;
    let pese = poids(&h);
    let mut s = assaut::scene(d, etat, instant);
    s.horde = Some(h);
    let issue = assaut::jouer(&s, None);
    s.choix.clone_from(&issue.choix);
    assaut::user(d, etat, &issue, &s, instant);
    // Une vague réveillée exprès ne met jamais la colonie à terre.
    let degats = ((issue.degats - issue.usure).max(0.0) * r.degats_x).min(r.degats_max);
    let avant = etat.degats_pct;
    etat.degats_pct = (avant + degats).min(avant.max(r.jamais_plus_de));
    etat.bouclier_pv = (etat.bouclier_pv - (s.bouclier - issue.bouclier)).max(0.0);
    crate::perimetre::user(d, etat);
    let mut biomasse = 0.0;
    if issue.tenue {
        let kg = (pese * r.biomasse_par_bete).floor();
        let restes = [(crate::restes::BIOMASSE.to_string(), kg)].into();
        biomasse = crate::restes::a_l_entrepot(d, etat, &restes).values().sum();
    }
    let t = &mut etat.tranchees;
    let vague = t.mines[ligne].tenues;
    t.mines[ligne].tenues += usize::from(issue.tenue);
    let fini = videe(r, t, ligne);
    t.sortie = Some(SortieTerrier {
        numero: t.sortie.as_ref().map_or(1, |s| s.numero + 1),
        ligne,
        vague,
        tenue: issue.tenue,
        videe: fini,
        degats_pct: etat.degats_pct - avant,
        biomasse_kg: biomasse,
        scene: Box::new(s),
    });
    if fini {
        crate::journal::noter(
            etat,
            instant,
            crate::journal::Evenement::MineOuverte { ligne },
        );
    }
    Ok(())
}
/// Les mines pour l'écran.
pub fn ecran(d: &Donnees, etat: &EtatBase) -> Vec<MineEcran> {
    let r = &d.tranchees.terrier;
    let f = &d.production.foreuse;
    let marche = lignes(d, etat);
    etat.tranchees
        .mines
        .iter()
        .enumerate()
        .map(|(i, m)| MineEcran {
            c: m.c,
            tenues: m.tenues,
            vagues: vagues(r, i),
            videe: videe(r, &etat.tranchees, i),
            niveau: (0..=200).find(|&n| f.lignes(n) > i).unwrap_or(0),
            ouverte: i < marche,
        })
        .collect()
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::donnees::donnees;
    use crate::tranchees::assaut::essais::base;
    use crate::tranchees::terrain::Entree;

    /// Une base neuve : chaque mine est à sa distance, loin des autres, et rien ne s'y creuse.
    #[test]
    fn chaque_ligne_a_sa_mine_de_plus_en_plus_loin() {
        let d = donnees();
        assert_eq!(
            d.tranchees.terrier.vagues.len(),
            d.production.foreuse.lignes(100)
        );
        assert_eq!(
            d.tranchees.terrier.premier.len(),
            d.tranchees.terrier.vagues[0]
        );
        for graine in 0..40 {
            let t = Terrain::neuf();
            let l = choisir(&t, graine * 7919, 11);
            assert_eq!(l.len(), 11);
            for (i, &c) in l.iter().enumerate() {
                let i = i as i32;
                assert!((2 * i + 3..=2 * i + 4).contains(&anneau(c)), "{i} {c}");
            }
            let t = t.mines(l.iter().copied());
            assert!(l.iter().all(|&c| !t.creusable(c)));
            // Chacun sort au sol, par une vraie entrée.
            for &c in &l {
                let s = t.sorties(c);
                assert!(s.len() >= 3);
                assert!(matches!(s[0].0, Entree::Front(_)));
                assert_eq!(s[0].1[0], c);
            }
        }
    }
    /// Les Robx attendent que le terrier soit vidé ; la première mine s'ouvre avec les tourelles de la prise en main.
    #[test]
    fn un_terrier_vide_ouvre_sa_ligne() {
        let d = donnees();
        let mut e = base(1, 1);
        e.foreuse.robots.clear();
        e.tranchees.mines.clear();
        reperer(d, &mut e);
        assert_eq!((lignes(d, &e), places_robots(d, &e)), (0, 0));
        e.ajouter("robx_1", 2.0);
        let pose = crate::actions::Action::PoserRobot { generation: 1 };
        let t = e.calcule_le;
        assert_eq!(crate::actions::jouer(&mut e, &pose, t), Err(Refus::Terrier));
        for n in 1..=3 {
            reveiller(d, &mut e, t).unwrap();
            let s = e.tranchees.sortie.as_ref().unwrap();
            assert!(s.tenue, "vague {n}");
            assert_eq!((s.numero, s.ligne, s.videe), (n, 0, n == 3));
        }
        assert_eq!(places_robots(d, &e), 1);
        crate::actions::jouer(&mut e, &pose, t).unwrap();
        // La deuxième ligne demande aussi le niveau 10.
        assert_eq!(prochaine(d, &e, t).unwrap().0, 1);
        assert_eq!(ecran(d, &e)[1].niveau, 10);
    }
    /// Une base d'avant garde ses lignes, et les profondeurs déjà payées dans chacune.
    #[test]
    fn une_base_d_avant_garde_ses_mines() {
        let d = donnees();
        let mut e = base(20, 1);
        e.foreuse.robots = vec![1; 3];
        e.recherches.insert("sous_sol_100m".into());
        e.tranchees.mines.clear();
        reperer(d, &mut e);
        assert_eq!(lignes(d, &e), 3);
        assert!(e.recherches.contains("sous_sol_100m#3"));
        assert!(!e.recherches.contains("sous_sol_100m#4"));
    }
    /// Une vague qui passe se rejoue, fait mal sans ruiner, et ne rapporte rien.
    #[test]
    fn une_vague_perdue_se_rejoue() {
        let d = donnees();
        let mut e = base(1, 1);
        e.foreuse.robots.clear();
        e.tranchees.mines.clear();
        e.tourelles.clear();
        reperer(d, &mut e);
        e.tranchees.mines[0].tenues = 3;
        e.tranchees.mines[1].tenues = 3;
        let t = e.calcule_le;
        reveiller(d, &mut e, t).unwrap();
        let s = e.tranchees.sortie.clone().unwrap();
        assert!(!s.tenue);
        assert_eq!((e.tranchees.mines[1].tenues, s.biomasse_kg), (3, 0.0));
        assert!(
            s.degats_pct > 0.0 && s.degats_pct <= 10.0,
            "{}",
            s.degats_pct
        );
    }
    /// Enfermées entre des tranchées, les bêtes percent une paroi.
    #[test]
    fn un_terrier_enferme_perce_une_paroi() {
        use crate::tranchees::terrain::{voisine, Ouvrage, Tuile};
        let mut t = Terrain::neuf();
        let c = choisir(&t, 3, 3)[2];
        t = t.mines([c]);
        for k in 0..6 {
            let v = voisine(c, k) as usize;
            let m = 1 << ((k + 2) % 6) | 1 << ((k + 4) % 6);
            t.d[v] = Some(Tuile::neuve(m, Ouvrage::Rien));
        }
        // Une route de l'anneau à cette ronde.
        t.change();
        let s = t.sorties(c);
        assert!(s.len() <= 1);
        assert!(s.iter().all(|q| matches!(q.0, Entree::Galerie(_))));
    }
    /// Ce que chaque terrier demande à une base du niveau de sa ligne : `cargo test … banc_des_terriers -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn banc_des_terriers() {
        let d = donnees();
        for ligne in 0..11 {
            let niveau = (ligne as u32 * 10).max(1);
            for gen in 1..=2u8 {
                let mut dit = String::new();
                for vague in 0..vagues(&d.tranchees.terrier, ligne) {
                    let (mut ok, mut degats, mut nb) = (0, 0.0, 0);
                    for graine in 0..3 {
                        let mut e = base(niveau, gen);
                        e.tranchees.mines.clear();
                        e.tranchees.graine = graine * 7919;
                        let places = choisir(&e.tranchees.projet(), graine * 7919, 11);
                        e.tranchees.mines = places
                            .iter()
                            .enumerate()
                            .map(|(i, &c)| Mine {
                                c,
                                tenues: match i.cmp(&ligne) {
                                    std::cmp::Ordering::Less => 99,
                                    std::cmp::Ordering::Equal => vague,
                                    std::cmp::Ordering::Greater => 0,
                                },
                            })
                            .collect();
                        nb = prochaine(d, &e, 0)
                            .unwrap()
                            .1
                            .g
                            .iter()
                            .flat_map(|g| &g.l)
                            .map(|q| q.1)
                            .sum::<usize>();
                        reveiller(d, &mut e, 0).unwrap();
                        let s = e.tranchees.sortie.unwrap();
                        ok += u32::from(s.tenue);
                        degats += s.degats_pct / 3.0;
                    }
                    dit += &format!(" {nb}b:{ok}/3({degats:.1})");
                }
                println!("ligne {} gen {gen} niv {niveau} :{dit}", ligne + 1);
            }
        }
    }
}
