//! D1632 (Preda, 22/12/2026) : le programme des bras de l'Assembleuse, le jeu de la maquette de l'atelier (D395, D396).
//! Sur un plateau, des bras saisissent, posent, s'allongent et glissent sur leur rail, un ordre par pas ; les outils
//! travaillent seuls la pièce posée sur leur case. Sans programme, le montage d'usine : un seul bras. La page rejoue la
//! même simulation (`client/public/faconneuse/moteur.js`) : ici, c'est elle qui fait foi quand le joueur sauvegarde.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::ateliers;
use crate::donnees::{Donnees, RecetteFaconneuse};
use crate::etat::EtatBase;
use crate::types::IdBatiment;

/// `donnees/programmes.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CatalogueProgrammes {
    pub regles: ReglesProgramme,
    pub outils: OutillageAssembleuse,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesProgramme {
    pub largeur: u8,
    pub hauteur: u8,
    /// Bras au niveau 0, et un de plus à chacun de ces niveaux de l'Assembleuse.
    pub bras: u32,
    pub bras_aux_niveaux: Vec<u32>,
    pub longueur_max: u32,
    /// Un bras attend au plus tant de tours avant de commencer.
    pub depart_max: u32,
    /// Les prises de la même pièce par objet ; au-delà, une prise en porte plusieurs.
    pub prises_max: u32,
    /// Ce que la Remplisseuse verse par pas, et la dose de chaque matière en vrac.
    pub dose: u32,
    pub dose_max: u32,
    /// Les objets conformes d'affilée que le prototype doit sortir, et en combien de pas.
    pub essai: u32,
    pub pas_max: u32,
    /// Le temps d'un objet, au mieux, en part du montage d'usine.
    pub temps_min: f64,
    pub etoiles: [f64; 3],
    /// D1634 : ce qu'une, deux, trois étoiles donnent d'objets en plus (%).
    pub objets_en_plus_pct: [f64; 3],
    pub vissees: Vec<String>,
    pub percees: Vec<String>,
}

/// Les outils de l'Assembleuse, pour chaque programme.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct OutillageAssembleuse {
    pub rail: u32,
    pub tapis: u32,
    pub perceuse: u32,
    pub soudeuse: u32,
    pub visseuse: u32,
    pub remplisseuse: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum OutilProgramme {
    Rail,
    Tapis,
    Perceuse,
    Soudeuse,
    Visseuse,
    Remplisseuse,
}

/// Une pièce de l'objet : ce qu'une prise du bras porte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PieceProgramme {
    pub objet: String,
    /// Combien de prises l'objet en demande.
    pub prises: u32,
    /// Combien de pièces porte une prise, au plus.
    pub par_prise: u32,
    /// Vissée ; sinon soudée.
    pub vissee: bool,
}

/// Ce que le programme doit monter : la première pièce est la base, posée dessous. Une entrée par pièce de la liste.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModeleProgramme {
    pub pieces: Vec<PieceProgramme>,
    /// La base passe d'abord à la Perceuse.
    pub percee: bool,
    /// Ce que la Remplisseuse verse dans l'objet, tout juste.
    pub dose: u32,
    /// Les matières en vrac de cette dose.
    pub vrac: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CasePlateau {
    pub x: u8,
    pub y: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CaseProgramme {
    pub x: u8,
    pub y: u8,
    pub k: OutilProgramme,
    /// 0 : est, 1 : sud, 2 : ouest, 3 : nord.
    pub d: u8,
}

/// Un bras, et son ordre à chaque pas du tour : P saisir, L lâcher, E allonger, T raccourcir, + et - sur le rail, . rien.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct BrasProgramme {
    pub x: u8,
    pub y: u8,
    pub d: u8,
    /// Il commence après tant de tours.
    #[serde(default)]
    pub depart: u8,
    pub ordres: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Programme {
    /// Une case par pièce du modèle, dans son ordre.
    pub entrees: Vec<CasePlateau>,
    pub sortie: CasePlateau,
    pub cases: Vec<CaseProgramme>,
    pub bras: Vec<BrasProgramme>,
    /// Les pas d'un tour.
    pub longueur: u32,
}

/// Le programme d'un objet, et ce qu'il a donné à l'essai.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProgrammeSauve {
    pub programme: Programme,
    /// Les pas par objet, en régime.
    pub rythme: f64,
    /// Ce qu'il monte : si la recette change, il ne vaut plus rien.
    pub modele: ModeleProgramme,
}

fn recette<'a>(d: &'a Donnees, id: &str) -> Option<&'a RecetteFaconneuse> {
    ateliers::recettes(d, IdBatiment::Assembleuse)
        .iter()
        .find(|r| r.id == id)
}

