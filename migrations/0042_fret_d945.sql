-- La bourse de fret (D945) : les envois d'un colon à un autre de la même planète. La marchandise a quitté
-- l'Entrepôt de l'expéditeur, le prix offert est payé d'avance. Un Logistic le prend (transporteur, arrivée), ou les
-- Superviseurs le finissent passé le délai (par_etat). Arrivé, il attend à la gare du destinataire ; la ligne est
-- supprimée quand il le fait chercher. Les instants sont l'heure du jeu de la base qui agit (secondes).
create table fret_envois (
    id uuid primary key default gen_random_uuid(),
    planete text not null,
    expediteur uuid not null references bases(id) on delete cascade,
    destinataire uuid not null references bases(id) on delete cascade,
    objet text not null,
    quantite double precision not null,
    poids_kg double precision not null,
    prix_tx bigint not null,
    cree_le bigint not null,
    limite bigint not null,
    gare_depart text not null,
    gare_arrivee text not null,
    transporteur uuid references bases(id) on delete set null,
    arrivee bigint,
    par_etat boolean not null default false
);
create index fret_envois_planete on fret_envois (planete, limite);
create index fret_envois_destinataire on fret_envois (destinataire);
