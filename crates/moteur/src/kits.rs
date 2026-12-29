//! D1606 : les kits de véhicule à niveau, et leur fusion.
//!
//! Preda (22/12) : « le fusionneur va permettre de fusionner plusieurs kits très complexes, comme des soutes, pour
//! épargner au joueur de monter progressivement les niveaux ; avec le fusionneur on va pouvoir avoir direct un kit soute
//! level 30 par exemple ».
//!
//! Le Constructeur fait des kits de niveau 1, un par emplacement de véhicule. Un kit de niveau n en vaut n × (n + 1) / 2 de
//! niveau 1 : le Fusionneur prend n'importe quels kits du même emplacement, rend un kit du niveau voulu, et la monnaie en
//! kits plus petits. Poser un kit met l'emplacement au niveau du kit, sans TX ni recharge.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Article, Donnees, FicheObjet, Ingredient, RecetteFaconneuse};
use crate::etat::EtatBase;
use crate::flottes;
use crate::types::{IdBatiment, Ligue};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesKits {
    /// Le Fusionneur fait des kits jusqu'au niveau `niveau_base` + son propre niveau.
    pub niveau_base: u32,
    /// Ce qu'il brûle : une cellule par tranche de `unites_par_cellule` kits de niveau 1 ajoutés au plus gros.
    pub cellule: String,
    pub unites_par_cellule: u32,
    /// D1627 : la première fusion à chaque multiple de ce niveau se fête à l'écran.
    pub palier_fete: u32,
    #[serde(rename = "kit")]
    pub kits: Vec<Kit>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    pub id: String,
    /// L'emplacement qu'il met à niveau : un équipement, ou la soute.
    pub equipement: String,
    /// Le rachat du kit de niveau 1, en TX ; ceux des autres niveaux suivent.
    pub vente: f64,
    pub duree: f64,
    pub entrees: Vec<Ingredient>,
}

/// Ce que vaut un kit de niveau `n`, en kits de niveau 1.
pub fn unites(n: u32) -> u32 {
    n * (n + 1) / 2
}

/// L'objet d'un kit à ce niveau (« kit_soute_n30 »).
pub fn objet(kit: &str, niveau: u32) -> String {
    format!("{kit}_n{niveau}")
}

/// Le kit et le niveau d'un objet.
pub fn lire<'a>(d: &'a Donnees, objet: &str) -> Option<(&'a Kit, u32)> {
    let (id, niveau) = objet.rsplit_once("_n")?;
    let niveau = niveau.parse().ok()?;
    let kit = d
        .production
        .fusionneur
        .kits
        .kits
        .iter()
        .find(|k| k.id == id)?;
    (1..=d.flottes.regles.niveau_max)
        .contains(&niveau)
        .then_some((kit, niveau))
}

/// Ajoute aux données les objets, le rachat et les recettes des kits.
pub fn deployer(d: &mut Donnees) {
    let max = d.flottes.regles.niveau_max;
    for k in d.production.fusionneur.kits.kits.clone() {
        for n in 1..=max {
            d.objets.objets.push(FicheObjet {
                id: objet(&k.id, n),
                categorie: "kit_vehicule".into(),
                vrac: false,
                poids_kg: 0.0,
                liquide: false,
            });
            d.metropole.articles.push(Article {
                objet: objet(&k.id, n),
                compagnie: crate::recyclage::COMPAGNIE.into(),
                ligue: None,
                aussi: Vec::new(),
                achat: None,
                vente: None,
                valeur: Some((k.vente * f64::from(unites(n))).round()),
                secours: false,
            });
        }
        d.production.constructeur.recettes.push(RecetteFaconneuse {
            id: objet(&k.id, 1),
            sortie: objet(&k.id, 1),
            quantite: 1.0,
            entrees: k.entrees.clone(),
            module: None,
            ligue: Some(Ligue::Worker),
            dechets: Vec::new(),
            duree: Some(k.duree),
            niveau: None,
            rayon: Some("kits".into()),
        });
    }
}

/// Ce qu'une fusion prend et rend, par niveau de kit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FusionKits {
    /// Le niveau du kit qui en sort.
    pub niveau: u32,
    pub prend: BTreeMap<u32, u32>,
    pub rend: BTreeMap<u32, u32>,
    pub cellules: u32,
    /// Ce qui manque, en kits de niveau 1 (0 : la fusion est possible).
    pub manque: u32,
}

/// Le plus haut niveau que ce Fusionneur sait faire.
pub fn niveau_possible(d: &Donnees, etat: &EtatBase) -> u32 {
    (d.production.fusionneur.kits.niveau_base + etat.niveau(IdBatiment::Fusionneur))
        .min(d.flottes.regles.niveau_max)
}

