-- D1323 (Preda, 20/12 : « supprime le Robot d'entretien par ROBX Gen I ») : le robot d'entretien quitte le jeu. Ce qui
-- en reste hors des bases (le moteur relève les bases, `EtatBase::robots_en_gen_1`) devient un ROBX Gen I : annonces du
-- Comptoir, stock d'occasion du Centre de recyclage, envois de fret, lots en route.
with vieux as (
    delete from recyclage_stock
    where objet = 'robx_0'
    returning planete, quantite
)
insert into recyclage_stock (planete, objet, quantite)
select planete, 'robx_1', sum(quantite) from vieux group by 1
on conflict (planete, objet) do update set quantite = recyclage_stock.quantite + excluded.quantite;

update comptoir_annonces set objet = 'robx_1' where objet = 'robx_0';

update fret_envois set objet = 'robx_1' where objet = 'robx_0';

update logistique set etat = replace(etat::text, '"robx_0"', '"robx_1"')::jsonb
where etat::text like '%"robx_0"%';
