//! D1124 : les pièces de la Façonneuse et les gestes qu'on leur fait (portage de `moteur.js`, maquette v27, D398).
//!
//! Une pièce est une pile d'étages, du bas vers le haut ; chaque étage a une case par place du plateau : 8 colonnes × 4
//! rangées pour le lingot (« rect »), 8 secteurs pour les moules ronds (« rond »). Une case est vide ou tient un cube :
//! sa forme (`R` carré, `C` rond, `S` étoile, `W` moulin, `P` tenon, `c` émail) et sa teinte (`u` brut, `r`, `g`, `b`…).
//! Code d'une pièce : les étages séparés par « : », chaque case en deux lettres, « -- » = vide ; le lingot écrit ses
//! rangées séparées par « / ».

use std::collections::HashSet;

/// Le plateau du lingot : colonnes, rangées.
pub const NC: usize = 8;
pub const NR: usize = 4;
/// Les secteurs d'un rond.
pub const NQ: usize = 8;
/// Une pièce n'a pas plus de 4 étages.
pub const COUCHES_MAX: usize = 4;

/// Un cube d'une pièce : sa forme et sa teinte (un tenon n'a pas de teinte : `-`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cube {
    pub t: u8,
    pub c: u8,
}

impl Cube {
    pub fn tenon() -> Self {
        Cube { t: b'P', c: b'-' }
    }
}

pub type Etage = Vec<Option<Cube>>;
pub type Forme = Vec<Etage>;

/// La géométrie d'une pièce : celle du lingot, ou ronde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Geo {
    Rect,
    Rond,
}

impl Geo {
    pub fn de(texte: &str) -> Geo {
        if texte == "rond" {
            Geo::Rond
        } else {
            Geo::Rect
        }
    }

    /// Le nombre de cases d'un étage.
    pub fn n(self) -> usize {
        match self {
            Geo::Rect => NC * NR,
            Geo::Rond => NQ,
        }
    }

    /// Les cases de la moitié est, ou nord.
    pub fn moitie(self, quoi: &str) -> Vec<usize> {
        match (self, quoi) {
            (Geo::Rect, "EST") => (0..NC * NR).filter(|&i| col(i) >= NC / 2).collect(),
            (Geo::Rect, _) => (0..NC * NR).filter(|&i| rang(i) < NR / 2).collect(),
            (Geo::Rond, "EST") => vec![0, 1, 2, 3],
            (Geo::Rond, _) => vec![6, 7, 0, 1],
        }
    }

    /// Les voisines d'une case (côte à côte), dans l'ordre de la maquette.
    pub fn voisins(self, i: usize) -> Vec<usize> {
        match self {
            Geo::Rond => vec![(i + 1) % NQ, (i + NQ - 1) % NQ],
            Geo::Rect => {
                let (c, r) = (col(i) as isize, rang(i) as isize);
                [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .map(|(dc, dr)| (c + dc, r + dr))
                    .filter(|&(c, r)| c >= 0 && c < NC as isize && r >= 0 && r < NR as isize)
                    .map(|(c, r)| idx(c as usize, r as usize))
                    .collect()
            }
        }
    }
}

pub fn col(i: usize) -> usize {
    i % NC
}
pub fn rang(i: usize) -> usize {
    i / NC
}
pub fn idx(c: usize, r: usize) -> usize {
    r * NC + c
}

pub fn vide(g: Geo) -> Etage {
    vec![None; g.n()]
}

pub fn est_metal(p: Option<Cube>) -> bool {
    p.is_some_and(|p| p.t != b'P' && p.t != b'c')
}

pub fn nb_metal(f: &Forme) -> usize {
    f.iter()
        .map(|l| l.iter().filter(|p| est_metal(**p)).count())
        .sum()
}

pub fn nb_parts(f: &Forme) -> usize {
    f.iter()
        .map(|l| l.iter().filter(|p| p.is_some()).count())
        .sum()
}

/// Liés côte à côte (un tenon ne lie rien).
fn relie(a: Option<Cube>, b: Option<Cube>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a.t != b'P' && b.t != b'P')
}

/// Lit le code d'une pièce.
pub fn lire(code: &str) -> Forme {
    code.split(':')
        .map(|e| {
            let l: Vec<u8> = e.bytes().filter(|&b| b != b'/').collect();
            (0..l.len() / 2)
                .map(|i| {
                    let (t, c) = (l[i * 2], l[i * 2 + 1]);
                    if t == b'-' {
                        None
                    } else {
                        Some(Cube {
                            t,
                            c: if t == b'P' { b'-' } else { c },
                        })
                    }
                })
                .collect()
        })
        .collect()
}

