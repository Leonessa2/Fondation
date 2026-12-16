-- D1115 (16/12/2026) : les escouades de la Caserne d'un bastion mortes au combat, pas encore reformées.
alter table bastions add column escouades_perdues double precision not null default 0;
