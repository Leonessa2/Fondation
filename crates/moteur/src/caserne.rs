//! D1338 (Preda, 20/12 : « la Caserne génère des humains qui sont indispensables à la création des Châssis-Units-Terran » ;
//! « à toi de voir pour l'équilibrage ») : la Caserne de la colonie, installée et connectée, forme des recrues au fil du
//! temps ; elles l'attendent à la Caserne, jusqu'à un plafond. Recruter un Marine (Preda-Sol ou Preda-Air) chez Defense
//! Steel en prend dix : une escouade. PROVISOIRE (Q-K328) : les chiffres sont dans `[regles]` de `batiments.toml`.

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::types::IdBatiment;

/// L'objet des recrues.
pub const RECRUE: &str = "recrue";

/// La clé de ses recrues dans le stockage de la Caserne.
pub fn cle() -> String {
    format!("{}:{RECRUE}", IdBatiment::Caserne.cle())
}

/// La clé de la recrue en cours de formation (sa part déjà faite, de 0 à 1).
fn cle_formation() -> String {
    format!("{}:#formation", IdBatiment::Caserne.cle())
}

/// Les recrues qui attendent à la Caserne.
pub fn recrues(etat: &EtatBase) -> f64 {
    etat.stock(&cle())
}

/// Les recrues formées par heure, au niveau de la Caserne.
pub fn par_heure(d: &Donnees, etat: &EtatBase) -> f64 {
    let r = &d.batiments.regles;
    r.caserne_recrues_h
        * (1.0 + r.caserne_recrues_par_niveau * etat.niveau(IdBatiment::Caserne) as f64)
}

/// Les recrues qu'elle garde au plus.
pub fn plafond(d: &Donnees, etat: &EtatBase) -> f64 {
    let r = &d.batiments.regles;
    r.caserne_recrues_max
        + r.caserne_recrues_max_par_niveau * etat.niveau(IdBatiment::Caserne) as f64
}

/// Les recrues qu'il faut pour former une unité terrane.
pub fn par_unite(d: &Donnees) -> f64 {
    d.batiments.regles.caserne_recrues_par_unite
}

/// La Caserne forme ses recrues de `depuis` à `jusqua` (secondes), si elle est installée et connectée, jusqu'à son plafond.
pub fn former(d: &Donnees, etat: &mut EtatBase, depuis: i64, jusqua: i64) {
    if jusqua <= depuis || !etat.connecte(IdBatiment::Caserne) {
        return;
    }
    let max = plafond(d, etat);
    let deja = recrues(etat);
    if deja >= max {
        etat.entrepot.remove(&cle_formation());
        return;
    }
    let faites =
        etat.stock(&cle_formation()) + par_heure(d, etat) * (jusqua - depuis) as f64 / 3600.0;
    let entieres = faites.floor().min(max - deja);
    if entieres > 0.0 {
        etat.ajouter(&cle(), entieres);
    }
    let reste = if deja + entieres >= max {
        0.0
    } else {
        faites - faites.floor()
    };
    // Rien en cours : pas de clé (le même état, que le temps passe d'un coup ou par morceaux).
    if reste > 1e-12 {
        etat.entrepot.insert(cle_formation(), reste);
    } else {
        etat.entrepot.remove(&cle_formation());
    }
}

