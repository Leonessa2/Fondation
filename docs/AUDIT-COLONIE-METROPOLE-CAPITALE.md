# Audit des pages de la Colonie, de la Métropole et de la Capitale (PC)

24/12/2026, fait par Claude à la demande de Preda. Des notes, puis des propositions.

**Suite donnée le 24/12** : Preda a accepté les cinq étapes, faites en local (D1760 à D1764, branche `pages-pc`). Les notes ci-dessous sont celles d'**avant** ces changements.

**Ce qui a été vu** : 52 pages et leurs onglets principaux, en 1366 × 768 ; les plus importantes aussi en 1024 × 768 et 1920 × 1080. Sur une copie du site (la version de ce matin), avec quatre comptes de ligues différentes. Gestes essayés : fabriquer, retaper, remplir un panier, préparer une vente, défiler, ouvrir le visiophone.

**Ce qui n'a pas été vu** : le Tiki Bar (fermé à ce moment-là), un vrai joueur en train de jouer, les écrans de prise en main. Les bases d'essai ont été remplies à la main : une page peut être plus ou moins pleine chez un vrai joueur.

## Les notes

| Zone | Praticité | Beauté | Facilité | Note |
|---|---|---|---|---|
| Colonie (23 pages) | 6,6 | 7,1 | 6,6 | **6,8 / 10** |
| Métropole (15 pages) | 7,1 | 8 | 7,5 | **7,5 / 10** |
| Capitale (14 pages) | 6,7 | 7 | 6,7 | **6,8 / 10** |
| **Ensemble** | **6,8** | **7,4** | **6,9** | **7 / 10** |

Chaque note de zone est la moyenne de ses pages. L'audit du 23/12 donnait 8 à l'ergonomie sur PC et 7 à la beauté de la base. Le jeu n'a pas baissé : cette fois, chaque page a sa note, et les pages faibles pèsent autant que les bonnes.

**En trois phrases.** Le jeu a une vraie identité, et la Métropole est au niveau d'un grand jeu. Ce qui le retient n'est pas le style : c'est la place. L'action principale est souvent sous le premier écran, et trois ou quatre pages n'ont pas reçu le soin des autres.

## Ce qui ne va pas

### À corriger vite : de vrais défauts

1. **Le bouton « Commander » se lit mal dans sept boutiques.** Il est écrit en blanc sur la couleur de la marque : presque invisible sur le vert de Coop Minière et de Latter (contraste 1,2 pour 4,5 conseillé), faible sur AstroCasse, Le Bazar, CoyoTech, Defense Steel et Agency. `Enseigne.svelte`, ligne 898.
   ![Le bouton Commander](captures-audit-2026-12-24/1-bouton-commander.jpg)
2. **Lance-missiles : « Voir » et « Tirer » sont collés en haut de leur bouton.** `LanceMissiles.svelte`, ligne 171.
   ![Les boutons Voir et Tirer](captures-audit-2026-12-24/2-voir-tirer.jpg)
3. **Deux noms techniques visibles** : « scories_chargees » (Entrepôt, Comptoir) et « missile_court » (Fusionneur).
4. ~~Le Bazar affiche « Provisoire · outil de développement » au joueur.~~ **Erreur de l'audit** : seuls les administrateurs voient cette mention, et mon compte d'essai en était un.
5. **Fonderie, bloc Stockage** : le Lingot de fer y est écrit trois fois, l'alliage et le cuivre deux fois.
6. **Des places libres sont encore dessinées**, alors que Preda n'en veut plus (D1551) : Centrale, Recycleur, Fusionneur, Chantier, onglets Stockage.
7. **Périmètre** : « Prêt » en vert alors que les contre-mesures sont à sec ; « Rapport détaillé· nouveau » avec une espace en moins.
8. **Sellr** : la hausse est en orange et la baisse en bleu. Le Bureau de change, lui, met la hausse en vert et la baisse en rouge.
9. **Chantiers planétaires** : le premier rang est écrit « 1e » au lieu de « 1er ».
10. **Façonneuse, à vérifier** : la ligne dit « En production (en parallèle) » et l'en-tête « À l'arrêt, 0 ligne en production ». Vu sur ma base d'essai seulement.

### Le vrai frein : l'action est sous l'écran

- En 1366 × 768, le contenu commence vers 400 à 460 px et l'inventaire prend 65 px en bas : il reste **250 à 300 px utiles**.
- À l'Assembleuse et au Constructeur, le bouton « Fabriquer » est vers **1 100 à 1 190 px**, sous la machine à l'arrêt, la commande spéciale et les commandes. C'est pourtant ce qu'on vient y faire.
  ![L'Assembleuse à l'ouverture](captures-audit-2026-12-24/4-assembleuse-premier-ecran.jpg)
