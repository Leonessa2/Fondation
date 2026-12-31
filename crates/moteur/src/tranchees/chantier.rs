//! D2061 : le chantier des tranchées. De vrais Robx, pris à l'Entrepôt, creusent les tuiles prévues, montent les pièges et
//! tiennent les bunkers, à l'heure du jeu ; les pièges et les plaques viennent de l'Entrepôt et y reviennent.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::regles::{objet, piege, ReglesTranchees};
use super::terrain::{
    self as sol, piece_de, tournee, Lieu, Ouvrage, Piege, Terrain, Tournee, Tuile, COURBES,
    DROITES, NB,
};
use super::troupes::Poste;
use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};

fn faux(b: &bool) -> bool {
    !*b
}
fn arrondi(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

/// Une pièce prévue : laquelle, combien de sixièmes de tour, et sa tuile d'ancrage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Prevue {
    pub piece: String,
    pub r: u8,
    pub c: usize,
}
/// Un piège que l'on monte. Il est déjà sur le terrain, mais ne sert pas ; `de` : celui d'avant, encore en service.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Montage {
    pub c: usize,
    /// Sa place dans la tuile : f, p, g, h.
    pub l: String,
    pub k: String,
    /// De 0 à 1.
    pub f: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub de: Option<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum TravailBunker {
    Mieux,
    Repare,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BunkerPose {
    /// 1 ouvert, 2 couvert, 3 enterré.
    pub n: u8,
    pub etat: f64,
    /// Ce que l'on y fait, l'avancement (0 à 1) et les plaques prises.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fait: Option<TravailBunker>,
    #[serde(default)]
    pub part: f64,
    #[serde(default)]
    pub du: f64,
}

/// Les tranchées d'une colonie.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(default)]
pub struct Tranchees {
    /// La défense s'ouvre à la fin de la prise en main.
    #[serde(skip_serializing_if = "faux")]
    #[ts(optional, as = "Option<bool>")]
    pub ouvertes: bool,
    /// Les tuiles creusées : « case côtés ouvrage fond paroi autre haut ». Vide : les six tranchées de départ.
    pub tuiles: Vec<String>,
    pub prevu: Vec<Prevue>,
    /// Ce qui est déjà creusé de la première pièce, en tuiles.
    pub fait: f64,
    /// Les Robx au chantier (leur génération).
    pub robx: Vec<u8>,
    pub monte: Vec<Montage>,
    pub bunkers: BTreeMap<usize, BunkerPose>,
    /// Les pièces en main, et combien de fois chacune.
    pub main: Vec<(String, u32)>,
    pub tir: u32,
    pub relances: u32,
    #[ts(type = "number")]
    pub graine: i64,
    /// Où le joueur a mis ses tourelles (leur rang au Périmètre : « b0 », « d123 ») ; les autres se placent seules.
    pub places: BTreeMap<usize, String>,
    /// Ce contre quoi l'Essaim s'est endurci.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dur: Option<String>,
    /// Ce qui est tombé sur chaque tuile.
    pub morts: BTreeMap<usize, f64>,
    /// Ce que l'Essaim a vu la dernière fois.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub vu: Option<Box<super::assaut::Scene>>,
    /// La taille des hordes, autour de 1, selon les derniers combats.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub moral: Option<f64>,
}

pub fn ecrire(t: &Terrain) -> Vec<String> {
    let vide = |s: String| if s.is_empty() { "-".into() } else { s };
    let mut l = Vec::new();
    for (c, q) in t.d.iter().enumerate() {
        let Some(q) = q else { continue };
        let p: Vec<String> = q
            .pieges
            .iter()
            .map(|p| p.map_or("-".into(), Piege::cle))
            .collect();
        l.push(format!(
            "{c} {} {} {}",
            q.m,
            vide(q.o.nom().into()),
            p.join(" ")
        ));
    }
    l
}
pub fn lire(l: &[String]) -> Terrain {
    if l.is_empty() {
        return Terrain::neuf();
    }
    let mut t = Terrain::vide();
    for s in l {
        let q: Vec<&str> = s
            .split(' ')
            .map(|m| if m == "-" { "" } else { m })
            .collect();
        let (Some(Ok(c)), Some(Ok(m)), Some(Some(o))) = (
            q.first().map(|v| v.parse::<usize>()),
            q.get(1).map(|v| v.parse::<u8>()),
            q.get(2).map(|v| Ouvrage::lu(v)),
        ) else {
            continue;
        };
        if c >= NB || m >= 64 {
            continue;
        }
        let mut n = Tuile::neuve(m, o);
        for (p, s) in n.pieges.iter_mut().zip(q.iter().skip(3)) {
            *p = Piege::lu(s);
        }
        t.d[c] = Some(n);
    }
    t
}

impl Prevue {
    fn tournee(&self) -> Option<Tournee> {
        Some(tournee(piece_de(&self.piece)?, self.r % 6))
    }
    fn n(&self) -> usize {
        piece_de(&self.piece).map_or(1, |p| p.tuiles.len())
    }
    fn bunker(&self) -> bool {
        self.piece == "bunker"
    }
}

impl Tranchees {
    pub fn terrain(&self) -> Terrain {
        let mut t = lire(&self.tuiles);
        for (&c, &n) in &self.morts {
            if c < NB {
                t.m[c] = n as f32;
            }
        }
        t
    }
    /// Le terrain tel qu'il se bat : un piège qu'on monte n'y est pas, ou bien c'est celui d'avant.
    pub fn pret(&self) -> Terrain {
        let mut t = self.terrain();
        for m in &self.monte {
            if let Some(l) = Lieu::lu(&m.l) {
                t.met(m.c, l, m.de.as_deref().and_then(Piege::lu));
            }
        }
        t
    }
    /// Le terrain tel qu'il sera, une fois tout creusé.
    pub fn projet(&self) -> Terrain {
        let mut t = self.terrain();
        for p in &self.prevu {
            if let Some(l) = p.tournee() {
                t.pose(&l, p.c);
            }
        }
        t
    }
    pub(super) fn a_creuser(&self) -> usize {
        self.prevu.iter().map(Prevue::n).sum()
    }
    /// Ce qu'un Robx d'ici fait en moyenne, un Gen I valant 1.
    pub(super) fn allure(&self, d: &Donnees) -> f64 {
        let f = &d.production.foreuse;
        let un = f.robx(1).map_or(1.0, |r| r.kg_h);
        let s: f64 = self
            .robx
            .iter()
            .filter_map(|&g| f.robx(g))
            .map(|r| r.kg_h / un)
            .sum();
        s / self.robx.len().max(1) as f64
    }
}

/// Qui fait quoi : les Robx de chaque bunker, de chaque piège, et ceux qui creusent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Partage {
    pub bunkers: Vec<(usize, usize)>,
    pub monteurs: Vec<usize>,
    pub creuseurs: usize,
}
pub fn partage(r: &ReglesTranchees, t: &Tranchees) -> Partage {
    let mut n = t.robx.len();
    let mut prend = |max: usize| {
        let k = n.min(max);
        n -= k;
        k
    };
    let bunkers = t
        .bunkers
        .iter()
        .filter(|(_, b)| b.fait.is_some())
        .map(|(&c, _)| (c, prend(r.bunker.bras)))
        .collect();
    let monteurs = t.monte.iter().map(|_| prend(r.monteurs)).collect();
    let reste = (t.a_creuser() as f64 - t.fait).max(0.0);
    let creuseurs = prend(r.equipe * reste.ceil() as usize);
    Partage {
        bunkers,
        monteurs,
        creuseurs,
    }
}

