# Décisions D1700 à D1799 — Code

> Plage ouverte le 22/12/2026, D1400–D1499 étant pleine (PROVISOIRE, à confirmer par Preda). Prochaine décision : D1701.

## D1700 — Replay 3D : personne dans les murs, et une vraie rupture du bouclier (22/12/2026)

**Demande de Preda** : sur « Assaut général », « je vois des grouillants et des béhémoths qui traverse a moitier le mur de la colonnie quand ils attaquent » ; « la derniere scene du bouclier quand il ce brise pas bien faite, elle pourrai etre ameliorer ».

**Les murs.** Les attaquants s'arrêtaient sur un cercle, alors que les contreforts, les bastions et la porte dépassent ce cercle. Désormais :
- le pied de chaque ouvrage est lu sur son modèle, dans 256 directions ; attaque, bonds, chutes, recul et postes de la garnison s'y réfèrent ;
- chaque créature s'arrête à la longueur de son avant : ses lames touchent le mur, pas son corps ;
- le bouclier de la colonie passe de 10,4 à 10,7 et celui de la Métropole de 10,1 à 10,6 : les contreforts et la rampe n'en sortent plus.

Mesure (nouveau contrôle `outils/modeles3d/murs.mjs`, relevé toutes les demi-secondes, avant puis après) : Assaut général 10,4 % des relevés dans un mur (7,2 m au pire), puis 0 ; Résidences 11,3 % (8 m), puis 0 ; Métropole 3,4 %, puis 0. Au plus 1,3 % ailleurs, pour 80 cm : un véhicule de la garnison qui frôle un mur de l'Arsenal.

**La rupture.** Avant : des hexagones roses qui s'envolent comme du papier, en une seconde. Maintenant : la faille s'ouvre du côté des assaillants ; un front blanc court sur la coque rouge ; derrière lui, la coque devient du verre bleu et se fend en plaques inégales, qui basculent, s'usent par les bords, tombent de tout leur poids et se brisent au sol avec étincelles et poussière. Les émetteurs déchargent des arcs, une onde balaie le sol, les assaillants encaissent. La première seconde est ralentie, le plan dure quatre secondes. Vaut pour tout ouvrage à bouclier. Les fissures d'usure ne changent plus de place à chaque coup.

Coût : une image pendant la rupture demande autant de temps qu'avant (8 à 10 ms en 1920 × 1080, carte RTX 2080 Super). Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390, et en qualités 0, 2 et 4. Jamais vu sur un petit PC ni sur un vrai téléphone.

**État** : envoyé sur le site de test le 22/12 avec l’accord de Preda (« Envoie sur le test »). Rien en production. Aspect à valider par Preda.
