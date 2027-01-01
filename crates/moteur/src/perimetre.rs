//! D1548 : les lignes du Périmètre et leurs modules de tir. Preda, 22/12 : « dans Périmètre, ligne 1, 2, 3, etc. sont
//! dédiées aux tourelles ; le bouclier a sa propre catégorie mais ne prend pas de ligne, tout comme le radar » ; « on
//! débloquera une de ces fonctions via un module qu'on mettra sur une ligne ».
//!
//! Une ligne tient `par_ligne` tourelles et un module. Le module change la façon de tirer des tourelles de sa ligne, à
//! chaque combat de la base (horde ou raid) : il se choisit une fois, pas avant une attaque. Les tourelles louées à Open
//! Security ne sont dans aucune ligne.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::Profil;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::IdBatiment;

fn un() -> f64 {
    1.0
}
fn un_tir() -> usize {
    1
}

/// La fiche d'un module de tir (`donnees/production.toml`, `[[perimetre.module]]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ModuleTir {
    pub id: String,
    pub poids_kg: f64,
    pub achat: f64,
    /// Les coups de chaque arme par salve.
    #[serde(default = "un_tir")]
    pub tirs: usize,
    /// La puissance de chaque coup.
    #[serde(default = "un")]
    pub puissance: f64,
    /// Toutes les armes de la ligne visent la même cible jusqu'à ce qu'elle tombe.
    #[serde(default)]
    pub concentre: bool,
    /// La part des dégâts que la base reçoit encore, tant que la ligne a une tourelle.
    #[serde(default = "un")]
    pub recu: f64,
    /// Ce que ses tourelles brûlent de munitions (1 : comme sans module).
    #[serde(default = "un")]
    pub munitions: f64,
    /// Ce que la base y laisse à chaque combat (points de dégâts).
    #[serde(default)]
    pub usure_pct: f64,
}

/// Une ligne du Périmètre, pour l'interface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LignePerimetre {
    pub places: usize,
    /// D2080 : les emplacements du terrain qui portent une tourelle à cette distance (toutes ses places, à la colonie).
    pub socles: usize,
    /// Les tourelles de la ligne : leurs rangs dans `etat.tourelles`.
    pub tourelles: Vec<usize>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
}

/// Les places de chaque ligne ouverte à ce niveau du Périmètre.
pub fn places(d: &Donnees, niveau: u32) -> Vec<usize> {
    let p = &d.production.perimetre;
    let (mut reste, par_ligne) = (p.places(niveau), p.par_ligne.max(1));
    let mut lignes = Vec::new();
    while reste > 0 {
        lignes.push(reste.min(par_ligne));
        reste -= reste.min(par_ligne);
    }
    lignes
}

/// D2080 (Preda, 01/01) : la ligne qui commande une case du terrain : la première est la colonie, sa route
/// comprise ; la deuxième tient les deux premiers hexagones qu'on peut creuser autour d'elle ; les suivantes, de quatre en quatre (3 à 6, 7 à 10…).
pub fn zone(c: usize) -> usize {
    match crate::tranchees::terrain::anneau(c) - 2 {
        h if h <= 0 => 0,
        1 | 2 => 1,
        h => ((h - 3) / 4 + 2) as usize,
    }
}
/// Le champ d'action : la case est-elle sur une ligne ouverte ?
pub fn a_portee(d: &Donnees, etat: &EtatBase, c: usize) -> bool {
    zone(c) < places(d, etat.niveau(IdBatiment::Perimetre)).len()
}

