-- D1444 : signaler un message du tchat ; les alertes envoyées sur les appareils des joueurs.

-- Le texte est recopié : le tchat s'efface après sept jours.
create table signalements (
    id bigserial primary key,
    auteur uuid not null references comptes (id) on delete cascade,
    vise uuid not null references comptes (id) on delete cascade,
    message bigint not null,
    planete text not null,
    texte text not null,
    envoye_le timestamptz not null,
    signale_le timestamptz not null default now(),
    classe_le timestamptz,
    unique (auteur, message)
);
create index signalements_ouverts on signalements (signale_le desc) where classe_le is null;

-- La clé du serveur auprès des services d'envoi des navigateurs (une seule, tirée au premier besoin).
create table alertes_cle (
    id smallint primary key default 1 check (id = 1),
    pkcs8 bytea not null
);

-- Un appareil où le joueur a demandé les alertes. Il se déconnecte : sa session part, l'abonnement avec elle.
create table alertes_appareils (
    adresse text primary key,
    session bytea not null references sessions (jeton_hash) on delete cascade,
    compte_id uuid not null references comptes (id) on delete cascade,
    cree_le timestamptz not null default now()
);
create index alertes_appareils_compte on alertes_appareils (compte_id);

-- Ce qui a déjà été annoncé, une fois par événement.
create table alertes_envoyees (
    compte_id uuid not null references comptes (id) on delete cascade,
    cle text not null,
    genre text not null,
    -- L'attaque : son heure d'arrivée, à l'heure réelle. La flotte : son numéro (à partir de 1).
    valeur bigint not null,
    cree_le timestamptz not null default now(),
    primary key (compte_id, cle)
);
