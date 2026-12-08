-- Le stock d'exotique étranger de chaque Métropole (D287) : chaque vente d'un exotique venu d'une autre planète
-- l'augmente ; la Métropole en écoule 5 % par heure (le moteur le calcule à partir de `kg` à l'heure du jeu `le`).
-- Le cours de rachat suit ce stock : 7,5 × 10 t / (10 t + stock) TX/kg, jamais sous 1,5.
create table stocks_exotiques (
    ville text not null,
    exotique text not null,
    kg double precision not null,
    le bigint not null,
    primary key (ville, exotique)
);