/// D2081 (Preda, 01/01 : « les pièges et autres objets en lien avec le Périmètre doivent pouvoir être entreposés dans son
/// stockage ») : ce qu'il garde, prêt à servir.
pub fn garde(d: &Donnees, objet: &str) -> bool {
    crate::armes::est_munition(&d.flottes.tourelles, objet)
        || crate::tranchees::regles::piege(objet).is_some()
        || crate::armes::lire(&d.flottes.tourelles, objet).is_some()
        || fiche(d, objet).is_some()
        || crate::dome::generateur(d, objet).is_some()
        || d.flottes
            .combat
            .missiles
            .contremesures
            .iter()
            .any(|o| o == objet)
}
/// Ce que la colonie en a pour sa défense : au Périmètre et à l'Entrepôt.
pub fn stock(etat: &EtatBase, objet: &str) -> f64 {
    etat.stock(&crate::etat::cle_dans(IdBatiment::Perimetre, objet)) + etat.stock(objet)
}
/// Prendre un objet de défense : d'abord au Périmètre, puis à l'Entrepôt.
pub(crate) fn prendre(etat: &mut EtatBase, objet: &str, n: f64) -> Result<(), Refus> {
    if stock(etat, objet) + crate::etat::EPSILON < n {
        return Err(Refus::ObjetAbsent);
    }
    let cle = crate::etat::cle_dans(IdBatiment::Perimetre, objet);
    let ici = etat.stock(&cle).min(n);
    if ici > 0.0 {
        etat.ajouter(&cle, -ici);
    }
    if n - ici > 0.0 {
        etat.ajouter(objet, ici - n);
    }
    Ok(())
}
/// Ranger un objet de défense : au Périmètre s'il y tient, sinon à l'Entrepôt.
pub(crate) fn ranger(d: &Donnees, etat: &mut EtatBase, objet: &str, n: f64) {
    let place = crate::stockage::place_kg(d, etat, IdBatiment::Perimetre);
    if etat.tutoriel >= TUTO_LIBRE && place + 1e-6 >= n * d.poids_kg(objet) {
        etat.ajouter(&crate::etat::cle_dans(IdBatiment::Perimetre, objet), n);
    } else {
        etat.ajouter(objet, n);
    }
}

/// La ligne de chaque tourelle posée : celle où le joueur l'a mise ; sinon, ou si elle est pleine, la première qui a de la
/// place.
pub fn rangs(d: &Donnees, etat: &EtatBase) -> Vec<usize> {
    let mut libres = places(d, etat.niveau(IdBatiment::Perimetre));
    (0..etat.tourelles.len())
        .map(|i| {
            let voulue = etat.lignes_tourelles.get(i).copied();
            let l = voulue
                .filter(|&l| libres.get(l).is_some_and(|&n| n > 0))
                .or_else(|| libres.iter().position(|&n| n > 0))
                .unwrap_or(0);
            if let Some(n) = libres.get_mut(l) {
                *n = n.saturating_sub(1);
            }
            l
        })
        .collect()
}

/// Les lignes du Périmètre, leurs tourelles et leur module.
pub fn lignes(d: &Donnees, etat: &EtatBase) -> Vec<LignePerimetre> {
    let rangs = rangs(d, etat);
    places(d, etat.niveau(IdBatiment::Perimetre))
        .into_iter()
        .enumerate()
        .map(|(l, places)| LignePerimetre {
            places,
            socles: if l == 0 || !etat.tranchees.ouvertes {
                places
            } else {
                socles(etat, l)
            },
            tourelles: (0..rangs.len()).filter(|&i| rangs[i] == l).collect(),
            module: etat.modules_tir.get(&l).cloned(),
        })
        .collect()
}

/// La fiche d'un module de tir, s'il en est un.
pub fn fiche<'a>(d: &'a Donnees, objet: &str) -> Option<&'a ModuleTir> {
    let p = &d.production.perimetre;
    p.modules.iter().find(|m| m.id == objet)
}

/// Le module qui commande une tourelle posée.
fn module_de<'a>(d: &'a Donnees, etat: &EtatBase, ligne: usize) -> Option<&'a ModuleTir> {
    etat.modules_tir.get(&ligne).and_then(|m| fiche(d, m))
}

/// Les modules qui servent en ce moment : ceux des lignes ouvertes qui ont une tourelle.
pub fn actifs<'a>(d: &'a Donnees, etat: &EtatBase) -> Vec<&'a ModuleTir> {
    let mut l = rangs(d, etat);
    l.sort_unstable();
    l.dedup();
    l.into_iter()
        .filter_map(|l| module_de(d, etat, l))
        .collect()
}

