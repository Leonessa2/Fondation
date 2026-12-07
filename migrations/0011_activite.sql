-- Les événements à ramasser de chaque planète (D652) : pour chaque période, le nombre fixé par le serveur
-- à la première lecture, selon les colons actifs et ce qui attendait encore d'être ramassé. Une fois fixé,
-- il ne bouge plus : tous les colons voient les mêmes événements.
create table activite_evenements (
    planete text not null,
    periode bigint not null,
    nombre integer not null,
    cree_le timestamptz not null default now(),
    primary key (planete, periode)
);
