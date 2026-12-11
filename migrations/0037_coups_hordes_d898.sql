-- D898 : les points d'état qu'une horde a ôtés au bastion qu'elle visait (rien : pas encore arrivée, ou arrêtée
-- parce que sa couvée a été détruite avant).
alter table hordes add column if not exists degats double precision;
-- Les hordes déjà arrivées avant D898 n'ont pas gardé leurs dégâts : on les oublie (elles ne restent que 2 jours).
delete from hordes where appliquee and degats is null;