/// Ce que chaque tourelle posée brûle de munitions (1 : sans module).
pub(crate) fn munitions(d: &Donnees, etat: &EtatBase) -> Vec<f64> {
    rangs(d, etat)
        .into_iter()
        .map(|l| module_de(d, etat, l).map_or(1.0, |m| m.munitions))
        .collect()
}

/// Les modules règlent le tir des tourelles posées (`tours`, dans l'ordre d'`etat.tourelles`).
pub(crate) fn regler(d: &Donnees, etat: &EtatBase, tours: &mut [Profil]) {
    for (t, l) in tours.iter_mut().zip(rangs(d, etat)) {
        let Some(m) = module_de(d, etat, l) else {
            continue;
        };
        let mut armes = Vec::with_capacity(t.armes.len() * m.tirs.max(1));
        for a in &t.armes {
            let mut a = a.clone();
            a.puissance *= m.puissance;
            a.concentre |= m.concentre;
            armes.extend(std::iter::repeat_n(a, m.tirs.max(1)));
        }
        t.armes = armes;
    }
}

/// La part des dégâts que la base reçoit encore, ses modules comptés.
pub(crate) fn recu(d: &Donnees, etat: &EtatBase) -> f64 {
    actifs(d, etat).iter().map(|m| m.recu).product()
}

/// Ce que ses modules ont coûté à la base après un combat.
pub(crate) fn user(d: &Donnees, etat: &mut EtatBase) {
    let usure: f64 = actifs(d, etat).iter().map(|m| m.usure_pct).sum();
    // Le module ne fait jamais tomber une base.
    etat.degats_pct = (etat.degats_pct + usure).min(99.0_f64.max(etat.degats_pct));
}

/// Les tuiles de cette ligne qui peuvent porter une tourelle.
fn socles(etat: &EtatBase, ligne: usize) -> usize {
    let t = etat.tranchees.terrain();
    (0..t.d.len())
        .filter(|&c| zone(c) == ligne && t.d[c].is_some_and(|q| q.tourelle().is_some()))
        .count()
}

/// Poser une tourelle : dans cette ligne, ou dans la première qui a de la place. D2080 : au-delà de la colonie, il lui faut
/// une tuile ; D2082 : les Robx du Chantier la montent.
pub fn poser_tourelle(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    ligne: Option<usize>,
) -> Result<(), Refus> {
    let mut rangs = rangs(d, etat);
    let la = |l: usize| rangs.iter().filter(|&&r| r == l).count();
    let socle = |l: usize| l == 0 || !etat.tranchees.ouvertes || socles(etat, l) > la(l);
    let libre = |l: usize, n: usize| la(l) < n && socle(l);
    let ouvertes = places(d, etat.niveau(IdBatiment::Perimetre));
    let l = match ligne {
        Some(l) if l >= ouvertes.len() => return Err(Refus::LigneFermee),
        Some(l) if la(l) < ouvertes[l] && !socle(l) => return Err(Refus::SansSocle),
        Some(l) => libre(l, ouvertes[l]).then_some(l),
        None => (0..ouvertes.len()).find(|&l| libre(l, ouvertes[l])),
    }
    .ok_or(Refus::PlusDePlace)?;
    prendre(etat, objet, 1.0)?;
    etat.tourelles.push(objet.to_string());
    rangs.push(l);
    etat.lignes_tourelles = rangs;
    let i = etat.tourelles.len() - 1;
    crate::tranchees::chantier::monter_tourelle(&mut etat.tranchees, i);
    Ok(())
}

