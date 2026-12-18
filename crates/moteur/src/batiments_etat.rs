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
/// Bastions : la Caserne (ses Prédaciens ; D1114 : une escouade au combat par dizaine).
pub const CASERNE: &str = "bastion_caserne";
/// Superviseurs : la Gare de transit ; D1193 : ses lignes, autant de trains à la fois (`lignes.rs`).
pub const GARE: &str = "superviseur_gare";
/// Superviseurs : la Douane (les frais d'acheminement des dépôts des colons, en %) ; D1193 : un module de son Chantier.
pub const DOUANE: &str = "superviseur_douane";
/// D1193 : Superviseurs : le Dépôt (les lots qu'il garde en attente ; avant, l'effet de la Gare). Le Globe est retiré.
pub const DEPOT_SUPERVISEUR: &str = "superviseur_depot";

/// D892 : la Capitale. Chaque usine (`capitale.toml`) a son chantier `capitale_{id}` : sa production, en %.
pub const PREFIXE_USINE: &str = "capitale_";
/// D892 : les Métropoles : le Port des cargos (la baisse des frais de port, en %).
pub const PORT: &str = "metropole_port";
/// D892 : les Remparts des Métropoles et de la Capitale (la vitesse de réparation après un sabotage, en %). D1193 : c'est
/// leur Chantier.
pub const REMPART: &str = "rempart";
/// D1193 : l'Enceinte de la Capitale et des Métropoles (tourelles, bouclier, radar, munitions).
pub const ENCEINTE_ETAT: &str = "etat_enceinte";
/// D1193 : leur Caserne (les unités).
pub const CASERNE_ETAT: &str = "etat_caserne";
/// D1193 : leur Dépôt (objets et liquides).
pub const DEPOT_ETAT: &str = "etat_depot";
/// D1193 : leur Commandement (les androïdes, le CPU).
pub const COMMANDEMENT_ETAT: &str = "etat_commandement";
/// D1193 : les bâtiments de l'infrastructure de la Capitale et des Métropoles, dans l'ordre de leur page Composants.
pub const INFRASTRUCTURE: [&str; 5] = [
    REMPART,
    ENCEINTE_ETAT,
    CASERNE_ETAT,
    DEPOT_ETAT,
    COMMANDEMENT_ETAT,
];

/// Les niveaux des chantiers d'une planète, comme le serveur les garde (ou la copie qu'en a la base).
pub type Niveaux = BTreeMap<String, u32>;

/// Les niveaux d'après l'avancement des chantiers de la planète.
pub fn niveaux(chantiers: &BTreeMap<String, Avancement>) -> Niveaux {
    chantiers
        .iter()
        .map(|(id, a)| (id.clone(), a.niveau))
        .collect()
}

/// L'effet du bâtiment d'État `id` à son niveau sur la planète (celui de son chantier) ; `None` sans chantier. Pour un
/// chantier par région (D937), l'effet sans projet : passer par `effet_dans`.
pub fn effet(d: &Donnees, niveaux: &Niveaux, id: &str) -> Option<f64> {
    let fiche = d.chantiers.chantiers.iter().find(|c| c.id == id)?;
    Some(fiche.effet(niveaux.get(id).copied().unwrap_or(0)))
}

/// D937 : l'effet du bâtiment d'État `id` dans une région (son chantier par région), ou sur la planète.
pub fn effet_dans(d: &Donnees, niveaux: &Niveaux, id: &str, region: &str) -> Option<f64> {
    let fiche = d.chantiers.chantiers.iter().find(|c| c.id == id)?;
    let cle = if fiche.par_region {
        crate::regions::cle(id, region)
    } else {
        id.to_string()
    };
    Some(fiche.effet(niveaux.get(&cle).copied().unwrap_or(0)))
}

/// D937 : les projets reçus par le chantier `id` dans une région (ou sur la planète).
pub fn projets(d: &Donnees, niveaux: &Niveaux, id: &str, region: &str) -> u32 {
    let par_region = d
        .chantiers
        .chantiers
        .iter()
        .any(|c| c.id == id && c.par_region);
    let cle = if par_region {
        crate::regions::cle(id, region)
    } else {
        id.to_string()
    };
    niveaux.get(&cle).copied().unwrap_or(0)
}

