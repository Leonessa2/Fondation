//! Le registre de l'économie de l'État (D1154, PLAN-ECONOMIE-TERRAN § 3.1 ; Jonathan, 17/12 : « qu'il y ait une
//! traçabilité de A à Z sans possibilité de faire spawn illimité »).
//!
//! Chaque mouvement d'une matière de l'État (extraite par une mine, achetée par un colon, chargée dans un train,
//! fabriquée, consommée…) est une ligne : de quel lieu, vers quel lieu, combien, pourquoi. Le serveur les écrit dans la
//! table `etat_registre` et n'en efface jamais. Un lieu qui n'est pas un stock de l'État (le sol d'une mine, la base
//! d'un colon) est une **source** ou un **puits** : ce qui en vient ou y va n'a pas de stock à tenir.
//!
//! Le contrôle : pour chaque lieu de l'État et chaque objet, le stock tenu doit valoir ce qui y est entré moins ce qui
//! en est sorti ([`bilan`]). Un écart, c'est une matière apparue ou disparue sans ligne : un « spawn ».

use std::collections::BTreeMap;

/// Pourquoi une matière bouge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cause {
    /// Le stock de départ d'un lieu, une seule fois (une mine ouverte pleine).
    DotationInitiale,
    /// Des robots d'État l'ont tirée du sol.
    Extraction,
    /// Un colon l'a achetée (elle quitte l'État).
    AchatJoueur,
    /// D1155 : fabriquée par un bâtiment de la Capitale (D1156 : la sortie d'un atelier, qui a pris ses entrées).
    Fabrication,
    /// D1156 : prise par un bâtiment de la Capitale pour fabriquer (l'entrée d'un atelier).
    FabricationEntree,
    /// D1156 : livrée à la Capitale par un colon (la commande du jour, D750) : elle entre dans le stock de l'État.
    CommandeJour,
    /// D1157 : vendue par la Capitale aux Métropoles (ses sous-produits, ce qui dépasse sa réserve) : elle quitte l'État.
    Export,
    /// D1155 : déposée par un colon à une gare, pour un bastion.
    LivraisonColon,
    /// D1155 : chargée dans un train d'État (à une gare, à la Capitale, à une mine).
    Chargement,
    /// D1155 : déchargée d'un train d'État à sa gare d'arrivée.
    Dechargement,
    /// D1155 : un train d'État passe une gare avec elle à bord (une ligne de suivi : de et vers sont le train).
    Passage,
    /// D1155 : livrée au bastion de sa région par la gare (convoi routier).
    LivraisonBastion,
    /// D1155 : prise à un train d'État par une flotte d'une autre planète (D958).
    Pillage,
    /// D1160 : posée par un Superviseur pour se réparer (prise à sa gare).
    Reparation,
    /// D1168 : un robot ouvrier installé dans le Chantier d'une structure d'État.
    Chantier,
    /// D1169 : le carburant brûlé par le trajet d'une flotte de Réparateurs de l'État.
    Trajet,
    /// D1305 : un convoi routier entre une gare et une Métropole (à l'aller comme au retour).
    Convoi,
    /// D1320 : des unités de l'Essaim faites par le Bassin génétique d'une couvée (larves et biomasse).
    Ponte,
    /// D1320 : une horde part de sa couvée avec ses unités.
    DepartHorde,
    /// D1320 : les survivantes d'une horde rentrent à leur couvée.
    RetourHorde,
    /// D1320 : les unités d'une horde mortes au combat.
    MortHorde,
    /// D1322 : une reine faite par le grand nid.
    PonteReine,
    /// D1322 : une reine envoyée par le grand nid à une couvée de son Essaim.
    EnvoiReine,
    /// D1322 : un essaimage arrivé refonde une couvée (unités, biomasse, reine).
    Essaimage,
    /// D1322 : la horde qui a pris un bastion y reste en garnison.
    Garnison,
    /// D1322 : des unités et des reines emportées vers une autre planète (invasion).
    Invasion,
}

impl Cause {
    pub fn texte(self) -> &'static str {
        match self {
            Cause::DotationInitiale => "dotation_initiale",
            Cause::Extraction => "extraction",
            Cause::AchatJoueur => "achat_joueur",
            Cause::Fabrication => "fabrication_sortie",
            Cause::FabricationEntree => "fabrication_entree",
            Cause::CommandeJour => "commande_jour",
            Cause::Export => "export",
            Cause::LivraisonColon => "livraison_colon",
            Cause::Chargement => "chargement",
            Cause::Dechargement => "dechargement",
            Cause::Passage => "passage",
            Cause::LivraisonBastion => "livraison_bastion",
            Cause::Pillage => "pillage",
            Cause::Reparation => "reparation",
            Cause::Chantier => "chantier",
            Cause::Trajet => "trajet",
            Cause::Convoi => "convoi",
            Cause::Ponte => "ponte",
            Cause::DepartHorde => "depart_horde",
            Cause::RetourHorde => "retour_horde",
            Cause::MortHorde => "mort_horde",
            Cause::PonteReine => "ponte_reine",
            Cause::EnvoiReine => "envoi_reine",
            Cause::Essaimage => "essaimage",
            Cause::Garnison => "garnison",
            Cause::Invasion => "invasion",
        }
    }
}

