-- D1714 (Preda, 23/12) : un joueur supprime son compte. Sa base et tout ce qui le nomme s'effacent ; ce qui compte pour
-- les autres joueurs reste, sans lui.

-- Les registres figés (colis, pillages, interceptions) : rien ne s'y efface, et rien ne s'y réécrit, sauf pour en retirer
-- un joueur qui supprime son compte (la transaction de `suppression.rs` le dit).
create or replace function colis_garde() returns trigger language plpgsql as $$
begin
    if tg_op = 'UPDATE' and current_setting('fondation.suppression_compte', true) = 'oui' then
        return new;
    end if;
    raise exception 'colis : rien ne s''efface ni ne se réécrit (D949)';
end $$;

-- Les prêts : celui de l'emprunteur parti reste à son prêteur, l'assurance (D1447) le couvre comme une colonie abandonnée.
alter table prets_traders alter column emprunteur drop not null;
alter table prets_traders drop constraint prets_traders_emprunteur_fkey;
alter table prets_traders add constraint prets_traders_emprunteur_fkey
    foreign key (emprunteur) references bases (id) on delete set null;
alter table prets_traders add column parti_le timestamptz;

-- Le fret : un envoi déjà pris arrive quand même à son destinataire.
alter table fret_envois alter column expediteur drop not null;
alter table fret_envois drop constraint fret_envois_expediteur_fkey;
alter table fret_envois add constraint fret_envois_expediteur_fkey
    foreign key (expediteur) references bases (id) on delete set null;

-- Les convois déjà partis arrivent aux bastions.
alter table bastion_livraisons alter column compte_id drop not null;
alter table bastion_livraisons drop constraint bastion_livraisons_compte_id_fkey;
alter table bastion_livraisons add constraint bastion_livraisons_compte_id_fkey
    foreign key (compte_id) references comptes (id) on delete set null;

-- Les coups déjà portés aux Superviseurs comptent toujours (leur état se calcule sur 90 jours).
alter table sabotages alter column attaquant drop not null;
alter table sabotages drop constraint sabotages_attaquant_fkey;
alter table sabotages add constraint sabotages_attaquant_fkey
    foreign key (attaquant) references bases (id) on delete set null;
