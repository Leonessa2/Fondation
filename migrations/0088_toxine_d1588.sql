-- D1588 : la quête de la toxine remplace les missions de l'Appeau (D1545). `toxine` : la dose qui a réveillé cette horde (la
-- mission) ; `soulage` : le bastion que son nid pressait, tranquille un temps ; `reveillee_par` : le colon qui a versé la
-- dose, tant que l'issue n'est pas comptée.
alter table hordes rename column appeau to soulage;
alter table hordes rename column appeau_par to reveillee_par;
alter table hordes add column toxine text;
update hordes set toxine = 'toxine_rappel' where soulage is not null;
