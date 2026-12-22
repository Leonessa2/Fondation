-- D1545 : les missions de l'Appeau (réveiller un nid pour soulager un bastion). `appeau` : le bastion que cette horde
-- soulage (son nid ne le frappe plus un temps) ; `appeau_par` : le colon qui a réveillé le nid, tant qu'il n'est pas payé.
alter table hordes add column appeau integer;
alter table hordes add column appeau_par uuid;
