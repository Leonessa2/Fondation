-- D1346 : la mesure de la prise en main (audit du 20/12). L'heure réelle à laquelle chaque compte atteint
-- chaque étape (`EtatBase::tutoriel`), la première fois seulement : on voit où les joueurs s'arrêtent et
-- combien de temps prend chaque étape. Étape 0 : l'arrivée (base créée). 100 : prise en main finie ou passée.
create table etapes_tuto (
    compte_id   uuid not null references comptes (id) on delete cascade,
    etape       smallint not null,
    -- Vrai quand l'étape est atteinte par « Passer la prise en main » (et non par le geste attendu).
    saute       boolean not null default false,
    atteinte_le timestamptz not null default now(),
    primary key (compte_id, etape)
);
