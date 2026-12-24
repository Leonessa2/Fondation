//! D1820 (Preda, 23/12 : « donner la possibilité d'installer des contre-mesures aux bastions, aux Superviseurs, à la
//! Métropole, à la Capitale et aux barrages, et laisser les mines, raffineries, usines, résidences sans protection ; les
//! Raiders auraient ainsi des cibles faciles et des cibles difficiles ») : ce que les missiles d'un Raider peuvent viser sur
//! une planète ennemie, et le système contre-mesure des structures de l'État.
//!
//! - Chaque sorte de cible a sa ligne dans `flottes.toml [[combat.missiles.cibles]]` : les points d'état qu'un missile lui
//!   ôte, le plancher sous lequel les missiles ne peuvent plus rien (il faut y envoyer une flotte), et les places de son
//!   magasin de contre-mesures (0 : elle ne peut pas en avoir).
//! - Un colon de la planète y dépose des missiles contre-mesure avec une flotte arrêtée devant, comme les rations d'une
//!   garnison (D1460) : le Trésor lui en paie une part. Le magasin est gardé par le serveur, pour toute la planète.
//! - Il part de lui-même, un missile contre-mesure par missile qui arrive, comme celui des Périmètres (`contremesures.rs`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::Combat;
use crate::contremesures::total;
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};

/// Une sorte de cible des missiles (`flottes.toml [[combat.missiles.cibles]]`). PROVISOIRE : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CibleMissile {
    /// `bastion`, `superviseur`, `metropole`, `capitale`, `barrage`, `couvee` (de sa planète), ou `infrastructure` (mine,
    /// raffinerie, usine, habitations).
    pub sorte: String,
    /// Les points d'état qu'un missile lui ôte, Gen I d'abord.
    pub pct: Vec<f64>,
    /// Les missiles ne la font jamais descendre sous cet état.
    pub plancher_pct: f64,
    /// Les missiles contre-mesure que tient son magasin (0 : elle ne peut pas en avoir).
    pub places: usize,
}

/// Le magasin d'une structure de sa planète, vu du colon ; le serveur l'écrit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MagasinEtat {
    pub places: usize,
    /// Les missiles contre-mesure qu'elle tient, par objet.
    pub charges: BTreeMap<String, f64>,
    pub point: Point,
}

/// Des contre-mesures déposées par un colon, que le serveur porte à la structure après l'action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DonContremesures {
    pub structure: String,
    pub objet: String,
    pub nombre: f64,
}

/// La sorte de cible de cette structure de la planète `ici` (`bastion:3`, `superviseur:1`, `metropole:x`, `capitale`,
/// `infra:x`) ; aucune si elle n'existe pas.
pub fn sorte(ici: &Donnees, id: &str) -> Option<&'static str> {
    if let Some(k) = crate::front::bastion_de(id) {
        return ici
            .carte
            .bastions
            .get(k)
            .map(|_| crate::structures::BASTION);
    }
    if let Some(i) = crate::infrastructures::de_cible(id) {
        if crate::barrages::numero(ici, i).is_some() {
            return Some(crate::barrages::SORTE);
        }
        return crate::infrastructures::attaquables(ici)
            .any(|m| m.id == i)
            .then_some(crate::structures::INFRASTRUCTURE);
    }
    crate::superviseurs::rang_de(ici, id).map(|_| crate::superviseurs::sorte_de(id))
}

/// Ce que les missiles font à cette structure.
pub fn fiche<'a>(ici: &'a Donnees, id: &str) -> Option<&'a CibleMissile> {
    let sorte = sorte(ici, id)?;
    let cibles = &ici.flottes.combat.missiles.cibles;
    cibles.iter().find(|c| c.sorte == sorte)
}

/// Où elle est.
pub fn point(ici: &Donnees, id: &str) -> Option<Point> {
    match crate::infrastructures::de_cible(id) {
        Some(i) if crate::barrages::numero(ici, i).is_some() => crate::barrages::point(ici, i),
        _ => crate::reparateurs_etat::point_cible(ici, id),
    }
}