/// La défense s'ouvre à la fin de la prise en main, avec les pièges de l'ancienne garnison.
pub fn ouvrir(d: &Donnees, etat: &mut EtatBase) {
    if etat.tranchees.ouvertes || etat.tutoriel < TUTO_LIBRE {
        return;
    }
    etat.tranchees.ouvertes = true;
    etat.tranchees.graine = etat.calcule_le.rem_euclid(1_000_003);
    for (o, n) in &d.tranchees.depart {
        etat.ajouter(o, f64::from(*n));
    }
    tirer(d, &mut etat.tranchees, None);
}

/// Le chantier avance de tant d'heures.
pub fn avancer(d: &Donnees, etat: &mut EtatBase, heures: f64) {
    ouvrir(d, etat);
    if !etat.tranchees.ouvertes || heures <= 0.0 {
        return;
    }
    let r = &d.tranchees;
    for b in etat.tranchees.bunkers.values_mut() {
        b.etat = arrondi((b.etat - r.bunker.use_jour * heures / 24.0).max(0.0));
    }
    let v = etat.tranchees.allure(d);
    if v <= 0.0 {
        return;
    }
    let mut reste = heures;
    for _ in 0..500 {
        let t = &mut etat.tranchees;
        let p = partage(r, t);
        // Ce que chaque travail gagne par heure, et l'heure du premier fini.
        let mut pas = reste;
        let vb: Vec<(usize, f64)> = p
            .bunkers
            .iter()
            .map(|&(c, k)| {
                let h = match t.bunkers[&c].fait {
                    Some(TravailBunker::Repare) => r.bunker.repare_h,
                    _ => r.bunker.mieux_h,
                };
                (c, k as f64 * v / h.max(1e-6))
            })
            .collect();
        for &(c, x) in vb.iter().filter(|q| q.1 > 0.0) {
            pas = pas.min((1.0 - t.bunkers[&c].part).max(0.0) / x);
        }
        let duree = |m: &Montage| {
            let n = Piege::lu(&m.k).map_or(1, |p| p.n as usize);
            r.pose_h.get(n - 1).copied().unwrap_or(4.0).max(1e-6)
        };
        let vm: Vec<f64> = t
            .monte
            .iter()
            .zip(&p.monteurs)
            .map(|(m, &k)| k as f64 * v / duree(m))
            .collect();
        for (m, &x) in t.monte.iter().zip(&vm).filter(|q| *q.1 > 0.0) {
            pas = pas.min((1.0 - m.f).max(0.0) / x);
        }
        let vc = p.creuseurs as f64 * v / r.tuile_h.max(1e-6);
        if let Some(q) = t.prevu.first().filter(|_| vc > 0.0) {
            pas = pas.min((q.n() as f64 - t.fait).max(0.0) / vc);
        }
        let travaille = vc > 0.0 || vm.iter().any(|x| *x > 0.0) || vb.iter().any(|q| q.1 > 0.0);
        if !travaille {
            break;
        }
        for (c, x) in vb {
            if let Some(b) = t.bunkers.get_mut(&c) {
                b.part = arrondi(b.part + x * pas);
            }
        }
        for (m, x) in t.monte.iter_mut().zip(vm) {
            m.f = arrondi(m.f + x * pas);
        }
        if vc > 0.0 {
            t.fait = arrondi(t.fait + vc * pas);
        }
        reste -= pas;
        finir(r, etat);
        if reste <= 1e-9 {
            break;
        }
    }
}

