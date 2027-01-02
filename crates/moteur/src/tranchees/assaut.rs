//! D2061 : une vraie horde contre les tranchées. Tout ce qu'il faut pour rejouer la bataille tient dans une [`Scene`] : le
//! serveur la calcule, l'écran la rejoue à l'identique.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bataille::{
    annonce, ciel, forces, module, monte, sorties, troupe, vers_ou, Arrivee, Bataille, Colonie,
    Dur, Enjeu, Groupe, Horde, PlaceTour, Porte,
};
use super::regles::entre;
use super::terrain::{anneau, Terrain, BASE_X, BASE_Z};
use super::troupes::{Engage, EtatBunker, Famille, Poste, Unite, UNITES};
use crate::combat::{Camp, Combat, Defense, UniteCombat};
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;

/// Les escouades qui tiennent dans un bunker.
pub const PLACES_BUNKER: usize = 2;
/// Les gardes d'Open Security ont leur rang à part.
const GARDES: usize = 9000;
/// Au plus tant de véhicules dans une bataille.
const UNITES_MAX: usize = 60;
/// Un véhicule trop abîmé reste sous le bouclier.
const DEGATS_POSTE_MAX: f64 = 60.0;

/// Trois décimales, pas plus : l'écran relit le même nombre au bit près.
fn mil(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Poste3 {
    /// flotte × 100 + rang.
    pub id: usize,
    pub s: String,
    pub poste: String,
    /// D2084 : dans un raid, ce que valent ses points et ses coups (un véhicule de série : 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub x: Option<(f64, f64)>,
}
/// D2084 : une flotte ennemie attaque : ce qu'un coup ôte à la base (points), ce qui lui reste, jusqu'où elle tient.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RaidEcran {
    pub coup: f64,
    pub etat: f64,
    pub tient: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupeEcran {
    /// Il sort d'une galerie creusée sous la tranchée.
    pub gal: bool,
    /// (sorte, nombre, départ, durée)
    pub l: Vec<(String, usize, f64, f64)>,
    /// D2084 : pour chaque sorte, ce que valent les points et les coups de chacun ; vide : 1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<Vec<(f64, f64)>>>", optional)]
    pub x: Vec<Vec<(f64, f64)>>,
}
/// Une horde telle que l'écran la montre : chaque unité de l'Essaim y est un groupe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HordeEcran {
    pub cuir: f64,
    #[ts(type = "number")]
    pub graine: i64,
    pub ciel: String,
    pub cote: usize,
    pub g: Vec<GroupeEcran>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub raid: Option<RaidEcran>,
    /// D2089 : la case du terrier d'où sort cette vague.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub terrier: Option<usize>,
}
/// Une bataille devant la colonie, prête à jouer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(default)]
pub struct Scene {
    pub tuiles: Vec<String>,
    pub morts: Vec<(usize, f64)>,
    /// Les tourelles, par lignes de trois : la famille, et ce que vaut leur puissance (0 : la place est vide).
    pub parc: Vec<(Famille, f64)>,
    pub poses: Vec<(String, usize)>,
    /// Le module de chaque ligne.
    pub lignes: Vec<String>,
    pub bouclier: f64,
    pub mun: [f64; 5],
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dur: Option<String>,
    pub unites: Vec<Poste3>,
    /// (case, niveau, état)
    pub bunkers: Vec<(usize, u8, f64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub horde: Option<HordeEcran>,
    /// Par où chaque groupe est entré.
    pub choix: Vec<String>,
    /// Les puits de l'Excavation, autour de la colonie, un par ligne : la roche, s'il tourne, ce qui attend dehors (0 à 1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<(String, bool, f64)>>", optional)]
    pub puits: Vec<(String, bool, f64)>,
    /// D2089 : la mine de chaque ligne : sa case, et si son terrier est vidé.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<(usize, bool)>>", optional)]
    pub mines: Vec<(usize, bool)>,
}

/// Ce que devient la colonie.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub tenue: bool,
    /// La part de la horde abattue, au poids.
    pub part: f64,
    pub degats: f64,
    pub usure: f64,
    pub bouclier: f64,
    pub brulees: [f64; 5],
    /// (rang, ce qui lui reste de 0 à 1)
    pub amis: Vec<(usize, f64)>,
    pub bunkers: Vec<(usize, f64)>,
    pub morts: Vec<(usize, f64)>,
    pub dur: Option<String>,
    pub choix: Vec<String>,
    /// Ce qui reste à chaque assaillant, de 0 à 1, dans l'ordre où ils partent.
    pub ennemis: Vec<f64>,
}

/// Le véhicule du jeu, tel qu'il se bat dans les tranchées. Aucun : il reste sous le bouclier.
pub(crate) fn troupe_de(modele: &str) -> Option<&'static Unite> {
    let id = match modele {
        "cuirasse" => "destroyer",
        "furtif" => "chasseur",
        "porte_vaisseaux" => "bombardier",
        m => m,
    };
    UNITES.iter().find(|u| u.id == id)
}
/// Ce que l'écran montre pour une créature de l'Essaim.
fn creature(genre: &str) -> &'static str {
    match genre {
        "beh" => "beh",
        "beh_aile" => "beha",
        "cra" | "cafard" => "cra",
        "vermine" | "gru_aile" | "cra_aile" | "cafard_aile" => "ail",
        _ => "gru",
    }
}
fn famille(a: crate::armes::Attaque) -> Famille {
    use crate::armes::Attaque;
    match a {
        Attaque::Percante => Famille::Percante,
        Attaque::Siege => Famille::Siege,
        Attaque::Magique => Famille::Magique,
        Attaque::Chaos => Famille::Chaos,
        _ => Famille::Normale,
    }
}
fn nom(p: Porte) -> String {
    match p {
        Porte::Front(n) => n.to_string(),
        Porte::Galerie(c) => format!("g{c}"),
        Porte::Ciel(i) => format!("c{i}"),
    }
}
/// Les munitions de chaque famille, dans l'ordre de l'écran ; celles des Héros tirent comme les normales.
const MUNITIONS: [&[&str]; 5] = [
    &["munitions_normale", "munitions_heros"],
    &["munitions_percante"],
    &["munitions_siege"],
    &["munitions_magique"],
    &["munitions_chaos"],
];

/// Les tourelles de la colonie, rangées par lignes de trois : (rang dans la ligne, objet, rang au Périmètre). D2082 : avec celles
/// qu'on monte ou qu'on démonte.
fn tours(d: &Donnees, etat: &EtatBase, instant: i64) -> Vec<(usize, String, Option<usize>)> {
    if etat.corrompu(crate::types::IdBatiment::Perimetre) {
        return Vec::new();
    }
    let rangs = crate::perimetre::rangs(d, etat);
    let mut pris: Vec<usize> = Vec::new();
    let mut l: Vec<(usize, String, Option<usize>)> = Vec::new();
    for (i, (o, ligne)) in etat.tourelles.iter().zip(rangs).enumerate() {
        if pris.len() <= ligne {
            pris.resize(ligne + 1, 0);
        }
        l.push((ligne * 3 + pris[ligne].min(2), o.clone(), Some(i)));
        pris[ligne] += 1;
    }
    // Celles que loue Open Security, sans module.
    let suite = pris.len() * 3;
    let louees = crate::locations::tourelles(etat, instant);
    l.extend(
        louees
            .iter()
            .enumerate()
            .map(|(k, o)| (suite + k, o.to_string(), None)),
    );
    l
}

