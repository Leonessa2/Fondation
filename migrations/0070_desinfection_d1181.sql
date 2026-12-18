-- D1181 (Q-K275) : l'infection d'une structure d'État infestée se réduit par morceaux ; ce qu'il en reste (points, de 0 à
-- 100 ; pas de ligne : intacte) et la part que chaque colon en a enlevée, pour partager la prime du Trésor quand elle est
-- désinfectée. La prime réglée est versée à la prochaine action du colon (a_payer).
create table infections_structures (
    planete text not null,
    structure text not null,
    reste_pct double precision not null,
    primary key (planete, structure)
);

create table desinfection_parts (
    id bigserial primary key,
    planete text not null,
    structure text not null,
    compte_id uuid not null,
    enleve_pct double precision not null,
    regle boolean not null default false,
    part_pct double precision not null default 0,
    prime_tx bigint not null default 0,
    a_payer boolean not null default false,
    cree_le timestamptz not null default now()
);
create index desinfection_parts_structure on desinfection_parts (planete, structure) where not regle;
create index desinfection_parts_a_payer on desinfection_parts (compte_id) where a_payer;