/// Ce qui vient d'être fini entre en service.
fn finir(r: &ReglesTranchees, etat: &mut EtatBase) {
    const FINI: f64 = 1.0 - 2e-6;
    let mut rend: Vec<Piege> = Vec::new();
    let t = &mut etat.tranchees;
    for b in t.bunkers.values_mut().filter(|b| b.part >= FINI) {
        match b.fait {
            Some(TravailBunker::Mieux) => b.n = (b.n + 1).min(3),
            Some(TravailBunker::Repare) => {
                b.etat = (b.etat + b.du * r.bunker.repare_par_objet).min(100.0);
            }
            None => {}
        }
        (b.fait, b.part, b.du) = (None, 0.0, 0.0);
    }
    t.monte.retain(|m| {
        if m.f >= FINI {
            rend.extend(m.de.as_deref().and_then(Piege::lu));
        }
        m.f < FINI
    });
    while let Some(q) = t.prevu.first().cloned() {
        if t.fait < q.n() as f64 - 2e-6 {
            break;
        }
        t.prevu.remove(0);
        t.fait = arrondi((t.fait - q.n() as f64).max(0.0));
        let mut s = t.terrain();
        let Some(rendus) = q.tournee().and_then(|l| s.pose(&l, q.c)) else {
            continue;
        };
        rend.extend(rendus);
        if q.bunker() {
            t.bunkers.insert(
                q.c,
                BunkerPose {
                    n: 1,
                    etat: 100.0,
                    fait: None,
                    part: 0.0,
                    du: 0.0,
                },
            );
        }
        // Un flanc percé emporte ce qu'on y montait, et sa place de tourelle.
        t.monte.retain(|m| {
            let la = Lieu::lu(&m.l).and_then(|l| s.d[m.c]?.a(l)).map(Piege::cle);
            let reste = la.as_deref() == Some(m.k.as_str());
            if !reste {
                rend.extend(m.de.as_deref().and_then(Piege::lu));
            }
            reste
        });
        t.places.retain(|_, p| place_tient(&s, p));
        t.tuiles = ecrire(&s);
    }
    if t.prevu.is_empty() {
        t.fait = 0.0;
    }
    for p in rend {
        etat.ajouter(&objet(p), 1.0);
    }
}
/// Cette place de tourelle existe-t-elle sur ce terrain ?
pub fn place_tient(t: &Terrain, place: &str) -> bool {
    use super::bataille::PlaceTour;
    match PlaceTour::lu(place) {
        Some(PlaceTour::Bastion(i)) => i < 8,
        Some(PlaceTour::Bord(c)) => c < NB && t.d[c].is_some_and(|q| q.tourelle().is_some()),
        None => false,
    }
}

