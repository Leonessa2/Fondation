-- D1157 (Jonathan, 17/12) : les infrastructures de la carte (mines, raffineries pétrolières, usines de munitions,
-- habitations) s'attaquent comme les Superviseurs ; une attaque sur l'une d'elles porte son identifiant.
alter table sabotages add column infrastructure text;
create index sabotages_infrastructure on sabotages (planete, infrastructure) where infrastructure is not null;