/// Vrai si cet objet est une unité terrane, qui demande des recrues.
pub fn demande_recrues(d: &Donnees, objet: &str) -> bool {
    d.flottes.vaisseau(objet).is_some_and(|f| f.unite)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action, Refus};
    use crate::donnees::donnees;
    use crate::etat::TUTO_FINI;

    /// D1338 : la Caserne installée forme ses recrues jusqu'à son plafond ; sans elle, rien.
    #[test]
    fn la_caserne_forme_des_recrues() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.installes.retain(|b| *b != IdBatiment::Caserne);
        former(d, &mut etat, 0, 86_400);
        assert_eq!(recrues(&etat), 0.0);
        etat.installes.push(IdBatiment::Caserne);
        let h = par_heure(d, &etat);
        former(d, &mut etat, 0, 86_400);
        assert_eq!(recrues(&etat), (24.0 * h).floor().min(plafond(d, &etat)));
        // Une longue absence s'arrête au plafond.
        former(d, &mut etat, 86_400, 86_400 * 30);
        assert_eq!(recrues(&etat), plafond(d, &etat));
    }

    /// D1417 : un Marine sort de la Caserne nu ; à la base, ses bottes, son réacteur et son sac viennent de l'Entrepôt et y
    /// retournent ; ailleurs, seulement de la soute.
    #[test]
    fn un_marine_s_equipe_a_la_base() {
        use crate::flottes::{Flotte, DEPLACEMENT, ESCOUADE};
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_FINI;
        etat.ajouter(ESCOUADE, 1.0);
        let activer = Action::ActiverVaisseau {
            objet: ESCOUADE.into(),
        };
        jouer_avec(d, &mut etat, &activer, 0).unwrap();
        let v = etat.hangar.pop().unwrap();
        assert!(!v.complet(d));
        let mut f = Flotte::vide(etat.position(d));
        f.vaisseaux.push(v);
        etat.flottes = vec![f];
        let monter = |objet: &str| Action::MonterEquipement {
            flotte: 0,
            position: 0,
            objet: objet.into(),
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &monter("reacteur_dorsal"), 0),
            Err(Refus::ObjetAbsent)
        );
        etat.ajouter("reacteur_dorsal", 1.0);
        jouer_avec(d, &mut etat, &monter("reacteur_dorsal"), 0).unwrap();
        assert!(etat.flottes[0].vole(d) && !etat.entrepot.contains_key("reacteur_dorsal"));
        let retirer = Action::RetirerContenu {
            flotte: 0,
            position: 0,
            equipement: DEPLACEMENT.into(),
            objet: "reacteur_dorsal".into(),
        };
        jouer_avec(d, &mut etat, &retirer, 0).unwrap();
        assert_eq!(etat.entrepot["reacteur_dorsal"], 1.0);
        etat.flottes[0].position = [2000.0, 1500.0];
        assert_eq!(
            jouer_avec(d, &mut etat, &monter("reacteur_dorsal"), 0),
            Err(Refus::ObjetAbsent)
        );
    }

    /// D1417 : les Marines d'avant gardent leurs chiffres : bottes et sac pour le Preda-Sol, réacteur pour le Preda-Air.
    #[test]
    fn les_marines_d_avant_sont_equipes() {
        use crate::flottes::{Flotte, Vaisseau, ESCOUADE, SAC, SOUTE};
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.version = 21;
        let ancien = |modele: &str| {
            let mut v = Vaisseau::carcasse(modele);
            v.equipements = ["uni_armement", "uni_structure", "uni_experience"]
                .map(String::from)
                .to_vec();
            v.niveaux.insert(SOUTE.into(), 2);
            v
        };
        etat.hangar = vec![ancien("preda_air")];
        let mut f = Flotte::vide([0.0, 0.0]);
        f.vaisseaux.push(ancien(ESCOUADE));
        etat.flottes = vec![f];
        etat.entrepot.insert("preda_air".into(), 2.0);
        etat.mettre_a_jour();
        let (air, sol) = (&etat.hangar[0], &etat.flottes[0].vaisseaux[0]);
        assert_eq!((air.modele.as_str(), air.vitesse_kmh(d)), (ESCOUADE, 40.0));
        assert_eq!((sol.vitesse_kmh(d), sol.niveau(d, SAC)), (15.0, 2));
        assert!(sol.soute_max_kg(d) > 200.0);
        assert_eq!(etat.entrepot[ESCOUADE], 2.0);
        assert_eq!(etat.entrepot["reacteur_dorsal"], 2.0);
        assert!(!etat.entrepot.contains_key("preda_air"));
    }

    /// D1338 : recruter un Marine prend dix recrues ; sans elles, refusé.
    #[test]
    fn un_marine_demande_des_recrues() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_FINI;
        etat.tx = 100_000;
        let achat = Action::Acheter {
            objet: "predaciens".into(),
            quantite: 1.0,
            ville: None,
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &achat, 0),
            Err(Refus::RecruesManquantes)
        );
        etat.ajouter(&cle(), par_unite(d) + 1.0);
        jouer_avec(d, &mut etat, &achat, 0).unwrap();
        assert_eq!(recrues(&etat), 1.0);
    }
}
