-- Les photos quotidiennes des classements de la Capitale (D803) : la valeur de chaque base dans chaque
-- classement, prise une fois par jour (temps universel) par la boucle horaire du serveur. La colonne
-- « 7 J » compare le rang du moment à celui de la photo d'il y a sept jours ; au-delà de huit jours,
-- elles partent.
create table classements_jour (
    jour date not null,
    sorte text not null,
    base_id uuid not null references bases(id) on delete cascade,
    valeur double precision not null,
    primary key (jour, sorte, base_id)
);
