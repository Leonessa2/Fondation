-- D1179 : les ordres de chaque camp d'une planète (Esprit zerg, Gouvernement terran), posés par un stratège à côté du
-- jeu. Un seul ordre en vigueur par camp ; expiré, les règles d'avant jouent. Le bulletin du Gouvernement paraît
-- au Canal Radio quand l'ordre est posé (table nouvelles, genre « bulletin »).
create table ordres_camps (
    planete text not null,
    camp text not null check (camp in ('esprit', 'gouvernement')),
    ordres jsonb not null,
    donne_le bigint not null,
    expire_le bigint not null,
    primary key (planete, camp)
);

-- L'historique des ordres, pour les relire (les 30 derniers jours suffisent).
create table ordres_camps_historique (
    id bigserial primary key,
    planete text not null,
    camp text not null,
    ordres jsonb not null,
    corrections jsonb not null,
    donne_le bigint not null,
    expire_le bigint not null
);
create index ordres_camps_historique_planete on ordres_camps_historique (planete, donne_le desc);