- Quand on défile, la barre des bâtiments reste, mais **le nom de la page et ses onglets partent**. À la Capitale, même la barre des services part.
- À la Métropole, une seule rangée de boutiques se voit : le niveau, la puissance, la défense et les PV de la ville passent avant.
- Au clavier, il faut passer 83 éléments avant « Fabriquer » au Constructeur.

### Les pages à reprendre

- **Chantiers planétaires (4,5)** : 8,6 écrans de haut, 278 boutons, le même formulaire répété sur chaque carte, le nom de la région répété dans chaque titre et le niveau illisible sur les photos claires.
  ![Chantiers planétaires](captures-audit-2026-12-24/3-chantiers-planetaires.jpg)
- **Gare (5,2)** : sept sujets empilés en formulaires, sans image du train ni des wagons.
  ![La Gare](captures-audit-2026-12-24/5-gare-page-entiere.jpg)
- **Usines et Composants de la Capitale (5,5)** : deux pages qui disent presque la même chose, surtout avec des zéros.
- **Fonderie (5,8)** : la Refonte est une liste de neuf lignes sans image, avec des noms répétés.
- **Façonneuse et Fusionneur (6)** : l'entrée et la sortie montrées deux fois ; un long bloc « Plan » en étiquettes.
- **Defense Steel (6,3)** : 5,5 écrans, et 38 vignettes pour seulement 21 images différentes.

### La beauté : ce qui casse l'harmonie

- **Les images d'objets viennent de mondes différents** : fonds blancs, noirs, photos réelles, un schéma scolaire pour le Régulateur, une vieille presse à fleurs pour la Façonneuse, aucune image pour le Panneau composite.
- **La scène 3D des ateliers, le plus beau de la page, est tout en bas** (vers 1 350 à 1 900 px), alors que le haut montre une photo.
- **Trois styles d'onglets** à la Capitale : soulignés, encadrés en violet, collés en barre.
- **De grands vides à droite** : Excavation, Raffinerie, Chantier, Caserne, Radar ; et sur l'accueil, un trou sous l'ancien combat.
- **La même chose écrite plusieurs fois** : l'état 100 % trois fois par page, les flottes possibles deux fois au Spatioport.

### Ce qu'il ne faut pas toucher

Les enseignes et leurs slogans ; les accueils de la Métropole et de la Capitale ; Sellr, avec le total après taxe qui reste visible dès qu’on coche un objet ; le Labo ; la carte « Niveau 7 → 8 » avec Retaper en un clic ; « À faire » avec son bouton direct ; la recherche « Où trouver… » ; le plan de montage 3D du Constructeur.

## Les améliorations proposées

Rien ici ne change le titre de 48 px, l'espacement de l'en-tête ni le halo « Base » (D737).

### 1. Petites corrections
Les dix défauts ci-dessus. Peu de risque, effet immédiat.

### 2. Remonter l'action (le plus gros gain)
- **Un bandeau fin au défilement** : le nom, les onglets et le bouton principal restent sous la barre des bâtiments ; pareil pour la barre des services de la Capitale.
- **Fabriquer d'abord** à l'Assembleuse et au Constructeur : la liste et le bouton en premier, puis une seule ligne repliée pour la commande spéciale et les commandes.
- **Métropole : les boutiques d'abord**, les chiffres de la ville dans l'onglet Composants.

### 3. Reprendre les pages faibles
- **Chantiers** : une ligne par chantier (image, niveau, jauge) ; un clic ouvre le seul formulaire de don. Sans doute deux écrans au lieu de neuf.
- **Gare** : le train dessiné en haut avec ses wagons, puis trois onglets, Train, Ravitailler, Fret.
- **Capitale** : fondre Usines et Composants en une seule page.
- **Fonderie** : la Refonte en cartes avec image, une par métal obtenu.
- **Catalogues** : ranger les petites familles côte à côte, au lieu d'une rangée entière pour un seul objet.

### 4. L'harmonie des images
- Le **même fond sombre** pour toutes les images d'objets, et une image propre à chaque arme, munition et armure de Defense Steel (images libres, comme d'habitude).
- Un seul style d'onglets partout.

