//! Les stations des ligues (D981 ; Jonathan, 14/12, N4 et N5).
//!
//! Une station est un véhicule de ligue qui prend une flotte à elle seule (« chacune monopolise une flotte, qui ne
//! contient rien d'autre »). Elle avance très lentement sur la vue Surface, ne saute jamais vers une autre planète et
//! ne sert que **déployée** ; on la **replie** pour la déplacer.
//! - **Station radar** (Support) : déployée, elle voit loin (sa détection) et répare les flottes du colon arrêtées
//!   près d'elle (« arrimées ») ; elle porte des tourelles.
//! - **Station marchande** (Trader) : déployée, elle reçoit et expédie des cargos comme des Quais de plus
//!   (« réceptionner et vendre ses items »).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;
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
