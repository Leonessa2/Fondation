-- Les raids entre colons de planètes différentes (D685, BIBLE §11.2 ter, D35, D673).
-- Un raid part d'une flotte en escale ; il se joue à son arrivée, quand l'assaillant ou la cible ouvre le jeu.
create table raids (
    id        bigserial primary key,
    attaquant uuid not null references bases (id) on delete cascade,
    flotte    integer not null,
    cible     uuid not null references bases (id) on delete cascade,
    -- Heure du jeu de l'assaillant (secondes).
    depart    bigint not null,
    arrivee   bigint not null,
    resolu    boolean not null default false,
    pille_kg  double precision not null default 0,
    tombee    boolean not null default false
);
create index raids_en_attente on raids (arrivee) where not resolu;
create index raids_par_cible on raids (cible, attaquant);

-- Les « trains » : les raids sur une même base avant l'arrivée des forces de sécurité (fenêtre),
-- le pillage plafonné pour tout le raid, et la sécurisation d'une base tombée à 0 %.
create table trains (
    cible           uuid not null references bases (id) on delete cascade,
    debut           bigint not null,
    plafond_kg      double precision not null,
    pille_kg        double precision not null default 0,
    securisee_jusqu bigint,
    primary key (cible, debut)
);

-- Les primes sur la tête des pillards (D673) : posées par la planète raidée, elles baissent avec le
-- temps ; raider la base du pillard en touche une part, et l'avis est levé.
create table primes (
    id       bigserial primary key,
    pillard  uuid not null references comptes (id) on delete cascade,
    planete  text not null,
    prime_tx double precision not null,
    pose     bigint not null,
    payee    boolean not null default false
);
create index primes_en_cours on primes (pillard, planete) where not payee;
