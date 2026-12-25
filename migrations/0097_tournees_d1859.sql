-- D1859 (Preda, 24/12, « oui » au plan du Logistic) : le train d'un Logistic en tournée se pille aussi. La tournée est dans
-- l'état de sa base : le pillage la nomme par son Logistic.
alter table pillages add column tournee boolean not null default false;
alter table pillages drop constraint pillages_cible;
alter table pillages add constraint pillages_cible
    check ((course is not null)::int + (lot is not null)::int + tournee::int = 1);