/// Où se dresse chaque tourelle : là où le joueur l'a mise ; sinon, D2080, à la distance de sa ligne (la première sur la
/// colonie) ; faute de tuile, sur un bastion libre.
pub fn places(d: &Donnees, etat: &EtatBase, t: &Terrain, instant: i64) -> Vec<(usize, String)> {
    let tours = tours(d, etat, instant);
    // Bien réparties tout autour, quel que soit leur nombre.
    let dedans = |q: &(usize, String, Option<usize>)| q.2.is_none() || q.0 < 3;
    let n = tours.iter().filter(|q| dedans(q)).count().clamp(1, 8);
    let mut bastions: Vec<usize> = (0..n).map(|k| k * 8 / n).collect();
    bastions.extend((0..8).filter(|i| !(0..n).any(|k| k * 8 / n == *i)));
    let mut libres: Vec<String> = bastions.iter().map(|i| format!("b{i}")).collect();
    let mut bords: Vec<usize> = (0..t.d.len())
        .filter(|&c| t.d[c].is_some_and(|q| q.tourelle().is_some()))
        .collect();
    bords.sort_by_key(|&c| (anneau(c), c));
    let mut bords: Vec<(usize, String)> = bords
        .into_iter()
        .map(|c| (crate::perimetre::zone(c), format!("d{c}")))
        .collect();
    let voulue = |i: &Option<usize>| {
        i.and_then(|i| etat.tranchees.places.get(&i))
            .filter(|p| super::chantier::place_tient(t, p))
            .cloned()
    };
    let choisies: Vec<Option<String>> = tours.iter().map(|q| voulue(&q.2)).collect();
    let prise = |p: &String| choisies.iter().flatten().any(|q| q == p);
    libres.retain(|p| !prise(p));
    bords.retain(|p| !prise(&p.1));
    let mut ici = |q: &(usize, String, Option<usize>)| {
        let sa_ligne = bords.iter().position(|b| !dedans(q) && b.0 == q.0 / 3);
        match sa_ligne {
            Some(k) => Some(bords.remove(k).1),
            None if !libres.is_empty() => Some(libres.remove(0)),
            None => (!bords.is_empty()).then(|| bords.remove(0).1),
        }
    };
    tours
        .iter()
        .zip(&choisies)
        .filter_map(|(q, p)| Some((q.0, p.clone().or_else(|| ici(q))?)))
        .collect()
}

fn en_travaux(etat: &EtatBase, i: Option<usize>) -> bool {
    i.is_some_and(|i| etat.tranchees.en_travaux(i))
}
/// La colonie telle qu'elle se défendra : son terrain, ses tourelles, ses véhicules postés, ses munitions.
pub fn scene(d: &Donnees, etat: &EtatBase, instant: i64) -> Scene {
    let t = etat.tranchees.pret();
    let tours = tours(d, etat, instant);
    let n = tours.iter().map(|q| q.0 + 1).max().unwrap_or(0);
    let mut parc = vec![(Famille::Normale, 0.0); n];
    for (rang, objet, _) in &tours {
        let g = crate::armes::lire(&d.flottes.tourelles, objet)
            .map_or(Famille::Normale, |t| famille(t.famille.attaque));
        let p = d.flottes.apport(objet).map_or(0.0, |a| a.puissance);
        parc[*rang] = (g, mil(p / 30.0));
    }
    let lignes = (0..n.div_ceil(3))
        .map(|l| {
            etat.modules_tir
                .get(&l)
                .map(|m| m.trim_start_matches("module_").to_string())
                .unwrap_or_default()
        })
        .collect();
    let stock = crate::combat::munitions_perimetre(etat);
    let x = d.tranchees.horde.munitions_x.max(1e-6);
    let mun = MUNITIONS.map(|l| {
        let kg: f64 = l.iter().filter_map(|o| stock.get(*o)).sum();
        mil(kg / x) + 0.0
    });
    let lieu = etat.position(d);
    // Celui qui n'a pas de poste attend sous le bouclier, et se bat s'il tombe.
    let mut unites = Vec::new();
    for (f, flotte) in etat.flottes.iter().enumerate() {
        if !flotte.est_a(d, lieu) {
            continue;
        }
        let prets = crate::combat::combattants(d, flotte);
        for (i, v) in flotte.vaisseaux.iter().enumerate() {
            let Some(u) = troupe_de(&v.modele) else {
                continue;
            };
            let sert = u.soigne || u.phare > 0.0 || prets.contains(&i);
            if sert && v.degats_pct < DEGATS_POSTE_MAX {
                unites.push(Poste3 {
                    id: f * 100 + i,
                    s: u.id.into(),
                    poste: v.poste.clone().unwrap_or_else(|| Poste::Base.cle()),
                    x: None,
                });
            }
        }
    }
    // Les postés d'abord ; au-delà, les autres restent au hangar.
    unites.sort_by_key(|u| u.poste == "base");
    unites.truncate(UNITES_MAX);
    // Deux gardes d'Open Security valent une escouade sur l'anneau.
    let gardes = crate::securite::en_poste(etat, instant) as usize;
    unites.extend((0..gardes.div_ceil(2)).map(|k| Poste3 {
        id: GARDES + k,
        s: "predaciens".into(),
        poste: "anneau".into(),
        x: None,
    }));
    Scene {
        poses: places(d, etat, &t, instant)
            .into_iter()
            .filter(|(rang, _)| !tours.iter().any(|q| q.0 == *rang && en_travaux(etat, q.2)))
            .map(|(rang, p)| (p, rang))
            .collect(),
        tuiles: super::chantier::ecrire(&t),
        morts: etat.tranchees.morts.iter().map(|(&c, &n)| (c, n)).collect(),
        parc,
        lignes,
        bouclier: mil(crate::dome::au_combat(d, etat).map_or(0.0, |b| b.0)),
        mun,
        dur: etat.tranchees.dur.clone(),
        unites,
        bunkers: etat
            .tranchees
            .bunkers
            .iter()
            .map(|(&c, b)| (c, b.n, mil(b.etat)))
            .collect(),
        horde: None,
        choix: Vec::new(),
        puits: puits(d, etat),
        mines: {
            let n = super::terriers::videes(d, &etat.tranchees);
            let l = etat.tranchees.mines.iter().enumerate();
            l.map(|(i, m)| (m.c, i < n)).collect()
        },
    }
}
/// D2085 (Preda, 01/01) : ce que l'on voit de l'Excavation autour de la colonie.
fn puits(d: &Donnees, etat: &EtatBase) -> Vec<(String, bool, f64)> {
    use crate::types::IdBatiment::Foreuse;
    let (r, niveau) = (&d.production.foreuse, etat.niveau(Foreuse));
    let plein =
        crate::stockage::stockage(d, etat, Foreuse).map_or(0.0, |s| s.remplissage().min(1.0));
    let va = etat.connecte(Foreuse) && plein < 1.0;
    (0..super::terriers::lignes(d, etat))
        .map(|l| {
            let robx = etat.foreuse.robots.len() > l * r.par_ligne(niveau).max(1);
            (r.objet.clone(), va && robx, mil(plein))
        })
        .collect()
}

