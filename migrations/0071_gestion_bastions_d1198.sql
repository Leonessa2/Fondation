-- D1198 : la gestion d'un bastion par un compte admin (ou les ordres du Gouvernement) : son Dépôt (tourelles, robots,
-- escouades pas installés) et son gérant ; vide : l'automatique.
alter table bastions add column gestion jsonb not null default '{}'::jsonb;
