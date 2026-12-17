-- D1160 (lot T6) : un Superviseur se répare en posant les plaques de sa gare ; chaque soin (points d'état réparés, à
-- son instant) est gardé comme ses coups, pour que son état se recalcule partout de la même façon.
create table soins_structures (
    id        bigserial primary key,
    planete   text not null,
    structure integer not null,
    instant   bigint not null,
    pct       double precision not null
);
create index soins_structures_planete on soins_structures (planete, instant);
