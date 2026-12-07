-- L'état des Superviseurs (BIBLE §12.2, D817) : les sabotages d'une flotte venue d'une autre planète. L'état d'un
-- Superviseur se calcule à partir des coups reçus (il se répare avec le temps) ; un sabotage se règle pour
-- l'assaillant à sa visite suivante (sa flotte rentre à son escale).
create table sabotages (
    id          bigserial primary key,
    attaquant   uuid not null references bases (id) on delete cascade,
    flotte      integer not null,
    planete     text not null,
    superviseur integer not null,
    -- Heure du jeu de l'assaillant (secondes), et l'heure réelle de l'arrivée.
    arrivee     bigint not null,
    arrivee_le  timestamptz not null,
    degats      double precision not null,
    resolu      boolean not null default false
);
create index sabotages_par_planete on sabotages (planete, arrivee_le);
create index sabotages_en_attente on sabotages (attaquant) where not resolu;

-- PNN (Preda Network News, D817) : les nouvelles d'une planète, montrées sur sa fréquence du Canal Radio. Une
-- nouvelle peut être datée dans l'avenir (l'heure de l'attaque) : elle ne paraît qu'à cette heure.
create table nouvelles (
    id          bigserial primary key,
    planete     text not null,
    genre       text not null,
    pillard     text not null,
    origine     text not null,
    superviseur integer,
    cible       text,
    paru_le     timestamptz not null default now()
);
create index nouvelles_planete on nouvelles (planete, paru_le desc);
