//! D1607 : les ateliers (Fonderie, Façonneuse, Chantier, Assembleuse, Constructeur) : lancer en un geste, et la file de
//! commandes.
//!
//! - Lancer choisit le plan, rend à l'Entrepôt les matières de l'ancien et charge celles du nouveau (Preda : « minimiser
//!   les clics »).
//! - La file : une commande finie, la suivante qui a ses matières commence. Un atelier travaille ainsi pendant l'absence du
//!   colon.
//! - Le Bras chargeur recharge la commande en cours depuis l'Entrepôt et y range ce qui est fini : une commande plus grosse
//!   que le stockage va jusqu'au bout, et ce que l'Assembleuse fait sert au Constructeur sans personne (le confort contre
//!   la marge : le bras se fabrique ou s'achète).
//! - D1610 : la Fonderie a sa file ; la Façonneuse garde le plan de chaque pièce montée (son carnet) et la relance d'un
//!   geste, dans le métal voulu.
//! - D1611 : avec le Bras chargeur, un atelier suit des consignes : il refait un objet quand il en reste trop peu.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{accepte, demande, jouer_dans, limite_entrepot_kg, Action, Refus};
use crate::donnees::{Donnees, Ingredient, RecetteFaconneuse};
use crate::etat::{cle_commande, cle_dans, objet_dans, EtatBase, EtatRecette, EPSILON};
use crate::faconneuse;
use crate::stockage;
use crate::types::IdBatiment;

/// Dans l'ordre de la chaîne : ce que la Fonderie coule sert à la Façonneuse dans la foulée, et ainsi de suite.
pub const ATELIERS: [IdBatiment; 5] = [
    IdBatiment::Fonderie,
    IdBatiment::Faconneuse,
    IdBatiment::Chantier,
    IdBatiment::Assembleuse,
    IdBatiment::Constructeur,
];

/// Une commande qui attend son tour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CommandeAtelier {
    pub recette: String,
    pub quantite: u32,
    /// D1614 : ce qui est déjà fait de la dernière pièce, quand la commande a dû s'interrompre (0 à 1).
    #[serde(default, skip_serializing_if = "nul")]
    #[ts(optional, as = "Option<f64>")]
    pub fait: f64,
}

fn nul(x: &f64) -> bool {
    *x == 0.0
}

/// D1611 : une consigne : garder `stock` de cet objet à l'Entrepôt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Consigne {
    pub recette: String,
    pub stock: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesFile {
    /// Commandes qui peuvent attendre au niveau 0, et une de plus tous les `tous_les` niveaux.
    pub places: u32,
    pub tous_les: u32,
    /// Le module qui recharge et vide l'atelier tout seul.
    pub bras: String,
    /// D1611 : consignes au niveau 0, et une de plus tous les `consignes_tous_les` niveaux.
    pub consignes: u32,
    pub consignes_tous_les: u32,
    /// Une consigne repart quand il reste au plus cette part de ce qu'on veut garder (%).
    pub consigne_pct: f64,
    /// Un atelier qui attend des matières regarde l'Entrepôt toutes les… (h).
    pub attente_h: f64,
}

/// Les recettes d'un atelier à plans.
pub fn recettes(d: &Donnees, batiment: IdBatiment) -> &[RecetteFaconneuse] {
    let p = &d.production;
    match batiment {
        IdBatiment::Chantier => &p.chantier.recettes,
        IdBatiment::Assembleuse => &p.assembleuse.recettes,
        IdBatiment::Constructeur => &p.constructeur.recettes,
        _ => &[],
    }
}

pub fn recette<'a>(
    d: &'a Donnees,
    batiment: IdBatiment,
    id: &str,
) -> Option<&'a RecetteFaconneuse> {
    recettes(d, batiment).iter().find(|r| r.id == id)
}

/// D1610 : la recette de n'importe quel atelier, avec ce qu'elle prend et ce qu'elle donne : celle de l'atelier à plans, une
/// coulée de la Fonderie, ou la pièce du carnet de la Façonneuse (« plaque:alliage »).
pub fn fiche(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    id: &str,
) -> Option<RecetteFaconneuse> {
    match batiment {
        IdBatiment::Fonderie => {
            let f = &d.production.fonderie;
            let r = f.recettes.iter().find(|r| r.id == id)?;
            Some(RecetteFaconneuse {
                id: r.id.clone(),
                sortie: r.sortie.clone(),
                quantite: 1.0,
                entrees: vec![Ingredient {
                    objet: r.entree.clone(),
                    quantite: f.kg(r),
                }],
                module: None,
                ligue: None,
                dechets: Vec::new(),
                duree: None,
                niveau: None,
                rayon: None,
            })
        }
        IdBatiment::Faconneuse => {
            let (piece, metal) = id.split_once(':')?;
            faconneuse::recette_du_carnet(d, etat, piece, metal)
        }
        _ => recette(d, batiment, id).cloned(),
    }
}

fn machine(etat: &EtatBase, batiment: IdBatiment) -> &EtatRecette {
    match batiment {
        IdBatiment::Fonderie => &etat.fonderie,
        IdBatiment::Faconneuse => &etat.faconneuse,
        IdBatiment::Assembleuse => &etat.assembleuse,
        IdBatiment::Constructeur => &etat.constructeur,
        _ => &etat.chantier,
    }
}

fn machine_mut(etat: &mut EtatBase, batiment: IdBatiment) -> &mut EtatRecette {
    match batiment {
        IdBatiment::Fonderie => &mut etat.fonderie,
        IdBatiment::Faconneuse => &mut etat.faconneuse,
        IdBatiment::Assembleuse => &mut etat.assembleuse,
        IdBatiment::Constructeur => &mut etat.constructeur,
        _ => &mut etat.chantier,
    }
}

/// Une commande est en cours : un plan choisi, et il en reste à faire (ou il tourne sans fin).
pub fn occupe(etat: &EtatBase, batiment: IdBatiment) -> bool {
    let m = machine(etat, batiment);
    m.recette.is_some() && (m.quantite.is_none() || etat.stock(&cle_commande(batiment)) > EPSILON)
}

/// Les commandes que la file de cet atelier peut garder en attente.
pub fn places(d: &Donnees, etat: &EtatBase, batiment: IdBatiment) -> usize {
    let r = &d.production.file_ateliers;
    (r.places + etat.niveau(batiment) / r.tous_les.max(1)) as usize
}

/// D1611 : les consignes que cet atelier peut suivre.
pub fn places_consignes(d: &Donnees, etat: &EtatBase, batiment: IdBatiment) -> usize {
    let r = &d.production.file_ateliers;
    (r.consignes + etat.niveau(batiment) / r.consignes_tous_les.max(1)) as usize
}