/// Ce que les bras montent pour cette recette ; rien pour un mélange (aucune pièce à saisir, ou une seule).
pub fn modele(d: &Donnees, id: &str) -> Option<ModeleProgramme> {
    let r = recette(d, id)?;
    let regles = &d.programmes.regles;
    let mut m = ModeleProgramme {
        pieces: Vec::new(),
        percee: regles.percees.iter().any(|p| p == id),
        dose: 0,
        vrac: Vec::new(),
    };
    for e in &r.entrees {
        let objet = d.objet(&e.objet)?;
        let vrac = matches!(objet.categorie.as_str(), "ressource" | "combustible")
            && !e.objet.starts_with("lingot_");
        if vrac {
            m.dose = (m.dose + regles.dose).min(regles.dose_max);
            m.vrac.push(e.objet.clone());
            continue;
        }
        // Le plan d'une Gen II se consulte, il ne se monte pas.
        if e.objet.starts_with("plan_") {
            continue;
        }
        let q = e.quantite.ceil().max(1.0) as u32;
        let prises = q.min(regles.prises_max);
        let piece = PieceProgramme {
            objet: e.objet.clone(),
            prises,
            par_prise: q.div_ceil(prises),
            vissee: regles.vissees.contains(&e.objet),
        };
        if m.pieces.is_empty() {
            // La base : une prise dessous ; l'autre, s'il y en a une, se fixe dessus.
            m.pieces.push(PieceProgramme {
                prises: 1,
                ..piece.clone()
            });
            if prises > 1 {
                m.pieces.push(PieceProgramme {
                    prises: prises - 1,
                    ..piece
                });
            }
        } else {
            m.pieces.push(piece);
        }
    }
    (m.pieces.len() > 1 || (m.pieces.len() == 1 && m.dose > 0)).then_some(m)
}

impl ModeleProgramme {
    /// Une pièce au moins se visse (ou se soude) sur la base.
    fn fixe(&self, vissee: bool) -> bool {
        self.pieces[1..].iter().any(|p| p.vissee == vissee)
    }
}

/// Les recettes de l'Assembleuse qui se programment.
pub fn programmables(d: &Donnees) -> Vec<&str> {
    let recettes = &d.production.assembleuse.recettes;
    recettes
        .iter()
        .map(|r| r.id.as_str())
        .filter(|id| modele(d, id).is_some())
        .collect()
}

/// Combien de bras a l'Assembleuse à ce niveau.
pub fn bras(d: &Donnees, niveau: u32) -> usize {
    let r = &d.programmes.regles;
    r.bras as usize + r.bras_aux_niveaux.iter().filter(|n| niveau >= **n).count()
}

const DX: [i16; 4] = [1, 0, -1, 0];
const DY: [i16; 4] = [0, 1, 0, -1];
/// Une pince va à 1, 2 ou 3 cases.
const LONG_MAX: i16 = 2;
/// La plaque percée, parmi les pièces du modèle.
const PERCEE: u8 = u8::MAX;

#[derive(Clone, Copy, PartialEq)]
enum Lien {
    Aucun,
    Soude,
    Visse,
}

#[derive(Clone)]
struct Part {
    t: u8,
    fixe: bool,
    lien: Lien,
}

struct Objet {
    parts: Vec<Part>,
    dose: u32,
    avance: bool,
}

struct Bras<'a> {
    x: i16,
    y: i16,
    d: usize,
    e: i16,
    depart: u32,
    tenu: Option<Objet>,
    ordres: &'a [u8],
}

impl Bras<'_> {
    fn pince(&self) -> (i16, i16) {
        (
            self.x + DX[self.d] * (1 + self.e),
            self.y + DY[self.d] * (1 + self.e),
        )
    }
}

