-- D1550 (Preda, 22/12 : « l'épreuve de ligue ne doit pas remplacer la guerre des drapeaux, elle doit être en plus ») : ce que le
-- Trésor de chaque planète a reçu pour les étoiles de ses colons (`etoiles_ligue`), à chaque clôture. `gains_drapeaux` ne garde
-- que la guerre des drapeaux.
create table gains_epreuves (
  semaine bigint not null,
  planete text not null,
  tx bigint not null,
  verse_le timestamptz not null default now(),
  primary key (semaine, planete)
);
