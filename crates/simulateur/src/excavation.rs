//! D1651 : le joueur automatique et son mécha. À chaque connexion pendant un chantier d'étage, il remonte la benne laissée la
//! fois d'avant, puis redescend : cinq à dix minutes de jeu. Ce qu'il ne remonte pas lui est donné à la fin, comme à tous.
//! D1652 : quand il a de l'argent d'avance, il équipe son mécha à la Métropole.

use moteur::actions::Action;
use moteur::donnees::Donnees;
use moteur::etat::EtatBase;
use moteur::excavation::{a_prendre, Remontee, OBJET};

/// Ce qu'il monte, dans l'ordre : l'équipement, combien il lui en faut, et celui à qui il prend sa place.
const ENVIES: [(&str, usize, Option<&str>); 6] = [
    ("stock1", 2, None),
    ("gene2", 1, None),
    ("fore2", 1, None),
    ("stock2", 1, Some("stock1")),
    ("prop2", 1, None),
    ("phare2", 1, None),
];

/// Il monte ce que le cargo a livré, puis commande la suite s'il a quatre fois le prix. SIM_SANS_EQUIPEMENT : il garde son
/// mécha de départ.
pub fn equiper(
    d: &Donnees,
    etat: &mut EtatBase,
    mut essayer: impl FnMut(&mut EtatBase, Action) -> bool,
) {
    if std::env::var_os("SIM_SANS_EQUIPEMENT").is_some() || etat.excavation.etage.is_none() {
        return;
    }
    for (id, combien, contre) in ENVIES {
        let Some(mecha) = &etat.excavation.mecha else {
            return;
        };
        if mecha.equipements.iter().filter(|e| e.objet == id).count() >= combien {
            continue;
        }
        let objet = format!("{OBJET}{id}");
        if etat.stock(&objet) >= 1.0 {
            let remplace = contre.and_then(|c| {
                let e = mecha.equipements.iter().find(|e| e.monte && e.objet == c)?;
                Some(e.id)
            });
            essayer(etat, Action::EquiperMecha { objet, remplace });
            continue;
        }
        let articles = &d.metropole.articles;
        let prix = articles
            .iter()
            .find(|a| a.objet == objet)
            .and_then(|a| a.achat);
        let en_route = etat
            .commandes
            .iter()
            .any(|c| c.achat && c.articles().iter().any(|(o, _)| *o == objet));
        if prix.is_some_and(|p| etat.tx as f64 >= p * 4.0) && !en_route {
            let achat = Action::Acheter {
                objet,
                quantite: 1.0,
                ville: None,
            };
            essayer(etat, achat);
        }
        return;
    }
}

/// `essayer` joue une action et dit si elle passe. Rend le nombre de cubes remontés.
pub fn descendre(
    d: &Donnees,
    etat: &mut EtatBase,
    mut essayer: impl FnMut(&mut EtatBase, Action) -> bool,
) -> usize {
    // SIM_SANS_DESCENTE : le même joueur sans mécha. Sans contenu d'étage du tout (avant D1651) : --regle 'excavation.etage=[]'.
    if std::env::var_os("SIM_SANS_DESCENTE").is_some() {
        return 0;
    }
    let Some(etage) = &etat.excavation.etage else {
        return 0;
    };
    let mut remontes = 0;
    if etage.descente.is_some() {
        // Une benne pleine : 240 cubes avec le mécha de départ.
        let mecha = etat.excavation.mecha.as_ref();
        let benne = mecha.map_or(0, |m| m.bilan(d).benne) as usize;
        let cubes: Vec<u32> = a_prendre(etat).into_iter().take(benne).collect();
        let n = cubes.len();
        let remontee = Remontee {
            cubes,
            caisses: Vec::new(),
            coups: 0,
            degats: 0.0,
            entres: 0,
            fini: true,
        };
        if essayer(etat, Action::RemonterMecha { remontee }) {
            remontes = n;
        }
    }
    if !a_prendre(etat).is_empty() {
        essayer(etat, Action::DescendreMecha);
    }
    remontes
}