/// Le prototype : `Ok` avec les pas par objet, ou le pas où il s'arrête et pourquoi.
pub fn essayer(
    d: &Donnees,
    m: &ModeleProgramme,
    p: &Programme,
) -> Result<f64, (u32, &'static str)> {
    let r = &d.programmes.regles;
    let (w, h) = (i16::from(r.largeur), i16::from(r.hauteur));
    let rang = |x: i16, y: i16| (y * w + x) as usize;
    let dedans = |x: i16, y: i16| x >= 0 && y >= 0 && x < w && y < h;
    let mut grille: Vec<Option<(OutilProgramme, usize)>> = vec![None; (w * h) as usize];
    for c in &p.cases {
        grille[rang(c.x.into(), c.y.into())] = Some((c.k, usize::from(c.d)));
    }
    let entrees: Vec<usize> = p
        .entrees
        .iter()
        .map(|e| rang(e.x.into(), e.y.into()))
        .collect();
    let sortie = rang(p.sortie.x.into(), p.sortie.y.into());
    let visse = |t: u8| t != PERCEE && m.pieces[usize::from(t)].vissee;
    let plaque = |t: u8| t != PERCEE && m.pieces[usize::from(t)].objet == "plaque";
    // Deux entrées du modèle peuvent porter le même objet : elles se valent.
    let sorte = |t: u8| match t {
        PERCEE => "plaque percée",
        t => m.pieces[usize::from(t)].objet.as_str(),
    };
    let mut voulu: Vec<&str> = Vec::new();
    for (i, piece) in m.pieces.iter().enumerate() {
        let nom = if i == 0 && m.percee {
            "plaque percée"
        } else {
            piece.objet.as_str()
        };
        voulu.extend(std::iter::repeat_n(nom, piece.prises as usize));
    }
    let base = voulu[0];
    voulu.sort_unstable();
    let mut objets: Vec<Option<Objet>> = (0..w * h).map(|_| None).collect();
    let mut bras: Vec<Bras> = p
        .bras
        .iter()
        .map(|b| Bras {
            x: b.x.into(),
            y: b.y.into(),
            d: usize::from(b.d),
            e: 0,
            depart: u32::from(b.depart) * p.longueur,
            tenu: None,
            ordres: b.ordres.as_bytes(),
        })
        .collect();
    let (mut sortis, mut premier) = (0u32, 0u32);
    for pas in 0..r.pas_max {
        let arret = |quoi: &'static str| Err((pas, quoi));
        // 1. Les entrées se remplissent.
        for (t, &k) in entrees.iter().enumerate() {
            objets[k].get_or_insert_with(|| Objet {
                parts: vec![Part {
                    t: t as u8,
                    fixe: true,
                    lien: Lien::Aucun,
                }],
                dose: 0,
                avance: false,
            });
        }
        // 2. Les bras, l'un après l'autre.
        let mut bases: BTreeSet<usize> = bras.iter().map(|b| rang(b.x, b.y)).collect();
        for b in &mut bras {
            let ordre = match pas.checked_sub(b.depart) {
                Some(_) => b.ordres[(pas % p.longueur) as usize],
                None => b'.',
            };
            match ordre {
                b'E' if b.e >= LONG_MAX => return arret("bras déjà allongé"),
                b'E' => b.e += 1,
                b'T' if b.e <= 0 => return arret("bras déjà raccourci"),
                b'T' => b.e -= 1,
                b'+' | b'-' => {
                    let Some((OutilProgramme::Rail, axe)) = grille[rang(b.x, b.y)] else {
                        return arret("pas sur un rail");
                    };
                    let s = if ordre == b'+' { 1 } else { -1 };
                    let (nx, ny) = if axe % 2 == 0 {
                        (b.x + s, b.y)
                    } else {
                        (b.x, b.y + s)
                    };
                    let suite = dedans(nx, ny).then(|| grille[rang(nx, ny)]).flatten();
                    if !matches!(suite, Some((OutilProgramme::Rail, a)) if a % 2 == axe % 2) {
                        return arret("bout du rail");
                    }
                    if !bases.insert(rang(nx, ny)) {
                        return arret("deux bras sur le rail");
                    }
                    bases.remove(&rang(b.x, b.y));
                    (b.x, b.y) = (nx, ny);
                }
                b'P' if b.tenu.is_none() => {
                    let (x, y) = b.pince();
                    if dedans(x, y) {
                        b.tenu = prendre(&mut objets[rang(x, y)]);
                    }
                }
                b'L' if b.tenu.is_some() => {
                    let (x, y) = b.pince();
                    if !dedans(x, y) {
                        return arret("hors du plateau");
                    }
                    let k = rang(x, y);
                    if bases.contains(&k) {
                        return arret("lâché sur un bras");
                    }
                    let tenu = b.tenu.take().expect("tenu");
                    match &mut objets[k] {
                        Some(dessous) => {
                            dessous.parts.extend(tenu.parts.into_iter().map(|q| Part {
                                fixe: false,
                                lien: Lien::Aucun,
                                ..q
                            }))
                        }
                        vide => *vide = Some(tenu),
                    }
                }
                _ => {}
            }
        }
        // 3. Une pince hors du plateau, sur un bras, ou deux bras chargés au même endroit.
        let mut mains = BTreeSet::new();
        for b in &bras {
            let (x, y) = b.pince();
            if !dedans(x, y) {
                return arret("hors du plateau");
            }
            if bases.contains(&rang(x, y)) {
                return arret("bras heurté");
            }
            if b.tenu.is_some() && !mains.insert(rang(x, y)) {
                return arret("deux bras chargés");
            }
        }
        // 4. Les outils travaillent la pièce posée sur leur case.
        for (case, objet) in grille.iter().zip(&mut objets) {
            let (Some((outil, _)), Some(o)) = (case, objet) else {
                continue;
            };
            match outil {
                OutilProgramme::Perceuse if o.parts.len() == 1 && plaque(o.parts[0].t) => {
                    o.parts[0].t = PERCEE;
                }
                OutilProgramme::Soudeuse | OutilProgramme::Visseuse => {
                    let vis = *outil == OutilProgramme::Visseuse;
                    for q in o.parts.iter_mut().filter(|q| !q.fixe && visse(q.t) == vis) {
                        q.fixe = true;
                        q.lien = if vis { Lien::Visse } else { Lien::Soude };
                    }
                }
                OutilProgramme::Remplisseuse if o.dose < r.dose_max => o.dose += r.dose,
                _ => {}
            }
        }
        // 5. Les tapis avancent d'une case, de haut en bas puis de gauche à droite, tant que quelque chose peut bouger.
        for o in objets.iter_mut().flatten() {
            o.avance = false;
        }
        loop {
            let mut encore = false;
            for k in 0..objets.len() {
                let Some((OutilProgramme::Tapis, sens)) = grille[k] else {
                    continue;
                };
                if objets[k].as_ref().is_none_or(|o| o.avance) {
                    continue;
                }
                let (x, y) = (k as i16 % w + DX[sens], k as i16 / w + DY[sens]);
                if !dedans(x, y) {
                    continue;
                }
                let vers = rang(x, y);
                if objets[vers].is_some() || bases.contains(&vers) || entrees.contains(&vers) {
                    continue;
                }
                let mut o = objets[k].take().expect("posé");
                o.avance = true;
                objets[vers] = Some(o);
                encore = true;
            }
            if !encore {
                break;
            }
        }
        // 6. La sortie contrôle.
        if let Some(o) = objets[sortie].take() {
            let mut recu: Vec<&str> = o.parts.iter().map(|q| sorte(q.t)).collect();
            let dessous = recu[0];
            recu.sort_unstable();
            let liens = o.parts[1..].iter().all(|q| {
                let lien = if visse(q.t) { Lien::Visse } else { Lien::Soude };
                q.fixe && q.lien == lien
            });
            if recu != voulu || dessous != base || !liens || o.dose != m.dose {
                return arret("pièce refusée");
            }
            sortis += 1;
            if sortis == 1 {
                premier = pas;
            }
            if sortis >= r.essai {
                return Ok(f64::from(pas - premier) / f64::from(sortis - 1));
            }
        }
    }
    Err((r.pas_max, "rien ne sort"))
}

