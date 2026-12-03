# BRIEF — Cartes des planètes, version 3 (demande de Jonathan du 02/12/2026, 10 h 34)

> **03/12/2026 : pour reprendre le travail, lire d'abord `docs/REPRISE-CARTES-V3.md`** (état des trois planètes et marche à suivre).

À lire après REPRISE.md, docs/ORGANISATION.md et docs/BRIEF-CARTES.md. Décisions déjà prises : DECISIONS.md, D150 à D171
(plage D150–D199 réservée aux cartes). Outils : maquettes/outils/carte/ et maquettes/outils/carte/v2/ (calculs faits dans l'espace en ligne
de Claude : numpy/scipy absents du PC). Atelier : https://claude.ai/artifact/9WTvV1yBPJkXZjSCKeQRRT, écran « Cartes des planètes »
(copie : maquettes/atelier/project/CarteCelean.dc.html, modèle : outils/carte/v2/CartesPlanetes.tpl.html).

## 0. À régler d'abord
- Jonathan ne voit pas le miasme dans l'atelier, même en semaine 10 (pourtant visible lors de la vérification de 9 h 45). Chercher pourquoi
  (texture de miasme non chargée ? zoom ? curseur des semaines ?) avant de tout refaire.

## 1. Taille et emplacements
- Tripler la taille des cartes (choix provisoire : ×3 en largeur et en hauteur, voir QUESTIONS.md Q-C1).
- Couvrir toute la carte d'**emplacements de base**, répartis de façon non quadrillée ; aucun dans l'eau ni dans un marais ; aucun trop proche
  d'un autre ; chacun relié par la route à un ou deux autres emplacements (dans tous les états de marée et de saison).
- **Filtre « bases actives seulement »** (emplacements occupés par un joueur ou un robot) en plus de la vue de tous les emplacements.

## 2. Lieux spéciaux (tous pris parmi les emplacements, donc reliés comme eux)
- **3 Métropoles** : triangle équilatéral ; chaque emplacement met à peu près le même temps pour rejoindre les trois.
- **Capitale** : l'emplacement où convergent les périmètres des 3 Métropoles ; symbole **fleur de lys** (univers très français).
- **Superviseurs** : répartis sans effet « quadrillé » ; ils prélèvent les taxes des joueurs de leur périmètre ; pas de nom sur la carte,
  seulement un symbole distinct.
- Retirer les emplacements trop proches d'une Métropole ou de la Capitale.
- **Nids de l'Essaim primaires (ruches)** : mêmes règles que les bases (sur un emplacement, reliés au réseau). Placés en bordure, de façon
  très irrégulière, pour que chaque base soit à peu près à la même distance d'une attaque ; jamais près de la Capitale ni des Métropoles.
- **Un coin de la planète** où l'infection est forte et intense.

## 3. Règle du miasme (remplace en partie D163–D165/D169)
- L'Essaim ne s'étend **que** sur un emplacement qui a déjà été actif (joueur ou robot, puis abandonné). Un emplacement jamais occupé
  ne peut pas être pris par l'Essaim.

## 4. Marées (renforce D160/D170)
- Elles doivent **défigurer profondément** la carte sur d'énormes zones : couper des axes habituels et en ouvrir d'autres, temporairement,
  avec une logique « vases communicants » : là où l'eau se retire, elle avance ailleurs, plus loin dans les terres.
- Tous les emplacements (bases, Superviseurs, Capitale, Métropoles, nids) restent toujours joignables via un ou deux autres emplacements.

## 5. Saisons (nouveau, changement chaque mois)
- Été : assèchement partiel des océans. Hiver : gel. Automne : inondations. Printemps : prolifération de la végétation.
- Elles se cumulent avec la marée ; la règle d'interconnexion du §4 vaut dans toutes les combinaisons.

## Point d'étape — 02/12/2026, fin de la première session « Cartes v3 »
- **§0 réglé** (D172) : correctif prêt dans maquettes/atelier/project/CarteCelean.dc.html, **à publier dans l'atelier après le go**.
- **Premier aperçu de Teide v3** (D173 à D180) : images dans maquettes/cartes_concepts/v3/ (planche, carte 4800 avec tous les emplacements,
  zooms Métropole et coin infesté, planche des 8 états). Outil : maquettes/outils/carte/v3/ (LISEZMOI.md donne l'ordre des scripts).
- **Pas encore fait** : Aliare et Celean en v3 ; détail par matière au zoom K42/K421 (D157) ; découpage en tuiles ; branchement dans l'atelier
  (écran Cartes des planètes, puis Planete / MobilePlanete) ; dangers (vers, hordes, fumées) sur la grande carte ; règle sol-air (D150).
- Questions ouvertes : QUESTIONS.md, Q-C2 et Q-C4 à Q-C7.

## Point d'étape — 02/12/2026, 13 h 15 (deuxième aperçu)
- Avis de Jonathan : garder l'esthétique de l'ancienne Teide, un biome très marqué par planète (D181) ; finir Teide avant Aliare et Celean ;
  détail jusqu'à K4210 (D182) ; ponts anti-détour d'accord s'ils sont destructibles plus tard (D183) ; 892 emplacements gardés (D184).
- Fait : nouveau rendu (outils/carte/v3/render3.py ; l'ancien rendu vert est dans v3/_corbeille), échelle de zoom, ponts (ponts3.py).
- **À trancher : Q-C9** (disposition des Métropoles). Reste ensuite : tuiles, branchement dans l'atelier, dangers sur la grande carte, D150.

## Point d'étape — 02/12/2026, après-midi (quatrième aperçu)
- Avis de Jonathan sur le troisième aperçu : mucus à refaire (plus proche de StarCraft, sur la base de l'ancien, une couleur par planète) ; saisons
  trop différentes, vouloir un bouton pour en changer ; un symbole pour les Superviseurs, l'ancien symbole pour la Capitale ; mêmes délais vers les
  trois Métropoles pour toutes les bases.
- Fait : D192 (mucus peint dans le relief, trois palettes), D193 (saisons adoucies, visionneuse teide_v3_saisons.html), D194 (symboles),
  D195 (Métropoles en disposition C, profil de délais mesuré). 894 emplacements.
- À trancher : Q-C10 (fourchettes plus serrées contre emplacements en moins). Reste : tuiles, branchement dans l'atelier avec le bouton de saison,
  dangers sur la grande carte, D150, puis Aliare et Celean.

## Point d'étape — 02/12/2026, 15 h 55 (cinquième aperçu)
- Décisions D196 à D202 : passes de qualité (vallons creusés par l'eau, arbres un par un, houle, estran), bouton Marée unique, Superviseurs noirs
  et deux fois moins nombreux, mucus continu entre ruches voisines et coin infesté sans emplacement libre, zones de départ, mucus fondu dans la carte.
- Le §2 « chaque emplacement met à peu près le même temps pour rejoindre les trois Métropoles » est tenu par les **zones de départ** (D200).
- Le §3 est précisé par D199 : entre deux ruches voisines, le mucus couvre tout ; les emplacements pris dessous sont endormis.
