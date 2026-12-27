//! D1613 : la commande en chaîne. Pour un produit voulu, ce que chaque atelier doit préparer, de la coulée au dernier
//! assemblage, et tout passe en file d'un seul geste (Preda : « minimiser les clics »).
//!
//! - Le compte part de ce que la base a déjà (l'Entrepôt, les Sorties) et de ce qui est promis : les commandes en cours et
//!   en attente rapportent ce qu'elles feront, et retiennent ce qu'elles prendront.
//! - Une pièce sans plan au carnet se monte d'abord : la chaîne le dit et ne part pas.
//! - Une matière que la base ne sait pas faire (un minerai, un métal rare) est dite aussi ; la chaîne part quand même, et
//!   ses commandes attendent.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::ateliers::{self, ATELIERS};
use crate::donnees::{Donnees, Ingredient, RecetteFaconneuse};
use crate::etat::{cle_dans, EtatBase};
use crate::stockage;
use crate::types::IdBatiment;

/// Une commande de la chaîne.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtapeChaine {
    pub batiment: IdBatiment,
    pub recette: String,
    pub sortie: String,
    pub quantite: u32,
}

/// Ce qu'il faut préparer pour une commande.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Chaine {
    /// Les commandes à passer, les matières avant ce qui s'en sert ; la dernière est celle qu'on a demandée.
    pub etapes: Vec<EtapeChaine>,
    /// Ce que la base ne fabrique pas et qui manque.
    pub matieres: Vec<Ingredient>,
    /// Les pièces de la Façonneuse à monter d'abord (pas de plan au carnet, ou des machines manquantes).
    pub a_monter: Vec<String>,
    /// D1619 : ce qu'une compagnie vend tout fait, et qui éviterait de monter ces pièces.
    pub a_acheter: Vec<Ingredient>,
    /// Les ateliers dont la file est pleine.
    pub files_pleines: Vec<IdBatiment>,
    /// Les ateliers sans Bras chargeur dont une autre étape attend ce qu'ils font : leur Sortie est à ranger à la main.
    pub sans_bras: Vec<IdBatiment>,
}

const DECHETS: &str = "scories";

struct Calcul<'a> {
    d: &'a Donnees,
    etat: &'a EtatBase,
    dispo: BTreeMap<String, f64>,
    pile: Vec<String>,
    /// La voie choisie pour chaque objet : une seule par chaîne (un métal, un minerai), pour ne pas remplir les files.
    voies: BTreeMap<String, Voie>,
    /// Compter aussi les pièces que la base saurait monter sans les avoir encore au carnet.
    montables: bool,
    chaine: Chaine,
}

/// Comment la base fait un objet. `Err` : une pièce à monter d'abord ; `None` : elle ne le fait pas.
type Voie = Result<Option<(IdBatiment, RecetteFaconneuse)>, ()>;

/// Les assemblages qu'il faut pour `quantite` objets.
fn lots(r: &RecetteFaconneuse, quantite: f64) -> f64 {
    (quantite / r.quantite - 1e-6).ceil().max(1.0)
}

/// Ce que la base a et aura : l'Entrepôt, les Sorties, et les commandes en cours ou en attente (ce qu'elles donneront,
/// moins ce qu'elles prendront encore).
pub fn disponible(d: &Donnees, etat: &EtatBase) -> BTreeMap<String, f64> {
    let mut dispo: BTreeMap<String, f64> = etat
        .entrepot
        .iter()
        .filter(|(o, _)| !o.contains(':'))
        .map(|(o, q)| (o.clone(), *q))
        .collect();
    for b in ATELIERS.into_iter().chain([IdBatiment::Raffinerie]) {
        if let Some(s) = stockage::stockage(d, etat, b).and_then(|s| s.sortie) {
            for (objet, q) in s.contenu {
                *dispo.entry(objet).or_default() += q;
            }
        }
    }
    for b in ATELIERS {
        for (r, quantite, _) in ateliers::promises(d, etat, b) {
            *dispo.entry(r.sortie.clone()).or_default() += quantite;
        }
    }
    for (objet, q) in attendu(d, etat) {
        *dispo.entry(objet).or_default() -= q;
    }
    dispo
}

