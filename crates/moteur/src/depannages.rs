//! D1814 (Preda, 23/12 : « le Logistic va transporter, ravitailler, réparer les flottes ») : le dépannage.
//!
//! Une flotte arrêtée loin de sa base (en renfort chez un voisin, en soutien d'un bastion, en panne) **appelle un
//! Logistic**. Un Logistic de la planète la rejoint avec, en soute, des plaques, du carburant et des munitions : il la
//! répare et la ravitaille sur place. Le propriétaire paie, à un prix fixé d'avance et connu avant d'appeler ; rien n'est
//! créé : les TX passent de l'un à l'autre, les plaques sont usées, le carburant et les munitions changent de soute.
//!
//! PROVISOIRE (Q-K350) : tous les chiffres de `metiers.toml [logistic.depannage]`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::Flotte;
use crate::metiers::est;
use crate::types::Ligue;

pub(crate) const PLAQUE: &str = "plaque";
pub(crate) const CARBURANT: &str = "carburant";

/// `metiers.toml [logistic.depannage]`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesDepannage {
    /// Les points d'état que rend une plaque.
    pub points_par_plaque: f64,
    /// Ce que paie le propriétaire par point d'état rendu.
    pub tx_par_point: f64,
    /// Ce que paie le propriétaire par kg de carburant et de munitions.
    pub carburant_tx_kg: f64,
    pub munitions_tx_kg: f64,
    /// Les munitions qu'une flotte veut à bord, par tourelle (kg).
    pub munitions_par_tourelle_kg: f64,
}

/// Ce qu'il faut à une flotte, et ce que son propriétaire paierait au plus.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BesoinsDepannage {
    /// Les points d'état à rendre, tous véhicules ensemble.
    pub points: f64,
    /// Le carburant (kg).
    pub carburant: f64,
    /// Les munitions (kg), par sorte.
    pub munitions: BTreeMap<String, f64>,
    #[ts(type = "number")]
    pub tx: i64,
}

impl BesoinsDepannage {
    pub fn aucun(&self) -> bool {
        self.points < 1.0 && self.carburant < 1.0 && self.munitions.values().sum::<f64>() < 1.0
    }
}

/// Ce qu'un dépannage a donné (le journal des deux joueurs).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Depannage {
    pub points: f64,
    pub plaques: f64,
    pub carburant: f64,
    pub munitions: BTreeMap<String, f64>,
    #[ts(type = "number")]
    pub tx: i64,
}

pub(crate) fn prix(r: &ReglesDepannage, points: f64, carburant: f64, munitions: f64) -> i64 {
    (points * r.tx_par_point + carburant * r.carburant_tx_kg + munitions * r.munitions_tx_kg - 1e-9)
        .ceil()
        .max(0.0) as i64
}

/// Ce qu'il faut à cette flotte pour repartir en état : ses dégâts, son Réservoir, les munitions de ses tourelles.
pub fn besoins(d: &Donnees, f: &Flotte) -> BesoinsDepannage {
    let r = &d.metiers.logistic.depannage;
    let points: f64 = f.vaisseaux.iter().map(|v| v.degats_pct).sum();
    let place = (f.reservoir_max_kg(d) - f.liquides_kg(d)).max(0.0);
    let carburant = (place / d.poids_kg(CARBURANT).max(1e-9)).floor();
    let mut munitions: BTreeMap<String, f64> = BTreeMap::new();
    for (objet, n) in f
        .vaisseaux
        .iter()
        .flat_map(|v| v.contenus.values().flatten())
    {
        if let Some(m) = crate::armes::munition(&d.flottes.tourelles, objet) {
            *munitions.entry(m).or_insert(0.0) += n * r.munitions_par_tourelle_kg;
        }
    }
    for (m, q) in &mut munitions {
        *q = (*q - f.soute.get(m).copied().unwrap_or(0.0)).max(0.0);
    }
    munitions.retain(|_, q| *q >= 1.0);
    let tx = prix(r, points, carburant, munitions.values().sum());
    BesoinsDepannage {
        points,
        carburant,
        munitions,
        tx,
    }
}

/// Une flotte à qui un Logistic servirait, et ce qu'il lui faut.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BesoinsFlotte {
    pub flotte: usize,
    pub besoins: BesoinsDepannage,
}