/// Le sol d'une mine : ce que ses robots en tirent n'a pas de stock avant eux.
pub fn sol(mine: &str) -> String {
    format!("sol:{mine}")
}

/// Le stock d'une mine.
pub fn mine(mine: &str) -> String {
    format!("mine:{mine}")
}

/// La base d'un colon (hors de l'État).
pub fn base(id: &str) -> String {
    format!("base:{id}")
}

/// La création, hors de tout lieu : seulement pour une dotation initiale.
pub const CREATION: &str = "creation";

/// D1155 : le stock de la Capitale.
pub const CAPITALE: &str = "capitale";

/// D1155 : les usines de la Capitale (D864) : une source, tant qu'elles fabriquent sans entrées (jusqu'au lot T3).
pub const USINES: &str = "usines:capitale";

/// D1156 : un bâtiment de la Capitale (Raffinerie, Fonderie, Façonneuse, Assembleuse) : ce qu'il prend y disparaît, ce
/// qu'il rend en sort (il ne garde rien).
pub fn atelier(batiment: &str) -> String {
    format!("atelier:{batiment}")
}

/// D1156 : la commande du jour livrée par un colon (une source : la matière vient d'une base de joueur).
pub fn colon(base: &str) -> String {
    format!("colon:{base}")
}

/// D1169 : ce que brûle une flotte de l'État (un puits : son carburant).
pub const CONSOMMATION: &str = "consommation";

/// D1155 : ce que prend un pilleur (un puits : la matière quitte la planète).
pub const PILLAGE: &str = "pillage";

/// D1155 : la gare du Superviseur `rang` (un entrepôt de transit).
pub fn gare(rang: usize) -> String {
    format!("gare:{rang}")
}

/// D1155 : un train d'État.
pub fn train(id: u32) -> String {
    format!("train:{id}")
}

/// D1155 : un bastion (un puits jusqu'au lot T4, où son dépôt deviendra un stock de l'État).
pub fn bastion(rang: usize) -> String {
    format!("bastion:{rang}")
}

/// D1320 : les unités de l'Essaim, toutes classes confondues (l'objet de leurs lignes).
pub const UNITES_ESSAIM: &str = "unites_essaim";

/// D1320 : le stock d'une couvée de l'Essaim (ses unités prêtes ; ses survivantes comptent dès le combat).
pub fn couvee(ruche: usize) -> String {
    format!("couvee:{ruche}")
}

/// D1320 : le Bassin génétique d'une couvée (une source : ce qu'il fait vient de ses larves et de sa biomasse).
pub fn ponte(ruche: usize) -> String {
    format!("ponte:{ruche}")
}

/// D1320 : une horde en marche (ni source ni stock : ce qui y entre en ressort, rentré ou mort).
pub fn horde(id: i64) -> String {
    format!("horde:{id}")
}

/// D1322 : les reines de l'Essaim (l'objet de leurs lignes).
pub const REINES_ESSAIM: &str = "reines_essaim";

/// D1322 : la garnison d'un bastion infecté (la horde restée là ; ni source ni stock tenu).
pub fn garnison(bastion: usize) -> String {
    format!("garnison:{bastion}")
}

/// D1322 : une invasion entre deux planètes (de la planète perdue vers `planete`, ou depuis elle).
pub fn invasion(planete: &str) -> String {
    format!("invasion:{planete}")
}

/// D1320 : les unités de l'Essaim mortes (un puits).
pub const MORTS_ESSAIM: &str = "morts:essaim";

/// Un lieu qui tient un stock de l'État (les autres sont des sources ou des puits) : une mine, la Capitale, la gare d'un
/// Superviseur, un train d'État (D1155).
pub fn est_un_stock(lieu: &str) -> bool {
    lieu == CAPITALE
        || lieu.starts_with("couvee:")
        || lieu.starts_with("mine:")
        || lieu.starts_with("gare:")
        || lieu.starts_with("train:")
}

/// Une ligne du registre.
#[derive(Debug, Clone, PartialEq)]
pub struct Mouvement {
    pub objet: String,
    /// Toujours positive : ce qui va de `de` à `vers`.
    pub quantite: f64,
    pub de: String,
    pub vers: String,
    pub cause: Cause,
    /// Ce qui l'a fait : une base, un train, une commande… (facultatif).
    pub reference: Option<String>,
}

impl Mouvement {
    pub fn new(objet: &str, quantite: f64, de: String, vers: String, cause: Cause) -> Mouvement {
        Mouvement {
            objet: objet.to_string(),
            quantite,
            de,
            vers,
            cause,
            reference: None,
        }
    }

    pub fn par(mut self, reference: impl Into<String>) -> Mouvement {
        self.reference = Some(reference.into());
        self
    }
}

