-- D867 : aucun vrai joueur ; on repart d'une base de données vide. Tous les comptes, toutes les bases et tout l'état
-- du monde (couvées, bastions, Comptoir, Parlement, nouvelles…) sont effacés une fois pour toutes. Le monde renaît
-- au premier passage, chaque base à l'inscription. Seul le registre des migrations reste.
-- Le moteur ne relit plus les sauvegardes d'avant (D545, D552, D572, D578, D631, D654, D673, D841, D852, D853, D855).
do $$
declare
    liste text;
begin
    select string_agg(format('%I', tablename), ', ')
    into liste
    from pg_tables
    where schemaname = current_schema()
      and tablename <> '_sqlx_migrations';
    if liste is not null then
        execute 'truncate table ' || liste || ' restart identity cascade';
    end if;
end
$$;
