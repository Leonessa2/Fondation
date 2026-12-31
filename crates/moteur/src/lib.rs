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
//! [`calcul`] (multiplications) et par `libm` (écrit en Rust pur), identiques partout.
//!
//! Chemin d'une action : [`temps::avancer`] amène la base à « maintenant », [`actions`]
//! applique la demande du joueur, [`vue`] calcule ce que l'écran affiche.

pub mod abandon;
pub mod actions;
pub mod appels;
pub mod armes;
pub mod ateliers;
pub mod badges;
pub mod barrages;
pub mod batiments;
pub mod batiments_etat;
pub mod bilan;
pub mod bourse;
pub mod butins;
pub mod calcul;
pub mod calendrier;
pub mod capitale;
pub mod capitale_production;
pub mod carnet;
pub mod caserne;
pub mod chaine;
pub mod change;
pub mod chantiers;
pub mod choix;
pub mod combat;
pub mod commandes_jour;
pub mod commandes_metropoles;
pub mod compact;
pub mod comptoir;
pub mod contremesures;
pub mod contremesures_etat;
pub mod cotations;
pub mod couvees;
pub mod couvertures;
pub mod cuisine;
pub mod dangers;
pub mod decideur_etat;
pub mod depannages;
pub mod depots;
pub mod dome;
pub mod donnees;
pub mod effort;
pub mod energie;
pub mod entretiens;
pub mod epreuves;
pub mod epreuves_ligue;
pub mod equipage;
pub mod escortes;
pub mod essai;
pub mod essaims;
pub mod etat;
pub mod evenements;
pub mod excavation;
pub mod exode;
pub mod exotique;
pub mod fabrication;
pub mod faconneuse;
pub mod faits;
pub mod flottes;
pub mod frappes;
pub mod fret;
pub mod front;
pub mod gains;
pub mod gestion_structures;
pub mod heure;
pub mod hordes;
pub mod incendies;
pub mod incidents;
pub mod infrastructures;
pub mod interceptions;
pub mod interet;
pub mod journal;
pub mod kits;
pub mod leplein;
pub mod lignes;
pub mod locales;
pub mod locations;
pub mod logistique;
pub mod loterie;
pub mod maraudes;
pub mod marche_noir;
pub mod marees;
pub mod metiers;
pub mod missiles;
pub mod missions;
pub mod modules_ligne;
pub mod montages;
pub mod operations;
pub mod ordres;
pub mod ouvrages;
pub mod pannes;
pub mod parlement;
pub mod perimetre;
pub mod peuplement;
pub mod pillages;
pub mod placements;
pub mod portage;
pub mod preparations;
pub mod prets;
pub mod programmes;
pub mod quetes;
pub mod quetes_ligue;
pub mod raids;
pub mod rapports;
pub mod rations;
pub mod recherches;
pub mod reconnaissances;
pub mod recyclage;
pub mod regions;
pub mod registre;
pub mod rencontres;
pub mod reparateurs_etat;
pub mod reseaux;
pub mod restes;
pub mod routes;
pub mod saisons;
pub mod securite;
pub mod sommeil;
pub mod sorties;
pub mod speciales;
pub mod stations;
pub mod stockage;
pub mod structures;
pub mod superviseurs;
pub mod temps;
pub mod tiki;
pub mod tirs;
pub mod tournees;
pub mod toxine;
pub mod trains_etat;
pub mod trajets;
pub mod tranchees;
pub mod transactions;
pub mod tresor;
pub mod types;
pub mod vacances;
pub mod veille;
pub mod vers;
pub mod vivres;
pub mod vue;

/// Version du moteur (celle du dépôt), affichée par le serveur et par l'interface.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