/// Une pince prend la dernière pièce pas encore fixée, sinon tout ce qui est posé là.
fn prendre(case: &mut Option<Objet>) -> Option<Objet> {
    let o = case.as_mut()?;
    match (1..o.parts.len()).rev().find(|&i| !o.parts[i].fixe) {
        Some(i) => {
            let q = o.parts.remove(i);
            Some(Objet {
                parts: vec![Part {
                    t: q.t,
                    fixe: true,
                    lien: Lien::Aucun,
                }],
                dose: 0,
                avance: false,
            })
        }
        None => case.take(),
    }
}

/// Vrai si ce programme tient dans l'Assembleuse : le plateau, son outillage, ses bras.
pub(crate) fn permis(d: &Donnees, m: &ModeleProgramme, p: &Programme, nb_bras: usize) -> bool {
    let r = &d.programmes.regles;
    let o = &d.programmes.outils;
    let dedans = |x: u8, y: u8| x < r.largeur && y < r.hauteur;
    let mut prises: BTreeSet<(u8, u8)> = BTreeSet::new();
    let ports = p.entrees.iter().chain([&p.sortie]);
    if p.entrees.len() != m.pieces.len()
        || !ports
            .into_iter()
            .all(|c| dedans(c.x, c.y) && prises.insert((c.x, c.y)))
    {
        return false;
    }
    let mut cases = BTreeSet::new();
    let compte = |k: OutilProgramme| p.cases.iter().filter(|c| c.k == k).count();
    let outillage = [
        (OutilProgramme::Rail, o.rail),
        (OutilProgramme::Tapis, o.tapis),
        (OutilProgramme::Perceuse, o.perceuse),
        (OutilProgramme::Soudeuse, o.soudeuse),
        (OutilProgramme::Visseuse, o.visseuse),
        (OutilProgramme::Remplisseuse, o.remplisseuse),
    ];
    let mut socles = BTreeSet::new();
    p.cases.iter().all(|c| {
        dedans(c.x, c.y)
            && c.d < 4
            && cases.insert((c.x, c.y))
            && (c.x, c.y) != (p.sortie.x, p.sortie.y)
    }) && outillage.iter().all(|(k, n)| compte(*k) <= *n as usize)
        && (1..=r.longueur_max).contains(&p.longueur)
        && !p.bras.is_empty()
        && p.bras.len() <= nb_bras
        && p.bras.iter().all(|b| {
            let case = p.cases.iter().find(|c| (c.x, c.y) == (b.x, b.y));
            dedans(b.x, b.y)
                && b.d < 4
                && u32::from(b.depart) <= r.depart_max
                && !prises.contains(&(b.x, b.y))
                && socles.insert((b.x, b.y))
                && case.is_none_or(|c| c.k == OutilProgramme::Rail)
                && b.ordres.len() == p.longueur as usize
                && b.ordres.bytes().all(|o| b".PLET+-".contains(&o))
        })
}