impl Scene {
    fn terrain(&self) -> Terrain {
        let mut t = super::chantier::lire(&self.tuiles);
        for &(c, n) in &self.morts {
            if let Some(m) = t.m.get_mut(c) {
                *m = n as f32;
            }
        }
        t.mines(self.mines.iter().map(|m| m.0))
    }
    fn colonie(&self) -> Colonie {
        Colonie {
            parc: self.parc.clone(),
            poses: self
                .poses
                .iter()
                .filter_map(|(p, rang)| Some((PlaceTour::lu(p)?, *rang)))
                .collect(),
            lignes: self.lignes.iter().map(|m| module(m)).collect(),
            bouclier: self.bouclier,
            mun: self.mun,
            dur: self.dur.as_deref().and_then(Dur::lu),
            unites: self
                .unites
                .iter()
                .filter_map(|u| {
                    Some(Engage {
                        id: u.id,
                        s: UNITES.iter().position(|q| q.id == u.s)?,
                        poste: Poste::lu(&u.poste)?,
                        x: u.x.unwrap_or((1.0, 1.0)),
                    })
                })
                .collect(),
            bunkers: self
                .bunkers
                .iter()
                .map(|&(c, n, etat)| EtatBunker { c, n, etat })
                .collect(),
        }
    }
}
impl HordeEcran {
    fn horde(&self) -> Horde {
        Horde {
            cuir: self.cuir,
            graine: self.graine,
            ciel: ciel(&self.ciel),
            raid: self.raid.is_some(),
            enjeu: self.raid.as_ref().map(|r| Enjeu {
                coup: r.coup,
                etat: r.etat,
                tient: r.tient,
            }),
            seisme: None,
            cote: Some(self.cote),
            terrier: self.terrier,
            g: self
                .g
                .iter()
                .map(|g| Groupe {
                    x: g.x.clone(),
                    gal: g.gal,
                    l: g.l
                        .iter()
                        .filter_map(|(t, n, a, b)| Some((troupe(t)?, *n, *a, *b)))
                        .collect(),
                })
                .filter(|g: &Groupe| !g.l.is_empty())
                .collect(),
        }
    }
}

/// Le temps qu'il fait devant la colonie, tel que la bataille le compte.
pub(crate) fn temps_qu_il_fait(d: &Donnees, etat: &EtatBase, instant: i64) -> String {
    let m = crate::dangers::meteo(d, etat.position(d), instant);
    match m.as_ref().map_or("", |m| m.sorte.as_str()) {
        "tempete" | "cyclone" => "tempete",
        "brouillard" | "fumees" | "nuage_magnetique" => "brouillard",
        "pluie" | "neige" => "pluie",
        _ => "clair",
    }
    .into()
}

/// Cette horde, telle que l'écran la montre : la même force, en foule. `depuis` (D2092) : un point de sa route, juste avant la
/// colonie ; sans lui, elle vient tout droit de son nid.
pub fn horde(
    d: &Donnees,
    etat: &EtatBase,
    ruche: usize,
    unites: &[(String, usize)],
    instant: i64,
    depuis: Option<Point>,
) -> HordeEcran {
    let r = &d.tranchees.horde;
    let gru = entre(&r.gru_par_force, f64::from(etat.niveau_base()));
    // Le poids de chaque sorte, un gru valant 1.
    let mut poids: std::collections::BTreeMap<&str, f64> = Default::default();
    for (genre, n) in unites {
        let f = crate::hordes::force(d, &[(genre.clone(), *n)]);
        *poids.entry(creature(genre)).or_default() += f * gru;
    }
    let mut total: f64 = poids.values().sum();
    // Une foule trop grande ne grossit plus : ses bêtes encaissent davantage.
    let trop = (total / r.foule_max).max(1.0);
    total /= trop;
    for w in poids.values_mut() {
        *w /= trop;
    }
    // Une petite base ne voit pas de colosse : son poids revient à la foule.
    if f64::from(etat.niveau_base()) < r.colosse_des {
        for (gros, foule) in [("beh", "gru"), ("beha", "ail")] {
            if let Some(w) = poids.remove(gros) {
                *poids.entry(foule).or_default() += w;
            }
        }
    }
    let nombre = |s: &str| {
        let w = poids.get(s).copied().unwrap_or(0.0);
        let p = troupe(s).map_or(1.0, |i| super::bataille::TROUPES[i].poids);
        if w > 0.0 {
            ((w / p).round() as usize).max(1)
        } else {
            0
        }
    };
    let (gru, cra, beh, ail, beha) = (
        nombre("gru"),
        nombre("cra"),
        nombre("beh"),
        nombre("ail"),
        nombre("beha"),
    );
    let dure = |n: usize, v: f64| mil((n as f64 / v).clamp(1.0, 20.0));
    let graine = instant.rem_euclid(1_000_000_007) + ruche as i64 * 7919;
    // Une horde nombreuse se partage ; une fois sur trois, une part creuse sa galerie.
    let gal = if total > 130.0 && graine.rem_euclid(3) == 0 {
        gru / 4
    } else {
        0
    };
    let cote2 = if total > 90.0 { (gru - gal) / 3 } else { 0 };
    let devant = gru - gal - cote2;
    let mut g: Vec<GroupeEcran> = Vec::new();
    let mut groupe = |gal: bool, l: &[(&str, usize, f64, f64)]| {
        let l: Vec<_> = l
            .iter()
            .filter(|q| q.1 > 0)
            .map(|q| (q.0.to_string(), q.1, q.2, q.3))
            .collect();
        if !l.is_empty() {
            g.push(GroupeEcran {
                gal,
                l,
                x: Vec::new(),
            });
        }
    };
    groupe(
        false,
        &[
            ("gru", devant, 0.0, dure(devant, 8.5)),
            ("beh", beh, 2.0, dure(beh, 1.0)),
        ],
    );
    groupe(
        false,
        &[
            ("cra", cra, 4.0, dure(cra, 3.0)),
            ("gru", cote2, 5.0, dure(cote2, 8.0)),
        ],
    );
    groupe(true, &[("gru", gal, 9.0, dure(gal, 8.5))]);
    let sol = gru + cra + beh > 0;
    let t0 = if sol { 7.0 } else { 0.0 };
    let (a1, a2) = if ail > 14 {
        (ail - ail / 2, ail / 2)
    } else {
        (ail, 0)
    };
    groupe(
        false,
        &[
            ("ail", a1, t0, dure(a1, 2.2)),
            ("beha", beha, t0 + 3.0, dure(beha, 0.5)),
        ],
    );
    groupe(false, &[("ail", a2, t0 + 3.0, dure(a2, 2.2))]);
    let venue = depuis.or_else(|| crate::combat::lieu_ruche(d, etat, ruche));
    let (x, z) = match (venue, etat.position(d)) {
        (Some(a), b) => {
            let [x, z] = crate::trajets::ecart(b, a);
            (BASE_X + x, BASE_Z + z)
        }
        _ => (BASE_X + 1.0, BASE_Z),
    };
    HordeEcran {
        cuir: mil(entre(&r.cuir, f64::from(etat.niveau_base())) * trop),
        graine,
        ciel: temps_qu_il_fait(d, etat, instant),
        cote: vers_ou(x, z),
        g,
        raid: None,
        terrier: None,
    }
}

