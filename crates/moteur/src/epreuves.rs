//! D1525, D1549 : les épreuves de montage de l'Ordre des Bénédictrices, pour la ligue Worker. Ses colons montent des lignes
//! d'essai de la Façonneuse à la Capitale, avec des machines prêtées ; rien n'est produit, le montage est jugé par le test de la Façonneuse. Trois
//! médailles par épreuve (rapide, sans perte, compacte) : la meilleure valeur de chacune compte, tous montages confondus.
//! Les données sont dans `donnees/epreuves.toml`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::faconneuse::{machines_posees, tester, MesuresLigne, MontageLigne};

/// Une épreuve : la pièce à sortir, les machines prêtées, l'aide et les cibles des trois médailles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheEpreuve {
    /// La pièce de la Façonneuse ; elle nomme aussi l'épreuve.
    pub piece: String,
    /// Les colonnes et les rangées du plateau.
    pub plateau: (i32, i32),
    #[ts(type = "number")]
    pub tx: i64,
    /// Les machines prêtées, au plus.
    #[ts(type = "Record<string, number>")]
    pub machines: BTreeMap<String, u32>,
    /// « Rapide » : les 12 coulées du test en tant de cycles au plus.
    pub cycles: u32,
    /// « Sans perte » : la part du métal perdue au plus.
    pub perte: f64,
    /// « Compacte » : tant de cases au plus.
    pub cases: u32,
}

/// Contenu de `donnees/epreuves.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEpreuves {
    pub ouvertes: usize,
    #[ts(type = "number")]
    pub medaille_tx: i64,
    #[serde(rename = "epreuve")]
    pub epreuves: Vec<FicheEpreuve>,
}

/// Ce qu'un colon a réussi à une épreuve : son dernier montage, et sa meilleure valeur pour chaque médaille.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatEpreuve {
    pub montage: MontageLigne,
    pub cycles: u32,
    pub perte: f64,
    pub cases: u32,
}

impl ReglesEpreuves {
    pub fn fiche(&self, piece: &str) -> Option<&FicheEpreuve> {
        self.epreuves.iter().find(|e| e.piece == piece)
    }
}

impl FicheEpreuve {
    /// Les médailles que valent ces valeurs : rapide, sans perte, compacte.
    pub fn medailles(&self, e: &EtatEpreuve) -> [bool; 3] {
        [
            e.cycles <= self.cycles,
            e.perte <= self.perte + 1e-9,
            e.cases <= self.cases,
        ]
    }
}

/// Une épreuve s'ouvre dans l'ordre : celles déjà réussies, la première qui ne l'est pas et les suivantes.
pub fn ouverte(d: &Donnees, etat: &EtatBase, piece: &str) -> bool {
    if etat.epreuves.contains_key(piece) {
        return true;
    }
    d.epreuves
        .epreuves
        .iter()
        .filter(|e| !etat.epreuves.contains_key(&e.piece))
        .take(d.epreuves.ouvertes)
        .any(|e| e.piece == piece)
}

/// Le nombre de médailles gagnées, toutes épreuves confondues.
pub fn medailles(d: &Donnees, etat: &EtatBase) -> usize {
    d.epreuves
        .epreuves
        .iter()
        .filter_map(|f| etat.epreuves.get(&f.piece).map(|e| f.medailles(e)))
        .map(|m| m.iter().filter(|x| **x).count())
        .sum()
}

