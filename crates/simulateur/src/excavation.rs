//! D1651 : le joueur automatique et son mécha. À chaque connexion pendant un chantier d'étage, il remonte la benne laissée la
//! fois d'avant, puis redescend : cinq à dix minutes de jeu. Ce qu'il ne remonte pas lui est donné à la fin, comme à tous.

use moteur::actions::Action;
use moteur::etat::EtatBase;
use moteur::excavation::{a_prendre, Remontee};

/// `essayer` joue une action et dit si elle passe. Rend le nombre de cubes remontés.
pub fn descendre(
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
        // Une benne et une soute de départ : 240 cubes de roche, 15 de minerai.
        let cubes: Vec<u32> = a_prendre(etat).into_iter().take(240).collect();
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
