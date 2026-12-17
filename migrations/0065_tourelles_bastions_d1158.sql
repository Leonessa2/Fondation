-- D1158 (lot T4) : les tourelles de garnison d'un bastion sont un stock, livré par les trains de la Capitale et perdu
-- quand il tombe. Vide (null) : sa garnison entière, ce qu'avaient les bastions jusqu'ici (dotation initiale).
alter table bastions add column tourelles double precision;
