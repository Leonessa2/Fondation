-- D1799 (Preda, 27/12 : « Munitions seul ne doit pas exister, elles sont toujours d'un type précis ») : les munitions sans
-- type deviennent des munitions normales partout où le jeu en garde hors des bases (stocks de l'État, trains, colis, envois,
-- annonces, occasion). Dans une base, le moteur additionne les deux tas à la lecture (etat.rs) ; ici, seulement ses commandes
-- en route et son journal. Une clé « munitions » suivie d'un nombre est une quantité ; suivie d'un objet, un champ du jeu.
delete from recyclage_stock where objet = 'munitions';
-- Le stock d'un lieu de l'État ne garde qu'une ligne par objet : les deux tas s'additionnent.
insert into etat_stocks as s (planete, lieu, objet, quantite)
select planete, lieu, 'munitions_normale', quantite from etat_stocks where objet = 'munitions'
on conflict (planete, lieu, objet) do update set quantite = s.quantite + excluded.quantite;
delete from etat_stocks where objet = 'munitions';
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
        if c.data_type = 'text' then
            if c.column_name = 'objet' then
                execute format('update %I set objet = %L where objet = %L', c.table_name, 'munitions_normale', 'munitions');
            end if;
            continue;
        end if;
        expr := format('%I::text', c.column_name);
        expr := format('regexp_replace(%s, %L, %L, %L)', expr, '"(objet|recette)": "munitions"', '"\1": "munitions_normale"', 'g');
        if c.table_name <> 'bases' then
            expr := format('regexp_replace(%s, %L, %L, %L)', expr, '"munitions": (-?[0-9])', '"munitions_normale": \1', 'g');
        end if;
        execute format(
            'update %I set %I = (%s)::jsonb where %I::text ~ %L',
            c.table_name,
            c.column_name,
            expr,
            c.column_name,
            '"munitions"'
        );
    end loop;
end
$$;
