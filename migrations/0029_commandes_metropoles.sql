-- Les commandes des Métropoles (D289) : le moteur les calcule chaque semaine (toujours les mêmes) ; on garde ici ce
-- qui a été livré à chacune, pour que tous les colons voient la même barre d'avancement. `id` : semaine-ville-rang.
create table commandes_metropoles (
    id text primary key,
    quantite_kg double precision not null,
    livre_kg double precision not null default 0,
    cree_le timestamptz not null default now()
);
