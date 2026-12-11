-- D896 : les hordes de l'Essaim en marche. Chaque couvée produit une horde (sortie_le : sa dernière sortie) ; le
-- serveur la lance vers un bastion actif qui l'attire, ou vers la base d'un colon des environs, et la tient pour toute
-- la planète. cible = 'bastion:<rang>' ou 'base:<compte_id>' ; remise = donnée à la base visée comme sa vague ;
-- appliquee = ses dégâts comptés sur le bastion.
alter table couvees add column if not exists sortie_le bigint;

create table if not exists hordes (
    id bigserial primary key,
    planete text not null,
    ruche integer not null,
    cible text not null,
    aerienne boolean not null,
    unites jsonb not null,
    chemin jsonb not null,
    depart bigint not null,
    arrivee bigint not null,
    remise boolean not null default false,
    appliquee boolean not null default false
);
create index if not exists hordes_planete on hordes (planete, arrivee);