### 5. Trois idées neuves
- **La scène 3D dans la bannière** des quatre ateliers, à la place de la photo. Les commandes restent premières (D1432), et une image fixe prend le relais sur les petites machines.
- **« Refaire »** : les trois dernières fabrications en vignettes, relancées d'un clic. Pour les gestes qu'on répète tous les jours.
- **La page suit l'état du bâtiment** : bannière éteinte et froide à l'arrêt, allumée et chaude en production. On voit l'état sans le lire, et on peut retirer un des trois « 100 % ».

### Dans quel ordre
D'abord 1, puis 2. À mon avis, ces deux étapes amèneraient la Colonie autour de 7,5. Ensuite Chantiers et Gare, puis les images.

## La note de chaque page

### Colonie
| Page | Praticité | Beauté | Facilité | Note |
|---|---|---|---|---|
| Accueil de la base | 7 | 6 | 7 | **6,7** |
| Commandement | 7 | 7 | 7 | **7** |
| Centrale | 7 | 7,5 | 6,5 | **7** |
| Entrepôt | 7,5 | 7 | 7,5 | **7,3** |
| Quai | 7 | 7,5 | 7,5 | **7,3** |
| Bourse | 7 | 7 | 6,5 | **6,8** |
| Excavation | 7 | 7 | 7 | **7** |
| Raffinerie | 7,5 | 7,5 | 7,5 | **7,5** |
| Fonderie | 5,5 | 6,5 | 5,5 | **5,8** |
| Façonneuse | 6 | 6,5 | 5,5 | **6** |
| Assembleuse | 6 | 7,5 | 6 | **6,5** |
| Constructeur | 6 | 8 | 6 | **6,7** |
| Cuisine | 6,5 | 7 | 6,5 | **6,7** |
| Chantier | 6,5 | 6,5 | 6,5 | **6,5** |
| Labo | 8 | 8 | 8 | **8** |
| Fusionneur | 6 | 6,5 | 5,5 | **6** |
| Recycleur | 7,5 | 7,5 | 8 | **7,7** |
| Spatioport | 6 | 7 | 6,5 | **6,5** |
| Périmètre | 7 | 7,5 | 6,5 | **7** |
| Caserne | 6 | 7 | 7 | **6,7** |
| Lance-missiles | 6,5 | 7 | 7 | **6,8** |
| Radar | 5,5 | 7,5 | 7 | **6,7** |
| Gare | 5 | 6 | 4,5 | **5,2** |

### Métropole
| Page | Praticité | Beauté | Facilité | Note |
|---|---|---|---|---|
| Accueil de la Métropole | 7 | 9 | 7,5 | **7,8** |
| Repair | 7,5 | 8 | 8,5 | **8** |
| Sellr | 8,5 | 8,5 | 8,5 | **8,5** |
| LePlein | 8 | 9 | 8 | **8,3** |
| Le Comptoir | 6,5 | 7,5 | 7 | **7** |
| Coop Minière | 6,5 | 8 | 7 | **7,2** |
| Agency | 6 | 7,5 | 6,5 | **6,7** |
| Le Bazar | 7 | 7,5 | 7,5 | **7,3** |
| Latter Electronics | 8 | 8,5 | 8,5 | **8,3** |
| Centre de Recyclage | 7,5 | 8 | 7,5 | **7,7** |
| CoyoTech | 7,5 | 8,5 | 8,5 | **8,2** |
| Open Security | 7,5 | 8,5 | 7,5 | **7,8** |
| Defense Steel | 5,5 | 7 | 6,5 | **6,3** |
| AstroCasse | 7 | 8 | 7,5 | **7,5** |
| Onglet Composants | 6 | 6,5 | 5,5 | **6** |

### Capitale
| Page | Praticité | Beauté | Facilité | Note |
|---|---|---|---|---|
| Accueil de la Capitale | 8 | 8,5 | 8 | **8,2** |
| Chambre de Commerce | 8 | 8 | 8 | **8** |
| Floresance | 7 | 6 | 6,5 | **6,5** |
| Bureau de change | 8 | 7 | 8 | **7,7** |
| Régie des réseaux | 7,5 | 7 | 7 | **7,2** |
| Chantiers planétaires | 3,5 | 6 | 4 | **4,5** |
| Preum's | 7 | 7,5 | 7 | **7,2** |
| Classements | 8 | 7,5 | 8 | **7,8** |
| Avis de recherche | 6,5 | 6,5 | 7,5 | **6,8** |
| EDG | 6,5 | 8 | 6 | **6,8** |
| Parlement | 6 | 7 | 6,5 | **6,5** |
| Décrets et registre | 7 | 7,5 | 7 | **7,2** |
| Usines | 5,5 | 6 | 5 | **5,5** |
| Onglet Composants | 5,5 | 6 | 5 | **5,5** |
