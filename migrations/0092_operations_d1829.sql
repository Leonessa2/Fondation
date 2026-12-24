-- D1829 (Preda, 24/12) : l'opération de la semaine, commune aux ligues. Une ligne par planète qui attaque : la planète visée, le
-- Superviseur désigné, les points d'état à lui ôter. `reussie` : nulle tant que rien n'est joué ; vraie dès l'objectif atteint,
-- fausse à la clôture sinon ; `tx` : ce que le Trésor de la planète qui l'emporte a reçu.
create table operations (
  semaine bigint not null,
  planete text not null,
  visee text not null,
  cible text not null,
  objectif double precision not null,
  reussie boolean,
  tx bigint not null default 0,
  primary key (semaine, planete)
);

-- Chaque geste qui compte : des points d'état ôtés à la cible, ôtés à ceux qui l'attaquent, réparés sur une flotte engagée, ou des
-- missiles contre-mesure chargés. `contre` : l'adversaire ou le colon aidé. Un compte supprimé laisse le geste, sans son auteur.
create table gestes_operation (
  id bigint generated always as identity primary key,
  semaine bigint not null,
  planete text not null,
  base uuid references bases(id) on delete set null,
  camp text not null check (camp in ('attaque', 'defense')),
  geste text not null,
  valeur double precision not null,
  points double precision not null,
  contre text,
  fait_le timestamptz not null default now(),
  foreign key (semaine, planete) references operations (semaine, planete) on delete cascade
);
create index gestes_operation_semaine on gestes_operation (semaine, planete, fait_le desc);
create index gestes_operation_colon on gestes_operation (base, semaine);
