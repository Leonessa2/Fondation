-- Les chantiers planétaires de la Capitale (D651) : l'avancement de chaque chantier sur chaque planète, et les
-- dons des colons (pour le civisme et le nombre de contributeurs).
create table chantiers (
    planete text not null,
    id text not null,
    niveau integer not null default 0,
    tx bigint not null default 0,
    quantite double precision not null default 0,
    primary key (planete, id)
);
create table chantier_dons (
    id bigserial primary key,
    planete text not null,
    chantier text not null,
    base_id uuid not null references bases(id) on delete cascade,
    niveau integer not null,
    tx bigint not null,
    quantite double precision not null,
    points bigint not null,
    le timestamptz not null default now()
);
create index chantier_dons_planete_base on chantier_dons (planete, base_id);
