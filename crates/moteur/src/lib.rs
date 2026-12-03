//! Le moteur de Fondation : **les règles du jeu, écrites une seule fois**.
//!
//! - Rust pur : pas de réseau, pas de base de données, pas d'horloge. On lui donne toujours
//!   « maintenant » ; même entrée → même sortie (tests reproductibles).
//! - Utilisé tel quel par le serveur, et compilé en WebAssembly pour l'interface
//!   (crate `moteur-wasm`) : l'écran et le serveur donnent les mêmes chiffres.
//! - Les chiffres d'équilibrage viennent de `donnees/*.toml`, intégrés à la compilation.
//!
//! Règle de calcul : pas de `powf`, `exp` ni `ln` de la bibliothèque standard dans le moteur
//! (leur dernier chiffre peut différer entre le serveur et le navigateur). On passe par
//! [`calcul`], qui n'utilise que des multiplications, identiques partout.

pub mod batiments;
pub mod calcul;
pub mod donnees;

/// Version du moteur (celle du dépôt), affichée par le serveur et par l'interface.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
