//! La casse, Kasstou (l'ancien Centre de recyclage : BIBLE §8.4 et §9.2, D646). D1798 (Preda, 27/12 : « aucune entreprise ne
//! doit racheter, à part une société de casse dédiée qui reprend à 1/4 du prix ») : elle seule reprend ce qui n'est ni
//! minerai ni coulée, au quart du prix neuf, payé tout de suite, collecte gratuite ; et revend ce que les colons lui ont
//! cédé, d'occasion, à toute la planète, livré par cargo. Le stock d'occasion est gardé par le serveur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{self, Refus};
use crate::donnees::{Article, Donnees};
use crate::etat::{Commande, EtatBase, TUTO_LIBRE};

/// L'identifiant de la casse (les cargos de ses ventes) : celui de l'ancien Centre de recyclage.
pub const COMPAGNIE: &str = "recyclage";

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierRecyclage {
    pub rachat_pct: u32,
    pub revente_pct: u32,
    /// D1798 : ce qu'elle ne reprend pas : des gens, des vivres.
    pub refuse: Vec<String>,
    /// L'enlèvement légal des déchets (D664) : ce prix par kg, plus la course pour ceux de l'Entrepôt.
    pub enlevement_kg_tx: f64,
    /// Ce qu'il enlève (D750 : les déchets, pas la ferraille).
    pub enleve: Vec<String>,
}

/// Le prix neuf d'un objet : le plus haut des enseignes qui le vendent ; ce que personne ne vend, ce qu'il vaut à la sortie
/// d'un atelier.
pub fn prix_neuf(d: &Donnees, objet: &str) -> Option<f64> {
    let siens = || d.metropole.articles.iter().filter(|a| a.objet == objet);
    siens()
        .filter_map(|a| a.achat)
        .reduce(f64::max)
        .or_else(|| siens().filter_map(|a| a.valeur).reduce(f64::max))
}

/// D1798 : au chargement, un article de la casse pour tout ce qu'elle reprend, au quart de son prix neuf. Pas ce que Sellr
/// achète, ni ce qui se vend au kilo : la ferraille et les débris ont leur prix dans `metropole.toml`.
pub(crate) fn deployer(d: &mut Donnees) {
    let part = f64::from(d.recyclage.rachat_pct) / 100.0;
    let mut offres = Vec::new();
    for o in d.objets.objets.iter().filter(|o| !o.vrac) {
        if d.recyclage.refuse.contains(&o.id) || d.rachat(&o.id, "sellr").is_some() {
            continue;
        }
        if let Some(neuf) = prix_neuf(d, &o.id) {
            offres.push((o.id.clone(), (neuf * part * 100.0).round() / 100.0));
        }
    }
    for (objet, prix) in offres {
        let sien = |a: &&mut Article| a.objet == objet && a.compagnie == COMPAGNIE;
        if let Some(a) = d.metropole.articles.iter_mut().find(sien) {
            a.vente = Some(prix);
        } else {
            d.metropole.articles.push(Article {
                objet,
                compagnie: COMPAGNIE.to_string(),
                ligue: None,
                aussi: Vec::new(),
                achat: None,
                vente: Some(prix),
                valeur: None,
            });
        }
    }
}

/// Vrai si la casse prend cet objet.
pub fn reprend(d: &Donnees, objet: &str) -> bool {
    d.rachat(objet, COMPAGNIE).is_some()
}

/// Céder au Centre : l'objet quitte l'Entrepôt, le colon touche sa part du prix neuf moins la taxe
/// de l'Imperium. Renvoie ce qu'il touche.
pub fn ceder(d: &Donnees, etat: &mut EtatBase, objet: &str, quantite: f64) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if !reprend(d, objet) {
        return Err(Refus::PasRachete);
    }
    if !actions::quantite_valide(quantite) || quantite.fract() != 0.0 {
        return Err(Refus::QuantiteInvalide);
    }
    actions::prendre(etat, objet, quantite)?;
    let prix = d.rachat(objet, COMPAGNIE).ok_or(Refus::PasRachete)?;
    let montant = (prix * quantite + 1e-9).floor() as i64;
    let net = montant - montant * d.metropole.regles.taxe_pct / 100;
    etat.tx += net;
    Ok(net)
}

