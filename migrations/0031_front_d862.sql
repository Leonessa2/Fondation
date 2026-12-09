-- D862 : le front corrigé par Jonathan. Un bastion tombé est infecté, puis nettoyé par une flotte armée ; le
-- dépôt au Superviseur coûte l'acheminement ; une flotte d'une autre planète peut attaquer un bastion (comme un
-- Superviseur, D817 : la ligne de sabotage porte alors le bastion, et superviseur = -1).
alter table bastions add column nettoye_le bigint;
alter table bastion_livraisons add column nettoyage boolean not null default false;
alter table bastion_livraisons add column acheminement_tx bigint not null default 0;
alter table sabotages add column bastion integer;
alter table sabotages add column applique boolean not null default false;
create index sabotages_bastions on sabotages (planete, arrivee_le) where bastion is not null and not applique;