/// La fusion vers un kit de ce niveau avec les kits de l'Entrepôt : les plus gros d'abord, puis le plus petit qui
/// complète, et la monnaie en kits plus petits.
pub fn prevoir(d: &Donnees, etat: &EtatBase, kit: &str, niveau: u32) -> FusionKits {
    let vise = unites(niveau);
    let mut f = FusionKits {
        niveau,
        ..FusionKits::default()
    };
    let mut total = 0;
    let mut plus_gros = 0;
    let en_stock = |n: u32| etat.stock(&objet(kit, n)).floor().max(0.0) as u32;
    for n in (1..niveau).rev() {
        let u = unites(n);
        let prend = en_stock(n).min((vise - total) / u);
        if prend > 0 {
            f.prend.insert(n, prend);
            total += prend * u;
            plus_gros = plus_gros.max(u);
        }
    }
    if total < vise {
        // Un kit qui reste n'entrait plus : le plus petit d'entre eux suffit à compléter.
        let reste = (1..niveau).find(|n| en_stock(*n) > f.prend.get(n).copied().unwrap_or(0));
        match reste {
            Some(n) if total + unites(n) >= vise => {
                *f.prend.entry(n).or_insert(0) += 1;
                total += unites(n);
                plus_gros = plus_gros.max(unites(n));
            }
            _ => f.manque = vise - total,
        }
    }
    let mut monnaie = total.saturating_sub(vise);
    while monnaie > 0 {
        let n = (1..=niveau)
            .rev()
            .find(|&n| unites(n) <= monnaie)
            .unwrap_or(1);
        *f.rend.entry(n).or_insert(0) += 1;
        monnaie -= unites(n);
    }
    f.cellules = (vise - plus_gros.min(vise))
        .div_ceil(d.production.fusionneur.kits.unites_par_cellule.max(1));
    f
}

/// Toutes les fusions de ce kit, du niveau 2 au plus haut (l'écran du Fusionneur).
pub fn table(d: &Donnees, etat: &EtatBase, kit: &str) -> Vec<FusionKits> {
    (2..=d.flottes.regles.niveau_max)
        .map(|n| prevoir(d, etat, kit, n))
        .collect()
}

/// Fusionner des kits de l'Entrepôt en un kit de ce niveau.
pub fn fusionner(d: &Donnees, etat: &mut EtatBase, kit: &str, niveau: u32) -> Result<(), Refus> {
    let r = &d.production.fusionneur.kits;
    if !etat.connecte(IdBatiment::Fusionneur) || !r.kits.iter().any(|k| k.id == kit) {
        return Err(Refus::DemandeInvalide);
    }
    if niveau < 2 || niveau > d.flottes.regles.niveau_max {
        return Err(Refus::QuantiteInvalide);
    }
    if niveau > niveau_possible(d, etat) {
        return Err(Refus::AtelierTropBas);
    }
    let f = prevoir(d, etat, kit, niveau);
    let cellules = f64::from(f.cellules);
    if f.manque > 0 || etat.stock(&r.cellule) + 1e-9 < cellules {
        return Err(Refus::MateriauxInsuffisants);
    }
    etat.ajouter(&r.cellule, -cellules);
    for (n, q) in &f.prend {
        etat.ajouter(&objet(kit, *n), -f64::from(*q));
    }
    for (n, q) in &f.rend {
        etat.ajouter(&objet(kit, *n), f64::from(*q));
    }
    etat.ajouter(&objet(kit, niveau), 1.0);
    // D1627 : un palier atteint pour la première fois se fête.
    if niveau.is_multiple_of(r.palier_fete.max(1)) {
        crate::sorties::noter(etat, &objet(kit, niveau), etat.calcule_le);
    }
    Ok(())
}

