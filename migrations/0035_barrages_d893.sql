-- D893 (D299, D1000) : les barrages endommagés d'une planète. Pendant ce temps, les trajets au sol roulent sur la
-- grille de rupture du barrage (le canal et les cours d'eau montent) ; il est comme neuf à la saison suivante.
create table if not exists barrages_rompus (
    planete text not null,
    barrage smallint not null,
    debut bigint not null,
    fin bigint not null,
    primary key (planete, barrage, debut)
);
