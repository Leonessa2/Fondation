-- Pas d'Ambassade pour l'instant (D824, Q-K94) : toute la politique passe par les votes du Parlement.
-- On retire l'élection, les aides publiques (D650) et les sourdines du tchat (D806, déjà vides depuis
-- D818). Le Trésor public et ses mouvements restent : les taxes votées le remplissent, il paie la
-- prime Support (D804).
drop table if exists ambassade_votes;
drop table if exists ambassade_candidatures;
drop table if exists ambassade_mandats;
drop table if exists aides_publiques;
drop table if exists tchat_muets;
