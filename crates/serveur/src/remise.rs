//! D867 : remettre la base de données à neuf, pour les essais. Vide toutes les tables du jeu (sauf le registre des
//! migrations) ; le monde renaît au passage suivant et chaque base à la connexion de son colon. Avec `comptes`, les
//! comptes, sessions et jetons partent aussi : il faut se réinscrire. Jamais en production : seul le panneau d'essai
//! (`/admin`, serveur d'essai et comptes `COMPTES_TEMPS`) l'appelle. Hors du serveur : `outils/remise-a-zero.sh`.

use crate::erreurs::Resultat;

/// Vide les tables du jeu ; avec `comptes`, les comptes aussi. Rend le nombre de tables vidées.
pub async fn remettre(connexion: &mut sqlx::PgConnection, comptes: bool) -> Resultat<usize> {
    // Le choix passe par un réglage de la transaction : le bloc ci-dessous reste un texte fixe.
    sqlx::query("select set_config('fondation.remise_comptes', $1, true)")
        .bind(if comptes { "oui" } else { "non" })
        .execute(&mut *connexion)
        .await?;
    sqlx::query(
        "do $$ \
         declare liste text; \
         begin \
             select string_agg(format('%I', tablename), ', ') into liste from pg_tables \
             where schemaname = current_schema() and tablename <> '_sqlx_migrations' \
               and (current_setting('fondation.remise_comptes') = 'oui' \
                    or tablename not in ('comptes', 'sessions', 'jetons_email')); \
             if liste is not null then \
                 execute 'truncate table ' || liste || ' restart identity cascade'; \
             end if; \
         end $$",
    )
    .execute(&mut *connexion)
    .await?;
    let restes: i64 = sqlx::query_scalar(
        "select count(*) from pg_tables where schemaname = current_schema() and tablename <> '_sqlx_migrations'",
    )
    .fetch_one(&mut *connexion)
    .await?;
    let gardees = if comptes { 0 } else { 3 };
    Ok(usize::try_from(restes).unwrap_or(0).saturating_sub(gardees))
}
