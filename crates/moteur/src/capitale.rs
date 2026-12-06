//! L'autorité de la Capitale (D640, D641) : ses inspections à l'arrivée dans une ville, les déchets
//! jetés dans la nature, et les hauts faits qu'elle — ou l'équipe d'animation — décerne.
//!
//! - **Inspection** : une flotte qui arrive dans une Métropole ou à la Capitale est parfois fouillée.
//!   Ce que le régime interdit (les articles « prohibés » du marché noir, D638) est saisi, et le
//!   colon paie l'amende. Une flotte de furtifs passe toujours.
//! - **Déchets** : une flotte arrêtée en pleine nature peut y vider ses déchets (scories, ferraille) :
//!   sa soute se libère, et la Capitale le note… dans les hauts faits.
//! - **Hauts faits** : des badges, une fois chacun ; l'image de chacun viendra de Jonathan.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::EtatBase;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierCapitale {
    pub inspection: ReglesInspection,
    #[serde(rename = "haut_fait")]
    pub hauts_faits: Vec<FicheHautFait>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesInspection {
    /// Les chances d'être fouillé en arrivant dans une ville.
    pub chance_pct: f64,
    /// L'amende quand on trouve quelque chose d'interdit.
    #[ts(type = "number")]
    pub amende_tx: i64,
    /// Ce qu'on peut jeter dans la nature.
    pub dechets: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheHautFait {
    pub id: String,
    /// Décerné seulement par l'équipe d'animation.
    #[serde(default)]
    pub equipe: bool,
}

/// Un haut fait obtenu, et quand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HautFait {
    pub id: String,
    #[ts(type = "number")]
    pub instant: i64,
}

/// Décerne un haut fait (une seule fois) ; le Canal Radio le note. Rend vrai s'il est nouveau.
pub fn accorder(d: &Donnees, etat: &mut EtatBase, id: &str, instant: i64) -> bool {
    if etat.hauts_faits.iter().any(|h| h.id == id)
        || !d.capitale.hauts_faits.iter().any(|h| h.id == id)
    {
        return false;
    }
    etat.hauts_faits.push(HautFait {
        id: id.to_string(),
        instant,
    });
    let note = crate::journal::Evenement::HautFait { id: id.to_string() };
    crate::journal::noter(etat, instant, note);
    true
}

/// Vrai si la flotte est arrêtée dans une Métropole de la planète ou à la Capitale.
fn en_ville(d: &Donnees, f: &crate::flottes::Flotte) -> bool {
    d.carte.villes.values().any(|l| f.est_a(d, *l)) || f.est_a(d, d.carte.capitale)
}

/// La flotte `rang` vient d'arriver à l'instant `instant` (D640) : dans une ville, peut-être une
/// inspection. Le tirage est le même à chaque calcul.
pub fn inspecter(d: &Donnees, etat: &mut EtatBase, rang: usize, instant: i64) {
    let r = &d.capitale.inspection;
    let Some(f) = etat.flottes.get(rang) else {
        return;
    };
    if etat.tutoriel < crate::etat::TUTO_LIBRE || !en_ville(d, f) || f.furtive() {
        return;
    }
    if crate::flottes::tirage(instant, "inspection", rang) >= r.chance_pct {
        return;
    }
    let interdits: Vec<&str> = d
        .marche_noir
        .articles
        .iter()
        .filter(|a| a.prohibe)
        .map(|a| a.objet.as_str())
        .collect();
    let f = &mut etat.flottes[rang];
    let saisi: BTreeMap<String, f64> = interdits
        .iter()
        .filter_map(|o| f.soute.remove(*o).map(|q| (o.to_string(), q)))
        .collect();
    let amende_tx = if saisi.is_empty() {
        0
    } else {
        r.amende_tx.min(etat.tx.max(0))
    };
    etat.tx -= amende_tx;
    let note = crate::journal::Evenement::Inspection {
        flotte: rang,
        saisi: saisi.clone(),
        amende_tx,
    };
    crate::journal::noter(etat, instant, note);
    if !saisi.is_empty() {
        accorder(d, etat, "contrebandier", instant);
    }
}

/// Jeter les déchets de la soute dans la nature (D640) : seulement loin de la base et des villes.
pub fn jeter(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let base = etat.position(d);
    let f = etat.flottes.get(flotte).ok_or(Refus::EmplacementVide)?;
    if f.vaisseaux.is_empty() || f.trajet.is_some() || f.saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    if en_ville(d, f) || f.est_a(d, base) {
        return Err(Refus::DemandeInvalide);
    }
    let f = &mut etat.flottes[flotte];
    let jetes: f64 = d
        .capitale
        .inspection
        .dechets
        .iter()
        .filter_map(|o| f.soute.remove(o))
        .sum();
    if jetes <= 0.0 {
        return Err(Refus::EmplacementVide);
    }
    accorder(d, etat, "pollueur", maintenant);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::{Flotte, Vaisseau};

    fn flotte_a(etat: &mut EtatBase, point: crate::donnees::Point) {
        let d = donnees();
        let mut f = Flotte::vide(point);
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![f];
    }

    #[test]
    fn l_inspection_saisit_la_contrebande_en_ville() {
        let d = donnees();
        let ville = *d.carte.villes.values().next().unwrap();
        // Un instant où l'inspection a lieu.
        let instant = (0..10_000)
            .find(|&t| {
                crate::flottes::tirage(t, "inspection", 0) < d.capitale.inspection.chance_pct
            })
            .unwrap();
        let mut etat = EtatBase::neuve(instant);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.tx = 1_000;
        flotte_a(&mut etat, ville);
        etat.flottes[0].soute.insert("aliarium".into(), 20.0);
        etat.flottes[0].soute.insert("ferrite".into(), 5.0);
        inspecter(d, &mut etat, 0, instant);
        assert_eq!(etat.flottes[0].soute.get("aliarium"), None);
        assert_eq!(etat.flottes[0].soute.get("ferrite"), Some(&5.0));
        assert_eq!(etat.tx, 1_000 - d.capitale.inspection.amende_tx);
        assert!(etat.hauts_faits.iter().any(|h| h.id == "contrebandier"));
        // Hors des villes, personne ne fouille.
        let mut loin = EtatBase::neuve(instant);
        loin.tutoriel = crate::etat::TUTO_LIBRE;
        flotte_a(&mut loin, [ville[0] + 3000.0, ville[1]]);
        loin.flottes[0].soute.insert("aliarium".into(), 20.0);
        inspecter(d, &mut loin, 0, instant);
        assert_eq!(loin.flottes[0].soute.get("aliarium"), Some(&20.0));
    }

    #[test]
    fn jeter_ses_dechets_dans_la_nature_vaut_un_haut_fait() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let base = etat.position(d);
        flotte_a(&mut etat, base);
        etat.flottes[0].soute.insert("scories".into(), 50.0);
        // Pas à la base.
        assert_eq!(jeter(d, &mut etat, 0, 10), Err(Refus::DemandeInvalide));
        etat.flottes[0].position = [base[0] + 2000.0, base[1] + 500.0];
        jeter(d, &mut etat, 0, 10).unwrap();
        assert!(etat.flottes[0].soute.is_empty());
        assert_eq!(etat.hauts_faits.len(), 1);
        // Une seule fois.
        etat.flottes[0].soute.insert("ferraille".into(), 5.0);
        jeter(d, &mut etat, 0, 20).unwrap();
        assert_eq!(etat.hauts_faits.len(), 1);
    }
}
