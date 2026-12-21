-- D1427 : un projet de région financé demande 24 h réelles de travaux avant de prendre effet : la fin des travaux, en
-- secondes réelles (epoch). Passée, le niveau compte comme gagné (la vue ci-dessous) sans rien réécrire.
alter table chantiers add column travaux_fin bigint;

create view chantiers_a_jour as
select planete, id,
       niveau + case when travaux_fin <= extract(epoch from now()) then 1 else 0 end as niveau,
       tx, quantite, actif_jusqu_a,
       case when travaux_fin > extract(epoch from now()) then travaux_fin end as travaux_fin
from chantiers;
