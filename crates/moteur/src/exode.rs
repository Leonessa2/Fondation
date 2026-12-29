//! D2050 : quitter une planète perdue. La chute d'une planète est la seule mauvaise fin (D847), pas la fin du joueur : l'Empire
//! évacue sa colonie vers une planète encore debout. Il garde ce qui est à lui (bâtiments, Entrepôt, TX, véhicules, recherches,
//! ligue, badges) ; tout ce qui tenait à l'ancienne planète reste derrière.

use crate::donnees::donnees_de;
use crate::etat::EtatBase;
use crate::journal::{noter, Evenement};

/// La colonie part s'installer à cet emplacement de `planete`, réparée.
pub fn partir(etat: &mut EtatBase, planete: &str, emplacement: u32, instant: i64) {
    let depuis = etat.planete.clone();
    let d = donnees_de(planete);
    // Ce qu'une base qui arrive aujourd'hui sait de sa planète.
    let neuve = EtatBase::arrivee_sur(planete, instant);
    macro_rules! remis_a_neuf {
        ($($champ:ident),* $(,)?) => { $(etat.$champ = neuve.$champ.clone();)* };
    }
    remis_a_neuf!(
        planete,
        // L'Essaim.
        horde,
        ruches_detruites,
        vague,
        toxine,
        survivantes_hordes,
        couvees_depuis,
        couvees,
        coups_couvees,
        hordes,
        rencontres,
        hordes_croisees,
        traques,
        nids_eclos,
        // L'État et ses ouvrages.
        victoire,
        structures_hs,
        structures_prises,
        ruptures,
        chantiers,
        dons_chantiers,
        bastions,
        livraisons_bastions,
        besoins_capitale,
        infras_pct,
        dons_infra,
        vivres,
        dons_rations,
        contremesures_etat,
        dons_contremesures,
        plaques_civisme,
        chantiers_pct,
        engagements_chantier,
        rappels_chantier,
        parts_reseaux,
        manques_mines,
        achats_mines,
        commandes_livrees,
        commandes_annoncees,
        livraisons,
        ventes_exotiques,
        // La carte.
        points_interet,
        tresors_vus,
        tresors_pris,
        camps_connus,
        camps_denonces,
        camps_amendes,
        camps_mobilises,
        activite,
        feux_eteints,
        plateformes,
        mission,
        carnet_fret,
        tournee,
        escortes,
        colis_deposes,
        // Le reste.
        au_comptoir,
        perdue,
        lois,
        tresor_vu,
        a_attaque,
    );
    etat.metropole = d.ville_proche().id.clone();
    etat.emplacement = emplacement;
    etat.detruite_le = None;
    etat.place_cedee = false;
    etat.degats_pct = 0.0;
    etat.vu_le = instant;
    // Nouveau voisinage : l'abri des débuts et la montée des hordes repartent.
    if etat.premiere_horde {
        etat.premiere_horde_le = Some(instant);
    }
    etat.poser_gisements();
    // Ses TX d'ici, s'il en avait changé, rejoignent son compte.
    etat.tx += etat.devises.remove(planete).unwrap_or(0);
    let ici = etat.position(d);
    for f in &mut etat.flottes {
        f.rapatrier(ici);
    }
    noter(etat, instant, Evenement::Exode { depuis });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::etat::TUTO_LIBRE;
    use crate::flottes::{Flotte, Vaisseau};
    use crate::types::IdBatiment;

    #[test]
    fn on_quitte_une_planete_perdue_avec_ses_biens() {
        let mut etat = EtatBase::arrivee_sur("teide", 0);
        etat.tutoriel = TUTO_LIBRE;
        etat.emplacement = 12;
        etat.tx = 5_000;
        etat.devises.insert("aliare".into(), 300);
        etat.degats_pct = 60.0;
        etat.a_attaque = true;
        etat.premiere_horde = true;
        etat.perdue = Some(crate::essaims::PlanetePerdue {
            planete: "teide".into(),
            perdue_le: 10,
            essaim: "teide".into(),
        });
        etat.ajouter("plaque", 40.0);
        etat.batiments.get_mut(&IdBatiment::Foreuse).unwrap().niveau = 9;
        let mut flotte = Flotte::vide([10.0, 10.0]);
        flotte
            .vaisseaux
            .push(Vaisseau::d_usine(etat.donnees(), "buggy"));
        flotte.soute.insert("fer".into(), 25.0);
        flotte.deployee = true;
        etat.flottes.push(flotte);

        partir(&mut etat, "aliare", 7, 90_000);
        let d = donnees_de("aliare");
        assert_eq!((etat.planete.as_str(), etat.emplacement), ("aliare", 7));
        assert_eq!(etat.perdue, None);
        assert_eq!((etat.tx, etat.degats_pct), (5_300, 0.0));
        assert_eq!(etat.stock("plaque"), 40.0);
        assert_eq!(etat.niveau(IdBatiment::Foreuse), 9);
        assert!(d.metropole.villes.iter().any(|v| v.id == etat.metropole));
        assert_eq!(etat.foreuse.gisements, d.gisements_de(7));
        let f = &etat.flottes[0];
        assert!(f.est_a(d, etat.position(d)) && !f.deployee);
        assert_eq!(f.soute.get("fer"), Some(&25.0));
        assert!(crate::raids::abri_des_debuts(d, &etat, 90_001).is_some());
        // Elle vit : le temps passe sans rien demander à l'ancienne planète.
        crate::temps::avancer_avec(d, &mut etat, 90_000 + 7_200);
    }
}
