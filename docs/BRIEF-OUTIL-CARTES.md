# Outil de cartes — cahier des besoins (proposition du 07/12/2026)

> Statut : **proposition, rien de validé.** Rien n'est inscrit dans BIBLE ni DECISIONS.
> Les chiffres viennent de mesures faites sur les cartes actuelles du jeu (`cartes-jeu/<planète>/essais.json` et grilles de passage).

## 1. Pourquoi refaire

Les 12 cartes v3 ont pris plusieurs jours, et leur chaîne de fabrication est figée :

- **Pas de séparation des couches.** Le mucus est « cuit » dans l'image. Pour le faire avancer ou reculer (front de l'Essaim), il faudrait recalculer toute la planète.
- **Déplacer un lieu (couvée, Superviseur, Métropole…) = relancer toute la chaîne v3** : Python + numpy/opencv (absents du PC), environ 2 minutes et beaucoup de mémoire par vue, puis réexporter lieux.json, lignes.json, grilles, carte.toml et tuiles.
- **Le zoom s'arrête à K42** (2 px par unité). K421 et K4210 savent être rendus, mais pas en couverture complète : le K42 de Teide pèse déjà 160 Mo, et le K4210 pèserait environ 45 fois plus, soit plusieurs Go par état et par planète.
- **La marée ne change presque pas la stratégie.** Voir la mesure ci-dessous.

### Mesure : effet réel des marées et des saisons sur les trajets

Les 20 trajets de référence de chaque planète, comparés entre la marée basse et la marée haute, puis entre la saison la plus courte et la plus longue :

| Planète | Marée : écart moyen | Trajets changés de plus de 15 % par la marée | Saisons : écart moyen | Trajets changés de plus de 15 % par la saison |
|---|---|---|---|---|
| Teide | 7,6 % | 10 % | 23,4 % | 45 % |
| Aliare | 4,1 % | 0 % | 16,4 % | 30 % |
| Aurele | 1,0 % | 0 % | 27,4 % | 30 % |
| Celean | 6,0 % | 10 % | 28,4 % | 70 % |
| Jademe | 4,3 % | 0 % | 17,1 % | 45 % |
| Lazuria | 5,6 % | 10 % | 40,1 % | 65 % |
| Meride | 4,9 % | 5 % | 18,5 % | 40 % |
| Naesepe | 2,3 % | 0 % | 13,5 % | 20 % |
| Opaline | 19,5 % | 20 % | 39,9 % | 90 % |
| Ossane | 5,2 % | 10 % | 18,7 % | 40 % |
| Thalys | 4,4 % | 10 % | 15,0 % | 40 % |
| Veyra | 2,7 % | 0 % | 9,5 % | 15 % |

Ce que ça montre :

- **La marée change en moyenne 1 à 8 % des trajets** (Opaline seule fait mieux). Entre 8 000 et 12 700 cases changent avec la marée, mais presque toutes **en bordure de côte**, pas sur les axes. Le brief v3 (§4) demandait qu'elle « défigure profondément » la carte : ce n'est pas atteint.
- **Les saisons font mieux** (10 à 40 %), mais de façon inégale : Opaline 90 % de trajets touchés, Veyra 15 %. Il n'y a ni règle ni équilibre entre planètes.

## 2. Les besoins de Jonathan, en exigences vérifiables

Chaque besoin est accompagné d'un contrôle que l'outil calcule tout seul. Les seuils sont **des propositions à trancher** (section 6).

### B1. Une marée qui change la stratégie

- **Des axes entiers s'ouvrent et se ferment**, pas seulement des bords de côte :
  - à marée basse, des gués et des chaussées relient des zones séparées ;
  - à marée haute, des basses terres et des cols côtiers sont noyés.
- **Vases communicants** (brief v3 §4) : quand un passage se ferme, un autre s'ouvre ailleurs.
- **Contrôle proposé** : sur chaque planète, au moins 30 % des trajets de référence changent de plus de 15 %. Au moins 2 axes majeurs (reliant deux Métropoles ou une Métropole et la Capitale) changent de route entre marée basse et marée haute.
- **Interconnexion garantie** : à tout moment de la marée, toute base peut joindre sa Métropole et la Capitale, même par un détour.

### B2. Une marée progressive

