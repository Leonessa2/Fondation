# BRIEF — Conversation « Cartes des planètes » (préparé le 01/12/2026)

À lire après REPRISE.md et docs/ORGANISATION.md.

## Le but
Créer de **nouvelles cartes de surface** (autres planètes, ou nouvelles versions de Teide et Aliare), toujours belles
(niveau des cartes v3.39) et toujours **jouables** : il doit y avoir des zones où les **véhicules terrestres ne peuvent pas
aller en ligne droite** (comme les mers profondes aujourd'hui) et doivent contourner.

## Ce qui existe déjà (ne pas casser)
- D117 : terrains terre / haut-fond (praticable) / mer profonde (infranchissable au sol) ; sur Aliare : sable ferme / mer de sable mouvant.
  Le Buggy suit un itinéraire calculé (A* sur une grille 160 × 100, cases de 10 unités, bords reliés), aérien = tout droit.
- La grille est **embarquée** dans Planete.dc.html et MobilePlanete.dc.html (méthode gridOf, chaîne base64 par planète).
- D120–D122 : les images de carte sont **pré-calculées** par maquettes/outils/carte/render.py (4800 × 3000 PC, 3200 × 2000 mobile),
  plus une texture de micro-relief (detail.py) au zoom. Graine, décalage et niveau de la mer doivent rester cohérents avec la grille.
- D118 : une forme par catégorie sur la carte (rond colon, carré Métropole, losange Capitale, hexagone Superviseur, triangle point
  d'intérêt, flèche flotte). D123 : une flotte est terrestre OU aérienne (sauf véhicules en soute d'un transport).
- Positions des bases, Métropoles, Capitale : docs/MONDE-DEMO.md (toutes sur la terre ferme, même continent pour Teide).

## Pistes d'obstacles pour les véhicules terrestres (à choisir / mélanger selon la planète)
Mers et lacs profonds · gouffres et canyons (franchissables seulement par des cols ou des ponts) · chaînes de montagnes trop raides
(cols obligés) · champs de lave active · zones infestées par l'Essaim · glaciers crevassés (Celean) · marais toxiques ·
**mers de sable mouvant avec vers des sables** (Q-VERS, très dangereux pour les flottes terrestres).
Chaque obstacle doit être **lisible sur la carte** (couleur, texture, bord net) et dans la légende.

## Méthode attendue
1. Proposer 2–3 concepts de planète (biome, obstacles, ambiance) avec un aperçu rapide.
2. Pour la carte retenue : générer le relief, la grille de passage (3 niveaux au moins), l'image finale, vérifier que les bases
   et Métropoles sont sur la terre ferme et reliées par la route, et que les itinéraires contournent bien les obstacles.
3. Brancher dans la maquette (Planete / MobilePlanete), décisions dans DECISIONS.md, publication seulement après le go de Jonathan.

## Mise à jour du 01/12, 20 h 30 (venue de la conversation principale)
- La maquette contient maintenant des **dangers au sol** dans Planete.dc.html et MobilePlanete.dc.html : méthodes `hordeAt`, `hordeLoop`,
  `wormMask`, `inWorm`, et leur prise en compte dans `route` (horde = infranchissable, zone de vers = coût ×6). **Partir de ces fichiers-là**
  (copie locale du 01/12 à 20 h 27, ou le canevas une fois la v3.40 publiée), pas d'une version plus ancienne.
- **Vers sur chaque planète** (D124) et **hordes de Grouillants** (D125) : chaque nouvelle carte doit prévoir où vivent ses vers
  et le circuit d'au moins une horde. Règle D126 : seules les flottes aériennes sautent en hyperespace.
- Autres obstacles proposés à Jonathan (à valider) : docs/QUESTIONS.md § Q-OBST.

## Mise à jour du 01/12, 21 h 30 (conversation Cartes)
- **Numéros de décision** : la conversation Cartes utilise **D150 à D199** (la principale a pris D127 au même moment).
- Décisions D150 à D156 : sol-air, dangers par forme et par zoom, fumées et nuages magnétiques, marées (lune / face-à-face),
  réseau garanti des 150 colonies avec ponts automatiques, Métropoles en triangle équilatéral, atelier Vue Planète séparé.
- Nouvel outil **maquettes/outils/carte/v2/** : plaques tectoniques, érosion, glaciers qui suivent les vallées, choix du triangle des
  Métropoles, 150 colonies, ponts et gués automatiques (geo.py, celean2.py puis celean2_render.py, celean2_board.py).
- Concepts du 01/12 20 h (Celean / Dasihaul / Jademe v1) jugés trop peu travaillés par Jonathan. Brouillon **Celean v2** :
  maquettes/cartes_concepts/celean_v2_planche.webp ; dangers : dangers_par_zoom.webp.

## Mise à jour du 02/12, 6 h 40
- Atelier : https://claude.ai/artifact/9WTvV1yBPJkXZjSCKeQRRT (copie locale maquettes/atelier/project/). La conversation Cartes ne touche
  plus au canevas principal ; les changements validés y seront reportés.
- Celean v2 : relief érodé + détail par matière au zoom (D157). Écran de travail : CarteCelean.dc.html.
- Exigence de Jonathan : la carte doit être **belle aux zooms K42 et K421** (3 ou 4 chiffres).

## Mise à jour du 02/12, 7 h 50
- Marée unique = face-à-face (D160) ; Essaim aux couleurs de la planète (D161) ; horde en icône (D162).
- **Référence d'inspiration pour les biomes des autres planètes** (fournie par Jonathan) : maquettes/references/World_map_v1.2.webp.
  À retenir (sans rien recopier) : des **régions franches et très contrastées côte à côte** (désert orange en dunes, forêt rouge avec rivières,
  bosquets violets, marais aux cratères verts, forêt sombre dense, falaises grises, lagons turquoise et récifs), des transitions nettes
  entre biomes, des lacs et rivières qui traversent, et beaucoup de petits détails (arbres un par un, rochers) visibles au zoom.
- Prochaines étapes : brancher Celean, la marée et les dangers dans Planete / MobilePlanete de l'atelier ; règle sol-air (D150) ;
  puis appliquer la méthode aux autres planètes (Aliare avec Essaim de sable, planètes multi-biomes inspirées de la référence).
