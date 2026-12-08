-- Les feux de la Tempête solaire éteints par les colons (D827) : un feu, ou un brasier entier (« foyer »),
-- éteint pour toute la planète à l'heure du jeu `eteint_le` (secondes). Le premier qui l'éteint compte.
create table feux_eteints (
    planete text not null,
    foyer text not null,
    eteint_le bigint not null,
    base_id uuid references bases (id) on delete set null,
    cree_le timestamptz not null default now(),
    primary key (planete, foyer)
);
