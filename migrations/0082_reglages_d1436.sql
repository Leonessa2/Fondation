-- D1436 : les réglages de confort du joueur (taille du texte, sons, favoris, colons tus…) suivent son compte d'un appareil
-- à l'autre. Aucun : le compte ne les a pas encore enregistrés.
alter table comptes add column reglages jsonb;
