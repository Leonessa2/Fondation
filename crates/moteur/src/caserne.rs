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
