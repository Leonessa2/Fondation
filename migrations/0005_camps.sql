-- Les camps de marché noir dénoncés à la Capitale (D638) : le premier qui dénonce touche la prime ;
-- la flotte de la Capitale part à `depart` (heure du jeu) et arrive au camp raid_s plus tard.
create table camps_denonces (
    planete text not null,
    id text not null,
    base_id uuid not null references bases(id) on delete cascade,
    depart bigint not null,
    cree_le timestamptz not null default now(),
    primary key (planete, id)
);
