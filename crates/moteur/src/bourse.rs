//! La Bourse des Traders (D983 ; Preda, 14/12, N4 : « un bâtiment Bourse qui permet de suivre le cours de chaque
//! action d'entreprise de la Métropole, d'acheter et vendre ; il y a un genre de S&NP 500 des entreprises de Teide,
//! pareil pour les autres planètes »).
//!
//! D1850 (Preda, 24/12) : le métier du Trader. Chaque compagnie a une action sur chaque planète, dans la monnaie de
//! celle-ci, à un cours un peu différent ([`crate::cotations`]). Le Trader achète là où elle est basse, la fait passer
//! sur une autre planète (le temps d'un saut) ou attend qu'elle remonte, et choisit quand changer sa monnaie. Son
//! ordre pèse sur son propre cours ; son portefeuille est plafonné par le niveau de sa Bourse. La voie facile : garder
//! ses actions, qui versent un dividende chaque jour.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, PLANETES_OUVERTES};
use crate::etat::EtatBase;
use crate::locales::{self, ReglesLocales, Tension};
use crate::types::IdBatiment;

const JOUR_S: i64 = 86_400;

/// Une compagnie cotée et son prix de référence (par action, dans la monnaie de chaque planète).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Cotee {
    pub id: String,
    pub prix: f64,
    /// Combien elle bouge, à côté des autres (1 : comme la moyenne).
    pub vivacite: f64,
    /// Ce qu'une action gardée 24 h verse, en % du prix de référence.
    pub dividende_pct: f64,
    /// D1853 : sa règle à elle, que les Traders ont à deviner, et la compagnie qu'elle regarde.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub caractere: Option<Caractere>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub regarde: Option<String>,
}

/// D1853 (Preda, 24/12, d'après les règles d'un autre jeu) : ce qui fait monter une compagnie d'une séance à l'autre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Caractere {
    /// Monte quand les Traders la vendent, baisse quand ils l'achètent.
    Contraire,
    /// Fait ce que la compagnie qu'elle regarde a fait à la séance d'avant.
    Suiveuse,
    /// Monte si les Traders y ont mis ni trop, ni trop peu de leur argent.
    Mesure,
    /// Monte si les Traders ont plus d'elle que de la compagnie qu'elle regarde.
    Rivale,
    /// Monte quand des colons ont semé le désordre, baisse quand tout est calme.
    Desordre,
    /// Monte quand la plupart des autres viennent de monter, baisse quand elles viennent de baisser.
    Tendance,
    /// La même courbe chaque semaine, quoi que fassent les Traders.
    Semaine,
}

/// D1854 : ce qu'un genre de fait peut faire à la Bourse : au plus une de ces suites, tirée au hasard (parfois aucune).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FaitBourse {
    pub famille: String,
    pub suites: Vec<SuiteBourse>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct SuiteBourse {
    pub compagnie: String,
    pub hausse: bool,
    pub chance: f64,
}

/// Les règles de la Bourse. PROVISOIRE (Q-K182) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBourse {
    /// D1850 : le temps entre deux cloches, en secondes réelles.
    #[ts(type = "number")]
    pub cloche_s: i64,
    /// L'écart habituel (en %) de la valeur commune d'une compagnie, et le temps (heures) où il perd sa moitié.
    pub commun_pct: f64,
    pub commun_demi_h: f64,
    /// L'écart habituel d'une planète avec les autres, et le temps où il perd sa moitié.
    pub ecart_pct: f64,
    pub ecart_demi_h: f64,
    /// Les nouvelles : combien par jour et par planète, leur effet (en %), la part qui passe tout de suite, le temps où
    /// le reste perd sa moitié, celui où l'effet s'oublie, et le nombre de sujets écrits par compagnie et par sens.
    pub nouvelles_jour: f64,
    pub nouvelle_pct: f64,
    pub nouvelle_forte_pct: f64,
    pub nouvelle_choc: f64,
    pub nouvelle_demi_h: f64,
    pub nouvelle_oubli_h: f64,
    pub sujets: usize,
    /// D1852 : le même genre de fait sur la même planète ne compte pas deux fois en tant d'heures ; D1854 : son effet (en
    /// %), tiré entre ces deux bornes.
    pub fait_repos_h: f64,
    /// D1854 : une compagnie qu'un fait vient de toucher sur une planète n'en ressent pas d'autre avant tant d'heures.
    pub fait_compagnie_repos_h: f64,
    pub fait_min_pct: f64,
    pub fait_max_pct: f64,
    #[serde(rename = "fait")]
    pub faits: Vec<FaitBourse>,
    /// D1853 : la durée d'une séance (heures) ; l'effet d'un caractère à chaque séance (en %), la part des séances où il
    /// joue, le temps où son effet s'oublie ; la courbe de la semaine ; la chance qu'une séance s'ouvre sur une rumeur.
    pub seance_h: f64,
    pub caractere_pct: f64,
    pub caractere_chance: f64,
    pub caractere_oubli_h: f64,
    /// Au plus, tout ce qu'un caractère fait à sa compagnie, même s'il joue des jours de suite dans le même sens (en %).
    pub caractere_max_pct: f64,
    pub semaine_pct: f64,
    pub rumeur_chance: f64,
    /// Un ordre de `poids_tx` (au prix de référence) déplace le cours de 100 % pour son auteur ; ce poids perd sa moitié
    /// en `poids_demi_h` heures. Tous les Traders ensemble ressentent `poids_commun` de ce que pèsent les ordres.
    pub poids_tx: f64,
    /// En plus par niveau de la Bourse : ses ordres passent mieux.
    pub poids_par_niveau_tx: f64,
    pub poids_demi_h: f64,
    pub poids_commun: f64,
    /// Ce que coûte le passage d'actions vers une autre planète, en % de leur valeur.
    pub passage_pct: f64,
    /// Le portefeuille permis, au prix de référence : une base, plus tant par niveau de la Bourse, et la moitié passé
    /// `plafond_niveau_plein`.
    pub plafond_base_tx: f64,
    pub plafond_par_niveau_tx: f64,
    pub plafond_niveau_plein: u32,
    /// Les ordres en attente permis : une base, plus un tous les tant de niveaux.
    pub ordres_base: u32,
    pub ordres_tous_les: u32,
    /// D996 : les gestes gardés dans l'historique de la Bourse.
    #[serde(default = "historique_max")]
    pub historique_max: usize,
    /// Les frais d'un achat ou d'une vente avec une Bourse au niveau 0, en %.
    pub frais_pct: f64,
    /// En moins par niveau de la Bourse.
    pub frais_par_niveau: f64,
    /// Jamais moins.
    pub frais_min_pct: f64,
    #[serde(rename = "compagnie")]
    pub compagnies: Vec<Cotee>,
    /// D1856 : le fonds « S&NP » et les petites compagnies des Métropoles.
    pub fonds: Fonds,
    pub locales: ReglesLocales,
}

/// D1856 (Preda, 24/12 : « il faudrait aussi un genre de S&P 500 ») : une action du S&NP d'une planète, faite d'une part égale
/// de chaque grande compagnie. La voie facile : un seul achat, un cours calme, un dividende plus maigre que les meilleures.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Fonds {
    pub prix: f64,
    pub dividende_pct: f64,
}

/// L'identifiant du fonds, à la place d'une compagnie.
pub const FONDS: &str = "snp";

fn historique_max() -> usize {
    200
}

