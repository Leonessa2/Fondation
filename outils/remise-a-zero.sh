#!/bin/sh
# D867 : remettre à neuf la base de données d'un serveur d'essai LOCAL (jamais celle du site de test ni de la
# production : là, le panneau d'essai /admin s'en charge, ou une migration).
# Vide toutes les tables du jeu (sauf le registre des migrations) : le monde renaît au passage suivant, chaque base
# à la connexion de son colon.
#   sh outils/remise-a-zero.sh                  : garde les comptes (on se reconnecte, base neuve)
#   sh outils/remise-a-zero.sh --comptes        : efface aussi les comptes (il faut se réinscrire)
#   CONTENEUR=fondation-pg sh outils/remise-a-zero.sh   : une autre base que celle de compose.essai.yml
set -eu
export MSYS_NO_PATHCONV=1
CONTENEUR="${CONTENEUR:-fondation-essai-base-1}"
GARDER="'comptes', 'sessions', 'jetons_email'"
if [ "${1:-}" = "--comptes" ]; then GARDER="''"; fi
docker exec -i "$CONTENEUR" sh -c 'psql -v ON_ERROR_STOP=1 -U "${POSTGRES_USER:-postgres}" -d "${POSTGRES_DB:-postgres}"' <<SQL
do \$\$
declare
    liste text;
begin
    select string_agg(format('%I', tablename), ', ') into liste
    from pg_tables
    where schemaname = current_schema()
      and tablename <> '_sqlx_migrations'
      and tablename not in ($GARDER);
    if liste is not null then
        execute 'truncate table ' || liste || ' restart identity cascade';
    end if;
    raise notice 'Base remise à zéro : %', coalesce(liste, '(rien)');
end
\$\$;
SQL
echo "Fait. Recharge le jeu : le monde renaît au premier passage."
