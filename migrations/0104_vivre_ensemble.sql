-- D2049 : modérer, même en production. Un colon peut être privé de parole ou suspendu jusqu'à une date ; chaque geste
-- laisse sa trace.
alter table comptes add column muet_jusqu_a timestamptz;
alter table comptes add column suspendu_jusqu_a timestamptz;

create table moderation (
    id bigserial primary key,
    compte_id uuid not null references comptes (id) on delete cascade,
    par uuid references comptes (id) on delete set null,
    geste text not null,
    detail text not null default '',
    fait_le timestamptz not null default now()
);
create index moderation_compte on moderation (compte_id, fait_le desc);

-- D2051 : un message privé est un message du tchat adressé à une seule base : il se signale et s'efface comme les autres.
alter table tchat add column pour uuid references bases (id) on delete cascade;
create index tchat_prive on tchat (pour, id desc) where pour is not null;

-- D2053 : les saisons des classements : ce que chaque base valait au début de la saison (quatre semaines), et les trois
-- premiers de chaque saison finie. Un compte supprimé en sort.
create table classements_saison (
    saison bigint not null,
    sorte text not null,
    base_id uuid not null references bases (id) on delete cascade,
    depart double precision not null,
    primary key (saison, sorte, base_id)
);
create table palmares (
    saison bigint not null,
    sorte text not null,
    rang integer not null,
    base_id uuid not null references bases (id) on delete cascade,
    valeur double precision not null,
    primary key (saison, sorte, base_id)
);
