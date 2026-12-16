-- D1135 (Jonathan, 16/12, Q-K74) : le retour chargé du pillard à son escale, après son raid, est un raid de plus
-- (interceptable) ; il ne compte ni pour le délai entre deux raids ni dans les classements.
alter table raids add column retour boolean not null default false;
