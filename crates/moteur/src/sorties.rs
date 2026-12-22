//! D1627 : les grands moments du Worker. La base retient la première sortie de chaque objet du Constructeur, et la
//! première fusion d'un kit à chaque palier : l'écran les fête une fois, et le Constructeur tient sa collection.

use crate::donnees::Donnees;
use crate::etat::{cle_dans, EtatBase};
use crate::stockage;
use crate::types::IdBatiment;

/// Un objet fait pour la première fois : retenu avec son instant, et inscrit au journal.
pub fn noter(etat: &mut EtatBase, objet: &str, quand: i64) {
    if etat.sorties_faites.contains_key(objet) {
        return;
    }
    etat.sorties_faites.insert(objet.to_string(), quand);
    let note = crate::journal::Evenement::PremiereSortie {
        objet: objet.to_string(),
    };
    crate::journal::noter(etat, quand, note);
}

/// Ce qui vient de sortir du Constructeur, avant que le Bras chargeur ne le range.
pub fn suivre(d: &Donnees, etat: &mut EtatBase) {
    let ici = IdBatiment::Constructeur;
    let nouveau = |etat: &EtatBase, objet: &str| {
        !etat.sorties_faites.contains_key(objet) && etat.stock(&cle_dans(ici, objet)) >= 1.0 - 1e-6
    };
    let recettes = &d.production.constructeur.recettes;
    if !recettes.iter().any(|r| nouveau(etat, &r.sortie)) {
        return;
    }
    // Un objet acheté et chargé pour en monter un autre est à l'Entrée : seule la Sortie compte.
    let Some(sortie) = stockage::stockage(d, etat, ici).and_then(|s| s.sortie) else {
        return;
    };
    let quand = etat.calcule_le;
    for objet in sortie.contenu.keys() {
        if nouveau(etat, objet) {
            noter(etat, objet, quand);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::ateliers::tests::{lancer_ici, poser_bras, worker};
    use crate::temps;

    fn atelier() -> EtatBase {
        let mut etat = worker(&[
            ("plaque", 20.0),
            ("moteur_elec", 20.0),
            ("circuit", 20.0),
            ("barre", 40.0),
            ("fixation", 20.0),
        ]);
        etat.batiments
            .get_mut(&IdBatiment::Constructeur)
            .unwrap()
            .niveau = 10;
        etat
    }

    /// La première sortie se retient une fois, avec ou sans Bras chargeur ; la deuxième ne dit rien.
    #[test]
    fn la_premiere_sortie_se_retient_une_fois() {
        for bras in [false, true] {
            let mut etat = atelier();
            if bras {
                poser_bras(&mut etat, IdBatiment::Constructeur);
            }
            lancer_ici(&mut etat, IdBatiment::Constructeur, "robx_1", 2, false).unwrap();
            assert!(etat.sorties_faites.is_empty());
            let t = etat.calcule_le;
            temps::avancer(&mut etat, t + 30 * 86_400);
            assert!(etat.sorties_faites.contains_key("robx_1"), "bras : {bras}");
            assert_eq!(etat.sorties_faites.len(), 1);
            let notes = etat.journal.iter().filter(|m| {
                matches!(&m.quoi, crate::journal::Evenement::PremiereSortie { objet } if objet == "robx_1")
            });
            assert!(notes.count() <= 1);
        }
    }

    /// Une fusion se fête à chaque palier de dix niveaux, pas entre deux.
    #[test]
    fn une_fusion_se_fete_par_paliers() {
        let mut etat = atelier();
        etat.installes.push(IdBatiment::Fusionneur);
        etat.batiments
            .get_mut(&IdBatiment::Fusionneur)
            .unwrap()
            .niveau = 20;
        etat.ajouter("cellule_energie", 200.0);
        etat.ajouter("kit_soute_n1", 1000.0);
        let t = etat.calcule_le;
        for niveau in [4, 30, 30, 10] {
            let action = Action::FusionnerKits {
                kit: "kit_soute".into(),
                niveau,
            };
            jouer(&mut etat, &action, t).unwrap();
        }
        let faites: Vec<&str> = etat.sorties_faites.keys().map(String::as_str).collect();
        assert_eq!(faites, ["kit_soute_n10", "kit_soute_n30"]);
    }
}
