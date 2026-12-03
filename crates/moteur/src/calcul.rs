//! Petites fonctions de calcul qui donnent exactement le même résultat sur le serveur
//! et dans le navigateur (uniquement des multiplications en virgule flottante IEEE).

/// `base` à la puissance entière `exposant` (exposant ≥ 0), par multiplications successives.
///
/// L'ordre des multiplications est fixé : le résultat est identique au bit près sur toutes
/// les machines, ce que `f64::powf` ne garantit pas.
pub fn puissance(base: f64, exposant: u32) -> f64 {
    let mut resultat = 1.0;
    let mut facteur = base;
    let mut reste = exposant;
    while reste > 0 {
        if reste & 1 == 1 {
            resultat *= facteur;
        }
        facteur *= facteur;
        reste >>= 1;
    }
    resultat
}

/// Arrondi au plus proche d'une valeur positive, vers un entier.
pub fn arrondi(valeur: f64) -> u64 {
    if valeur <= 0.0 {
        0
    } else {
        (valeur + 0.5).floor() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puissances_simples() {
        assert_eq!(puissance(2.0, 0), 1.0);
        assert_eq!(puissance(2.0, 1), 2.0);
        assert_eq!(puissance(2.0, 10), 1024.0);
        assert_eq!(puissance(1.5, 2), 2.25);
    }

    #[test]
    fn arrondis() {
        assert_eq!(arrondi(0.49), 0);
        assert_eq!(arrondi(0.5), 1);
        assert_eq!(arrondi(4435.45), 4435);
        assert_eq!(arrondi(-3.0), 0);
    }
}
