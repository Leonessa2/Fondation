//! Les recherches et la profondeur (D988 ; Preda, 14/12, R12 : « le Sous-sol peut être exploité à différentes
//! profondeurs ; le Sous-sol à −50 m permet d'en extraire jusqu'à 50 m³/h ; on peut faire des recherches pour descendre
//! plus bas (−100 m, qui offrira une ou deux autres roches brutes) ; les gisements aussi : surface 50 m³/h, −50 m
//! 100 m³/h » ; réponse : le système par profondeur est pour la pompe et la foreuse).
//!
//! Une recherche se paie et dure un moment ; une seule à la fois. Elle ouvre une nappe plus profonde aux pompes de la
//! Centrale (D916), ou une profondeur de plus au sous-sol ou aux gisements de l'Excavation. L'Excavation travaille
//! toujours à la plus grande profondeur ouverte : chaque source a un plafond (m³/h), au-delà duquel les ROBX de plus
//! ne servent à rien.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, SOUS_SOL};
use crate::etat::{EtatBase, TUTO_LIBRE};

/// Une recherche.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheRecherche {
    pub id: String,
    #[ts(type = "number")]
    pub prix_tx: i64,
    /// Sa durée, en secondes réelles.
    #[ts(type = "number")]
    pub duree_s: i64,
    /// Celle qu'il faut avoir finie avant.
    #[serde(default)]
    #[ts(optional)]
    pub avant: Option<String>,
    /// D994 : les robots ouvriers qu'il faut au Chantier (les siens ou loués à Agency), et les matériaux.
    pub robots: u32,
    #[serde(default)]
    pub materiaux: Vec<crate::actions::Materiau>,
}

/// Une profondeur d'une source de l'Excavation.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Profondeur {
    /// En mètres sous la surface.
    pub m: u32,
    /// Le plus qu'on en tire, en m³ par heure.
    pub plafond_m3h: f64,
    /// La recherche qui l'ouvre (aucune : ouverte d'emblée).
    #[serde(default)]
    #[ts(optional)]
    pub recherche: Option<String>,
    /// Le sous-sol seulement : les roches qu'il donne à cette profondeur, et leur part.
    #[serde(default)]
    pub roches: BTreeMap<String, f64>,
}

/// Les profondeurs de l'Excavation. PROVISOIRE (Q-K186).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesProfondeur {
    /// Un ROBX Gen I tire 10 m³/h (Preda) pour ses 25 kg/h : tant de kg de roche par m³.
    pub kg_par_m3: f64,
    pub sous_sol: Vec<Profondeur>,
    pub gisement: Vec<Profondeur>,
}

/// La recherche en cours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RechercheEnCours {
    pub id: String,
    #[ts(type = "number")]
    pub fin: i64,
    /// D994 : les générations des robots de la base qui y travaillent au Chantier (rendus à la fin) ; les autres
    /// ouvriers sont loués.
    #[serde(default)]
    pub robots: Vec<u8>,
}

fn fiche<'a>(d: &'a Donnees, id: &str) -> Option<&'a FicheRecherche> {
    d.production.recherche.iter().find(|r| r.id == id)
}

