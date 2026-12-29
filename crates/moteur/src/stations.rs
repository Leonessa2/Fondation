//! Les stations des ligues (D981 ; Preda, 14/12, N4 et N5).
//!
//! Une station est un véhicule de ligue qui prend une flotte à elle seule (« chacune monopolise une flotte, qui ne
//! contient rien d'autre »). Elle avance très lentement sur la vue Surface, ne saute jamais vers une autre planète et
//! ne sert que **déployée** ; on la **replie** pour la déplacer.
//! - **Station radar** (Support) : déployée, elle voit loin (sa détection) et répare les flottes du colon arrêtées
//!   près d'elle (« arrimées ») ; elle porte des tourelles.
//! - **Station marchande** (Trader) : déployée, elle reçoit et expédie des cargos comme des Quais de plus
//!   (« réceptionner et vendre ses items »). D1461 (Preda, 16/12, Q-K180 : « un véhicule dans une flotte qui permet de
//!   vendre du stock au prix et dans la devise que son propriétaire souhaite ») : elle vend ce qu'elle a en soute aux colons
//!   de la planète. Ils viennent avec une flotte (rien de plus à payer), ou se font livrer par cargo (la course en plus).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Point};
use crate::etat::{Commande, EtatBase, TUTO_LIBRE};
use crate::flottes::Flotte;

/// Le genre d'une station.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum GenreStation {
    Radar,
    Marchande,
}

/// Les règles des stations. PROVISOIRE (Q-K180) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesStations {
    /// Distance (u) jusqu'où une flotte arrêtée est arrimée à une station radar déployée.
    pub arrimage_u: f64,
    /// Points de dégâts réparés par heure de jeu sur chaque véhicule arrimé.
    pub reparation_pct_h: f64,
    /// Quais de plus par station marchande déployée.
    pub quais_marchande: usize,
}

/// Le genre de la station de cette flotte, s'il y en a une.
pub fn station(d: &Donnees, flotte: &Flotte) -> Option<GenreStation> {
    flotte
        .vaisseaux
        .iter()
        .find_map(|v| d.flottes.vaisseau(&v.modele).and_then(|f| f.station))
}

/// La station de cette flotte si elle est déployée.
pub fn active(d: &Donnees, flotte: &Flotte) -> Option<GenreStation> {
    if flotte.deployee {
        station(d, flotte)
    } else {
        None
    }
}

/// Les Quais de plus que donnent les stations marchandes déployées.
pub fn quais_marchands(d: &Donnees, etat: &EtatBase) -> usize {
    let n = etat
        .flottes
        .iter()
        .filter(|f| active(d, f) == Some(GenreStation::Marchande))
        .count();
    n * d.flottes.station.quais_marchande
}

/// Vrai si la flotte `f` est arrimée à une station radar déployée de la base (arrêtée près d'elle).
pub fn arrimee(d: &Donnees, etat: &EtatBase, f: &Flotte) -> bool {
    if f.trajet.is_some() || f.saut.is_some() || station(d, f).is_some() {
        return false;
    }
    etat.flottes.iter().any(|s| {
        active(d, s) == Some(GenreStation::Radar)
            && crate::trajets::distance(s.position, f.position) <= d.flottes.station.arrimage_u
    })
}

/// Les stations radar réparent les flottes arrimées, `pas` heures de jeu.
pub fn reparer(d: &Donnees, etat: &mut EtatBase, pas: f64) {
    let gain = d.flottes.station.reparation_pct_h * pas;
    if gain <= 0.0 {
        return;
    }
    let arrimees: Vec<usize> = (0..etat.flottes.len())
        .filter(|&i| arrimee(d, etat, &etat.flottes[i]))
        .collect();
    for i in arrimees {
        for v in &mut etat.flottes[i].vaisseaux {
            v.degats_pct = (v.degats_pct - gain).max(0.0);
        }
    }
}

/// D1461 : le prix d'un objet à l'étal d'une station marchande, par unité (par kg pour le vrac).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrixEtal {
    pub prix: f64,
    /// La monnaie : celle d'une planète, ou le Px.
    pub monnaie: String,
}

/// D1461 : ce que vend une station : ce qu'elle a encore en soute parmi ce qui a un prix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OffreStation {
    pub objet: String,
    pub quantite: f64,
    pub prix: f64,
    pub monnaie: String,
}

/// D2054 : ce que le cours des monnaies peut bouger entre le prix fixé et l'achat, en part des bornes.
const MARGE_COURS: f64 = 0.25;

