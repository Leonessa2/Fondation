//! D1912 : les états des colonies déjà lus, gardés en mémoire tant que leur ligne n'a pas changé. Beaucoup de lectures
//! regardent toutes les colonies d'une planète (la carte, les rapports, les hordes) : sortir et relire l'état entier de
//! chacune à chaque fois coûtait d'autant plus qu'il y a de colons. PostgreSQL donne à chaque ligne une version (`xmin`,
//! `ctid`) qui change à chaque écriture : seules les colonies écrites depuis sont relues.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use moteur::etat::EtatBase;
use uuid::Uuid;

use crate::erreurs::{ErreurApi, Resultat};

/// Une colonie de la planète, avec son état tel qu'il est enregistré.
pub(crate) struct Colonie {
    pub(crate) id: Uuid,
    pub(crate) compte_id: Uuid,
    pub(crate) nom: String,
    pub(crate) planete: String,
    pub(crate) decalage_s: i64,
    pub(crate) vitesse: i16,
    pub(crate) vitesse_depuis: i64,
    /// Écrite dans les dernières 24 heures.
    pub(crate) du_jour: bool,
    pub(crate) etat: Arc<EtatBase>,
}

struct Lu {
    version: String,
    vu: Instant,
    etat: Arc<EtatBase>,
}

/// Ceux que rien n'a demandés depuis dix minutes s'en vont (une planète sans joueur, un compte supprimé) ; et jamais plus
/// que ce nombre.
const GARDES_MAX: usize = 800;
const OUBLI: Duration = Duration::from_secs(600);

fn lus() -> &'static Mutex<HashMap<Uuid, Lu>> {
    static LUS: OnceLock<Mutex<HashMap<Uuid, Lu>>> = OnceLock::new();
    LUS.get_or_init(Mutex::default)
}

/// Tout d'une colonie sauf son état, et la version de sa ligne.
type Ligne = (Uuid, Uuid, String, String, i64, i16, i64, bool, String);

macro_rules! lire_colonies {
    ($suite:literal) => {
        concat!(
            "select id, compte_id, nom, planete, decalage_s, vitesse, vitesse_depuis, \
             modifie_le > now() - interval '24 hours', xmin::text || ctid::text from bases ",
            $suite
        )
    };
}

/// Les colonies d'une planète (`None` : de toutes), dans l'ordre d'arrivée. Un état illisible est passé.
pub(crate) async fn colonies(
    connexion: &mut sqlx::PgConnection,
    planete: Option<&str>,
) -> Resultat<Vec<Colonie>> {
    let lignes: Vec<Ligne> = sqlx::query_as(lire_colonies!(
        "where $1::text is null or planete = $1 order by cree_le"
    ))
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    avec_etats(connexion, lignes).await
}

/// D1916 : la colonie de ce compte. Pour lire : une action verrouille et relit sa base elle-même.
pub(crate) async fn du_joueur(
    connexion: &mut sqlx::PgConnection,
    compte_id: Uuid,
) -> Resultat<Option<Colonie>> {
    let lignes: Vec<Ligne> = sqlx::query_as(lire_colonies!("where compte_id = $1"))
        .bind(compte_id)
        .fetch_all(&mut *connexion)
        .await?;
    Ok(avec_etats(connexion, lignes).await?.pop())
}

/// D1916 : cette colonie.
pub(crate) async fn de_la_base(connexion: &mut sqlx::PgConnection, id: Uuid) -> Resultat<Colonie> {
    let lignes: Vec<Ligne> = sqlx::query_as(lire_colonies!("where id = $1"))
        .bind(id)
        .fetch_all(&mut *connexion)
        .await?;
    avec_etats(connexion, lignes)
        .await?
        .pop()
        .ok_or(ErreurApi::Interne)
}

/// Les états de ces colonies : ceux de la mémoire quand la ligne n'a pas changé, les autres relus.
async fn avec_etats(
    connexion: &mut sqlx::PgConnection,
    lignes: Vec<Ligne>,
) -> Resultat<Vec<Colonie>> {
    let mut connus: HashMap<Uuid, Arc<EtatBase>> = HashMap::with_capacity(lignes.len());
    let mut a_lire: Vec<Uuid> = Vec::new();
    {
        let mut gardes = lus().lock().unwrap_or_else(|e| e.into_inner());
        let maintenant = Instant::now();
        for l in &lignes {
            match gardes.get_mut(&l.0).filter(|lu| lu.version == l.8) {
                Some(lu) => {
                    lu.vu = maintenant;
                    connus.insert(l.0, lu.etat.clone());
                }
                None => a_lire.push(l.0),
            }
        }
    }
    if !a_lire.is_empty() {
        let textes: Vec<(Uuid, String, String)> = sqlx::query_as(
            "select id, xmin::text || ctid::text, etat::text from bases where id = any($1)",
        )
        .bind(&a_lire)
        .fetch_all(&mut *connexion)
        .await?;
        let neufs: Vec<(Uuid, String, Arc<EtatBase>)> = textes
            .into_iter()
            .filter_map(|(id, version, texte)| {
                let etat = crate::bases::lire_etat(&texte).ok()?;
                Some((id, version, Arc::new(etat)))
            })
            .collect();
        let mut gardes = lus().lock().unwrap_or_else(|e| e.into_inner());
        let maintenant = Instant::now();
        for (id, version, etat) in neufs {
            connus.insert(id, etat.clone());
            let lu = Lu {
                version,
                vu: maintenant,
                etat,
            };
            gardes.insert(id, lu);
        }
        gardes.retain(|_, lu| maintenant.duration_since(lu.vu) < OUBLI);
        if gardes.len() > GARDES_MAX {
            gardes.clear();
        }
    }
    Ok(lignes
        .into_iter()
        .filter_map(|l| {
            Some(Colonie {
                etat: connus.remove(&l.0)?,
                id: l.0,
                compte_id: l.1,
                nom: l.2,
                planete: l.3,
                decalage_s: l.4,
                vitesse: l.5,
                vitesse_depuis: l.6,
                du_jour: l.7,
            })
        })
        .collect())
}