/// D2091 : chaque mine a ses profondeurs. La recherche d'une profondeur vaut pour la mine de la ligne 1 ; les autres portent
/// leur numéro : « sous_sol_100m#2 ».
pub fn ligne_de(id: &str) -> usize {
    id.split_once('#')
        .and_then(|(_, n)| n.parse::<usize>().ok())
        .map_or(0, |n| n.saturating_sub(1))
}
/// La même recherche, sans son numéro de mine.
pub fn commune(id: &str) -> &str {
    id.split_once('#').map_or(id, |q| q.0)
}
/// La même recherche, dans la mine de cette ligne.
pub fn dans_la_mine(id: &str, ligne: usize) -> String {
    let id = commune(id);
    if ligne == 0 {
        id.into()
    } else {
        format!("{id}#{}", ligne + 1)
    }
}
/// Elle ouvre une profondeur d'une mine (et non de la pompe ou d'un gisement).
pub fn par_mine(d: &Donnees, id: &str) -> bool {
    niveaux(d, SOUS_SOL)
        .iter()
        .any(|n| n.recherche.as_deref() == Some(commune(id)))
}
/// Chaque profondeur se recherche mine par mine, au même prix.
pub fn deployer(d: &mut Donnees) {
    let communes: Vec<FicheRecherche> = d
        .production
        .recherche
        .iter()
        .filter(|r| par_mine(d, &r.id))
        .cloned()
        .collect();
    for ligne in 1..d.tranchees.terrier.vagues.len() {
        for r in &communes {
            let avant = r.avant.as_ref().map(|a| {
                if par_mine(d, a) {
                    dans_la_mine(a, ligne)
                } else {
                    a.clone()
                }
            });
            d.production.recherche.push(FicheRecherche {
                id: dans_la_mine(&r.id, ligne),
                avant,
                ..r.clone()
            });
        }
    }
}
/// Cette profondeur est ouverte à cette ligne : pour le sous-sol, dans sa mine.
pub fn ouverte(etat: &EtatBase, source: &str, n: &Profondeur, ligne: usize) -> bool {
    n.recherche.as_deref().is_none_or(|r| {
        if source == SOUS_SOL {
            etat.recherches.contains(&dans_la_mine(r, ligne))
        } else {
            etat.recherches.contains(r)
        }
    })
}

/// La recherche est finie (ou il n'en faut pas).
pub fn faite(etat: &EtatBase, recherche: Option<&str>) -> bool {
    recherche.is_none_or(|r| etat.recherches.contains(r))
}

/// Lancer une recherche.
/// D994 : la durée d'une recherche au Chantier, raccourcie par son niveau comme une amélioration (D546).
pub fn duree(d: &Donnees, etat: &EtatBase, f: &FicheRecherche) -> i64 {
    let vitesse = 1.0
        + f64::from(etat.niveau(crate::types::IdBatiment::Chantier))
            * d.batiments.regles.chantier_vitesse_par_niveau;
    (f.duree_s as f64 / vitesse.max(1e-9)).round() as i64
}

/// Le robot ouvrier qu'on achète quand il en manque.
const OUVRIER: &str = "robx_1";

/// D2022 : le prix des robots ouvriers qui manquent à cette recherche, neufs, à la Coop Minière.
pub fn prix_ouvriers(d: &Donnees, etat: &EtatBase, f: &FicheRecherche) -> i64 {
    let manque = (f.robots as usize).saturating_sub(robots_libres(etat).len());
    let neuf = crate::recyclage::prix_neuf(d, OUVRIER).unwrap_or(0.0);
    (manque as f64 * neuf).ceil() as i64
}

/// Les générations de ROBX qu'on cherche dans l'inventaire (au-delà, aucun n'existe).
pub const GENERATIONS_ROBX: u8 = 9;

/// D994 : les robots de la base libres pour le Chantier (dans l'inventaire), par génération.
pub fn robots_libres(etat: &EtatBase) -> Vec<u8> {
    let mut libres = Vec::new();
    for g in 0..=GENERATIONS_ROBX {
        let n = etat.stock(&format!("robx_{g}")).floor().max(0.0) as usize;
        libres.extend(std::iter::repeat_n(g, n));
    }
    libres
}