fn ecrire1(p: Option<Cube>, s: &mut String) {
    match p {
        Some(p) => {
            s.push(p.t as char);
            s.push(if p.t == b'P' { '-' } else { p.c as char });
        }
        None => s.push_str("--"),
    }
}

/// Écrit le code d'une pièce.
pub fn ecrire(f: &Forme, g: Geo) -> String {
    let mut s = String::new();
    for (z, l) in f.iter().enumerate() {
        if z > 0 {
            s.push(':');
        }
        match g {
            Geo::Rect => {
                for r in 0..NR {
                    if r > 0 {
                        s.push('/');
                    }
                    for c in 0..NC {
                        ecrire1(l.get(idx(c, r)).copied().flatten(), &mut s);
                    }
                }
            }
            Geo::Rond => {
                for p in l {
                    ecrire1(*p, &mut s);
                }
            }
        }
    }
    s
}

/// Le bilan d'un geste : l'émail brisé.
#[derive(Debug, Default, Clone, Copy)]
pub struct Bilan {
    pub brises: usize,
}

fn case(l: &Forme, z: isize, i: usize) -> Option<Cube> {
    if z < 0 {
        return None;
    }
    l.get(z as usize).and_then(|e| e.get(i)).copied().flatten()
}

/// L'émail se brise : tout l'émail qui le touche (côte à côte ou dessus-dessous) part avec lui.
fn briser(l: &mut Forme, depart: &[(isize, usize)], bilan: &mut Bilan, g: Geo) {
    let mut pile: Vec<(isize, usize)> = depart.to_vec();
    while let Some((z, i)) = pile.pop() {
        match case(l, z, i) {
            Some(p) if p.t == b'c' => {}
            _ => continue,
        }
        l[z as usize][i] = None;
        bilan.brises += 1;
        for j in g.voisins(i) {
            pile.push((z, j));
        }
        pile.push((z + 1, i));
        pile.push((z - 1, i));
    }
}

fn soutiens(l: &Forme, g: Geo) -> Vec<Vec<bool>> {
    let mut s: Vec<Vec<bool>> = l.iter().map(|e| vec![false; e.len()]).collect();
    let mut ch = true;
    while ch {
        ch = false;
        for z in 0..l.len() {
            for i in 0..l[z].len() {
                let Some(p) = l[z][i] else { continue };
                if s[z][i] {
                    continue;
                }
                let mut ok = z == 0 || (l[z - 1][i].is_some() && s[z - 1][i]);
                if !ok {
                    for j in g.voisins(i) {
                        if s[z][j] && relie(Some(p), l[z][j]) {
                            ok = true;
                        }
                    }
                }
                if !ok
                    && p.t == b'c'
                    && z + 1 < l.len()
                    && l[z + 1][i].is_some_and(|q| q.t == b'c')
                    && s[z + 1][i]
                {
                    ok = true;
                }
                if ok {
                    s[z][i] = true;
                    ch = true;
                }
            }
        }
    }
    s
}

fn groupes(l: &Forme, z: usize, garde: impl Fn(usize) -> bool, g: Geo) -> Vec<Vec<usize>> {
    let mut vu = HashSet::new();
    let mut gs = Vec::new();
    for i in 0..l[z].len() {
        if l[z][i].is_none() || vu.contains(&i) || !garde(i) {
            continue;
        }
        let mut gr = Vec::new();
        let mut pile = vec![i];
        vu.insert(i);
        while let Some(a) = pile.pop() {
            gr.push(a);
            for b in g.voisins(a) {
                if !vu.contains(&b) && l[z][b].is_some() && garde(b) && relie(l[z][a], l[z][b]) {
                    vu.insert(b);
                    pile.push(b);
                }
            }
        }
        gs.push(gr);
    }
    gs
}

