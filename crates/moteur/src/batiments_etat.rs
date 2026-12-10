//! Les bâtiments des structures d'État (D891, Jonathan, 10/12) : « les bâtiments des Superviseurs, de la Capitale,
//! de la Métropole, des bastions, des zergs sont comme ceux du joueur : ils ont un niveau qui détermine combien on
//! peut charger d'items, leurs pouvoirs ». La Capitale les fait monter par ses projets planétaires : chaque bâtiment
//! d'État a son chantier (`chantiers.toml`), dont le niveau est celui du bâtiment sur toute la planète, et dont
//! l'effet est ce que le bâtiment gagne. Ce module en tire les règles du front et des Superviseurs de la planète.
//! PROVISOIRE (Q-K125) : les chiffres sont dans `chantiers.toml`.

use std::collections::BTreeMap;

use crate::chantiers::Avancement;
use crate::donnees::Donnees;
use crate::front::ReglesFront;
use crate::superviseurs::ReglesSuperviseurs;

/// Bastions : le Dépôt (capacité en carburant et plaques, en %).
pub const DEPOT: &str = "bastion_depot";
/// Bastions : l'Enceinte (capacité de son stockage de munitions, en % ; emplacements de tourelles).
pub const ENCEINTE: &str = "bastion_enceinte";
/// Bastions : le Générateur (remise en état du bastion ravitaillé, en %).
pub const GENERATEUR: &str = "bastion_generateur";
/// Bastions : le Commandement (ses opérateurs ; le renfort des colons suit leur nombre).
pub const COMMANDEMENT: &str = "bastion_commandement";
/// Bastions : la Caserne (ses Prédaciens ; ils retiennent la pression de la couvée).
pub const CASERNE: &str = "bastion_caserne";
/// Superviseurs : la Gare de transit (les lots qu'il garde en attente).
pub const GARE: &str = "superviseur_gare";
/// Superviseurs : la Douane (les frais d'acheminement des dépôts des colons, en %).
pub const DOUANE: &str = "superviseur_douane";
/// Superviseurs : le Globe (la vitesse de réparation après un sabotage, en %).
pub const GLOBE: &str = "superviseur_globe";

/// D892 : la Capitale. Chaque usine (`capitale.toml`) a son chantier `capitale_{id}` : sa production, en %.
pub const PREFIXE_USINE: &str = "capitale_";
/// D892 : les Métropoles : le Port des cargos (la baisse des frais de port, en %).
pub const PORT: &str = "metropole_port";
/// D892 : les Remparts des Métropoles et de la Capitale (la vitesse de réparation après un sabotage, en %).
pub const REMPART: &str = "rempart";

/// Chaque quart de garnison en plus dans la Caserne retient tant de la pression de la couvée.
const CASERNE_PAR_QUART: f64 = 0.05;

/// Les niveaux des chantiers d'une planète, comme le serveur les garde (ou la copie qu'en a la base).
pub type Niveaux = BTreeMap<String, u32>;

/// Les niveaux d'après l'avancement des chantiers de la planète.
pub fn niveaux(chantiers: &BTreeMap<String, Avancement>) -> Niveaux {
    chantiers
        .iter()
        .map(|(id, a)| (id.clone(), a.niveau))
        .collect()
}

/// L'effet du bâtiment d'État `id` à son niveau sur la planète (celui de son chantier) ; `None` sans chantier.
pub fn effet(d: &Donnees, niveaux: &Niveaux, id: &str) -> Option<f64> {
    let fiche = d.chantiers.chantiers.iter().find(|c| c.id == id)?;
    Some(fiche.effet(niveaux.get(id).copied().unwrap_or(0)))
}

/// L'effet au niveau 0 (la base, sans projet de la Capitale).
pub fn effet_base(d: &Donnees, id: &str) -> Option<f64> {
    effet(d, &Niveaux::new(), id)
}

/// Les règles du front de la planète, ses bâtiments de bastion à leur niveau.
pub fn regles_front(d: &Donnees, niveaux: &Niveaux) -> ReglesFront {
    let mut r = d.front.clone();
    let pct = |id: &str| effet(d, niveaux, id).map_or(1.0, |v| v / 100.0);
    let depot = pct(DEPOT);
    r.carburant_kg *= depot;
    r.plaques *= depot;
    r.munitions_kg *= pct(ENCEINTE);
    r.tenue_pct_h *= pct(GENERATEUR);
    if let (Some(n), Some(base)) = (effet(d, niveaux, COMMANDEMENT), effet_base(d, COMMANDEMENT)) {
        if base > 0.0 {
            r.renfort_pct_h *= n / base;
        }
    }
    if let (Some(n), Some(base)) = (effet(d, niveaux, CASERNE), effet_base(d, CASERNE)) {
        if base > 0.0 {
            let quarts = (n - base) / base * 4.0;
            r.pression_pct_h *= (1.0 - CASERNE_PAR_QUART * quarts).max(0.25);
        }
    }
    if let Some(n) = effet(d, niveaux, GARE) {
        r.logistique.capacite_lots = n.round().max(1.0) as usize;
    }
    if let Some(n) = effet(d, niveaux, DOUANE) {
        r.acheminement_tx_par_t_ku *= (n / 100.0).max(0.0);
    }
    r
}

