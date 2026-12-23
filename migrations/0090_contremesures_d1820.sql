-- D1820 (Preda, 23/12) : les missiles contre-mesure que les colons posent sur les structures de l'État de leur planète
-- (`bastion:3`, `superviseur:1`, `metropole:x`, `capitale`, `infra:barrage_1`), par objet.
create table contremesures_etat (
    planete text not null,
    structure text not null,
    objet text not null,
    nombre double precision not null check (nombre >= 0),
    primary key (planete, structure, objet)
);
-- D1821 : celles que la structure tenait quand la flotte est partie l'attaquer (leurs générations), pour que le combat du
-- retour soit le même.
alter table sabotages add column contremesures jsonb;
