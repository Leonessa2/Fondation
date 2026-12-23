-- D1549 (Preda, 22/12) : à la place de la guerre des drapeaux, une épreuve par ligue et par semaine. Les étoiles qu'un colon a
-- gagnées à l'épreuve de sa ligue cette semaine-là ; celles des meilleurs comptent pour sa planète. Les tables `drapeaux` et
-- `gains_drapeaux` restent : la seconde garde ce que le Trésor de chaque planète a reçu à chaque clôture, avant et après.
create table etoiles_ligue (
  semaine bigint not null,
  base uuid not null references bases(id) on delete cascade,
  planete text not null,
  ligue text not null,
  etoiles integer not null,
  gagnees_le timestamptz not null default now(),
  primary key (semaine, base)
);
create index etoiles_ligue_planete on etoiles_ligue (semaine, planete, ligue);
