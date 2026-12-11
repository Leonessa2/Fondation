-- D911 (Jonathan, 11/12 : « départ en Gen I, supprime d'origine ») : plus de pièces de Centrale d'origine. Ce qui en
-- reste hors des bases (le moteur relève les bases, `EtatBase::relever_l_origine`) devient sa version Gen I : annonces
-- du Comptoir, stock d'occasion du Centre de recyclage, lots en route.
with vieux as (
    delete from recyclage_stock
    where objet ~ '^(pompe|chaudiere|turbine)_0$'
    returning planete, objet, quantite
)
insert into recyclage_stock (planete, objet, quantite)
select planete, regexp_replace(objet, '_0$', '_1'), sum(quantite) from vieux group by 1, 2
on conflict (planete, objet) do update set quantite = recyclage_stock.quantite + excluded.quantite;

update comptoir_annonces set objet = regexp_replace(objet, '_0$', '_1')
where objet ~ '^(pompe|chaudiere|turbine)_0$';

update logistique set etat = regexp_replace(etat::text, '"(pompe|chaudiere|turbine)_0"', '"\1_1"', 'g')::jsonb
where etat::text ~ '"(pompe|chaudiere|turbine)_0"';
