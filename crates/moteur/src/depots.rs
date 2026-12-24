//! Les dépôts chez un allié (D1747, Preda, 24/12 : « on peut déposer des ressources sur une colonie alliée mais le joueur
//! doit les accepter, elles seront en attente de validation dans le Quai, et ne prendront pas de quota de son Entrepôt »).
//!
//! Une flotte arrêtée sur la colonie d'un autre colon de sa planète y laisse ce qu'elle a en soute. Le colon garde ce qu'il
//! veut, objet par objet ; ce qu'il refuse, ou laisse sans réponse trop longtemps, rentre à l'Entrepôt de son donneur : un
//! dépôt ne sert ni à perdre des déchets, ni à stocker gratuitement. Le serveur tient les deux bases ensemble.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{place_libre_kg, sortir_de_soute, Refus};
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::journal::{noter, Evenement};

const EPSILON: f64 = 1e-9;

/// Ce qu'un donneur a laissé au Quai, en attente de réponse. Un seul par donneur : un nouvel envoi s'y ajoute.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Depot {
    /// La base du donneur (tenue par le serveur), et son nom.
    pub base: String,
    pub de: String,
    pub objets: BTreeMap<String, f64>,
    /// Sans réponse à cette heure, il rentre chez son donneur.
    #[ts(type = "number")]
    pub jusqua: i64,
}

/// Vrai si cette colonie peut recevoir un dépôt : sa prise en main finie, et son colon joue encore (D1180).
pub fn ouverte(d: &Donnees, etat: &EtatBase, instant: i64) -> bool {
    etat.tutoriel >= TUTO_LIBRE && !crate::abandon::inactif(d, etat, instant)
}