- Fin du tout-ou-rien (aujourd'hui : 2 états, `_0` et `_1`). Le niveau d'eau monte puis redescend une fois par jour.
- Proposition : **un niveau d'eau continu.** L'eau couvre tout ce qui est sous ce niveau. Le jeu en tire 6 à 8 paliers pour les trajets.
- Le joueur voit venir la marée : passage « encore ouvert 40 min », gué qui se ferme.

### B3. Des saisons qui ouvrent et ferment des chemins, selon la planète

- Chaque planète a son **profil de saison** :
  - **planète glacée** : l'été dégèle et noie des cols ou fait fondre des ponts de glace ; l'hiver gèle des lacs et ouvre de nouveaux accès ;
  - **planète tempérée** : crues d'automne, végétation qui gêne au printemps ;
  - **planète aride** : assèchement l'été (lits de rivière praticables), boue en saison des pluies.
- Ce qui compte :
  - les lacs gelés sont de **vrais raccourcis** ;
  - les cols fermés forcent de **vrais détours**.
- **Contrôle proposé** : chaque planète a au moins 1 lac ou passage gelé qui ouvre un raccourci de plus de 20 %, et au moins 1 chemin qui ferme dans la saison opposée.
- Les saisons se cumulent avec la marée (brief v3 §5).

### B4. Un zoom K4210

- Atteindre environ 13 px par unité (le niveau « K4210 » que le rendu sait déjà produire).
- **Impossible en images précalculées** : il y en aurait plusieurs Go par planète.
- Voie proposée : un **rendu en direct dans le client** (voir P1).

### B5. Tout repositionner, à tout moment

- Emplacements de base, Métropoles, Capitale, couvées, Superviseurs, forts et bastions, zones de minerai pour la foreuse, points de lancement (D291, D292) : on doit pouvoir **les glisser sur la carte**, puis l'outil recalcule le reste.
- Recalcul **partiel** à chaque déplacement :
  - lignes de train ;
  - zone de mucus autour d'une couvée déplacée ;
  - règles de distance ;
  - équilibrage.
- Recalcul en quelques secondes, pas une nuit.
- Les règles existantes restent vérifiées à chaque déplacement :
  - rien n'est attribué sous le mucus (D199) ;
  - aucune ligne de train dans le mucus (D222) ;
  - bastions sur terre ferme dans tous les états (marées et saisons).

### B6. Un équilibrage presque parfait entre planètes

- Un **rapport d'équilibrage** par planète, recalculé à chaque changement, qui compare les planètes entre elles :
  - temps moyen base → Métropole et base → Capitale ;
  - nombre de bases par Métropole ;
  - minerai accessible à moins de N minutes de chaque base ;
  - exposition aux couvées ;
  - effet de la marée et des saisons (B1, B3).
- **Contrôle proposé** : sur chaque indicateur, aucune planète ne s'écarte de plus de 10 % de la moyenne des 12, sauf écart voulu et noté (une planète « difficile » assumée).
- **Équité des départs** : deux bases de départ d'une même planète ne diffèrent pas de plus de 10 % sur ces indicateurs.

## 3. Besoins ajoutés (proposés par Claude)

### A1. Des couches séparées au lieu d'une image cuite

Chaque carte devient un empilement de couches de données, à la place d'une image finale :

| Couche | Contenu |
|---|---|
| Relief | altitude, une valeur par case fine |
| Sol | biome, roche, sable, végétation |
| Eau | niveau de la mer, lacs, rivières ; la marée et le gel en découlent |
| Saison | règles par saison et par planète (gel, crue, assèchement) |
| Mucus | carte vierge + mucus au maximum + masque d'avancée |
| Repères | lieux, lignes de train, gisements |

C'est la réponse directe à « on aurait dû avoir une carte vierge et une carte couverte de mucus ».

### A2. Un mucus vivant

- Masque calculé par le jeu à partir de l'état du front (bastions ravitaillés ou non) : le mucus avance et recule pour de vrai.
- Le **style du mucus reste celui du jeu actuel** (choix de Jonathan, 07/12). Seule son étendue devient variable.
- D713 (on n'anime pas le mucus) reste respectée : le masque change entre deux états, il n'ondule pas.

### A3. Des contrôles automatiques à chaque export

- Toutes les bases reliées dans tous les états (marée × saison).
- D199 et D222 respectées.
- Bastions et bases de départ sur terre ferme.
- D291, D292 et gisements (D279, D555) aux bonnes distances.
- Le rapport d'équilibrage (B6) est dans les clous.
- **Un export qui échoue un contrôle est refusé**, avec la liste des problèmes et leur position sur la carte.

### A4. Un éditeur visuel

- Une page web (dans l'atelier, pas en production) qui affiche la carte, les couches et les repères.
- On y glisse les lieux et on règle le niveau d'eau, la saison et le mucus avec des curseurs.
- On y voit les trajets de référence se redessiner et le rapport d'équilibrage se mettre à jour.

### A5. Un export direct vers le jeu

- Un seul bouton produit `lieux.json`, `lignes.json`, les grilles de passage (ou leurs remplaçantes), `carte.toml` et les couches pour le rendu en direct.
- Aucune copie à la main.

### A6. Graine et réglages par planète, reproductibles

- Chaque planète = une graine + un fichier de réglages (profil de saison, force de la marée, nombre de Métropoles, difficulté voulue).
- Refaire une planète redonne exactement la même carte.
- Tout tourne dans Docker (pas de Python sur le PC) ou en Node.

### A7. Autres idées à peser

- **Ponts et tunnels construits par la Capitale** avec son budget : ils ouvrent un axe que la marée fermait. Cela relie l'outil au front et au budget de la Capitale.
- **Gisements qui s'épuisent et réapparaissent ailleurs** : la carte bouge au fil du serveur.
- **Passages naturels rares** : gué à marée très basse une fois par semaine, lac gelé seulement au cœur de l'hiver.
- **Dangers posés comme des couches** (zones animées, voir la mémoire « dangers animés ») : on les place et on les déplace comme les autres lieux.

## 4. Piste technique principale

### P1. Rendu en direct en WebGL2

Le jeu dessine la carte lui-même à partir des couches (A1), au lieu de charger des tuiles précalculées.

Ce que ça apporte :

- **zoom sans limite**, K4210 compris (B4) : le détail fin vient de bruit procédural calculé à la volée ;
- **marée progressive** (B2) : l'eau = relief sous un niveau qui varie, sans aucune image en plus ;
- **saisons** : la teinte, la glace et la neige se calculent selon la saison ;
- **mucus vivant** (A2) ;
- **poids** : quelques Mo de données par planète au lieu de centaines de Mo de tuiles.

C'est réaliste dans le projet : les vues Galaxie et Espace tournent déjà en WebGL2.

Risques :

- garder le **même rendu** que les cartes actuelles demande un travail de réglage ;
- les vieux appareils sans WebGL2 ont besoin d'une solution de repli : garder les images K et K4 actuelles.

### P2. Les trajets côté serveur

- Le serveur garde des grilles de passage, mais les **déduit des couches** : niveau d'eau au moment voulu, saison, mucus.
- Plus de 8 PNG figés par planète.

## 5. Estimation

Ordre de grandeur, en sessions de travail avec Claude :

| Étape | Contenu | Estimation |
|---|---|---|
| 1 | Format des couches + conversion des 12 cartes actuelles (relief, sol, eau, mucus séparés) | 2 à 3 sessions |
| 2 | Moteur de marée et saisons (niveaux d'eau, profils par planète) + mesure automatique (B1, B3) | 2 à 3 sessions |
| 3 | Éditeur visuel + recalcul partiel (lignes, mucus, règles) + contrôles (A3, A4, B5) | 3 à 4 sessions |
| 4 | Rapport d'équilibrage + réglage des 12 planètes (B6) | 2 à 3 sessions |
| 5 | Rendu en direct WebGL2 dans le client, zoom K4210 (P1), repli images | 3 à 5 sessions |
| 6 | Branchement serveur (trajets, front de l'Essaim) + export (A5, P2) | 2 sessions |
| **Total** | | **environ 14 à 20 sessions** |

On peut avancer par morceaux utiles dès le début :

- l'étape 1 suffit déjà pour le mucus vivant du front de l'Essaim ;
- l'étape 2 suffit pour une marée qui compte, avec les images actuelles.

## 6. Questions à trancher

1. **Force de la marée** : quel seuil ? Proposition : 30 % des trajets changés de plus de 15 %, et au moins 2 axes majeurs qui changent de route.
2. **Marée progressive** : combien de paliers par jour (6 ? 8 ?), et à quelle heure fixe ou décalée selon la planète ?
3. **Profils de saison** : quelle planète est glacée, tempérée ou aride ? On part des biomes actuels ou on redistribue ?
4. **Équilibrage** : tolérance de 10 % entre planètes, ou planètes volontairement plus dures ?
5. **Rendu en direct (P1)** ou garder des tuiles précalculées (zoom limité à K421) ?
6. **Garder la géographie actuelle** (continents, côtes, noms) et seulement la rendre modifiable, ou **régénérer** les planètes avec le nouvel outil ?
7. **Ordre** : commencer par la marée (stratégie) ou par les couches et le mucus (front de l'Essaim) ?
