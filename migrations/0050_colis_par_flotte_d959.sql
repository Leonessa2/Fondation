-- D959 (D955, Jonathan, 14/12 : « une flotte attaquable ») : l'expéditeur porte son colis à la gare avec une de ses
-- flottes, au lieu d'un cargo. La course attend en dépôt que la flotte l'ait déposé (son heure est alors connue) ; la
-- flotte tombée en route, le colis est perdu et la course aussi (son prix revient à l'expéditeur).
alter table courses add column flotte integer;
alter table courses drop constraint courses_etat_check;
alter table courses add constraint courses_etat_check
    check (etat in ('depot', 'ouverte', 'prise', 'public', 'arrivee', 'annulee', 'retiree', 'seconde_main', 'pillee',
                    'perdue'));
