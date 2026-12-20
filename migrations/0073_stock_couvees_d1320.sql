-- D1320 (lot L1 de l'économie de l'Essaim, ETUDE-ECONOMIES-CAMPS § 4.2) : le stock d'une couvée (biomasse, larves,
-- unités prêtes, survivantes en route et compteurs), tenu par le serveur. Absent : la couvée reçoit sa dotation au
-- prochain passage.
alter table couvees add column stock jsonb;
