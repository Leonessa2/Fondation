-- D1302 : la gestion d'une couvée par un compte admin (ou les ordres de l'Esprit) : retenir ses hordes, leur cible, leur
-- voie, et son gérant ; vide : l'automatique.
alter table couvees add column gestion jsonb not null default '{}'::jsonb;