/// Les flottes arrêtées loin de la base qui ont de quoi appeler : dix points de dégâts, ou la moitié du Réservoir ou des
/// munitions à refaire. En dessous, l'écran ne propose rien.
pub fn a_depanner(d: &Donnees, etat: &EtatBase) -> Vec<BesoinsFlotte> {
    if etat.tutoriel < TUTO_LIBRE {
        return Vec::new();
    }
    let base = etat.position(d);
    let par_tourelle = d.metiers.logistic.depannage.munitions_par_tourelle_kg;
    etat.flottes
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            !f.vaisseaux.is_empty() && f.trajet.is_none() && f.saut.is_none() && !f.est_a(d, base)
        })
        .filter_map(|(flotte, f)| {
            let besoins = besoins(d, f);
            let vide = besoins.carburant * d.poids_kg(CARBURANT) >= f.reservoir_max_kg(d) / 2.0;
            let seches = besoins.munitions.values().any(|q| *q >= par_tourelle / 2.0);
            (besoins.points >= 10.0 || vide && besoins.carburant >= 1.0 || seches)
                .then_some(BesoinsFlotte { flotte, besoins })
        })
        .collect()
}

/// `Action::AppelerDepannage` : la flotte, arrêtée loin de la base, appelle un Logistic (ou retire son appel).
pub fn appeler(d: &Donnees, etat: &mut EtatBase, numero: usize, oui: bool) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let base = etat.position(d);
    let flotte = crate::actions::flotte_arretee(etat, numero)?;
    if oui && flotte.est_a(d, base) {
        return Err(Refus::DemandeInvalide);
    }
    if oui && besoins(d, flotte).aucun() {
        return Err(Refus::RienAReparer);
    }
    flotte.depannage = oui;
    Ok(())
}

/// Prend au plus `voulu` de cet objet dans une soute.
pub(crate) fn prendre(soute: &mut BTreeMap<String, f64>, objet: &str, voulu: f64) -> f64 {
    let Some(q) = soute.get_mut(objet) else {
        return 0.0;
    };
    let pris = voulu.min(*q).max(0.0);
    *q -= pris;
    if *q <= 1e-9 {
        soute.remove(objet);
    }
    pris
}

/// Répare et ravitaille la flotte `aidee` avec ce que tient `source` (la soute d'une flotte, un Entrepôt) : d'abord les dégâts, puis
/// le carburant, puis les munitions, tant que son propriétaire peut payer. Rend ce qui est fait, et son prix ; rien si rien ne
/// change. Les TX, c'est à l'appelant de les passer de l'un à l'autre.
pub(crate) fn servir(
    d: &Donnees,
    source: &mut BTreeMap<String, f64>,
    aidee: &mut Flotte,
    caisse: i64,
) -> Option<Depannage> {
    let r = &d.metiers.logistic.depannage;
    let b = besoins(d, aidee);
    let mut reste = (caisse as f64).max(0.0);
    let abordable = |reste: f64, voulu: f64, prix: f64| voulu.min((reste / prix.max(1e-9)).floor());

    // Les dégâts : le véhicule le plus abîmé d'abord ; une plaque entamée est usée.
    let plaques = source.get(PLAQUE).copied().unwrap_or(0.0).floor();
    let mut points = abordable(reste, b.points, r.tx_par_point)
        .min(plaques * r.points_par_plaque)
        .max(0.0);
    if b.points - points < 1e-6 {
        points = b.points;
    }
    let usees = (points / r.points_par_plaque - 1e-9).ceil().max(0.0);
    prendre(source, PLAQUE, usees);
    let mut ordre: Vec<usize> = (0..aidee.vaisseaux.len()).collect();
    ordre.sort_by(|&x, &y| {
        aidee.vaisseaux[y]
            .degats_pct
            .total_cmp(&aidee.vaisseaux[x].degats_pct)
    });
    let mut a_rendre = points;
    for i in ordre {
        let v = &mut aidee.vaisseaux[i];
        let rendu = v.degats_pct.min(a_rendre);
        v.degats_pct -= rendu;
        a_rendre -= rendu;
    }
    reste -= points * r.tx_par_point;

    let carburant = prendre(
        source,
        CARBURANT,
        abordable(reste, b.carburant, r.carburant_tx_kg),
    );
    if carburant > 0.0 {
        *aidee.soute.entry(CARBURANT.into()).or_insert(0.0) += carburant;
        reste -= carburant * r.carburant_tx_kg;
    }

    // Les munitions vont en soute : jamais plus qu'elle n'en porte.
    let mut munitions = BTreeMap::new();
    for (objet, voulu) in &b.munitions {
        let place =
            (aidee.soute_max_kg(d) - aidee.fret_kg(d)).max(0.0) / d.poids_kg(objet).max(1e-9);
        let q = prendre(
            source,
            objet,
            abordable(reste, voulu.min(place), r.munitions_tx_kg),
        );
        if q > 0.0 {
            *aidee.soute.entry(objet.clone()).or_insert(0.0) += q;
            reste -= q * r.munitions_tx_kg;
            munitions.insert(objet.clone(), q);
        }
    }
    let kg: f64 = munitions.values().sum();
    if points < 1e-6 && carburant < 1e-6 && kg < 1e-6 {
        return None;
    }
    Some(Depannage {
        points,
        plaques: usees,
        carburant,
        munitions,
        tx: prix(r, points, carburant, kg).min(caisse),
    })
}