/// Ce que les commandes en cours et en attente prendront encore à l'Entrepôt, et les améliorations qu'il prépare (D1625).
pub(crate) fn attendu(d: &Donnees, etat: &EtatBase) -> BTreeMap<String, f64> {
    let mut pris = attendu_des_ateliers(d, etat);
    for (objet, q) in crate::preparations::attendu(d, etat) {
        *pris.entry(objet).or_default() += q;
    }
    pris
}

/// Ce que les seules commandes des ateliers prendront encore à l'Entrepôt.
pub(crate) fn attendu_des_ateliers(d: &Donnees, etat: &EtatBase) -> BTreeMap<String, f64> {
    // Les lignes de la Façonneuse se partagent leurs coulées.
    let mut pris = crate::faconneuse::coulees_attendues(etat);
    for b in ATELIERS {
        for (r, quantite, en_cours) in ateliers::promises(d, etat, b) {
            if b == IdBatiment::Faconneuse && en_cours {
                continue;
            }
            for e in &r.entrees {
                let encore = if !en_cours && quantite.fract() > 1e-6 {
                    // La fin d'une commande interrompue.
                    quantite / r.quantite
                } else if !en_cours {
                    lots(&r, quantite)
                } else {
                    // Un lot entamé a déjà ses matières : seuls comptent les lots qui ne sont pas encore à l'Entrée.
                    let reste =
                        quantite / r.quantite - etat.stock(&cle_dans(b, &e.objet)) / e.quantite;
                    if b == IdBatiment::Fonderie {
                        // Elle prend son minerai à l'Entrepôt au fur et à mesure (D1148).
                        reste
                    } else {
                        (reste - 1e-6).ceil()
                    }
                };
                *pris.entry(e.objet.clone()).or_default() += encore.max(0.0) * e.quantite;
            }
        }
    }
    pris
}

/// D1617 : ce que l'écran de vente laisse à l'Entrepôt : ce que les ateliers prendront encore, ce que les compagnies ont
/// commandé, et ce que le colon garde en stock (l'atelier le referait).
pub fn reserve(d: &Donnees, etat: &EtatBase) -> BTreeMap<String, f64> {
    let mut garde = attendu(d, etat);
    for c in etat.commandes_jour.liste.iter().filter(|c| !c.livree) {
        *garde.entry(c.objet.clone()).or_default() += f64::from(c.quantite);
    }
    for b in ATELIERS
        .into_iter()
        .filter(|b| ateliers::equipe(d, etat, *b))
    {
        for (sortie, stock) in ateliers::gardes(d, etat, b) {
            *garde.entry(sortie).or_default() += stock;
        }
    }
    garde.retain(|_, q| *q > 1e-6);
    garde
}