/// Retirer une tourelle : D2082 : les Robx du Chantier la démontent (le redemander la garde) ; celle qu'on montait encore
/// revient tout de suite.
pub fn retirer_tourelle(d: &Donnees, etat: &mut EtatBase, position: usize) -> Result<(), Refus> {
    if position >= etat.tourelles.len() {
        return Err(Refus::EmplacementInconnu);
    }
    if crate::tranchees::chantier::demonter_tourelle(&mut etat.tranchees, position) {
        return Ok(());
    }
    oter_tourelle(d, etat, position);
    Ok(())
}
/// Elle est démontée : elle va au stockage du Périmètre, les autres gardent leur ligne.
pub(crate) fn oter_tourelle(d: &Donnees, etat: &mut EtatBase, position: usize) {
    let mut rangs = rangs(d, etat);
    rangs.remove(position);
    etat.lignes_tourelles = rangs;
    let objet = etat.tourelles.remove(position);
    crate::tranchees::chantier::tourelle_retiree(&mut etat.tranchees, position);
    ranger(d, etat, &objet, 1.0);
}

/// Poser un module de tir de l'Entrepôt sur une ligne ; celui qui y était revient à l'Entrepôt.
pub fn poser_module(
    d: &Donnees,
    etat: &mut EtatBase,
    ligne: usize,
    objet: &str,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE || !etat.connecte(IdBatiment::Perimetre) {
        return Err(Refus::DemandeInvalide);
    }
    if fiche(d, objet).is_none() {
        return Err(Refus::ObjetRefuse);
    }
    if ligne >= places(d, etat.niveau(IdBatiment::Perimetre)).len() {
        return Err(Refus::EmplacementInconnu);
    }
    if !etat.modules_tir.contains_key(&ligne) {
        let libre =
            crate::bilan::cpu_total(d, etat).saturating_sub(crate::bilan::cpu_utilise(d, etat));
        if libre < d.production.perimetre.module_cpu {
            return Err(Refus::CpuInsuffisant);
        }
    }
    prendre(etat, objet, 1.0)?;
    if let Some(ancien) = etat.modules_tir.insert(ligne, objet.to_string()) {
        etat.ajouter(&ancien, 1.0);
    }
    Ok(())
}

