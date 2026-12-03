-- Jalon J2 : la base (l'Avant-poste) de chaque joueur.
--
-- L'état de la base est UN document (D516) : c'est exactement ce que le moteur de règles lit,
-- fait avancer dans le temps et réécrit. Une action du joueur = une transaction qui verrouille
-- cette ligne, applique l'action, enregistre le nouveau document.
-- La date du dernier calcul est dans le document (« calcule_le »).

create table bases (
    id         uuid primary key default gen_random_uuid(),
    -- Une seule base par joueur dans la première version.
    compte_id  uuid not null references comptes (id) on delete cascade,
    planete    text not null default 'teide',
    nom        text not null,
    etat       jsonb not null,
    -- Points du classement, recalculés par le moteur à chaque action.
    points     bigint not null default 0,
    cree_le    timestamptz not null default now(),
    modifie_le timestamptz not null default now()
);
create unique index bases_compte_unique on bases (compte_id);
create index bases_points on bases (points desc);
