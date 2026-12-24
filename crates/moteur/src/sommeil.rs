//! D1146 (Preda, 17/12 : « quand je change de ligue, il faut que mes anciens bâtiments de ligue soient désactivés et
//! invisibles dans ma colonie, que tous les objets à l'intérieur soient rangés dans l'Entrepôt, et qu'un avertissement me
//! prévienne avec une vérification à accepter ») : un bâtiment de ligue (son kit est réservé à une ligue) s'endort quand
//! le colon quitte cette ligue. Il sort des bâtiments installés (il ne se voit plus, ne tourne plus et rend sa place), garde
//! son niveau et ses lignes, et tout ce qu'il contenait (chargé, fabriqué, modules posés) va à l'Entrepôt. Il se réveille
//! quand le colon revient dans sa ligue. Preda l'a confirmé le 17/12 (Q-K231, D1172) : la place est rendue, et le
//! réveil se fait même au-delà des places.

use crate::donnees::{Article, Donnees};
use crate::etat::{objet_dans, EtatBase, EtatRecette};
use crate::types::{IdBatiment, Ligue};

/// L'article réservé du kit d'un bâtiment de ligue ; aucun pour un bâtiment ouvert à tous. D1838 : un kit peut être ouvert à
/// plusieurs ligues.
fn article_reserve(d: &Donnees, id: IdBatiment) -> Option<&Article> {
    let objet = d.batiments.fiche(id).objet.as_ref()?;
    d.metropole
        .articles
        .iter()
        .find(|a| &a.objet == objet && a.ligue.is_some())
}

/// Ce qu'un passage à `ligue` ferait : les bâtiments installés qui s'endorment, ceux en sommeil qui se réveillent.
pub fn effet(
    d: &Donnees,
    etat: &EtatBase,
    ligue: Option<Ligue>,
) -> (Vec<IdBatiment>, Vec<IdBatiment>) {
    let endormis = etat
        .installes
        .iter()
        .copied()
        .filter(|&b| article_reserve(d, b).is_some_and(|a| !a.ouvert_a(ligue)))
        .collect();
    let reveilles = etat
        .en_sommeil
        .iter()
        .copied()
        .filter(|&b| article_reserve(d, b).is_some_and(|a| a.ouvert_a(ligue)))
        .collect();
    (endormis, reveilles)
}

/// Endort et réveille les bâtiments de ligue d'après la ligue du colon (après un changement de ligue).
pub fn appliquer(d: &Donnees, etat: &mut EtatBase) {
    let (endormis, reveilles) = effet(d, etat, etat.ligue);
    for b in endormis {
        vider(etat, b);
        etat.installes.retain(|x| *x != b);
        if !etat.en_sommeil.contains(&b) {
            etat.en_sommeil.push(b);
        }
    }
    for b in reveilles {
        etat.en_sommeil.retain(|x| *x != b);
        if !etat.installes.contains(&b) {
            etat.installes.push(b);
        }
    }
}

