-- D958 (D955, Jonathan, 14/12) : les trains de la Capitale (les lots de l'acheminement, D864) se pillent aussi. Un
-- pillage vise une course d'un Logistic, ou un lot de la Capitale (son numéro dans l'acheminement de la planète).
alter table pillages alter column course drop not null;
alter table pillages add column lot bigint;
alter table pillages add column planete text;
-- Les pillages ne se changent pas : le garde est levé le temps de remplir la planète des anciens.
alter table pillages disable trigger pillages_pas_changer;
update pillages p set planete = c.planete from courses c where c.id = p.course and p.planete is null;
alter table pillages enable trigger pillages_pas_changer;
alter table pillages add constraint pillages_cible check ((course is null) <> (lot is null));
