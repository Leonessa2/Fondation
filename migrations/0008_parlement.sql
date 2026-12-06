-- Le Parlement de chaque planète (D649) : les votes de la session (une par semaine), les lois en vigueur,
-- les sessions déjà promulguées, et le Trésor public (les taxes votées réellement encaissées).
create table parlement_votes (
    planete text not null,
    session bigint not null,
    loi text not null,
    base_id uuid not null references bases(id) on delete cascade,
    choix integer not null,
    modifie_le timestamptz not null default now(),
    primary key (planete, session, loi, base_id)
);
create table parlement_lois (
    planete text not null,
    loi text not null,
    choix integer not null,
    session bigint not null,
    primary key (planete, loi)
);
create table parlement_sessions (
    planete text not null,
    session bigint not null,
    actifs integer not null,
    promulguee_le timestamptz not null default now(),
    primary key (planete, session)
);
create table tresor (
    planete text primary key,
    tx bigint not null default 0
);
