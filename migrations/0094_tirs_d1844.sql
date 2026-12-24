-- D1844, D1845 : les salves de missiles en vol. Elles partent du Lance-missiles d'une colonie, prennent un de ses emplacements
-- de flotte et frappent à leur arrivée. cible = 'base:<id>' (sur : 'bouclier' ou 'renforts'), 'couvee:<rang>', une structure de
-- l'État ('superviseur:1', 'infra:x'…), et pour la courte distance 'tir:<id>', 'raid:<clé>' ou 'horde:<id>'. Les heures sont
-- réelles (secondes) ; avant entree, la salve n'est pas sur la planète (hyperespace, ou sa rampe).
create table tirs (
    id bigserial primary key,
    tireur uuid not null references bases (id) on delete cascade,
    courte boolean not null,
    planete text not null,
    cible text not null,
    nom text not null,
    sur text,
    generation smallint not null,
    nombre integer not null,
    depuis_x double precision not null,
    depuis_y double precision not null,
    x double precision not null,
    y double precision not null,
    depart bigint not null,
    entree bigint not null,
    arrivee bigint not null,
    resolu boolean not null default false
);
create index tirs_en_vol on tirs (arrivee) where not resolu;
create index tirs_du_tireur on tirs (tireur);