/// Lancer une recherche (D994, Preda : « chaque recherche se lance dans le bâtiment qu'elle améliore mais sa
/// réalisation se fait au chantier » : il y faut des robots ouvriers, et peut-être des matériaux).
/// Les ouvriers de l'inventaire, les moins avancés d'abord ; `acheter` (D2022) : ceux qui manquent s'achètent, et rejoignent
/// l'inventaire à la fin.
pub fn lancer(
    d: &Donnees,
    etat: &mut EtatBase,
    id: &str,
    acheter: bool,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let f = fiche(d, id).ok_or(Refus::DemandeInvalide)?;
    if etat.recherches.contains(id) {
        return Err(Refus::DejaInstalle);
    }
    if etat.recherche.is_some() {
        return Err(Refus::RechercheEnCours);
    }
    if !faite(etat, f.avant.as_deref()) {
        return Err(Refus::RechercheRequise);
    }
    // D2091 : on ne creuse plus bas que dans une mine où les Robx descendent déjà.
    if par_mine(d, id) {
        let ligne = ligne_de(id);
        let t = &etat.tranchees;
        if !t.mines.is_empty() && ligne >= crate::tranchees::terriers::videes(d, t) {
            return Err(Refus::Terrier);
        }
        if ligne >= crate::tranchees::terriers::lignes(d, etat) {
            return Err(Refus::EmplacementInconnu);
        }
    }
    if etat.niveau(crate::types::IdBatiment::Labo) == 0 {
        return Err(Refus::LaboRequis);
    }
    if etat.niveau(crate::types::IdBatiment::Chantier) == 0 {
        return Err(Refus::ChantierRequis);
    }
    let tx = f.prix_tx
        + if acheter {
            prix_ouvriers(d, etat, f)
        } else {
            0
        };
    if etat.tx < tx {
        return Err(Refus::TxInsuffisants);
    }
    let siens: Vec<u8> = robots_libres(etat)
        .into_iter()
        .take(f.robots as usize)
        .collect();
    if siens.len() < f.robots as usize && !acheter {
        return Err(Refus::OuvriersManquants);
    }
    // D1332 : ses composants sont ceux réunis au Labo ; D1624 : l'Entrepôt complète, sans geste de plus.
    let au_labo = |objet: &str| format!("{}:{objet}", crate::types::IdBatiment::Labo.cle());
    for m in &f.materiaux {
        if etat.stock(&au_labo(&m.objet)) + etat.stock(&m.objet) < m.quantite - 1e-9 {
            return Err(Refus::MateriauxInsuffisants);
        }
    }
    for m in &f.materiaux {
        let dedans = etat.stock(&au_labo(&m.objet)).min(m.quantite);
        etat.ajouter(&au_labo(&m.objet), -dedans);
        etat.ajouter(&m.objet, dedans - m.quantite);
    }
    for g in &siens {
        etat.ajouter(&format!("robx_{g}"), -1.0);
    }
    let mut robots = siens;
    robots.resize(f.robots as usize, 1);
    etat.tx -= tx;
    etat.recherche = Some(RechercheEnCours {
        id: id.to_string(),
        fin: instant + duree(d, etat, f),
        robots,
    });
    // D1651 : une profondeur du sous-sol, c'est un étage à creuser.
    crate::excavation::ouvrir_chantier(d, etat, instant);
    Ok(())
}

/// La fin de la recherche en cours (le temps s'y arrête : une profondeur s'ouvre).
pub fn prochaine_fin(etat: &EtatBase) -> Option<i64> {
    etat.recherche.as_ref().map(|r| r.fin)
}

/// La recherche finie à cet instant.
pub fn finir(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    let Some(r) = etat.recherche.take_if(|r| r.fin <= instant) else {
        return;
    };
    etat.recherches.insert(r.id.clone());
    // D994 : les robots de la base reviennent dans l'inventaire.
    for g in &r.robots {
        etat.ajouter(&format!("robx_{g}"), 1.0);
    }
    crate::journal::noter(
        etat,
        r.fin,
        crate::journal::Evenement::RechercheFinie {
            recherche: r.id.clone(),
        },
    );
    // D1651 : le chantier donne tout ce que le mécha n'a pas remonté.
    crate::excavation::solder(d, etat, &r.id, r.fin);
}

/// La profondeur où travaille une source : la plus grande ouverte.
/// Les profondeurs d'une source : celles du sous-sol, ou celles d'un gisement.
pub fn niveaux<'a>(d: &'a Donnees, source: &str) -> &'a [Profondeur] {
    let p = &d.production.foreuse.profondeur;
    if source == SOUS_SOL {
        &p.sous_sol
    } else {
        &p.gisement
    }
}

