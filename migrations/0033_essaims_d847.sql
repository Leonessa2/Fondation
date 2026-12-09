-- D847 : plusieurs Essaims par planète ; la colonisation, seule mauvaise fin.
-- Une couvée appartient à un Essaim : vide, celui de la planète ; sinon l'Essaim venu d'ailleurs (invasion).
alter table couvees add column if not exists essaim text;

-- Les structures d'État (Superviseurs, Métropoles, Capitale) menacées ou prises par l'Essaim, tenues par le serveur.
create table if not exists structures_essaim (
    planete text not null,
    structure text not null,
    menacee_depuis bigint,
    prise_le bigint,
    primary key (planete, structure)
);

-- Jusqu'où le serveur a compté la rivalité des Essaims d'une planète.
create table if not exists essaims_planete (
    planete text primary key,
    maj_le bigint not null
);

-- Les planètes perdues : tous les bastions infectés, toutes les structures prises. Leurs colons ne jouent plus.
create table if not exists planetes_perdues (
    planete text primary key,
    perdue_le bigint not null,
    essaim text not null
);
