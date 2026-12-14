-- D1101 : TeideMillion, la loterie de la planète au Tiki Bar. Les tickets de chaque semaine (temps réel), les tirages
-- enregistrés une fois (numéros, cagnotte, report, gagnants par rang) et les gains, versés au gagnant à son prochain
-- geste.
create table loterie_tickets (
  id bigserial primary key,
  planete text not null,
  semaine bigint not null,
  base_id uuid not null references bases (id) on delete cascade,
  numeros smallint[] not null,
  cree_le timestamptz not null default now()
);
create index loterie_tickets_planete_semaine on loterie_tickets (planete, semaine);
create index loterie_tickets_base on loterie_tickets (base_id, semaine);

create table loterie_tirages (
  planete text not null,
  semaine bigint not null,
  numeros smallint[] not null,
  cagnotte_tx bigint not null,
  report_tx bigint not null,
  gagnants integer[] not null,
  gain_par_rang bigint[] not null,
  premiers text[] not null,
  tire_le timestamptz not null default now(),
  primary key (planete, semaine)
);

create table loterie_gains (
  id bigserial primary key,
  ticket bigint not null references loterie_tickets (id) on delete cascade,
  base_id uuid not null references bases (id) on delete cascade,
  planete text not null,
  semaine bigint not null,
  rang smallint not null,
  tx bigint not null,
  paye boolean not null default false
);
create index loterie_gains_base on loterie_gains (base_id) where not paye;