pub(crate) fn equipe(d: &Donnees, etat: &EtatBase, batiment: IdBatiment) -> bool {
    etat.module_pose(batiment, &d.production.file_ateliers.bras)
}

/// Ce qu'on peut faire de cette recette avec l'Entrepôt et ce que l'atelier contient déjà, en assemblages.
fn faisable(etat: &EtatBase, batiment: IdBatiment, r: &RecetteFaconneuse) -> f64 {
    r.entrees
        .iter()
        .map(|i| {
            let en_tout = etat.stock(&i.objet) + etat.stock(&cle_dans(batiment, &i.objet));
            (en_tout / i.quantite + EPSILON).floor()
        })
        .fold(f64::INFINITY, f64::min)
}

/// Met à l'Entrée de quoi faire jusqu'à `voulus` assemblages ; le trop retourne à l'Entrepôt. Rend ce qui est chargé.
fn charger(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    r: &RecetteFaconneuse,
    voulus: f64,
) -> Result<f64, Refus> {
    let poids: f64 = r
        .entrees
        .iter()
        .map(|i| i.quantite * d.poids_kg(&i.objet))
        .sum();
    let tient = if poids > 0.0 {
        (stockage::capacite_kg(d, etat, batiment) / poids + EPSILON).floor()
    } else {
        voulus
    };
    let possible = faisable(etat, batiment, r);
    if possible < 1.0 {
        return Err(Refus::MateriauxInsuffisants);
    }
    if tient < 1.0 {
        return Err(Refus::StockagePlein);
    }
    let lots = voulus.min(tient).min(possible);
    for i in &r.entrees {
        let cle = cle_dans(batiment, &i.objet);
        let ecart = lots * i.quantite - etat.stock(&cle);
        etat.ajouter(&i.objet, -ecart);
        etat.ajouter(&cle, ecart);
    }
    Ok(lots)
}

/// Lancer une commande, tout de suite ou à la suite de celle en cours.
pub fn lancer(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    id: &str,
    quantite: u32,
    ensuite: bool,
    maintenant: i64,
) -> Result<(), Refus> {
    let max = places(d, etat, batiment);
    lancer_borne(d, etat, batiment, id, quantite, ensuite, max, maintenant)
}

/// D1633 : une étape d'une chaîne : la file la prend même sans place, la chaîne y est entrée entière.
pub fn lancer_etape(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    id: &str,
    quantite: u32,
    maintenant: i64,
) -> Result<(), Refus> {
    lancer_borne(
        d,
        etat,
        batiment,
        id,
        quantite,
        true,
        usize::MAX,
        maintenant,
    )
}

#[allow(clippy::too_many_arguments)]
fn lancer_borne(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    id: &str,
    quantite: u32,
    ensuite: bool,
    max: usize,
    maintenant: i64,
) -> Result<(), Refus> {
    if !ATELIERS.contains(&batiment) || !etat.connecte(batiment) {
        return Err(Refus::DemandeInvalide);
    }
    // D2082 (Preda, 01/01) : les pièges se fabriquent au Chantier, par ses Robx.
    if crate::tranchees::regles::piege(id).is_some() {
        return Err(Refus::DemandeInvalide);
    }
    if quantite == 0 || quantite > 1_000_000 {
        return Err(Refus::QuantiteInvalide);
    }
    if !ensuite {
        return demarrer(d, etat, batiment, id, quantite, 0.0, maintenant);
    }
    // La file ne prend que ce que l'atelier saurait faire ; ses matières peuvent encore manquer (D1613).
    permis(d, etat, batiment, id, maintenant)?;
    let c = CommandeAtelier {
        recette: id.to_string(),
        quantite,
        fait: 0.0,
    };
    if !occupe(etat, batiment) && !attend_la_file(d, etat, batiment, &c, None) {
        if let Some(apres) = essayer(d, etat, batiment, id, quantite, 0.0) {
            *etat = apres;
            return Ok(());
        }
    }
    let suite = &mut machine_mut(etat, batiment).suite;
    // D1613 : la même commande attend déjà : elle grossit, sans prendre une place de plus.
    if let Some(deja) = suite.iter_mut().find(|x| x.recette == c.recette) {
        deja.quantite = deja.quantite.saturating_add(quantite).min(1_000_000);
    } else if suite.len() >= max {
        return Err(Refus::FilePleine);
    } else {
        suite.push(c);
    }
    Ok(())
}

/// D1613 : la file de cet atelier prend-elle ces commandes d'une chaîne ? D1633 : une place libre suffit pour la chaîne
/// entière ; sinon un processeur de Gen III, dix pièces à façonner, demanderait un bâtiment de niveau 20 ou dix allers-retours.
pub fn file_accepte<'a>(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    recettes: impl Iterator<Item = &'a str>,
) -> bool {
    let suite = &machine(etat, batiment).suite;
    let mut neuves = recettes.filter(|id| !suite.iter().any(|c| c.recette == *id));
    suite.len() < places(d, etat, batiment) || neuves.next().is_none()
}

/// D1613 : ce que cet atelier a promis : la recette, ce qu'il en reste à faire, et si elle est en cours (ses matières sont
/// peut-être déjà à l'Entrée).
pub fn promises(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
) -> Vec<(RecetteFaconneuse, f64, bool)> {
    let m = machine(etat, batiment);
    let mut liste = Vec::new();
    if batiment == IdBatiment::Faconneuse {
        liste.extend(faconneuse::promises(d, etat));
    } else if occupe(etat, batiment) && m.quantite.is_some() {
        if let Some(r) = m
            .recette
            .as_deref()
            .and_then(|id| fiche(d, etat, batiment, id))
        {
            liste.push((r, etat.stock(&cle_commande(batiment)), true));
        }
    }
    for c in &m.suite {
        if let Some(r) = fiche(d, etat, batiment, &c.recette) {
            liste.push((r, f64::from(c.quantite) - c.fait, false));
        }
    }
    liste
}