/// D996 : la sorte d'un geste à la Bourse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum GenreGeste {
    Achat,
    Vente,
    /// Une offre de prêt mise chez Floresance (le montant quitte la base).
    PretOffert,
    /// Une offre reprise avant que personne ne la prenne.
    PretRetire,
    /// Ce que les emprunteurs ont remboursé, versé au Trader.
    Remboursement,
    /// Un change fait à la Bourse.
    Change,
    /// D1850 : des actions envoyées sur une autre planète (ce qui est payé : les frais du passage).
    Passage,
    /// D1850 : les dividendes d'une planète, une fois par jour.
    Dividende,
    /// D1856 : une petite compagnie rachetée, ou en faillite : ses actions sont payées d'office.
    Rachat,
    Faillite,
    /// D1865 : sa part du gain d'un colon qui lui a confié son argent.
    Placement,
}

/// D996 (Preda : « un historique des actions entreprises » ; réponse : ses ordres et ses autres gestes de Trader) :
/// un geste à la Bourse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GesteBourse {
    #[ts(type = "number")]
    pub le: i64,
    pub genre: GenreGeste,
    /// La planète de l'action ; pour un change, la monnaie donnée.
    #[serde(default)]
    pub planete: String,
    /// La compagnie ; pour un change, la monnaie reçue ; pour un passage, « compagnie:planète d'arrivée ».
    #[serde(default)]
    pub compagnie: String,
    /// Le nombre d'actions ; pour un change, ce qui a été reçu.
    #[serde(default)]
    pub nombre: f64,
    /// Le cours d'une action au moment de l'ordre.
    #[serde(default)]
    pub prix: f64,
    /// Ce qui est payé (achat, prêt offert, change) ou reçu (vente, prêt repris, remboursement), en TX de la planète
    /// (ou dans la monnaie donnée, pour un change).
    #[ts(type = "number")]
    pub montant_tx: i64,
    #[serde(default)]
    #[ts(type = "number")]
    pub frais_tx: i64,
    /// Une vente : ce qu'elle rapporte de plus (ou de moins) que le prix payé pour ces actions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub gain_tx: Option<i64>,
    /// Une offre de prêt : son taux et sa durée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub taux_pct: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub jours: Option<u32>,
}

impl GesteBourse {
    pub fn simple(le: i64, genre: GenreGeste, montant_tx: i64) -> Self {
        GesteBourse {
            le,
            genre,
            planete: String::new(),
            compagnie: String::new(),
            nombre: 0.0,
            prix: 0.0,
            montant_tx,
            frais_tx: 0,
            gain_tx: None,
            taux_pct: None,
            jours: None,
        }
    }
}

/// Note un geste à l'historique de la Bourse (le plus récent à la fin), qui n'en garde que les derniers.
pub fn noter(d: &Donnees, etat: &mut EtatBase, geste: GesteBourse) {
    etat.historique_bourse.push(geste);
    let max = d.ligues.bourse.historique_max.max(1);
    if etat.historique_bourse.len() > max {
        let trop = etat.historique_bourse.len() - max;
        etat.historique_bourse.drain(..trop);
    }
}

/// Les actions qu'un colon a d'une compagnie sur une planète, et ce qu'elles lui ont coûté.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Position {
    pub nombre: u32,
    /// Le prix payé pour celles qu'il garde (frais compris), en TX.
    pub cout_tx: f64,
}

/// D1850 : des actions en route vers une autre planète ; elles ne se vendent pas et ne versent rien d'ici là.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Passage {
    pub planete: String,
    pub vers: String,
    pub compagnie: String,
    pub nombre: u32,
    /// Ce qu'elles ont coûté, déjà dans la monnaie d'arrivée.
    pub cout_tx: f64,
    #[ts(type = "number")]
    pub arrivee: i64,
}

/// D1851 : un ordre en attente de son prix. Le serveur le passe à la cloche, même en l'absence du colon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OrdreBourse {
    pub numero: u32,
    /// Vrai : acheter dès que le cours descend à `limite` ; faux : vendre dès qu'il y monte.
    pub achat: bool,
    pub planete: String,
    pub compagnie: String,
    pub nombre: u32,
    pub limite: f64,
    /// D1858 : vendre pour se protéger, dès que le cours descend à `limite`.
    #[serde(default)]
    pub protege: bool,
}

/// D1858 : une vente posée au moins 1 % sous le cours protège ; plus haut, elle attend une hausse.
const PROTEGE: f64 = 0.99;

/// Ce que les ordres d'un colon pèsent encore sur son propre cours (logarithme), à l'instant `le`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Poids {
    pub poids: f64,
    #[ts(type = "number")]
    pub le: i64,
}

pub use crate::cotations::cle;

/// Le prix de référence d'une action (None : compagnie non cotée).
fn reference(d: &Donnees, compagnie: &str) -> Option<f64> {
    let r = &d.ligues.bourse;
    if compagnie == FONDS {
        return Some(r.fonds.prix);
    }
    if locales::ville(compagnie).is_some() {
        return Some(r.locales.prix);
    }
    let c = r.compagnies.iter();
    c.clone().find(|c| c.id == compagnie).map(|c| c.prix)
}

/// Les actions dont une action est faite, chacune pour quelle part : elle-même, sauf pour le fonds.
fn parts<'a>(d: &'a Donnees, compagnie: &'a str) -> (Vec<&'a str>, f64) {
    if compagnie != FONDS {
        return (vec![compagnie], 1.0);
    }
    let toutes = d.ligues.bourse.compagnies.iter();
    let ids: Vec<&str> = toutes.map(|c| c.id.as_str()).collect();
    let part = 1.0 / ids.len().max(1) as f64;
    (ids, part)
}

/// La profondeur du marché d'une action, à côté d'une grande compagnie (1).
fn etroitesse(d: &Donnees, compagnie: &str) -> f64 {
    match locales::ville(compagnie) {
        Some(_) => d.ligues.bourse.locales.profondeur,
        None => 1.0,
    }
}

fn cote(etat: &EtatBase, cle: &str) -> f64 {
    etat.marche.cotes.get(cle).copied().unwrap_or(1.0)
}

/// Ce que pèsent encore les ordres de ce colon sur cette action.
fn poids_propre(d: &Donnees, etat: &EtatBase, cle: &str, instant: i64) -> f64 {
    etat.poids_bourse.get(cle).map_or(0.0, |p| {
        let heures = (instant - p.le).max(0) as f64 / 3600.0;
        p.poids * libm::pow(0.5, heures / d.ligues.bourse.poids_demi_h)
    })
}

/// Une action ne tombe jamais plus bas que cette part de sa référence.
const COTE_MIN: f64 = 0.05;

/// Le cours d'une action pour ce colon : la cotation de tous, plus ce que pèsent ses propres ordres. D1855 : les deux
/// s'ajoutent, jamais ne se multiplient, et une somme pèse autant sur les autres quel que soit le niveau de la Bourse qui la
/// place : ce que A prend à B en gonflant un cours, B le reprend à A, si bien que des complices n'y gagnent rien. Dans la monnaie de la planète (None : compagnie non cotée).
pub fn cours(
    d: &Donnees,
    etat: &EtatBase,
    planete: &str,
    compagnie: &str,
    instant: i64,
) -> Option<f64> {
    let (ids, part) = parts(d, compagnie);
    let cote: f64 = ids
        .iter()
        .map(|id| {
            let k = cle(planete, id);
            cote(etat, &k) + libm::expm1(poids_propre(d, etat, &k, instant))
        })
        .sum();
    Some(reference(d, compagnie)? * (part * cote).max(COTE_MIN))
}

