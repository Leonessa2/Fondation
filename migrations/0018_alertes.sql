-- L'alerte d'interception (D43, D692) : le pillard dont la flotte porte un radar de bord est prévenu une
-- fois de chaque poursuite. La colonne dit que c'est fait (ou qu'il n'y avait pas de radar à prévenir).
alter table interceptions add column signale boolean not null default false;