/// La force de la horde qu'attend une base de ce niveau, son moral compté.
pub fn moral(etat: &EtatBase) -> f64 {
    etat.tranchees.moral.unwrap_or(1.0)
}

/// Joue la bataille. Le résultat des dernières est gardé : l'écran et le serveur relisent souvent la même base.
pub fn jouer(s: &Scene, vu: Option<&Scene>) -> Issue {
    static DEJA: Mutex<Vec<(String, Issue)>> = Mutex::new(Vec::new());
    const GARDEES: usize = 24;
    let cle = serde_json::to_string(&(s, vu)).unwrap_or_default();
    if let Ok(l) = DEJA.lock() {
        if let Some(q) = l.iter().find(|q| q.0 == cle) {
            return q.1.clone();
        }
    }
    let issue = calculer(s, vu);
    if let Ok(mut l) = DEJA.lock() {
        if l.len() >= GARDEES {
            l.remove(0);
        }
        l.push((cle, issue.clone()));
    }
    issue
}
fn calculer(s: &Scene, vu: Option<&Scene>) -> Issue {
    let (t, c) = (s.terrain(), s.colonie());
    let Some(h) = s
        .horde
        .as_ref()
        .map(HordeEcran::horde)
        .filter(|h| !h.g.is_empty())
    else {
        return Issue {
            tenue: true,
            part: 1.0,
            degats: 0.0,
            usure: 0.0,
            bouclier: s.bouclier,
            brulees: [0.0; 5],
            amis: Vec::new(),
            bunkers: Vec::new(),
            morts: Vec::new(),
            dur: s.dur.clone(),
            choix: Vec::new(),
            ennemis: Vec::new(),
        };
    };
    let choix = match h.terrier.map(|m| du_terrier(&t, &h, m)) {
        Some(l) if !l.is_empty() => l,
        _ => {
            let gal = h.g.iter().any(|g| g.gal);
            let f = forces(&t, &c, h.ciel, gal);
            choisir(s, &h, vu, &f, gal)
        }
    };
    let mut b = Bataille::neuve(&t, &c, &monte(&h, &choix));
    b.joue();
    Issue {
        tenue: b.tenue,
        part: b.part,
        degats: b.degats,
        usure: b.usure,
        bouclier: b.bou.max(0.0),
        brulees: b.brulees,
        amis: b
            .amis
            .iter()
            .map(|a| {
                let h = if a.perdu.is_some() { 0.0 } else { a.pv / a.pv0 };
                (a.u.id, h.clamp(0.0, 1.0))
            })
            .collect(),
        bunkers: b
            .bunkers
            .iter()
            .map(|k| (k.c, (k.pv / k.pv0.max(1e-9) * 100.0).clamp(0.0, 100.0)))
            .collect(),
        morts: b
            .morts
            .iter()
            .enumerate()
            .filter(|(_, n)| **n > 0.0)
            .map(|(c, n)| (c, f64::from(*n)))
            .collect(),
        dur: b.endurcit().map(|d| d.nom().to_string()),
        choix: choix.iter().map(|e| nom(e.id)).collect(),
        ennemis: b
            .e
            .iter()
            .map(|e| (e.pv / e.pv0.max(1e-9)).clamp(0.0, 1.0))
            .collect(),
    }
}
/// D2089 : par où passe chaque groupe d'un terrier : au sol, l'entrée la plus proche de sa gueule, puis la suivante ; en l'air,
/// tout droit.
fn du_terrier(t: &Terrain, h: &Horde, mine: usize) -> Vec<Arrivee> {
    let l = sorties(t, mine);
    let Some(premiere) = l.first() else {
        return Vec::new();
    };
    let mut k = 0;
    h.g.iter()
        .map(|g| {
            if super::bataille::TROUPES[g.l[0].0].air {
                return Arrivee {
                    id: Porte::Ciel(premiere.cote),
                    r: None,
                    rs: None,
                    ra: Vec::new(),
                    ..premiere.clone()
                };
            }
            k += 1;
            l[(k - 1).min(l.len() - 1)].clone()
        })
        .collect()
}
type Forces = (Vec<Arrivee>, Vec<Arrivee>);
/// Par où passe chaque groupe : ce que la scène en dit déjà, sinon ce que l'Essaim choisit sur ce qu'il a vu.
fn choisir(s: &Scene, h: &Horde, vu: Option<&Scene>, f: &Forces, gal: bool) -> Vec<Arrivee> {
    let dits: Option<Vec<Arrivee>> = (!s.choix.is_empty())
        .then(|| {
            s.choix
                .iter()
                .map(|n| f.0.iter().chain(&f.1).find(|e| nom(e.id) == *n).cloned())
                .collect()
        })
        .flatten();
    if let Some(l) = dits.filter(|l| l.len() == h.g.len()) {
        return l;
    }
    let (tv, mut cv) = match vu {
        Some(v) => (v.terrain(), v.colonie()),
        None => (Terrain::neuf(), s.colonie()),
    };
    // La première fois, elle ne connaît que la colonie, sans rien au bord des tranchées.
    if vu.is_none() {
        cv.poses.retain(|p| matches!(p.0, PlaceTour::Bastion(_)));
        cv.bunkers.clear();
        cv.unites.clear();
    }
    cv.dur = s.dur.as_deref().and_then(Dur::lu);
    let alors = forces(&tv, &cv, ciel("clair"), gal);
    annonce(h, &alors, f, 0)
}

