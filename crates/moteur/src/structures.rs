//! D1112 (Preda, 15/12 : « comme pour les véhicules, je dois voir sur les fiches couvée, Superviseur, Métropole,
//! Capitale, mon avant-poste, etc. le niveau, la puissance, le blindage, le type de défense, le type d'attaque, l'état.
//! Uniformise tout pour qu'on ait un système cohérent » ; « CAPITALE > MÉTROPOLE > BASTION / Couvée > Superviseur >
//! Colonie > Marché Noir ») : le modèle commun des structures.
//!
//! Une structure se bat comme un véhicule : elle a des **points de défense** (chacun vaut `blindage_point_chassis` de
//! blindage, comme ceux d'un châssis), l'armure **Fortifiée** des bâtiments, une **santé** (en véhicules de référence de
//! `pv_reference` PV) et des **tourelles** (du système terran), qui font sa puissance. Ses points de défense et sa santé
//! montent avec son **niveau** : la somme des niveaux de ses bâtiments (la colonie : ceux du colon ; la couvée : ses
//! cinq bâtiments ; un bastion, un Superviseur, une Métropole, la Capitale : leurs bâtiments d'État). Chaque sorte a
//! ses chiffres au niveau le plus bas et au plus haut, en ligne droite entre les deux, et la hiérarchie de Preda
//! tient aux deux bouts. PROVISOIRE (Q-K202) : tous ces chiffres.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::armes::{Armure, Attaque};
use crate::donnees::Donnees;

/// Une sorte de structure.
pub const CAPITALE: &str = "capitale";
pub const METROPOLE: &str = "metropole";
pub const BASTION: &str = "bastion";
pub const COUVEE: &str = "couvee";
/// D1125 : le nid d'un bastion infecté (la solidité d'une couvée avant D1125 : une flotte assez forte le nettoie).
pub const NID: &str = "nid";
/// D1157 : une infrastructure de la carte (mine, raffinerie pétrolière, usine de munitions, habitations).
pub const INFRASTRUCTURE: &str = "infrastructure";
pub const SUPERVISEUR: &str = "superviseur";
pub const COLONIE: &str = "colonie";
pub const MARCHE_NOIR: &str = "marche_noir";

/// Les chiffres d'une sorte de structure (bloc `[[combat.structures]]` de `donnees/flottes.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheStructure {
    pub id: String,
    /// Son niveau (la somme des niveaux de ses bâtiments) le plus bas et le plus haut.
    pub niveaux: [u32; 2],
    /// Ses points de défense à ces deux niveaux.
    pub defense: [f64; 2],
    /// Sa santé au combat (en véhicules de référence) à ces deux niveaux.
    pub pv: [f64; 2],
    /// Ses tourelles, quand elles ne viennent pas d'ailleurs (la colonie : son Périmètre ; un bastion : sa garnison ;
    /// une couvée : sa Frontière).
    #[serde(default)]
    pub tourelles: Vec<String>,
}

impl FicheStructure {
    /// La part du chemin entre son niveau le plus bas et le plus haut.
    fn part(&self, niveau: u32) -> f64 {
        let [bas, haut] = self.niveaux;
        if haut <= bas {
            return 0.0;
        }
        (f64::from(niveau.saturating_sub(bas)) / f64::from(haut - bas)).clamp(0.0, 1.0)
    }

    /// Ses points de défense à ce niveau.
    pub fn defense(&self, niveau: u32) -> f64 {
        let t = self.part(niveau);
        self.defense[0] + (self.defense[1] - self.defense[0]) * t
    }

    /// Sa santé au combat à ce niveau.
    pub fn pv(&self, niveau: u32) -> f64 {
        let t = self.part(niveau);
        self.pv[0] + (self.pv[1] - self.pv[0]) * t
    }
}

/// Le résumé de combat d'une unité, le même pour un véhicule et pour une structure : ce que montrent toutes les fiches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResumeCombat {
    pub niveau: u32,
    /// Sa puissance : les points de ses armes tirés à chaque salve (tourelles × leurs tirs, arme de bord), cadence
    /// comprise.
    pub puissance: f64,
    pub defense_points: f64,
    /// Son blindage, en points, et la part des dégâts qu'il arrête.
    pub blindage: f64,
    pub blindage_pct: f64,
    pub armure: Armure,
    /// Ses types d'attaque (aucun : elle ne tire pas).
    pub attaques: Vec<Attaque>,
    /// Sa santé au combat, en PV.
    pub pv: f64,
    pub etat_pct: f64,
}

