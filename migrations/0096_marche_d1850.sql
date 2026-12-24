-- D1850 (Preda, 24/12 : « développer le Trader avec la Bourse, les actions des entreprises de la Métropole, des cours qui
-- fluctuent légèrement d'une planète à l'autre, ainsi que des monnaies différentes ») : le marché, commun à tous.

-- Une seule ligne : l'état complet (secret : il dit ce que les nouvelles vont encore faire), et ce que les bases en voient,
-- tout prêt : `vu` pour celles qui ont une Bourse, `monnaies` pour les autres.
create table marche (
    seule    boolean primary key default true check (seule),
    cloche   bigint not null,
    etat     jsonb  not null,
    vu       jsonb  not null,
    monnaies jsonb  not null
);

-- Les cotations de chaque cloche, pour les courbes (31 jours gardés).
create table cotations (
    cloche bigint primary key,
    cotes  jsonb  not null
);

-- Les nouvelles des compagnies (une semaine gardée).
create table nouvelles_bourse (
    id        bigserial primary key,
    le        bigint  not null,
    planete   text    not null,
    compagnie text    not null,
    hausse    boolean not null,
    forte     boolean not null,
    sujet     text    not null
);
create index nouvelles_bourse_le on nouvelles_bourse (le desc);
