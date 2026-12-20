//! Éteindre les feux (BIBLE §14, D815, D827, D332 à D334, D853) : dès qu'un feu brûle sur la planète, une
//! flotte arrêtée dans une Métropole y remplit gratuitement d'eau les cuves de ses véhicules (un module du
//! Stockeur, du Ravitailleur et du Logistique). Une cuve pleine = un largage : en vol au-dessus du feu, ou au
//! sol arrêtée à son bord ; il éteint les flammes à moins de 2 km du feu visé, pour toute la planète, et la
//! forêt mouillée ne reprend pas feu un temps. Le reste du feu brûle et avance. Le serveur garde les feux
//! éteints de chaque planète et les écrit dans la base avant chaque action.

use crate::actions::Refus;
use crate::dangers::{self, Danger};
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::journal::{noter, Evenement};
use crate::trajets;

/// Remplir d'eau les cuves de la flotte, arrêtée dans une Métropole de la planète, pendant qu'un feu
/// brûle : gratuit. Rend les litres chargés.
pub fn charger_eau(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    maintenant: i64,
) -> Result<f64, Refus> {
    let r = d
        .dangers
        .tempete_solaire
        .as_ref()
        .ok_or(Refus::DemandeInvalide)?;
    if !dangers::actifs_sans(d, &etat.feux_eteints, maintenant)
        .iter()
        .any(|g| g.sorte == r.feu)
    {
        return Err(Refus::AucunFeu);
    }
    let f = etat
        .flottes
        .get_mut(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if f.trajet.is_some() || f.saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    let Some(ville) = d
        .carte
        .villes
        .iter()
        .find(|(_, lieu)| f.est_a(d, **lieu))
        .map(|(id, _)| id.clone())
    else {
        return Err(Refus::PasSurPlace);
    };
    // D829 : une Métropole sabotée à 0 % ne donne plus d'eau.
    if etat
        .structures_hs
        .contains(&crate::superviseurs::metropole(&ville))
    {
        return Err(Refus::StructureHorsService);
    }
    let poids = d.poids_kg(&r.eau.objet).max(1e-9);
    let mut cuves = 0;
    let mut litres = 0.0;
    for v in f.vaisseaux.iter_mut() {
        if !v.equipements.contains(&r.eau.cuve) {
            continue;
        }
        cuves += 1;
        let place =
            ((v.stockage_kg(d, &r.eau.cuve) - v.contenu_kg(d, &r.eau.cuve)) / poids).floor();
        if place >= 1.0 {
            let contenu = v.contenus.entry(r.eau.cuve.clone()).or_default();
            *contenu.entry(r.eau.objet.clone()).or_insert(0.0) += place;
            litres += place;
        }
    }
    if cuves == 0 {
        return Err(Refus::PasDeCuve);
    }
    if litres < 1.0 {
        return Err(Refus::CuvesPleines);
    }
    noter(etat, maintenant, Evenement::EauChargee { litres });
    Ok(litres)
}

/// Le feu `feu`, encore allumé à `t`.
fn feu_allume(d: &Donnees, etat: &EtatBase, feu: &str, t: i64) -> Option<Danger> {
    let r = d.dangers.tempete_solaire.as_ref()?;
    dangers::actifs_sans(d, &etat.feux_eteints, t)
        .into_iter()
        .find(|g| g.id == feu && g.sorte == r.feu)
}

/// Le rang du premier véhicule de la flotte dont la cuve est pleine (D334).
pub fn cuve_pleine(d: &Donnees, f: &crate::flottes::Flotte) -> Option<usize> {
    let r = d.dangers.tempete_solaire.as_ref()?;
    let poids = d.poids_kg(&r.eau.objet).max(1e-9);
    f.vaisseaux.iter().position(|v| {
        v.equipements.contains(&r.eau.cuve)
            && v.contenu_kg(d, &r.eau.cuve) + poids > v.stockage_kg(d, &r.eau.cuve) - 1e-6
    })
}

/// Vider une cuve pleine sur le feu `feu` (D332 à D334) : en vol au-dessus de lui, au sol arrêtée à son
/// bord. Éteint, pour toute la planète, les feux à moins de 2 km de lui, et mouille la forêt : ceux qui s'y
/// allumeraient bientôt ne s'allument pas. Rend le foyer du feu visé.
pub fn eteindre(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    feu: &str,
    maintenant: i64,
) -> Result<String, Refus> {
    let r = d
        .dangers
        .tempete_solaire
        .as_ref()
        .ok_or(Refus::DemandeInvalide)?;
    let g = feu_allume(d, etat, feu, maintenant).ok_or(Refus::DemandeInvalide)?;
    let rayon = d.dangers.sorte(&g.sorte).map_or(0.0, |s| s.rayon_u);
    let f = etat
        .flottes
        .get_mut(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if f.trajet.is_some() || f.saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    // D332 : en vol, on largue au-dessus du feu ; au sol, on arrose depuis le bord.
    let portee = if f.vole(d) {
        rayon
    } else {
        rayon + r.eau.portee_u
    };
    if trajets::distance(f.position, g.point) > portee + 1e-6 {
        return Err(Refus::PasSurPlace);
    }
    let rang = cuve_pleine(d, f).ok_or(Refus::PasAssezDEau)?;
    if let Some(contenu) = f.vaisseaux[rang].contenus.get_mut(&r.eau.cuve) {
        contenu.remove(&r.eau.objet);
    }
    for autre in dangers::entre(d, maintenant, maintenant + r.eau.mouillee_s) {
        if autre.sorte == r.feu
            && trajets::distance(autre.point, g.point) <= r.eau.rayon_u
            && !dangers::eteint(&etat.feux_eteints, &autre, maintenant)
        {
            etat.feux_eteints.insert(autre.id, maintenant);
        }
    }
    etat.feux_eteints.entry(g.id.clone()).or_insert(maintenant);
    let foyer = dangers::foyer(&g.id).to_string();
    let brasier = foyer.starts_with("brasier-");
    noter(etat, maintenant, Evenement::FeuEteint { brasier });
    // D1139 : éteindre un feu rapporte de la réputation.
    let gain = d.capitale.reputation.feu;
    crate::capitale::reputation(etat, "feu", gain, maintenant);
    Ok(foyer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::donnees::donnees;
    use crate::flottes::{Flotte, Vaisseau};

    /// Une base hors prise en main, avec une flotte de ces véhicules d'usine arrêtée à `point`.
    fn base_avec_flotte(point: crate::donnees::Point, modeles: &[&str]) -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let mut f = Flotte::vide(point);
        for m in modeles {
            f.vaisseaux.push(Vaisseau::d_usine(d, m));
        }
        etat.flottes = vec![f];
        etat
    }

    /// Le Ravitailleur roule : son Propulseur d'usine remplacé par un Moteur.
    fn au_sol(v: &mut Vaisseau) {
        v.equipements.retain(|e| e != "veh_turbine");
        v.contenus.remove("veh_turbine");
        v.equipements.push("veh_moteur".into());
        v.contenus
            .insert("veh_moteur".into(), [("moteur_m4".to_string(), 1.0)].into());
    }

    /// D332 : la cuve ne se pose que sur un Stockeur, un Ravitailleur ou un Logistique ; pleine d'eau, le
    /// véhicule part encore.
    #[test]
    /// D1340 : la Cuve est aussi le Réservoir : elle se pose sur tous les véhicules.
    fn la_cuve_se_pose_sur_tous_les_vehicules() {
        let d = donnees();
        let ville = *d.carte.villes.values().next().unwrap();
        for (modele, pose) in [
            ("buggy", true),
            ("chasseur", true),
            ("cargo", true),
            ("ravitailleur", true),
            ("logistique", true),
        ] {
            let mut etat = base_avec_flotte(ville, &[modele]);
            etat.flottes[0].soute.insert("veh_cuve".into(), 1.0);
            let monter = Action::MonterEquipement {
                flotte: 0,
                position: 0,
                objet: "veh_cuve".into(),
            };
            let r = jouer(&mut etat, &monter, 0);
            if pose {
                assert_eq!(r, Ok(()), "{modele}");
                let v = &mut etat.flottes[0].vaisseaux[0];
                v.contenus
                    .entry("veh_cuve".into())
                    .or_default()
                    .insert("eau".into(), 800.0);
                assert_eq!(etat.flottes[0].depart_possible(d), Ok(()), "{modele}");
            } else {
                assert_eq!(r, Err(Refus::ModuleIncompatible), "{modele}");
            }
        }
    }

    /// D827, D332 à D334 : l'eau des Métropoles remplit les cuves dès qu'un feu brûle ; une cuve pleine
    /// éteint 2 km (le feu visé, pas tout le brasier) ; en vol au-dessus du feu, au sol depuis le bord.
    /// Le brasier n'abîme plus son Superviseur quand son dernier feu est éteint.
    #[test]
    fn une_cuve_pleine_eteint_deux_km() {
        let d = donnees();
        let r = d.dangers.tempete_solaire.as_ref().unwrap();
        let tempete = (0..3000)
            .find_map(|j| {
                dangers::solaires_entre(d, j * 86_400, j * 86_400 + 86_399)
                    .into_iter()
                    .next()
            })
            .expect("une tempête solaire");
        let b = dangers::brasiers(d, tempete)
            .into_iter()
            .find(|b| b.pas.len() > 3 && b.pas.last().unwrap().1 < b.atteint + 3600)
            .expect("un brasier");
        // Le brasier avance : un feu de plus à chaque pas, toujours plus près du Superviseur.
        let s = d.carte.superviseurs[b.superviseur];
        let loin = trajets::distance(b.pas[0].0, s);
        let pres = trajets::distance(b.pas[b.pas.len() - 1].0, s);
        assert!(pres < loin);
        let ville = *d.carte.villes.values().next().unwrap();
        // Sans feu, pas d'eau.
        let calme = (0..5000)
            .map(|h| h * 3600)
            .find(|&t| !dangers::actifs(d, t).iter().any(|g| g.sorte == r.feu))
            .expect("un moment sans feu");
        let mut etat = base_avec_flotte(ville, &["ravitailleur", "ravitailleur"]);
        assert_eq!(charger_eau(d, &mut etat, 0, calme), Err(Refus::AucunFeu));
        // Sans cuve non plus.
        let t = b.pas[2].1 + 1;
        assert_eq!(charger_eau(d, &mut etat, 0, t), Err(Refus::PasDeCuve));
        for v in etat.flottes[0].vaisseaux.iter_mut() {
            v.equipements.push(r.eau.cuve.clone());
            au_sol(v);
        }
        assert_eq!(charger_eau(d, &mut etat, 0, t), Ok(1600.0));
        assert_eq!(charger_eau(d, &mut etat, 0, t), Err(Refus::CuvesPleines));
        // Au sol : loin du feu, refusé ; au bord, il arrose et éteint ce feu-là seulement.
        let feu = |j: usize| format!("{}-{j}", b.id);
        let allumes = |etat: &EtatBase, t: i64| -> Vec<String> {
            dangers::actifs_sans(d, &etat.feux_eteints, t)
                .into_iter()
                .filter(|g| dangers::foyer(&g.id) == b.id)
                .map(|g| g.id)
                .collect()
        };
        assert_eq!(
            eteindre(d, &mut etat, 0, &feu(1), t),
            Err(Refus::PasSurPlace)
        );
        etat.flottes[0].position = [b.pas[1].0[0] + 50.0, b.pas[1].0[1]];
        assert_eq!(eteindre(d, &mut etat, 0, &feu(1), t), Ok(b.id.clone()));
        let reste = allumes(&etat, t + 1);
        assert!(
            !reste.contains(&feu(1)) && reste.contains(&feu(0)),
            "{reste:?}"
        );
        // Une cuve = un largage ; la seconde cuve de la flotte en fait un autre (D334).
        etat.flottes[0].position = [b.pas[0].0[0] + 50.0, b.pas[0].0[1]];
        assert_eq!(eteindre(d, &mut etat, 0, &feu(0), t), Ok(b.id.clone()));
        let (l, h) = trajets::taille();
        etat.flottes[0].position =
            trajets::ramener([b.pas[2].0[0] + l / 2.0, b.pas[2].0[1] + h / 2.0]);
        assert_eq!(
            eteindre(d, &mut etat, 0, &feu(2), t),
            Err(Refus::PasSurPlace)
        );
        etat.flottes[0].position = [b.pas[2].0[0] + 50.0, b.pas[2].0[1]];
        assert_eq!(
            eteindre(d, &mut etat, 0, &feu(2), t),
            Err(Refus::PasAssezDEau)
        );
        // Le reste du brasier avance et abîme toujours son Superviseur.
        let coups = dangers::coups_des_brasiers(d, &etat.feux_eteints, tempete.0, tempete.1);
        assert!(coups
            .iter()
            .any(|(rang, c)| *rang == b.superviseur && c.instant > b.atteint));
        // En vol : il faut être au-dessus du dernier feu, celui qui touche le Superviseur.
        let dernier = b.pas.len() - 1;
        let t2 = b.pas[dernier].1 + 600;
        let mut vol = base_avec_flotte(ville, &["ravitailleur"]);
        vol.feux_eteints = etat.feux_eteints.clone();
        vol.flottes[0].vaisseaux[0]
            .equipements
            .push(r.eau.cuve.clone());
        assert_eq!(charger_eau(d, &mut vol, 0, t2), Ok(800.0));
        assert!(vol.flottes[0].vole(d));
        vol.flottes[0].position = [b.pas[dernier].0[0] + 50.0, b.pas[dernier].0[1]];
        assert_eq!(
            eteindre(d, &mut vol, 0, &feu(dernier), t2),
            Err(Refus::PasSurPlace)
        );
        vol.flottes[0].position = b.pas[dernier].0;
        assert_eq!(
            eteindre(d, &mut vol, 0, &feu(dernier), t2),
            Ok(b.id.clone())
        );
        let coups = dangers::coups_des_brasiers(d, &vol.feux_eteints, tempete.0, tempete.1);
        assert!(coups
            .iter()
            .filter(|(rang, _)| *rang == b.superviseur)
            .all(|(_, c)| c.instant <= t2));
        let sans = dangers::coups_des_brasiers(d, &Default::default(), tempete.0, tempete.1);
        assert!(sans.len() > coups.len());
    }
}
