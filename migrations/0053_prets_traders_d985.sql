-- D985 (Jonathan, 14/12, N7 : « le Trader peut prêter ses liquidités via des prêts que le joueur peut contracter, à un
-- taux et un délai variables ») : les offres de prêt des Traders (le montant est pris de leur base à la mise en offre)
-- et les prêts contractés, avec ce que l'emprunteur a déjà versé (`verse_tx`, cumulé, écrit à chaque enregistrement de
-- sa base) et ce qui en a déjà été payé au prêteur (`paye_tx`).
create table offres_pret (
    id bigserial primary key,
    preteur uuid not null references bases (id) on delete cascade,
    planete text not null,
    montant_tx bigint not null,
    taux_pct double precision not null,
    jours integer not null,
    cree_le timestamptz not null default now()
);
create index offres_pret_planete on offres_pret (planete);

create table prets_traders (
    offre bigint primary key,
    preteur uuid not null references bases (id) on delete cascade,
    emprunteur uuid not null references bases (id) on delete cascade,
    montant_tx bigint not null,
    taux_pct double precision not null,
    jours integer not null,
    verse_tx bigint not null default 0,
    paye_tx bigint not null default 0,
    cree_le timestamptz not null default now()
);
create index prets_traders_preteur on prets_traders (preteur);
