-- D1422 (Preda, 21/12) : à la clôture de chaque semaine de la guerre des drapeaux, le Trésor public de chaque planète
-- reçoit une somme selon son rang. Une ligne par planète et par semaine : jamais versée deux fois.
create table gains_drapeaux (
  semaine bigint not null,
  planete text not null,
  tx bigint not null,
  verse_le timestamptz not null default now(),
  primary key (semaine, planete)
);
