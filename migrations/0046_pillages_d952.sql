-- D952 (cadre D948) : le pillage des trains par les autres planètes. Une flotte en escale part couper la route du train
-- d'une course ; le combat se joue au départ (le train ne change plus en route). Si la motrice tombe, la course est
-- pillée à l'heure de la rencontre : l'expéditeur perd son colis sans remboursement, le Logistic n'est pas payé, le
-- voleur emporte ce qui tient dans sa soute. Chaque attaque est gardée, pillée ou repoussée ; rien ne s'efface.
alter table colis drop constraint colis_etat_check;
alter table colis add constraint colis_etat_check
    check (etat in ('pret', 'vers_gare', 'en_course', 'en_gare', 'livre', 'deballe', 'perdu', 'seconde_main', 'pille'));

alter table courses drop constraint courses_etat_check;
alter table courses add constraint courses_etat_check
    check (etat in ('depot', 'ouverte', 'prise', 'public', 'arrivee', 'annulee', 'retiree', 'seconde_main', 'pillee'));
-- La rencontre où la motrice tombe, et la base du voleur.
alter table courses add column pille_le bigint;
alter table courses add column pille_par uuid references bases (id) on delete set null;

create table pillages (
    id          bigserial primary key,
    course      uuid not null references courses (id),
    attaquant   uuid references bases (id) on delete set null,
    flotte      integer not null,
    logistic    uuid references bases (id) on delete set null,
    depart      bigint not null,
    rencontre   bigint not null,
    pille       boolean not null,
    -- Le poids emporté (kg), quand la motrice tombe.
    butin_kg    double precision not null default 0,
    cree_le     timestamptz not null default now()
);
create index pillages_course on pillages (course);
create trigger pillages_pas_effacer before delete on pillages for each row execute function colis_garde();
create trigger pillages_pas_changer before update on pillages for each row execute function colis_garde();
