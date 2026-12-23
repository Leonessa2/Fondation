# Décisions D1700 à D1799 — Code

> Plage ouverte le 22/12/2026, D1400–D1499 étant pleine (PROVISOIRE, à confirmer par Preda). Prochaine décision : D1704.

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

## D1701 — Replay 3D : l’eau du barrage et les vaisseaux lourds (23/12/2026)

**Demande de Preda** : « le barrage a quelques probleme d'animation d'eau a la fin et le vaisseau en l'air reagit bizzarement aussi ».

- **L’eau** : quand le barrage cède, un front de crue avance dans la vallée, et l’eau tombe des brèches en rideaux. Plus de nappe qui apparaît d’un coup. Les contreforts laissent la place aux déversoirs.
- **Le croiseur** : il a maintenant l’inertie de sa masse. Sur la scène du barrage, son roulis passe de 31° à 6° au plus, et sa vitesse de rotation de 173° à 10° par seconde. Vaut pour toutes les scènes (8° et 12° par seconde au plus ailleurs).

## D1702 — Replay 3D : la rupture du bouclier est une rupture d’énergie (23/12/2026)

**Demande de Preda** : « je n'aime toujorus pas trop la façon que casse le bouclier, ça fait pas trop bouclier d'energie futuriste ». La rupture en verre de D1700 est **refusée** et retirée : ni plaques, ni chute, ni éclats au sol.

Désormais : le bouclier en surcharge vacille ; un trou s’ouvre au point d’impact, bordé de plasma ; la membrane brûle et laisse voir sa trame d’hexagones lumineux ; un tiers des cellules se détache en contours de lumière, qui rapetissent et s’éteignent. Les émetteurs déchargent des arcs. Vaut pour tout ouvrage à bouclier. Le rouge du bouclier usé tire moins sur le rose.

## D1703 — Replay 3D : Marines en armure lourde, char refait, une couleur par armée (23/12/2026)

**Demande de Preda** : « essaye de faire des marines a la warharmmer ». Dessin original : aucun emblème, aucun nom ni aucune forme repris d’une marque ; l’insigne est la couronne de la Fondation.

- **Marines** : armure lourde, grandes épaulières bombées bordées de clair et rivetées, casque enfoncé dans le col, yeux lumineux, tabard, sac à deux cheminées, gros fusil à chargeur courbe. Gestes réglés sur la nouvelle carrure. Un peu plus grands à l’écran, pour rester lisibles de loin.
- **Char lourd** refait : deux longues chenilles sous jupe blindée, casemates latérales, tourelle massive, canon à rails et frein de bouche.
- **Rover et lourd** : plus de grande verrière civile ni de damier clair ; plaques à la couleur de l’armée, joncs clairs, insigne.
- **Une couleur par armée**, au sol comme en l’air : bleu nuit pour l’assaillant, rouge sombre pour le défenseur.
- **Murs** : un ouvrage n’est pas rond ; le nez, la croupe et les flancs de chaque corps sont regardés un par un. Le char qui frôlait l’Arsenal (reste de D1700) n’y touche plus. Le contrôle `murs.mjs` mesure désormais les véhicules à leur vraie taille (il prenait une taille toute faite).

**Mesures** (D1701 à D1703) : 15 scènes contrôlées, au plus 0,1 % des relevés contre un mur, pour 80 cm. Dans un combat inventé à trois groupes de béhémoths devant les Résidences, 2,7 % (1,1 m au pire), contre 2,2 % (0,8 m) avant. 50 combats au hasard, soit 1 960 vues : 3 plans vides, 1 sujet absent. Temps par image égal à la version en ligne à 0,6 ms près (8 à 11 ms en 1366 × 768, RTX 2080 Super). Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390. Jamais vu sur un petit PC ni sur un vrai téléphone.

**État** : en local (branche `rendu-3d`), pas envoyé. Aspect à valider par Preda.
