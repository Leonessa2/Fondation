-- Les annonces du Comptoir (D645) : des objets à prix fixe entre colons de la même planète. L'objet a
-- quitté l'Entrepôt du vendeur ; le premier qui achète l'emporte (la ligne est supprimée).
create table comptoir_annonces (
    id uuid primary key default gen_random_uuid(),
    planete text not null,
    base_id uuid not null references bases(id) on delete cascade,
    objet text not null,
    quantite double precision not null,
    prix_tx bigint not null,
    cree_le timestamptz not null default now()
);
create index comptoir_annonces_planete on comptoir_annonces (planete, cree_le);
