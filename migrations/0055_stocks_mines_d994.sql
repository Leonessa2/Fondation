-- D994 : le stock des mines industrielles est partagé par la planète. On garde ce qui manque à chaque roche (kg) et
-- l'heure du jeu où on l'a compté ; il revient avec le temps.
create table stocks_mines (
  planete text not null,
  cle text not null,
  kg double precision not null,
  le bigint not null,
  primary key (planete, cle)
);
