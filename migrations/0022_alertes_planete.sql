-- Les alertes des Superviseurs à toute la planète (D605, D809, Q-EXO4) : un pillard d'une autre planète en
-- route vers une colonie. Montrées sur la fréquence de la planète du Canal Radio, gardées 7 jours.
create table alertes_planete (
    id bigserial primary key,
    planete text not null,
    superviseur integer not null,
    pillard text not null,
    origine text not null,
    vehicules integer not null,
    cible_id uuid references bases(id) on delete cascade,
    cible text not null,
    arrivee_le timestamptz not null,
    envoye_le timestamptz not null default now()
);
create index alertes_planete_planete on alertes_planete (planete, id desc);