/// Écrit la piste d'un bras sur son rail : il va d'une colonne à l'autre, à la bonne longueur.
struct Piste {
    ordres: String,
    x: i16,
    e: i16,
}

impl Piste {
    fn va(&mut self, x: i16, e: i16) {
        let pas = |s: &mut String, c: char, n: i16| (0..n).for_each(|_| s.push(c));
        pas(&mut self.ordres, 'E', e - self.e);
        pas(&mut self.ordres, 'T', self.e - e);
        pas(&mut self.ordres, '+', x - self.x);
        pas(&mut self.ordres, '-', self.x - x);
        (self.x, self.e) = (x, e);
    }

    /// Prendre ici, poser là.
    fn porte(&mut self, de: (i16, i16), vers: (i16, i16)) {
        self.va(de.0, de.1);
        self.ordres.push('P');
        self.va(vers.0, vers.1);
        self.ordres.push('L');
    }
}

fn case(x: u8, y: u8, k: OutilProgramme, d: u8) -> CaseProgramme {
    CaseProgramme { x, y, k, d }
}

/// Le montage d'usine : un seul bras fait tout, l'un après l'autre (le montage d'exemple de la maquette).
pub fn usine(d: &Donnees, m: &ModeleProgramme) -> Programme {
    use OutilProgramme::*;
    const COLONNES: [u8; 5] = [3, 5, 7, 8, 9];
    let mut cases: Vec<CaseProgramme> = (1..=10).map(|x| case(x, 1, Rail, 0)).collect();
    cases.extend([case(0, 2, Tapis, 0), case(1, 2, Tapis, 0)]);
    if m.percee {
        cases.push(case(2, 2, Perceuse, 0));
    }
    // Seulement les outils qui servent.
    let (soude, visse) = (m.fixe(false), m.fixe(true));
    if soude {
        cases.push(case(4, 3, Soudeuse, 0));
    }
    if visse {
        cases.push(case(6, 3, Visseuse, 0));
    }
    cases.extend((8..=10).map(|x| case(x, 3, Tapis, 0)));
    if m.dose > 0 {
        cases.push(case(7, 3, Remplisseuse, 0));
    }
    let mut entrees = vec![CasePlateau { x: 0, y: 2 }];
    for (_, x) in m.pieces[1..].iter().zip(COLONNES) {
        entrees.push(CasePlateau { x, y: 7 });
        cases.extend([7, 6, 5].map(|y| case(x, y, Tapis, 3)));
    }
    let mut a = Piste {
        ordres: "...".into(),
        x: 2,
        e: 0,
    };
    let fixer = |a: &mut Piste, vissee: bool, ou: i16| {
        for (piece, x) in m.pieces[1..].iter().zip(COLONNES) {
            for _ in 0..piece.prises {
                if piece.vissee == vissee {
                    a.porte((x.into(), 2), (ou, 1));
                }
            }
        }
    };
    let mut de = (2, 0);
    for (sert, vissee, ou) in [(soude, false, 4), (visse, true, 6)] {
        if sert {
            a.porte(de, (ou, 1));
            fixer(&mut a, vissee, ou);
            de = (ou, 1);
        }
    }
    if m.dose > 0 {
        a.porte(de, (7, 1));
        // Chaque pas de plus sous la Remplisseuse verse une dose.
        let attente = (m.dose / d.programmes.regles.dose).saturating_sub(1);
        (0..attente).for_each(|_| a.ordres.push('.'));
        de = (7, 1);
    }
    a.porte(de, (8, 1));
    a.va(2, 0);
    Programme {
        entrees,
        sortie: CasePlateau { x: 11, y: 3 },
        cases,
        longueur: a.ordres.len() as u32,
        bras: vec![BrasProgramme {
            x: 2,
            y: 1,
            d: 1,
            depart: 0,
            ordres: a.ordres,
        }],
    }
}

