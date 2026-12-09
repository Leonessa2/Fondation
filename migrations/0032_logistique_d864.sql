-- D864 : l'acheminement de chaque planète (lots de la Capitale et dépôts des colons, de Superviseur en Superviseur),
-- tenu par le moteur et gardé ici en JSON ; et le Superviseur où un colon a déposé sa livraison.
create table if not exists logistique (
    planete text primary key,
    etat jsonb not null
);

alter table bastion_livraisons add column if not exists superviseur integer;