/// Le prix d'occasion de cette quantité.
pub fn prix_occasion(d: &Donnees, objet: &str, quantite: f64) -> Option<i64> {
    let prix = prix_neuf(d, objet)?;
    Some(
        (prix * quantite * f64::from(d.recyclage.revente_pct) / 100.0)
            .ceil()
            .max(1.0) as i64,
    )
}

/// Acheter d'occasion : payé à la commande, livré par cargo depuis la Métropole favorite.
pub fn acheter(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    quantite: f64,
    instant: i64,
) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    // Au kilo (ferraille, débris), elle fond tout : rien d'occasion.
    if !reprend(d, objet) || d.objet(objet).is_none_or(|f| f.vrac) {
        return Err(Refus::PasEnVente);
    }
    if !actions::quantite_valide(quantite) || quantite.fract() != 0.0 {
        return Err(Refus::QuantiteInvalide);
    }
    let prix = prix_occasion(d, objet, quantite).ok_or(Refus::PasEnVente)?;
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    let poids = d.objet(objet).map_or(0.0, |f| f.poids_kg);
    // D1307 : un liquide à la Cuve, le reste à l'Entrepôt.
    actions::place_commande(d, etat, &[(objet, quantite * poids)])?;
    etat.tx -= prix;
    let ville = d.ville(&etat.metropole).unwrap_or_else(|| d.ville_proche());
    etat.commandes.push(Commande {
        compagnie: COMPAGNIE.to_string(),
        objet: objet.to_string(),
        quantite,
        brut_tx: prix,
        course_tx: 0,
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
    Ok(prix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn la_casse_reprend_puis_revend_d_occasion() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tx = 0;
        etat.ajouter("robx_1", 2.0);
        assert!(!reprend(d, "minerai_brut"));
        assert_eq!(
            ceder(d, &mut etat, "minerai_brut", 1.0),
            Err(Refus::PasRachete)
        );
        let neuf = prix_neuf(d, "robx_1").unwrap();
        let net = ceder(d, &mut etat, "robx_1", 2.0).unwrap();
        let montant = (neuf * 2.0 * f64::from(d.recyclage.rachat_pct) / 100.0).floor() as i64;
        assert_eq!(net, montant - montant * d.metropole.regles.taxe_pct / 100);
        assert_eq!(etat.tx, net);
        assert_eq!(etat.stock("robx_1"), 0.0);
        etat.tx = 10_000;
        etat.commandes.clear();
        let prix = acheter(d, &mut etat, "robx_1", 1.0, 10).unwrap();
        assert!(prix < neuf as i64);
        assert_eq!(etat.commandes.last().unwrap().compagnie, COMPAGNIE);
    }

    /// D1798 : seule la casse reprend, au quart du prix neuf ; Sellr et les deux autres ne prennent que le minerai et les coulées.
    #[test]
    fn seule_la_casse_reprend_au_quart() {
        for planete in crate::donnees::PLANETES_OUVERTES {
            let d = crate::donnees::donnees_de(planete);
            for a in d.metropole.articles.iter().filter(|a| a.vente.is_some()) {
                match a.compagnie.as_str() {
                    "sellr" | "orebay" | "cashcaillou" => {
                        let categorie = &d.objet(&a.objet).unwrap().categorie;
                        assert!(
                            matches!(categorie.as_str(), "ressource" | "roche" | "piece"),
                            "{} : {categorie}",
                            a.objet
                        );
                    }
                    COMPAGNIE => {
                        if let Some(neuf) = prix_neuf(d, &a.objet) {
                            let quart = neuf / 4.0;
                            assert!((a.vente.unwrap() - quart).abs() < 0.02, "{}", a.objet);
                        }
                    }
                    autre => panic!("{autre} reprend {}", a.objet),
                }
            }
            for o in [
                "plaque",
                "pompe_1",
                "buggy",
                "kit_fonderie",
                "arme_normale_1",
                "vis",
            ] {
                assert!(reprend(d, o), "{planete} : {o}");
            }
            for o in ["predaciens", "ration", "lingot_fer", "minerai_brut"] {
                assert!(!reprend(d, o), "{planete} : {o}");
            }
        }
    }
}
