//! Le ver près de la base (BIBLE §14 « Mortier Mucus », repris par Jonathan le 07/12, D819 : « il se fera juste
//! attaquer plus souvent, par une flotte de zerglings par exemple, jusqu'à ce que le joueur élimine le ver ») :
//! quand un ver de la carte (le danger « vers », D615) arrive à portée d'une base, il s'installe près d'elle et
//! attire l'Essaim : les vagues (D607) viennent bien plus souvent. Il reste jusqu'à ce qu'une flotte armée aille
//! l'éliminer. Plus de perte de production ni de Dômes anti-mucus (D814 retiré).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::dangers::Danger;
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::trajets;

/// Le ver installé près de la base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerBase {
    /// Le danger de la carte d'où il vient.
    pub id: String,
    pub point: Point,
    /// L'heure où il s'est installé (secondes).
    #[ts(type = "number")]
    pub depuis: i64,
}

/// Vrai si ce danger est un ver à portée de la base.
fn a_portee(d: &Donnees, base: Point, g: &Danger) -> bool {
    d.dangers
        .sorte(&g.sorte)
        .is_some_and(|s| s.assaut_u > 0.0 && trajets::distance(base, g.point) <= s.assaut_u)
}

/// Les vers à portée de la base qui arrivent dans (`de`, `a`], du premier au dernier.
fn arrivees(d: &Donnees, etat: &EtatBase, de: i64, a: i64) -> Vec<Danger> {
    if etat.tutoriel < TUTO_LIBRE {
        return Vec::new();
    }
    let base = etat.position(d);
    let mut liste: Vec<Danger> = crate::dangers::entre(d, de, a)
        .into_iter()
        .filter(|g| g.debut > de && g.debut <= a && a_portee(d, base, g))
        .collect();
    liste.sort_by_key(|g| g.debut);
    liste
}

/// Le temps entre deux vagues de l'Essaim contre la base : bien plus court tant qu'un ver est installé.
pub fn periode(d: &Donnees, etat: &EtatBase) -> i64 {
    let r = &d.flottes.combat.defense;
    if etat.ver.is_some() {
        r.periode_s.min(r.ver_periode_s)
    } else {
        r.periode_s
    }
}

/// Un ver arrive à portée de la base entre `depuis` et `maintenant` : il s'installe, le Canal Radio l'annonce,
/// et la vague prévue est avancée.
pub fn installer(d: &Donnees, etat: &mut EtatBase, depuis: i64, maintenant: i64) {
    if etat.ver.is_some() || maintenant <= depuis {
        return;
    }
    let Some(g) = arrivees(d, etat, depuis, maintenant).into_iter().next() else {
        return;
    };
    etat.ver = Some(VerBase {
        id: g.id.clone(),
        point: g.point,
        depuis: g.debut,
    });
    let au_plus_tard = crate::combat::apres_maree(g.debut + periode(d, etat));
    if let Some(v) = etat.vague.as_mut() {
        // Une vague tenue à l'infini (les épreuves de production) reste où elle est.
        if v.arrivee > au_plus_tard && v.arrivee != i64::MAX {
            v.arrivee = au_plus_tard;
        }
    }
    crate::journal::noter(etat, g.debut, crate::journal::Evenement::VerInstalle);
}

/// Une flotte armée arrive sur le ver : il est éliminé (D819).
pub fn eliminer(etat: &mut EtatBase, flotte: usize, instant: i64) {
    if etat.ver.take().is_some() {
        crate::journal::noter(
            etat,
            instant,
            crate::journal::Evenement::VerElimine { flotte },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::TUTO_FINI;

    /// D819 : un ver arrive près de la base, s'y installe, rapproche les vagues ; éliminé, tout revient.
    #[test]
    fn le_ver_attire_l_essaim() {
        let d = donnees();
        let portee = d.dangers.sorte("vers").unwrap().assaut_u;
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_FINI;
        let base = etat.position(d);
        let g = (0..4000)
            .flat_map(|k| crate::dangers::entre(d, k * 21_600, k * 21_600))
            .find(|g| g.sorte == "vers" && trajets::distance(base, g.point) <= portee)
            .expect("un ver près de la base");
        let normal = periode(d, &etat);
        etat.vague = Some(crate::combat::Vague {
            ruche: 0,
            arrivee: g.debut + normal,
        });
        installer(d, &mut etat, g.debut - 1, g.debut + 1);
        assert_eq!(
            etat.ver.as_ref().map(|v| v.id.as_str()),
            Some(g.id.as_str())
        );
        assert!(periode(d, &etat) < normal);
        let avancee = etat.vague.as_ref().unwrap().arrivee;
        assert!(avancee <= crate::combat::apres_maree(g.debut + periode(d, &etat)));
        // Il reste après la fin du danger de la carte.
        installer(d, &mut etat, g.fin, g.fin + 86_400);
        assert_eq!(
            etat.ver.as_ref().map(|v| v.id.as_str()),
            Some(g.id.as_str())
        );
        eliminer(&mut etat, 0, g.fin + 10);
        assert!(etat.ver.is_none());
        assert_eq!(periode(d, &etat), normal);
    }
}
