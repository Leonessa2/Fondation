-- D1166 (D1164) : ce qui arrive aux infrastructures de la carte en dehors des attaques des flottes (table sabotages) :
-- les hordes de l'Essaim arrivées (gardées : les hordes s'effacent au bout de deux jours), les soins avec les plaques de
-- la Capitale et les dons de plaques des colons. degats_pct suit le codage de moteur::superviseurs::Coup (un soin est
-- négatif, sous -1000).
create table coups_infrastructures (
    id             bigserial primary key,
    planete        text not null,
    infrastructure text not null,
    instant        bigint not null,
    degats_pct     double precision not null,
    origine        text not null,
    base_id        uuid references bases (id) on delete set null
);
create index coups_infrastructures_planete on coups_infrastructures (planete, instant);
create unique index coups_infrastructures_hordes on coups_infrastructures (origine) where origine like 'horde:%';
