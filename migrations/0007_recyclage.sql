-- Le stock d'occasion du Centre de recyclage (D646), par planète : ce que les colons lui ont cédé,
-- que les autres peuvent racheter.
create table recyclage_stock (
    planete text not null,
    objet text not null,
    quantite double precision not null,
    primary key (planete, objet)
);
