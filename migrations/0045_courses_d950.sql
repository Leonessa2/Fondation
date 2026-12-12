-- D950 (cadre D948) : les courses. L'expéditeur porte son colis à la gare la plus proche (un cargo de son Quai) et
-- paie d'avance selon l'urgence. À la gare, la course attend un Logistic (ou celui à qui elle est réservée) le temps
-- de l'urgence ; sinon, ou si l'expéditeur l'a confiée directement au service public, les Superviseurs la portent.
-- Arrivé, le colis attend à la gare d'arrivée que quelqu'un qui en a le droit le fasse chercher ; au bout du délai,
-- il part à la seconde main de la Métropole. Une course ne s'efface jamais. Les instants sont l'heure du jeu de la
-- base qui agit (secondes).
alter table colis drop constraint colis_etat_check;
alter table colis add constraint colis_etat_check
    check (etat in ('pret', 'vers_gare', 'en_course', 'en_gare', 'livre', 'deballe', 'perdu', 'seconde_main'));

create table courses (
    id                 uuid primary key default gen_random_uuid(),
    colis              uuid not null unique references colis (id),
    planete            text not null,
    expediteur         uuid references bases (id) on delete set null,
    urgence            text not null,
    prix_tx            bigint not null check (prix_tx >= 0),
    gare_depart        text not null,
    gare_arrivee       text not null,
    -- Qui peut retirer : l'expéditeur, un colon, toute la planète, une ligue.
    retrait            text not null check (retrait in ('moi', 'colon', 'planete', 'ligue')),
    retrait_colon      uuid references bases (id) on delete set null,
    retrait_ligue      text,
    -- Réservée à un Logistic précis, ou confiée directement au service public.
    reserve_a          uuid references bases (id) on delete set null,
    service_public     boolean not null default false,
    etat               text not null
        check (etat in ('depot', 'ouverte', 'prise', 'public', 'arrivee', 'annulee', 'retiree', 'seconde_main')),
    depose_le          bigint not null,
    limite_prise       bigint,
    transporteur       uuid references bases (id) on delete set null,
    charge_le          bigint,
    limite_livraison   bigint,
    arrivee            bigint,
    limite_retrait     bigint,
    retire_par         uuid references bases (id) on delete set null,
    -- Le Logistic qui l'a livrée dans les règles est payé à sa prochaine action.
    paye               boolean not null default false,
    cree_le            timestamptz not null default now()
);
create index courses_planete_etat on courses (planete, etat);
create index courses_expediteur on courses (expediteur);
create index courses_transporteur on courses (transporteur) where not paye;

create trigger courses_pas_effacer before delete on courses for each row execute function colis_garde();

-- Toute écriture qui change quoi que ce soit au colis est inscrite (avant, deux changements de « qui peut retirer »
-- dans la même seconde n'en laissaient qu'un).
create or replace function colis_journal() returns trigger language plpgsql as $$
begin
    if tg_op = 'UPDATE' and new is not distinct from old then
        return null;
    end if;
    insert into colis_historique (colis, instant, evenement, etat, lieu, acteur, detail)
    values (new.id, new.maj_le, new.evenement, new.etat, new.lieu, new.acteur, new.detail);
    return null;
end $$;