/// Un montage à deux bras, prêt à prendre : le premier soude, le second finit ; il part un tour plus tard. Le partage du
/// travail est celui qui fait le tour le plus court. Un bon programme fait mieux.
pub fn a_deux_bras(d: &Donnees, m: &ModeleProgramme) -> Programme {
    // D'abord ce qui se soude, puis ce qui se visse : une prise par ligne.
    let mut suite: Vec<usize> = Vec::new();
    for vissee in [false, true] {
        for (i, piece) in m.pieces.iter().enumerate().skip(1) {
            if piece.vissee == vissee {
                suite.extend(std::iter::repeat_n(i, piece.prises as usize));
            }
        }
    }
    let soudees = suite.iter().filter(|&&i| !m.pieces[i].vissee).count();
    (0..=soudees)
        // Une même pièce n'a qu'une entrée : elle ne se partage pas entre les deux bras.
        .filter(|&c| c == 0 || c == suite.len() || suite[c - 1] != suite[c])
        .filter_map(|c| partage(d, m, &suite, c))
        .min_by_key(|p| p.longueur)
        .unwrap_or_else(|| usine(d, m))
}

fn partage(d: &Donnees, m: &ModeleProgramme, suite: &[usize], coupe: usize) -> Option<Programme> {
    use OutilProgramme::*;
    const GAUCHE: [u8; 5] = [3, 5, 2, 1, 4];
    const DROITE: [u8; 4] = [6, 7, 8, 9];
    let (premier, second) = suite.split_at(coupe);
    let mut entrees = vec![CasePlateau { x: 0, y: 2 }; m.pieces.len()];
    let mut cases: Vec<CaseProgramme> = (1..=10).map(|x| case(x, 1, Rail, 0)).collect();
    cases.extend([case(0, 2, Tapis, 0), case(1, 2, Tapis, 0)]);
    if m.percee {
        cases.push(case(2, 2, Perceuse, 0));
    }
    // Le premier bras soude en (4, 3), pose en (5, 3) ; le tapis passe l'objet au second, en (6, 3).
    cases.extend([
        case(5, 3, Tapis, 0),
        case(6, 3, Soudeuse, 0),
        case(10, 3, Tapis, 0),
    ]);
    if !premier.is_empty() {
        cases.push(case(4, 3, Soudeuse, 0));
    }
    if m.fixe(true) {
        cases.push(case(7, 3, Visseuse, 0));
    }
    cases.push(match m.dose {
        0 => case(8, 3, Tapis, 0),
        _ => case(8, 3, Remplisseuse, 0),
    });
    cases.push(case(9, 3, Tapis, 0));
    let mut colonnes = vec![0i16; m.pieces.len()];
    let mut ranger = |liste: &[usize], places: &[u8]| {
        let mut vues: Vec<usize> = Vec::new();
        for &i in liste {
            if vues.contains(&i) {
                continue;
            }
            let x = *places.get(vues.len())?;
            vues.push(i);
            colonnes[i] = x.into();
            entrees[i] = CasePlateau { x, y: 7 };
            cases.extend([7, 6, 5].map(|y| case(x, y, Tapis, 3)));
        }
        Some(())
    };
    ranger(premier, &GAUCHE)?;
    ranger(second, &DROITE)?;
    let piste = |x| Piste {
        ordres: String::new(),
        x,
        e: 0,
    };
    let mut a = piste(2);
    a.ordres.push_str("...");
    if premier.is_empty() {
        a.porte((2, 0), (5, 1));
    } else {
        a.porte((2, 0), (4, 1));
        for &i in premier {
            a.porte((colonnes[i], 2), (4, 1));
        }
        a.porte((4, 1), (5, 1));
    }
    a.va(2, 0);
    let mut b = piste(6);
    let mut ou = 6;
    b.e = 1;
    for &i in second {
        if m.pieces[i].vissee && ou == 6 {
            b.porte((6, 1), (7, 1));
            ou = 7;
        }
        b.porte((colonnes[i], 2), (ou, 1));
    }
    if m.dose > 0 {
        b.porte((ou, 1), (8, 1));
        let attente = (m.dose / d.programmes.regles.dose).saturating_sub(1);
        (0..attente).for_each(|_| b.ordres.push('.'));
        ou = 8;
    }
    b.porte((ou, 1), (if ou == 8 { 9 } else { 8 }, 1));
    b.va(6, 1);
    // Il part à la longueur 0 : allonger d'abord.
    b.ordres.insert(0, 'E');
    b.ordres.push('T');
    let longueur = a.ordres.len().max(b.ordres.len());
    let pose = |x: u8, depart: u8, ordres: &str| BrasProgramme {
        x,
        y: 1,
        d: 1,
        depart,
        ordres: format!("{ordres:.<longueur$}"),
    };
    let p = Programme {
        entrees,
        sortie: CasePlateau { x: 11, y: 3 },
        cases,
        longueur: longueur as u32,
        bras: vec![pose(2, 0, &a.ordres), pose(6, 1, &b.ordres)],
    };
    essayer(d, m, &p).is_ok().then_some(p)
}

