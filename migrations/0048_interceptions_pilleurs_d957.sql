-- D957 (D955, Jonathan, 14/12 : « intercepter le pilleur ») : une flotte de la planète du train coupe la route d'un
-- pilleur. Une seule interception par pillage ; chacune est gardée, jamais effacée ni changée.
create table pillages_interceptions (
    id               bigserial primary key,
    pillage          bigint not null unique references pillages (id),
    intercepteur     uuid references bases (id) on delete set null,
    flotte           integer not null,
    rencontre        bigint not null,
    pilleur_detruit  boolean not null,
    cree_le          timestamptz not null default now()
);
create trigger pillages_interceptions_pas_effacer before delete on pillages_interceptions
    for each row execute function colis_garde();
create trigger pillages_interceptions_pas_changer before update on pillages_interceptions
    for each row execute function colis_garde();