/// La gravité : étage par étage depuis le bas, chaque groupe sans appui tombe jusqu'à reposer sur une case ; l'émail
/// d'un groupe qui tombe se brise. Les étages vides du haut s'en vont.
pub fn gravite(mut l: Forme, bilan: &mut Bilan, g: Geo) -> Forme {
    for _ in 0..60 {
        let s = soutiens(&l, g);
        let mut z0 = None;
        'cherche: for z in 0..l.len() {
            for i in 0..l[z].len() {
                if l[z][i].is_some() && !s[z][i] {
                    z0 = Some(z);
                    break 'cherche;
                }
            }
        }
        let Some(z0) = z0 else { break };
        let gs = groupes(&l, z0, |i| !s[z0][i], g);
        let mut brise = false;
        for gr in &gs {
            for &i in gr {
                if l[z0][i].is_some_and(|p| p.t == b'c') {
                    briser(&mut l, &[(z0 as isize, i)], bilan, g);
                    brise = true;
                }
            }
        }
        if brise {
            continue;
        }
        for gr in &gs {
            let parts: Vec<(usize, Option<Cube>)> = gr.iter().map(|&i| (i, l[z0][i])).collect();
            for &i in gr {
                l[z0][i] = None;
            }
            let mut z = z0;
            while z > 0 && gr.iter().all(|&i| l[z - 1][i].is_none()) {
                z -= 1;
            }
            for (i, p) in parts {
                l[z][i] = p;
            }
        }
    }
    while l.last().is_some_and(|e| e.iter().all(|p| p.is_none())) {
        l.pop();
    }
    l
}

/// Couper entre deux moitiés (`a` et le reste) brise tout bloc d'émail à cheval sur la coupe.
pub fn fendre(f: &Forme, bilan: &mut Bilan, a: &[usize], g: Geo) -> Forme {
    let mut l = f.clone();
    let mut vu: HashSet<(isize, usize)> = HashSet::new();
    for z in 0..l.len() {
        for i in 0..l[z].len() {
            if !l[z][i].is_some_and(|p| p.t == b'c') || vu.contains(&(z as isize, i)) {
                continue;
            }
            let mut comp = Vec::new();
            let mut pile = vec![(z as isize, i)];
            while let Some((za, b)) = pile.pop() {
                if vu.contains(&(za, b)) || !case(&l, za, b).is_some_and(|p| p.t == b'c') {
                    continue;
                }
                vu.insert((za, b));
                comp.push((za, b));
                for j in g.voisins(b) {
                    pile.push((za, j));
                }
                pile.push((za + 1, b));
                pile.push((za - 1, b));
            }
            if comp.iter().any(|(_, b)| a.contains(b)) && comp.iter().any(|(_, b)| !a.contains(b)) {
                briser(&mut l, &comp, bilan, g);
            }
        }
    }
    l
}

/// Ne garde que les cases de `garde`.
pub fn moitie(l: &Forme, garde: &[usize]) -> Forme {
    l.iter()
        .map(|e| {
            e.iter()
                .enumerate()
                .map(|(i, p)| if garde.contains(&i) { *p } else { None })
                .collect()
        })
        .collect()
}

/// Tourner de `n` huitièmes de tour (sens horaire). Un rond tourne secteur par secteur ; un rectangle ne fait qu'un
/// demi-tour (n = 4).
pub fn tourner(f: &Forme, n: i32, g: Geo) -> Forme {
    let n = n.rem_euclid(NQ as i32) as usize;
    match g {
        Geo::Rond => f
            .iter()
            .map(|l| {
                let mut r = vide(Geo::Rond);
                for (i, p) in l.iter().enumerate() {
                    r[(i + n) % NQ] = *p;
                }
                r
            })
            .collect(),
        Geo::Rect if n != 4 => f.clone(),
        Geo::Rect => f
            .iter()
            .map(|l| {
                let mut r = vide(Geo::Rect);
                for (i, p) in l.iter().enumerate() {
                    r[idx(NC - 1 - col(i), NR - 1 - rang(i))] = *p;
                }
                r
            })
            .collect(),
    }
}

fn decaler(f: &Forme, dc: isize, dr: isize) -> Forme {
    f.iter()
        .map(|l| {
            let mut r = vide(Geo::Rect);
            for (i, p) in l.iter().enumerate() {
                let (c, q) = (col(i) as isize + dc, rang(i) as isize + dr);
                if p.is_some() && c >= 0 && c < NC as isize && q >= 0 && q < NR as isize {
                    r[idx(c as usize, q as usize)] = *p;
                }
            }
            r
        })
        .collect()
}

/// La boîte d'une pièce du lingot : son coin nord-ouest et ses dimensions (a colonnes, b rangées, c étages).
#[derive(Debug, Clone, Copy)]
pub struct Boite {
    pub c0: usize,
    pub r0: usize,
    pub a: usize,
    pub b: usize,
    pub c: usize,
}