/// Les pas par objet du montage d'usine : son tour en fait un.
fn rythme_usine(d: &Donnees, m: &ModeleProgramme) -> f64 {
    f64::from(usine(d, m).longueur)
}

/// Le temps d'un objet à ce rythme, en part du montage d'usine. Jamais pire que l'usine.
fn part_de(d: &Donnees, m: &ModeleProgramme, rythme: f64) -> f64 {
    (rythme / rythme_usine(d, m)).clamp(d.programmes.regles.temps_min, 1.0)
}

/// Le temps de cette recette avec le programme de la base, en part du montage d'usine.
pub fn part(d: &Donnees, etat: &EtatBase, recette: &str) -> f64 {
    match (etat.programmes.get(recette), modele(d, recette)) {
        (Some(s), Some(m)) if s.modele == m => part_de(d, &m, s.rythme),
        _ => 1.0,
    }
}

/// De 0 à 3 étoiles pour ce temps.
pub fn etoiles(d: &Donnees, part: f64) -> u32 {
    let paliers = &d.programmes.regles.etoiles;
    paliers.iter().filter(|p| part <= **p + 1e-9).count() as u32
}

/// D1634 : les objets en plus que donne le programme de la base, en part de ceux de la commande.
pub fn en_plus(d: &Donnees, etat: &EtatBase, recette: &str) -> f64 {
    match etoiles(d, part(d, etat, recette)) {
        0 => 0.0,
        n => d.programmes.regles.objets_en_plus_pct[n as usize - 1] / 100.0,
    }
}

/// Sauvegarder le programme d'une recette : le moteur rejoue son prototype.
pub fn sauvegarder(
    d: &Donnees,
    etat: &mut EtatBase,
    recette: &str,
    programme: &Programme,
) -> Result<(), Refus> {
    let ici = IdBatiment::Assembleuse;
    let modele = modele(d, recette).ok_or(Refus::RecetteInconnue)?;
    if !etat.installe(ici) || !permis(d, &modele, programme, bras(d, etat.niveau(ici))) {
        return Err(Refus::DemandeInvalide);
    }
    let rythme = essayer(d, &modele, programme).map_err(|_| Refus::MontageIncomplet)?;
    etat.programmes.insert(
        recette.to_string(),
        ProgrammeSauve {
            programme: programme.clone(),
            rythme,
            modele,
        },
    );
    Ok(())
}

/// Ce que l'écran ouvre : ce qu'il faut monter, le montage d'usine, celui à deux bras, et le programme de la base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AtelierBras {
    pub modele: ModeleProgramme,
    pub usine: Programme,
    pub deux_bras: Programme,
    /// Les pas par objet de l'un et de l'autre.
    pub rythme_usine: f64,
    pub rythme_deux_bras: f64,
    pub bras: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sauve: Option<ProgrammeSauve>,
}

pub fn ouvrir(d: &Donnees, etat: &EtatBase, recette: &str) -> Option<AtelierBras> {
    let modele = modele(d, recette)?;
    let usine = usine(d, &modele);
    let deux_bras = a_deux_bras(d, &modele);
    Some(AtelierBras {
        rythme_usine: f64::from(usine.longueur),
        rythme_deux_bras: essayer(d, &modele, &deux_bras).ok()?,
        usine,
        deux_bras,
        bras: bras(d, etat.niveau(IdBatiment::Assembleuse)) as u32,
        sauve: etat
            .programmes
            .get(recette)
            .filter(|s| s.modele == modele)
            .cloned(),
        modele,
    })
}