/// D1613 : cette commande n'a pas toutes ses matières, et une autre qui attend ici va en faire : elle la laisse passer, sinon
/// elle tiendrait l'atelier sans pouvoir finir.
fn attend_la_file(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    c: &CommandeAtelier,
    rang: Option<usize>,
) -> bool {
    let Some(r) = fiche(d, etat, batiment, &c.recette) else {
        return false;
    };
    let lots = (f64::from(c.quantite) / r.quantite - EPSILON)
        .ceil()
        .max(1.0);
    r.entrees.iter().any(|e| {
        let a = etat.stock(&e.objet) + etat.stock(&cle_dans(batiment, &e.objet));
        a + 1e-6 < lots * e.quantite
            && machine(etat, batiment)
                .suite
                .iter()
                .enumerate()
                .filter(|(i, _)| Some(*i) != rang)
                .filter_map(|(_, x)| fiche(d, etat, batiment, &x.recette))
                .any(|x| x.sortie == e.objet)
    })
}

/// L'atelier saurait-il faire ça, matières mises à part ?
pub(crate) fn permis(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    id: &str,
    maintenant: i64,
) -> Result<(), Refus> {
    if batiment == IdBatiment::Faconneuse {
        let (piece, metal) = id.split_once(':').ok_or(Refus::RecetteInconnue)?;
        return faconneuse::plan_permis(d, etat, piece, metal);
    }
    let choisir = Action::ChoisirRecette {
        batiment,
        recette: Some(id.to_string()),
        quantite: Some(1),
    };
    jouer_dans(d, &mut etat.clone(), &choisir, maintenant)
}

/// Choisit le plan, charge ses matières et fabrique ; `fait` : ce qu'une commande interrompue a déjà donné.
fn demarrer(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    id: &str,
    quantite: u32,
    fait: f64,
    maintenant: i64,
) -> Result<(), Refus> {
    if batiment == IdBatiment::Faconneuse {
        let (piece, metal) = id.split_once(':').ok_or(Refus::RecetteInconnue)?;
        return faconneuse::lancer_du_carnet(d, etat, piece, metal, quantite, fait, maintenant);
    }
    let r = fiche(d, etat, batiment, id).ok_or(Refus::RecetteInconnue)?;
    let choisir = Action::ChoisirRecette {
        batiment,
        recette: Some(id.to_string()),
        quantite: Some(quantite),
    };
    jouer_dans(d, etat, &choisir, maintenant)?;
    if fait > 0.0 {
        etat.ajouter(&cle_commande(batiment), -fait);
    }
    if batiment == IdBatiment::Fonderie {
        // D1148 : elle prend son minerai à l'Entrepôt ; rien à charger.
        return if faisable(etat, batiment, &r) < 1.0 {
            Err(Refus::MateriauxInsuffisants)
        } else {
            Ok(())
        };
    }
    rendre_le_reste(d, etat, batiment);
    let voulus = (f64::from(quantite) / r.quantite).ceil().max(1.0);
    charger(d, etat, batiment, &r, voulus)?;
    Ok(())
}

/// Les matières que le plan choisi ne prend pas reviennent à l'Entrepôt ; ce qui est fabriqué reste à la Sortie.
fn rendre_le_reste(d: &Donnees, etat: &mut EtatBase, batiment: IdBatiment) {
    let inutiles: Vec<String> = etat
        .entrepot
        .keys()
        .filter_map(|cle| objet_dans(batiment, cle).map(str::to_string))
        .filter(|o| accepte(d, batiment, o) && !demande(d, etat, batiment, o))
        .filter(|o| !recettes(d, batiment).iter().any(|r| &r.sortie == o))
        .collect();
    for objet in inutiles {
        rendre(etat, batiment, &objet);
    }
}

/// Tout ce qu'un bâtiment contient de cet objet revient à l'Entrepôt.
pub fn rendre(etat: &mut EtatBase, batiment: IdBatiment, objet: &str) {
    let cle = cle_dans(batiment, objet);
    let q = etat.stock(&cle);
    etat.entrepot.remove(&cle);
    etat.ajouter(objet, q);
}

/// Retirer une commande qui attend.
pub fn retirer(etat: &mut EtatBase, batiment: IdBatiment, rang: usize) -> Result<(), Refus> {
    if !ATELIERS.contains(&batiment) {
        return Err(Refus::DemandeInvalide);
    }
    let suite = &mut machine_mut(etat, batiment).suite;
    if rang >= suite.len() {
        return Err(Refus::EmplacementVide);
    }
    suite.remove(rang);
    Ok(())
}

/// D1611 : garder tant de cet objet en stock ; zéro : ne plus s'en occuper. Il faut le Bras chargeur.
pub fn garder(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    id: &str,
    stock: u32,
    maintenant: i64,
) -> Result<(), Refus> {
    if !ATELIERS.contains(&batiment) {
        return Err(Refus::DemandeInvalide);
    }
    if stock > 1_000_000 {
        return Err(Refus::QuantiteInvalide);
    }
    if stock > 0 {
        if !equipe(d, etat, batiment) {
            return Err(Refus::ModuleRequis);
        }
        permis(d, etat, batiment, id, maintenant)?;
    }
    let max = places_consignes(d, etat, batiment);
    let consignes = &mut machine_mut(etat, batiment).consignes;
    if stock == 0 {
        consignes.retain(|c| c.recette != id);
    } else if let Some(c) = consignes.iter_mut().find(|c| c.recette == id) {
        c.stock = stock;
    } else if consignes.len() >= max {
        return Err(Refus::FilePleine);
    } else {
        consignes.push(Consigne {
            recette: id.to_string(),
            stock,
        });
    }
    Ok(())
}

/// Range la Sortie à l'Entrepôt, autant qu'il en accepte.
fn ranger(d: &Donnees, etat: &mut EtatBase, batiment: IdBatiment) {
    let Some(sortie) = stockage::stockage(d, etat, batiment).and_then(|s| s.sortie) else {
        return;
    };
    let mut place = limite_entrepot_kg(d, etat)
        - stockage::stockage(d, etat, IdBatiment::Entrepot).map_or(0.0, |s| s.poids_kg);
    for (objet, q) in sortie.contenu {
        let poids = q * d.poids_kg(&objet);
        if poids > place && !d.liquide(&objet) {
            continue;
        }
        place -= poids;
        etat.entrepot.remove(&cle_dans(batiment, &objet));
        etat.ajouter(&objet, q);
    }
}

/// D1625 : la Sortie a-t-elle de quoi servir une commande ou une préparation que l'Entrepôt ne sert pas encore ?
fn attendue(d: &Donnees, etat: &EtatBase, sortie: &stockage::Compartiment) -> bool {
    if sortie.contenu.values().all(|q| *q < 1.0) {
        return false;
    }
    let attendu = crate::chaine::attendu(d, etat);
    sortie
        .contenu
        .iter()
        .any(|(o, q)| *q >= 1.0 && attendu.get(o).copied().unwrap_or(0.0) > etat.stock(o) + 1e-6)
}

