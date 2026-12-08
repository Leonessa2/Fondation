//! Les vers des sables surgis (BIBLE §14, D820, D828) : un ver qui sort pour chasser la flotte de n'importe
//! quel colon prévient les bases proches (des vibrations au Canal Radio). Tout se calcule au départ de la
//! flotte (D820) : le serveur garde l'heure réelle et le point où chaque ver surgira.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::erreurs::Resultat;
use moteur::etat::EtatBase;

/// Un ver qui a surgi près de la base du joueur.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct VerSignale {
    /// L'heure où il a surgi (secondes).
    #[ts(type = "number")]
    pub instant: i64,
    /// Sa distance à la base, en unités de carte.
    pub distance_u: f64,
    /// Il a surgi pour une flotte du joueur.
    pub moi: bool,
}

/// Réécrit les sorties de vers à venir pour les flottes de cette base, à l'heure réelle : `instant` est
/// l'heure du jeu de la base, qui va `vitesse` fois plus vite que l'heure réelle (D556).
pub async fn garder_surgis(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base_id: Uuid,
    base: &EtatBase,
    instant: i64,
    vitesse: u8,
) -> Resultat<()> {
    sqlx::query("delete from vers_surgis where base_id = $1 and surgit_le > now()")
        .bind(base_id)
        .execute(&mut *connexion)
        .await?;
    let vitesse = f64::from(vitesse.max(1));
    for c in base
        .flottes
        .iter()
        .filter_map(|f| f.trajet.as_ref())
        .flat_map(|tr| &tr.vers)
    {
        let Some(sortie) = c.chemin.first() else {
            continue;
        };
        if sortie[2] < instant as f64 {
            continue;
        }
        sqlx::query(
            "insert into vers_surgis (planete, ver, base_id, x, y, surgit_le) \
             values ($1, $2, $3, $4, $5, now() + make_interval(secs => $6))",
        )
        .bind(planete)
        .bind(&c.ver)
        .bind(base_id)
        .bind(sortie[0])
        .bind(sortie[1])
        .bind((sortie[2] - instant as f64) / vitesse)
        .execute(&mut *connexion)
        .await?;
    }
    Ok(())
}

/// Les vers qui ont surgi le dernier jour à portée d'alerte de la base au point `point`.
pub async fn signales(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base_id: Uuid,
    point: moteur::donnees::Point,
) -> Resultat<Vec<VerSignale>> {
    let Some(r) = moteur::donnees::donnees_de(planete).dangers.ver.as_ref() else {
        return Ok(Vec::new());
    };
    let lignes: Vec<(i64, Uuid, f64, f64)> = sqlx::query_as(
        "select extract(epoch from surgit_le)::bigint, base_id, x, y from vers_surgis \
         where planete = $1 and surgit_le <= now() and surgit_le > now() - interval '1 day' \
         order by surgit_le desc limit 40",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .rev()
        .filter_map(|(instant, base, x, y)| {
            let distance_u = moteur::trajets::distance([x, y], point);
            (distance_u <= r.alerte_u).then_some(VerSignale {
                instant,
                distance_u,
                moi: base == base_id,
            })
        })
        .collect())
}

/// Oublie les sorties de plus de deux jours.
pub async fn menage(base: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("delete from vers_surgis where surgit_le < now() - interval '2 days'")
        .execute(base)
        .await?;
    Ok(())
}