/// Juge un montage : la bonne pièce, son moule, un de ses métaux, les machines prêtées, et le test de la Façonneuse.
pub fn juger(
    d: &Donnees,
    fiche: &FicheEpreuve,
    montage: &MontageLigne,
) -> Result<MesuresLigne, Refus> {
    let cat = &d.faconneuse_lignes;
    let p = &montage.plan;
    let piece = cat.piece(&fiche.piece).ok_or(Refus::DemandeInvalide)?;
    if montage.piece != fiche.piece
        || montage.moule != piece.moule
        || !piece.metaux.contains(&montage.metal)
        || (p.largeur, p.hauteur) != fiche.plateau
        || p.grille.len() as i32 > p.largeur * p.hauteur
        || p.grille.iter().any(|c| cat.machine(&c.k).is_none())
    {
        return Err(Refus::DemandeInvalide);
    }
    if machines_posees(p)
        .iter()
        .any(|(k, q)| k != "poubelle" && *q > fiche.machines.get(k).copied().unwrap_or(0))
    {
        return Err(Refus::MateriauxInsuffisants);
    }
    let mesures = tester(cat, montage).ok_or(Refus::DemandeInvalide)?;
    if !mesures.conforme() {
        return Err(Refus::LigneNonConforme);
    }
    Ok(mesures)
}

/// Les montages de référence de chaque pièce (`faconneuse/exemples.json`), du plus simple au plus avancé : pour le joueur
/// automatique et les tests.
pub const REFERENCES: [(&str, &[&str]); 12] = [
    ("barre", &["barres_g1", "barres_g2"]),
    ("demi", &["demi_g1", "demi_g2"]),
    ("disque", &["disques"]),
    (
        "plaque",
        &["plaques_presse", "plaques_marier", "plaques_tranche"],
    ),
    ("engrenage", &["engrenages"]),
    ("poutre", &["poutres"]),
    ("croisillon", &["croisillons"]),
    ("rouleau_b", &["rouleaux_bleus"]),
    ("plaque_r", &["plaques_rouges"]),
    ("cable_b", &["cables_bleus"]),
    ("disque_j", &["disques_jaunes"]),
    ("vis", &["vis_g1", "vis_g2"]),
];

/// Un montage du grand plateau de la Façonneuse, posé sur celui d'une épreuve : remonté tout en haut, il garde sa forme. Pour
/// le joueur automatique et les tests, qui partent des montages de référence.
pub fn caler(fiche: &FicheEpreuve, montage: &MontageLigne) -> MontageLigne {
    let mut m = montage.clone();
    let p = &mut m.plan;
    let haut = p
        .grille
        .iter()
        .map(|c| c.y)
        .chain([p.entree.y, p.sortie.y])
        .min()
        .unwrap_or(0);
    for c in &mut p.grille {
        c.y -= haut;
        if let Some((x, y)) = c.de.as_deref().and_then(|de| de.split_once(',')) {
            c.de = y.parse::<i32>().ok().map(|y| format!("{x},{}", y - haut));
        }
    }
    p.entree.y -= haut;
    p.sortie.y -= haut;
    (p.largeur, p.hauteur) = fiche.plateau;
    m
}

/// Présente un montage : l'épreuve est réussie, et ses meilleures valeurs montent. La réussite et chaque médaille se paient
/// une seule fois.
pub fn presenter(
    d: &Donnees,
    etat: &mut EtatBase,
    piece: &str,
    montage: &MontageLigne,
    t: i64,
) -> Result<(), Refus> {
    let fiche = d.epreuves.fiche(piece).ok_or(Refus::DemandeInvalide)?;
    // D1549 : les épreuves de montage sont celles de la ligue Worker ; celle de la semaine est toujours ouverte.
    let de_la_semaine = du_jour(t) == piece;
    if etat.tutoriel < TUTO_LIBRE
        || etat.ligue != Some(crate::types::Ligue::Worker)
        || !(de_la_semaine || ouverte(d, etat, piece))
    {
        return Err(Refus::DemandeInvalide);
    }
    let m = juger(d, fiche, montage)?;
    let avant = etat.epreuves.get(piece);
    let apres = EtatEpreuve {
        montage: montage.clone(),
        cycles: avant.map_or(m.cycles, |e| e.cycles.min(m.cycles)),
        perte: avant.map_or(m.perte, |e| e.perte.min(m.perte)),
        cases: avant.map_or(m.cases, |e| e.cases.min(m.cases)),
    };
    let compte = |e: &EtatEpreuve| fiche.medailles(e).iter().filter(|x| **x).count() as i64;
    let reussite = if avant.is_none() { fiche.tx } else { 0 };
    let nouvelles = compte(&apres) - avant.map_or(0, compte);
    crate::tresor::devoir(etat, "prime", reussite + nouvelles * d.epreuves.medaille_tx);
    etat.epreuves.insert(piece.to_string(), apres);
    if de_la_semaine {
        let valeurs = [f64::from(m.cycles), m.perte, f64::from(m.cases)];
        let reponse = crate::epreuves_ligue::Reponse::Montage {
            montage: Box::new(montage.clone()),
        };
        crate::epreuves_ligue::noter(etat, reponse, valeurs, t);
    }
    Ok(())
}

