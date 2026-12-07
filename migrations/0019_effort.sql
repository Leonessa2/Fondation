-- L'Effort de Guerre (BIBLE §13, D699) : les drapeaux de chaque semaine (du mardi au lundi). Chaque colon
-- Major reçoit le sien (colon = sa base, origine = sa planète). Un raid réussi en prend un : il passe au
-- détenteur, dans la soute de la flotte `flotte` jusqu'à ce qu'elle rentre à la base (flotte vide ensuite).
-- Les semaines closes restent : elles donnent les scores passés et les Flag Points.
create table drapeaux (
    semaine bigint not null,
    colon uuid not null references bases(id) on delete cascade,
    origine text not null,
    detenteur uuid not null references bases(id) on delete cascade,
    flotte integer,
    pris_le timestamptz,
    primary key (semaine, colon)
);
create index drapeaux_detenteur on drapeaux (detenteur, semaine);