/// L'effet au niveau 0 (la base, sans projet de la Capitale).
pub fn effet_base(d: &Donnees, id: &str) -> Option<f64> {
    effet(d, &Niveaux::new(), id)
}

/// D937 : les bâtiments d'un bastion de cette région, à leur niveau, appliqués aux règles du front.
fn appliquer_bastion(d: &Donnees, niveaux: &Niveaux, region: &str, r: &mut ReglesFront) {
    let e = |id: &str| effet_dans(d, niveaux, id, region);
    let pct = |id: &str| e(id).map_or(1.0, |v| v / 100.0);
    let depot = pct(DEPOT);
    r.carburant_kg *= depot;
    r.plaques *= depot;
    r.munitions_kg *= pct(ENCEINTE);
    // D1158 : ses emplacements de tourelles, au niveau de l'Enceinte de sa région.
    r.garnison.emplacements = emplacements(d, niveaux, region);
    r.tenue_pct_h *= pct(GENERATEUR);
    // D1121 : ses opérateurs font aller les plaques plus loin (moins de plaques par point d'état réparé).
    if let (Some(n), Some(base)) = (e(COMMANDEMENT), effet_base(d, COMMANDEMENT)) {
        if n > 0.0 && base > 0.0 {
            r.plaques_par_pct *= base / n;
        }
    }
    // D1114 : la Caserne, ses Prédaciens : une escouade au combat par dizaine. D1159 (lot T5) : c'est son casernement,
    // combien d'escouades il loge ; elles viennent de la Caserne de la Capitale (plus de reformation sur place).
    if let Some(n) = e(CASERNE) {
        r.escouades = (n / crate::flottes::PREDACIENS_PAR_ESCOUADE).floor();
    }
}

/// Les règles du front de la planète (`d` : ses données), ses bâtiments d'État à leur niveau. D937 : chaque bastion a
/// ses règles, ses bâtiments au niveau de sa région (`ReglesFront::bastion`) ; chaque Superviseur sa Gare et sa
/// Douane au niveau de la sienne. Les règles de tête sont celles d'un bastion sans projet.
pub fn regles_front(d: &Donnees, niveaux: &Niveaux) -> ReglesFront {
    let mut r = d.front.clone();
    if let Some(n) = effet_base(d, DEPOT_SUPERVISEUR) {
        r.logistique.capacite_lots = n.round().max(1.0) as usize;
    }
    let region_sup = |rang: usize| crate::regions::du_superviseur(d, rang).unwrap_or_default();
    r.logistique.lots_par_superviseur = (0..d.carte.superviseurs.len())
        .map(|k| {
            effet_dans(d, niveaux, DEPOT_SUPERVISEUR, &region_sup(k))
                .map_or(r.logistique.capacite_lots, |n| n.round().max(1.0) as usize)
        })
        .collect();
    r.douane_par_superviseur = (0..d.carte.superviseurs.len())
        .map(|k| {
            effet_dans(d, niveaux, DOUANE, &region_sup(k)).map_or(1.0, |n| (n / 100.0).max(0.0))
        })
        .collect();
    r.par_bastion = d
        .carte
        .bastions
        .iter()
        .map(|b| {
            let mut rb = r.clone();
            appliquer_bastion(d, niveaux, &crate::regions::de_point(d, b.point), &mut rb);
            rb
        })
        .collect();
    r
}

/// Les emplacements de tourelles de l'Enceinte d'un bastion de cette région (2 de plus par projet, D891, D937).
pub fn emplacements(d: &Donnees, niveaux: &Niveaux, region: &str) -> u32 {
    let g = &d.front.garnison;
    g.emplacements + g.emplacements_par_niveau * projets(d, niveaux, ENCEINTE, region)
}

/// Les règles des Superviseurs d'une région (D937). D1193 : sans Globe, ils réparent à la vitesse de base.
pub fn regles_superviseurs(d: &Donnees, _niveaux: &Niveaux, _region: &str) -> ReglesSuperviseurs {
    d.flottes.combat.sabotage.clone()
}

