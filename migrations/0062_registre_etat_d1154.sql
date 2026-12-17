-- D1154 : le registre de l'économie de l'État (PLAN-ECONOMIE-TERRAN § 3.1). Chaque mouvement d'une matière de l'État y est
-- inscrit : de quel lieu, vers quel lieu, combien, pourquoi. On n'y efface jamais rien. Pour commencer : les mines d'État
-- (dotation de départ, extraction par leurs robots, achats des colons).
create table etat_registre (
  id bigserial primary key,
  planete text not null,
  instant bigint not null,
  objet text not null,
  quantite double precision not null,
  de text not null,
  vers text not null,
  cause text not null,
  reference text
);
create index etat_registre_planete on etat_registre (planete, instant);
create index etat_registre_vers on etat_registre (planete, vers, objet);
create index etat_registre_de on etat_registre (planete, de, objet);