/// Poser un kit de l'Entrepôt sur un véhicule, à la base : son emplacement passe au niveau du kit, sans attendre.
pub fn poser(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    position: usize,
    objet_kit: &str,
) -> Result<(), Refus> {
    let (kit, niveau) = lire(d, objet_kit).ok_or(Refus::ObjetRefuse)?;
    if etat.stock(objet_kit) < 1.0 - 1e-9 {
        return Err(Refus::ObjetAbsent);
    }
    let base = etat.position(d);
    let vaisseau = crate::actions::flotte_sur_place(d, etat, flotte, base)?
        .vaisseaux
        .get_mut(position)
        .ok_or(Refus::EmplacementInconnu)?;
    let present = if kit.equipement == flottes::SOUTE {
        !vaisseau.est_unite(d)
    } else {
        vaisseau.equipements.contains(&kit.equipement)
    };
    if !present {
        return Err(Refus::EmplacementInconnu);
    }
    if vaisseau.niveau(d, &kit.equipement) >= niveau {
        return Err(Refus::KitTropBas);
    }
    vaisseau.niveaux.insert(kit.equipement.clone(), niveau);
    vaisseau.recharges.remove(&kit.equipement);
    etat.ajouter(objet_kit, -1.0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    fn atelier(niveau: u32) -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.ligue = Some(Ligue::Worker);
        etat.installes.push(IdBatiment::Fusionneur);
        etat.batiments
            .get_mut(&IdBatiment::Fusionneur)
            .unwrap()
            .niveau = niveau;
        etat
    }

    /// Chaque emplacement qui se monte en niveau a son kit, et rien d'autre.
    #[test]
    fn un_kit_par_emplacement_a_niveau() {
        let d = donnees();
        let mut attendus: Vec<&str> = d
            .flottes
            .equipements
            .iter()
            .filter(|e| !e.unite && e.stockage_kg > 0.0)
            .map(|e| e.id.as_str())
            .collect();
        attendus.push(flottes::SOUTE);
        // La Cuve n'a pas de stockage propre, mais sa contenance suit son niveau (D1450).
        if !attendus.contains(&flottes::CUVE) {
            attendus.push(flottes::CUVE);
        }
        attendus.sort_unstable();
        let mut faits: Vec<&str> = d
            .production
            .fusionneur
            .kits
            .kits
            .iter()
            .map(|k| k.equipement.as_str())
            .collect();
        faits.sort_unstable();
        assert_eq!(faits, attendus);
        assert!(d.objet("kit_soute_n30").is_some());
        assert_eq!(lire(d, "kit_soute_n30").unwrap().1, 30);
        assert!(lire(d, "kit_soute_n31").is_none() && lire(d, "kit_fonderie").is_none());
    }

    /// La valeur en kits de niveau 1 est la même avant et après, quel que soit le mélange ; rien ne se perd.
    #[test]
    fn une_fusion_ne_perd_rien() {
        let d = donnees();
        let mut etat = atelier(20);
        etat.ajouter("cellule_energie", 100.0);
        for (n, q) in [(1, 7.0), (3, 2.0), (12, 3.0), (20, 2.0), (29, 1.0)] {
            etat.ajouter(&objet("kit_soute", n), q);
        }
        let valeur = |e: &EtatBase| -> u32 {
            (1..=30)
                .map(|n| unites(n) * e.stock(&objet("kit_soute", n)) as u32)
                .sum()
        };
        let avant = valeur(&etat);
        for niveau in [4, 15, 30, 30] {
            fusionner(d, &mut etat, "kit_soute", niveau).unwrap();
            assert_eq!(valeur(&etat), avant, "vers {niveau}");
            assert!(etat.stock(&objet("kit_soute", niveau)) >= 1.0);
        }
        assert!(etat.stock("cellule_energie") < 100.0);
        // Pas assez de kits : rien ne bouge.
        let sosie = etat.clone();
        assert_eq!(
            fusionner(d, &mut etat, "kit_soute", 30),
            Err(Refus::MateriauxInsuffisants)
        );
        assert_eq!(etat.entrepot, sosie.entrepot);
    }

    /// Un kit de niveau 30 demande un Fusionneur de niveau 20 ; 465 kits de niveau 1 le font d'un coup.
    #[test]
    fn un_kit_de_niveau_30_d_un_coup() {
        let d = donnees();
        let mut etat = atelier(19);
        etat.ajouter("cellule_energie", 30.0);
        etat.ajouter("kit_soute_n1", 465.0);
        assert_eq!(
            fusionner(d, &mut etat, "kit_soute", 30),
            Err(Refus::AtelierTropBas)
        );
        etat.batiments
            .get_mut(&IdBatiment::Fusionneur)
            .unwrap()
            .niveau = 20;
        fusionner(d, &mut etat, "kit_soute", 30).unwrap();
        assert_eq!(etat.stock("kit_soute_n1"), 0.0);
        assert_eq!(etat.stock("kit_soute_n30"), 1.0);
        assert_eq!(etat.stock("cellule_energie"), 6.0);
    }

    /// Posé, le kit met l'emplacement à son niveau sans recharge ; un kit plus bas est refusé et gardé.
    #[test]
    fn poser_un_kit() {
        let d = donnees();
        let mut etat = atelier(1);
        let mut flotte = flottes::Flotte::vide(etat.position(d));
        flotte
            .vaisseaux
            .push(flottes::Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![flotte];
        let avant = etat.flottes[0].vaisseaux[0].soute_max_kg(d);
        etat.ajouter("kit_soute_n30", 1.0);
        etat.ajouter("kit_soute_n5", 1.0);
        poser(d, &mut etat, 0, 0, "kit_soute_n30").unwrap();
        let v = &etat.flottes[0].vaisseaux[0];
        assert_eq!(v.niveau(d, flottes::SOUTE), 30);
        let gain = v.soute_max_kg(d) / avant;
        assert!((5.0..6.0).contains(&gain), "{gain}");
        assert!(!v.recharges.contains_key(flottes::SOUTE));
        assert_eq!(etat.stock("kit_soute_n30"), 0.0);
        assert_eq!(
            poser(d, &mut etat, 0, 0, "kit_soute_n5"),
            Err(Refus::KitTropBas)
        );
        assert_eq!(etat.stock("kit_soute_n5"), 1.0);
    }
}