/// D892 : la production d'une usine de la Capitale, en part de celle de `capitale.toml` (1 sans chantier).
pub fn production_usine(d: &Donnees, niveaux: &Niveaux, usine: &str) -> f64 {
    effet(d, niveaux, &format!("{PREFIXE_USINE}{usine}")).map_or(1.0, |v| v / 100.0)
}

/// D892, D937 : la baisse des frais de port des cargos par le Port de la Métropole `ville`, en %.
pub fn baisse_port_pct(d: &Donnees, niveaux: &Niveaux, ville: &str) -> f64 {
    effet_dans(d, niveaux, PORT, ville)
        .unwrap_or(0.0)
        .clamp(0.0, 100.0)
}

/// D1112 : les bâtiments d'État d'une sorte de structure ; la somme de leurs niveaux fait le sien.
pub fn batiments_de(d: &Donnees, sorte: &str) -> Vec<String> {
    use crate::structures as s;
    let liste: &[&str] = match sorte {
        s::BASTION => &[DEPOT, ENCEINTE, GENERATEUR, COMMANDEMENT, CASERNE],
        // D1151 : le Radar (niveau 10 à 100 dans sa région, affiché sur la page) compte aussi.
        // D1193 : Gare, Dépôt, Enceinte (le Radar) ; la Douane, module du Chantier, garde ses niveaux.
        s::SUPERVISEUR => &[GARE, DEPOT_SUPERVISEUR, crate::chantiers::RADAR, DOUANE],
        // D1193 : leur infrastructure (Chantier = Remparts, Enceinte, Caserne, Dépôt, Commandement) ; le Port en plus.
        s::METROPOLE => &[
            PORT,
            REMPART,
            ENCEINTE_ETAT,
            CASERNE_ETAT,
            DEPOT_ETAT,
            COMMANDEMENT_ETAT,
        ],
        s::CAPITALE => &[
            REMPART,
            ENCEINTE_ETAT,
            CASERNE_ETAT,
            DEPOT_ETAT,
            COMMANDEMENT_ETAT,
        ],
        _ => &[],
    };
    let mut ids: Vec<String> = liste.iter().map(|id| id.to_string()).collect();
    if sorte == s::CAPITALE {
        ids.extend(
            d.chantiers
                .chantiers
                .iter()
                .filter(|c| c.id.starts_with(PREFIXE_USINE))
                .map(|c| c.id.clone()),
        );
    }
    ids
}

/// D936, D937 : le niveau d'un bâtiment d'État dans une région : un bâtiment par région part de `radar_depart` et
/// gagne `radar_par_projet` niveaux par projet ; une usine a le niveau de son chantier.
pub fn niveau_batiment(d: &Donnees, niveaux: &Niveaux, id: &str, region: &str) -> u32 {
    let projets = projets(d, niveaux, id, region);
    let par_region = d
        .chantiers
        .chantiers
        .iter()
        .any(|c| c.id == id && c.par_region);
    if par_region {
        d.flottes.combat.sabotage.niveau_radar(projets)
    } else {
        projets
    }
}

/// D1151 : le plus haut niveau d'un bâtiment d'État : celui d'un bâtiment par région (`radar_max`), ou le nombre de
/// projets d'une usine de la Capitale.
pub fn niveau_max_batiment(d: &Donnees, id: &str) -> u32 {
    match d.chantiers.chantiers.iter().find(|c| c.id == id) {
        Some(c) if c.par_region => d.flottes.combat.sabotage.radar_max,
        Some(c) => c.niveaux.len() as u32,
        None => 0,
    }
}

/// D1151 : le niveau le plus bas (aucun projet) et le plus haut (tous les projets) d'une structure d'État : la somme
/// de ceux de ses bâtiments. Sa fiche de combat (`niveaux`) doit dire la même chose.
pub fn niveaux_extremes(d: &Donnees, sorte: &str) -> [u32; 2] {
    let ids = batiments_de(d, sorte);
    [
        ids.iter()
            .map(|id| niveau_batiment(d, &Niveaux::new(), id, "nulle_part"))
            .sum(),
        ids.iter().map(|id| niveau_max_batiment(d, id)).sum(),
    ]
}

