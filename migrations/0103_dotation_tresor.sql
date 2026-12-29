-- D2034 : les primes sortent du Trésor de la planète. L'Imperium le dote une fois, à la fondation : sans cela, un serveur qui
-- ouvre annonce des primes que personne ne peut payer. 50 000 TX : les premières primes d'environ 25 colons.
with dotation as (
    insert into tresor_mouvements (planete, tx)
    select p, 50000 from unnest(array['teide', 'aliare', 'celean']) p
    returning planete, tx
)
insert into tresor (planete, tx) select planete, tx from dotation
on conflict (planete) do update set tx = tresor.tx + excluded.tx;
