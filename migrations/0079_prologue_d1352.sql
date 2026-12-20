-- D1352 (Preda, 20/12 : la fiche de sortie du prologue) : l'âge et la biographie écrits par le joueur sur sa fiche,
-- et l'heure où il l'a signée. Sans effet en jeu pour l'instant (PROVISOIRE, Q-PEM9). Les comptes qui ont déjà une
-- base ne passent pas par le prologue.
alter table comptes
    add column age smallint check (age between 18 and 60),
    add column biographie text check (char_length(biographie) <= 500),
    add column prologue_le timestamptz;
