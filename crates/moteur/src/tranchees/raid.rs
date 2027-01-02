//! D2084 (Preda, 01/01 : « les attaques entre joueurs doivent utiliser le nouveau système pour la colonie ») : une flotte
//! ennemie attaque une colonie par ses tranchées. Chaque véhicule de l'assaillant y roule ou y vole, avec sa vraie solidité
//! et ses vraies armes ; la base se défend avec ses pièges, ses tourelles, ses bunkers et ses flottes.

use super::assaut::{jouer, GroupeEcran, HordeEcran, Issue, Poste3, RaidEcran, Scene};
use super::bataille::{troupe, vers_ou, TROUPES};
use super::terrain::{BASE_X, BASE_Z};
use super::troupes::UNITES;
use crate::combat::{Camp, Profil, UniteCombat};
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;

/// Les flottes venues en renfort ont leur rang à part.
const RENFORTS: usize = 10_000;
const GARDES: usize = 9_000;
/// Une escouade va par quatre.
const HOMMES: usize = 4;

fn mil(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}
/// Ce que devient un véhicule de l'assaillant dans les tranchées.
fn sorte(d: &Donnees, modele: &str, vole: bool) -> &'static str {
    match modele {
        "buggy" => "fox",
        "maraudeur" => "maraudeur",
        "destroyer" => "char",
        "cuirasse" => "ravageur",
        "chasseur" | "furtif" | "eclaireur" => "faucon",
        "bombardier" | "porte_vaisseaux" => "frelon",
        _ if vole => "frelon",
        m if d.flottes.vaisseau(m).is_some_and(|f| f.unite) => "marine",
        _ => "char",
    }
}
/// Sa solidité et sa force de frappe, telles que le combat les compte.
pub(crate) fn valeur(p: &Profil) -> (f64, f64) {
    let frappe: f64 = p.armes.iter().map(|a| a.puissance).sum();
    (p.pv / (1.0 - p.blindage).max(0.05), frappe)
}

/// Ceux qui se battent, dans l'ordre du récit : les assaillants, les gardes, les flottes, et la base pour finir.
pub(crate) struct Forces<'a> {
    pub unites: &'a [UniteCombat],
    pub profils: &'a [Profil],
    /// Leur état en arrivant ; celui de la base compte son bouclier.
    pub sante: &'a [f64],
    /// Les véhicules du colon : (rang dans le récit, flotte × 100 + rang).
    pub siens: Vec<(usize, usize)>,
    /// Les véhicules venus en renfort, hors du bouclier.
    pub aides: std::ops::Range<usize>,
}

