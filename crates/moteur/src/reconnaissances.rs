//! D1830 : l'éclaireur du Raider. Avant de raider une colonie d'une autre planète, une flotte en escale là-bas va la voir de près,
//! par la même route qu'un raid et avec les mêmes risques : les Superviseurs la repèrent, un Support l'intercepte, et rien ne
//! dit à la colonie si c'est un raid ou un éclaireur. Arrivée, elle ne tire pas : elle note ce que la colonie lui oppose
//! et ce qu'elle a en stock, en ordre de grandeur, puis rentre à son escale. Interceptée avant, elle n'a rien vu.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::armes::Attaque;
use crate::combat;
use crate::donnees::Donnees;
use crate::etat::EtatBase;

/// Les colonies dont un Raider garde l'observation.
const GARDEES: usize = 12;

/// D1830 : l'éclaireur, dans `donnees/metiers.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEclaireur {
    /// Combien de temps ce qu'il a vu reste sur la fiche de la colonie (secondes réelles).
    #[ts(type = "number")]
    pub garde_s: i64,
}

/// Ce qu'un éclaireur a vu d'une colonie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Reconnaissance {
    /// Le nom de la base, et sa planète.
    pub nom: String,
    pub planete: String,
    #[ts(type = "number")]
    pub instant: i64,
    /// Son état (%), et son bouclier dôme allumé : ses PV, ses PV pleins.
    pub etat_pct: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bouclier: Option<(f64, f64)>,
    /// Ses tourelles qui tireraient, par type d'attaque.
    pub tourelles: Vec<(Attaque, usize)>,
    /// Les gardes d'Open Security, et les véhicules armés à la base (les siens et ceux venus en renfort).
    pub gardes: usize,
    pub vehicules: usize,
    /// Le minerai qu'on pourrait y piller, et l'exotique de la planète qui en fait partie : en ordre de grandeur (kg).
    pub minerai_kg: f64,
    pub exotique_kg: f64,
}

/// Une quantité vue de loin : un seul chiffre qui compte (3 456 → 3 000, 17 800 → 20 000).
pub fn environ(kg: f64) -> f64 {
    if kg < 1.0 {
        return 0.0;
    }
    let pas = 10f64.powf(kg.log10().floor());
    (kg / pas).round() * pas
}

/// Ce que voit une flotte arrivée devant la colonie `cible` de la planète de `ici`. `renforts` : les véhicules d'autres colons
/// qui la défendent.
pub fn observer(
    ici: &Donnees,
    cible: &EtatBase,
    nom: &str,
    renforts: usize,
    instant: i64,
) -> Reconnaissance {
    let mut tourelles: Vec<(Attaque, usize)> = Vec::new();
    for attaque in combat::attaques(&crate::raids::tourelles(ici, cible, instant)) {
        match tourelles.iter_mut().find(|(a, _)| *a == attaque) {
            Some((_, n)) => *n += 1,
            None => tourelles.push((attaque, 1)),
        }
    }
    tourelles.sort_by_key(|&(a, n)| (std::cmp::Reverse(n), a));
    let chez_lui = cible.position(ici);
    let siens: usize = cible
        .flottes
        .iter()
        .filter(|f| f.est_a(ici, chez_lui))
        .map(|f| combat::combattants(ici, f).len())
        .sum();
    let exotique = ici
        .ici()
        .and_then(|p| cible.entrepot.get(&p.exotique).map(|n| (n, &p.exotique)))
        .map_or(0.0, |(n, objet)| n * ici.poids_kg(objet));
    Reconnaissance {
        nom: nom.to_string(),
        planete: ici.planete.clone(),
        instant,
        etat_pct: crate::raids::etat_base_pct(cible),
        bouclier: crate::dome::au_combat(ici, cible),
        tourelles,
        gardes: crate::securite::en_poste(cible, instant) as usize,
        vehicules: siens + renforts,
        minerai_kg: environ(crate::raids::minerai_stocke_kg(ici, cible)),
        exotique_kg: environ(exotique),
    }
}

