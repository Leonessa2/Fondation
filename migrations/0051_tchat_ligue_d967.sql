-- D967 : le Canal Radio a une fréquence par ligue, commune à toutes les planètes : un message de ligue porte sa ligue
-- (raider, trader, worker, support, logistic) ; ceux de la planète n'en ont pas.
alter table tchat add column ligue text;
create index tchat_ligue on tchat (ligue, id desc) where ligue is not null;
