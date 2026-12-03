//! Limite d'abus : pas plus de N demandes par clé (adresse IP, email…) sur une durée.
//!
//! Tout est en mémoire (un seul serveur) : rien à installer, quelques octets par clé.
//! Un redémarrage remet les compteurs à zéro, ce qui est sans gravité.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Au-delà de ce nombre de clés, on jette celles dont la fenêtre est finie.
const SEUIL_MENAGE: usize = 20_000;

struct Compteur {
    debut: Instant,
    nombre: u32,
}

#[derive(Default)]
pub struct Limites {
    compteurs: Mutex<HashMap<String, Compteur>>,
}

impl Limites {
    pub fn new() -> Self {
        Self::default()
    }

    /// Compte une demande pour `cle`. Renvoie `false` si la limite est dépassée.
    pub fn autoriser(&self, cle: &str, maximum: u32, fenetre: Duration) -> bool {
        self.autoriser_a(cle, maximum, fenetre, Instant::now())
    }

    fn autoriser_a(&self, cle: &str, maximum: u32, fenetre: Duration, maintenant: Instant) -> bool {
        let mut compteurs = self.compteurs.lock().unwrap_or_else(|e| e.into_inner());
        if compteurs.len() > SEUIL_MENAGE {
            // Fenêtre la plus longue utilisée par le serveur : 1 h.
            compteurs.retain(|_, c| maintenant.duration_since(c.debut) < Duration::from_secs(3600));
        }
        match compteurs.get_mut(cle) {
            Some(c) if maintenant.duration_since(c.debut) < fenetre => {
                if c.nombre >= maximum {
                    false
                } else {
                    c.nombre += 1;
                    true
                }
            }
            _ => {
                compteurs.insert(
                    cle.to_string(),
                    Compteur {
                        debut: maintenant,
                        nombre: 1,
                    },
                );
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloque_au_dela_du_maximum_puis_repart() {
        let limites = Limites::new();
        let t0 = Instant::now();
        let minute = Duration::from_secs(60);
        assert!(limites.autoriser_a("ip:1", 2, minute, t0));
        assert!(limites.autoriser_a("ip:1", 2, minute, t0));
        assert!(!limites.autoriser_a("ip:1", 2, minute, t0));
        // Une autre clé n'est pas touchée.
        assert!(limites.autoriser_a("ip:2", 2, minute, t0));
        // Une fois la fenêtre passée, le compteur repart.
        assert!(limites.autoriser_a("ip:1", 2, minute, t0 + Duration::from_secs(61)));
    }
}
