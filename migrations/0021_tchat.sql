-- Le tchat planétaire du Canal Radio (BIBLE §15, D806) : les messages des colons sur la fréquence de leur
-- planète, gardés 7 jours ; et les sourdines que l'Ambassade donne (BIBLE §12.3), levées à leur fin.
create table tchat (
    id bigserial primary key,
    planete text not null,
    base_id uuid not null references bases(id) on delete cascade,
    texte text not null,
    envoye_le timestamptz not null default now()
);
create index tchat_planete on tchat (planete, id desc);
create index tchat_base on tchat (base_id, envoye_le desc);

create table tchat_muets (
    planete text not null,
    base_id uuid not null references bases(id) on delete cascade,
    jusqu_a timestamptz not null,
    par uuid references bases(id) on delete set null,
    primary key (planete, base_id)
);
