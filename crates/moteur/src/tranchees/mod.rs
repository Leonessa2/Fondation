//! D2061 (Preda, 31/12 : « je veux pouvoir agir réellement avec mes vraies flottes, mes vrais Robx ») : les tranchées de la
//! colonie. Les règles sont celles de l'écran 3D (`client/public/combat/defense/js`), avec exactement le même résultat : le
//! serveur décide, l'écran rejoue. `outils/parite.mjs` de la maquette écrit les fichiers `parite_*.json` que les essais relisent.

// Le calcul suit l'écran ligne à ligne, mêmes boucles et mêmes arrondis (6.28319), pour le même résultat au dernier chiffre.
#![allow(
    clippy::approx_constant,
    clippy::needless_range_loop,
    clippy::unnecessary_sort_by
)]

pub mod assaut;
pub mod bataille;
pub mod calcul;
pub mod chantier;
pub mod raid;
pub mod regles;
pub mod terrain;
pub mod terriers;
pub mod troupes;

#[cfg(test)]
mod parite;