/// Ce que font les ateliers entre deux pas de calcul : le Bras range et recharge, la file avance, les consignes repartent.
pub fn suivre(d: &Donnees, etat: &mut EtatBase) {
    crate::sorties::suivre(d, etat);
    // D1625 : les améliorations qu'il prépare se servent avant les ateliers.
    crate::preparations::servir(d, etat);
    servir_raffinerie(d, etat);
    for batiment in ATELIERS {
        if !etat.connecte(batiment) {
            continue;
        }
        let equipe = equipe(d, etat, batiment);
        ceder(d, etat, batiment);
        let occupe = occupe(etat, batiment);
        let tourne = occupe
            || batiment == IdBatiment::Faconneuse && faconneuse::paralleles(etat).next().is_some();
        if equipe {
            // Il range à la fin, quand la Sortie est pleine, ou dès qu'on attend ailleurs ce qu'elle contient.
            let vider = !tourne
                || stockage::stockage(d, etat, batiment)
                    .and_then(|s| s.sortie)
                    .is_some_and(|c| {
                        c.poids_kg >= c.capacite_kg * (1.0 - 1e-6) || attendue(d, etat, &c)
                    });
            if vider {
                ranger(d, etat, batiment);
                crate::preparations::servir(d, etat);
            }
            if tourne {
                recharger(d, etat, batiment);
            }
        }
        if occupe {
            // D1614 : les lignes libres de la Façonneuse prennent la suite de la file, tant que le CPU suffit.
            while batiment == IdBatiment::Faconneuse
                && faconneuse::ligne_libre(etat)
                && servir_la_file(d, etat, batiment, |e| faconneuse::part_cpu(d, e) >= 1.0)
            {
            }
            continue;
        }
        if !servir_la_file(d, etat, batiment, |_| true) && equipe {
            suivre_consignes(d, etat, batiment);
        }
    }
}

/// Lance la première commande de la file qui a de quoi commencer.
fn servir_la_file(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    accepte: impl Fn(&EtatBase) -> bool,
) -> bool {
    for (rang, c) in machine(etat, batiment).suite.clone().iter().enumerate() {
        if attend_la_file(d, etat, batiment, c, Some(rang)) {
            continue;
        }
        let apres = essayer(d, etat, batiment, &c.recette, c.quantite, c.fait);
        if let Some(mut apres) = apres.filter(&accepte) {
            machine_mut(&mut apres, batiment).suite.remove(rang);
            *etat = apres;
            return true;
        }
    }
    false
}

/// D1614 : une commande à court de matières se recharge à l'Entrepôt ; s'il n'a plus rien, elle passe son tour et
/// retourne dans la file, pour que la suivante travaille.
fn ceder(d: &Donnees, etat: &mut EtatBase, batiment: IdBatiment) {
    if batiment == IdBatiment::Faconneuse {
        if faconneuse::a_vide(etat) {
            faconneuse::recharger(d, etat, false);
            for (recette, reste) in faconneuse::ceder(d, etat) {
                remettre(etat, batiment, recette, reste);
            }
        }
        return;
    }
    let m = machine(etat, batiment);
    let Some(id) = m.recette.clone() else { return };
    if m.quantite.is_none() || !occupe(etat, batiment) || !a_vide(d, etat, batiment) {
        return;
    }
    recharger(d, etat, batiment);
    if !a_vide(d, etat, batiment) {
        return;
    }
    let cle = cle_commande(batiment);
    let reste = etat.stock(&cle);
    etat.entrepot.remove(&cle);
    let m = machine_mut(etat, batiment);
    m.recette = None;
    m.quantite = None;
    rendre_le_reste(d, etat, batiment);
    remettre(etat, batiment, id, reste);
}

/// Remet en tête de file ce qu'il reste d'une commande ; elle y rejoint la même commande, si elle attend déjà. D1620 : à la
/// Fonderie, en fin de file : toutes ses coulées prennent les mêmes minerais, et une grosse commande en tête n'en laisserait
/// jamais aux suivantes. Aux autres ateliers, passer son tour empêcherait les gros assemblages de finir.
fn remettre(etat: &mut EtatBase, batiment: IdBatiment, recette: String, reste: f64) {
    if reste <= 1e-6 {
        return;
    }
    let suite = &mut machine_mut(etat, batiment).suite;
    let deja = suite.iter().position(|c| c.recette == recette);
    let en_file = deja.map_or(0.0, |i| {
        let c = suite.remove(i);
        f64::from(c.quantite) - c.fait
    });
    let total = reste + en_file;
    let quantite = (total - 1e-6).ceil() as u32;
    let fait = (f64::from(quantite) - total).max(0.0);
    let reste = CommandeAtelier {
        recette,
        quantite,
        fait: if fait < 1e-6 { 0.0 } else { fait },
    };
    let rang = if batiment == IdBatiment::Fonderie {
        suite.len()
    } else {
        0
    };
    suite.insert(rang, reste);
}

/// La base avec cette commande lancée, si elle a ses matières.
fn essayer(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    id: &str,
    quantite: u32,
    fait: f64,
) -> Option<EtatBase> {
    let r = fiche(d, etat, batiment, id)?;
    let lot = ((f64::from(quantite) - fait) / r.quantite).min(1.0);
    let commence = r.entrees.iter().all(|i| {
        let en_tout = etat.stock(&i.objet) + etat.stock(&cle_dans(batiment, &i.objet));
        en_tout + EPSILON >= lot * i.quantite
    });
    if !commence {
        return None;
    }
    let mut essai = etat.clone();
    let t = essai.calcule_le;
    demarrer(d, &mut essai, batiment, id, quantite, fait, t).ok()?;
    Some(essai)
}

/// D1611 : ce que cet atelier garde en stock : (l'objet, combien).
pub fn gardes(d: &Donnees, etat: &EtatBase, batiment: IdBatiment) -> Vec<(String, f64)> {
    let consignes = &machine(etat, batiment).consignes;
    consignes
        .iter()
        .filter_map(|c| {
            fiche(d, etat, batiment, &c.recette).map(|r| (r.sortie, f64::from(c.stock)))
        })
        .collect()
}