pub fn boite(f: &Forme) -> Boite {
    let (mut c0, mut c1, mut r0, mut r1) = (NC as isize, -1isize, NR as isize, -1isize);
    for l in f {
        for (i, p) in l.iter().enumerate() {
            if p.is_none() {
                continue;
            }
            c0 = c0.min(col(i) as isize);
            c1 = c1.max(col(i) as isize);
            r0 = r0.min(rang(i) as isize);
            r1 = r1.max(rang(i) as isize);
        }
    }
    if c1 < 0 {
        return Boite {
            c0: 0,
            r0: 0,
            a: 0,
            b: 0,
            c: 0,
        };
    }
    Boite {
        c0: c0 as usize,
        r0: r0 as usize,
        a: (c1 - c0 + 1) as usize,
        b: (r1 - r0 + 1) as usize,
        c: f.len(),
    }
}

fn normale(f: &Forme) -> Forme {
    let b = boite(f);
    decaler(f, -(b.c0 as isize), -(b.r0 as isize))
}

/// La forme de référence : un rectangle ramené dans son coin nord-ouest, un rond dans sa rotation la plus petite.
pub fn canon(f: &Forme, g: Geo) -> String {
    match g {
        Geo::Rect => ecrire(&normale(f), Geo::Rect),
        Geo::Rond => (0..NQ as i32)
            .map(|n| ecrire(&tourner(f, n, Geo::Rond), Geo::Rond))
            .min()
            .unwrap_or_default(),
    }
}

/// Centrer (Tourneuse Gen. 2, lingot) : la pièce glisse au milieu du plateau.
pub fn centrer(f: &Forme) -> Forme {
    let b = boite(f);
    if b.a == 0 {
        return f.clone();
    }
    decaler(
        f,
        ((NC - b.a) / 2) as isize - b.c0 as isize,
        ((NR - b.b) / 2) as isize - b.r0 as isize,
    )
}

