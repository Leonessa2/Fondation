//! D1636 (Preda, 22/12 : « ok mais dédié à la ligue Worker ») : les commandes spéciales. Chaque semaine, une compagnie prête son
//! matériel à l'Assembleuse et au Constructeur d'un Worker (D1585) et demande un prototype, avec une contrainte : un seul bras, une zone occupée, une
//! machine en panne, un métal imposé. Il faut repenser son montage.
//!
//! - Le prototype suffit : rien à fabriquer, rien à payer, et le montage sauvegardé de l'atelier ne bouge pas.
//! - Le serveur rejoue le prototype. Une, deux ou trois étoiles, chacune payée une fois ; on peut faire mieux jusqu'au terme.
//! - Les mêmes pour tous les Workers de la semaine : on peut comparer et en parler. Pas rendue, elle s'en va sans pénalité.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::commandes_jour;
use crate::commandes_metropoles;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::faconneuse::{self, MontageLigne};
use crate::montages::{self, PlanMontage};
use crate::programmes::{self, CasePlateau, Programme};
use crate::types::{IdBatiment, Ligue};

/// `donnees/speciales.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CatalogueSpeciales {
    pub regles: ReglesSpeciales,
    #[serde(rename = "speciale")]
    pub speciales: Vec<FicheSpeciale>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesSpeciales {
    /// Le temps qu'on a, en jours.
    #[ts(type = "number")]
    pub jours: i64,
    /// Les ateliers qui en reçoivent (D1585 : plus la Façonneuse, qui a l'épreuve de ligue).
    pub ateliers: Vec<IdBatiment>,
    /// Ce que paie chaque étoile, par kilo de roche que l'Excavation sort en une heure.
    pub valeur_tx: [f64; 3],
}

/// Ce qui départage deux prototypes : le plus petit gagne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MesureSpeciale {
    /// Les cases occupées sur le plateau.
    Cases,
    /// Les pas par objet (Assembleuse).
    Pas,
    /// Le temps de montage, en % du montage d'usine (Constructeur).
    Temps,
}

/// Une commande spéciale, et sa contrainte.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheSpeciale {
    pub id: String,
    pub client: String,
    pub batiment: IdBatiment,
    /// La recette de l'atelier, ou la pièce de la Façonneuse.
    pub recette: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub metal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub moule: Option<String>,
    /// Les bras prêtés (Assembleuse, Constructeur).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bras: Option<u32>,
    /// Les cases où rien ne se pose.
    #[serde(default)]
    pub bloquees: Vec<CasePlateau>,
    /// Les machines en panne (Façonneuse).
    #[serde(default)]
    pub interdites: Vec<String>,
    /// La part du métal qu'on peut perdre, en % (Façonneuse).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub perte_max: Option<f64>,
    pub mesure: MesureSpeciale,
    /// Une, deux, trois étoiles : la mesure à ne pas dépasser.
    pub paliers: [f64; 3],
}

/// Une commande spéciale en cours dans une base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct SpecialeOuverte {
    pub id: String,
    #[ts(type = "number")]
    pub fin: i64,
    /// Ce que paie chaque étoile, avant la taxe de la vente.
    #[ts(type = "[number, number, number]")]
    pub prix_tx: [i64; 3],
    /// Les étoiles déjà payées, et la mesure du meilleur prototype.
    #[serde(default)]
    pub etoiles: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub mieux: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Speciales {
    #[ts(type = "number")]
    pub semaine: i64,
    pub liste: Vec<SpecialeOuverte>,
}

impl Speciales {
    pub fn vide(&self) -> bool {
        self.liste.is_empty()
    }
}

/// Le prototype qu'on rend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "sorte", rename_all = "snake_case")]
pub enum Prototype {
    Ligne { montage: MontageLigne },
    Programme { programme: Programme },
    Plan { plan: PlanMontage },
}

pub fn fiche<'a>(d: &'a Donnees, id: &str) -> Option<&'a FicheSpeciale> {
    d.speciales.speciales.iter().find(|c| c.id == id)
}