/// D1611 : les consignes à refaire, de la plus entamée à la moins entamée : (ce qu'il en reste, la recette, ce qui manque).
fn a_refaire(d: &Donnees, etat: &EtatBase, batiment: IdBatiment) -> Vec<(f64, String, f64)> {
    let seuil = d.production.file_ateliers.consigne_pct / 100.0;
    let mut liste: Vec<(f64, String, f64)> = machine(etat, batiment)
        .consignes
        .iter()
        .filter_map(|c| {
            let r = fiche(d, etat, batiment, &c.recette)?;
            let voulu = f64::from(c.stock);
            let reste = etat.stock(&r.sortie) + etat.stock(&cle_dans(batiment, &r.sortie));
            (reste <= voulu * seuil + EPSILON).then(|| {
                let lots = ((voulu - reste) / r.quantite - EPSILON).ceil().max(1.0);
                (reste / voulu, c.recette.clone(), lots * r.quantite)
            })
        })
        .collect();
    liste.sort_by(|a, b| a.0.total_cmp(&b.0));
    liste
}

/// D1612 : le Bras de la Raffinerie : quand elle n'a plus rien à traiter, il range ce qu'elle a sorti et recharge toute la
/// roche de l'Entrepôt ; il range aussi quand sa Sortie est pleine.
fn servir_raffinerie(d: &Donnees, etat: &mut EtatBase) {
    let b = IdBatiment::Raffinerie;
    if !equipe(d, etat, b) || !etat.connecte(b) {
        return;
    }
    let vide = crate::actions::file_raffinerie(d, etat).is_empty();
    let plein = stockage::stockage(d, etat, b)
        .and_then(|s| s.sortie)
        .is_some_and(|c| c.poids_kg >= c.capacite_kg * (1.0 - 1e-6));
    if vide || plein {
        ranger(d, etat, b);
    }
    if vide {
        let maintenant = etat.calcule_le;
        let _ = crate::actions::jouer_dans(d, etat, &Action::ChargerMinerai, maintenant);
    }
}

fn suivre_consignes(d: &Donnees, etat: &mut EtatBase, batiment: IdBatiment) {
    for (_, id, manque) in a_refaire(d, etat, batiment) {
        let Some(r) = fiche(d, etat, batiment, &id) else {
            continue;
        };
        // Pas plus que les matières du moment : la suivante peut avoir les siennes.
        let possible = faisable(etat, batiment, &r) * r.quantite;
        let quantite = manque.min(possible).floor();
        if quantite < 1.0 {
            continue;
        }
        if let Some(apres) = essayer(d, etat, batiment, &id, quantite as u32, 0.0) {
            *etat = apres;
            return;
        }
    }
}

/// Un atelier attend-il des matières que le reste de la base peut encore apporter ? Alors il regarde l'Entrepôt de temps en
/// temps (h).
pub fn prochain(d: &Donnees, etat: &EtatBase) -> Option<f64> {
    ATELIERS
        .into_iter()
        .filter(|&b| etat.connecte(b))
        .any(|b| {
            let m = machine(etat, b);
            let equipe = equipe(d, etat, b);
            if occupe(etat, b) {
                return equipe && b != IdBatiment::Fonderie && a_vide(d, etat, b);
            }
            !m.suite.is_empty() || equipe && !a_refaire(d, etat, b).is_empty()
        })
        .then_some(d.production.file_ateliers.attente_h)
}

/// La commande en cours n'a plus de matières à l'Entrée.
fn a_vide(d: &Donnees, etat: &EtatBase, batiment: IdBatiment) -> bool {
    if batiment == IdBatiment::Faconneuse {
        return faconneuse::a_vide(etat);
    }
    machine(etat, batiment)
        .recette
        .as_deref()
        .and_then(|id| fiche(d, etat, batiment, id))
        .is_some_and(|r| {
            r.entrees.iter().any(|i| {
                // La Fonderie prend son minerai à l'Entrepôt.
                let mut a = etat.stock(&cle_dans(batiment, &i.objet));
                if batiment == IdBatiment::Fonderie {
                    a += etat.stock(&i.objet);
                }
                a <= i.quantite * 1e-6
            })
        })
}