/// Toutes les structures de la planète que des missiles peuvent viser.
pub fn cibles(ici: &Donnees) -> Vec<String> {
    let bastions = (0..ici.carte.bastions.len()).map(crate::front::cible);
    let etat = crate::superviseurs::structures(ici)
        .into_iter()
        .map(|(id, _)| id);
    let infras =
        crate::infrastructures::attaquables(ici).map(|m| crate::infrastructures::cible(&m.id));
    let barrages = (1..=crate::barrages::points(ici).len() as u8)
        .map(|n| crate::infrastructures::cible(&crate::barrages::id(n)));
    bastions.chain(etat).chain(infras).chain(barrages).collect()
}

/// Les magasins vides de celles qui peuvent avoir des contre-mesures.
pub fn magasins(ici: &Donnees) -> BTreeMap<String, MagasinEtat> {
    cibles(ici)
        .into_iter()
        .filter_map(|id| {
            let places = fiche(ici, &id)?.places;
            let point = point(ici, &id)?;
            let vide = MagasinEtat {
                places,
                charges: BTreeMap::new(),
                point,
            };
            (places > 0).then_some((id, vide))
        })
        .collect()
}

/// `Action::InstallerContremesures` : la flotte arrêtée devant la structure y dépose ses missiles contre-mesure, la plus
/// haute génération d'abord, autant qu'il y a de la place ; le Trésor de la planète en paie une part, dans la limite de sa
/// caisse.
pub fn installer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    structure: &str,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let la = etat
        .contremesures_etat
        .get(structure)
        .cloned()
        .ok_or(Refus::DemandeInvalide)?;
    let m = &d.flottes.combat.missiles;
    let soute = &mut crate::actions::flotte_sur_place(d, etat, flotte, la.point)?.soute;
    if total(m, soute) == 0 {
        return Err(Refus::ObjetAbsent);
    }
    let mut place = la.places.saturating_sub(total(m, &la.charges));
    if place == 0 {
        return Err(Refus::DepotPlein);
    }
    let mut poses = Vec::new();
    let mut paye = 0;
    for (g, objet) in m.contremesures.iter().enumerate().rev() {
        let porte = soute.get(objet).copied().unwrap_or(0.0);
        let n = (porte.floor().max(0.0) as usize).min(place);
        if n == 0 {
            continue;
        }
        place -= n;
        if porte - n as f64 <= crate::etat::EPSILON {
            soute.remove(objet);
        } else {
            soute.insert(objet.clone(), porte - n as f64);
        }
        paye += m.prime_tx.get(g).copied().unwrap_or(0) * n as i64;
        poses.push((objet.clone(), n));
    }
    let caisse = (etat.caisse.tresor_tx - etat.caisse.verse_tx).max(0);
    let prime = paye.min(caisse);
    etat.tx += prime;
    etat.caisse.verse_tx += prime;
    for (objet, n) in &poses {
        if let Some(la) = etat.contremesures_etat.get_mut(structure) {
            *la.charges.entry(objet.clone()).or_insert(0.0) += *n as f64;
        }
        etat.dons_contremesures.push(DonContremesures {
            structure: structure.to_string(),
            objet: objet.clone(),
            nombre: *n as f64,
        });
    }
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::ContremesuresPosees {
            structure: structure.to_string(),
            nombre: poses.iter().map(|(_, n)| n).sum(),
            tx: prime,
        },
    );
    Ok(())
}

/// Les contre-mesures que la structure a tirées dans ce combat, contre les missiles d'une flotte (son unité « bat »).
pub fn tirees(combat: &Combat) -> usize {
    crate::contremesures::tirees(&combat.unites, &combat.salves)
}