/// D2054 : un prix sans rapport avec l'objet ferait passer de l'argent d'un compte à l'autre : les bornes du Comptoir.
fn verifier_prix(
    d: &Donnees,
    etat: &EtatBase,
    objet: &str,
    prix: f64,
    monnaie: &str,
    marge: f64,
) -> Result<(), Refus> {
    let cours = crate::change::taux(etat, &etat.planete) / crate::change::taux(etat, monnaie);
    let (min, max) = crate::comptoir::bornes_unite(d, objet, cours).ok_or(Refus::PasEnVente)?;
    let (min, max) = (min / (1.0 + marge), max * (1.0 + marge));
    if (min - 1e-9..=max + 1e-9).contains(&prix) {
        Ok(())
    } else {
        Err(Refus::PrixHorsBornes)
    }
}

/// Le Trader met un prix à un objet de la soute de sa station (ou le retire). Rien de ce que le Comptoir refuse.
pub fn fixer_prix(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    objet: &str,
    prix: Option<f64>,
    monnaie: &str,
) -> Result<(), Refus> {
    let f = etat.flottes.get_mut(flotte).ok_or(Refus::DemandeInvalide)?;
    if station(d, f) != Some(GenreStation::Marchande) {
        return Err(Refus::DemandeInvalide);
    }
    let Some(prix) = prix else {
        f.etal.remove(objet);
        return Ok(());
    };
    if crate::comptoir::interdit(d, objet) {
        return Err(Refus::InterditAuComptoir);
    }
    if !prix.is_finite() || !crate::change::connue(monnaie) {
        return Err(Refus::DemandeInvalide);
    }
    if f.soute.get(objet).copied().unwrap_or(0.0) <= 0.0 {
        return Err(Refus::ObjetAbsent);
    }
    let prix = (prix * 100.0).round() / 100.0;
    verifier_prix(d, etat, objet, prix, monnaie, 0.0)?;
    etat.flottes[flotte].etal.insert(
        objet.to_string(),
        PrixEtal {
            prix,
            monnaie: monnaie.to_string(),
        },
    );
    Ok(())
}

/// Ce que vend cette flotte : une station marchande déployée, arrêtée.
pub fn offres(d: &Donnees, f: &Flotte) -> Vec<OffreStation> {
    if active(d, f) != Some(GenreStation::Marchande) || f.trajet.is_some() || f.saut.is_some() {
        return Vec::new();
    }
    f.etal
        .iter()
        .filter_map(|(objet, p)| {
            let quantite = f.soute.get(objet).copied().unwrap_or(0.0).floor();
            (quantite >= 1.0).then(|| OffreStation {
                objet: objet.clone(),
                quantite,
                prix: p.prix,
                monnaie: p.monnaie.clone(),
            })
        })
        .collect()
}

/// Ce que coûte un achat, dans la monnaie du prix.
pub fn montant(quantite: f64, prix: f64) -> i64 {
    (quantite * prix - 1e-9).ceil().max(1.0) as i64
}

/// Un colon achète à la station (déployée en `lieu`) : il paie dans sa monnaie. Avec une flotte arrêtée devant, l'objet va
/// en soute ; sinon il arrive par cargo, la course payée en TX comme au Comptoir. Rend le montant payé.
#[allow(clippy::too_many_arguments)]
pub fn acheter(
    d: &Donnees,
    etat: &mut EtatBase,
    lieu: Point,
    offre: &OffreStation,
    quantite: f64,
    flotte: Option<usize>,
    instant: i64,
) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if !(quantite.is_finite() && quantite >= 1.0 && quantite.fract() == 0.0) {
        return Err(Refus::QuantiteInvalide);
    }
    if quantite > offre.quantite {
        return Err(Refus::ObjetAbsent);
    }
    // Un prix d'avant les bornes ne s'achète plus.
    verifier_prix(
        d,
        etat,
        &offre.objet,
        offre.prix,
        &offre.monnaie,
        MARGE_COURS,
    )?;
    let kg = quantite * d.objet(&offre.objet).ok_or(Refus::PasEnVente)?.poids_kg;
    let du = montant(quantite, offre.prix);
    if let Some(n) = flotte {
        let f = crate::actions::flotte_sur_place(d, etat, n, lieu)?;
        if !f.a_la_place(d, &offre.objet, kg) {
            return Err(Refus::SoutePleine);
        }
        crate::change::debiter(etat, &offre.monnaie, du)?;
        *etat.flottes[n]
            .soute
            .entry(offre.objet.clone())
            .or_insert(0.0) += quantite;
        return Ok(du);
    }
    let course_tx = crate::comptoir::livraison(d, etat);
    let tx = if offre.monnaie == etat.planete { du } else { 0 };
    if etat.tx < tx + course_tx {
        return Err(Refus::TxInsuffisants);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    crate::actions::place_commande(d, etat, &[(&offre.objet, kg)])?;
    crate::change::debiter(etat, &offre.monnaie, du)?;
    etat.tx -= course_tx;
    let ville = d.ville(&etat.metropole).unwrap_or_else(|| d.ville_proche());
    etat.commandes.push(Commande {
        compagnie: crate::comptoir::COMPAGNIE.to_string(),
        objet: offre.objet.clone(),
        quantite,
        brut_tx: tx,
        course_tx,
        taxe_tx: 0,
        net_tx: 0,
        decote_tx: 0,
        scripte: false,
        depart: instant,
        arrivee: instant + ville.delai_s,
        achat: true,
        plein: false,
        lignes: Vec::new(),
    });
    Ok(du)
}