/// La fiche d'une sorte de structure.
pub fn fiche<'a>(d: &'a Donnees, sorte: &str) -> Option<&'a FicheStructure> {
    d.flottes.combat.structures.iter().find(|f| f.id == sorte)
}

/// La part des dégâts qu'arrêtent `points` de blindage (la règle des véhicules, D973).
pub fn arret(d: &Donnees, points: f64) -> f64 {
    let r = &d.flottes.combat;
    (points / (points + r.blindage_moitie).max(1e-9)).clamp(0.0, r.blindage_max)
}

/// Le blindage (points) de tant de points de défense.
pub fn blindage(d: &Donnees, defense: f64) -> f64 {
    defense * d.flottes.combat.blindage_point_chassis
}

/// La puissance et les types d'attaque d'une liste de tourelles (`couvee` : à la puissance des couvées).
pub fn armement(d: &Donnees, tourelles: &[String], couvee: bool) -> (f64, Vec<Attaque>) {
    let r = &d.flottes.tourelles;
    let mut puissance = 0.0;
    let mut attaques = Vec::new();
    for objet in tourelles {
        let Some(t) = crate::armes::lire(r, objet) else {
            continue;
        };
        // D1109 : une tourelle de couvée a la puissance des couvées ; les autres, celle de leur génération.
        let points = if couvee {
            d.front
                .couvee
                .tourelles
                .puissance
                .get((t.generation as usize).max(1) - 1)
                .copied()
        } else {
            r.puissance.get(t.generation as usize).copied()
        }
        .unwrap_or_default();
        puissance += points * f64::from(crate::armes::tirs(r, &t));
        if !attaques.contains(&t.famille.attaque) {
            attaques.push(t.famille.attaque);
        }
    }
    attaques.sort();
    (puissance, attaques)
}

/// Le résumé de combat d'une structure de cette sorte, à ce niveau, avec ces tourelles (vide : celles de sa fiche),
/// dans cet état.
pub fn resume(
    d: &Donnees,
    sorte: &str,
    niveau: u32,
    tourelles: &[String],
    etat_pct: f64,
) -> Option<ResumeCombat> {
    let f = fiche(d, sorte)?;
    let liste = if tourelles.is_empty() {
        &f.tourelles[..]
    } else {
        tourelles
    };
    let (puissance, attaques) = armement(d, liste, sorte == COUVEE);
    let defense = f.defense(niveau);
    let b = blindage(d, defense);
    Some(ResumeCombat {
        niveau,
        puissance,
        defense_points: defense,
        blindage: b,
        blindage_pct: arret(d, b) * 100.0,
        armure: d.flottes.combat.armure_batiments,
        attaques,
        pv: f.pv(niveau) * d.flottes.combat.pv_reference,
        etat_pct,
    })
}

