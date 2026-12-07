-- La couverture d'un allié (D689, D60, BIBLE §11.3) : une flotte d'un colon part chez un autre colon
-- de sa planète et défend sa base si un pillard la raide. La ligne dit où chercher les renforts d'une
-- base au moment du raid ; l'état de la flotte (en route, en poste, partie ailleurs) fait foi.
create table couvertures (
    couvreur uuid not null references bases (id) on delete cascade,
    flotte   integer not null,
    cible    uuid not null references bases (id) on delete cascade,
    primary key (couvreur, flotte)
);
create index couvertures_par_cible on couvertures (cible);
