-- D972 (Jonathan, 14/12 : six types de tourelles, Normal / Perçante / Siège / Magique (ex-UV) / Chaos / Héros ; les
-- familles Mitrailleuse, Laser, Obus et UV disparaissent) : leurs objets changent de nom partout où le jeu en garde
-- (bases, annonces du Comptoir, stock du Centre de recyclage, lots de la logistique, colis, envois de fret…).
-- Toute colonne texte ou jsonb du schéma est revue ; seuls ces huit préfixes d'objets sont touchés.
do $$
declare
    c record;
    expr text;
begin
    for c in
        select table_name, column_name, data_type
        from information_schema.columns
        where table_schema = 'public'
          and data_type in ('text', 'jsonb')
          and table_name <> '_sqlx_migrations'
    loop
        expr := format('%I::text', c.column_name);
        expr := format('replace(%s, %L, %L)', expr, 'tourelle_mitrailleuse_', 'tourelle_normale_');
        expr := format('replace(%s, %L, %L)', expr, 'tourelle_laser_', 'tourelle_percante_');
        expr := format('replace(%s, %L, %L)', expr, 'tourelle_obus_', 'tourelle_siege_');
        expr := format('replace(%s, %L, %L)', expr, 'tourelle_uv_', 'tourelle_magique_');
        expr := format('replace(%s, %L, %L)', expr, 'munitions_mitrailleuse', 'munitions_normale');
        expr := format('replace(%s, %L, %L)', expr, 'munitions_laser', 'munitions_percante');
        expr := format('replace(%s, %L, %L)', expr, 'munitions_obus', 'munitions_siege');
        expr := format('replace(%s, %L, %L)', expr, 'munitions_uv', 'munitions_magique');
        execute format(
            'update %I set %I = (%s)::%s where %I::text ~ %L',
            c.table_name,
            c.column_name,
            expr,
            c.data_type,
            c.column_name,
            '(tourelle_(mitrailleuse|laser|obus|uv)_|munitions_(mitrailleuse|laser|obus|uv))'
        );
    end loop;
end
$$;