/// D1748 : la plus forte perte d'une action gardée, en % de ce qu'elle a coûté (0 : aucune). Une base sans Bourse ne reçoit pas
/// les cotations des actions : sans cotation, on ne juge pas.
pub fn pire_perte_pct(d: &Donnees, etat: &EtatBase, instant: i64) -> f64 {
    let perte = |(k, p): (&String, &Position)| {
        let (planete, compagnie) = k.split_once(':')?;
        let cotee = |id: &&str| etat.marche.cotes.contains_key(&cle(planete, id));
        if p.cout_tx <= 0.0 || !parts(d, compagnie).0.iter().all(cotee) {
            return None;
        }
        let vaut = cours(d, etat, planete, compagnie, instant)? * f64::from(p.nombre);
        Some(100.0 * (1.0 - vaut / p.cout_tx))
    };
    let pertes = etat.portefeuille.iter().filter_map(perte);
    pertes.fold(0.0, f64::max)
}

/// Les actions (au prix de référence) qui déplacent le cours de 100 % pour ce colon : plus à chaque niveau de sa Bourse.
fn profondeur_tx(d: &Donnees, etat: &EtatBase, compagnie: &str) -> f64 {
    let r = &d.ligues.bourse;
    let niveau = f64::from(etat.niveau(IdBatiment::Bourse));
    (r.poids_tx + r.poids_par_niveau_tx * niveau) * etroitesse(d, compagnie)
}

/// Ce que chaque action d'un ordre fait au cours : la part que font ses propres ordres (sa pente, et ce qu'elle vaut), et ce
/// qu'elle ajoute au cours de tous.
struct Pente {
    glisse: f64,
    propre: f64,
    commune: f64,
}

fn pente(
    d: &Donnees,
    etat: &EtatBase,
    (planete, compagnie): (&str, &str),
    instant: i64,
) -> Option<Pente> {
    let reference = reference(d, compagnie)?;
    let (ids, part) = parts(d, compagnie);
    let propre: f64 = ids
        .iter()
        .map(|id| libm::exp(poids_propre(d, etat, &cle(planete, id), instant)))
        .sum();
    let large = d.ligues.bourse.poids_tx * etroitesse(d, compagnie);
    Some(Pente {
        glisse: part * reference / profondeur_tx(d, etat, compagnie),
        propre: reference * part * propre,
        commune: reference * etat.marche.part * part * reference / large,
    })
}

/// Le prix moyen d'un ordre de `nombre` actions : le cours glisse à mesure qu'il passe, si bien qu'un ordre coupé en
/// morceaux coûte autant qu'un seul. Rend aussi son poids.
fn prix_moyen(
    d: &Donnees,
    etat: &EtatBase,
    (planete, compagnie): (&str, &str),
    nombre: f64,
    instant: i64,
) -> Option<(f64, f64)> {
    let p = pente(d, etat, (planete, compagnie), instant)?;
    let poids = nombre * p.glisse;
    let glisse = if poids.abs() < 1e-9 {
        0.0
    } else {
        libm::expm1(poids) / poids - 1.0
    };
    let prix =
        cours(d, etat, planete, compagnie, instant)? + p.propre * glisse + p.commune * nombre / 2.0;
    let plancher = reference(d, compagnie)? * COTE_MIN;
    Some((prix.max(plancher), poids))
}

/// Un ordre passé : son poids reste sur le cours de son auteur, et une part sur celui de tous.
fn peser(d: &Donnees, etat: &mut EtatBase, (planete, compagnie): (&str, &str), poids: f64, t: i64) {
    let large = d.ligues.bourse.poids_tx * etroitesse(d, compagnie);
    let pour_tous = poids * profondeur_tx(d, etat, compagnie) / large;
    etat.poids_bourse
        .retain(|_, p| t - p.le < 7 * JOUR_S && p.poids != 0.0);
    for id in parts(d, compagnie).0 {
        let k = cle(planete, id);
        let poids = poids_propre(d, etat, &k, t) + poids;
        etat.poids_bourse.insert(k.clone(), Poids { poids, le: t });
        if let Some(c) = etat.marche.cotes.get_mut(&k) {
            *c += etat.marche.part * pour_tous;
        }
        etat.mouvements_bourse.push((k, pour_tous));
    }
}

/// L'indice d'une planète (le « S&NP ») : la moyenne de ses actions rapportées à leur prix de référence, base 1 000.
fn indice(d: &Donnees, cotes: &BTreeMap<String, f64>, planete: &str) -> f64 {
    let c = &d.ligues.bourse.compagnies;
    let lue = |id: &str| cotes.get(&cle(planete, id)).copied().unwrap_or(1.0);
    1000.0 * c.iter().map(|c| lue(&c.id)).sum::<f64>() / c.len().max(1) as f64
}

/// D1850 : la valeur (au prix de référence) des actions du colon, celles en route comprises.
pub fn engage_tx(d: &Donnees, etat: &EtatBase) -> f64 {
    let tenues = etat.portefeuille.iter().map(|(k, p)| {
        let compagnie = k.split_once(':').map_or("", |(_, c)| c);
        (compagnie, p.nombre)
    });
    let en_route = etat
        .passages_bourse
        .iter()
        .map(|p| (p.compagnie.as_str(), p.nombre));
    tenues
        .chain(en_route)
        .map(|(c, n)| reference(d, c).unwrap_or(0.0) * f64::from(n))
        .sum()
}

/// D1850 : le portefeuille que permet le niveau de la Bourse, au prix de référence.
pub fn plafond_tx(d: &Donnees, etat: &EtatBase) -> f64 {
    let r = &d.ligues.bourse;
    let n = etat.niveau(IdBatiment::Bourse);
    let pleins = n.min(r.plafond_niveau_plein);
    r.plafond_base_tx + r.plafond_par_niveau_tx * (f64::from(pleins) + f64::from(n - pleins) / 2.0)
}

/// D1851 : les ordres que le colon peut laisser en attente.
pub fn ordres_max(d: &Donnees, etat: &EtatBase) -> usize {
    let r = &d.ligues.bourse;
    (r.ordres_base + etat.niveau(IdBatiment::Bourse) / r.ordres_tous_les.max(1)) as usize
}

/// D1865 : ce que valent ses actions (celles en route comprises) et ses dividendes à venir, en TX de sa planète, au cours de
/// tous, sans ce que ses propres ordres y pèsent encore : gonfler un cours ne gonfle pas son résultat.
pub fn valeur_commune(d: &Donnees, etat: &EtatBase, instant: i64) -> f64 {
    let ici = crate::change::taux(etat, &d.planete);
    let vaut = |planete: &str, compagnie: &str, nombre: u32| {
        let (ids, part) = parts(d, compagnie);
        let finie = locales::ville(compagnie).is_some()
            && !etat.marche.cotes.contains_key(&cle(planete, compagnie));
        let cote = if finie {
            let fin = etat.marche.finies.get(compagnie);
            fin.map_or(locales::OUBLIEE, |f| f.cote)
        } else {
            // Sa part dans le cours de tous (`peser`).
            let large = d.ligues.bourse.poids_tx * etroitesse(d, compagnie);
            let mien = etat.marche.part * profondeur_tx(d, etat, compagnie) / large;
            let sans_moi = |id: &&str| {
                let k = cle(planete, id);
                cote(etat, &k) - mien * poids_propre(d, etat, &k, instant)
            };
            (part * ids.iter().map(sans_moi).sum::<f64>()).max(COTE_MIN)
        };
        reference(d, compagnie).unwrap_or(0.0)
            * cote
            * f64::from(nombre)
            * crate::change::taux(etat, planete)
            / ici
    };
    let tenues = etat.portefeuille.iter().filter_map(|(k, p)| {
        let (planete, compagnie) = k.split_once(':')?;
        Some(vaut(planete, compagnie, p.nombre))
    });
    let en_route = etat.passages_bourse.iter();
    let en_route = en_route.map(|p| vaut(&p.vers, &p.compagnie, p.nombre));
    let dividendes = etat.dividendes.iter();
    let dividendes = dividendes.map(|(p, du)| du * crate::change::taux(etat, p) / ici);
    tenues.chain(en_route).chain(dividendes).sum()
}