/// Les programmes de la base : recette → [temps en part du montage d'usine, étoiles].
pub fn resume(d: &Donnees, etat: &EtatBase) -> std::collections::BTreeMap<String, (f64, u32)> {
    etat.programmes
        .keys()
        .map(|id| (id, part(d, etat, id)))
        .filter(|(_, p)| *p < 1.0)
        .map(|(id, p)| (id.clone(), (p, etoiles(d, p))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::ateliers::tests::worker;
    use crate::donnees::donnees;

    fn toutes(d: &Donnees) -> Vec<(String, ModeleProgramme)> {
        ateliers::recettes(d, IdBatiment::Assembleuse)
            .iter()
            .filter_map(|r| Some((r.id.clone(), modele(d, &r.id)?)))
            .collect()
    }

    /// Le montage d'usine marche pour chaque recette, à un objet par tour ; celui à deux bras aussi, et il va plus vite.
    #[test]
    fn chaque_recette_a_son_montage() {
        let d = donnees();
        let toutes = toutes(d);
        let sans: Vec<&str> = ateliers::recettes(d, IdBatiment::Assembleuse)
            .iter()
            .map(|r| r.id.as_str())
            .filter(|id| !toutes.iter().any(|(t, _)| t == id))
            .collect();
        // Le composite se mélange : rien à saisir.
        assert_eq!(sans, ["composite"]);
        for (id, m) in &toutes {
            let u = usine(d, m);
            assert!(permis(d, m, &u, 1), "{id} : {u:?}");
            assert_eq!(essayer(d, m, &u), Ok(f64::from(u.longueur)), "{id}");
            let deux = a_deux_bras(d, m);
            assert!(permis(d, m, &deux, 2), "{id} : {deux:?}");
            assert_eq!(deux.bras.len(), 2, "{id} : aucun partage ne marche");
            let part = essayer(d, m, &deux).unwrap() / f64::from(u.longueur);
            println!("{id} : {} pas à l'usine, {part:.2} à deux bras", u.longueur);
            assert!((0.35..0.9).contains(&part), "{id} : {part}");
        }
    }

    #[test]
    fn un_programme_se_sauvegarde_et_raccourcit_la_recette() {
        let d = donnees();
        let mut etat = worker(&[]);
        let circuit = modele(d, "circuit").unwrap();
        assert_eq!(part(d, &etat, "circuit"), 1.0);
        let a = |programme: Programme| Action::SauvegarderProgramme {
            recette: "circuit".into(),
            programme,
        };
        let bon = a_deux_bras(d, &circuit);
        jouer(&mut etat, &a(bon.clone()), 0).unwrap();
        let p = part(d, &etat, "circuit");
        assert!(p < 0.9, "{p}");
        assert_eq!(resume(d, &etat)["circuit"].0, p);
        // D1634 : ses étoiles donnent des objets en plus, sans une pièce de plus.
        let bonus = en_plus(d, &etat, "circuit");
        assert!(bonus > 0.0);
        let mut atelier = etat.clone();
        for (objet, q) in [("plaque", 2.0), ("cable_b", 10.0), ("vis", 20.0)] {
            atelier.ajouter(objet, q);
        }
        let lancer = Action::LancerAtelier {
            batiment: IdBatiment::Assembleuse,
            recette: "circuit".into(),
            quantite: 4,
            ensuite: false,
        };
        jouer(&mut atelier, &lancer, 0).unwrap();
        crate::temps::avancer(&mut atelier, 12 * 3600);
        let fait = atelier.stock("assembleuse:circuit");
        assert!((fait - 4.0 * (1.0 + bonus)).abs() < 1e-6, "{fait}");
        // Un prototype qui ne sort rien, un bras de trop, un ordre inconnu : refusés, et l'ancien reste.
        let mut vide = bon.clone();
        vide.bras[0].ordres = ".".repeat(vide.longueur as usize);
        assert_eq!(jouer(&mut etat, &a(vide), 0), Err(Refus::MontageIncomplet));
        let mut trop = bon.clone();
        trop.bras = (0..5)
            .map(|x| BrasProgramme {
                x: x + 1,
                ..bon.bras[0].clone()
            })
            .collect();
        assert_eq!(jouer(&mut etat, &a(trop), 0), Err(Refus::DemandeInvalide));
        let mut inconnu = bon.clone();
        inconnu.bras[0].ordres.replace_range(0..1, "?");
        assert_eq!(
            jouer(&mut etat, &a(inconnu), 0),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(etat.programmes["circuit"].programme, bon);
        // La recette change : le vieux programme ne vaut plus rien, sans rien casser.
        etat.programmes.get_mut("circuit").unwrap().modele.dose = 5;
        assert_eq!(part(d, &etat, "circuit"), 1.0);
    }

    /// Ce que la page doit retrouver : les montages d'usine et à deux bras d'une recette sur cinq, et leur rythme. Le fichier
    /// sert à l'essai de la page (`outils/essai-programmes.mjs`) ; `MAJ_PROGRAMMES=1` le réécrit.
    #[test]
    fn la_page_et_le_moteur_disent_pareil() {
        let d = donnees();
        let cas: Vec<serde_json::Value> = toutes(d)
            .into_iter()
            .step_by(5)
            .flat_map(|(id, m)| {
                [usine(d, &m), a_deux_bras(d, &m)].map(|p| {
                    serde_json::json!({ "recette": id, "modele": m, "rythme": essayer(d, &m, &p).unwrap(), "programme": p })
                })
            })
            .collect();
        let texte = serde_json::to_string(&cas).unwrap();
        let chemin = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../outils/programmes-essai.json"
        );
        if std::env::var("MAJ_PROGRAMMES").is_ok() {
            std::fs::write(chemin, &texte).unwrap();
        }
        let garde = std::fs::read_to_string(chemin).unwrap_or_default();
        assert!(garde == texte, "relancer avec MAJ_PROGRAMMES=1");
    }
}
