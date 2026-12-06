-- L'Ambassade de chaque planète (D650) : les candidatures (un binôme avec un programme), les votes, les
-- binômes élus par mandat, les aides publiques qu'ils règlent, et les mouvements du Trésor public
-- (recettes des taxes, versements des aides) pour son historique.
create table ambassade_candidatures (
    planete text not null,
    mandat bigint not null,
    base_id uuid not null references bases(id) on delete cascade,
    suppleant_id uuid not null references bases(id) on delete cascade,
    programme text not null,
    cree_le timestamptz not null default now(),
    primary key (planete, mandat, base_id)
);
create table ambassade_votes (
    planete text not null,
    mandat bigint not null,
    base_id uuid not null references bases(id) on delete cascade,
    candidat uuid not null references bases(id) on delete cascade,
    modifie_le timestamptz not null default now(),
    primary key (planete, mandat, base_id)
);
create table ambassade_mandats (
    planete text not null,
    mandat bigint not null,
    ambassadeur_id uuid references bases(id) on delete set null,
    suppleant_id uuid references bases(id) on delete set null,
    programme text not null default '',
    voix integer not null default 0,
    elu_le timestamptz not null default now(),
    primary key (planete, mandat)
);
create table aides_publiques (
    planete text not null,
    aide text not null,
    active boolean not null,
    taux_pct integer not null,
    plafond_tx bigint not null,
    modifie_le timestamptz not null default now(),
    primary key (planete, aide)
);
create table tresor_mouvements (
    id bigserial primary key,
    planete text not null,
    tx bigint not null,
    le timestamptz not null default now()
);
create index tresor_mouvements_planete_le on tresor_mouvements (planete, le);
