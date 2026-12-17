-- D1168 : les robots ouvriers du Chantier de chaque bastion (D1167), livrés par les lots de la Capitale ; null : ceux de
-- départ (robots_depart).
alter table bastions add column robots integer;
