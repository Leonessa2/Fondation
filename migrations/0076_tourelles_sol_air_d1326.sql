-- D1326 (Preda, 20/12 : « désormais toutes les tourelles peuvent attaquer sol et air, pas besoin de faire de
-- distinction ») : une seule tourelle par arme, `tourelle_{famille}_{génération}`. Le moteur relève les bases
-- (`armes::sans_contre`) et lit encore les anciens noms (structures d'État). Ici, ce qui vit hors des bases : annonces du
-- Comptoir, stock d'occasion du Centre de recyclage, envois de fret, lots en route.
with vieux as (
    delete from recyclage_stock
    where objet ~ '^tourelle_[a-z]+_(sol|air)_[0-9]+$'
    returning planete, objet, quantite
)
insert into recyclage_stock (planete, objet, quantite)
select planete, regexp_replace(objet, '_(sol|air)_([0-9]+)$', '_\2'), sum(quantite) from vieux group by 1, 2
on conflict (planete, objet) do update set quantite = recyclage_stock.quantite + excluded.quantite;

update comptoir_annonces set objet = regexp_replace(objet, '_(sol|air)_([0-9]+)$', '_\2')
where objet ~ '^tourelle_[a-z]+_(sol|air)_[0-9]+$';

update fret_envois set objet = regexp_replace(objet, '_(sol|air)_([0-9]+)$', '_\2')
where objet ~ '^tourelle_[a-z]+_(sol|air)_[0-9]+$';

update logistique set etat = regexp_replace(etat::text, '"tourelle_([a-z]+)_(sol|air)_([0-9]+)"', '"tourelle_\1_\3"', 'g')::jsonb
where etat::text ~ '"tourelle_[a-z]+_(sol|air)_[0-9]+"';
