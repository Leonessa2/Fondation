-- D1447 : l'assurance des prêts de Traders. L'emprunteur devenu inactif (colonie abandonnée), le Trésor de la planète
-- rend au Trader le capital qui manque (`assure_tx`), et reçoit ce que l'emprunteur rembourse ensuite (`repris_tx`).
alter table prets_traders add column assure_tx bigint not null default 0;
alter table prets_traders add column repris_tx bigint not null default 0;
