-- D556 : la vitesse du temps d'une base, pour les essais (jamais en production : le serveur refuse
-- de la changer là-bas, et ces colonnes y gardent leurs valeurs par défaut).
--
-- L'heure du jeu d'une base, quand l'heure réelle vaut r (en secondes) :
--   r + decalage_s + (vitesse − 1) × (r − vitesse_depuis)
-- À chaque changement de vitesse, l'avance prise jusque-là passe dans decalage_s : l'heure du jeu
-- ne recule jamais.
alter table bases
    add column decalage_s     bigint   not null default 0,
    add column vitesse        smallint not null default 1,
    add column vitesse_depuis bigint   not null default 0;
