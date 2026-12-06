-- D636 : les butins des événements publics (crash, attaque de l'Essaim, pluie de météorites) sont les
-- mêmes pour tous les colons d'une planète ; le premier qui en ramasse un l'emporte. Cette table
-- retient lesquels sont pris. Les vieilles lignes sont effacées au fil des ramassages.
create table butins_pris (
    planete text        not null,
    id      text        not null,
    base_id uuid        not null references bases (id) on delete cascade,
    pris_le timestamptz not null default now(),
    primary key (planete, id)
);