/// Un véhicule de la base, vu de l'écran de la défense.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VehiculeDefense {
    /// flotte × 100 + rang.
    pub id: usize,
    pub s: String,
    pub modele: String,
    pub poste: String,
    /// Assez en état, et de quoi tirer.
    pub pret: bool,
}
/// Tout ce que montre l'écran de la défense.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EcranDefense {
    /// La colonie telle qu'elle se bat maintenant, et la horde annoncée (sinon, celle que son niveau attire).
    pub scene: Scene,
    pub tranchees: super::chantier::Tranchees,
    /// Le terrain le jour de l'attaque.
    pub ce_jour: Vec<String>,
    #[ts(type = "number")]
    pub maintenant: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub arrivee: Option<i64>,
    pub partage: super::chantier::Partage,
    /// Ce qu'un Robx d'ici fait, un Gen I valant 1, et le temps qu'il reste à creuser (heures).
    pub allure: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub creuse_h: Option<f64>,
    /// À l'Entrepôt : les Robx (génération, nombre), les pièges, les plaques.
    pub robx: Vec<(u8, u32)>,
    pub pieges: Vec<(String, u32)>,
    pub plaques: f64,
    #[ts(type = "number")]
    pub tx: i64,
    pub etat_pct: f64,
    /// Le rang au Périmètre de chaque tourelle de `scene.parc` ; rien pour une place vide ou une tourelle louée.
    pub tourelles: Vec<Option<usize>>,
    /// D2082 : les tourelles qu'on monte ou qu'on démonte : place, rang dans `scene.parc`, avancement (0 à 1), on la démonte.
    pub travaux: Vec<(String, usize, f64, bool)>,
    /// D2080 : les lignes ouvertes du Périmètre : les tourelles que tient chacune.
    pub lignes: Vec<usize>,
    pub vehicules: Vec<VehiculeDefense>,
    /// D2089 : les mines, et la prochaine vague du premier terrier qui n'est pas vidé (son rang, ce qui en sort).
    pub mines: Vec<super::terriers::MineEcran>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub terrier: Option<(usize, HordeEcran)>,
    /// D2092 : la colonie a repéré la horde qui arrive : elle sait à peu près de quel côté.
    pub reperee: bool,
    pub regles: super::regles::ReglesTranchees,
}
pub fn ecran(d: &Donnees, etat: &EtatBase) -> Option<EcranDefense> {
    use super::chantier::avancer;
    let t = &etat.tranchees;
    if !t.ouvertes {
        return None;
    }
    let maintenant = etat.calcule_le;
    let mut s = scene(d, etat, maintenant);
    let vague = etat.vague.as_ref().filter(|v| !v.tutoriel);
    s.horde = Some(match vague {
        Some(v) if !v.unites.is_empty() => horde(d, etat, v.ruche, &v.unites, v.arrivee, v.depuis),
        _ => {
            let ici = etat.position(d);
            let loin = |r: usize| {
                crate::combat::lieu_ruche(d, etat, r)
                    .map_or(f64::INFINITY, |p| (p[0] - ici[0]).hypot(p[1] - ici[1]))
            };
            let ruche = vague.map_or_else(
                || {
                    (0..d.carte.ruches.len())
                        .min_by(|&a, &b| loin(a).total_cmp(&loin(b)))
                        .unwrap_or(0)
                },
                |v| v.ruche,
            );
            let niveau = crate::combat::niveau_ruche(d, etat, ruche, maintenant);
            let u = crate::hordes::unites(d, niveau, false);
            let jour = maintenant - maintenant.rem_euclid(86_400);
            let u = crate::hordes::a_sa_mesure(d, etat, &u, jour);
            horde(d, etat, ruche, &u, jour, None)
        }
    });
    let mut alors = etat.clone();
    let arrivee = vague.map(|v| v.arrivee);
    if let Some(a) = arrivee {
        avancer(d, &mut alors, (a - maintenant).max(0) as f64 / 3600.0);
    }
    let equipe = super::chantier::equipe_defense(d, t);
    let mut tourelles = vec![None; s.parc.len()];
    for (rang, _, i) in tours(d, etat, maintenant) {
        tourelles[rang] = i;
    }
    let travaux = places(d, etat, &t.pret(), maintenant)
        .into_iter()
        .filter_map(|(rang, p)| {
            let q = t.tours.iter().find(|q| Some(q.i) == tourelles[rang])?;
            Some((p, rang, q.f, q.ote))
        })
        .collect();
    let lieu = etat.position(d);
    let mut vehicules = Vec::new();
    for (f, flotte) in etat.flottes.iter().enumerate() {
        if !flotte.est_a(d, lieu) {
            continue;
        }
        for (i, v) in flotte.vaisseaux.iter().enumerate() {
            let id = f * 100 + i;
            if let Some(u) = troupe_de(&v.modele) {
                vehicules.push(VehiculeDefense {
                    id,
                    s: u.id.into(),
                    modele: v.modele.clone(),
                    poste: v.poste.clone().unwrap_or_else(|| Poste::Base.cle()),
                    pret: s.unites.iter().any(|q| q.id == id),
                });
            }
        }
    }
    let nombre = |o: &str| crate::perimetre::stock(etat, o).floor().max(0.0) as u32;
    let robx = (1..=d.production.foreuse.robx.len() as u8)
        .map(|g| (g, nombre(&format!("robx_{g}"))))
        .filter(|q| q.1 > 0)
        .collect();
    let mut pieges: Vec<(String, u32)> = Vec::new();
    for (k, _) in super::terrain::SORTES {
        for n in 1..=3 {
            let p = super::terrain::Piege { k, n };
            let q = nombre(&super::regles::objet(p));
            if q > 0 {
                pieges.push((p.cle(), q));
            }
        }
    }
    Some(EcranDefense {
        ce_jour: super::chantier::ecrire(&alors.tranchees.pret()),
        maintenant,
        arrivee,
        allure: equipe.allure,
        creuse_h: equipe.creuse_h,
        partage: equipe.partage,
        robx,
        pieges,
        plaques: etat.stock(&d.tranchees.bunker.objet).floor(),
        tx: etat.tx,
        etat_pct: crate::raids::etat_base_pct(etat),
        tourelles,
        travaux,
        lignes: crate::perimetre::places(d, etat.niveau(crate::types::IdBatiment::Perimetre)),
        vehicules,
        mines: super::terriers::ecran(d, etat),
        terrier: super::terriers::prochaine(d, etat, maintenant),
        reperee: arrivee.is_some_and(|a| a - maintenant <= d.flottes.combat.defense.annonce_s),
        regles: d.tranchees.clone(),
        tranchees: t.clone(),
        scene: s,
    })
}