/// D1821 : la flotte de `etat` partie attaquer `cible` porte des missiles d'assaut : combien de contre-mesures la structure
/// tirera contre eux (le combat du départ, rejoué à l'identique).
pub fn a_tirer(
    d: &Donnees,
    etat: &EtatBase,
    numero: usize,
    cible: &crate::superviseurs::CibleInfra,
    arrivee: i64,
) -> usize {
    if cible.contremesures.is_empty() {
        return 0;
    }
    etat.flottes
        .get(numero)
        .and_then(|f| crate::combat::infrastructure_pertes(d, f, cible, (arrivee, numero)).2)
        .map_or(0, |(unites, _, salves)| {
            crate::contremesures::tirees(&unites, &salves)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de, PLANETES_OUVERTES};
    use crate::etat::TUTO_FINI;
    use crate::flottes::{Flotte, Vaisseau};

    /// Preda, 23/12 : bastions, Superviseurs, Métropoles, Capitale et barrages ont un magasin ; mines, raffineries, usines et
    /// habitations n'en ont pas.
    #[test]
    fn chaque_structure_a_sa_fiche() {
        for planete in PLANETES_OUVERTES {
            let ici = donnees_de(planete);
            let magasins = magasins(ici);
            for id in cibles(ici) {
                let f = fiche(ici, &id).unwrap_or_else(|| panic!("{planete} {id}"));
                assert!(point(ici, &id).is_some(), "{planete} {id}");
                assert_eq!(
                    f.pct.len(),
                    ici.flottes.combat.missiles.assaut.len(),
                    "{id}"
                );
                let nue = sorte(ici, &id) == Some(crate::structures::INFRASTRUCTURE);
                assert_eq!(f.places == 0, nue, "{planete} {id}");
                assert_eq!(magasins.contains_key(&id), !nue, "{planete} {id}");
                if sorte(ici, &id) == Some(crate::barrages::SORTE) {
                    assert!(f.plancher_pct >= crate::barrages::RUPTURE_PCT);
                }
            }
            for sorte in [
                "bastion",
                "superviseur",
                "metropole",
                "capitale",
                "barrage",
                "infrastructure",
            ] {
                let la = cibles(ici)
                    .iter()
                    .any(|id| super::sorte(ici, id) == Some(sorte));
                assert!(la, "{planete} {sorte}");
            }
        }
        assert_eq!(sorte(donnees(), "infra:inconnue"), None);
        assert_eq!(sorte(donnees(), "bastion:999"), None);
    }

    /// D1820 : une flotte arrêtée devant le Superviseur y dépose ce qui tient, la Gen II d'abord ; le Trésor en paie sa part.
    #[test]
    fn un_colon_arme_un_superviseur() {
        let d = donnees();
        let m = &d.flottes.combat.missiles;
        let cible = "superviseur:0";
        let point = point(d, cible).unwrap();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_FINI;
        etat.contremesures_etat = magasins(d);
        etat.caisse.tresor_tx = 1_000;
        let mut f = Flotte::vide(point);
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        f.soute = [
            (m.contremesures[0].clone(), 5.0),
            (m.contremesures[1].clone(), 4.0),
        ]
        .into();
        etat.flottes = vec![f];
        let tx = etat.tx;
        installer(d, &mut etat, 0, cible, 100).unwrap();
        let places = etat.contremesures_etat[cible].places;
        assert_eq!(total(m, &etat.contremesures_etat[cible].charges), places);
        // Quatre Gen II, puis deux Gen I ; trois Gen I restent à bord.
        assert_eq!(
            etat.contremesures_etat[cible].charges[&m.contremesures[1]],
            4.0
        );
        assert_eq!(
            etat.flottes[0].soute[&m.contremesures[0]],
            9.0 - places as f64
        );
        let paye = 4 * m.prime_tx[1] + (places as i64 - 4) * m.prime_tx[0];
        assert_eq!(
            (etat.tx - tx, etat.caisse.verse_tx),
            (paye.min(1_000), paye.min(1_000))
        );
        assert_eq!(
            etat.dons_contremesures
                .iter()
                .map(|x| x.nombre)
                .sum::<f64>(),
            places as f64
        );
        assert_eq!(
            installer(d, &mut etat, 0, cible, 100),
            Err(Refus::DepotPlein)
        );
        // Ailleurs, ou sur une mine : rien.
        assert!(installer(d, &mut etat, 0, "capitale", 100).is_err());
        let mine = crate::infrastructures::cible(
            &crate::infrastructures::attaquables(d).next().unwrap().id,
        );
        assert_eq!(
            installer(d, &mut etat, 0, &mine, 100),
            Err(Refus::DemandeInvalide)
        );
    }
}
