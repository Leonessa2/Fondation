//! Éteindre les feux de la Tempête solaire (BIBLE §14, D815, D827) : pendant la tempête, une flotte
//! arrêtée dans une Métropole de sa planète y charge de l'eau gratuitement dans sa soute ; arrêtée au
//! bord d'un feu, elle la jette dessus et l'éteint pour toute la planète (un brasier entier d'un coup).
//! Le serveur garde les feux éteints de chaque planète et les écrit dans la base avant chaque action.

use crate::actions::Refus;
use crate::dangers::{self, Danger};
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::journal::{noter, Evenement};
use crate::trajets;

/// Charger de l'eau dans la soute de la flotte, arrêtée dans une Métropole de la planète, pendant une
/// Tempête solaire : gratuit, autant que la soute en prend. Rend les litres chargés.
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
    if dangers::tempete_solaire(d, maintenant).is_none() {
        return Err(Refus::PasDeTempete);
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
    let place = (f.soute_max_kg(d) - f.soute_kg(d)).floor() / d.poids_kg(&r.eau.objet).max(1e-9);
    if place < 1.0 {
        return Err(Refus::SoutePleine);
    }
    *f.soute.entry(r.eau.objet.clone()).or_insert(0.0) += place;
    noter(etat, maintenant, Evenement::EauChargee { litres: place });
    Ok(place)
}

/// Le feu de la Tempête solaire `feu`, encore allumé à `t`.
fn feu_allume(d: &Donnees, etat: &EtatBase, feu: &str, t: i64) -> Option<Danger> {
    let r = d.dangers.tempete_solaire.as_ref()?;
    dangers::actifs_sans(d, &etat.feux_eteints, t)
        .into_iter()
        .find(|g| {
            g.id == feu
                && g.sorte == r.feu
                && (g.id.starts_with("solaire-") || g.id.starts_with("brasier-"))
        })
}

/// Jeter l'eau de la soute sur le feu `feu` : la flotte, arrêtée au bord, l'éteint pour toute la planète
/// (tout le brasier s'il en fait partie). Rend le foyer éteint.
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
    if trajets::distance(f.position, g.point) > rayon + r.eau.portee_u {
        return Err(Refus::PasSurPlace);
    }
    let eau = f.soute.get(&r.eau.objet).copied().unwrap_or(0.0);
    if eau + 1e-6 < r.eau.par_feu_kg {
        return Err(Refus::PasAssezDEau);
    }
    let reste = eau - r.eau.par_feu_kg;
    if reste < 1e-6 {
        f.soute.remove(&r.eau.objet);
    } else {
        f.soute.insert(r.eau.objet.clone(), reste);
    }
    let foyer = dangers::foyer(&g.id).to_string();
    etat.feux_eteints.insert(foyer.clone(), maintenant);
    let brasier = foyer.starts_with("brasier-");
    noter(etat, maintenant, Evenement::FeuEteint { brasier });
    Ok(foyer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::{Flotte, Vaisseau};

    /// Une base hors prise en main, avec un Buggy arrêté à `point`.
    fn base_avec_flotte(point: crate::donnees::Point) -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let mut f = Flotte::vide(point);
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![f];
        etat
    }

    /// D827 : de l'eau gratuite à la Métropole pendant la tempête, jetée sur un brasier qui s'éteint tout
    /// entier ; il n'abîme plus son Superviseur.
    #[test]
    fn l_eau_des_metropoles_eteint_un_brasier() {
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
            .find(|b| b.pas.len() > 2)
            .expect("un brasier");
        // Le brasier avance : un feu de plus à chaque pas, toujours plus près du Superviseur.
        let s = d.carte.superviseurs[b.superviseur];
        let loin = trajets::distance(b.pas[0].0, s);
        let pres = trajets::distance(b.pas[b.pas.len() - 1].0, s);
        assert!(pres < loin);
        // Hors tempête : pas d'eau.
        let ville = *d.carte.villes.values().next().unwrap();
        let mut etat = base_avec_flotte(ville);
        assert_eq!(
            charger_eau(d, &mut etat, 0, tempete.0 - 10),
            Err(Refus::PasDeTempete)
        );
        let t = b.pas[1].1 + 1;
        let litres = charger_eau(d, &mut etat, 0, t).unwrap();
        assert!(litres >= r.eau.par_feu_kg, "{litres}");
        // Loin du feu : refusé ; au bord : éteint, avec tout le brasier.
        let feu = format!("{}-1", b.id);
        assert_eq!(eteindre(d, &mut etat, 0, &feu, t), Err(Refus::PasSurPlace));
        etat.flottes[0].position = [b.pas[1].0[0] + 50.0, b.pas[1].0[1]];
        assert_eq!(eteindre(d, &mut etat, 0, &feu, t), Ok(b.id.clone()));
        assert!(dangers::actifs_sans(d, &etat.feux_eteints, t + 1)
            .iter()
            .all(|g| dangers::foyer(&g.id) != b.id));
        assert!(dangers::actifs(d, t + 1)
            .iter()
            .any(|g| dangers::foyer(&g.id) == b.id));
        // Il ne fait plus de coups au Superviseur après avoir été éteint.
        let coups = dangers::coups_des_brasiers(d, &etat.feux_eteints, tempete.0, tempete.1);
        assert!(coups
            .iter()
            .filter(|(rang, _)| *rang == b.superviseur)
            .all(|(_, c)| c.instant <= t));
        let sans = dangers::coups_des_brasiers(d, &Default::default(), tempete.0, tempete.1);
        assert!(sans.len() >= coups.len());
    }
}
