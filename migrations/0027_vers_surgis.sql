-- Les vers des sables surgis (D828) : chaque fois qu'un ver sort pour chasser la flotte d'un colon, les bases
-- proches le sentent (vibrations au Canal Radio). Le serveur l'écrit au départ de la flotte, à l'heure réelle où
-- il surgira ; si la flotte change de route, les sorties à venir de sa base sont réécrites.
create table vers_surgis (
    id bigserial primary key,
    planete text not null,
    ver text not null,
    base_id uuid not null references bases (id) on delete cascade,
    x double precision not null,
    y double precision not null,
    surgit_le timestamptz not null
);
create index vers_surgis_planete on vers_surgis (planete, surgit_le);

-- Le projet de la Capitale qui repousse les vers (D828) agit jusqu'à cette heure du jeu (secondes).
alter table chantiers add column actif_jusqu_a bigint;