/// Retirer le module d'une ligne : il revient à l'Entrepôt.
pub fn retirer_module(etat: &mut EtatBase, ligne: usize) -> Result<(), Refus> {
    let objet = etat
        .modules_tir
        .remove(&ligne)
        .ok_or(Refus::EmplacementVide)?;
    etat.ajouter(&objet, 1.0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::jouer_horde;
    use crate::donnees::donnees;

    fn base(niveau: u32, tourelles: usize) -> EtatBase {
        let mut e = EtatBase::neuve(0);
        e.tutoriel = TUTO_LIBRE;
        e.degats_pct = 0.0;
        e.batiments.get_mut(&IdBatiment::Perimetre).unwrap().niveau = niveau;
        e.tourelles = vec!["tourelle_normale_1".into(); tourelles];
        e.entrepot.insert(
            crate::etat::cle_dans(IdBatiment::Perimetre, "munitions_normale"),
            10_000.0,
        );
        e
    }

    #[test]
    fn les_lignes_suivent_les_places() {
        let d = donnees();
        assert_eq!(places(d, 1), [3]);
        assert_eq!(places(d, 4), [3, 1]);
        assert_eq!(places(d, 50), [3, 3, 3, 3, 3]);
        // Une base d'avant les lignes : ses tourelles se rangent dans l'ordre.
        let mut e = base(8, 5);
        assert_eq!(rangs(d, &e), [0, 0, 0, 1, 1]);
        // Retirer la première : les autres gardent leur ligne, et la suivante va où on le demande.
        retirer_tourelle(d, &mut e, 0).unwrap();
        assert_eq!(rangs(d, &e), [0, 0, 1, 1]);
        assert_eq!(
            poser_tourelle(d, &mut e, "tourelle_normale_1", Some(1)),
            Err(Refus::PlusDePlace)
        );
        poser_tourelle(d, &mut e, "tourelle_normale_1", None).unwrap();
        assert_eq!(rangs(d, &e), [0, 0, 1, 1, 0]);
        assert_eq!(lignes(d, &e)[0].tourelles, [0, 1, 4]);
    }

    #[test]
    fn un_module_se_pose_se_remplace_et_se_retire() {
        let d = donnees();
        let mut e = base(4, 3);
        e.commandement.personnel = vec![2; 6];
        let avant = crate::bilan::cpu_utilise(d, &e);
        e.ajouter("module_barrage", 1.0);
        e.ajouter("module_rempart", 1.0);
        assert_eq!(
            poser_module(d, &mut e, 5, "module_barrage"),
            Err(Refus::EmplacementInconnu)
        );
        assert_eq!(
            poser_module(d, &mut e, 0, "presse"),
            Err(Refus::ObjetRefuse)
        );
        poser_module(d, &mut e, 0, "module_barrage").unwrap();
        assert_eq!(
            crate::bilan::cpu_utilise(d, &e),
            avant + d.production.perimetre.module_cpu
        );
        poser_module(d, &mut e, 0, "module_rempart").unwrap();
        assert_eq!(
            (e.stock("module_barrage"), e.stock("module_rempart")),
            (1.0, 0.0)
        );
        retirer_module(&mut e, 0).unwrap();
        assert_eq!(e.stock("module_rempart"), 1.0);
        assert_eq!(retirer_module(&mut e, 0), Err(Refus::EmplacementVide));
    }

    /// Un module ne sert que s'il a une tourelle à commander, et son prix se paie à chaque combat.
    #[test]
    fn un_module_sans_tourelle_ne_fait_rien() {
        let d = donnees();
        let mut e = base(8, 3);
        e.modules_tir.insert(1, "module_surcharge".into());
        assert!(actifs(d, &e).is_empty());
        user(d, &mut e);
        assert_eq!(e.degats_pct, 0.0);
        e.modules_tir.insert(0, "module_surcharge".into());
        user(d, &mut e);
        let m = fiche(d, "module_surcharge").unwrap();
        assert!((e.degats_pct - m.usure_pct).abs() < 1e-9);
        assert_eq!(munitions(d, &e), [m.munitions; 3]);
    }

    /// Mesuré : `cargo test -p moteur --lib -- --ignored --nocapture banc_des_modules_de_tir`.
    #[test]
    #[ignore = "banc de mesure"]
    fn banc_des_modules_de_tir() {
        let d = donnees();
        // Une horde qui coûte des dégâts, puis une qui passe une fois sur deux sans module.
        let hordes: [(&str, Vec<(&str, usize)>); 8] = [
            ("masse", vec![("gru", 11)]),
            ("tireurs", vec![("cra", 7), ("gru", 4)]),
            ("kamikazes", vec![("chancre", 7), ("gru", 5)]),
            ("blindes", vec![("beh", 2), ("cafard", 4)]),
            ("masse+", vec![("gru", 19)]),
            ("tireurs+", vec![("cra", 10), ("gru", 8)]),
            ("kamik.+", vec![("chancre", 16), ("gru", 13)]),
            ("blindes+", vec![("beh", 4), ("cafard", 10)]),
        ];
        for (nom, h) in &hordes {
            let horde: Vec<(String, usize)> =
                h.iter().map(|(g, n)| ((*g).to_string(), *n)).collect();
            print!("{nom:10}");
            for module in [None]
                .into_iter()
                .chain(d.production.perimetre.modules.iter().map(Some))
            {
                let mut e = base(4, 3);
                e.batiments
                    .values_mut()
                    .for_each(|b| b.niveau = b.niveau.max(3));
                if let Some(m) = module {
                    e.modules_tir.insert(0, m.id.clone());
                }
                let (mut gagnes, mut degats) = (0, 0.0);
                for k in 0..200 {
                    let c = jouer_horde(d, &e, 0, &horde, 1_000 + k * 97);
                    let x = c.defense.unwrap();
                    gagnes += usize::from(x.repoussee);
                    degats += x.degats_pct + x.bouclier_pct;
                }
                print!(
                    " | {:9} {:3} % {:5.1}",
                    module.map_or("sans", |m| m.id.trim_start_matches("module_")),
                    gagnes / 2,
                    degats / 200.0 + module.map_or(0.0, |m| m.usure_pct)
                );
            }
            println!();
        }
    }
}
