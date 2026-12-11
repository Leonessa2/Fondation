-- D901 : une couvée inactive (rien à attaquer à sa portée) met sa Couveuse en pause depuis cette heure du jeu ; rien :
-- elle est active.
alter table couvees add column if not exists pause_le bigint;
