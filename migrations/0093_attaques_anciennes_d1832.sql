-- D1832 : une attaque partie avant D1827 a déjà eu son combat, au départ : ses dégâts, ses flottes en soutien et la nouvelle de
-- PNN datent de ce moment. Il ne reste qu'à faire rentrer la flotte.
alter table sabotages add column ancienne boolean not null default false;
update sabotages set ancienne = true where not resolu;