/// La station `flotte` de ce Trader a vendu : l'objet quitte sa soute, il touche le prix moins la taxe de l'Imperium, dans
/// la monnaie de son étal.
pub fn encaisser(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    offre: &OffreStation,
    quantite: f64,
    acheteur: &str,
    instant: i64,
) {
    if let Some(f) = etat.flottes.get_mut(flotte) {
        let reste = f.soute.get(&offre.objet).copied().unwrap_or(0.0) - quantite;
        if reste <= 1e-9 {
            f.soute.remove(&offre.objet);
        } else {
            f.soute.insert(offre.objet.clone(), reste);
        }
    }
    let du = montant(quantite, offre.prix);
    let taxe = du * d.metropole.regles.taxe_pct / 100;
    let net = du - taxe;
    // Au Trésor de la planète dont c'est la monnaie.
    crate::parlement::verser(etat, &offre.monnaie, taxe);
    let garde = if offre.monnaie == etat.planete {
        // D985 : une part de la vente rembourse les prêts.
        crate::prets::sur_vente(d, etat, net, instant)
    } else {
        net
    };
    crate::change::crediter(etat, &offre.monnaie, garde);
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::VenteStation {
            objet: offre.objet.clone(),
            quantite,
            net,
            monnaie: offre.monnaie.clone(),
            acheteur: acheteur.to_string(),
        },
    );
}

#[cfg(test)]
mod tests_etal {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::donnees::donnees;
    use crate::flottes::Vaisseau;

    /// D1461 : elle vend sa soute, à son prix et dans sa monnaie ; l'acheteur vient avec une flotte ou se fait livrer.
    #[test]
    fn la_station_marchande_vend_son_stock() {
        let d = donnees();
        let monnaie = crate::donnees::PLANETES_OUVERTES[1];
        let base = |modele: &str| {
            let mut etat = EtatBase::neuve(0);
            etat.tutoriel = TUTO_LIBRE;
            etat.commandes.clear();
            let mut f = Flotte::vide(d.carte.capitale);
            f.vaisseaux.push(Vaisseau::d_usine(d, modele));
            etat.flottes = vec![f];
            etat
        };
        let mut trader = base("station_marchande");
        let lieu = trader.flottes[0].position;
        trader.flottes[0].soute.insert("plaque".into(), 10.0);
        let prix = |objet: &str, prix| Action::FixerPrix {
            flotte: 0,
            objet: objet.into(),
            prix,
            monnaie: monnaie.into(),
        };
        assert_eq!(
            jouer(&mut trader, &prix("vis", Some(2.0)), 0),
            Err(Refus::ObjetAbsent)
        );
        // D2054 : les bornes du Comptoir, et une vieille offre hors bornes ne s'achète plus.
        for trop in [0.01, 1e6] {
            assert_eq!(
                jouer(&mut trader, &prix("plaque", Some(trop)), 0),
                Err(Refus::PrixHorsBornes)
            );
        }
        jouer(&mut trader, &prix("plaque", Some(62.5)), 0).unwrap();
        assert!(
            offres(d, &trader.flottes[0]).is_empty(),
            "repliée, rien à vendre"
        );
        trader.flottes[0].deployee = true;
        let o = offres(d, &trader.flottes[0])[0].clone();
        assert_eq!((o.quantite, o.prix), (10.0, 62.5));
        let mut client = base("ravitailleur");
        assert_eq!(
            acheter(d, &mut client, lieu, &o, 3.0, Some(0), 5),
            Err(Refus::TxInsuffisants)
        );
        let vieille = OffreStation {
            prix: 1e6,
            ..o.clone()
        };
        assert_eq!(
            acheter(d, &mut client, lieu, &vieille, 1.0, Some(0), 5),
            Err(Refus::PrixHorsBornes)
        );
        client.devises.insert(monnaie.into(), 200);
        assert_eq!(acheter(d, &mut client, lieu, &o, 3.0, Some(0), 5), Ok(188));
        assert_eq!(client.flottes[0].soute["plaque"], 3.0);
        encaisser(d, &mut trader, 0, &o, 3.0, "Cliente", 5);
        assert_eq!(trader.flottes[0].soute["plaque"], 7.0);
        let net = 188 - 188 * d.metropole.regles.taxe_pct / 100;
        assert_eq!(trader.devises[monnaie], net);
        client.devises.insert(monnaie.into(), 200);
        client.tx = 1_000;
        let course = crate::comptoir::livraison(d, &client);
        assert_eq!(acheter(d, &mut client, lieu, &o, 2.0, None, 5), Ok(125));
        assert_eq!((client.tx, client.commandes.len()), (1_000 - course, 1));
        jouer(&mut trader, &prix("plaque", None), 0).unwrap();
        assert!(offres(d, &trader.flottes[0]).is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action, Refus};
    use crate::donnees::donnees;
    use crate::flottes::Vaisseau;
    use crate::types::Ligue;

    fn base(ligue: Ligue) -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.ligue = Some(ligue);
        etat
    }

