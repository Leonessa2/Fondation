-- D2032 (Preda, 29/12) : les missions d'extermination des Superviseurs contre les petits groupes de l'Essaim (cible
-- `maraude:<couvée>` dans `hordes`). Une ligne par groupe, une seule fois : il peut entrer et sortir du champ de plusieurs
-- Superviseurs sans que la mission revienne. La prime est mise de côté par le Trésor à la création, et lui revient si
-- personne ne prend la mission (`expire_le`) ou si le groupe rentre chez lui.
create table exterminations (
  horde bigint primary key references hordes(id) on delete cascade,
  planete text not null,
  superviseur int not null,
  prime_tx bigint not null,
  expire_le bigint not null,
  prise_par uuid references bases(id) on delete set null,
  issue text check (issue in ('faite', 'expiree', 'perdue')),
  a_payer boolean not null default false
);
create index exterminations_ouvertes on exterminations (planete) where issue is null;
create index exterminations_a_payer on exterminations (prise_par) where a_payer;