/// Ce que les mouvements laissent dans chaque stock de l'État : `(lieu, objet)` → quantité.
pub fn bilan<'a>(
    mouvements: impl IntoIterator<Item = &'a Mouvement>,
) -> BTreeMap<(String, String), f64> {
    let mut stocks = BTreeMap::new();
    for m in mouvements {
        if est_un_stock(&m.vers) {
            *stocks
                .entry((m.vers.clone(), m.objet.clone()))
                .or_insert(0.0) += m.quantite;
        }
        if est_un_stock(&m.de) {
            *stocks.entry((m.de.clone(), m.objet.clone())).or_insert(0.0) -= m.quantite;
        }
    }
    stocks
}

/// Les mouvements d'un achat à une mine, à l'instant où il a lieu : ce que les robots ont extrait depuis le dernier
/// mouvement (borné par la place qui manquait), puis ce que le colon emporte. `manque` est ce qui manquait au stock au
/// dernier mouvement, `extrait_kg_h` le débit des robots, `secondes` le temps écoulé. La première fois (aucun
/// mouvement encore), la mine est inscrite pleine.
#[allow(clippy::too_many_arguments)]
pub fn achat_mine(
    mine_id: &str,
    objet: &str,
    premier: Option<f64>,
    manque: f64,
    extrait_kg_h: f64,
    secondes: i64,
    kg: f64,
    acheteur: &str,
) -> Vec<Mouvement> {
    let mut lignes = Vec::new();
    if let Some(max) = premier {
        lignes.push(Mouvement::new(
            objet,
            max,
            CREATION.into(),
            mine(mine_id),
            Cause::DotationInitiale,
        ));
    }
    let extrait = (extrait_kg_h * secondes.max(0) as f64 / 3600.0).min(manque.max(0.0));
    if extrait > 0.0 {
        lignes.push(Mouvement::new(
            objet,
            extrait,
            sol(mine_id),
            mine(mine_id),
            Cause::Extraction,
        ));
    }
    if kg > 0.0 {
        lignes.push(
            Mouvement::new(objet, kg, mine(mine_id), base(acheteur), Cause::AchatJoueur)
                .par(base(acheteur)),
        );
    }
    lignes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructures::{cle, disponible, ManqueMine, ManquesMines};

    /// D1154 : le registre d'une mine refait exactement son stock : plein au départ, + ce qu'extraient les robots,
    /// − ce qu'achètent les colons. Rien n'apparaît sans ligne.
    #[test]
    fn le_registre_d_une_mine_refait_son_stock() {
        let d = crate::donnees::donnees();
        let mine_id = &d.capitale.mines[0].id;
        let objet = "roche_brute";
        let r = &d.capitale.mine_stock;
        let debit = r.refait_kg_h;
        let mut manques = ManquesMines::new();
        let mut registre = Vec::new();
        let mut premier = Some(r.max_kg);
        // Trois achats à des heures différentes, comme le serveur les inscrirait.
        for (instant, kg) in [(0, 15_000.0), (1_800, 4_000.0), (36_000, 4_500.0)] {
            let reste = disponible(d, &manques, mine_id, objet, instant);
            assert!(kg <= reste, "le jeu refuserait l'achat (MineVide)");
            let (manque, le) = manques
                .get(&cle(mine_id, objet))
                .map_or((0.0, instant), |m| (m.kg, m.le));
            registre.extend(achat_mine(
                mine_id,
                objet,
                premier.take(),
                manque,
                debit,
                instant - le,
                kg,
                "b1",
            ));
            manques.insert(
                cle(mine_id, objet),
                ManqueMine {
                    kg: r.max_kg - reste + kg,
                    le: instant,
                },
            );
            let tenu = disponible(d, &manques, mine_id, objet, instant);
            let compte = bilan(&registre)[&(mine(mine_id), objet.to_string())];
            assert!(
                (tenu - compte).abs() < 1e-6,
                "{instant} : {tenu} ≠ {compte}"
            );
        }
        // Rien n'est venu d'ailleurs que du sol et de la dotation.
        assert!(registre.iter().all(|m| m.vers != mine(mine_id)
            || matches!(m.cause, Cause::Extraction | Cause::DotationInitiale)));
    }

    /// D1154 : la saturation des postes, comme les ouvriers de StarCraft 2 : 2 robots par poste, c'est l'optimum, le
    /// 3ᵉ rapporte moitié moins, le 4ᵉ rien.
    #[test]
    fn les_robots_d_une_mine_saturent_leurs_postes() {
        let d = crate::donnees::donnees();
        let r = d.capitale.mine_stock.robots.as_ref().unwrap();
        let k = r.robot_kg_h;
        assert_eq!(r.production_kg_h(0), 0.0);
        assert_eq!(r.production_kg_h(1), k);
        let optimum = r.postes * r.optimal_par_poste;
        assert_eq!(r.production_kg_h(optimum), k * f64::from(optimum));
        assert_eq!(
            r.production_kg_h(optimum + 1),
            k * (f64::from(optimum) + r.rendement_surplus)
        );
        let plein = r.postes * r.max_par_poste;
        assert_eq!(r.production_kg_h(plein + 5), r.production_kg_h(plein));
        // Le stock des colons revient au débit des robots (400 kg/h aujourd'hui, comme avant D1154).
        assert_eq!(
            d.capitale.mine_stock.refait_kg_h,
            r.production_kg_h(r.robots)
        );
    }
}
