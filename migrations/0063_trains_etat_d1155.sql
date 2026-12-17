-- D1155 (lot T2, PLAN-ECONOMIE-TERRAN § 3.3) : les trains d'État remplacent les lots virtuels de D864. Le réseau d'une
-- planète (sa flotte de trains, ses envois en gare, à la Capitale ou à bord, la production de la Capitale) est tenu en
-- jsonb comme l'était `logistique` ; au premier passage, le serveur y reprend les lots en route de `logistique`.
create table etat_trains (
  planete text primary key,
  etat jsonb not null
);

-- Les stocks de l'État hors des gares et des trains : la Capitale (`capitale`), la part de l'État de chaque mine
-- (`mine:<id>`, au-delà de la réserve des colons). Le registre (`etat_registre`) doit en refaire chaque quantité.
create table etat_stocks (
  planete text not null,
  lieu text not null,
  objet text not null,
  quantite double precision not null,
  primary key (planete, lieu, objet)
);
