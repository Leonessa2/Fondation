-- Jalon J1 : comptes des joueurs, sessions de connexion, liens envoyés par mail.
-- Les jetons (session, confirmation, mot de passe) ne sont jamais stockés en clair :
-- seule leur empreinte SHA-256 est en base.

create table comptes (
    id                uuid primary key default gen_random_uuid(),
    -- Toujours en minuscules (le serveur normalise avant d'écrire).
    email             text not null,
    pseudo            text not null,
    -- Empreinte argon2 du mot de passe (jamais le mot de passe lui-même).
    mdp_hash          text not null,
    -- Vide tant que le joueur n'a pas cliqué le lien du mail de confirmation.
    email_confirme_le timestamptz,
    cree_le           timestamptz not null default now(),
    constraint comptes_email_minuscule check (email = lower(email))
);
create unique index comptes_email_unique on comptes (email);
-- Deux pseudos qui ne diffèrent que par les majuscules sont le même pseudo.
create unique index comptes_pseudo_unique on comptes (lower(pseudo));

create table sessions (
    jeton_hash bytea primary key,
    compte_id  uuid not null references comptes (id) on delete cascade,
    cree_le    timestamptz not null default now(),
    expire_le  timestamptz not null
);
create index sessions_compte on sessions (compte_id);
create index sessions_expire on sessions (expire_le);

create table jetons_email (
    jeton_hash bytea primary key,
    compte_id  uuid not null references comptes (id) on delete cascade,
    usage      text not null check (usage in ('confirmation', 'mot_de_passe')),
    cree_le    timestamptz not null default now(),
    expire_le  timestamptz not null,
    -- Rempli au premier usage : un lien ne sert qu'une fois.
    utilise_le timestamptz
);
create index jetons_email_compte on jetons_email (compte_id);
create index jetons_email_expire on jetons_email (expire_le);
