-- D2055 : repérer les comptes liés et les échanges suspects. L'adresse et le navigateur ne sont jamais gardés en clair, seulement
-- leur empreinte salée, trente jours au plus.
create table sel_traces (
    un boolean primary key default true check (un),
    sel text not null
);
create table traces_connexion (
    compte_id uuid not null references comptes (id) on delete cascade,
    adresse bytea not null,
    appareil bytea not null,
    vue_le timestamptz not null default now(),
    primary key (compte_id, adresse, appareil)
);
create index traces_adresse on traces_connexion (adresse);
create index traces_vue on traces_connexion (vue_le);

-- Ce qui passe d'un colon à un autre : la valeur de ce qui part, et ce qui revient en échange (TX).
create table echanges (
    id bigserial primary key,
    de uuid not null references comptes (id) on delete cascade,
    vers uuid not null references comptes (id) on delete cascade,
    canal text not null,
    objet text not null default '',
    quantite double precision not null default 0,
    valeur_tx double precision not null,
    contre_tx double precision not null,
    fait_le timestamptz not null default now()
);
create index echanges_de on echanges (de, fait_le);
create index echanges_vers on echanges (vers, fait_le);
create index echanges_le on echanges (fait_le);

-- Deux comptes déjà regardés (une famille, une école) : la paire se tait trente jours. `a` est le plus petit des deux.
create table paires_vues (
    a uuid not null references comptes (id) on delete cascade,
    b uuid not null references comptes (id) on delete cascade,
    vue_le timestamptz not null default now(),
    primary key (a, b)
);

-- D2056 : jouer comme un joueur pour le débloquer, une heure au plus, par-dessus la session de l'administrateur.
create table acces_depannage (
    jeton_hash bytea primary key,
    compte_id uuid not null references comptes (id) on delete cascade,
    par uuid not null references comptes (id) on delete cascade,
    expire_le timestamptz not null
);
