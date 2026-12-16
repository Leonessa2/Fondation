-- D1122 (Jonathan, 16/12, Q-K205 : « les joueurs peuvent mettre des flottes véhicule ou unité en support sur les
-- bastions ou autres bâtiments pour les protéger ») : une flotte d'un colon en soutien d'une structure de sa planète
-- (`bastion:N`, `superviseur:N`, `metropole:ID`, `capitale`). La ligne dit où chercher les défenseurs ; l'état de la
-- flotte (en route, sur place, partie ailleurs) fait foi.
create table soutiens (
    couvreur  uuid not null references bases (id) on delete cascade,
    flotte    integer not null,
    planete   text not null,
    structure text not null,
    primary key (couvreur, flotte)
);
create index soutiens_par_structure on soutiens (planete, structure);
-- Les flottes en soutien sur place au départ d'une attaque d'une autre planète : elles se battent à son arrivée.
alter table sabotages add column soutiens jsonb;
