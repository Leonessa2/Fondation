-- D1827 : une flotte partie attaquer une structure de l'État (table sabotages) s'intercepte comme un raid : une interception
-- vise l'un ou l'autre.
alter table interceptions alter column raid drop not null;
alter table interceptions add column sabotage bigint references sabotages (id) on delete cascade;
alter table interceptions add constraint interceptions_une_proie check ((raid is null) <> (sabotage is null));
create index interceptions_sabotages on interceptions (sabotage) where sabotage is not null and not resolu;
-- L'attaque se joue à son arrivée (avant : au départ). Ses dégâts valent 0 en route.
create index sabotages_a_jouer on sabotages (arrivee_le) where not resolu;
-- PNN nomme celui qui a brisé une attaque.
alter table nouvelles add column defenseur text;
