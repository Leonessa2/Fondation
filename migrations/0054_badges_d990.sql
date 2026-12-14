-- D990 : le haut fait Blabla compte les messages envoyés sur le Canal Radio depuis toujours (les messages eux-mêmes
-- partent après 7 jours).
alter table bases add column messages_tchat integer not null default 0;
update bases b set messages_tchat = (select count(*) from tchat t where t.base_id = b.id);
