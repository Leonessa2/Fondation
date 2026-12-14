-- D953 (cadre D948) : les lignes des Superviseurs. Une course prise garde la route de son train (les Superviseurs
-- traversés, par rang) : chacun y occupe une ligne de son chargement à son arrivée. Et le péage payé.
alter table courses add column route integer[] not null default '{}';
alter table courses add column peage_tx bigint not null default 0 check (peage_tx >= 0);
