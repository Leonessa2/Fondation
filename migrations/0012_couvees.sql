-- Les couvées de l'Essaim de chaque planète (D682) : une seule par ruche, que tous les colons voient et
-- entament. `nee_le` donne son niveau ; `sante` (0 à 1) ce qu'il lui reste ; `detruite_le`, quand elle a
-- été rasée, jusqu'à ce qu'elle repousse, jeune.
create table couvees (
    planete text not null,
    ruche integer not null,
    nee_le bigint not null,
    sante double precision not null,
    detruite_le bigint,
    -- Une couvée née d'un nid qui a éclos (D683) : là où était le nid ; rasée, elle ne repousse pas.
    x double precision,
    y double precision,
    primary key (planete, ruche)
);

-- Les coups déjà comptés : une base renvoie les siens tant qu'elle ne les a pas enregistrés, chacun ne
-- compte qu'une fois.
create table couvee_coups (
    planete text not null,
    compte_id uuid not null,
    ruche integer not null,
    instant bigint not null,
    cree_le timestamptz not null default now(),
    primary key (planete, compte_id, ruche, instant)
);