/* ------------------------------------------------------------------ la main */
/// La main garde toujours une pièce droite, et une qui tourne si elle le peut.
fn droit(t: &Terrain, m: &mut [String], i: usize, reste: usize) {
    let droite = |k: &str| DROITES.contains(&k);
    for (g, courbe) in [(&DROITES[..], false), (&COURBES[..], true)] {
        let Some(ici) = m.get(i) else { return };
        if m.iter().any(|k| g.contains(&k.as_str()))
            || (courbe && droite(ici) && m.iter().filter(|k| droite(k)).count() < 2)
        {
            continue;
        }
        let bonne = g
            .iter()
            .find(|k| piece_de(k).is_some_and(|p| p.tuiles.len() <= reste && t.posable(p)));
        if let Some(k) = bonne {
            m[i] = (*k).into();
        }
    }
}
/// Tire toute la main, ou remplace une carte.
fn tirer(d: &Donnees, t: &mut Tranchees, carte: Option<usize>) {
    let reste = d.tranchees.prevu_max.saturating_sub(t.a_creuser());
    let g = i64::from(t.tir) * 37 + i64::from(t.relances) * 7 + t.graine;
    t.tir += 1;
    let s = t.projet();
    let lot = |k: &str| piece_de(k).map_or(1, |p| p.lot);
    let mut m: Vec<String> = t.main.iter().map(|q| q.0.clone()).collect();
    match carte.filter(|&i| i < m.len()) {
        None => {
            // Un nouveau tirage ne rend pas les cartes que l'on vient de refuser.
            let avant: Vec<&str> = m.iter().map(String::as_str).collect();
            let mut neuves = sol::main(&s, g, &avant);
            if neuves.len() < 3 {
                neuves = sol::main(&s, g, &[]);
            }
            m = neuves.into_iter().map(String::from).collect();
            droit(&s, &mut m, 0, reste);
            droit(&s, &mut m, 2, reste);
            t.main = m.iter().map(|k| (k.clone(), lot(k))).collect();
        }
        Some(i) => {
            let sauf: Vec<&str> = m.iter().map(String::as_str).collect();
            match sol::main(&s, g, &sauf).first() {
                Some(k) => {
                    m[i] = (*k).to_string();
                    droit(&s, &mut m, i, reste);
                    t.main[i] = (m[i].clone(), lot(&m[i]));
                }
                None => {
                    t.main.remove(i);
                }
            }
        }
    }
    accorder(d, t);
}
/// Une main trop longue pour les tuiles qui restent ne sert plus à rien.
fn accorder(d: &Donnees, t: &mut Tranchees) {
    let reste = d.tranchees.prevu_max.saturating_sub(t.a_creuser());
    if reste > 0
        && !t
            .main
            .iter()
            .any(|(k, _)| piece_de(k).is_some_and(|p| p.tuiles.len() <= reste))
    {
        t.main = vec![("droite".into(), reste as u32)];
    }
}

/* ------------------------------------------------------------------ les ordres */
fn ouvertes(etat: &EtatBase) -> Result<(), Refus> {
    if etat.tranchees.ouvertes {
        Ok(())
    } else {
        Err(Refus::DemandeInvalide)
    }
}

