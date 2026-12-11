-- D904 (Jonathan, 11/12 : « Gen. 2 partout ») : les générations III à V quittent le jeu. Ce qui en reste hors des
-- bases (le moteur ramène les bases, `EtatBase::ramener_a_la_gen_2`) devient sa version Gen II : annonces du
-- Comptoir, stock d'occasion du Centre de recyclage, lots en route.
with vieux as (
    delete from recyclage_stock
    where objet ~ '^(pompe|chaudiere|turbine|robx|baie|androide|tourelle_[a-z]+_(sol|air))_[3-5]$'
    returning planete, objet, quantite
)
insert into recyclage_stock (planete, objet, quantite)
select planete, regexp_replace(objet, '_[3-5]$', '_2'), sum(quantite) from vieux group by 1, 2
on conflict (planete, objet) do update set quantite = recyclage_stock.quantite + excluded.quantite;

update comptoir_annonces set objet = regexp_replace(objet, '_[3-5]$', '_2')
where objet ~ '^(pompe|chaudiere|turbine|robx|baie|androide|tourelle_[a-z]+_(sol|air))_[3-5]$';

update logistique set etat = regexp_replace(
    etat::text,
    '"(pompe|chaudiere|turbine|robx|baie|androide|tourelle_[a-z]+_(sol|air))_[3-5]"',
    '"\1_2"',
    'g'
)::jsonb
where etat::text ~ '"(pompe|chaudiere|turbine|robx|baie|androide|tourelle_[a-z]+_(sol|air))_[3-5]"';
