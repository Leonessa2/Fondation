-- D947 : un envoi de la bourse de fret peut aller à un bastion (pas de destinataire : le rang du bastion). Quand un
-- train le prend, ou que les Superviseurs le finissent, la livraison au bastion est inscrite d'office ; sa prime et
-- son civisme sont dus à l'expéditeur, versés à son prochain passage (a_payer).
alter table fret_envois alter column destinataire drop not null;
alter table fret_envois add column bastion integer;
alter table bastion_livraisons add column a_payer boolean not null default false;
create index bastion_livraisons_a_payer on bastion_livraisons (compte_id) where a_payer;
