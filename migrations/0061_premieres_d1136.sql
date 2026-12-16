-- D1136 (Jonathan, 16/12, Q-K188) : les premières de chaque planète (« chassis:buggy »…) et le colon qui les a faites,
-- pour le haut fait Prem's.
create table premieres (
    planete text not null,
    quoi    text not null,
    base_id uuid not null references bases (id) on delete cascade,
    faite_le timestamptz not null default now(),
    primary key (planete, quoi)
);