/// La flotte `numero`, arrêtée sur la colonie `lieu`, y laisse `objets`, pris au véhicule `position` ou à toute la flotte.
pub fn deposer(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    position: Option<usize>,
    lieu: Point,
    objets: &BTreeMap<String, f64>,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE || objets.is_empty() {
        return Err(Refus::DemandeInvalide);
    }
    let sur_place = etat
        .flottes
        .get(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?
        .est_a(d, lieu);
    if !sur_place {
        return Err(Refus::PasSurPlace);
    }
    for (objet, quantite) in objets {
        // L'équipage, le personnel et les survivants ne se donnent pas.
        if crate::flottes::imperdable(d, objet) {
            return Err(Refus::DemandeInvalide);
        }
        sortir_de_soute(d, etat, numero, position, objet, *quantite)?;
    }
    // D1424 : ce qui part quitte aussi le stockage de ses véhicules.
    etat.flottes[numero].ranger(d);
    Ok(())
}

/// Le dépôt arrive au Quai : il attend une réponse, sans compter dans l'Entrepôt.
pub fn recevoir(
    d: &Donnees,
    etat: &mut EtatBase,
    base: &str,
    de: &str,
    objets: &BTreeMap<String, f64>,
    instant: i64,
) {
    let jusqua = instant + d.flottes.regles.depot_attente_s;
    let rang = match etat.depots.iter().position(|p| p.base == base) {
        Some(rang) => rang,
        None => {
            etat.depots.push(Depot {
                base: base.to_string(),
                de: String::new(),
                objets: BTreeMap::new(),
                jusqua,
            });
            etat.depots.len() - 1
        }
    };
    let depot = &mut etat.depots[rang];
    depot.de = de.to_string();
    depot.jusqua = jusqua;
    for (objet, quantite) in objets {
        *depot.objets.entry(objet.clone()).or_default() += quantite;
    }
    let note = Evenement::DepotRecu {
        de: de.to_string(),
        kg: poids_kg(d, objets),
    };
    noter(etat, instant, note);
}

/// Le colon garde un objet du dépôt de `base`, ou tout : à l'Entrepôt, qui prend toujours (D1450) ; un liquide va à la Cuve,
/// jusqu'à ce qu'elle soit pleine. Ce qui n'entre pas attend encore.
pub fn garder(
    d: &Donnees,
    etat: &mut EtatBase,
    base: &str,
    objet: Option<&str>,
) -> Result<(), Refus> {
    let rang = trouver(etat, base)?;
    let choisis: Vec<(String, f64)> = etat.depots[rang]
        .objets
        .iter()
        .filter(|(o, _)| objet.is_none_or(|voulu| voulu == o.as_str()))
        .map(|(o, q)| (o.clone(), *q))
        .collect();
    if choisis.is_empty() {
        return Err(Refus::ObjetAbsent);
    }
    let mut garde = false;
    for (o, q) in choisis {
        let prend = if d.liquide(&o) {
            q.min(place_libre_kg(d, etat, &o) / d.poids_kg(&o).max(EPSILON))
        } else {
            q
        };
        if prend <= EPSILON {
            continue;
        }
        garde = true;
        etat.ajouter(&o, prend);
        let objets = &mut etat.depots[rang].objets;
        if q - prend <= EPSILON {
            objets.remove(&o);
        } else {
            objets.insert(o, q - prend);
        }
    }
    if !garde {
        return Err(Refus::CuvePleine);
    }
    ranger(etat);
    Ok(())
}

/// Le colon refuse un objet du dépôt de `base`, ou tout : rend ce qui repart chez le donneur.
pub fn refuser(
    etat: &mut EtatBase,
    base: &str,
    objet: Option<&str>,
) -> Result<BTreeMap<String, f64>, Refus> {
    let rang = trouver(etat, base)?;
    let objets = &mut etat.depots[rang].objets;
    let repart = match objet {
        Some(o) => {
            let q = objets.remove(o).ok_or(Refus::ObjetAbsent)?;
            BTreeMap::from([(o.to_string(), q)])
        }
        None => std::mem::take(objets),
    };
    ranger(etat);
    Ok(repart)
}

/// Les dépôts restés sans réponse à cette heure quittent le Quai.
pub fn echus(etat: &mut EtatBase, instant: i64) -> Vec<Depot> {
    let (finis, restent) = std::mem::take(&mut etat.depots)
        .into_iter()
        .partition(|p| p.jusqua <= instant);
    etat.depots = restent;
    finis
}

/// Ce que `par` n'a pas gardé rentre chez le donneur, à son Entrepôt ou à sa Cuve, même pleins : rien ne se perd.
pub fn revenir(
    d: &Donnees,
    etat: &mut EtatBase,
    par: &str,
    objets: &BTreeMap<String, f64>,
    refuse: bool,
    instant: i64,
) {
    if objets.is_empty() {
        return;
    }
    for (objet, quantite) in objets {
        etat.ajouter(objet, *quantite);
    }
    // D1433 : les denrées rentrées reprennent leur date de péremption.
    crate::cuisine::conserver(d, etat, instant);
    let note = Evenement::DepotRendu {
        par: par.to_string(),
        kg: poids_kg(d, objets),
        refuse,
    };
    noter(etat, instant, note);
}

fn trouver(etat: &EtatBase, base: &str) -> Result<usize, Refus> {
    etat.depots
        .iter()
        .position(|p| p.base == base)
        .ok_or(Refus::DepotAbsent)
}

/// Un dépôt vidé quitte le Quai.
fn ranger(etat: &mut EtatBase) {
    etat.depots.retain(|p| !p.objets.is_empty());
}

fn poids_kg(d: &Donnees, objets: &BTreeMap<String, f64>) -> f64 {
    objets.iter().map(|(o, q)| q * d.poids_kg(o)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::{Flotte, Vaisseau};

    const ICI: Point = [2_000.0, 1_500.0];

    fn lot(objets: &[(&str, f64)]) -> BTreeMap<String, f64> {
        objets.iter().map(|(o, q)| ((*o).to_string(), *q)).collect()
    }

    fn libre() -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat
    }

    /// Une flotte arrêtée en ICI, avec ce qu'il faut en soute.
    fn donneur(soute: &[(&str, f64)]) -> EtatBase {
        let d = donnees();
        let mut etat = libre();
        let mut flotte = Flotte::vide(ICI);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        flotte.soute = lot(soute);
        etat.flottes = vec![flotte];
        etat
    }

    #[test]
    fn un_depot_quitte_la_soute_et_attend_au_quai_sans_peser() {
        let d = donnees();
        let mut lui = donneur(&[("ferrite", 80.0), ("survivant", 1.0)]);
        let mut moi = libre();
        let avant = moi.poids_entrepot_kg(d);
        let don = lot(&[("ferrite", 50.0)]);

        assert_eq!(
            deposer(d, &mut lui, 0, None, [0.0, 0.0], &don),
            Err(Refus::PasSurPlace)
        );
        assert_eq!(
            deposer(d, &mut lui, 0, None, ICI, &lot(&[("survivant", 1.0)])),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            deposer(d, &mut lui, 0, None, ICI, &lot(&[("ferrite", 90.0)])),
            Err(Refus::ObjetAbsent)
        );
        deposer(d, &mut lui, 0, None, ICI, &don).unwrap();
        assert_eq!(lui.flottes[0].soute.get("ferrite"), Some(&30.0));

        recevoir(d, &mut moi, "a", "Helia", &don, 10);
        recevoir(d, &mut moi, "a", "Helia", &don, 20);
        assert_eq!(moi.depots.len(), 1, "un seul dépôt par donneur");
        assert_eq!(moi.depots[0].objets.get("ferrite"), Some(&100.0));
        assert_eq!(
            moi.depots[0].jusqua,
            20 + d.flottes.regles.depot_attente_s,
            "le dernier envoi compte"
        );
        assert!((moi.poids_entrepot_kg(d) - avant).abs() < 1e-9);
    }

    #[test]
    fn on_garde_ce_qu_on_veut_et_le_reste_rentre_chez_le_donneur() {
        let d = donnees();
        let mut moi = libre();
        let ferrite = moi.stock("ferrite");
        let scories = moi.stock("scories");
        let don = lot(&[("ferrite", 50.0), ("scories", 400.0)]);
        recevoir(d, &mut moi, "a", "Helia", &don, 10);

        assert_eq!(
            garder(d, &mut moi, "b", None),
            Err(Refus::DepotAbsent),
            "rien de ce donneur"
        );
        assert_eq!(
            garder(d, &mut moi, "a", Some("cuprite")),
            Err(Refus::ObjetAbsent)
        );
        garder(d, &mut moi, "a", Some("ferrite")).unwrap();
        assert!((moi.stock("ferrite") - ferrite - 50.0).abs() < 1e-9);

        let repart = refuser(&mut moi, "a", None).unwrap();
        assert_eq!(repart, lot(&[("scories", 400.0)]));
        assert!(moi.depots.is_empty());
        assert!((moi.stock("scories") - scories).abs() < 1e-9);

        let mut lui = libre();
        let avant = lui.stock("scories");
        revenir(d, &mut lui, "Varek", &repart, true, 30);
        assert!(
            (lui.stock("scories") - avant - 400.0).abs() < 1e-9,
            "des déchets refusés reviennent : un dépôt ne les fait pas disparaître"
        );
    }

    #[test]
    fn un_liquide_s_arrete_a_la_cuve_pleine() {
        let d = donnees();
        let mut moi = libre();
        moi.entrepot.clear();
        let place = place_libre_kg(d, &moi, "carburant");
        assert!(place > 0.0);
        recevoir(
            d,
            &mut moi,
            "a",
            "Helia",
            &lot(&[("carburant", place + 100.0)]),
            10,
        );
        garder(d, &mut moi, "a", None).unwrap();
        assert!((moi.stock("carburant") - place).abs() < 1e-6);
        assert!((moi.depots[0].objets["carburant"] - 100.0).abs() < 1e-6);
        assert_eq!(garder(d, &mut moi, "a", None), Err(Refus::CuvePleine));
    }

    #[test]
    fn sans_reponse_le_depot_repart() {
        let d = donnees();
        let mut moi = libre();
        recevoir(d, &mut moi, "a", "Helia", &lot(&[("ferrite", 5.0)]), 0);
        recevoir(d, &mut moi, "b", "Toren", &lot(&[("ferrite", 7.0)]), 60);
        let delai = d.flottes.regles.depot_attente_s;
        assert!(echus(&mut moi, delai - 1).is_empty());
        let finis = echus(&mut moi, delai);
        assert_eq!(finis.len(), 1);
        assert_eq!(finis[0].base, "a");
        assert_eq!(moi.depots.len(), 1);
    }
}
