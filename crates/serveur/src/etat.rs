//! Ce que tous les guichets de l'API partagent.

use std::sync::Arc;

use sqlx::PgPool;
use tokio::sync::Semaphore;

use crate::config::Config;
use crate::courrier::Courrier;
use crate::limite::Limites;

#[derive(Clone)]
pub struct Etat {
    /// Connexions à la base PostgreSQL.
    pub base: PgPool,
    pub config: Arc<Config>,
    pub courrier: Arc<Courrier>,
    pub limites: Arc<Limites>,
    /// Le calcul d'un mot de passe (argon2) prend ~19 Mo et du processeur : pas plus de deux
    /// à la fois, pour que le jeu reste fluide sur un petit VPS pendant une vague d'inscriptions.
    pub guichet_mots_de_passe: Arc<Semaphore>,
}

impl Etat {
    pub fn new(base: PgPool, config: Config, courrier: Courrier) -> Etat {
        Etat {
            base,
            config: Arc::new(config),
            courrier: Arc::new(courrier),
            limites: Arc::new(Limites::new()),
            guichet_mots_de_passe: Arc::new(Semaphore::new(2)),
        }
    }
}
