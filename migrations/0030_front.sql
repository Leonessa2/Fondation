-- Le front de l'Essaim (D848, D861) : l'état des bastions de chaque planète, tenu pour tous les colons (comme les
-- couvées, D682), et les livraisons des colons. Une livraison portée par le colon entre au dépôt tout de suite ; une
-- livraison déposée au Superviseur entre à l'arrivée du convoi de l'Intendance (`arrivee`).
create table bastions (
    planete      text not null,
    bastion      integer not null,
    munitions_kg double precision not null,
    carburant_kg double precision not null,
    plaques      double precision not null,
    etat_pct     double precision not null,
    maj_le       bigint not null,
    tombe_le     bigint,
    primary key (planete, bastion)
);

create table bastion_livraisons (
    id           bigserial primary key,
    planete      text not null,
    bastion      integer not null,
    compte_id    uuid not null references comptes (id) on delete cascade,
    instant      bigint not null,
    arrivee      bigint not null,
    munitions_kg double precision not null,
    carburant_kg double precision not null,
    plaques      double precision not null,
    voie         text not null,
    prime_tx     bigint not null,
    civisme      bigint not null,
    appliquee    boolean not null default false,
    cree_le      timestamptz not null default now(),
    unique (compte_id, bastion, instant)
);
create index bastion_livraisons_attente on bastion_livraisons (planete, arrivee) where not appliquee;
create index bastion_livraisons_recentes on bastion_livraisons (planete, bastion, cree_le);