/// L'éclaireur `numero` est arrivé : son maître garde ce qu'il a vu, à la place de ce qu'il savait de cette colonie, et la flotte
/// rentre à son escale par le même chemin. Rend l'heure de son retour ; aucune : elle n'était plus en route.
pub fn arriver(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    vu: Reconnaissance,
    instant: i64,
) -> Option<i64> {
    let raid = etat
        .flottes
        .get_mut(numero)?
        .saut
        .as_mut()?
        .raid
        .as_mut()
        .filter(|r| r.eclaireur && r.demi_tour.is_none())?;
    raid.demi_tour = Some(raid.arrivee);
    let retour = raid.fin();
    let garde_s = d.metiers.raider.eclaireur.garde_s;
    let raconte = crate::journal::Evenement::Reconnaissance {
        flotte: numero,
        base: vu.nom.clone(),
        planete: vu.planete.clone(),
    };
    etat.reconnaissances
        .retain(|r| r.nom != vu.nom && instant - r.instant < garde_s);
    etat.reconnaissances.push(vu);
    let trop = etat.reconnaissances.len().saturating_sub(GARDEES);
    etat.reconnaissances.drain(..trop);
    crate::journal::noter(etat, instant, raconte);
    Some(retour)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};
    use crate::raids::RaidEnRoute;

    #[test]
    fn on_ne_voit_qu_un_ordre_de_grandeur() {
        for (vrai, vu) in [
            (0.4, 0.0),
            (7.0, 7.0),
            (94.0, 90.0),
            (3_456.0, 3_000.0),
            (17_800.0, 20_000.0),
            (96_000.0, 100_000.0),
        ] {
            assert_eq!(environ(vrai), vu, "{vrai}");
        }
    }

    #[test]
    fn l_eclaireur_note_et_rentre() {
        let d = donnees();
        let ici = donnees_de("aliare");
        let exotique = ici.ici().unwrap().exotique.clone();
        let mut cible = EtatBase::neuve_avec(ici, 0);
        cible.entrepot.clear();
        cible.entrepot.insert(exotique, 340.0);
        cible.tourelles = vec!["tourelle_normale_1".into(); 2];
        cible.contremesures.clear();
        let vu = observer(ici, &cible, "Avant-poste de Vera", 3, 1_000);
        assert_eq!(vu.vehicules, 3);
        assert_eq!(vu.exotique_kg, 300.0);
        assert_eq!(vu.minerai_kg, 300.0);
        assert_eq!(vu.planete, "aliare");

        let mut etat = EtatBase::neuve_avec(d, 0);
        assert_eq!(arriver(d, &mut etat, 0, vu.clone(), 1_000), None);
        etat.flottes = vec![crate::flottes::Flotte::vide([0.0, 0.0])];
        etat.flottes[0].saut = Some(crate::flottes::Saut {
            ville: "cendrelune".into(),
            depart: 0,
            arrivee: 100,
            retour: false,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            zone: None,
            raid: Some(RaidEnRoute {
                nom: vu.nom.clone(),
                depart: 400,
                arrivee: 1_000,
                eclaireur: true,
                ..RaidEnRoute::vide()
            }),
            pillage: None,
            iris: false,
        });
        assert_eq!(arriver(d, &mut etat, 0, vu.clone(), 1_000), Some(1_600));
        assert_eq!(etat.reconnaissances, vec![vu.clone()]);
        // Elle rentre : elle ne voit pas deux fois.
        assert_eq!(arriver(d, &mut etat, 0, vu.clone(), 1_100), None);
        // Plus tard, une autre colonie : la première observation est périmée.
        let garde = d.metiers.raider.eclaireur.garde_s;
        etat.flottes[0].saut.as_mut().unwrap().raid = Some(RaidEnRoute {
            depart: garde,
            arrivee: garde + 2_000,
            eclaireur: true,
            ..RaidEnRoute::vide()
        });
        let autre = Reconnaissance {
            nom: "Avant-poste de Tom".into(),
            instant: garde + 2_000,
            ..vu
        };
        assert!(arriver(d, &mut etat, 0, autre.clone(), garde + 2_000).is_some());
        assert_eq!(etat.reconnaissances, vec![autre]);
    }
}