/// La flotte `numero` du Logistic dépanne la flotte `cible` d'un voisin qui l'appelle, au même endroit : d'abord les dégâts, puis le
/// carburant, puis les munitions, tant qu'il en a en soute et que le voisin peut payer.
pub fn depanner(
    d: &Donnees,
    (logistic, numero, nom): (&mut EtatBase, usize, &str),
    (voisin, cible, base): (&mut EtatBase, usize, &str),
    instant: i64,
) -> Result<Depannage, Refus> {
    if logistic.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if !est(logistic, Ligue::Logistic) {
        return Err(Refus::LigueRequise);
    }
    let caisse = voisin.tx;
    let aidee = voisin
        .flottes
        .get_mut(cible)
        .filter(|f| f.depannage && f.trajet.is_none() && f.saut.is_none())
        .ok_or(Refus::DepannageFini)?;
    let mienne = crate::actions::flotte_arretee(logistic, numero)?;
    if !mienne.est_a(d, aidee.position) {
        return Err(Refus::PasSurPlace);
    }
    // Rien n'a changé de soute : soit elle ne porte rien d'utile, soit le voisin n'a plus de quoi payer.
    let fait = servir(d, &mut mienne.soute, aidee, caisse).ok_or(if caisse < 1 {
        Refus::VoisinSansTx
    } else {
        Refus::RienPourElle
    })?;
    if besoins(d, aidee).aucun() {
        aidee.depannage = false;
    }
    voisin.tx -= fait.tx;
    let chez_lui = voisin.calcule_le;
    crate::transactions::relever(voisin, chez_lui, "depannage", None);
    logistic.tx += fait.tx;
    crate::transactions::relever(logistic, instant, "depannage", None);
    crate::journal::noter(
        logistic,
        instant,
        crate::journal::Evenement::DepannageMene {
            flotte: numero,
            base: base.to_string(),
            fait: fait.clone(),
        },
    );
    crate::journal::noter(
        voisin,
        instant,
        crate::journal::Evenement::DepannageRecu {
            flotte: cible,
            logistic: nom.to_string(),
            fait: fait.clone(),
        },
    );
    Ok(fait)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::TUTO_FINI;
    use crate::flottes::Vaisseau;

    fn colon(ligue: Ligue, point: [f64; 2]) -> EtatBase {
        let d = donnees();
        let mut e = EtatBase::neuve(0);
        e.tutoriel = TUTO_FINI;
        e.ligue = Some(ligue);
        let mut f = Flotte::vide(point);
        for _ in 0..2 {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [(crate::armes::VIEUX_STOCK.to_string(), 1.0)].into(),
            );
            f.vaisseaux.push(v);
        }
        e.flottes = vec![f];
        e.tx = 10_000;
        e
    }

    /// D1814 : un Logistic répare et ravitaille la flotte d'un voisin qui l'appelle ; les TX changent de main, rien n'est créé.
    #[test]
    fn un_logistic_depanne_une_flotte() {
        let d = donnees();
        let loin = [1_000.0, 1_000.0];
        let mut voisin = colon(Ligue::Support, loin);
        let mut moi = colon(Ligue::Logistic, loin);
        voisin.flottes[0].vaisseaux[0].degats_pct = 80.0;
        voisin.flottes[0].vaisseaux[1].degats_pct = 40.0;
        let essai = |moi: &mut EtatBase, voisin: &mut EtatBase| {
            depanner(
                d,
                (moi, 0, "Gare de Toren"),
                (voisin, 0, "Fort de Vera"),
                50,
            )
        };
        // Personne n'a rien demandé.
        assert_eq!(essai(&mut moi, &mut voisin), Err(Refus::DepannageFini));
        appeler(d, &mut voisin, 0, true).unwrap();
        let b = besoins(d, &voisin.flottes[0]);
        assert_eq!(a_depanner(d, &voisin)[0].besoins, b);
        assert!((b.points - 120.0).abs() < 1e-9 && b.carburant > 0.0 && !b.munitions.is_empty());
        // Il faut un Logistic, sur place, avec quelque chose d'utile en soute.
        assert_eq!(essai(&mut moi, &mut voisin), Err(Refus::RienPourElle));
        moi.flottes[0].soute = [("plaque".to_string(), 3.0)].into();
        moi.ligue = Some(Ligue::Trader);
        assert_eq!(essai(&mut moi, &mut voisin), Err(Refus::LigueRequise));
        moi.ligue = Some(Ligue::Logistic);
        moi.flottes[0].position = [1_300.0, 1_000.0];
        assert_eq!(essai(&mut moi, &mut voisin), Err(Refus::PasSurPlace));
        moi.flottes[0].position = loin;
        // Trois plaques : 90 points sur 120, le plus abîmé d'abord ; l'appel reste.
        let r = &d.metiers.logistic.depannage;
        let fait = essai(&mut moi, &mut voisin).unwrap();
        assert_eq!(
            (fait.points, fait.plaques),
            (3.0 * r.points_par_plaque, 3.0)
        );
        assert_eq!(voisin.flottes[0].vaisseaux[0].degats_pct, 0.0);
        assert!((voisin.flottes[0].vaisseaux[1].degats_pct - 30.0).abs() < 1e-9);
        assert!(voisin.flottes[0].depannage);
        assert_eq!(voisin.tx + moi.tx, 20_000);
        assert_eq!(moi.tx, 10_000 + fait.tx);
        // Le reste, avec le carburant et les munitions : l'appel est fini.
        let munition = b.munitions.keys().next().unwrap().clone();
        moi.flottes[0].soute = [
            ("plaque".to_string(), 5.0),
            ("carburant".to_string(), 50_000.0),
            (munition.clone(), 5_000.0),
        ]
        .into();
        let fait = essai(&mut moi, &mut voisin).unwrap();
        assert_eq!((fait.points, fait.plaques), (30.0, 1.0));
        assert!((fait.carburant - b.carburant).abs() < 1e-6);
        assert!((voisin.flottes[0].soute[&munition] - b.munitions[&munition]).abs() < 1e-6);
        assert!(!voisin.flottes[0].depannage);
        assert_eq!(voisin.tx + moi.tx, 20_000);
        assert_eq!(essai(&mut moi, &mut voisin), Err(Refus::DepannageFini));
    }

    /// D1814 : deux joueurs d'accord ne gagnent rien. Ce que valent les plaques usées dépasse la prime que la ligue Support
    /// a versée pour les mêmes points.
    #[test]
    fn un_depannage_ne_cree_pas_de_tx() {
        let d = donnees();
        let vente = d
            .metropole
            .articles
            .iter()
            .filter(|a| a.objet == PLAQUE)
            .filter_map(|a| a.vente)
            .fold(0.0, f64::max);
        let r = &d.metiers.logistic.depannage;
        assert!(vente / r.points_par_plaque > d.metiers.support.prime_par_point_tx);
        // Et il reste une marge au Logistic qui achète ses plaques.
        let achat = d.article_achat(PLAQUE).and_then(|a| a.achat).unwrap();
        assert!(achat / r.points_par_plaque < r.tx_par_point);
        let carburant = d.article_achat(CARBURANT).and_then(|a| a.achat).unwrap();
        assert!(carburant < r.carburant_tx_kg);
    }

    /// D1814 : qui n'a plus de TX ne paie pas ; partir met fin à l'appel ; à la base, on répare soi-même.
    #[test]
    fn un_appel_se_paie_et_se_retire() {
        let d = donnees();
        let loin = [1_000.0, 1_000.0];
        let mut voisin = colon(Ligue::Support, loin);
        let mut moi = colon(Ligue::Logistic, loin);
        moi.flottes[0].soute = [("plaque".to_string(), 3.0)].into();
        voisin.flottes[0].vaisseaux[0].degats_pct = 80.0;
        appeler(d, &mut voisin, 0, true).unwrap();
        voisin.tx = 0;
        let e = depanner(d, (&mut moi, 0, "a"), (&mut voisin, 0, "b"), 50);
        assert_eq!(e, Err(Refus::VoisinSansTx));
        assert_eq!(moi.flottes[0].soute["plaque"], 3.0);
        appeler(d, &mut voisin, 0, false).unwrap();
        assert!(!voisin.flottes[0].depannage);
        voisin.flottes[0].position = voisin.position(d);
        assert_eq!(
            appeler(d, &mut voisin, 0, true),
            Err(Refus::DemandeInvalide)
        );
    }
}
