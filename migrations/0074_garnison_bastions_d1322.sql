-- D1322 (lot L3 de l'économie de l'Essaim) : la horde qui a pris un bastion y reste en garnison (genre, nombre) ; c'est
-- elle que les colons nettoient.
alter table bastions add column garnison jsonb;