/// La horde d'une vague contre la base : la bataille des tranchées, racontée comme les autres combats.
pub fn jouer_horde(
    d: &Donnees,
    etat: &EtatBase,
    ruche: usize,
    unites: &[(String, usize)],
    instant: i64,
    depuis: Option<Point>,
) -> (Combat, Issue) {
    let mut s = scene(d, etat, instant);
    s.horde = Some(horde(d, etat, ruche, unites, instant, depuis));
    let issue = jouer(&s, etat.tranchees.vu.as_deref());
    s.choix.clone_from(&issue.choix);
    let mut camps: Vec<UniteCombat> = Vec::new();
    for (genre, n) in unites {
        camps.extend((0..*n).map(|_| UniteCombat {
            camp: Camp::Assaillant,
            genre: genre.clone(),
            vaisseau: None,
            modele: None,
        }));
    }
    let n = camps.len();
    camps.push(UniteCombat {
        camp: Camp::Defenseur,
        genre: "bat".into(),
        vaisseau: None,
        modele: None,
    });
    let avant = crate::raids::etat_base_pct(etat) / 100.0;
    let tombes = (issue.part * n as f64 + 1e-9).floor() as usize;
    let mut fin: Vec<f64> = (0..n).map(|i| f64::from(u8::from(i >= tombes))).collect();
    fin.push((avant - issue.degats / 100.0).max(0.0));
    let mut debut = vec![1.0; n];
    debut.push(avant);
    let attaques = tours(d, etat, instant)
        .iter()
        .filter_map(|q| crate::armes::lire(&d.flottes.tourelles, &q.1))
        .map(|t| t.famille.attaque)
        .collect::<Vec<_>>();
    let combat = Combat {
        instant,
        ruche,
        niveau: crate::combat::niveau_ruche(d, etat, ruche, instant),
        flotte: 0,
        flotte_detruite: false,
        ruche_detruite: false,
        lieu: crate::combat::lieu_ruche(d, etat, ruche),
        defense: Some(Defense {
            repoussee: issue.tenue,
            nette: issue.tenue,
            degats_pct: (issue.degats - issue.usure).max(0.0),
            corrompus: Vec::new(),
            bouclier_pct: (s.bouclier - issue.bouclier).max(0.0),
            bouclier: crate::dome::au_combat(d, etat),
            tourelles: attaques.len(),
            attaques,
            biomasse_kg: 0.0,
            tutoriel: false,
            toxine: None,
        }),
        raid: None,
        interception: None,
        train: None,
        camp: None,
        horde: None,
        structure: None,
        meteo: crate::dangers::meteo(d, etat.position(d), instant),
        modeles: Vec::new(),
        tranchees: Some(Box::new(s)),
        unites: camps,
        sante: vec![debut, fin],
        salves: vec![Vec::new()],
    };
    (combat, issue)
}

/// Les munitions tirées quittent le Périmètre.
pub(crate) fn bruler(d: &Donnees, etat: &mut EtatBase, issue: &Issue) {
    let r = &d.tranchees.horde;
    let stock = crate::combat::munitions_perimetre(etat);
    for (l, kg) in MUNITIONS.iter().zip(issue.brulees) {
        let total: f64 = l.iter().filter_map(|o| stock.get(*o)).sum();
        let tire = (kg * r.munitions_x).min(total);
        for o in l.iter().filter(|_| total > 0.0) {
            let part = tire * stock.get(*o).copied().unwrap_or(0.0) / total;
            let cle = crate::etat::cle_dans(crate::types::IdBatiment::Perimetre, o);
            etat.ajouter(&cle, -part);
        }
    }
}
/// Ce que la vraie bataille laisse, et ce que l'Essaim en retient.
pub fn appliquer(d: &Donnees, etat: &mut EtatBase, issue: &Issue, s: &Scene, instant: i64) {
    let r = &d.tranchees.horde;
    user(d, etat, issue, s, instant);
    let t = &mut etat.tranchees;
    t.dur.clone_from(&issue.dur);
    let x = if issue.tenue { r.tenue_x } else { r.passee_x };
    t.moral = Some(mil((moral_de(t) * x).clamp(r.moral[0], r.moral[1])));
    t.vu = Some(Box::new(Scene {
        horde: None,
        choix: Vec::new(),
        ..s.clone()
    }));
}
/// Munitions tirées, véhicules touchés, bunkers entamés, taches au sol.
pub(crate) fn user(d: &Donnees, etat: &mut EtatBase, issue: &Issue, s: &Scene, instant: i64) {
    bruler(d, etat, issue);
    for (f, flotte) in etat.flottes.iter_mut().enumerate() {
        let l: Vec<(usize, f64)> = issue
            .amis
            .iter()
            .filter(|a| a.0 < GARDES && a.0 / 100 == f)
            .map(|a| (a.0 % 100, a.1))
            .collect();
        if l.is_empty() {
            continue;
        }
        // Sous un bouclier qui a tenu, personne n'a tiré.
        let dehors = |i: usize| {
            s.unites
                .iter()
                .any(|u| u.id == f * 100 + i && u.poste != "base")
        };
        let l: Vec<(usize, f64)> = l
            .into_iter()
            .filter(|&(i, h)| h < 1.0 || issue.bouclier <= 0.0 || dehors(i))
            .collect();
        let rangs: Vec<usize> = l.iter().map(|q| q.0).collect();
        crate::combat::depenser_munitions(d, flotte, &rangs);
        for (i, h) in l {
            let Some(v) = flotte.vaisseaux.get_mut(i) else {
                continue;
            };
            let sante = (1.0 - v.degats_pct / 100.0) * h;
            v.degats_pct = ((1.0 - sante) * 100.0).clamp(0.0, 100.0);
            if h > 0.0 && v.est_unite(d) {
                v.aguerrir(d);
            }
        }
    }
    etat.enterrer(d, instant);
    marquer(&mut etat.tranchees, issue);
}
/// Les bunkers entamés, et les taches que laissent les morts sur les tuiles.
pub(crate) fn marquer(t: &mut super::chantier::Tranchees, issue: &Issue) {
    for &(c, e) in &issue.bunkers {
        if let Some(b) = t.bunkers.get_mut(&c) {
            b.etat = mil(e);
        }
    }
    for n in t.morts.values_mut() {
        *n *= 0.5;
    }
    for &(c, n) in &issue.morts {
        *t.morts.entry(c).or_default() += n;
    }
    for n in t.morts.values_mut() {
        *n = mil(*n);
    }
    t.morts.retain(|_, n| *n >= 0.05);
}
fn moral_de(t: &super::chantier::Tranchees) -> f64 {
    t.moral.unwrap_or(1.0)
}

#[cfg(test)]
pub(crate) mod essais {
    use super::super::chantier::{ecrire, Tranchees};
    use super::super::regles::objet;
    use super::super::terrain::{main, piece_de, tournee, Piege, NB, SORTES};
    use super::*;
    use crate::donnees::donnees;
    use crate::types::IdBatiment;

