-- D1865 (Preda, 25/12) : l'argent qu'un colon confie à un Trader de sa planète pour une semaine. L'argent n'est plus chez le
-- colon : il est ici jusqu'à la fin. Un seul placement par colon. Le Trader supprime son compte : la mise revient au colon.
create table placements (
    client uuid primary key references bases (id) on delete cascade,
    trader uuid references bases (id) on delete set null,
    trader_nom text not null,
    montant_tx bigint not null check (montant_tx > 0),
    -- Où en était la Bourse du Trader (moteur::placements::Point).
    resultat double precision not null,
    plafond double precision not null,
    place_le timestamptz not null default now(),
    fin timestamptz not null,
    check (client <> trader)
);
create index placements_trader on placements (trader);
create index placements_fin on placements (fin);

-- Un point par jour pour chaque Trader qui prend l'argent des colons : ce que sa Bourse a fait cette semaine.
create table placements_releves (
    trader uuid not null references bases (id) on delete cascade,
    jour date not null default current_date,
    resultat double precision not null,
    plafond double precision not null,
    primary key (trader, jour)
);

-- D1866 : celui qui attend un colis est prévenu une fois, quand il arrive en gare.
alter table courses add column prevenu boolean not null default false;
create index courses_a_prevenir on courses (id) where etat = 'arrivee' and not prevenu;