    fn avec_station(etat: &mut EtatBase, modele: &str) -> usize {
        let d = donnees();
        let mut v = Vaisseau::d_usine(d, modele);
        v.degats_pct = 0.0;
        let mut f = Flotte::vide(etat.position(d));
        f.vaisseaux.push(v);
        etat.flottes.push(f);
        etat.flottes.len() - 1
    }

    #[test]
    fn une_station_est_de_sa_ligue_et_seule_dans_sa_flotte() {
        let d = donnees();
        let mut etat = base(Ligue::Raider);
        etat.ajouter("station_radar", 1.0);
        let activer = Action::ActiverVaisseau {
            objet: "station_radar".into(),
        };
        assert_eq!(jouer(&mut etat, &activer, 0), Err(Refus::LigueRequise));
        etat.ligue = Some(Ligue::Support);
        jouer(&mut etat, &activer, 0).unwrap();
        let station = Vaisseau::d_usine(d, "station_radar");
        let fox = Vaisseau::d_usine(d, "buggy");
        assert!(!crate::flottes::melange_possible(
            d,
            &[station.clone(), fox]
        ));
        assert!(crate::flottes::melange_possible(d, &[station]));
    }

    #[test]
    fn deployee_elle_ne_bouge_plus_et_ne_saute_jamais() {
        let d = donnees();
        let mut etat = base(Ligue::Support);
        let n = avec_station(&mut etat, "station_radar");
        assert_eq!(station(d, &etat.flottes[n]), Some(GenreStation::Radar));
        jouer(&mut etat, &Action::DeployerStation { flotte: n }, 0).unwrap();
        let [x, y] = etat.position(d);
        let aller = Action::Deplacer {
            flotte: n,
            x: x + 30.0,
            y,
        };
        assert_eq!(jouer(&mut etat, &aller, 0), Err(Refus::StationDeployee));
        jouer(&mut etat, &Action::ReplierStation { flotte: n }, 0).unwrap();
        let sauter = Action::Sauter {
            flotte: n,
            ville: "cendrelune".into(),
            zone: None,
        };
        assert_eq!(jouer(&mut etat, &sauter, 0), Err(Refus::StationSansSaut));
    }

    #[test]
    fn la_station_radar_repare_et_voit_loin() {
        let d = donnees();
        let mut etat = base(Ligue::Support);
        let n = avec_station(&mut etat, "station_radar");
        let pliee = etat.flottes[n].detection_u(d);
        let mut fox = Vaisseau::d_usine(d, "buggy");
        fox.degats_pct = 50.0;
        let mut f = Flotte::vide(etat.position(d));
        f.vaisseaux.push(fox);
        etat.flottes.push(f);
        reparer(d, &mut etat, 1.0);
        assert_eq!(etat.flottes[n + 1].vaisseaux[0].degats_pct, 50.0);
        etat.flottes[n].deployee = true;
        assert!(etat.flottes[n].detection_u(d) > pliee);
        reparer(d, &mut etat, 1.0);
        let r = d.flottes.station.reparation_pct_h;
        assert!((etat.flottes[n + 1].vaisseaux[0].degats_pct - (50.0 - r)).abs() < 1e-9);
        reparer(d, &mut etat, 100.0);
        assert_eq!(etat.flottes[n + 1].vaisseaux[0].degats_pct, 0.0);
    }

    #[test]
    fn la_station_marchande_ajoute_des_quais() {
        let d = donnees();
        let mut etat = base(Ligue::Trader);
        let avant = etat.quais(d);
        let n = avec_station(&mut etat, "station_marchande");
        assert_eq!(etat.quais(d), avant);
        etat.flottes[n].deployee = true;
        assert_eq!(etat.quais(d), avant + d.flottes.station.quais_marchande);
    }
}