/// Celle de cet atelier cette semaine-là : toutes y passent avant qu'une revienne.
fn de_la_semaine(d: &Donnees, batiment: IdBatiment, semaine: i64) -> Option<&FicheSpeciale> {
    let siennes: Vec<_> = d
        .speciales
        .speciales
        .iter()
        .filter(|c| c.batiment == batiment)
        .collect();
    let n = siennes.len() as i64;
    (n > 0).then(|| siennes[semaine.rem_euclid(n) as usize])
}

/// Seulement en ligue Worker, une fois la prise en main finie : une par atelier. Un atelier bâti dans la semaine a la sienne.
pub fn publier(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    if etat.ligue != Some(Ligue::Worker) || etat.tutoriel < TUTO_LIBRE {
        etat.speciales = Speciales::default();
        return;
    }
    let jours = d.speciales.regles.jours;
    let semaine = commandes_metropoles::semaine(d, maintenant).div_euclid(jours);
    if etat.speciales.semaine != semaine {
        etat.speciales = Speciales {
            semaine,
            liste: Vec::new(),
        };
    }
    for &b in &d.speciales.regles.ateliers {
        let Some(f) = de_la_semaine(d, b, semaine) else {
            continue;
        };
        if !etat.connecte(b) || etat.speciales.liste.iter().any(|c| c.id == f.id) {
            continue;
        }
        let roche_h = commandes_jour::roche_comptee(d, etat);
        etat.speciales.liste.push(SpecialeOuverte {
            id: f.id.clone(),
            fin: commandes_metropoles::debut(d, (semaine + 1) * jours),
            prix_tx: d
                .speciales
                .regles
                .valeur_tx
                .map(|v| (roche_h * v).round() as i64),
            etoiles: 0,
            mieux: None,
        });
    }
}

/// Le prototype rejoué : sa mesure, s'il respecte la commande.
pub fn mesurer(d: &Donnees, f: &FicheSpeciale, prototype: &Prototype) -> Result<f64, Refus> {
    let libre = |x: i32, y: i32| {
        !f.bloquees
            .iter()
            .any(|c| (i32::from(c.x), i32::from(c.y)) == (x, y))
    };
    match (f.batiment, prototype) {
        (IdBatiment::Faconneuse, Prototype::Ligne { montage }) => {
            let p = &montage.plan;
            let voulu = |v: &Option<String>, a: &str| v.as_deref().is_none_or(|v| v == a);
            if montage.piece != f.recette
                || !voulu(&f.metal, &montage.metal)
                || !voulu(&f.moule, &montage.moule)
                || p.grille
                    .iter()
                    .any(|c| f.interdites.contains(&c.k) || !libre(c.x, c.y))
                || !libre(p.entree.x, p.entree.y)
                || !libre(p.sortie.x, p.sortie.y)
            {
                return Err(Refus::DemandeInvalide);
            }
            let m = faconneuse::prototype(d, montage)?;
            if f.perte_max.is_some_and(|p| m.perte * 100.0 > p + 1e-6) {
                return Err(Refus::LigneNonConforme);
            }
            match f.mesure {
                MesureSpeciale::Cases => Ok(f64::from(m.cases)),
                _ => Err(Refus::DemandeInvalide),
            }
        }
        (IdBatiment::Assembleuse, Prototype::Programme { programme: p }) => {
            let m = programmes::modele(d, &f.recette).ok_or(Refus::RecetteInconnue)?;
            let cases = p.cases.iter().map(|c| (c.x, c.y));
            let ports = p.entrees.iter().chain([&p.sortie]).map(|c| (c.x, c.y));
            let socles = p.bras.iter().map(|b| (b.x, b.y));
            if !programmes::permis(d, &m, p, f.bras.unwrap_or(2) as usize)
                || !cases
                    .chain(ports)
                    .chain(socles)
                    .all(|(x, y)| libre(x.into(), y.into()))
            {
                return Err(Refus::DemandeInvalide);
            }
            let pas = programmes::essayer(d, &m, p).map_err(|_| Refus::MontageIncomplet)?;
            match f.mesure {
                MesureSpeciale::Pas => Ok(pas),
                MesureSpeciale::Cases => Ok(p.cases.len() as f64),
                _ => Err(Refus::DemandeInvalide),
            }
        }
        (IdBatiment::Constructeur, Prototype::Plan { plan }) => {
            let au_travail = plan.bras.iter().filter(|b| !b.is_empty()).count();
            if au_travail > f.bras.unwrap_or(2) as usize {
                return Err(Refus::DemandeInvalide);
            }
            let x = montages::derouler(d, &f.recette, plan).ok_or(Refus::DemandeInvalide)?;
            if !x.complet {
                return Err(Refus::MontageIncomplet);
            }
            match f.mesure {
                MesureSpeciale::Temps => Ok(x.total * 100.0),
                _ => Err(Refus::DemandeInvalide),
            }
        }
        _ => Err(Refus::DemandeInvalide),
    }
}

