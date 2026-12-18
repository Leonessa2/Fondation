//! D1187 (Jonathan, 18/12, Q-K279 : « une table des loots pour la cartographie, les camps, épaves etc. doit exister et
//! être en lien avec le niveau du joueur pour ne pas l'arrêter dans son développement ») : ce que chaque source de butin
//! donne en plus de son contenu de base, selon le niveau du Commandement du colon (`donnees/butins.toml`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierButins {
    #[serde(rename = "ligne")]
    pub lignes: Vec<LigneButin>,
}

/// Une ligne de la table : un objet que ces sources donnent, à ce niveau, à cette chance.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct LigneButin {
    /// Les sortes de points d'intérêt (Savanah) ou d'événements qui la donnent.
    pub sources: Vec<String>,
    pub objet: String,
    pub quantite: f64,
    /// La chance (%) de la trouver, tirée une fois par butin.
    pub chance: f64,
    /// Les niveaux du Commandement où elle compte (inclus).
    #[serde(default)]
    pub niveau_min: u32,
    #[serde(default = "sans_max")]
    pub niveau_max: u32,
}

fn sans_max() -> u32 {
    u32::MAX
}

/// Les lignes qui comptent pour cette source à ce niveau.
pub fn lignes<'a>(
    d: &'a Donnees,
    source: &'a str,
    niveau: u32,
) -> impl Iterator<Item = &'a LigneButin> {
    d.butins.lignes.iter().filter(move |l| {
        l.sources.iter().any(|s| s == source) && niveau >= l.niveau_min && niveau <= l.niveau_max
    })
}

/// Ce que la table ajoute à un butin de `source` pour un colon au Commandement `niveau`, tiré de `graine` et `cle` (le
/// même tirage pour le même butin).
pub fn tirer(
    d: &Donnees,
    source: &str,
    niveau: u32,
    graine: i64,
    cle: &str,
) -> BTreeMap<String, f64> {
    let mut extra: BTreeMap<String, f64> = BTreeMap::new();
    for (k, l) in lignes(d, source, niveau).enumerate() {
        if crate::flottes::tirage(graine, &format!("{cle}:butin:{}", l.objet), k) < l.chance {
            *extra.entry(l.objet.clone()).or_insert(0.0) += l.quantite;
        }
    }
    extra
}

/// Ajoute `extra` à `contenu`.
pub fn ajouter(contenu: &mut BTreeMap<String, f64>, extra: BTreeMap<String, f64>) {
    for (objet, q) in extra {
        *contenu.entry(objet).or_insert(0.0) += q;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Chaque objet de la table existe, chaque source aussi, et chaque palier a de quoi.
    #[test]
    fn la_table_des_butins_tient() {
        let d = donnees();
        let sources: Vec<&str> = d
            .flottes
            .sortes_interet
            .iter()
            .map(|s| s.id.as_str())
            .chain(d.evenements.sortes.iter().map(|s| s.id.as_str()))
            .collect();
        for l in &d.butins.lignes {
            assert!(d.objet(&l.objet).is_some(), "objet inconnu : {}", l.objet);
            for s in &l.sources {
                assert!(sources.contains(&s.as_str()), "source inconnue : {s}");
            }
            assert!(l.niveau_min <= l.niveau_max && l.chance > 0.0 && l.chance <= 100.0);
        }
        for niveau in [0, 15, 40] {
            assert!(
                lignes(d, "epave", niveau).count() >= 2,
                "épave au niveau {niveau}"
            );
            assert!(
                lignes(d, "bandits", niveau).count() >= 4,
                "bandits au niveau {niveau}"
            );
        }
    }

    /// Le tirage est le même pour le même butin ; sur beaucoup de butins, les chances sont tenues ; et un débutant ne
    /// trouve pas ce qui sert au colon avancé.
    #[test]
    fn le_tirage_suit_les_chances_et_le_niveau() {
        let d = donnees();
        assert_eq!(
            tirer(d, "bandits", 0, 7, "a"),
            tirer(d, "bandits", 0, 7, "a")
        );
        let n: i64 = 4000;
        let disques = (0..n)
            .filter(|g| tirer(d, "bandits", 0, *g, "camp").contains_key("moule_disque"))
            .count();
        let part = disques as f64 / n as f64 * 100.0;
        assert!((part - 8.0).abs() < 2.0, "{part}");
        let avance = |niveau| {
            (0..n).any(|g| tirer(d, "epave", niveau, g, "x").contains_key("machine_formeuse2"))
        };
        assert!(!avance(0));
        assert!(avance(40));
    }
}
