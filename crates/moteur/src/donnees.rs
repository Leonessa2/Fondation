//! Les chiffres d'équilibrage, lus dans `donnees/*.toml`.
//!
//! Les fichiers sont intégrés au programme à la compilation : le serveur et le moteur
//! WebAssembly d'une même version ont forcément les mêmes chiffres.

use serde::Deserialize;
use std::sync::OnceLock;

const BATIMENTS_TOML: &str = include_str!("../../../donnees/batiments.toml");

/// Contenu de `donnees/batiments.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FichierBatiments {
    pub regles: ReglesBatiments,
}

/// Règles communes à tous les bâtiments (BIBLE §5.4.1).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReglesBatiments {
    pub niveau_max: u32,
    pub croissance_cout: f64,
    pub recharge_base_s: f64,
    pub croissance_recharge: f64,
    pub part_retrogradation: f64,
}

/// Lit un fichier de bâtiments (utile aux tests ; le jeu passe par [`batiments`]).
pub fn lire_batiments(texte: &str) -> Result<FichierBatiments, toml::de::Error> {
    toml::from_str(texte)
}

/// Les règles des bâtiments du jeu.
///
/// Le fichier est vérifié par les tests : s'il est mal écrit, la construction échoue sur
/// GitHub avant toute mise en ligne.
pub fn batiments() -> &'static FichierBatiments {
    static DONNEES: OnceLock<FichierBatiments> = OnceLock::new();
    DONNEES.get_or_init(|| {
        lire_batiments(BATIMENTS_TOML).expect("donnees/batiments.toml est invalide")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_fichier_des_batiments_se_lit() {
        let d = lire_batiments(BATIMENTS_TOML).expect("fichier valide");
        assert_eq!(d.regles.niveau_max, 50);
        assert!(d.regles.croissance_cout > 1.0);
        assert!(d.regles.croissance_recharge > 1.0);
        assert!(d.regles.part_retrogradation > 0.0 && d.regles.part_retrogradation <= 1.0);
    }

    #[test]
    fn un_champ_inconnu_est_refuse() {
        let texte = "[regles]\nniveau_max = 50\ncroissance_cout = 1.18\nrecharge_base_s = 60.0\n\
                     croissance_recharge = 1.16\npart_retrogradation = 0.8\nfaute_de_frappe = 1\n";
        assert!(lire_batiments(texte).is_err());
    }
}