/// Le résumé de combat d'un véhicule : le même que celui d'une structure (son niveau : la somme des niveaux de sa soute
/// et de ses équipements).
pub fn resume_vehicule(d: &Donnees, v: &crate::flottes::Vaisseau) -> ResumeCombat {
    let r = &d.flottes.combat;
    let fiche = d.flottes.vaisseau(&v.modele);
    let niveau = v.niveau(d, crate::flottes::SOUTE)
        + v.equipements.iter().map(|e| v.niveau(d, e)).sum::<u32>();
    let cadence = fiche.map_or(1.0, |f| f.cadence);
    let mut puissance = 0.0;
    let mut attaques = Vec::new();
    for (objet, &quantite) in v
        .equipements
        .iter()
        .filter_map(|e| v.contenus.get(e))
        .flatten()
    {
        let Some(apport) = d.flottes.apport(objet).filter(|a| a.puissance > 0.0) else {
            continue;
        };
        puissance += apport.puissance * quantite;
        let attaque = crate::armes::lire(&d.flottes.tourelles, objet)
            .map_or(Attaque::Normale, |t| t.famille.attaque);
        if !attaques.contains(&attaque) {
            attaques.push(attaque);
        }
    }
    let bord = v.attaque_de_bord(d);
    if let (Some(f), true) = (fiche, bord > 0.0) {
        puissance += bord;
        if !attaques.contains(&f.attaque) {
            attaques.push(f.attaque);
        }
    }
    attaques.sort();
    let (armure, plaques) = v.armure_et_plaques(d);
    let defense = fiche.map_or(0.0, |f| f.defense_points);
    let b = fiche.map_or(0.0, |f| f.blindage)
        + v.equipements
            .iter()
            .filter_map(|e| d.flottes.equipement(e))
            .map(|e| e.blindage)
            .sum::<f64>()
        + plaques
        + blindage(d, defense);
    ResumeCombat {
        niveau,
        puissance: puissance * cadence,
        defense_points: defense,
        blindage: b,
        blindage_pct: arret(d, b) * 100.0,
        armure,
        attaques,
        pv: fiche.map_or(r.pv_reference, |f| f.pv),
        etat_pct: 100.0 - v.degats_pct.clamp(0.0, 100.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D1112 : la hiérarchie de Preda tient au niveau le plus bas et au plus haut de chaque sorte : Capitale >
    /// Métropole > Bastion = Couvée > Superviseur > Colonie > Marché noir, en défense et en santé ; tout est Fortifié.
    #[test]
    fn la_hierarchie_des_structures_tient() {
        let d = donnees();
        let ordre = [
            [CAPITALE].as_slice(),
            &[METROPOLE],
            &[BASTION, COUVEE],
            &[SUPERVISEUR],
            &[COLONIE],
            &[MARCHE_NOIR],
        ];
        for bout in 0..2 {
            let chiffres = |s: &str| {
                let f = fiche(d, s).unwrap_or_else(|| panic!("{s}"));
                let n = f.niveaux[bout];
                let r = resume(d, s, n, &[], 100.0).unwrap();
                (r.defense_points, r.pv, r.puissance)
            };
            // Les points de défense suivent la hiérarchie ; la santé aussi, sauf la couvée qui se bat jusqu'au bout.
            for paire in ordre.windows(2) {
                for &haut in paire[0] {
                    for &bas in paire[1] {
                        let (h, b) = (chiffres(haut), chiffres(bas));
                        assert!(h.0 >= b.0, "{haut} {h:?} / {bas} {b:?}");
                        if haut != COUVEE && bas != COUVEE {
                            assert!(h.1 > b.1, "{haut} {h:?} / {bas} {b:?}");
                        }
                    }
                }
            }
            assert_eq!(chiffres(BASTION).0, chiffres(COUVEE).0);
        }
        // La puissance (les tourelles) suit aussi : Capitale > Métropole > bastion à sa garnison pleine > Superviseur.
        let garnison = &d.front.garnison.tourelles;
        let p = |s: &str, t: &[String]| resume(d, s, 1, t, 100.0).unwrap().puissance;
        assert!(p(CAPITALE, &[]) > p(METROPOLE, &[]));
        assert!(p(METROPOLE, &[]) > p(BASTION, garnison));
        assert!(p(BASTION, garnison) > p(SUPERVISEUR, &[]));
        assert!(p(SUPERVISEUR, &[]) > p(MARCHE_NOIR, &[]));
        let r = resume(d, SUPERVISEUR, 30, &[], 80.0).unwrap();
        assert_eq!(r.armure, Armure::Fortifiee);
        assert!(r.puissance > 0.0 && !r.attaques.is_empty());
        assert!(r.blindage_pct > 0.0 && r.blindage_pct <= 60.0);
    }

    /// D1112 : le résumé d'un véhicule suit les mêmes règles (le Fox : 3 points d'attaque × 8, cadence 1,2).
    #[test]
    fn le_resume_d_un_vehicule() {
        let d = donnees();
        let mut v = crate::flottes::Vaisseau::d_usine(d, "buggy");
        let nu = resume_vehicule(d, &v);
        assert_eq!(nu.puissance, 0.0);
        // D1792 : un Poste de combat vide ne vaut rien ; avec une tourelle, le châssis y ajoute ses points d'attaque.
        v.equipements.push("veh_combat".into());
        assert_eq!(resume_vehicule(d, &v).puissance, 0.0);
        let tourelle = crate::armes::objet("percante", 1);
        let seule = d.flottes.apport(&tourelle).unwrap().puissance;
        v.contenus
            .insert("veh_combat".into(), [(tourelle, 1.0)].into());
        let arme = resume_vehicule(d, &v);
        assert!((arme.puissance - (seule + 3.0 * 8.0) * 1.2).abs() < 1e-9);
        assert_eq!(arme.attaques, vec![Attaque::Percante]);
        assert_eq!(arme.armure, Armure::Legere);
        assert!(arme.niveau > nu.niveau);
    }
}