/// D1549 : la pièce de la semaine de `t`.
pub fn du_jour(t: i64) -> String {
    match &crate::epreuves_ligue::epreuve(crate::types::Ligue::Worker, crate::effort::semaine(t))
        .enonce
    {
        crate::epreuves_ligue::Enonce::Montage { piece } => piece.clone(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::faconneuse::exemple;

    /// Les vis sans perte, longues de 13 cases : la seconde moitié de la ligne, tournée vers le sud, descend au bord droit.
    fn plier(m: &mut MontageLigne) {
        let tourner = |x: i32, y: i32| (8 - y, x - 7);
        let p = &mut m.plan;
        for c in p.grille.iter_mut().filter(|c| c.x >= 8) {
            (c.x, c.y) = tourner(c.x, c.y);
            c.d = (c.d + 1) % 4;
            if let Some((x, y)) = c.de.as_deref().and_then(|de| de.split_once(',')) {
                let (x, y) = tourner(x.parse().unwrap(), y.parse().unwrap());
                c.de = Some(format!("{x},{y}"));
            }
        }
        (p.sortie.x, p.sortie.y) = tourner(p.sortie.x, p.sortie.y);
        let mut coin = p.grille.iter().find(|c| c.k == "tapis").unwrap().clone();
        (coin.x, coin.y, coin.d) = (8, 0, 1);
        p.grille.push(coin);
    }

    /// Le montage de référence `id`, sur le plateau de l'épreuve `piece`.
    fn cale(d: &Donnees, piece: &str, id: &str) -> MontageLigne {
        let mut m = caler(d.epreuves.fiche(piece).unwrap(), &exemple(id).unwrap());
        if id == "vis_g2" {
            plier(&mut m);
        }
        m
    }

    /// Une base en jeu libre.
    fn libre(d: &'static Donnees) -> EtatBase {
        let mut etat = EtatBase::neuve_avec(d, 1_000_000);
        etat.tutoriel = TUTO_LIBRE;
        etat.ligue = Some(crate::types::Ligue::Worker);
        etat
    }

    #[test]
    fn chaque_epreuve_se_reussit_avec_les_machines_pretees() {
        let d = donnees();
        assert_eq!(d.epreuves.epreuves.len(), REFERENCES.len());
        for (f, (piece, exemples)) in d.epreuves.epreuves.iter().zip(REFERENCES) {
            assert_eq!(f.piece, piece);
            for k in f.machines.keys() {
                assert!(d.faconneuse_lignes.machine(k).is_some(), "{piece} : {k}");
            }
            // Les cibles des médailles sont les meilleures valeurs des montages de référence.
            let (mut cycles, mut perte, mut cases) = (u32::MAX, f64::MAX, u32::MAX);
            for e in exemples {
                let montage = cale(d, piece, e);
                let p = &montage.plan;
                assert!(
                    p.grille
                        .iter()
                        .map(|c| (c.x, c.y))
                        .chain([(p.entree.x, p.entree.y), (p.sortie.x, p.sortie.y)])
                        .all(|(x, y)| (0..p.largeur).contains(&x) && (0..p.hauteur).contains(&y)),
                    "{piece} : {e} dépasse du plateau"
                );
                let m = juger(d, f, &montage).unwrap_or_else(|r| panic!("{piece} : {e} {r:?}"));
                cycles = cycles.min(m.cycles);
                perte = perte.min(m.perte);
                cases = cases.min(m.cases);
            }
            assert_eq!((f.cycles, f.cases), (cycles, cases), "{piece}");
            assert!((f.perte - perte).abs() < 1e-9, "{piece} : perte {perte}");
        }
    }

    #[test]
    fn les_epreuves_s_ouvrent_dans_l_ordre_et_se_paient_une_fois() {
        let d = donnees();
        let mut etat = libre(d);
        let ouvertes = |etat: &EtatBase| {
            d.epreuves
                .epreuves
                .iter()
                .filter(|e| ouverte(d, etat, &e.piece))
                .count()
        };
        assert_eq!(ouvertes(&etat), d.epreuves.ouvertes);
        let vis = cale(d, "vis", "vis_g2");
        assert!(presenter(d, &mut etat, "vis", &vis, 1_000_000).is_err());

        let f = d.epreuves.fiche("barre").unwrap();
        let tx = etat.tx;
        let rapide = cale(d, "barre", "barres_g1");
        presenter(d, &mut etat, "barre", &rapide, 1_000_000).unwrap();
        crate::tresor::tout_regler(&mut etat);
        let medailles_avant = medailles(d, &etat) as i64;
        assert_eq!(
            etat.tx,
            tx + f.tx + medailles_avant * d.epreuves.medaille_tx
        );
        assert_eq!(ouvertes(&etat), d.epreuves.ouvertes + 1);

        // Le même montage ne rapporte plus rien ; un autre, sans perte, ajoute sa médaille sans ôter les premières.
        let tx = etat.tx;
        presenter(d, &mut etat, "barre", &rapide, 1_000_000).unwrap();
        assert_eq!(etat.tx, tx);
        presenter(
            d,
            &mut etat,
            "barre",
            &cale(d, "barre", "barres_g2"),
            1_000_000,
        )
        .unwrap();
        assert_eq!(medailles(d, &etat) as i64, medailles_avant + 1);
        crate::tresor::tout_regler(&mut etat);
        assert_eq!(etat.tx, tx + d.epreuves.medaille_tx);
        assert!(f.medailles(&etat.epreuves["barre"])[1]);
    }

    #[test]
    fn un_montage_ne_triche_pas() {
        let d = donnees();
        let mut etat = libre(d);
        // Une autre pièce, un autre moule, une machine qui n'est pas prêtée, une ligne qui ne sort rien.
        let mut m = cale(d, "demi", "demi_g1");
        assert!(presenter(d, &mut etat, "barre", &m, 1_000_000).is_err());
        m.moule = "lingot".into();
        assert!(presenter(d, &mut etat, "demi", &m, 1_000_000).is_err());
        let mut m = cale(d, "barre", "barres_g1");
        for c in m.plan.grille.iter_mut().filter(|c| c.k == "tapis") {
            c.k = "tapis2".into();
        }
        assert_eq!(
            presenter(d, &mut etat, "barre", &m, 1_000_000),
            Err(Refus::MateriauxInsuffisants)
        );
        let mut m = cale(d, "barre", "barres_g1");
        m.plan.grille.pop();
        assert_eq!(
            presenter(d, &mut etat, "barre", &m, 1_000_000),
            Err(Refus::LigneNonConforme)
        );
        // Pas pendant la prise en main.
        etat.tutoriel = 0;
        let m = cale(d, "barre", "barres_g1");
        assert!(presenter(d, &mut etat, "barre", &m, 1_000_000).is_err());
    }
}