/// De 0 à 3 étoiles pour cette mesure.
pub fn etoiles(f: &FicheSpeciale, mesure: f64) -> u32 {
    f.paliers.iter().filter(|p| mesure <= **p + 1e-6).count() as u32
}

/// Rendre un prototype : les étoiles nouvelles sont payées, taxe et prêts retirés.
pub fn rendre(
    d: &Donnees,
    etat: &mut EtatBase,
    id: &str,
    prototype: &Prototype,
    maintenant: i64,
) -> Result<(), Refus> {
    let i = etat
        .speciales
        .liste
        .iter()
        .position(|c| c.id == id && c.fin > maintenant)
        .ok_or(Refus::DemandeInvalide)?;
    let f = fiche(d, id).ok_or(Refus::DemandeInvalide)?;
    let mesure = mesurer(d, f, prototype)?;
    let n = etoiles(f, mesure);
    if n == 0 {
        return Err(Refus::MontageIncomplet);
    }
    let c = &mut etat.speciales.liste[i];
    c.mieux = Some(c.mieux.map_or(mesure, |m| m.min(mesure)));
    if n > c.etoiles {
        let du: i64 = c.prix_tx[c.etoiles as usize..n as usize].iter().sum();
        c.etoiles = n;
        commandes_jour::encaisser(d, etat, du, maintenant);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::ateliers::tests::chaine;
    use crate::donnees::donnees;
    use crate::temps;

    const JOUR: i64 = 86_400;

    #[derive(Deserialize)]
    struct Preuve {
        commande: String,
        prototype: Prototype,
    }

    /// Un prototype à trois étoiles ; au Constructeur, le meilleur plan que le moteur sait trouver.
    fn preuve(d: &Donnees, f: &FicheSpeciale) -> Prototype {
        if f.batiment == IdBatiment::Constructeur {
            let plan = montages::meilleur(d, &f.recette, f.bras.unwrap() as usize).1;
            return Prototype::Plan { plan };
        }
        let liste: Vec<Preuve> =
            serde_json::from_str(include_str!("speciales_preuves.json")).unwrap();
        let p = liste.into_iter().find(|p| p.commande == f.id);
        p.unwrap_or_else(|| panic!("{} sans preuve", f.id))
            .prototype
    }

    /// Chaque commande a ses trois étoiles, à la portée de quelqu'un, et ses paliers vont du plus facile au plus dur.
    #[test]
    fn chaque_commande_a_trois_etoiles_prouvees() {
        let d = donnees();
        let mut ids = std::collections::BTreeSet::new();
        let mut erreurs = Vec::new();
        for b in &d.speciales.regles.ateliers {
            assert!(de_la_semaine(d, *b, 0).is_some(), "{b:?} sans commande");
        }
        for f in &d.speciales.speciales {
            assert!(ids.insert(&f.id), "{} en double", f.id);
            assert!(f.paliers[0] > f.paliers[1] && f.paliers[1] > f.paliers[2]);
            match mesurer(d, f, &preuve(d, f)) {
                Ok(m) if etoiles(f, m) == 3 => {}
                autre => erreurs.push(format!("{} : {autre:?} pour {:?}", f.id, f.paliers)),
            }
        }
        assert!(erreurs.is_empty(), "{erreurs:#?}");
    }

    /// Au Constructeur, cliquer les étapes dans l'ordre donne une étoile : les deux autres se cherchent.
    #[test]
    fn cliquer_dans_l_ordre_donne_une_etoile() {
        let d = donnees();
        for f in &d.speciales.speciales {
            if f.batiment == IdBatiment::Constructeur {
                let m = 100.0 * montages::tests::evident(d, &f.recette, f.bras.unwrap() as usize);
                assert_eq!(etoiles(f, m), 1, "{} : {m:.1}", f.id);
            }
        }
    }

    /// Un plan du carnet de la Façonneuse donne deux étoiles au plus : la troisième se cherche.
    #[test]
    fn le_carnet_ne_donne_pas_trois_etoiles() {
        let d = donnees();
        let siens = d.speciales.speciales.iter();
        for f in siens.filter(|f| f.batiment == IdBatiment::Faconneuse) {
            let connus = faconneuse::exemples().iter().map(|e| e.1.clone());
            for mut montage in connus.filter(|m| m.piece == f.recette) {
                montage.metal = f.metal.clone().unwrap();
                if let Ok(m) = mesurer(d, f, &Prototype::Ligne { montage }) {
                    assert!(etoiles(f, m) < 3, "{} : {m}", f.id);
                }
            }
        }
    }

    /// Le montage tout prêt de l'Assembleuse ne rentre pas : il faut en faire un autre.
    #[test]
    fn le_montage_tout_pret_est_refuse() {
        let d = donnees();
        let siens = d.speciales.speciales.iter();
        for f in siens.filter(|f| f.batiment == IdBatiment::Assembleuse) {
            let m = programmes::modele(d, &f.recette).unwrap();
            for programme in [programmes::usine(d, &m), programmes::a_deux_bras(d, &m)] {
                let p = Prototype::Programme { programme };
                assert_eq!(mesurer(d, f, &p), Err(Refus::DemandeInvalide), "{}", f.id);
            }
        }
    }

    /// Une par atelier et par semaine, pour les Workers seulement ; chaque étoile se paie une fois.
    #[test]
    fn rendre_une_commande_speciale() {
        let d = donnees();
        let mut etat = chaine(&[]);
        temps::avancer(&mut etat, JOUR);
        let liste = etat.speciales.liste.clone();
        assert!(!liste.is_empty());
        // D1585 : la Façonneuse a l'épreuve de ligue, pas de commande spéciale.
        assert!(liste
            .iter()
            .all(|c| fiche(d, &c.id).unwrap().batiment != IdBatiment::Faconneuse));
        let c = liste
            .iter()
            .find(|c| fiche(d, &c.id).unwrap().batiment == IdBatiment::Assembleuse)
            .expect("une pour l'Assembleuse")
            .clone();
        let rendre = Action::RendreSpeciale {
            commande: c.id.clone(),
            prototype: preuve(d, fiche(d, &c.id).unwrap()),
        };
        let tx = etat.tx;
        jouer(&mut etat, &rendre, JOUR).unwrap();
        let gagne = etat.tx - tx;
        let tout: i64 = c.prix_tx.iter().sum();
        assert!(gagne > tout / 2 && gagne <= tout, "{gagne} sur {tout}");
        let ici = |e: &EtatBase| e.speciales.liste.iter().find(|x| x.id == c.id).cloned();
        assert_eq!(ici(&etat).unwrap().etoiles, 3);
        // Rendue deux fois, elle ne se paie qu'une.
        jouer(&mut etat, &rendre, JOUR).unwrap();
        assert_eq!(etat.tx, tx + gagne);
        // À son terme, une autre la remplace.
        temps::avancer(&mut etat, c.fin + 60);
        assert!(ici(&etat).is_none() && !etat.speciales.vide());
        assert!(jouer(&mut etat, &rendre, c.fin + 60).is_err());
        // Un Raider n'en a pas.
        etat.ligue = Some(Ligue::Raider);
        temps::avancer(&mut etat, c.fin + 120);
        assert!(etat.speciales.vide());
    }
}