/// D1865 : ce que la Bourse prend (négatif) ou rend au colon, noté pour connaître son résultat.
fn compter(d: &Donnees, etat: &mut EtatBase, planete: &str, tx: i64) {
    let change = crate::change::taux(etat, planete) / crate::change::taux(etat, &d.planete);
    etat.flux_bourse += tx as f64 * change;
}

/// Les frais d'un ordre à la Bourse de ce colon, en %.
pub fn frais_pct(d: &Donnees, etat: &EtatBase) -> f64 {
    let r = &d.ligues.bourse;
    let n = f64::from(etat.niveau(IdBatiment::Bourse));
    (r.frais_pct - n * r.frais_par_niveau).max(r.frais_min_pct)
}

fn verifier(
    d: &Donnees,
    etat: &EtatBase,
    (planete, compagnie): (&str, &str),
    nombre: u32,
) -> Result<(), Refus> {
    if !etat.connecte(IdBatiment::Bourse) || !etat.installe(IdBatiment::Bourse) {
        return Err(Refus::PasInstalle);
    }
    // D1856 : une petite compagnie n'est cotée que chez elle, tant qu'elle tient.
    let cotee = locales::ville(compagnie).is_none()
        || etat.marche.cotes.contains_key(&cle(planete, compagnie));
    let connue = PLANETES_OUVERTES.contains(&planete) && reference(d, compagnie).is_some() && cotee;
    if nombre == 0 || !connue {
        return Err(Refus::DemandeInvalide);
    }
    Ok(())
}

/// Acheter `nombre` actions : leur cours, plus les frais.
pub fn acheter(
    d: &Donnees,
    etat: &mut EtatBase,
    planete: &str,
    compagnie: &str,
    nombre: u32,
    instant: i64,
) -> Result<(), Refus> {
    let titre = (planete, compagnie);
    verifier(d, etat, titre, nombre)?;
    let n = f64::from(nombre);
    let valeur = reference(d, compagnie).unwrap_or(0.0) * n;
    if engage_tx(d, etat) + valeur > plafond_tx(d, etat) + 1e-6 {
        return Err(Refus::PlafondBourse);
    }
    let (prix, poids) = prix_moyen(d, etat, titre, n, instant).ok_or(Refus::DemandeInvalide)?;
    let cout = (prix * n * (1.0 + frais_pct(d, etat) / 100.0) - 1e-9).ceil() as i64;
    // D987 : les actions d'une autre planète se paient dans sa monnaie.
    crate::change::debiter(etat, planete, cout)?;
    compter(d, etat, planete, -cout);
    peser(d, etat, titre, poids, instant);
    let p = etat
        .portefeuille
        .entry(cle(planete, compagnie))
        .or_default();
    p.nombre += nombre;
    p.cout_tx += cout as f64;
    noter(
        d,
        etat,
        GesteBourse {
            planete: planete.to_string(),
            compagnie: compagnie.to_string(),
            nombre: n,
            prix,
            frais_tx: cout - (prix * n).round() as i64,
            ..GesteBourse::simple(instant, GenreGeste::Achat, cout)
        },
    );
    Ok(())
}

/// Sort `nombre` actions du portefeuille ; rend ce qu'elles avaient coûté, au prorata.
fn sortir(etat: &mut EtatBase, titre: (&str, &str), nombre: u32) -> Result<f64, Refus> {
    let k = cle(titre.0, titre.1);
    let p = etat.portefeuille.get_mut(&k).ok_or(Refus::ObjetAbsent)?;
    if p.nombre < nombre {
        return Err(Refus::ObjetAbsent);
    }
    let cout = p.cout_tx * f64::from(nombre) / f64::from(p.nombre);
    p.cout_tx -= cout;
    p.nombre -= nombre;
    if p.nombre == 0 {
        etat.portefeuille.remove(&k);
    }
    Ok(cout)
}

/// Vendre `nombre` actions : leur cours, moins les frais.
pub fn vendre(
    d: &Donnees,
    etat: &mut EtatBase,
    planete: &str,
    compagnie: &str,
    nombre: u32,
    instant: i64,
) -> Result<(), Refus> {
    let titre = (planete, compagnie);
    verifier(d, etat, titre, nombre)?;
    let n = f64::from(nombre);
    let frais = frais_pct(d, etat);
    let (prix, poids) = prix_moyen(d, etat, titre, -n, instant).ok_or(Refus::DemandeInvalide)?;
    let cout = sortir(etat, titre, nombre)?;
    let gain = (prix * n * (1.0 - frais / 100.0) + 1e-9).floor() as i64;
    crate::change::crediter(etat, planete, gain);
    compter(d, etat, planete, gain);
    peser(d, etat, titre, poids, instant);
    noter(
        d,
        etat,
        GesteBourse {
            planete: planete.to_string(),
            compagnie: compagnie.to_string(),
            nombre: n,
            prix,
            frais_tx: (prix * n).round() as i64 - gain,
            gain_tx: Some(gain - cout.round() as i64),
            ..GesteBourse::simple(instant, GenreGeste::Vente, gain)
        },
    );
    Ok(())
}

/// D1850 : le temps qu'il faut à des actions pour passer d'une planète à l'autre : celui d'un saut qui part maintenant.
pub fn duree_passage_s(planete: &str, vers: &str, instant: i64) -> Option<i64> {
    let saut = &crate::donnees::donnees_de(planete).flottes.saut;
    saut.destination(vers).map(|s| s.duree_s(instant))
}

/// D1850 : faire passer `nombre` actions vers une autre planète.
pub fn faire_passer(
    d: &Donnees,
    etat: &mut EtatBase,
    (planete, vers): (&str, &str),
    compagnie: &str,
    nombre: u32,
    instant: i64,
) -> Result<(), Refus> {
    verifier(d, etat, (planete, compagnie), nombre)?;
    if planete == vers || !PLANETES_OUVERTES.contains(&vers) || locales::ville(compagnie).is_some()
    {
        return Err(Refus::DemandeInvalide);
    }
    let duree = duree_passage_s(planete, vers, instant).ok_or(Refus::DemandeInvalide)?;
    let prix = cours(d, etat, planete, compagnie, instant).ok_or(Refus::DemandeInvalide)?;
    let tenues = etat.portefeuille.get(&cle(planete, compagnie));
    if tenues.is_none_or(|p| p.nombre < nombre) {
        return Err(Refus::ObjetAbsent);
    }
    let passage_pct = d.ligues.bourse.passage_pct;
    let frais = (prix * f64::from(nombre) * passage_pct / 100.0 - 1e-9).ceil() as i64;
    crate::change::debiter(etat, planete, frais)?;
    compter(d, etat, planete, -frais);
    let cout = sortir(etat, (planete, compagnie), nombre)? + frais as f64;
    let change = crate::change::taux(etat, planete) / crate::change::taux(etat, vers);
    etat.passages_bourse.push(Passage {
        planete: planete.to_string(),
        vers: vers.to_string(),
        compagnie: compagnie.to_string(),
        nombre,
        cout_tx: cout * change,
        arrivee: instant + duree,
    });
    noter(
        d,
        etat,
        GesteBourse {
            planete: planete.to_string(),
            compagnie: format!("{compagnie}:{vers}"),
            nombre: f64::from(nombre),
            prix,
            frais_tx: frais,
            ..GesteBourse::simple(instant, GenreGeste::Passage, frais)
        },
    );
    Ok(())
}