/// Les emplacements de tourelles de l'Enceinte d'un bastion (2 de plus par niveau, D891).
pub fn emplacements(d: &Donnees, niveaux: &Niveaux) -> u32 {
    let g = &d.front.garnison;
    g.emplacements + g.emplacements_par_niveau * niveaux.get(ENCEINTE).copied().unwrap_or(0)
}

/// Les règles des Superviseurs de la planète, leur Globe à son niveau.
pub fn regles_superviseurs(d: &Donnees, niveaux: &Niveaux) -> ReglesSuperviseurs {
    let mut r = d.flottes.combat.sabotage.clone();
    if let Some(n) = effet(d, niveaux, GLOBE) {
        r.reparation_pct_h *= n / 100.0;
    }
    r
}

/// D892 : la production d'une usine de la Capitale, en part de celle de `capitale.toml` (1 sans chantier).
pub fn production_usine(d: &Donnees, niveaux: &Niveaux, usine: &str) -> f64 {
    effet(d, niveaux, &format!("{PREFIXE_USINE}{usine}")).map_or(1.0, |v| v / 100.0)
}

/// D892 : la baisse des frais de port des cargos par le Port des Métropoles, en %.
pub fn baisse_port_pct(d: &Donnees, niveaux: &Niveaux) -> f64 {
    effet(d, niveaux, PORT).unwrap_or(0.0).clamp(0.0, 100.0)
}

/// D891, D892 : les règles d'une structure d'État de la planète par son rang (`superviseurs::structures`) : un
/// Superviseur répare au niveau de son Globe, une Métropole ou la Capitale au niveau de ses Remparts.
pub fn regles_structure(d: &Donnees, niveaux: &Niveaux, rang: usize) -> ReglesSuperviseurs {
    if rang < d.carte.superviseurs.len() {
        return regles_superviseurs(d, niveaux);
    }
    let mut r = d.flottes.combat.sabotage.clone();
    if let Some(n) = effet(d, niveaux, REMPART) {
        r.reparation_pct_h *= n / 100.0;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Sans projet de la Capitale, les règles sont celles des fichiers ; chaque niveau les améliore.
    #[test]
    fn les_niveaux_des_batiments_d_etat_changent_les_regles() {
        let d = donnees();
        let rien = Niveaux::new();
        let r0 = regles_front(d, &rien);
        assert_eq!(r0.carburant_kg, d.front.carburant_kg);
        assert_eq!(r0.munitions_kg, d.front.munitions_kg);
        assert_eq!(r0.pression_pct_h, d.front.pression_pct_h);
        assert_eq!(r0.renfort_pct_h, d.front.renfort_pct_h);
        assert_eq!(
            r0.logistique.capacite_lots,
            d.front.logistique.capacite_lots
        );
        assert_eq!(
            r0.acheminement_tx_par_t_ku,
            d.front.acheminement_tx_par_t_ku
        );
        assert_eq!(emplacements(d, &rien), d.front.garnison.emplacements);
        let tout: Niveaux = [
            DEPOT,
            ENCEINTE,
            GENERATEUR,
            COMMANDEMENT,
            CASERNE,
            GARE,
            DOUANE,
            GLOBE,
        ]
        .iter()
        .map(|id| (id.to_string(), 2))
        .collect();
        let r2 = regles_front(d, &tout);
        assert!(r2.carburant_kg > r0.carburant_kg && r2.plaques > r0.plaques);
        assert!(r2.munitions_kg > r0.munitions_kg);
        assert!(r2.tenue_pct_h > r0.tenue_pct_h);
        assert!(r2.renfort_pct_h > r0.renfort_pct_h);
        assert!(r2.pression_pct_h < r0.pression_pct_h);
        assert!(r2.logistique.capacite_lots > r0.logistique.capacite_lots);
        assert!(r2.acheminement_tx_par_t_ku < r0.acheminement_tx_par_t_ku);
        assert!(emplacements(d, &tout) > emplacements(d, &rien));
        assert!(
            regles_superviseurs(d, &tout).reparation_pct_h
                > d.flottes.combat.sabotage.reparation_pct_h
        );
        // D892 : les usines, le Port, les Remparts.
        let villes: Niveaux = [PORT, REMPART, "capitale_arsenal"]
            .iter()
            .map(|id| (id.to_string(), 3))
            .collect();
        assert_eq!(production_usine(d, &rien, "arsenal"), 1.0);
        assert!(production_usine(d, &villes, "arsenal") > 1.0);
        assert_eq!(baisse_port_pct(d, &rien), 0.0);
        assert!(baisse_port_pct(d, &villes) > 0.0);
        let capitale = d.carte.superviseurs.len() + d.carte.villes.len();
        assert!(
            regles_structure(d, &villes, capitale).reparation_pct_h
                > d.flottes.combat.sabotage.reparation_pct_h
        );
        for u in &d.capitale.usines {
            assert!(
                effet_base(d, &format!("{PREFIXE_USINE}{}", u.id)).is_some(),
                "{}",
                u.id
            );
        }
        // Chaque chantier d'un bâtiment d'État demande une pièce connue.
        for id in tout.keys() {
            let c = d.chantiers.chantiers.iter().find(|c| &c.id == id).unwrap();
            assert!(d.objet(&c.objet).is_some(), "{id}");
            assert!(!c.niveaux.is_empty(), "{id}");
        }
    }
}