/// Prévoir une pièce de la main. `courte` : la longue, raccourcie d'une tuile pour joindre deux tranchées.
pub fn prevoir(
    d: &Donnees,
    etat: &mut EtatBase,
    piece: &str,
    r: u8,
    c: usize,
    courte: bool,
) -> Result<(), Refus> {
    ouvertes(etat)?;
    let carte = etat.tranchees.main.iter().position(|q| q.0 == piece);
    let i = carte.ok_or(Refus::ObjetAbsent)?;
    let p = Prevue {
        piece: if courte && piece == "longue" {
            "droite".into()
        } else {
            piece.into()
        },
        r: r % 6,
        c,
    };
    ajouter(d, etat, p, false)?;
    let t = &mut etat.tranchees;
    t.main[i].1 = t.main[i].1.saturating_sub(1);
    if t.main[i].1 == 0 {
        tirer(d, t, Some(i));
    } else {
        accorder(d, t);
    }
    Ok(())
}
fn ajouter(d: &Donnees, etat: &mut EtatBase, p: Prevue, devant: bool) -> Result<(), Refus> {
    let t = &etat.tranchees;
    if p.c >= NB {
        return Err(Refus::EmplacementInconnu);
    }
    if t.a_creuser() + p.n() > d.tranchees.prevu_max {
        return Err(Refus::FilePleine);
    }
    let l = p.tournee().ok_or(Refus::DemandeInvalide)?;
    t.projet().plan(&l, p.c).ok_or(Refus::EmplacementsOccupes)?;
    let t = &mut etat.tranchees;
    if devant && t.fait < 1e-9 {
        t.prevu.insert(0, p);
    } else if devant {
        t.prevu.insert(1.min(t.prevu.len()), p);
    } else {
        t.prevu.push(p);
    }
    Ok(())
}
/// Un bunker au-delà de l'anneau : il se paie en plaques et passe devant.
pub fn prevoir_bunker(d: &Donnees, etat: &mut EtatBase, c: usize) -> Result<(), Refus> {
    ouvertes(etat)?;
    let b = &d.tranchees.bunker;
    if etat.stock(&b.objet) < b.pose - 1e-9 {
        return Err(Refus::MateriauxInsuffisants);
    }
    let p = Prevue {
        piece: "bunker".into(),
        r: 0,
        c,
    };
    ajouter(d, etat, p, true)?;
    etat.ajouter(&b.objet, -b.pose);
    Ok(())
}
/// Une pièce prévue ne se creusera plus, ni celles qui en partaient.
pub fn oublier(d: &Donnees, etat: &mut EtatBase, c: usize) -> Result<(), Refus> {
    ouvertes(etat)?;
    let t = &mut etat.tranchees;
    let s = t.terrain();
    let couvre = |s: &Terrain, p: &Prevue| {
        p.tournee()
            .and_then(|l| s.plan(&l, p.c))
            .is_some_and(|q| q.neuf.iter().any(|n| n.0 == c))
    };
    let (mut ici, mut garde, mut otes) = (s, Vec::new(), Vec::new());
    for (i, p) in std::mem::take(&mut t.prevu).into_iter().enumerate() {
        let vise = otes.is_empty() && couvre(&ici, &p);
        if vise && i == 0 {
            t.fait = 0.0;
        }
        if !vise && p.tournee().is_some_and(|l| ici.pose(&l, p.c).is_some()) {
            garde.push(p);
        } else {
            otes.push(p);
        }
    }
    t.prevu = garde;
    if otes.is_empty() {
        return Err(Refus::EmplacementVide);
    }
    if t.main.is_empty() {
        tirer(d, t, None);
    }
    let bunkers = otes.iter().filter(|p| p.bunker()).count() as f64;
    let b = &d.tranchees.bunker;
    etat.ajouter(&b.objet, bunkers * b.pose);
    Ok(())
}
pub fn relancer(d: &Donnees, etat: &mut EtatBase) -> Result<(), Refus> {
    ouvertes(etat)?;
    let prix = d.tranchees.relance_tx.round() as i64;
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= prix;
    etat.tranchees.relances += 1;
    tirer(d, &mut etat.tranchees, None);
    Ok(())
}
/// Un Robx de l'Entrepôt part au chantier.
pub fn affecter(d: &Donnees, etat: &mut EtatBase, generation: u8) -> Result<(), Refus> {
    ouvertes(etat)?;
    if d.production.foreuse.robx(generation).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    if etat.tranchees.robx.len() >= d.tranchees.robx_max {
        return Err(Refus::PlusDePlace);
    }
    crate::actions::prendre(etat, &format!("robx_{generation}"), 1.0)?;
    etat.tranchees.robx.push(generation);
    etat.tranchees.robx.sort_unstable_by(|a, b| b.cmp(a));
    Ok(())
}
/// Il rentre.
pub fn rappeler(etat: &mut EtatBase, generation: u8) -> Result<(), Refus> {
    let r = &mut etat.tranchees.robx;
    let i = r
        .iter()
        .position(|&g| g == generation)
        .ok_or(Refus::ObjetAbsent)?;
    r.remove(i);
    etat.ajouter(&format!("robx_{generation}"), 1.0);
    Ok(())
}
/// Donner un piège de l'Entrepôt à monter. Celui d'avant reste en service jusqu'au bout.
pub fn poser_piege(etat: &mut EtatBase, objet_: &str, c: usize, autre: bool) -> Result<(), Refus> {
    ouvertes(etat)?;
    let p = piege(objet_).ok_or(Refus::ObjetRefuse)?;
    let mut s = etat.tranchees.terrain();
    if c >= NB || !s.accepte(p, c, autre) {
        return Err(Refus::EmplacementsOccupes);
    }
    crate::actions::prendre(etat, objet_, 1.0)?;
    let l = s.ou(p, c, autre);
    let v = s.met(c, l, Some(p));
    let t = &mut etat.tranchees;
    t.tuiles = ecrire(&s);
    let i = t.monte.iter().position(|m| m.c == c && m.l == l.nom());
    let ancien = i.map(|i| t.monte.remove(i));
    let repris = ancien.is_some();
    t.monte.push(Montage {
        c,
        l: l.nom().into(),
        k: p.cle(),
        f: 0.0,
        de: match ancien {
            Some(m) => m.de,
            None => v.map(Piege::cle),
        },
    });
    // Celui qu'on montait n'a jamais servi : il revient tout de suite.
    if let Some(v) = v.filter(|_| repris) {
        etat.ajouter(&objet(v), 1.0);
    }
    Ok(())
}
/// Démonter ce qui est là. Si l'on montait mieux, l'ancien reste.
pub fn retirer_piege(etat: &mut EtatBase, c: usize, lieu: &str) -> Result<(), Refus> {
    ouvertes(etat)?;
    let l = Lieu::lu(lieu).ok_or(Refus::DemandeInvalide)?;
    let t = &mut etat.tranchees;
    let mut s = t.terrain();
    let v = s.met(c, l, None).ok_or(Refus::EmplacementVide)?;
    if let Some(i) = t.monte.iter().position(|m| m.c == c && m.l == lieu) {
        let m = t.monte.remove(i);
        s.met(c, l, m.de.as_deref().and_then(Piege::lu));
    }
    t.tuiles = ecrire(&s);
    etat.ajouter(&objet(v), 1.0);
    Ok(())
}
/// Le chantier d'un bunker : le renforcer, le réparer, ou y renoncer.
pub fn travailler_bunker(
    d: &Donnees,
    etat: &mut EtatBase,
    c: usize,
    travail: Option<TravailBunker>,
) -> Result<(), Refus> {
    ouvertes(etat)?;
    let r = &d.tranchees.bunker;
    let b = etat
        .tranchees
        .bunkers
        .get(&c)
        .cloned()
        .ok_or(Refus::EmplacementInconnu)?;
    let prix = match travail {
        None => 0.0,
        Some(TravailBunker::Mieux) if b.etat <= 0.0 => return Err(Refus::EtatTropBas),
        Some(TravailBunker::Mieux) => *r.mieux.get(b.n as usize - 1).ok_or(Refus::NiveauMax)?,
        Some(TravailBunker::Repare) if b.etat >= 100.0 => return Err(Refus::RienAReparer),
        Some(TravailBunker::Repare) => ((100.0 - b.etat) / r.repare_par_objet).ceil(),
    };
    // Ce qui n'est pas encore employé revient.
    let rendu = (b.du * (1.0 - b.part)).floor();
    if etat.stock(&r.objet) + rendu < prix - 1e-9 {
        return Err(Refus::MateriauxInsuffisants);
    }
    etat.ajouter(&r.objet, rendu - prix);
    if let Some(b) = etat.tranchees.bunkers.get_mut(&c) {
        (b.fait, b.part, b.du) = (travail, 0.0, prix);
    }
    Ok(())
}
/// Un véhicule de la base prend un poste dehors, ou rentre sous le bouclier.
pub fn poster(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    vaisseau: usize,
    poste: Option<&str>,
) -> Result<(), Refus> {
    ouvertes(etat)?;
    let voulu = match poste {
        None => Poste::Base,
        Some(p) => Poste::lu(p).ok_or(Refus::EmplacementInconnu)?,
    };
    let lieu = etat.position(d);
    let v = etat
        .flottes
        .get(flotte)
        .filter(|f| f.est_a(d, lieu))
        .and_then(|f| f.vaisseaux.get(vaisseau))
        .ok_or(Refus::EmplacementInconnu)?;
    if voulu != Poste::Base {
        let u = super::assaut::troupe_de(&v.modele).ok_or(Refus::DemandeInvalide)?;
        if !super::troupes::peut_tenir(u, voulu) {
            return Err(Refus::EmplacementInconnu);
        }
        if let Poste::Bunker(c) = voulu {
            let cle = voulu.cle();
            let dedans = etat
                .flottes
                .iter()
                .enumerate()
                .filter(|(_, f)| f.est_a(d, lieu))
                .flat_map(|(i, f)| f.vaisseaux.iter().enumerate().map(move |(j, v)| (i, j, v)))
                .filter(|&(i, j, v)| {
                    (i, j) != (flotte, vaisseau) && v.poste.as_deref() == Some(cle.as_str())
                })
                .count();
            if !etat.tranchees.bunkers.contains_key(&c) || dedans >= super::assaut::PLACES_BUNKER {
                return Err(Refus::PlusDePlace);
            }
        }
    }
    let nouveau = (voulu != Poste::Base).then(|| voulu.cle());
    if let Some(v) = etat
        .flottes
        .get_mut(flotte)
        .and_then(|f| f.vaisseaux.get_mut(vaisseau))
    {
        v.poste = nouveau;
    }
    Ok(())
}
/// Une tourelle du Périmètre change de place ; celle qui y était prend une place libre.
pub fn placer_tourelle(
    etat: &mut EtatBase,
    tourelle: usize,
    place: Option<&str>,
) -> Result<(), Refus> {
    ouvertes(etat)?;
    if tourelle >= etat.tourelles.len() {
        return Err(Refus::EmplacementInconnu);
    }
    let t = &mut etat.tranchees;
    match place {
        None => {
            t.places.remove(&tourelle);
        }
        Some(p) => {
            if !place_tient(&t.terrain(), p) {
                return Err(Refus::EmplacementInconnu);
            }
            t.places.retain(|_, q| q != p);
            t.places.insert(tourelle, p.into());
        }
    }
    Ok(())
}
/// Une tourelle quitte le Périmètre : les suivantes gardent leur place.
pub fn tourelle_retiree(t: &mut Tranchees, rang: usize) {
    t.places = std::mem::take(&mut t.places)
        .into_iter()
        .filter(|(i, _)| *i != rang)
        .map(|(i, p)| (if i > rang { i - 1 } else { i }, p))
        .collect();
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::donnees::donnees;
    use crate::tranchees::assaut::essais::base;

    /// Une case où cette pièce se pose.
    fn ou_poser(t: &Terrain, piece: &str) -> (u8, usize) {
        (0..NB)
            .flat_map(|c| (0..6).map(move |r| (r, c)))
            .find(|&(r, c)| {
                t.plan(&tournee(piece_de(piece).unwrap(), r), c)
                    .is_some_and(|p| p.suit > 0 || piece == "bunker")
            })
            .unwrap()
    }
    fn prevoir_une(e: &mut EtatBase) -> Prevue {
        let d = donnees();
        let piece = e.tranchees.main[0].0.clone();
        let (r, c) = ou_poser(&e.tranchees.projet(), &piece);
        prevoir(d, e, &piece, r, c, false).unwrap();
        e.tranchees.prevu.last().unwrap().clone()
    }

    /// Le terrain s'écrit en texte et se relit pareil ; la main a trois pièces, dont une droite.
    #[test]
    fn la_defense_s_ouvre_et_se_relit() {
        let e = base(5, 1);
        let t = e.tranchees.terrain();
        assert_eq!(lire(&ecrire(&t)).d, t.d);
        assert_eq!(e.stock("piege_pics_1"), 3.0);
        assert!(!e.tranchees.main.is_empty(), "{:?}", e.tranchees.main);
        assert!(e
            .tranchees
            .main
            .iter()
            .any(|m| DROITES.contains(&m.0.as_str())));
        let s = serde_json::to_string(&e.tranchees).unwrap();
        assert_eq!(serde_json::from_str::<Tranchees>(&s).unwrap(), e.tranchees);
        // Pendant la prise en main, rien.
        let mut neuve = EtatBase::neuve(0);
        neuve.tutoriel = 1;
        ouvrir(donnees(), &mut neuve);
        assert!(!neuve.tranchees.ouvertes && neuve.stock("piege_pics_1") == 0.0);
    }

    /// Sans Robx, rien ne se creuse ; avec eux, le temps fait l'ouvrage, d'un coup ou à petits pas.
    #[test]
    fn les_robx_creusent_a_leur_rythme() {
        let d = donnees();
        let mut e = base(5, 1);
        let n = prevoir_une(&mut e).n() as f64;
        avancer(d, &mut e, 100.0);
        assert_eq!((e.tranchees.prevu.len(), e.tranchees.fait), (1, 0.0));
        assert_eq!(affecter(d, &mut e, 1), Err(Refus::ObjetAbsent));
        e.ajouter("robx_1", 2.0);
        affecter(d, &mut e, 1).unwrap();
        affecter(d, &mut e, 1).unwrap();
        assert_eq!(e.stock("robx_1"), 0.0);
        let duree = n * d.tranchees.tuile_h / 2.0;
        let mut petits = e.clone();
        avancer(d, &mut e, duree * 0.9);
        assert_eq!(e.tranchees.prevu.len(), 1);
        let avant = e.tranchees.terrain().d.iter().flatten().count();
        avancer(d, &mut e, duree * 0.11);
        assert!(e.tranchees.prevu.is_empty());
        assert_eq!(
            e.tranchees.terrain().d.iter().flatten().count(),
            avant + n as usize
        );
        for _ in 0..101 {
            avancer(d, &mut petits, duree * 0.01);
        }
        assert_eq!(petits.tranchees.tuiles, e.tranchees.tuiles);
        rappeler(&mut e, 1).unwrap();
        assert_eq!(e.stock("robx_1"), 1.0);
    }

    /// Un piège se prend à l'Entrepôt, se monte, puis sert ; un meilleur laisse l'ancien en service jusqu'au bout.
    #[test]
    fn un_piege_se_monte_et_se_rend() {
        let d = donnees();
        let mut e = base(5, 1);
        e.ajouter("robx_1", 2.0);
        e.ajouter("piege_pics_2", 1.0);
        for _ in 0..2 {
            affecter(d, &mut e, 1).unwrap();
        }
        let pics = piege("piege_pics_1").unwrap();
        // Une première tuile, au-delà de l'anneau.
        prevoir_une(&mut e);
        avancer(d, &mut e, 40.0);
        let s = e.tranchees.terrain();
        let c = (0..NB).find(|&c| s.accepte(pics, c, false)).unwrap();
        let fond = |e: &EtatBase| {
            e.tranchees.pret().d[c]
                .unwrap()
                .a(Lieu::Fond)
                .map(Piege::cle)
        };
        poser_piege(&mut e, "piege_pics_1", c, false).unwrap();
        assert_eq!((e.stock("piege_pics_1"), fond(&e)), (2.0, None));
        avancer(d, &mut e, 2.1);
        assert_eq!(fond(&e).as_deref(), Some("pics"));
        // Mieux : l'ancien sert encore, puis revient à l'Entrepôt.
        poser_piege(&mut e, "piege_pics_2", c, false).unwrap();
        assert_eq!(
            (e.stock("piege_pics_1"), fond(&e).as_deref()),
            (2.0, Some("pics"))
        );
        // On y renonce : rien n'est perdu.
        retirer_piege(&mut e, c, "f").unwrap();
        assert_eq!(
            (e.stock("piege_pics_2"), fond(&e).as_deref()),
            (1.0, Some("pics"))
        );
        poser_piege(&mut e, "piege_pics_2", c, false).unwrap();
        avancer(d, &mut e, 2.1);
        assert_eq!(
            (e.stock("piege_pics_1"), fond(&e).as_deref()),
            (3.0, Some("pics2"))
        );
        retirer_piege(&mut e, c, "f").unwrap();
        assert_eq!((e.stock("piege_pics_2"), fond(&e)), (1.0, None));
        assert_eq!(retirer_piege(&mut e, c, "f"), Err(Refus::EmplacementVide));
    }

    /// Un bunker se paie, se pose, se couvre et se répare ; y renoncer rend ses plaques.
    #[test]
    fn un_bunker_se_paie_et_se_travaille() {
        let d = donnees();
        let mut e = base(5, 1);
        e.ajouter("robx_1", 4.0);
        for _ in 0..4 {
            affecter(d, &mut e, 1).unwrap();
        }
        let (_, c) = ou_poser(&e.tranchees.projet(), "bunker");
        assert_eq!(
            prevoir_bunker(d, &mut e, c),
            Err(Refus::MateriauxInsuffisants)
        );
        e.ajouter("plaque", 7.0);
        prevoir_bunker(d, &mut e, c).unwrap();
        assert_eq!(e.stock("plaque"), 4.0);
        oublier(d, &mut e, c).unwrap();
        assert_eq!(e.stock("plaque"), 7.0);
        prevoir_bunker(d, &mut e, c).unwrap();
        avancer(d, &mut e, 2.1);
        assert_eq!(e.tranchees.bunkers[&c].n, 1);
        travailler_bunker(d, &mut e, c, Some(TravailBunker::Mieux)).unwrap();
        assert_eq!(e.stock("plaque"), 0.0);
        travailler_bunker(d, &mut e, c, None).unwrap();
        assert_eq!(e.stock("plaque"), 4.0);
        travailler_bunker(d, &mut e, c, Some(TravailBunker::Mieux)).unwrap();
        avancer(d, &mut e, 8.1);
        assert_eq!(
            (e.tranchees.bunkers[&c].n, e.tranchees.bunkers[&c].fait),
            (2, None)
        );
    }

    /// Une pièce au hasard, une relance payée, une tuile oubliée : la suite de ses voisines part avec elle.
    #[test]
    fn la_main_se_joue_et_se_relance() {
        let d = donnees();
        let mut e = base(5, 1);
        e.tx = 250;
        relancer(d, &mut e).unwrap();
        assert_eq!(
            (e.tx, relancer(d, &mut e)),
            (50, Err(Refus::TxInsuffisants))
        );
        for _ in 0..30 {
            if e.tranchees.main.is_empty() || e.tranchees.a_creuser() + 4 > d.tranchees.prevu_max {
                break;
            }
            prevoir_une(&mut e);
        }
        assert!(e.tranchees.prevu.len() > 5);
        assert_eq!(
            prevoir(d, &mut e, "rien", 0, 0, false),
            Err(Refus::ObjetAbsent)
        );
        let c = e.tranchees.prevu[0].c;
        let n = e.tranchees.prevu.len();
        oublier(d, &mut e, c).unwrap();
        assert!(e.tranchees.prevu.len() < n);
        // Ce qui reste se creuse sans accroc.
        e.ajouter("robx_1", 12.0);
        for _ in 0..12 {
            affecter(d, &mut e, 1).unwrap();
        }
        assert_eq!(affecter(d, &mut e, 1), Err(Refus::PlusDePlace));
        avancer(d, &mut e, 5_000.0);
        assert!(e.tranchees.prevu.is_empty());
    }

    /// Une vraie horde : elle brûle des munitions, laisse ses morts, et l'Essaim s'en souvient.
    #[test]
    fn une_vraie_horde_laisse_des_traces() {
        let d = donnees();
        let mut e = base(5, 1);
        e.calcule_le = 5_000;
        let u = crate::hordes::unites(d, 9, false);
        let u = crate::hordes::a_sa_mesure(d, &e, &u, 5_000);
        e.vague = Some(crate::combat::Vague {
            ruche: 0,
            arrivee: 5_000,
            unites: u,
            aerienne: false,
            tutoriel: false,
            toxine: None,
        });
        let avant = crate::combat::munitions_perimetre(&e);
        crate::combat::arrivee_vague(d, &mut e);
        let c = e.combats.last().unwrap();
        let s = c.tranchees.as_ref().unwrap();
        assert_eq!(s.choix.len(), s.horde.as_ref().unwrap().g.len());
        assert_ne!(avant, crate::combat::munitions_perimetre(&e));
        assert!(e.tranchees.vu.is_some() && e.tranchees.moral.is_some());
        // Rejouée depuis ce qui est écrit, la même bataille.
        let s: super::super::assaut::Scene =
            serde_json::from_str(&serde_json::to_string(s).unwrap()).unwrap();
        let i = super::super::assaut::jouer(&s, None);
        assert_eq!(i.tenue, c.defense.as_ref().unwrap().repoussee);
    }
}