/// Ce qu'une action gardée 24 h verse, en % de son prix de référence ; une petite compagnie ne verse rien.
fn dividende_pct(d: &Donnees, compagnie: &str) -> f64 {
    let r = &d.ligues.bourse;
    if compagnie == FONDS {
        return r.fonds.dividende_pct;
    }
    let c = r.compagnies.iter();
    c.clone()
        .find(|c| c.id == compagnie)
        .map_or(0.0, |c| c.dividende_pct)
}

/// D1856 : les actions d'une petite compagnie rachetée ou en faillite sont payées d'office, et ses ordres en attente tombent.
/// À appeler quand la base vient de lire le marché.
pub fn solder(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    if etat.marche.le == 0 || !etat.installe(IdBatiment::Bourse) {
        return;
    }
    let finie = |etat: &EtatBase, k: &str| {
        let petite = k
            .split_once(':')
            .is_some_and(|(_, c)| locales::ville(c).is_some());
        petite && !etat.marche.cotes.contains_key(k)
    };
    let finies: Vec<String> = etat
        .portefeuille
        .keys()
        .filter(|k| finie(etat, k))
        .cloned()
        .collect();
    for k in finies {
        let (Some(p), Some((planete, compagnie))) =
            (etat.portefeuille.remove(&k), k.split_once(':'))
        else {
            continue;
        };
        let fin = etat.marche.finies.get(compagnie).copied();
        let prix = d.ligues.bourse.locales.prix * fin.map_or(locales::OUBLIEE, |f| f.cote);
        let gain = (prix * f64::from(p.nombre)).floor() as i64;
        crate::change::crediter(etat, planete, gain);
        compter(d, etat, planete, gain);
        let genre = if fin.is_none_or(|f| f.faillite) {
            GenreGeste::Faillite
        } else {
            GenreGeste::Rachat
        };
        noter(
            d,
            etat,
            GesteBourse {
                planete: planete.to_string(),
                compagnie: compagnie.to_string(),
                nombre: f64::from(p.nombre),
                prix,
                gain_tx: Some(gain - p.cout_tx.round() as i64),
                ..GesteBourse::simple(fin.map_or(instant, |f| f.le), genre, gain)
            },
        );
    }
    let ordres = std::mem::take(&mut etat.ordres_bourse);
    etat.ordres_bourse = ordres
        .into_iter()
        .filter(|o| !finie(etat, &cle(&o.planete, &o.compagnie)))
        .collect();
}

/// D1850 : le temps passe : les actions gardées gagnent leur dividende, versé une fois par jour, et celles en route
/// arrivent. D1855 : seule une Bourse en service touche des dividendes ; hors de la ligue ou coupée, ses actions dorment.
pub fn avancer(d: &Donnees, etat: &mut EtatBase, depuis: i64, maintenant: i64) {
    if etat.portefeuille.is_empty() && etat.passages_bourse.is_empty() && etat.dividendes.is_empty()
    {
        return;
    }
    let ouverte = etat.installe(IdBatiment::Bourse) && etat.connecte(IdBatiment::Bourse);
    let verse = |compagnie: &str, nombre: u32, duree: i64| {
        if !ouverte {
            return 0.0;
        }
        let prix = reference(d, compagnie).unwrap_or(0.0);
        let par_jour = prix * dividende_pct(d, compagnie) / 100.0 * f64::from(nombre);
        par_jour * duree.max(0) as f64 / JOUR_S as f64
    };
    for (k, p) in &etat.portefeuille {
        if let Some((planete, compagnie)) = k.split_once(':') {
            *etat.dividendes.entry(planete.to_string()).or_default() +=
                verse(compagnie, p.nombre, maintenant - depuis);
        }
    }
    let (arrives, en_route): (Vec<Passage>, Vec<Passage>) =
        std::mem::take(&mut etat.passages_bourse)
            .into_iter()
            .partition(|p| p.arrivee <= maintenant);
    etat.passages_bourse = en_route;
    for a in arrives {
        *etat.dividendes.entry(a.vers.clone()).or_default() +=
            verse(&a.compagnie, a.nombre, maintenant - a.arrivee.max(depuis));
        let p = etat
            .portefeuille
            .entry(cle(&a.vers, &a.compagnie))
            .or_default();
        p.nombre += a.nombre;
        p.cout_tx += a.cout_tx;
    }
    let jour = maintenant.div_euclid(JOUR_S);
    if jour <= depuis.div_euclid(JOUR_S) {
        return;
    }
    for (planete, du) in std::mem::take(&mut etat.dividendes) {
        let tx = du.floor() as i64;
        if tx > 0 {
            crate::change::crediter(etat, &planete, tx);
            compter(d, etat, &planete, tx);
            crate::transactions::relever(etat, jour * JOUR_S, "dividende", None);
            noter(
                d,
                etat,
                GesteBourse {
                    planete: planete.clone(),
                    ..GesteBourse::simple(jour * JOUR_S, GenreGeste::Dividende, tx)
                },
            );
        }
        if du - tx as f64 > 1e-6 {
            etat.dividendes.insert(planete, du - tx as f64);
        }
    }
}

/// D1851 : laisser un ordre attendre son prix.
pub fn poser_ordre(
    d: &Donnees,
    etat: &mut EtatBase,
    (planete, compagnie): (&str, &str),
    nombre: u32,
    limite: f64,
    achat: bool,
    instant: i64,
) -> Result<(), Refus> {
    verifier(d, etat, (planete, compagnie), nombre)?;
    if !limite.is_finite() || limite <= 0.0 {
        return Err(Refus::DemandeInvalide);
    }
    if etat.ordres_bourse.len() >= ordres_max(d, etat) {
        return Err(Refus::OrdresPleins);
    }
    let numero = etat.ordres_bourse.iter().map(|o| o.numero).max();
    etat.ordres_bourse.push(OrdreBourse {
        numero: numero.map_or(1, |n| n + 1),
        achat,
        planete: planete.to_string(),
        compagnie: compagnie.to_string(),
        nombre,
        limite,
        protege: !achat
            && cours(d, etat, planete, compagnie, instant).is_some_and(|c| limite < PROTEGE * c),
    });
    Ok(())
}

/// D1851 : retirer un ordre en attente.
pub fn retirer_ordre(etat: &mut EtatBase, numero: u32) -> Result<(), Refus> {
    let avant = etat.ordres_bourse.len();
    etat.ordres_bourse.retain(|o| o.numero != numero);
    if etat.ordres_bourse.len() == avant {
        return Err(Refus::ObjetAbsent);
    }
    Ok(())
}