/// La bataille, et ce qui reste à chacun.
pub(crate) fn raid(
    d: &Donnees,
    cible: &EtatBase,
    f: &Forces,
    (instant, numero): (i64, usize),
    depuis: Option<Point>,
) -> (Scene, Issue, Vec<f64>) {
    let r = &d.tranchees.raid;
    let mut s = super::assaut::scene(d, cible, instant);
    let base = f.unites.len() - 1;
    let avant = crate::raids::etat_base_pct(cible);
    let tout = f.sante[base] * 100.0;
    let etat = mil(tout.min(avant));
    s.bouclier = mil((tout - avant).max(0.0));
    // D980 : une base abîmée tire moins fort.
    for q in &mut s.parc {
        q.1 = mil(q.1 * (avant / 100.0));
    }
    // Ceux qui défendent, avec leurs vraies armes.
    let vaut = |i: usize, u: &super::troupes::Unite| {
        let (solide, frappe) = valeur(&f.profils[i]);
        let pv = solide * f.sante[i] * r.pv / u.pv;
        let coup = frappe * r.tir * u.tir.cad / u.tir.dg.max(1e-9);
        Some((mil(pv.max(0.01)), mil(coup)))
    };
    for &(i, id) in &f.siens {
        if let Some(u) = s.unites.iter_mut().find(|u| u.id == id) {
            if let Some(q) = UNITES.iter().find(|q| q.id == u.s) {
                u.x = vaut(i, q);
            }
        }
    }
    for i in f.aides.clone() {
        let modele = f.unites[i].modele.as_deref().unwrap_or_default();
        if let Some(q) = super::assaut::troupe_de(modele) {
            s.unites.push(Poste3 {
                id: RENFORTS + i,
                s: q.id.into(),
                poste: "anneau".into(),
                x: vaut(i, q),
            });
        }
    }
    // Les assaillants : au sol par les tranchées (en deux colonnes s'ils sont nombreux), les autres par le ciel.
    let mut qui: Vec<usize> = Vec::new();
    let mut g: Vec<GroupeEcran> = Vec::new();
    let siens = |i: &usize| f.unites[*i].camp == Camp::Assaillant && f.sante[*i] > 0.0;
    let tous: Vec<usize> = (0..base).filter(siens).collect();
    let (air, sol): (Vec<usize>, Vec<usize>) = tous.iter().partition(|&&i| f.profils[i].vole);
    let colonnes = if sol.len() >= r.colonnes_des { 2 } else { 1 };
    let mut groupes: Vec<(f64, Vec<usize>)> = (0..colonnes)
        .map(|k| {
            (
                k as f64 * 5.0,
                sol.iter().copied().skip(k).step_by(colonnes).collect(),
            )
        })
        .collect();
    groupes.push((if sol.is_empty() { 0.0 } else { 6.0 }, air));
    for (t0, l) in groupes {
        let mut par: Vec<(&str, Vec<usize>)> = Vec::new();
        for i in l {
            let u = &f.unites[i];
            let k = sorte(
                d,
                u.modele.as_deref().unwrap_or_default(),
                f.profils[i].vole,
            );
            match par.iter_mut().find(|q| q.0 == k) {
                Some(q) => q.1.push(i),
                None => par.push((k, vec![i])),
            }
        }
        if par.is_empty() {
            continue;
        }
        // Les plus solides ouvrent la route ; ceux qui marchent ferment.
        let poids = |k: &str| troupe(k).map_or(0.0, |i| TROUPES[i].pv);
        par.sort_by(|a, b| poids(b.0).total_cmp(&poids(a.0)));
        let mut groupe = GroupeEcran {
            gal: false,
            l: Vec::new(),
            x: Vec::new(),
        };
        let mut t = t0;
        for (k, l) in par {
            let Some(q) = troupe(k).map(|i| &TROUPES[i]) else {
                continue;
            };
            let chacun = if k == "marine" { HOMMES } else { 1 };
            let n = l.len() * chacun;
            let dure = if q.char {
                n as f64 / 2.0 * (q.long * 3.4 / q.v)
            } else {
                n as f64 * 0.5
            };
            let vol = match (q.air, q.passe) {
                (true, true) => r.en_vol[0],
                (true, false) => r.en_vol[1],
                _ => 1.0,
            };
            let mut x = Vec::new();
            for &i in &l {
                let (solide, frappe) = valeur(&f.profils[i]);
                let part = chacun as f64;
                let pv = solide * f.sante[i] * r.pv / q.pv / part;
                let coup = frappe * r.coup * vol * q.cad / q.coup / part;
                for _ in 0..chacun {
                    x.push((mil(pv.max(0.01)), mil(coup)));
                    qui.push(i);
                }
            }
            groupe.l.push((k.into(), n, mil(t), mil(dure.max(0.5))));
            groupe.x.push(x);
            t += dure + 1.0;
        }
        g.push(groupe);
    }
    let cote = match (depuis, cible.position(d)) {
        (Some(a), b) => {
            let [x, z] = crate::trajets::ecart(b, a);
            vers_ou(BASE_X + x, BASE_Z + z)
        }
        _ => instant.rem_euclid(8) as usize,
    };
    let (solide, _) = valeur(&f.profils[base]);
    let seuil = d.flottes.combat.raid.seuil_pillage_pct;
    s.horde = Some(HordeEcran {
        terrier: None,
        cuir: 1.0,
        graine: instant.rem_euclid(1_000_000_007) + numero as i64 * 7919,
        ciel: super::assaut::temps_qu_il_fait(d, cible, instant),
        cote,
        g,
        raid: Some(RaidEcran {
            coup: mil(r.base / solide.max(1e-9) * (etat / r.plancher).min(1.0) * 1000.0) / 1000.0,
            etat,
            // Déjà sous le seuil : elle tient si rien ne la touche.
            tient: mil((etat - seuil).max(0.001)),
        }),
    });
    let issue = jouer(&s, None);
    s.choix.clone_from(&issue.choix);
    let mut fin = f.sante.to_vec();
    for &i in &tous {
        let l: Vec<f64> = qui
            .iter()
            .zip(&issue.ennemis)
            .filter(|(q, _)| **q == i)
            .map(|(_, h)| *h)
            .collect();
        fin[i] *= l.iter().sum::<f64>() / (l.len().max(1)) as f64;
    }
    let reste = |id: usize| issue.amis.iter().find(|a| a.0 == id).map_or(1.0, |a| a.1);
    for &(i, id) in &f.siens {
        fin[i] *= reste(id);
    }
    for i in f.aides.clone() {
        fin[i] *= reste(RENFORTS + i);
    }
    let gardes = (0..base).filter(|&i| f.unites[i].genre == "garde");
    for (k, i) in gardes.enumerate() {
        fin[i] *= reste(GARDES + k / 2);
    }
    fin[base] = ((etat - issue.degats).max(0.0) + issue.bouclier) / 100.0;
    (s, issue, fin)
}

/// Ce que le raid laisse à la colonie, en plus de ce que dit le récit : munitions tirées, bunkers entamés, et l'état de ceux
/// qui l'ont soutenue sans compter au combat (Éclaireurs, Réparateurs).
pub(crate) fn subir(d: &Donnees, etat: &mut EtatBase, s: &Scene, comptes: &[(usize, usize)]) {
    let issue = jouer(s, None);
    super::assaut::bruler(d, etat, &issue);
    super::assaut::marquer(&mut etat.tranchees, &issue);
    for &(id, h) in &issue.amis {
        let (f, i) = (id / 100, id % 100);
        if id >= GARDES || h >= 1.0 || comptes.contains(&(f, i)) {
            continue;
        }
        if let Some(v) = etat.flottes.get_mut(f).and_then(|q| q.vaisseaux.get_mut(i)) {
            let sante = (1.0 - v.degats_pct / 100.0) * h;
            v.degats_pct = ((1.0 - sante) * 100.0).clamp(0.0, 100.0);
        }
    }
}
