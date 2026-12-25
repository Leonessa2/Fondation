-- D1861 (plan du Logistic) : le contrat d'entretien : un colon prend un Logistic de sa planète pour une semaine ; à chaque
-- retour, ses flottes sont remises en état depuis l'Entrepôt du Logistic, et il paie. Un seul contrat par client. Un compte
-- supprimé emporte les siens.
create table entretiens (
    client uuid primary key references bases (id) on delete cascade,
    logistic uuid not null references bases (id) on delete cascade,
    signe_le timestamptz not null default now(),
    jusqu_a timestamptz not null,
    check (client <> logistic)
);
create index entretiens_logistic on entretiens (logistic);