/// Tout ce qu'il y a dans le bâtiment part à l'Entrepôt ; sa commande s'arrête.
fn vider(etat: &mut EtatBase, b: IdBatiment) {
    let prefixe = format!("{}:", b.cle());
    let cles: Vec<(String, f64)> = etat
        .entrepot
        .iter()
        .filter(|(c, _)| c.starts_with(&prefixe))
        .map(|(c, q)| (c.clone(), *q))
        .collect();
    for (cle, q) in cles {
        etat.entrepot.remove(&cle);
        if let Some(objet) = objet_dans(b, &cle) {
            etat.ajouter(objet, q);
        }
    }
    for objet in etat.modules.remove(&b).unwrap_or_default() {
        etat.ajouter(&objet, 1.0);
    }
    match b {
        IdBatiment::Faconneuse => etat.faconneuse = EtatRecette::default(),
        IdBatiment::Fonderie => etat.fonderie = EtatRecette::default(),
        IdBatiment::Chantier => etat.chantier = EtatRecette::default(),
        IdBatiment::Assembleuse => etat.assembleuse = EtatRecette::default(),
        IdBatiment::Constructeur => etat.constructeur = EtatRecette::default(),
        IdBatiment::Fusionneur => etat.plan_fusion = None,
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::etat::{cle_dans, TUTO_LIBRE};

    #[test]
    fn quitter_sa_ligue_endort_ses_batiments() {
        let d = crate::donnees::donnees();
        let ligue_du = |b| article_reserve(d, b).and_then(|a| a.ligue);
        assert_eq!(ligue_du(IdBatiment::Faconneuse), Some(Ligue::Worker));
        assert_eq!(ligue_du(IdBatiment::Bourse), Some(Ligue::Trader));
        assert_eq!(ligue_du(IdBatiment::Fonderie), None);
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat.batiments
            .get_mut(&IdBatiment::Commandement)
            .unwrap()
            .niveau = 50;
        crate::essai::changer_ligue(d, &mut etat, Some(Ligue::Worker), 0);
        for b in [IdBatiment::Faconneuse, IdBatiment::Fonderie] {
            if !etat.installes.contains(&b) {
                etat.installes.push(b);
            }
        }
        etat.ajouter(&cle_dans(IdBatiment::Faconneuse, "lingot_fer"), 30.0);
        etat.ajouter(&crate::etat::cle_commande(IdBatiment::Faconneuse), 12.0);
        etat.faconneuse.recette = Some("ligne:0".into());
        let avant = etat.stock("lingot_fer");
        let (dort, reveil) = effet(d, &etat, Some(Ligue::Trader));
        assert!(dort.contains(&IdBatiment::Faconneuse) && reveil.contains(&IdBatiment::Bourse));
        jouer(
            &mut etat,
            &Action::RejoindreLigue {
                ligue: Ligue::Trader,
            },
            30 * 86_400,
        )
        .unwrap();
        assert!(!etat.installes.contains(&IdBatiment::Faconneuse));
        assert!(etat.installes.contains(&IdBatiment::Fonderie));
        assert!(etat.en_sommeil.contains(&IdBatiment::Faconneuse));
        assert_eq!(etat.stock("lingot_fer"), avant + 30.0);
        assert_eq!(
            etat.stock(&cle_dans(IdBatiment::Faconneuse, "lingot_fer")),
            0.0
        );
        assert_eq!(
            etat.stock(&crate::etat::cle_commande(IdBatiment::Faconneuse)),
            0.0
        );
        assert_eq!(etat.faconneuse.recette, None);
        // Retour chez les Workers : la Façonneuse se réveille.
        jouer(
            &mut etat,
            &Action::RejoindreLigue {
                ligue: Ligue::Worker,
            },
            60 * 86_400,
        )
        .unwrap();
        assert!(etat.installes.contains(&IdBatiment::Faconneuse));
        assert!(!etat.en_sommeil.contains(&IdBatiment::Faconneuse));
    }

    /// D1838 : le Radar sert au Logistic et au Support : il reste debout de l'une à l'autre, et s'endort ailleurs.
    #[test]
    fn le_radar_sert_a_deux_ligues() {
        let d = crate::donnees::donnees();
        let mut etat = EtatBase::neuve(0);
        etat.installes.push(IdBatiment::Radar);
        for (ligue, dort) in [
            (Some(Ligue::Logistic), false),
            (Some(Ligue::Support), false),
            (Some(Ligue::Raider), true),
            (None, true),
        ] {
            let (endormis, _) = effet(d, &etat, ligue);
            assert_eq!(endormis.contains(&IdBatiment::Radar), dort, "{ligue:?}");
        }
        let kit = d.article("kit_radar").unwrap();
        assert!(kit.ouvert_a(Some(Ligue::Support)) && kit.ouvert_a(Some(Ligue::Logistic)));
        assert!(!kit.ouvert_a(Some(Ligue::Worker)) && !kit.ouvert_a(None));
    }
}