impl Calcul<'_> {
    fn a(&self, objet: &str) -> f64 {
        self.dispo.get(objet).copied().unwrap_or(0.0).max(0.0)
    }

    /// Une refonte (débris, ferraille) : sa matière ne vient pas de la roche, la base n'en refera pas.
    fn refonte(&self, b: IdBatiment, r: &RecetteFaconneuse) -> bool {
        let roches = &self.d.roches.roches;
        b == IdBatiment::Fonderie
            && !r.entrees.iter().any(|e| {
                let mut sorties = roches.iter().flat_map(|x| &x.sorties);
                sorties.any(|s| s.objet == e.objet)
            })
    }

    /// La recette qui fait `quantite` de cet objet dans la base. `Err` : une pièce à monter d'abord.
    fn voie(&self, objet: &str, quantite: f64) -> Voie {
        let (d, etat) = (self.d, self.etat);
        for b in ATELIERS {
            if !etat.connecte(b) {
                continue;
            }
            let ids: Vec<String> = match b {
                IdBatiment::Fonderie => d
                    .production
                    .fonderie
                    .recettes
                    .iter()
                    .filter(|r| r.sortie == objet)
                    .map(|r| r.id.clone())
                    .collect(),
                IdBatiment::Faconneuse => {
                    let piece = d.faconneuse_lignes.piece.iter().find(|p| p.id == objet);
                    piece.map_or(Vec::new(), |p| {
                        p.metaux.iter().map(|m| format!("{objet}:{m}")).collect()
                    })
                }
                _ => ateliers::recettes(d, b)
                    .iter()
                    .filter(|r| r.sortie == objet)
                    .map(|r| r.id.clone())
                    .collect(),
            };
            if ids.is_empty() {
                continue;
            }
            // Plusieurs métaux, ou plusieurs minerais pour la même coulée : celui dont la base a le plus.
            let meilleure = ids
                .iter()
                .filter(|id| ateliers::permis(d, etat, b, id, etat.calcule_le).is_ok())
                .filter_map(|id| ateliers::fiche(d, etat, b, id))
                .map(|r| (self.reserve(b, &r), r))
                // Une refonte ne sert que si elle suffit.
                .filter(|(n, r)| !self.refonte(b, r) || n * r.quantite >= quantite)
                .reduce(|x, y| if y.0 > x.0 + 1e-9 { y } else { x });
            match meilleure {
                Some((_, r)) => return Ok(Some((b, r))),
                None if b == IdBatiment::Faconneuse => {
                    let piece = d.faconneuse_lignes.piece(objet).filter(|_| self.montables);
                    let r = piece.and_then(|p| {
                        crate::faconneuse::fiches_piece(d, etat, p)
                            .into_iter()
                            .next()
                    });
                    return r.map(|r| Some((b, r))).ok_or(());
                }
                None => {}
            }
        }
        Ok(None)
    }

    /// Combien d'assemblages de cette recette la base peut nourrir ; à la Façonneuse, le minerai compte avec les coulées.
    fn reserve(&self, b: IdBatiment, r: &RecetteFaconneuse) -> f64 {
        r.entrees
            .iter()
            .map(|e| {
                let mut a = self.a(&e.objet);
                if b == IdBatiment::Faconneuse {
                    let f = &self.d.production.fonderie;
                    a += f
                        .recettes
                        .iter()
                        .filter(|c| c.sortie == e.objet)
                        .map(|c| self.a(&c.entree) / f.kg(c))
                        .sum::<f64>();
                }
                a / e.quantite
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// Prend `quantite` de cet objet à la base, et fait faire ce qui manque. `true` : une pièce sans plan le bloque, et rien ne
    /// s'achète pour s'en passer.
    fn besoin(&mut self, objet: &str, quantite: f64) -> bool {
        let pris = self.a(objet).min(quantite);
        if pris > 0.0 {
            *self.dispo.entry(objet.to_string()).or_default() -= pris;
        }
        let manque = quantite - pris;
        if manque <= 1e-6 {
            return false;
        }
        let voie = if self.pile.iter().any(|o| o == objet) {
            Ok(None)
        } else {
            match self.voies.get(objet) {
                Some(v) => v.clone(),
                None => {
                    let v = self.voie(objet, manque);
                    let refonte = matches!(&v, Ok(Some((b, r))) if self.refonte(*b, r));
                    if !refonte {
                        self.voies.insert(objet.to_string(), v.clone());
                    }
                    v
                }
            }
        };
        let bloque = match voie {
            Ok(Some((b, r))) => {
                self.pile.push(objet.to_string());
                let (fait, bloque) = self.commander(b, &r, manque);
                self.pile.pop();
                *self.dispo.entry(objet.to_string()).or_default() += fait - manque;
                bloque
            }
            Ok(None) => {
                compter(&mut self.chaine.matieres, objet, manque);
                false
            }
            Err(()) => {
                if !self.chaine.a_monter.iter().any(|p| p == objet) {
                    self.chaine.a_monter.push(objet.to_string());
                }
                true
            }
        };
        let mut vendus = self.d.metropole.articles.iter();
        if bloque && vendus.any(|a| a.objet == objet && a.achat.is_some()) {
            compter(&mut self.chaine.a_acheter, objet, manque.ceil());
            return false;
        }
        bloque
    }

    /// Les matières d'une commande, puis la commande. Rend ce qu'elle donnera, et si une pièce sans plan la bloque.
    fn commander(&mut self, b: IdBatiment, r: &RecetteFaconneuse, quantite: f64) -> (f64, bool) {
        let n = lots(r, quantite);
        let mut bloque = false;
        for e in &r.entrees {
            bloque |= self.besoin(&e.objet, n * e.quantite);
        }
        // Une coulée peut donner un nombre de pièces à virgule : on commande à la pièce.
        let fait = if b == IdBatiment::Faconneuse {
            quantite.ceil()
        } else {
            n * r.quantite
        };
        let deja = self
            .chaine
            .etapes
            .iter_mut()
            .find(|e| e.batiment == b && e.recette == r.id);
        match deja {
            Some(e) => e.quantite += fait as u32,
            None => self.chaine.etapes.push(EtapeChaine {
                batiment: b,
                recette: r.id.clone(),
                sortie: r.sortie.clone(),
                quantite: fait as u32,
            }),
        }
        (fait, bloque)
    }
}

fn compter(liste: &mut Vec<Ingredient>, objet: &str, quantite: f64) {
    match liste.iter_mut().find(|m| m.objet == objet) {
        Some(m) => m.quantite += quantite,
        None => liste.push(Ingredient {
            objet: objet.to_string(),
            quantite,
        }),
    }
}

/// Ce qu'il faut préparer pour cette commande, avec ce que la base a et ce qui est déjà commandé.
pub fn prevoir(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    id: &str,
    quantite: u32,
) -> Result<Chaine, Refus> {
    if !ATELIERS.contains(&batiment) || !etat.connecte(batiment) {
        return Err(Refus::DemandeInvalide);
    }
    if quantite == 0 || quantite > 1_000_000 {
        return Err(Refus::QuantiteInvalide);
    }
    ateliers::permis(d, etat, batiment, id, etat.calcule_le)?;
    let r = ateliers::fiche(d, etat, batiment, id).ok_or(Refus::RecetteInconnue)?;
    let mut c = Calcul {
        d,
        etat,
        dispo: disponible(d, etat),
        pile: vec![r.sortie.clone()],
        voies: BTreeMap::new(),
        montables: false,
        chaine: Chaine::default(),
    };
    c.commander(batiment, &r, f64::from(quantite));
    let mut chaine = c.chaine;
    for b in ATELIERS {
        let ici: Vec<&EtapeChaine> = chaine.etapes.iter().filter(|e| e.batiment == b).collect();
        if ici.is_empty() {
            continue;
        }
        if !ateliers::file_accepte(d, etat, b, ici.iter().map(|e| e.recette.as_str())) {
            chaine.files_pleines.push(b);
        }
        // La Fonderie range elle-même ses coulées à l'Entrepôt.
        let sert = |sortie: &str| {
            chaine.etapes.iter().any(|e| {
                ateliers::fiche(d, etat, e.batiment, &e.recette)
                    .is_some_and(|r| r.entrees.iter().any(|x| x.objet == sortie))
            })
        };
        if b != IdBatiment::Fonderie
            && !ateliers::equipe(d, etat, b)
            && ici.iter().any(|e| sert(&e.sortie))
        {
            chaine.sans_bras.push(b);
        }
    }
    Ok(chaine)
}

/// Les kilos de roche brute que demandent `lots` assemblages, tout fait dans la base : la roche donne ses minerais dans des parts
/// fixes, c'est le plus rare qui compte (sauf les déchets : la Fonderie en rend aussi, une base en a toujours). `None` : une pièce que la base ne
/// saurait pas monter, ou une matière que la roche ne donne pas.
pub fn roche_kg(
    d: &Donnees,
    etat: &EtatBase,
    b: IdBatiment,
    r: &RecetteFaconneuse,
    lots: f64,
) -> Option<f64> {
    let pris = minerais_pris(d, etat, b, r, lots)?;
    Some(
        pris.values()
            .map(|(kg, part)| kg / part)
            .fold(0.0, f64::max),
    )
}

/// Les minerais que prennent `lots` assemblages (sans les déchets), chacun avec sa part dans la roche ; `None` comme pour
/// [`roche_kg`].
pub fn minerais_pris(
    d: &Donnees,
    etat: &EtatBase,
    b: IdBatiment,
    r: &RecetteFaconneuse,
    lots: f64,
) -> Option<BTreeMap<String, (f64, f64)>> {
    const TAS: f64 = 1e9;
    let mut parts: BTreeMap<String, f64> = BTreeMap::new();
    for roche in d.roches.roches.iter().filter(|x| x.sous_sol > 0.0) {
        for s in &roche.sorties {
            *parts.entry(s.objet.clone()).or_default() += s.part;
        }
    }
    let mut c = Calcul {
        d,
        etat,
        dispo: parts.iter().map(|(o, p)| (o.clone(), p * TAS)).collect(),
        pile: vec![r.sortie.clone()],
        voies: BTreeMap::new(),
        montables: true,
        chaine: Chaine::default(),
    };
    c.commander(b, r, lots * r.quantite);
    if !c.chaine.matieres.is_empty() || !c.chaine.a_monter.is_empty() {
        return None;
    }
    let pris = parts
        .iter()
        .filter(|(o, _)| *o != DECHETS)
        .map(|(o, p)| (o.clone(), (p * TAS - c.a(o), *p)));
    Some(pris.collect())
}

/// Passe toutes les commandes de la chaîne, dans l'ordre.
pub fn lancer(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    id: &str,
    quantite: u32,
    maintenant: i64,
) -> Result<(), Refus> {
    let chaine = prevoir(d, etat, batiment, id, quantite)?;
    if !chaine.a_monter.is_empty() {
        return Err(Refus::PlanManquant);
    }
    if !chaine.files_pleines.is_empty() {
        return Err(Refus::FilePleine);
    }
    for e in &chaine.etapes {
        ateliers::lancer_etape(d, etat, e.batiment, &e.recette, e.quantite, maintenant)?;
    }
    Ok(())
}

/// D1618 : ce que des commandes attendent et que plus rien ne prépare : des pièces promises sont parties ailleurs (livrées,
/// vendues, posées sur un chantier), ou leur commande a été arrêtée. Les étapes sont ce qu'il faut refaire ; une matière que
/// la base n'a plus n'y est pas, elle viendra de la roche.
pub fn a_refaire(d: &Donnees, etat: &EtatBase) -> Chaine {
    let mut dispo = disponible(d, etat);
    let manques: Vec<(String, f64)> = dispo
        .iter_mut()
        .filter(|(_, q)| **q < -1e-6)
        .map(|(o, q)| (o.clone(), -std::mem::take(q)))
        .collect();
    let mut c = Calcul {
        d,
        etat,
        dispo,
        pile: Vec::new(),
        voies: BTreeMap::new(),
        montables: false,
        chaine: Chaine::default(),
    };
    for (objet, q) in manques {
        c.besoin(&objet, q);
    }
    c.chaine
}

/// D1618 : parmi ce qu'il faut refaire, ce que cet atelier attend lui-même.
pub fn attendu_par(d: &Donnees, etat: &EtatBase, batiment: IdBatiment) -> Vec<Ingredient> {
    let entrees: Vec<Ingredient> = ateliers::promises(d, etat, batiment)
        .into_iter()
        .flat_map(|(r, _, _)| r.entrees)
        .collect();
    // Une réserve qui se refait toute seule (D1611) et qui suffit à un assemblage les prépare déjà.
    let seuil = d.production.file_ateliers.consigne_pct / 100.0;
    let tenu = |objet: &str| {
        let lot = entrees
            .iter()
            .filter(|e| e.objet == objet)
            .fold(0.0, |m: f64, e| m.max(e.quantite));
        ATELIERS
            .into_iter()
            .filter(|b| ateliers::equipe(d, etat, *b))
            .flat_map(|b| ateliers::gardes(d, etat, b))
            .any(|(sortie, stock)| sortie == objet && stock * seuil >= lot)
    };
    let refaire = a_refaire(d, etat).etapes;
    refaire
        .into_iter()
        .filter(|e| entrees.iter().any(|x| x.objet == e.sortie) && !tenu(&e.sortie))
        .map(|e| Ingredient {
            objet: e.sortie,
            quantite: f64::from(e.quantite),
        })
        .collect()
}

/// D1618 : refait ce que des commandes attendent et que plus rien ne prépare.
pub fn completer(d: &Donnees, etat: &mut EtatBase, maintenant: i64) -> Result<(), Refus> {
    let etapes = a_refaire(d, etat).etapes;
    if etapes.is_empty() {
        return Err(Refus::DemandeInvalide);
    }
    for b in ATELIERS {
        let ici = etapes.iter().filter(|e| e.batiment == b);
        if !ateliers::file_accepte(d, etat, b, ici.map(|e| e.recette.as_str())) {
            return Err(Refus::FilePleine);
        }
    }
    for e in &etapes {
        ateliers::lancer_etape(d, etat, e.batiment, &e.recette, e.quantite, maintenant)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
