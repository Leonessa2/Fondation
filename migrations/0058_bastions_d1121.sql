-- D1121 (Jonathan, 16/12 : « les escouades des bastions s'aguerrissent ») : les combats survécus de ses escouades,
-- en moyenne sur sa garnison.
alter table bastions add column combats_escouades double precision not null default 0;