/// D993 (Preda : « dans ma ligne je dois choisir ce que je veux excaver, puis à quelle profondeur, selon ce que
/// j'ai débloqué ») : la profondeur où creuse une ligne : celle choisie si elle est ouverte, sinon la moins profonde.
pub fn profondeur_ligne<'a>(
    d: &'a Donnees,
    etat: &EtatBase,
    ligne: usize,
) -> Option<&'a Profondeur> {
    let source = etat
        .foreuse
        .sources
        .get(ligne)
        .map_or(SOUS_SOL, String::as_str);
    let niveaux = niveaux(d, source);
    let voulue = etat.foreuse.profondeurs.get(ligne).copied();
    niveaux
        .iter()
        .find(|n| Some(n.m) == voulue && ouverte(etat, source, n, ligne))
        .or_else(|| niveaux.iter().min_by_key(|n| n.m))
}

/// La profondeur d'une ligne, en m (0 sans profondeur décrite).
pub fn m_ligne(d: &Donnees, etat: &EtatBase, ligne: usize) -> u32 {
    profondeur_ligne(d, etat, ligne).map_or(0, |n| n.m)
}

/// Le plafond d'une profondeur, en kg par heure : celui de la mine pour le sous-sol (D2091), partagé par toutes les lignes qui y
/// creusent pour un gisement.
pub fn plafond_kg_h(d: &Donnees, n: &Profondeur) -> f64 {
    n.plafond_m3h * d.production.foreuse.profondeur.kg_par_m3
}

/// D1624, D2091 : la profondeur qui ferait le mieux travailler chaque ligne du sous-sol : dans sa mine, la première qui laisse
/// passer tout ce que tirent ses Robx. Une ligne qui vient de changer garde la sienne (D838).
pub fn repartition(d: &Donnees, etat: &EtatBase, maintenant: i64) -> Vec<(usize, u32)> {
    let regles = &d.production.foreuse;
    let niveau = etat.niveau(crate::types::IdBatiment::Foreuse);
    let par_ligne = regles.par_ligne(niveau).max(1);
    // D1586 : au débit du niveau (D1557).
    let facteur = regles.facteur_niveau(&d.production.niveaux, niveau);
    let changements = &etat.foreuse.changements;
    (0..regles.lignes(niveau))
        .filter(|l| etat.foreuse.sources.get(*l).is_none_or(|s| s == SOUS_SOL))
        .filter(|l| changements.get(*l).is_none_or(|f| maintenant >= *f))
        .filter_map(|ligne| {
            let robots = etat.foreuse.robots.iter().skip(ligne * par_ligne);
            let kg: f64 = robots
                .take(par_ligne)
                .filter_map(|g| regles.robx(*g))
                .map(|x| x.kg_h)
                .sum::<f64>()
                * facteur;
            if kg <= 0.0 {
                return None;
            }
            let ici = m_ligne(d, etat, ligne);
            let prend = |n: &Profondeur| plafond_kg_h(d, n).min(kg);
            let mieux = niveaux(d, SOUS_SOL)
                .iter()
                .filter(|n| ouverte(etat, SOUS_SOL, n, ligne))
                .max_by(|a, b| {
                    // À égalité, elle reste où elle est, sinon au moins profond.
                    prend(a)
                        .total_cmp(&prend(b))
                        .then((a.m == ici).cmp(&(b.m == ici)))
                        .then(b.m.cmp(&a.m))
                })?;
            (mieux.m != ici).then_some((ligne, mieux.m))
        })
        .collect()
}

/// D1616 : ce que le sous-sol peut donner en une heure, toutes profondeurs ouvertes, dans toutes les mines qui marchent.
pub fn sous_sol_kg_h(d: &Donnees, etat: &EtatBase) -> f64 {
    (0..crate::tranchees::terriers::lignes(d, etat).max(1))
        .flat_map(|ligne| {
            niveaux(d, SOUS_SOL)
                .iter()
                .filter(move |n| ouverte(etat, SOUS_SOL, n, ligne))
        })
        .map(|n| plafond_kg_h(d, n))
        .sum()
}