/// D1851 : passe les ordres en attente dont le prix est atteint ; un ordre qu'on ne peut pas payer attend encore. Rend
/// le nombre d'ordres passés.
pub fn passer_ordres(d: &Donnees, etat: &mut EtatBase, instant: i64) -> usize {
    let attente = std::mem::take(&mut etat.ordres_bourse);
    let total = attente.len();
    for o in attente {
        let titre = (o.planete.as_str(), o.compagnie.as_str());
        let n = f64::from(o.nombre) * if o.achat { 1.0 } else { -1.0 };
        let atteint = prix_moyen(d, etat, titre, n, instant).is_some_and(|(prix, _)| {
            if o.achat {
                prix <= o.limite
            } else {
                prix >= o.limite
            }
        });
        // Un ordre de protection regarde le cours lui-même, pas ce que son propre poids en laisserait.
        let atteint = if o.protege {
            cours(d, etat, titre.0, titre.1, instant).is_some_and(|c| c <= o.limite)
        } else {
            atteint
        };
        let geste = if o.achat { acheter } else { vendre };
        if !atteint || geste(d, etat, titre.0, titre.1, o.nombre, instant).is_err() {
            etat.ordres_bourse.push(o);
        }
    }
    total - etat.ordres_bourse.len()
}

/// Une action vue à la Bourse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CoursVu {
    pub planete: String,
    pub compagnie: String,
    pub prix: f64,
    /// L'écart avec il y a 24 h, en %.
    pub variation_pct: f64,
    /// D1850 : l'écart avec la moyenne des planètes, monnaies comprises, en %.
    pub ecart_pct: f64,
    /// Combien chaque action d'un ordre déplace la part du cours que font ses propres ordres (logarithme), ce que vaut cette
    /// part (dans la monnaie de la planète), et ce que chaque action ajoute au cours de tous.
    pub glisse: f64,
    pub propre: f64,
    pub commune: f64,
    /// D1856 : une petite compagnie qui va peut-être finir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tension: Option<Tension>,
}

/// Ce que montre la Bourse : les cours de chaque planète, les indices et les frais.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueBourse {
    /// Les planètes ouvertes, la sienne d'abord.
    pub planetes: Vec<String>,
    pub cours: Vec<CoursVu>,
    pub indices: BTreeMap<String, f64>,
    /// L'écart de chaque indice avec il y a 24 h, en %.
    pub variations_indices: BTreeMap<String, f64>,
    pub frais_pct: f64,
    /// D1850 : ce que valent ses actions au prix de référence, et ce que permet sa Bourse.
    pub engage_tx: f64,
    pub plafond_tx: f64,
    pub ordres_max: usize,
    /// D1850 : la durée d'un passage qui partirait maintenant, par « départ:arrivée » (secondes).
    #[ts(type = "Record<string, number>")]
    pub passages_s: BTreeMap<String, i64>,
}

