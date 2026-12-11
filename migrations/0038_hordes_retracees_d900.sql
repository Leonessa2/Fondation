-- D900 : l'heure du dernier tracé d'une horde au sol (rien : son départ). Un barrage qui cède après lui la fait
-- repartir, depuis le point atteint, sur un nouveau chemin.
alter table hordes add column if not exists trace_le bigint;
