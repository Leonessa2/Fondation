-- L'interception des pillards (D688, BIBLE §11.2 quater) : une flotte d'un colon de la planète
-- raidée part couper la route d'un raid en cours. Le combat se joue à la rencontre, avant le raid,
-- quand le pillard, sa cible ou l'intercepteur ouvre le jeu.
create table interceptions (
    id           bigserial primary key,
    raid         bigint not null references raids (id) on delete cascade,
    intercepteur uuid not null references bases (id) on delete cascade,
    flotte       integer not null,
    -- Heure du jeu de la rencontre (secondes).
    rencontre    bigint not null,
    resolu       boolean not null default false
);
create index interceptions_en_attente on interceptions (raid) where not resolu;
create index interceptions_par_base on interceptions (intercepteur) where not resolu;