/// Le Bras remet des matières quand l'Entrée n'a plus de quoi continuer la commande.
fn recharger(d: &Donnees, etat: &mut EtatBase, batiment: IdBatiment) {
    if batiment == IdBatiment::Fonderie || !a_vide(d, etat, batiment) {
        return;
    }
    if batiment == IdBatiment::Faconneuse {
        faconneuse::recharger(d, etat, true);
        return;
    }
    let m = machine(etat, batiment);
    let Some(r) = m.recette.as_deref().and_then(|id| recette(d, batiment, id)) else {
        return;
    };
    let reste = match m.quantite {
        Some(_) => etat.stock(&cle_commande(batiment)) / r.quantite,
        None => f64::INFINITY,
    };
    // Sans matières à l'Entrepôt, la commande attend.
    let _ = charger(d, etat, batiment, r, (reste - EPSILON).ceil().max(1.0));
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::actions::jouer;
    use crate::donnees::donnees;
    use crate::temps;
    use crate::types::Ligue;

    const HEURE: i64 = 3600;

    /// Un Worker avec ses deux ateliers, assez de courant, et de quoi faire.
    pub(crate) fn worker(stocks: &[(&str, f64)]) -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.ligue = Some(Ligue::Worker);
        for b in [IdBatiment::Assembleuse, IdBatiment::Constructeur] {
            if !etat.installes.contains(&b) {
                etat.installes.push(b);
            }
        }
        for (o, q) in stocks {
            etat.ajouter(o, *q);
        }
        etat
    }

    pub(crate) fn lancer_ici(
        etat: &mut EtatBase,
        b: IdBatiment,
        r: &str,
        n: u32,
        ensuite: bool,
    ) -> Result<(), Refus> {
        let t = etat.calcule_le;
        jouer(
            etat,
            &Action::LancerAtelier {
                batiment: b,
                recette: r.into(),
                quantite: n,
                ensuite,
            },
            t,
        )
    }

    /// Un seul geste : le plan, les matières, la commande ; changer de plan rend ce qui ne sert plus.
    #[test]
    fn lancer_charge_et_rend() {
        let mut etat = worker(&[
            ("plaque", 10.0),
            ("cable_b", 20.0),
            ("vis", 20.0),
            ("barre", 40.0),
        ]);
        let a = IdBatiment::Assembleuse;
        lancer_ici(&mut etat, a, "circuit", 8, false).unwrap();
        assert_eq!(etat.stock("assembleuse:plaque"), 2.0);
        assert_eq!(etat.stock("plaque"), 8.0);
        assert_eq!(etat.stock(&cle_commande(a)), 8.0);
        // Pas de quoi en faire un seul : refusé, et rien n'a bougé.
        assert_eq!(
            lancer_ici(&mut etat, a, "faisceau", 4, false),
            Err(Refus::MateriauxInsuffisants)
        );
        assert_eq!(etat.stock("assembleuse:plaque"), 2.0);
        // Un autre plan : les plaques et les câbles reviennent.
        etat.ajouter("fil", 50.0);
        etat.ajouter("composite", 5.0);
        lancer_ici(&mut etat, a, "sac_dos_1", 1, false).unwrap();
        assert_eq!(etat.stock("plaque"), 10.0);
        assert_eq!(etat.stock("cable_b"), 20.0);
    }

    /// La file enchaîne : la deuxième commande se sert de ce que la première a fait ; une commande sans matières laisse
    /// passer la suivante.
    #[test]
    fn la_file_enchaine_les_commandes() {
        let d = donnees();
        let mut etat = worker(&[("plaque", 40.0), ("cable_b", 40.0), ("vis", 80.0)]);
        let a = IdBatiment::Assembleuse;
        lancer_ici(&mut etat, a, "circuit", 4, true).unwrap();
        assert!(
            etat.assembleuse.suite.is_empty(),
            "rien en cours : elle part"
        );
        lancer_ici(&mut etat, a, "faisceau", 4, true).unwrap();
        lancer_ici(&mut etat, a, "circuit", 8, true).unwrap();
        // La même commande grossit celle qui attend (D1613).
        lancer_ici(&mut etat, a, "faisceau", 4, true).unwrap();
        assert_eq!(etat.assembleuse.suite.len(), 2);
        assert_eq!(etat.assembleuse.suite[0].quantite, 8);
        let places = places(d, &etat, a);
        let mut autres = recettes(d, a)
            .iter()
            .filter(|r| r.niveau.is_none() && !["circuit", "faisceau"].contains(&r.id.as_str()));
        while etat.assembleuse.suite.len() < places {
            let r = autres.next().unwrap();
            let _ = lancer_ici(&mut etat, a, &r.id, 4, true);
        }
        let refusee = autres
            .find(|r| permis(d, &etat, a, &r.id, 0).is_ok())
            .unwrap();
        assert_eq!(
            lancer_ici(&mut etat, a, &refusee.id, 4, true),
            Err(Refus::FilePleine)
        );
        lancer_ici(&mut etat, a, "faisceau", 1, true).unwrap();
        temps::avancer(&mut etat, 12 * HEURE);
        assert!((etat.stock("assembleuse:circuit") - 12.0).abs() < 1e-6);
        assert!(etat
            .assembleuse
            .suite
            .iter()
            .all(|c| c.recette != "circuit"));
        jouer(
            &mut etat,
            &Action::RetirerCommande {
                batiment: a,
                rang: 0,
            },
            12 * HEURE,
        )
        .unwrap();
        assert_eq!(etat.assembleuse.suite.len(), places - 2);
    }

    /// D1614 : une commande à court de matières laisse passer la suivante, puis reprend où elle en était.
    #[test]
    fn une_commande_a_court_laisse_passer_la_suivante() {
        let a = IdBatiment::Assembleuse;
        let mut etat = worker(&[("plaque", 1.0), ("cable_b", 40.0), ("vis", 80.0)]);
        lancer_ici(&mut etat, a, "circuit", 8, false).unwrap();
        // Le faisceau n'a pas besoin de plaque.
        let r = recettes(donnees(), a)
            .iter()
            .find(|r| r.id == "faisceau")
            .unwrap();
        for e in &r.entrees {
            etat.ajouter(&e.objet, 40.0);
        }
        lancer_ici(&mut etat, a, "faisceau", 4, true).unwrap();
        temps::avancer(&mut etat, 12 * HEURE);
        assert!((etat.stock("assembleuse:circuit") - 4.0).abs() < 1e-6);
        assert!(etat.stock("assembleuse:faisceau") > 3.99);
        assert_eq!(etat.assembleuse.suite[0].quantite, 4, "le reste attend");
        etat.ajouter("plaque", 1.0);
        attendre(&mut etat, 1);
        assert!((etat.stock("assembleuse:circuit") - 8.0).abs() < 1e-6);
        assert!(etat.assembleuse.suite.is_empty());
    }

    /// D1620 : le minerai manque ; il arrive par petites quantités : la grosse commande n'affame pas celle qui la suit.
    #[test]
    fn une_matiere_rare_se_partage() {
        let f = IdBatiment::Fonderie;
        let mut etat = chaine(&[("ferrite", 40.0)]);
        etat.ajouter("moule_carre", 1.0);
        lancer_ici(&mut etat, f, "lingot_fer", 200, true).unwrap();
        lancer_ici(&mut etat, f, "coulee_carre_fer", 2, true).unwrap();
        for _ in 0..4 {
            attendre(&mut etat, 3);
            etat.ajouter("ferrite", 40.0);
        }
        assert!(etat.stock("coulee_carre_fer") >= 2.0, "{:?}", etat.fonderie);
        assert!(etat.stock("lingot_fer") >= 2.0);
    }

    /// D1614 : avec deux lignes et du CPU, la Façonneuse mène deux commandes de front.
    #[test]
    fn les_lignes_libres_prennent_la_file() {
        let mut etat = chaine(&[("lingot_fer", 400.0)]);
        etat.batiments
            .get_mut(&IdBatiment::Faconneuse)
            .unwrap()
            .niveau = 10;
        etat.commandement.personnel = vec![1; 6];
        lancer_ici(&mut etat, IdBatiment::Faconneuse, "plaque:fer", 60, true).unwrap();
        lancer_ici(&mut etat, IdBatiment::Faconneuse, "barre:fer", 60, true).unwrap();
        // D1623 : la ligne libre s'y met tout de suite, pas au premier changement de l'autre ligne.
        let mut tot = etat.clone();
        let cap = crate::bilan::calculer(&tot).capacite_combustible_kg;
        let biomasse = crate::types::Combustible::Biomasse;
        tot.centrale.stock.insert(biomasse, cap * 0.9);
        let t = tot.calcule_le + 60;
        crate::temps::avancer(&mut tot, t);
        let seconde = tot.faconneuse_paralleles[0].recette.clone().unwrap();
        let reste = tot.stock(&faconneuse::cle_commande_ligne(&seconde));
        assert!(reste > 0.0 && reste < 60.0 - 1e-3, "{seconde} {reste}");
        attendre(&mut etat, 1);
        assert!(etat.faconneuse.suite.is_empty() && etat.lignes_faconneuse.len() == 2);
    }

    /// D1633 : deux lignes se partagent les dernières coulées ; celle qui manquait suffit pour finir les deux commandes.
    #[test]
    fn deux_lignes_se_partagent_une_coulee() {
        let d = donnees();
        let f = IdBatiment::Faconneuse;
        let mut etat = chaine(&[]);
        etat.batiments.get_mut(&f).unwrap().niveau = 10;
        etat.commandement.personnel = vec![1; 6];
        let mut voulu = Vec::new();
        let mut lingots = -1.0;
        for id in ["plaque:fer", "barre:fer"] {
            let r = fiche(d, &etat, f, id).unwrap();
            let q = r.quantite.ceil();
            lancer_ici(&mut etat, f, id, q as u32, true).unwrap();
            lingots += q / r.quantite;
            voulu.push((r.sortie, q));
        }
        etat.ajouter("lingot_fer", lingots);
        attendre(&mut etat, 1);
        let manque: f64 = crate::chaine::attendu(d, &etat)
            .get("lingot_fer")
            .map_or(0.0, |q| q - etat.stock("lingot_fer"));
        assert!(
            (manque - 1.0).abs() < 1e-6,
            "{manque} {:?}",
            etat.faconneuse
        );
        etat.ajouter("lingot_fer", 1.0);
        attendre(&mut etat, 2);
        for (sortie, q) in voulu {
            let fait = etat.stock(&sortie) + etat.stock(&cle_dans(f, &sortie));
            assert!((fait - q).abs() < 1e-6, "{sortie} : {fait} sur {q}");
        }
        assert!(etat.faconneuse.suite.is_empty() && !occupe(&etat, f));
    }

    /// D1612 : avec le Bras chargeur, la Raffinerie traite toute la roche de l'Entrepôt et y range les minerais ; sans lui,
    /// rien ne bouge.
    #[test]
    fn le_bras_recharge_la_raffinerie() {
        for bras in [false, true] {
            let mut etat = worker(&[("roche_brute", 3000.0)]);
            if bras {
                poser_bras(&mut etat, IdBatiment::Raffinerie);
            }
            attendre(&mut etat, 4);
            let (roche, teidite) = (etat.stock("roche_brute"), etat.stock("teidite"));
            if bras {
                assert!(roche < 1.0 && teidite > 100.0, "{roche} {teidite}");
            } else {
                assert_eq!(roche, 3000.0);
            }
        }
    }

    /// Une commande plus grosse que l'Entrée se recharge à l'Entrepôt et va au bout ; ce qui est fini va à l'Entrepôt avec le
    /// Bras chargeur, et reste à la Sortie sans lui.
    #[test]
    fn le_bras_chargeur_range_ce_qui_est_fini() {
        let d = donnees();
        let a = IdBatiment::Assembleuse;
        for bras in [false, true] {
            let mut etat = worker(&[("plaque", 200.0), ("cable_b", 400.0), ("vis", 400.0)]);
            etat.batiments
                .get_mut(&IdBatiment::Entrepot)
                .unwrap()
                .niveau = 20;
            if bras {
                etat.ajouter("bras_chargeur", 1.0);
                jouer(
                    &mut etat,
                    &Action::PoserModule {
                        batiment: a,
                        objet: "bras_chargeur".into(),
                    },
                    0,
                )
                .unwrap();
            }
            lancer_ici(&mut etat, a, "circuit", 400, false).unwrap();
            let charge = etat.stock("assembleuse:plaque");
            assert!(charge < 100.0, "la commande dépasse le stockage : {charge}");
            temps::avancer(&mut etat, 30 * 24 * HEURE);
            let faits = etat.stock("circuit") + etat.stock("assembleuse:circuit");
            assert!((faits - 400.0).abs() < 1e-6, "{faits}");
            let ranges = etat.stock("circuit");
            assert_eq!(ranges > 399.0, bras, "seul le Bras les range : {ranges}");
        }
        assert!(d.objet(&d.production.file_ateliers.bras).is_some());
    }

    /// D1625 : une pièce finie sur une ligne libre part à l'Entrepôt dès qu'on l'y attend, sans attendre la fin de la
    /// grosse commande de la ligne d'à côté.
    #[test]
    fn le_bras_range_ce_qu_on_attend_ailleurs() {
        let mut etat = chaine(&[("lingot_fer", 200.0)]);
        etat.batiments
            .get_mut(&IdBatiment::Faconneuse)
            .unwrap()
            .niveau = 10;
        poser_bras(&mut etat, IdBatiment::Faconneuse);
        etat.ajouter("faconneuse:plaque", 3.0);
        lancer_ici(&mut etat, IdBatiment::Faconneuse, "barre:fer", 600, false).unwrap();
        let t = etat.calcule_le;
        temps::avancer(&mut etat, t + 60);
        assert_eq!(etat.stock("plaque"), 0.0, "rien ne l'attend");
        let raff = IdBatiment::Raffinerie;
        etat.batiments.get_mut(&raff).unwrap().niveau = 5;
        jouer(
            &mut etat,
            &Action::PreparerAmelioration { batiment: raff },
            t + 60,
        )
        .unwrap();
        temps::avancer(&mut etat, t + 120);
        assert!(
            occupe(&etat, IdBatiment::Faconneuse),
            "la grosse commande continue"
        );
        assert!(crate::preparations::mis(&etat, raff, "plaque") > 0.0);
    }

    pub(crate) fn poser_bras(etat: &mut EtatBase, batiment: IdBatiment) {
        etat.ajouter("bras_chargeur", 1.0);
        let t = etat.calcule_le;
        jouer(
            etat,
            &Action::PoserModule {
                batiment,
                objet: "bras_chargeur".into(),
            },
            t,
        )
        .unwrap();
    }

    /// Un Worker avec toute la chaîne, et le carnet de la Façonneuse : barres, câbles bleus.
    pub(crate) fn chaine(stocks: &[(&str, f64)]) -> EtatBase {
        let d = donnees();
        let mut etat = worker(stocks);
        for b in [IdBatiment::Fonderie, IdBatiment::Faconneuse] {
            if !etat.installes.contains(&b) {
                etat.installes.push(b);
            }
            etat.batiments.get_mut(&b).unwrap().niveau = 6;
        }
        for m in ["coupeuse", "coupeuse2", "empileuse", "presse"] {
            etat.ajouter(&format!("machine_{m}"), 4.0);
        }
        etat.ajouter("machine_peinture_bleue", 4.0);
        let montage = faconneuse::exemple("plaques_presse").unwrap();
        faconneuse::sauvegarder_plan(d, &mut etat, &montage).unwrap();
        assert!(etat.lignes_faconneuse.is_empty(), "aucune ligne touchée");
        let montage = faconneuse::exemple("barres_g1").unwrap();
        faconneuse::sauvegarder(d, &mut etat, 0, &montage).unwrap();
        etat
    }

    /// Le temps passe, la Centrale ravitaillée chaque jour.
    pub(crate) fn attendre(etat: &mut EtatBase, jours: i64) {
        for _ in 0..jours {
            let cap = crate::bilan::calculer(etat).capacite_combustible_kg;
            etat.centrale
                .stock
                .insert(crate::types::Combustible::Biomasse, cap * 0.9);
            let t = etat.calcule_le + 24 * HEURE;
            temps::avancer(etat, t);
        }
    }

    /// D1610 : la Fonderie enchaîne les coulées ; une coulée sans minerai laisse passer la suivante.
    #[test]
    fn la_fonderie_a_sa_file() {
        let mut etat = chaine(&[("ferrite", 100.0), ("teidite", 200.0)]);
        let f = IdBatiment::Fonderie;
        lancer_ici(&mut etat, f, "lingot_fer", 2, false).unwrap();
        lancer_ici(&mut etat, f, "lingot_cuivre", 2, true).unwrap();
        lancer_ici(&mut etat, f, "lingot_alliage", 3, true).unwrap();
        assert_eq!(etat.fonderie.suite.len(), 2);
        temps::avancer(&mut etat, 48 * HEURE);
        assert!((etat.stock("lingot_fer") - 2.0).abs() < 1e-6);
        assert!((etat.stock("lingot_alliage") - 3.0).abs() < 1e-6);
        assert_eq!(etat.fonderie.suite.len(), 1, "le cuivre attend son minerai");
        assert_eq!(
            lancer_ici(&mut etat, f, "lingot_cuivre", 1, false),
            Err(Refus::MateriauxInsuffisants)
        );
    }

    /// D1610 : le carnet garde le plan de chaque pièce ; on relance l'une ou l'autre d'un geste, dans le métal voulu.
    #[test]
    fn le_carnet_relance_une_piece() {
        let mut etat = chaine(&[("lingot_fer", 10.0), ("lingot_alliage", 10.0)]);
        let f = IdBatiment::Faconneuse;
        assert_eq!(etat.plans_faconneuse.len(), 2);
        assert_eq!(
            etat.lignes_faconneuse[0].as_ref().unwrap().montage.piece,
            "barre"
        );
        lancer_ici(&mut etat, f, "plaque:alliage", 4, false).unwrap();
        let ligne = etat.lignes_faconneuse[0].as_ref().unwrap();
        assert_eq!(
            (ligne.montage.piece.as_str(), ligne.montage.metal.as_str()),
            ("plaque", "alliage")
        );
        // Deux lingots par plaque.
        assert_eq!(etat.stock("faconneuse:lingot_alliage"), 8.0);
        assert_eq!(etat.stock("lingot_alliage"), 2.0);
        lancer_ici(&mut etat, f, "barre:fer", 6, true).unwrap();
        assert_eq!(
            lancer_ici(&mut etat, f, "vis:fer", 6, true),
            Err(Refus::PlanManquant)
        );
        temps::avancer(&mut etat, 12 * HEURE);
        assert!((etat.stock("faconneuse:plaque") - 4.0).abs() < 1e-6);
        assert!((etat.stock("faconneuse:barre") - 6.0).abs() < 1e-6);
        assert!(etat.faconneuse.suite.is_empty());
    }

    /// D1610 : au niveau 10, une deuxième ligne travaille en même temps ; ses coulées sont chargées à part.
    #[test]
    fn le_carnet_prend_une_ligne_libre() {
        let mut etat = chaine(&[("lingot_fer", 30.0)]);
        let f = IdBatiment::Faconneuse;
        etat.batiments.get_mut(&f).unwrap().niveau = 10;
        lancer_ici(&mut etat, f, "plaque:fer", 4, false).unwrap();
        lancer_ici(&mut etat, f, "barre:fer", 8, false).unwrap();
        assert_eq!(etat.faconneuse_paralleles.len(), 1);
        assert_eq!(etat.stock("faconneuse:lingot_fer"), 12.0);
        temps::avancer(&mut etat, 12 * HEURE);
        assert!((etat.stock("faconneuse:plaque") - 4.0).abs() < 1e-6);
        assert!((etat.stock("faconneuse:barre") - 8.0).abs() < 1e-6);
    }

    /// D1611 : avec le Bras chargeur partout, les consignes font tourner la chaîne : la Fonderie garde des lingots, la
    /// Façonneuse des plaques. Il faut le bras, et la place dans la liste.
    #[test]
    fn les_consignes_font_tourner_la_chaine() {
        let d = donnees();
        let (fonderie, faconneuse) = (IdBatiment::Fonderie, IdBatiment::Faconneuse);
        let mut etat = chaine(&[("ferrite", 3000.0)]);
        etat.batiments
            .get_mut(&IdBatiment::Entrepot)
            .unwrap()
            .niveau = 20;
        let garder = |etat: &mut EtatBase, batiment, recette: &str, stock| {
            let t = etat.calcule_le;
            jouer(
                etat,
                &Action::GarderEnStock {
                    batiment,
                    recette: recette.into(),
                    stock,
                },
                t,
            )
        };
        assert_eq!(
            garder(&mut etat, fonderie, "lingot_fer", 10),
            Err(Refus::ModuleRequis)
        );
        poser_bras(&mut etat, fonderie);
        poser_bras(&mut etat, faconneuse);
        garder(&mut etat, fonderie, "lingot_fer", 10).unwrap();
        garder(&mut etat, faconneuse, "plaque:fer", 20).unwrap();
        attendre(&mut etat, 4);
        let plaques = etat.stock("plaque");
        // Elle avance seule, et s'arrête à ce qu'on lui demande.
        assert!((5.0..=20.0).contains(&plaques), "{plaques}");
        attendre(&mut etat, 6);
        let plaques = etat.stock("plaque");
        assert!((10.0..=20.0).contains(&plaques), "{plaques}");
        // On se sert : l'atelier refait.
        etat.ajouter("plaque", -plaques);
        attendre(&mut etat, 6);
        assert!(etat.stock("plaque") >= 10.0);
        // Zéro : la consigne disparaît.
        garder(&mut etat, faconneuse, "plaque:fer", 0).unwrap();
        assert!(etat.faconneuse.consignes.is_empty());
        let max = places_consignes(d, &etat, fonderie);
        for r in &d.production.fonderie.recettes {
            let _ = garder(&mut etat, fonderie, &r.id, 1);
        }
        assert!(etat.fonderie.consignes.len() <= max);
    }
}