    /// Une base libre, tous ses bâtiments à ce niveau, son Périmètre plein de tourelles Gen `gen` et de munitions.
    pub fn base(niveau: u32, gen: u8) -> EtatBase {
        let d = donnees();
        let mut e = EtatBase::neuve(0);
        e.tutoriel = crate::etat::TUTO_LIBRE;
        for b in e.batiments.values_mut() {
            b.niveau = niveau;
        }
        super::super::chantier::ouvrir(d, &mut e);
        let n: usize = crate::perimetre::places(d, e.niveau(IdBatiment::Perimetre))
            .iter()
            .sum();
        e.tourelles = if gen == 0 {
            Vec::new()
        } else {
            (0..n)
                .map(|i| {
                    let g = ["normale", "percante", "siege", "magique"][i % 4];
                    format!("tourelle_{g}_{gen}")
                })
                .collect()
        };
        for g in ["normale", "percante", "siege", "magique"] {
            e.ajouter(&format!("perimetre:munitions_{g}"), 600.0);
        }
        e
    }
    /// Creuse `n` tuiles au hasard, dans la suite des tranchées, et y met `p` pièges de cette génération.
    pub fn amenager(t: &mut Tranchees, graine: i64, n: usize, p: usize, gen: u8) {
        let mut s = t.terrain();
        let mut r = super::super::calcul::Alea::neuf(graine);
        let depart = s.d.iter().flatten().count();
        for e in 0..400 {
            if s.d.iter().flatten().count() >= depart + n {
                break;
            }
            let m = main(&s, graine * 100 + e, &["poste", "depot", "garde"]);
            let Some(k) = m.first() else { break };
            let mut l = Vec::new();
            for c in 0..NB {
                if !s.creusable(c) || anneau(c) > 14 {
                    continue;
                }
                for tour in 0..6 {
                    let q = tournee(piece_de(k).unwrap(), tour);
                    if s.plan(&q, c).is_some_and(|x| x.suit > 0) {
                        l.push((q, c));
                    }
                }
            }
            if l.is_empty() {
                continue;
            }
            let (q, c) = &l[(r.tire() * l.len() as f64) as usize];
            s.pose(q, *c);
        }
        let mut l: Vec<usize> = (0..NB)
            .filter(|&c| anneau(c) > 3 && s.d[c].is_some_and(|q| q.m != 0))
            .collect();
        l.sort_by_key(|&c| (anneau(c), c));
        let mut poses = 0;
        for e in 0..p * 20 {
            if poses >= p {
                break;
            }
            let k = SORTES[(r.tire() * 18.0) as usize].0;
            let q = Piege {
                k,
                n: if objet(Piege { k, n: gen }).is_empty()
                    || k == super::super::terrain::Sorte::Barricade
                {
                    1
                } else {
                    gen
                },
            };
            let c = l[(e * 7) % l.len()];
            if s.accepte(q, c, e % 2 == 1) {
                let ou = s.ou(q, c, e % 2 == 1);
                s.met(c, ou, Some(q));
                poses += 1;
            }
        }
        t.tuiles = ecrire(&s);
    }

    /// Des batailles et ce que le serveur en dit, pour vérifier que l'écran trouve pareil (outils/vrai.mjs de la maquette).
    #[test]
    #[ignore]
    fn exemples_pour_l_ecran() {
        let d = donnees();
        for (k, niveau) in [3u32, 6, 12, 25, 50, 5, 10, 20, 50, 8, 15, 30]
            .into_iter()
            .enumerate()
        {
            let mut b = base(niveau, 1 + (k % 2) as u8);
            // Des couvées jeunes et vieilles, au sol et en l'air, des défenses qui tiennent et d'autres qui cèdent.
            b.tranchees.moral = Some([1.0, 2.0, 3.0][k % 3]);
            b.calcule_le = 1_800_000_000 + k as i64 * 40_000;
            b.dome = vec!["gen_bouclier_1".into(); 2];
            b.bouclier = k % 4 != 3;
            b.bouclier_pv = 60.0;
            amenager(
                &mut b.tranchees,
                k as i64 + 3,
                10 + (k % 5) * 12,
                6 + (k % 5) * 5,
                1 + (k % 3) as u8,
            );
            b.ajouter("robx_1", 3.0);
            b.ajouter("robx_2", 1.0);
            super::super::chantier::affecter(d, &mut b, 1, None).unwrap();
            let e = ecran(d, &b).unwrap();
            let u = crate::hordes::unites(d, [9, 60, 200][k % 3], k % 4 == 1);
            let u = crate::hordes::a_sa_mesure(d, &b, &u, b.calcule_le);
            let (c, i) = jouer_horde(d, &b, 0, &u, b.calcule_le, None);
            if c.tranchees
                .as_ref()
                .and_then(|s| s.horde.as_ref())
                .is_none_or(|h| h.g.is_empty())
            {
                continue;
            }
            println!(
                "EXEMPLE {}",
                serde_json::to_string(&(e, c.tranchees, (i.tenue, i.part, i.degats, i.bouclier)))
                    .unwrap()
            );
        }
        // D2089 : des vagues de terriers, la première, celles du milieu et la dernière.
        for (ligne, vague, gen, n) in [
            (0usize, 0usize, 1u8, 0usize),
            (0, 2, 1, 14),
            (1, 3, 1, 24),
            (3, 2, 2, 40),
            (5, 9, 2, 60),
            (10, 9, 2, 80),
        ] {
            let mut b = base(5 * (ligne as u32 + 1), gen);
            b.calcule_le = 1_800_000_000 + ligne as i64 * 90_000;
            amenager(&mut b.tranchees, ligne as i64 + 5, n, n / 2, gen);
            b.tranchees.mines.clear();
            super::super::terriers::reperer(d, &mut b);
            for (i, m) in b.tranchees.mines.iter_mut().enumerate() {
                m.tenues = if i < ligne { 99 } else { 0 };
            }
            let fin = d.tranchees.terrier.vagues[ligne] - 1;
            b.tranchees.mines[ligne].tenues = vague.min(fin);
            let e = ecran(d, &b).unwrap();
            let mut s = e.scene.clone();
            s.horde = e.terrier.clone().map(|q| q.1);
            let i = jouer(&s, None);
            s.choix.clone_from(&i.choix);
            println!(
                "EXEMPLE {}",
                serde_json::to_string(&(e, s, (i.tenue, i.part, i.degats, i.bouclier))).unwrap()
            );
        }
    }