/// La Bourse à cet instant (None si la base n'en a pas).
pub fn vue(d: &Donnees, etat: &EtatBase, instant: i64) -> Option<VueBourse> {
    if !etat.installe(IdBatiment::Bourse) {
        return None;
    }
    // Les planètes ouvertes (D893), la sienne d'abord.
    let mut planetes: Vec<String> = vec![d.planete.clone()];
    planetes.extend(
        PLANETES_OUVERTES
            .iter()
            .filter(|&&p| p != d.planete)
            .map(|p| p.to_string()),
    );
    let ecart_24 = |maintenant: f64, hier: f64| (maintenant / hier.max(1e-9) - 1.0) * 100.0;
    let hier = &etat.marche.hier;
    let mut vus = Vec::new();
    // Le fonds, les grandes compagnies, puis les petites de chaque planète.
    let grandes = d.ligues.bourse.compagnies.iter().map(|c| c.id.as_str());
    let grandes: Vec<&str> = std::iter::once(FONDS).chain(grandes).collect();
    let moyenne_24 = |cotes: &BTreeMap<String, f64>, p: &str, c: &str| {
        let (ids, part) = parts(d, c);
        let lue = |id: &str| cotes.get(&cle(p, id)).copied().unwrap_or(1.0);
        part * ids.iter().map(|id| lue(id)).sum::<f64>()
    };
    for p in &planetes {
        let petites = etat.marche.cotes.keys().filter_map(|k| {
            let (planete, c) = k.split_once(':')?;
            (planete == p && locales::ville(c).is_some()).then_some(c)
        });
        for c in grandes.iter().copied().chain(petites) {
            let titre = (p.as_str(), c);
            let (Some(prix), Some(pente)) = (
                cours(d, etat, p, c, instant),
                pente(d, etat, titre, instant),
            ) else {
                continue;
            };
            let en_px = |p: &str| {
                cours(d, etat, p, c, instant).unwrap_or(prix) * crate::change::taux(etat, p)
            };
            let petite = locales::ville(c).is_some();
            let moyenne = planetes.iter().map(|p| en_px(p)).sum::<f64>() / planetes.len() as f64;
            vus.push(CoursVu {
                planete: p.clone(),
                compagnie: c.to_string(),
                prix,
                variation_pct: ecart_24(
                    moyenne_24(&etat.marche.cotes, p, c),
                    moyenne_24(hier, p, c),
                ),
                ecart_pct: if petite {
                    0.0
                } else {
                    ecart_24(en_px(p), moyenne)
                },
                glisse: pente.glisse,
                propre: pente.propre,
                commune: pente.commune,
                tension: petite
                    .then(|| locales::tension(&d.ligues.bourse.locales, cote(etat, &cle(p, c))))
                    .flatten(),
            });
        }
    }
    let mut indices = BTreeMap::new();
    let mut variations_indices = BTreeMap::new();
    let mut passages_s = BTreeMap::new();
    for p in &planetes {
        let i = indice(d, &etat.marche.cotes, p);
        variations_indices.insert(p.clone(), ecart_24(i, indice(d, hier, p)));
        indices.insert(p.clone(), i);
        for v in &planetes {
            if let Some(s) = duree_passage_s(p, v, instant) {
                passages_s.insert(cle(p, v), s);
            }
        }
    }
    Some(VueBourse {
        planetes,
        cours: vus,
        indices,
        variations_indices,
        frais_pct: frais_pct(d, etat),
        engage_tx: engage_tx(d, etat),
        plafond_tx: plafond_tx(d, etat),
        ordres_max: ordres_max(d, etat),
        passages_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    const T: i64 = 1_797_206_400;

    fn trader() -> EtatBase {
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.ligue = Some(crate::types::Ligue::Trader);
        etat.installes.push(IdBatiment::Bourse);
        etat.tx = 100_000;
        etat.marche.part = 0.1;
        etat
    }

    #[test]
    fn acheter_et_revendre_des_actions() {
        let d = donnees();
        let mut etat = trader();
        etat.installes.retain(|b| *b != IdBatiment::Bourse);
        assert_eq!(
            acheter(d, &mut etat, "teide", "sellr", 10, T),
            Err(Refus::PasInstalle)
        );
        etat.installes.push(IdBatiment::Bourse);
        let avant = etat.tx;
        acheter(d, &mut etat, "teide", "sellr", 10, T).unwrap();
        let paye = avant - etat.tx;
        // Sans marché (une base d'essai), chaque action est à son prix de référence ; son propre ordre l'a fait monter.
        assert!(paye as f64 > 800.0 && paye < 830, "{paye}");
        assert!(cours(d, &etat, "teide", "sellr", T).unwrap() > 80.0);
        assert_eq!(cours(d, &etat, "aliare", "sellr", T), Some(80.0));
        assert_eq!(etat.portefeuille[&cle("teide", "sellr")].nombre, 10);
        assert_eq!(etat.mouvements_bourse.len(), 1);
        assert_eq!(
            vendre(d, &mut etat, "teide", "sellr", 11, T),
            Err(Refus::ObjetAbsent)
        );
        vendre(d, &mut etat, "teide", "sellr", 10, T).unwrap();
        // Acheter et revendre aussitôt coûte les frais, et le cours revient où il était.
        assert!(etat.tx < avant && etat.tx > avant - 40);
        assert!((cours(d, &etat, "teide", "sellr", T).unwrap() - 80.0).abs() < 1e-9);
        // D996 : les deux ordres sont à l'historique ; la vente dit sa perte (les frais).
        let h = &etat.historique_bourse;
        assert_eq!(h.len(), 2);
        assert_eq!((h[0].genre, h[0].montant_tx), (GenreGeste::Achat, paye));
        assert!(h[1].genre == GenreGeste::Vente && h[1].gain_tx.unwrap() < 0);
        assert!(etat.portefeuille.is_empty());
        let vue = vue(d, &etat, T).unwrap();
        assert_eq!(
            vue.cours.len(),
            PLANETES_OUVERTES.len() * (1 + d.ligues.bourse.compagnies.len())
        );
        // L'historique ne garde que les derniers gestes.
        for k in 0..d.ligues.bourse.historique_max + 5 {
            let geste = GesteBourse::simple(k as i64, GenreGeste::Remboursement, 1);
            noter(d, &mut etat, geste);
        }
        assert_eq!(etat.historique_bourse.len(), d.ligues.bourse.historique_max);
    }

    #[test]
    fn un_ordre_coupe_en_morceaux_coute_autant_qu_un_seul() {
        let d = donnees();
        let (mut un, mut dix) = (trader(), trader());
        acheter(d, &mut un, "teide", "sellr", 18, T).unwrap();
        for _ in 0..9 {
            acheter(d, &mut dix, "teide", "sellr", 2, T).unwrap();
        }
        assert!((un.tx - dix.tx).abs() <= 10, "{} {}", un.tx, dix.tx);
        // Le poids s'oublie.
        let cher = cours(d, &un, "teide", "sellr", T).unwrap();
        let plus_tard = cours(d, &un, "teide", "sellr", T + JOUR_S).unwrap();
        assert!(plus_tard < cher);
    }

    #[test]
    fn le_portefeuille_est_plafonne_par_le_niveau() {
        let d = donnees();
        let mut etat = trader();
        etat.tx = 10_000_000;
        let trop = (plafond_tx(d, &etat) / 80.0) as u32 + 1;
        assert_eq!(
            acheter(d, &mut etat, "teide", "sellr", trop, T),
            Err(Refus::PlafondBourse)
        );
        acheter(d, &mut etat, "teide", "sellr", trop - 1, T).unwrap();
        // Les actions en route comptent aussi.
        etat.tx = 10_000;
        faire_passer(d, &mut etat, ("teide", "aliare"), "sellr", trop - 1, T).unwrap();
        assert_eq!(
            acheter(d, &mut etat, "teide", "sellr", 1, T),
            Err(Refus::PlafondBourse)
        );
    }

    #[test]
    fn des_actions_passent_d_une_planete_a_l_autre_et_versent_leur_dividende() {
        let d = donnees();
        let mut etat = trader();
        // Aliare paie 10 % de plus, dans une monnaie plus faible.
        etat.marche.cotes.insert(cle("aliare", "sellr"), 1.10);
        etat.marche
            .cotes
            .insert(cle("aliare", crate::cotations::MONNAIE), 0.98);
        acheter(d, &mut etat, "teide", "sellr", 15, T).unwrap();
        let passer = |etat: &mut EtatBase, vers: &str| {
            faire_passer(d, etat, ("teide", vers), "sellr", 15, T)
        };
        assert_eq!(passer(&mut etat, "teide"), Err(Refus::DemandeInvalide));
        assert_eq!(passer(&mut etat, "ailleurs"), Err(Refus::DemandeInvalide));
        passer(&mut etat, "aliare").unwrap();
        assert_eq!(passer(&mut etat, "aliare"), Err(Refus::ObjetAbsent));
        let arrivee = etat.passages_bourse[0].arrivee;
        assert!((1_000..4 * 3_600).contains(&(arrivee - T)));
        assert_eq!(
            vendre(d, &mut etat, "aliare", "sellr", 15, arrivee - 1),
            Err(Refus::ObjetAbsent)
        );
        avancer(d, &mut etat, T, arrivee + JOUR_S / 2);
        assert!(etat.passages_bourse.is_empty());
        // Une demi-journée de dividende, versée au changement de jour, dans la monnaie de la planète.
        let c = d.ligues.bourse.compagnies.iter();
        let c = c.clone().find(|c| c.id == "sellr").unwrap();
        let attendu = 15.0 * c.prix * c.dividende_pct / 100.0 / 2.0;
        avancer(d, &mut etat, arrivee + JOUR_S / 2, arrivee + JOUR_S / 2);
        let verse = crate::change::solde(&etat, "aliare") as f64;
        let reste = etat.dividendes.get("aliare").copied().unwrap_or(0.0);
        assert!((verse + reste - attendu).abs() < 1e-6, "{verse} + {reste}");
        vendre(d, &mut etat, "aliare", "sellr", 15, arrivee + JOUR_S / 2).unwrap();
        assert!(etat.historique_bourse.last().unwrap().gain_tx.unwrap() > 0);
    }

    /// D1855 : quitter la ligue, ou couper sa Bourse, n'est pas un placement : ses actions dorment.
    #[test]
    fn une_bourse_endormie_ne_verse_rien() {
        let d = donnees();
        let mut etat = trader();
        acheter(d, &mut etat, "teide", "sellr", 15, T).unwrap();
        etat.installes.retain(|b| *b != IdBatiment::Bourse);
        let avant = etat.tx;
        avancer(d, &mut etat, T, T + 10 * JOUR_S);
        assert_eq!(etat.tx, avant);
        assert!(etat.dividendes.values().all(|x| *x == 0.0));
        assert_eq!(etat.portefeuille[&cle("teide", "sellr")].nombre, 15);
        etat.installes.push(IdBatiment::Bourse);
        avancer(d, &mut etat, T + 10 * JOUR_S, T + 11 * JOUR_S);
        assert!(etat.tx > avant);
    }

    /// D1855 : deux complices qui se renvoient un cours y perdent toujours, quels que soient leurs niveaux et leurs ordres.
    #[test]
    fn deux_complices_n_y_gagnent_rien() {
        let d = donnees();
        let r = &d.ligues.bourse;
        for (haut, bas) in [
            (1, 1),
            (10, 10),
            (50, 10),
            (50, 20),
            (100, 20),
            (100, 50),
            (20, 100),
        ] {
            for (depart, fin) in [(0.0, 1.0), (0.3, 1.0), (0.5, 1.0), (0.7, 1.0)] {
                let mut bases = [haut, bas].map(|niveau| {
                    let mut e = trader();
                    let modele = e.batiments[&IdBatiment::Commandement].clone();
                    e.batiments.insert(
                        IdBatiment::Bourse,
                        crate::etat::EtatBatiment { niveau, ..modele },
                    );
                    e.marche.part = r.poids_commun / 4.0;
                    e.tx = 10_000_000;
                    e
                });
                // Chacun voit ce que pèse l'autre, comme sur le serveur.
                let mut commun = 0.0;
                let mut ordre = |e: &mut EtatBase, achat: bool, part: f64| {
                    let part_vue = 1.0 + e.marche.part * commun;
                    e.marche.cotes.insert(cle("teide", "sellr"), part_vue);
                    let n = (plafond_tx(d, e) * part / 80.0) as u32;
                    if n > 0 {
                        let geste = if achat { acheter } else { vendre };
                        geste(d, e, "teide", "sellr", n, T).unwrap();
                        commun += std::mem::take(&mut e.mouvements_bourse)[0].1;
                    }
                };
                let [gros, petit] = &mut bases;
                ordre(gros, true, depart);
                let avant = gros.tx + petit.tx;
                ordre(gros, true, fin - depart);
                ordre(petit, true, 1.0);
                ordre(gros, false, fin - depart);
                ordre(petit, false, 1.0);
                let gain = gros.tx + petit.tx - avant;
                assert!(gain < 0, "{haut} et {bas}, de {depart} à {fin} : {gain}");
            }
        }
    }

    /// D1856 : le S&NP se paie comme ses dix compagnies achetées une à une, et pèse sur chacune.
    #[test]
    fn le_fonds_suit_ses_compagnies() {
        let d = donnees();
        let mut etat = trader();
        etat.marche.cotes.insert(cle("teide", "sellr"), 1.20);
        assert!((cours(d, &etat, "teide", FONDS, T).unwrap() - 102.0).abs() < 1e-9);
        let avant = etat.tx;
        acheter(d, &mut etat, "teide", FONDS, 14, T).unwrap();
        // Un gros ordre passe bien mieux que sur une seule compagnie.
        assert!(avant - etat.tx < 1_445, "{}", avant - etat.tx);
        assert_eq!(
            etat.mouvements_bourse.len(),
            d.ligues.bourse.compagnies.len()
        );
        assert!(cours(d, &etat, "teide", "agency", T).unwrap() > 60.0);
        faire_passer(d, &mut etat, ("teide", "aliare"), FONDS, 4, T).unwrap();
        vendre(d, &mut etat, "teide", FONDS, 10, T).unwrap();
        assert!(avant - etat.tx < 435, "{}", avant - etat.tx);
        let vue = vue(d, &etat, T).unwrap();
        assert!(vue
            .cours
            .iter()
            .any(|c| c.compagnie == FONDS && c.planete == "aliare"));
    }

    /// D1856 : une petite compagnie n'est cotée que chez elle ; rachetée ou en faillite, ses actions sont payées d'office.
    #[test]
    fn une_petite_compagnie_finit_payee() {
        let d = donnees();
        let mut etat = trader();
        etat.marche.le = T;
        let (a, b) = (locales::id("val_nadir", 0), locales::id("hautbourg", 4));
        assert_eq!(
            acheter(d, &mut etat, "teide", &a, 10, T),
            Err(Refus::DemandeInvalide)
        );
        etat.marche.cotes.insert(cle("teide", &a), 1.5);
        etat.marche.cotes.insert(cle("teide", &b), 0.7);
        acheter(d, &mut etat, "teide", &a, 10, T).unwrap();
        acheter(d, &mut etat, "teide", &b, 10, T).unwrap();
        assert_eq!(
            acheter(d, &mut etat, "celean", &a, 10, T),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            faire_passer(d, &mut etat, ("teide", "celean"), &a, 10, T),
            Err(Refus::DemandeInvalide)
        );
        let vue = vue(d, &etat, T).unwrap();
        let tension = |c: &str| vue.cours.iter().find(|x| x.compagnie == c).unwrap().tension;
        assert_eq!(
            (tension(&a), tension(&b)),
            (Some(Tension::Convoitee), Some(Tension::Fragile))
        );
        poser_ordre(d, &mut etat, ("teide", &a), 10, 70.0, false, T).unwrap();
        // Rien ne finit : rien ne bouge.
        let avant = etat.tx;
        solder(d, &mut etat, T);
        assert_eq!((etat.tx, etat.portefeuille.len()), (avant, 2));
        // L'une est rachetée ; l'autre a fait faillite il y a si longtemps qu'on ne sait plus.
        etat.marche.cotes.clear();
        let fin = locales::Fin {
            le: T - 60,
            faillite: false,
            cote: 1.76,
        };
        etat.marche.finies.insert(a.clone(), fin);
        solder(d, &mut etat, T);
        assert_eq!(etat.tx, avant + 704 + 200);
        assert!(etat.portefeuille.is_empty() && etat.ordres_bourse.is_empty());
        let genres: Vec<GenreGeste> = etat.historique_bourse.iter().map(|g| g.genre).collect();
        assert!(genres.contains(&GenreGeste::Rachat) && genres.contains(&GenreGeste::Faillite));
        // Une seule fois.
        solder(d, &mut etat, T);
        assert_eq!(etat.tx, avant + 904);
    }

    #[test]
    fn un_ordre_attend_son_prix() {
        let d = donnees();
        let mut etat = trader();
        let sellr = ("teide", "sellr");
        poser_ordre(d, &mut etat, sellr, 10, 78.0, true, T).unwrap();
        poser_ordre(d, &mut etat, sellr, 10, 85.0, false, T).unwrap();
        assert_eq!(
            poser_ordre(d, &mut etat, sellr, 10, 1.0, true, T),
            Err(Refus::OrdresPleins)
        );
        assert_eq!(passer_ordres(d, &mut etat, T), 0);
        etat.marche.cotes.insert(cle("teide", "sellr"), 0.95);
        assert_eq!(passer_ordres(d, &mut etat, T), 1);
        assert_eq!(etat.portefeuille[&cle("teide", "sellr")].nombre, 10);
        etat.marche.cotes.insert(cle("teide", "sellr"), 1.10);
        assert_eq!(passer_ordres(d, &mut etat, T + 3_600), 1);
        assert!(etat.portefeuille.is_empty() && etat.tx > 100_000);
        // Un achat qu'on ne peut pas payer attend ; on peut le retirer.
        etat.tx = 0;
        poser_ordre(d, &mut etat, sellr, 1, 500.0, true, T).unwrap();
        assert_eq!(passer_ordres(d, &mut etat, T), 0);
        let numero = etat.ordres_bourse[0].numero;
        retirer_ordre(&mut etat, numero).unwrap();
        assert_eq!(retirer_ordre(&mut etat, numero), Err(Refus::ObjetAbsent));
    }

    /// D1858 : une vente posée sous le cours ne part que si le cours tombe.
    #[test]
    fn un_ordre_de_protection_vend_quand_ca_tombe() {
        let d = donnees();
        let mut etat = trader();
        let sellr = ("teide", "sellr");
        acheter(d, &mut etat, sellr.0, sellr.1, 10, T).unwrap();
        poser_ordre(d, &mut etat, sellr, 10, 70.0, false, T).unwrap();
        assert!(etat.ordres_bourse[0].protege);
        assert_eq!(passer_ordres(d, &mut etat, T), 0);
        etat.marche.cotes.insert(cle("teide", "sellr"), 1.2);
        assert_eq!(passer_ordres(d, &mut etat, T), 0);
        etat.marche.cotes.insert(cle("teide", "sellr"), 0.8);
        assert_eq!(passer_ordres(d, &mut etat, T), 1);
        assert!(etat.portefeuille.is_empty() && etat.ordres_bourse.is_empty());
    }
}