/// La Presse (D391) : l'étage du haut s'écrase dans celui du dessous ; chaque cube va dans la case libre la plus
/// proche, dans la même colonne (`largeur`) ou la même rangée (`longueur`), en s'écartant du milieu. Un cube qui ne
/// trouve pas de place sort du plateau.
pub fn presser(f: &Forme, axe: &str) -> Forme {
    let mut l = f.clone();
    if l.len() < 2 {
        return l;
    }
    let haut = l.pop().unwrap_or_default();
    let large = axe != "longueur";
    let mil = if large {
        (NR as f64 - 1.0) / 2.0
    } else {
        (NC as f64 - 1.0) / 2.0
    };
    let pos = |i: usize| if large { rang(i) } else { col(i) } as f64;
    let autre = |i: usize| if large { col(i) } else { rang(i) };
    let id = |a: usize, p: usize| if large { idx(a, p) } else { idx(p, a) };
    let lim = if large { NR } else { NC } as isize;
    let mut ordre: Vec<(usize, Cube)> = haut
        .iter()
        .enumerate()
        .filter_map(|(i, p)| p.map(|p| (i, p)))
        .collect();
    ordre.sort_by(|a, b| {
        (pos(b.0) - mil)
            .abs()
            .partial_cmp(&(pos(a.0) - mil).abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let bas = l.last_mut().expect("deux étages");
    for (i, p) in ordre {
        let p0 = pos(i) as isize;
        let sens: isize = if pos(i) <= mil { -1 } else { 1 };
        for d in 0..lim * 2 {
            let cands: Vec<isize> = if d == 0 {
                vec![p0]
            } else {
                vec![p0 + sens * d, p0 - sens * d]
            };
            let ok = cands
                .into_iter()
                .find(|&q| q >= 0 && q < lim && bas[id(autre(i), q as usize)].is_none());
            if let Some(q) = ok {
                bas[id(autre(i), q as usize)] = Some(p);
                break;
            }
        }
    }
    l
}

/// Marier (D391) : la pièce venue en second se pose contre la première, bout à bout (à l'est, `long`) ou côte à côte
/// (au sud, `large`), étage par étage ; ce qui dépasse du plateau est perdu. Le tout est recentré.
pub fn marier(f1: &Forme, f2: &Forme, axe: &str) -> Forme {
    let a = normale(f1);
    let ba = boite(&a);
    let b2 = normale(f2);
    let n = a.len().max(b2.len());
    let large = axe == "large";
    let mut l = Vec::new();
    for z in 0..n {
        let mut e = a.get(z).cloned().unwrap_or_else(|| vide(Geo::Rect));
        if let Some(e2) = b2.get(z) {
            for (i, p) in e2.iter().enumerate() {
                if p.is_none() {
                    continue;
                }
                let c = col(i) + if large { 0 } else { ba.a };
                let r = rang(i) + if large { ba.b } else { 0 };
                if c < NC && r < NR && e[idx(c, r)].is_none() {
                    e[idx(c, r)] = *p;
                }
            }
        }
        l.push(e);
    }
    centrer(&l)
}

/// Au-delà de 4 étages, les étages du haut tombent du plateau ; l'émail s'y brise.
pub fn plafond(mut l: Forme, bilan: &mut Bilan, g: Geo) -> Forme {
    while l.len() > COUCHES_MAX {
        let haut = l.pop().unwrap_or_default();
        for (i, p) in haut.iter().enumerate() {
            let Some(p) = p else { continue };
            if p.t == b'c' {
                bilan.brises += 1;
                let z = l.len() - 1;
                if l[z][i].is_some_and(|q| q.t == b'c') {
                    briser(&mut l, &[(z as isize, i)], bilan, g);
                }
            }
        }
    }
    l
}

/// Les dimensions qu'une matrice de la Formeuse compare (D398) : le lingot, longueur × largeur × hauteur (dans un sens
/// ou dans l'autre), un rond, son nombre d'étages de métal.
pub fn dims(f: &Forme, g: Geo) -> Vec<usize> {
    let h = f.iter().filter(|l| l.iter().any(|p| est_metal(*p))).count();
    if g == Geo::Rond {
        return vec![h];
    }
    let (mut c0, mut c1, mut r0, mut r1) = (99isize, -1isize, 99isize, -1isize);
    for l in f {
        for (i, p) in l.iter().enumerate() {
            if !est_metal(*p) {
                continue;
            }
            c0 = c0.min(col(i) as isize);
            c1 = c1.max(col(i) as isize);
            r0 = r0.min(rang(i) as isize);
            r1 = r1.max(rang(i) as isize);
        }
    }
    let (a, b) = ((c1 - c0 + 1) as usize, (r1 - r0 + 1) as usize);
    vec![a.max(b), a.min(b), h]
}

/// La table des mélanges des bains (deux bains interchangeables).
pub fn melange(a: u8, b: u8) -> Option<u8> {
    const ORDRE: &[u8] = b"rgbcmywku";
    const TABLE: [&[u8]; 9] = [
        b"rymwrrrrr",
        b"ygcgwgggg",
        b"mcbbbwbbb",
        b"wgbcwwccc",
        b"rwbwmwmmm",
        b"rgwwwyyyy",
        b"rgbcmykuw",
        b"rgbcmyukk",
        b"rgbcmywku",
    ];
    let i = ORDRE.iter().position(|&x| x == a)?;
    let j = ORDRE.iter().position(|&x| x == b)?;
    Some(TABLE[i][j])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lire_et_ecrire_se_repondent() {
        let lingot = "--------/--RuRuRuRu--------/--RuRuRuRu--------/--------:--------/--RuRuRuRu--------/--RuRuRuRu--------/--------";
        // Huit cases par rangée : deux lettres chacune.
        let code = "----RuRuRuRu----/----RuRuRuRu----/----------------/----------------";
        let f = lire(code);
        assert_eq!(f.len(), 1);
        assert_eq!(nb_metal(&f), 8);
        assert_eq!(ecrire(&f, Geo::Rect), code);
        let _ = lingot;
    }

    #[test]
    fn la_presse_etale_en_largeur() {
        // Un lingot 4 × 2 × 2 au milieu : la Presse en largeur donne 4 × 4 × 1.
        let mut l = vec![vide(Geo::Rect), vide(Geo::Rect)];
        for e in l.iter_mut() {
            for c in 2..6 {
                for r in 1..3 {
                    e[idx(c, r)] = Some(Cube { t: b'R', c: b'u' });
                }
            }
        }
        let p = presser(&l, "largeur");
        assert_eq!(p.len(), 1);
        assert_eq!(nb_metal(&p), 16);
        let b = boite(&p);
        assert_eq!((b.a, b.b, b.c), (4, 4, 1));
    }

    #[test]
    fn les_melanges() {
        assert_eq!(melange(b'r', b'g'), Some(b'y'));
        assert_eq!(melange(b'g', b'r'), Some(b'y'));
        assert_eq!(melange(b'x', b'r'), None);
    }
}