    /// `cargo test --release -p moteur --lib banc_des_tranchees -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn banc_des_tranchees() {
        let nid = crate::hordes::unites(donnees(), crate::couvees::niveau_max(donnees()), false);
        let air = crate::hordes::unites(donnees(), crate::couvees::niveau_max(donnees()), true);
        // Tourelles, tuiles creusées, pièges et leur génération.
        let cas = [
            ("sans tourelle", 0u8, 0usize, 0usize, 1u8),
            ("départ", 1, 0, 0, 1),
            ("un peu creusé", 1, 14, 8, 1),
            ("bien creusé", 2, 40, 20, 1),
            ("grand chantier", 2, 80, 45, 2),
        ];
        const N: usize = 12;
        // Pour chercher ce que la horde doit encaisser : `BANC_TAILLES=0.3,0.5,1`.
        let tailles: Vec<f64> = std::env::var("BANC_TAILLES")
            .map(|s| s.split(',').filter_map(|v| v.parse().ok()).collect())
            .unwrap_or_else(|_| vec![1.0]);
        std::thread::scope(|e| {
            for (rang, niveau) in [2u32, 5, 10, 20, 50].into_iter().enumerate() {
                let (nid, air, tailles) = (&nid, &air, &tailles);
                e.spawn(move || {
                    let mut d = donnees().clone();
                    let plein = d.tranchees.horde.cuir.clone();
                    let mut lignes = String::new();
                    for (quoi, gen, n, p, gp) in cas {
                        let bases: Vec<EtatBase> = (0..N)
                            .map(|k| {
                                let mut b = base(niveau, gen);
                                if gen > 0 {
                                    let n = [1, 2, 3, 5, 8][rang];
                                    b.dome = vec![format!("gen_bouclier_{gen}"); n];
                                    b.bouclier = true;
                                    b.bouclier_pv = crate::dome::pv_max(donnees(), &b);
                                }
                                amenager(&mut b.tranchees, k as i64 + 1, n, p, gp);
                                b
                            })
                            .collect();
                        lignes += &format!(
                            "niveau {niveau:>2} (base {:>4}, {:>2} tourelles) {quoi:<14}",
                            bases[0].niveau_base(),
                            bases[0].tourelles.len()
                        );
                        for x in tailles {
                            d.tranchees.horde.cuir =
                                plein.iter().map(|q| [q[0], q[1] * x]).collect();
                            let (mut tenues, mut perte, mut nb, mut kg) = (0, 0.0, 0, 0.0);
                            let debut = std::time::Instant::now();
                            for (k, b) in bases.iter().enumerate() {
                                let i = 5_000 + k as i64 * 7_919;
                                let u = if k % 3 == 2 { air } else { nid };
                                let h = crate::hordes::a_sa_mesure(&d, b, u, i);
                                let mut s = scene(&d, b, i);
                                s.horde = Some(horde(&d, b, 0, &h, i, None));
                                // Ses véhicules : autour de l'anneau, plus nombreux dans une grande base.
                                let voues = if gen == 0 { 0 } else { [0, 2, 4, 6, 10][rang] };
                                s.unites = (0..voues)
                                    .map(|k| Poste3 {
                                        x: None,
                                        id: k,
                                        s: ["buggy", "chasseur", "maraudeur", "predaciens"][k % 4]
                                            .into(),
                                        poste: "anneau".into(),
                                    })
                                    .collect();
                                let r = jouer(&s, None);
                                tenues += usize::from(r.tenue);
                                perte += r.degats;
                                kg += r.brulees.iter().sum::<f64>() * d.tranchees.horde.munitions_x;
                                let h = s.horde.unwrap();
                                nb += h.g.iter().flat_map(|g| &g.l).map(|q| q.1).sum::<usize>();
                            }
                            lignes += &format!(
                                " | {:>3} : {tenues:>2}/{N} −{:.1} % {:>3.0} kg {:>2.0} ms",
                                nb / N,
                                perte / N as f64,
                                kg / N as f64,
                                debut.elapsed().as_millis() as f64 / N as f64
                            );
                        }
                        lignes.push('\n');
                    }
                    print!("{lignes}");
                });
            }
        });
    }

    /// Un jeune nid envoie des foules, un vieux nid quelques colosses : à force égale, sont-ils aussi durs ?
    #[test]
    #[ignore = "banc d'équilibre : --ignored --nocapture"]
    fn banc_des_nids() {
        const N: usize = 12;
        let n = crate::couvees::niveau_min();
        let max = crate::couvees::niveau_max(donnees());
        let tailles: Vec<f64> = std::env::var("BANC_TAILLES")
            .map(|s| s.split(',').filter_map(|v| v.parse().ok()).collect())
            .unwrap_or_else(|_| vec![1.0]);
        std::thread::scope(|e| {
            for niveau in [2u32, 5, 10, 20, 50] {
                let tailles = &tailles;
                e.spawn(move || {
                    let mut d = donnees().clone();
                    let plein = d.tranchees.horde.cuir.clone();
                    if let Some(x) = std::env::var("BANC_NOMBRE")
                        .ok()
                        .and_then(|v| v.parse::<f64>().ok())
                    {
                        for q in &mut d.tranchees.horde.gru_par_force {
                            q[1] *= x;
                        }
                    }
                    let (renforts, bouclier) = (
                        std::env::var("BANC_FLOTTE").is_ok(),
                        std::env::var("BANC_BOUCLIER").is_ok(),
                    );
                    let mut lignes = String::new();
                    for (quoi, t, p) in [
                        ("départ", 0usize, 0usize),
                        ("un peu creusé", 14, 8),
                        ("bien creusé", 40, 20),
                    ] {
                        let bases: Vec<EtatBase> = (0..N)
                            .map(|k| {
                                let mut b = base(niveau, 1);
                                amenager(&mut b.tranchees, k as i64 + 1, t, p, 1);
                                if bouclier {
                                    b.dome = vec!["gen_bouclier_1".into(); 1 + niveau as usize / 8];
                                    b.bouclier = true;
                                    b.bouclier_pv = crate::dome::pv_max(donnees(), &b);
                                }
                                b
                            })
                            .collect();
                        for (nid, air) in [(n, false), (3 * n, false), (max, false), (max, true)] {
                            lignes += &format!(
                                "base {:>4} {quoi:<13} nid {nid:>4} {}",
                                bases[0].niveau_base(),
                                if air { "air" } else { "sol" }
                            );
                            for x in tailles {
                                d.tranchees.horde.cuir =
                                    plein.iter().map(|q| [q[0], q[1] * x]).collect();
                                let mut tenues = 0;
                                let mut l: std::collections::BTreeMap<String, usize> =
                                    Default::default();
                                for (k, b) in bases.iter().enumerate() {
                                    let i = 5_000 + k as i64 * 7_919;
                                    let u = crate::hordes::unites(&d, nid, air);
                                    let h = crate::hordes::a_sa_mesure(&d, b, &u, i);
                                    let mut s = scene(&d, b, i);
                                    s.horde = Some(horde(&d, b, 0, &h, i, None));
                                    if renforts {
                                        s.unites = (0..2 + niveau as usize / 5)
                                            .map(|k| Poste3 {
                                                x: None,
                                                id: k,
                                                s: ["buggy", "chasseur", "maraudeur"][k % 3].into(),
                                                poste: "anneau".into(),
                                            })
                                            .collect();
                                    }
                                    tenues += usize::from(jouer(&s, None).tenue);
                                    if k == 0 {
                                        for g in &s.horde.unwrap().g {
                                            for q in &g.l {
                                                *l.entry(q.0.clone()).or_default() += q.1;
                                            }
                                        }
                                    }
                                }
                                lignes += &format!(
                                    " | {tenues:>2}/{N} {}",
                                    l.iter()
                                        .map(|(k, v)| format!("{v}{k}"))
                                        .collect::<Vec<_>>()
                                        .join("+")
                                );
                            }
                            lignes.push('\n');
                        }
                    }
                    print!("{lignes}");
                });
            }
        });
    }
}