/// D1138, D1151 : la région dont une structure d'État de la planète (son rang, `superviseurs::structures`) prend les
/// bâtiments : un Superviseur, sa région ; une Métropole ou la Capitale, sa ville (ses Remparts, son Port).
pub fn region_structure(d: &Donnees, rang: usize) -> String {
    match crate::superviseurs::structures(d).get(rang) {
        Some(_) if rang < d.carte.superviseurs.len() => crate::regions::id_region(rang),
        Some((_, p)) => crate::regions::ville_de_point(d, *p),
        None => crate::regions::CAPITALE.to_string(),
    }
}

/// D1112 : le niveau d'une structure d'État (bastion, Superviseur, Métropole, Capitale) : la somme de ceux de ses
/// bâtiments dans sa région.
pub fn niveau_structure(d: &Donnees, niveaux: &Niveaux, sorte: &str, region: &str) -> u32 {
    batiments_de(d, sorte)
        .iter()
        .map(|id| niveau_batiment(d, niveaux, id, region))
        .sum()
}

/// D891, D892 : les règles d'une structure d'État de la planète par son rang (`superviseurs::structures`) : un
/// Superviseur répare au niveau de son Globe, une Métropole ou la Capitale au niveau de ses Remparts ; D937 : ceux de
/// sa région.
pub fn regles_structure(d: &Donnees, niveaux: &Niveaux, rang: usize) -> ReglesSuperviseurs {
    let region = region_structure(d, rang);
    if rang < d.carte.superviseurs.len() {
        return regles_superviseurs(d, niveaux, &region);
    }
    let mut r = d.flottes.combat.sabotage.clone();
    if let Some(n) = effet_dans(d, niveaux, REMPART, &region) {
        r.reparation_pct_h *= n / 100.0;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D1151 : le même modèle partout : la fiche de combat de chaque structure d'État va du niveau de ses bâtiments sans
    /// projet à celui de tous leurs projets (la somme de leurs niveaux) ; une Métropole et la Capitale prennent ceux de leur
    /// ville au combat comme sur leur page.
    #[test]
    fn les_fiches_suivent_la_somme_des_batiments() {
        use crate::structures as st;
        let d = donnees();
        for sorte in [st::BASTION, st::SUPERVISEUR, st::METROPOLE, st::CAPITALE] {
            let fiche = st::fiche(d, sorte).unwrap();
            assert_eq!(fiche.niveaux, niveaux_extremes(d, sorte), "{sorte}");
        }
        let n = d.carte.superviseurs.len();
        for rang in n..crate::superviseurs::structures(d).len() {
            let region = region_structure(d, rang);
            let mut niveaux = Niveaux::new();
            niveaux.insert(crate::regions::cle(REMPART, &region), 3);
            let cible = crate::superviseurs::cible_infra(d, &niveaux, rang).unwrap();
            assert_eq!(
                cible.niveau,
                niveau_structure(d, &niveaux, &cible.sorte, &region),
                "{rang}"
            );
            assert!(
                cible.niveau > niveaux_extremes(d, &cible.sorte)[0],
                "{rang}"
            );
        }
    }

    /// Sans projet de la Capitale, les règles sont celles des fichiers ; D937 : chaque projet améliore les bâtiments de
    /// sa région seulement (bastions, Superviseurs, Port, Remparts), les usines toute la planète.
    #[test]
    fn les_niveaux_des_batiments_d_etat_changent_les_regles() {
        let d = donnees();
        let rien = Niveaux::new();
        let r0 = regles_front(d, &rien);
        assert_eq!(r0.carburant_kg, d.front.carburant_kg);
        assert_eq!(r0.munitions_kg, d.front.munitions_kg);
        assert!(r0.escouades >= 10.0, "{}", r0.escouades);
        assert_eq!(r0.plaques_par_pct, d.front.plaques_par_pct);
        assert_eq!(
            r0.logistique.capacite_lots,
            d.front.logistique.capacite_lots
        );
        assert_eq!(
            r0.acheminement_au(Some(0)),
            d.front.acheminement_tx_par_t_ku
        );
        assert_eq!(r0.par_bastion.len(), d.carte.bastions.len());
        // Deux projets de chaque bâtiment dans la région du premier bastion.
        let b0 = crate::regions::de_point(d, d.carte.bastions[0].point);
        let ailleurs = (0..d.carte.bastions.len())
            .find(|&k| crate::regions::de_point(d, d.carte.bastions[k].point) != b0)
            .expect("des bastions dans deux régions");
        let ids = [
            DEPOT,
            ENCEINTE,
            GENERATEUR,
            COMMANDEMENT,
            CASERNE,
            GARE,
            DOUANE,
            DEPOT_SUPERVISEUR,
            REMPART,
        ];
        let tout: Niveaux = ids
            .iter()
            .map(|id| (crate::regions::cle(id, &b0), 2))
            .collect();
        let r2 = regles_front(d, &tout);
        let (a, b) = (r2.bastion(0), r0.bastion(0));
        assert!(a.carburant_kg > b.carburant_kg && a.plaques > b.plaques);
        assert!(a.munitions_kg > b.munitions_kg);
        assert!(a.tenue_pct_h > b.tenue_pct_h);
        assert!(a.plaques_par_pct < b.plaques_par_pct);
        assert!(a.escouades > b.escouades);
        assert_eq!(r2.bastion(ailleurs).carburant_kg, d.front.carburant_kg);
        assert!(emplacements(d, &tout, &b0) > emplacements(d, &rien, &b0));
        assert_eq!(
            emplacements(d, &tout, "nulle_part"),
            d.front.garnison.emplacements
        );
        // Les Superviseurs de cette région : plus de lots (leur Dépôt), moins de frais.
        let sup = (0..d.carte.superviseurs.len())
            .find(|&k| crate::regions::du_superviseur(d, k).as_deref() == Some(b0.as_str()))
            .unwrap();
        let autre = (0..d.carte.superviseurs.len())
            .find(|&k| crate::regions::du_superviseur(d, k).as_deref() != Some(b0.as_str()))
            .unwrap();
        assert!(
            r2.logistique.capacite_de(&format!("superviseur:{sup}")) > r0.logistique.capacite_lots
        );
        assert_eq!(
            r2.logistique.capacite_de(&format!("superviseur:{autre}")),
            r0.logistique.capacite_lots
        );
        assert!(r2.acheminement_au(Some(sup)) < r0.acheminement_au(Some(sup)));
        assert_eq!(
            r2.acheminement_au(Some(autre)),
            r0.acheminement_au(Some(autre))
        );
        // D1193 : plus de Globe, la réparation reste celle de base.
        assert_eq!(
            regles_structure(d, &tout, sup).reparation_pct_h,
            d.flottes.combat.sabotage.reparation_pct_h
        );
        assert_eq!(
            regles_structure(d, &tout, autre).reparation_pct_h,
            d.flottes.combat.sabotage.reparation_pct_h
        );
        // D892 : les usines (toute la planète), le Port d'une Métropole, les Remparts de la Capitale.
        let villes: Niveaux = [
            ("capitale_arsenal".to_string(), 3),
            (crate::regions::cle(PORT, "port_selene"), 3),
            (crate::regions::cle(REMPART, crate::regions::CAPITALE), 3),
        ]
        .into();
        assert_eq!(production_usine(d, &rien, "arsenal"), 1.0);
        assert!(production_usine(d, &villes, "arsenal") > 1.0);
        assert_eq!(baisse_port_pct(d, &rien, "port_selene"), 0.0);
        assert!(baisse_port_pct(d, &villes, "port_selene") > 0.0);
        assert_eq!(baisse_port_pct(d, &villes, "hautbourg"), 0.0);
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
        // Chaque chantier d'un bâtiment d'État demande une pièce connue, par région, en 9 projets ; le Port n'existe pas
        // dans la région de la Capitale.
        for id in ids.iter().chain([&PORT]) {
            let c = d.chantiers.chantiers.iter().find(|c| &c.id == id).unwrap();
            assert!(d.objet(&c.objet).is_some(), "{id}");
            assert!(c.par_region, "{id}");
            assert_eq!(c.niveaux.len(), 9, "{id}");
        }
        let port = d.chantiers.chantiers.iter().find(|c| c.id == PORT).unwrap();
        assert!(!port
            .regions(d)
            .iter()
            .any(|r| r == crate::regions::CAPITALE));
    }
}
