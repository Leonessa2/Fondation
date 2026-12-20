-- D1340 (Preda, 20/12 : « le réservoir est la cuve ») : le Réservoir des véhicules (`veh_reservoir`) devient la Cuve
-- (`veh_cuve`). Le moteur relève les bases (`EtatBase::reservoir_en_cuve`) ; ici, ce qui vit hors des bases : stock
-- d'occasion du Centre de recyclage, annonces du Comptoir, envois de fret, lots en route.
with vieux as (
    delete from recyclage_stock where objet = 'veh_reservoir'
    returning planete, quantite
)
insert into recyclage_stock (planete, objet, quantite)
select planete, 'veh_cuve', sum(quantite) from vieux group by 1
on conflict (planete, objet) do update set quantite = recyclage_stock.quantite + excluded.quantite;

update comptoir_annonces set objet = 'veh_cuve' where objet = 'veh_reservoir';

update fret_envois set objet = 'veh_cuve' where objet = 'veh_reservoir';

update logistique set etat = replace(etat::text, '"veh_reservoir"', '"veh_cuve"')::jsonb
where etat::text like '%"veh_reservoir"%';