/// Les roches que donne le sous-sol à cette profondeur, et leur part (vide : le mélange d'avant, `roches.toml`).
pub fn melange_sous_sol(n: &Profondeur) -> Vec<(String, f64)> {
    let total: f64 = n.roches.values().sum();
    if total <= 0.0 {
        return Vec::new();
    }
    n.roches
        .iter()
        .map(|(r, q)| (r.clone(), q / total))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action};
    use crate::bilan::{calculer_avec, Frein};
    use crate::donnees::donnees;
    use crate::etat::cle_dans;
    use crate::types::IdBatiment;

    const T: i64 = 1_797_206_400;

    fn colon() -> EtatBase {
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 100_000;
        etat
    }

    #[test]
    fn le_sous_sol_a_50_m_donne_la_roche_brute_jusqu_a_son_plafond() {
        let d = donnees();
        let mut etat = colon();
        // Un ROBX Gen III au niveau 10 (400 kg/h) : plus que les 50 m³/h de sa mine à −50 m.
        etat.batiments.get_mut(&IdBatiment::Foreuse).unwrap().niveau = 10;
        etat.foreuse.robots = vec![3];
        etat.commandement.baies.push(1);
        let ligne = etat.centrale.lignes[0].clone();
        etat.centrale.lignes.push(ligne);
        let bilan = calculer_avec(d, &etat);
        let plafond = plafond_kg_h(d, &niveaux(d, SOUS_SOL)[0]);
        let foreuse = &bilan.machines[&IdBatiment::Foreuse];
        // D1880 : la grande vis s'ajoute à ce que prennent les ROBX.
        let robots = foreuse.debit_h - bilan.vis_kg_h;
        assert!(robots <= plafond + 1e-9, "{robots}");
        assert_eq!(foreuse.frein, Some(Frein::Plafond));
        let brute = cle_dans(IdBatiment::Foreuse, "roche_brute");
        assert!(bilan.debits.get(&brute).copied().unwrap_or(0.0) > 0.0);
        // D993 : −100 m se choisit ligne par ligne, et seulement après la recherche.
        let creuser = Action::ChoisirSource {
            ligne: 0,
            source: SOUS_SOL.into(),
            profondeur: Some(100),
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &creuser, T),
            Err(Refus::RechercheRequise)
        );
        etat.recherches.insert("sous_sol_100m".into());
        // La recherche seule ne change rien : la ligne reste à −50 m.
        let bilan = calculer_avec(d, &etat);
        let robots = bilan.machines[&IdBatiment::Foreuse].debit_h - bilan.vis_kg_h;
        assert!(robots <= plafond + 1e-9);
        jouer_avec(d, &mut etat, &creuser, T).unwrap();
        assert_eq!(m_ligne(d, &etat, 0), 100);
        // À −100 m, son plafond à elle (le double) ; D1107 : toujours la roche brute, en attendant les roches que
        // Preda y mettra.
        let bilan = calculer_avec(d, &etat);
        assert!(bilan.machines[&IdBatiment::Foreuse].debit_h > plafond + 1.0);
        assert!(bilan.debits.contains_key(&brute));
        // D993 : un seul délai (5 min) pour la source et la profondeur.
        let remonter = Action::ChoisirSource {
            ligne: 0,
            source: SOUS_SOL.into(),
            profondeur: Some(50),
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &remonter, T + 10),
            Err(Refus::SourceTropTot)
        );
        assert_eq!(m_ligne(d, &etat, 0), 100);
        let delai = d.production.foreuse.delai_source_s;
        jouer_avec(d, &mut etat, &remonter, T + delai).unwrap();
        assert_eq!(m_ligne(d, &etat, 0), 50);
    }

    /// D1586 : la répartition compte le débit que le niveau donne aux robots. Avec assez d'étages ouverts, rien ne se perd, et
    /// chaque niveau de l'Excavation rapporte.
    #[test]
    fn repartir_compte_le_niveau_de_l_excavation() {
        let d = donnees();
        let debit = |niveau: u32| {
            let mut etat = colon();
            etat.batiments.get_mut(&IdBatiment::Foreuse).unwrap().niveau = niveau;
            let places = d.production.foreuse.places_robots(niveau);
            etat.foreuse.robots = vec![1; places];
            etat.commandement.baies = vec![2; 4];
            let ligne = etat.centrale.lignes[0].clone();
            etat.centrale.lignes = vec![ligne; 4];
            for ligne in 0..places {
                for r in ["sous_sol_100m", "sous_sol_200m"] {
                    etat.recherches.insert(dans_la_mine(r, ligne));
                }
            }
            let _ = jouer_avec(d, &mut etat, &Action::RepartirProfondeurs, T);
            let m = calculer_avec(d, &etat).machines[&IdBatiment::Foreuse].clone();
            (m.debit_h, m.capacite_h, m.frein)
        };
        for niveau in 1..=20 {
            let (kg, plein, frein) = debit(niveau);
            // Au plus un reste d'étage perdu ; jamais une ligne entière.
            assert!(
                kg >= plein * 0.9,
                "niveau {niveau} : {kg} sur {plein} ({frein:?})"
            );
            assert!(debit(niveau + 1).0 > kg + 1.0, "niveau {}", niveau + 1);
        }
    }

    /// D1624 : plus bas, le sous-sol donne plus (1 m³/h par mètre) ; la recherche prend ses composants à l'Entrepôt, et un
    /// seul geste répartit les lignes entre les profondeurs ouvertes.
    #[test]
    fn descendre_nourrit_les_robots_de_plus() {
        let d = donnees();
        for n in niveaux(d, SOUS_SOL) {
            assert_eq!(n.plafond_m3h, f64::from(n.m));
        }
        let mut etat = colon();
        for b in [IdBatiment::Labo, IdBatiment::Chantier] {
            etat.batiments.get_mut(&b).unwrap().niveau = 1;
        }
        etat.recherches.insert("sous_sol_100m".into());
        let chercher = Action::Rechercher {
            recherche: "sous_sol_200m".into(),
            acheter: true,
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &chercher, T),
            Err(Refus::MateriauxInsuffisants)
        );
        for m in &fiche(d, "sous_sol_200m").unwrap().materiaux {
            etat.ajouter(&cle_dans(IdBatiment::Labo, &m.objet), 1.0);
            etat.ajouter(&m.objet, m.quantite);
        }
        let pompes = etat.stock("pompe_1");
        jouer_avec(d, &mut etat, &chercher, T).unwrap();
        // Celle du Labo d'abord, puis cinq de l'Entrepôt.
        assert_eq!(etat.stock("pompe_1"), pompes - 5.0);
        assert_eq!(etat.stock(&cle_dans(IdBatiment::Labo, "pompe_1")), 0.0);
        etat.recherche = None;
        etat.recherches.insert("sous_sol_200m".into());
        // Deux lignes d'un robot : 400 kg/h chacune, pour les 200 du premier plafond. D2091 : chaque mine a le sien, et ses
        // propres recherches.
        etat.batiments.get_mut(&IdBatiment::Foreuse).unwrap().niveau = 10;
        etat.foreuse.robots = vec![3; 2];
        etat.commandement.baies = vec![2; 5];
        let debit = |e: &EtatBase| {
            let b = calculer_avec(d, e);
            b.machines[&IdBatiment::Foreuse].debit_h - b.vis_kg_h
        };
        let avant = debit(&etat);
        assert!(avant > 1.0, "{avant}");
        jouer_avec(d, &mut etat, &Action::RepartirProfondeurs, T).unwrap();
        assert_eq!((m_ligne(d, &etat, 0), m_ligne(d, &etat, 1)), (200, 50));
        assert!(debit(&etat) > 1.4 * avant, "{} {avant}", debit(&etat));
        etat.recherches.insert("sous_sol_200m#2".into());
        jouer_avec(d, &mut etat, &Action::RepartirProfondeurs, T).unwrap();
        assert!(debit(&etat) > 1.9 * avant, "{} {avant}", debit(&etat));
        // Rien de mieux à faire : le geste est refusé, et une ligne qui vient de changer attend (D838).
        assert!(repartition(d, &etat, T + 1).is_empty());
        assert_eq!(
            jouer_avec(d, &mut etat, &Action::RepartirProfondeurs, T + 1),
            Err(Refus::DemandeInvalide)
        );
    }

    #[test]
    fn une_recherche_se_paie_dure_et_ouvre_la_nappe() {
        let d = donnees();
        let mut etat = colon();
        let choisir = Action::ChoisirNappe { ligne: 0, nappe: 1 };
        assert_eq!(
            jouer_avec(d, &mut etat, &choisir, T),
            Err(Refus::RechercheRequise)
        );
        // La seconde nappe profonde attend la première.
        let profonde = Action::Rechercher {
            recherche: "nappe_a_500m".into(),
            acheter: false,
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &profonde, T),
            Err(Refus::RechercheRequise)
        );
        let recherche = Action::Rechercher {
            recherche: "nappe_a_50m".into(),
            acheter: false,
        };
        let f = fiche(d, "nappe_a_50m").unwrap();
        // D994 : elle se fait au Chantier, avec des robots ouvriers : sans robot dans l'inventaire, refusée ; ils s'achètent aussi (D2022).
        for g in 0..=GENERATIONS_ROBX {
            let cle = format!("robx_{g}");
            let n = etat.stock(&cle);
            etat.ajouter(&cle, -n);
        }
        // D1332 : elle se choisit d'abord au Labo.
        assert_eq!(
            jouer_avec(d, &mut etat, &recherche, T),
            Err(Refus::LaboRequis)
        );
        etat.batiments
            .get_mut(&crate::types::IdBatiment::Labo)
            .unwrap()
            .niveau = 1;
        assert_eq!(
            jouer_avec(d, &mut etat, &recherche, T),
            Err(Refus::ChantierRequis)
        );
        etat.batiments
            .get_mut(&crate::types::IdBatiment::Chantier)
            .unwrap()
            .niveau = 2;
        assert_eq!(
            jouer_avec(d, &mut etat, &recherche, T),
            Err(Refus::OuvriersManquants)
        );
        etat.ajouter("robx_1", f.robots as f64 + 1.0);
        jouer_avec(d, &mut etat, &recherche, T).unwrap();
        assert_eq!(etat.tx, 100_000 - f.prix_tx);
        assert_eq!(etat.stock("robx_1"), 1.0);
        let fin = etat.recherche.as_ref().unwrap().fin;
        assert_eq!(fin, T + duree(d, &etat, f));
        assert!(fin <= T + f.duree_s);
        // Une à la fois.
        let autre = Action::Rechercher {
            recherche: "gisement_50m".into(),
            acheter: true,
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &autre, T + 1),
            Err(Refus::RechercheEnCours)
        );
        crate::temps::avancer_avec(d, &mut etat, T + f.duree_s + 10);
        assert!(etat.recherches.contains("nappe_a_50m"));
        assert!(etat.recherche.is_none());
        assert_eq!(etat.stock("robx_1"), f.robots as f64 + 1.0);
        // D2022 : les ouvriers qui manquent s'achètent, et restent à la base ensuite.
        let g = fiche(d, "gisement_50m").unwrap();
        etat.ajouter("robx_1", 1.0 - etat.stock("robx_1"));
        let avant = etat.tx;
        let neufs = prix_ouvriers(d, &etat, g);
        assert_eq!(neufs, 400 * (i64::from(g.robots) - 1));
        let t = T + f.duree_s + 15;
        jouer_avec(d, &mut etat, &autre, t).unwrap();
        assert_eq!(etat.tx, avant - g.prix_tx - neufs);
        assert_eq!(etat.stock("robx_1"), 0.0);
        finir(d, &mut etat, t + g.duree_s);
        assert_eq!(etat.stock("robx_1"), f64::from(g.robots));
        jouer_avec(d, &mut etat, &choisir, T + f.duree_s + 20).unwrap();
        assert_eq!(etat.centrale.lignes[0].nappe, 1);
    }
}
