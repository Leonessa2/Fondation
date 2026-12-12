-- D949 (D948) : les colis. Un colon achète un paquet et y met ce qu'il veut de son Entrepôt ; seul son propriétaire
-- connaît le contenu. Un colis n'est jamais effacé, et chacun de ses changements est inscrit dans son historique par
-- la base de données elle-même (déclencheur) : aucun chemin du code ne peut le déplacer sans laisser de trace.
-- Les instants sont l'heure du jeu de la base qui agit (secondes).
create table colis (
    id           uuid primary key default gen_random_uuid(),
    planete      text not null,
    proprietaire uuid references bases (id) on delete set null,
    contenu      jsonb not null,
    poids_kg     double precision not null check (poids_kg > 0),
    prix_tx      bigint not null check (prix_tx >= 0),
    etat         text not null check (etat in ('pret', 'en_course', 'en_gare', 'livre', 'deballe', 'perdu', 'seconde_main')),
    lieu         text not null,
    cree_le      bigint not null,
    maj_le       bigint not null,
    -- Le dernier changement : recopié dans l'historique à chaque écriture.
    evenement    text not null,
    acteur       uuid,
    detail       text not null default ''
);
create index colis_proprietaire on colis (proprietaire, etat);

create table colis_historique (
    id        bigserial primary key,
    colis     uuid not null references colis (id),
    instant   bigint not null,
    evenement text not null,
    etat      text not null,
    lieu      text not null,
    acteur    uuid,
    detail    text not null,
    le        timestamptz not null default now()
);
create index colis_historique_colis on colis_historique (colis, id);

create function colis_journal() returns trigger language plpgsql as $$
begin
    if tg_op = 'UPDATE' and new.etat = old.etat and new.lieu = old.lieu and new.evenement = old.evenement
       and new.maj_le = old.maj_le and new.proprietaire is not distinct from old.proprietaire then
        return null;
    end if;
    insert into colis_historique (colis, instant, evenement, etat, lieu, acteur, detail)
    values (new.id, new.maj_le, new.evenement, new.etat, new.lieu, new.acteur, new.detail);
    return null;
end $$;
create trigger colis_journal after insert or update on colis for each row execute function colis_journal();

-- Rien ne s'efface : ni un colis, ni une ligne de son historique, qu'on ne réécrit pas non plus.
create function colis_garde() returns trigger language plpgsql as $$
begin
    raise exception 'colis : rien ne s''efface ni ne se réécrit (D949)';
end $$;
create trigger colis_pas_effacer before delete on colis for each row execute function colis_garde();
create trigger colis_historique_fige before update or delete on colis_historique
    for each row execute function colis_garde();
