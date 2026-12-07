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
- **Contrôle (demande de Jonathan, 07/12)** : à pleine marée, **environ 50 % des trajets** de référence changent nettement (plus de 15 %), et cela **dans chacune des 4 saisons**, sur chaque planète. Au moins 2 axes majeurs (reliant deux Métropoles ou une Métropole et la Capitale) changent de route entre marée basse et pleine marée.
- **Effet sur le front de l'Essaim** : la marée coupe ou ouvre aussi les routes des Rampants. À pleine marée, une couvée isolée par l'eau se tourne vers un autre fort, ce qui laisse un **répit** au bastion qu'elle assiégeait. Ce répit est l'occasion de le ravitailler et de le réparer.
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

### B7. Des zones d'événements à des endroits précis (demande de Jonathan, 07/12)

- L'outil marque sur la carte **où chaque type d'événement peut apparaître**, d'après le relief, le sol et l'eau. Quelques exemples :

  | Événement | Où il peut apparaître |
  |---|---|
  | Épave | Côtes et estrans découverts à marée basse |
  | Coulée de boue | Pentes de montagne humides, surtout en saison des pluies ou en automne |
  | Coulée de magma | Flancs volcaniques |
  | Lac gelé qui cède | Lacs gelés, en fin d'hiver |
  | Gisement qui affleure | Zones de roche, après une coulée |

- Deux façons de placer un événement :
  - **zones** : le jeu tire un endroit au hasard dans la zone autorisée ;
  - **points précis** : posés à la main dans l'éditeur, pour un événement scénarisé.
- Une **coulée peut fermer un axe pour un temps**. Elle compte alors dans les trajets et dans l'équilibrage, comme la marée.
- **Contrôle** : chaque planète a des zones pour chaque type d'événement prévu par son profil, et aucune zone n'est posée sous le mucus, sur une ligne de train ou sur une base.

### B8. Connaître le relief partout, pour le décor des combats (demande de Jonathan, 07/12)

- Pour tout point de la carte, le jeu sait dire :
  - l'altitude et la pente ;
  - le type de sol ;
  - la présence d'eau et la saison ;
  - le mucus ;
  - les éléments proches (falaise, forêt, côte).
- Le rendu de combat s'en sert pour choisir son décor : une attaque en montagne montre des montagnes, une attaque sur la côte montre la mer et la marée du moment.
- Cette fiche de lieu sert aussi à la vue Lieu et à la vue Surface.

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

### P3. Un seul moteur pour les 12 planètes (réponse à Jonathan, 07/12)

Jusqu'ici, chaque planète a été fabriquée presque à la main : scripts relancés, retouches, vérifications à l'œil. **Ce n'est pas la bonne méthode pour 12 planètes.**

Proposition : construire **un seul moteur** qui sert pour les 12 planètes.

- **Entrée** : une graine et un fichier de réglages par planète (profil de saison, force de la marée, volcans ou non, difficulté, événements autorisés).
- **Sortie** : toutes les couches, les repères, les zones d'événements, les trajets et le rapport d'équilibrage.
- **Les mêmes contrôles pour toutes les planètes** (marée à 50 %, saisons, équilibrage, règles D199, D222, D291, D292).
- **Un travail fait une fois.** On règle la marée sur Teide, et les 11 autres en profitent en relançant le moteur, sans refaire le travail à la main. Seules les retouches propres à chaque planète restent à faire, dans l'éditeur.
- **Un rendu en direct (P1)** commun à tout le jeu : il n'y a plus de tuiles à fabriquer pour chaque planète.

La méthode change :

- **Avant** : on fabrique 12 cartes une par une.
- **Après** : on fabrique un moteur, puis on règle 12 planètes.

Le coût de départ est plus élevé, mais chaque amélioration est gratuite pour les 12 planètes.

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

1. ~~Force de la marée~~ : **réglé par Jonathan le 07/12**. Environ 50 % des trajets changent à pleine marée, dans chaque saison.
2. **Marée progressive** : combien de paliers par jour (6 ? 8 ?), et à quelle heure fixe ou décalée selon la planète ?
3. **Profils de saison** : quelle planète est glacée, tempérée ou aride ? On part des biomes actuels ou on redistribue ?
4. **Équilibrage** : tolérance de 10 % entre planètes, ou planètes volontairement plus dures ?
5. **Rendu en direct (P1)** ou garder des tuiles précalculées (zoom limité à K421) ?
6. **Garder la géographie actuelle** (continents, côtes, noms) et seulement la rendre modifiable, ou **régénérer** les planètes avec le nouvel outil ?
7. **Ordre** : commencer par la marée (stratégie) ou par les couches et le mucus (front de l'Essaim) ?

### Réponses de Jonathan (07/12)

- **Rampants** : ils suivent les mêmes chemins que les véhicules terrestres. Les **hordes volantes** ne subissent pas la marée.
- **Grand nid** : il peut être éradiqué.
- **Types de zerg**
  - Chaque planète a son type de zerg.
  - Un zerg qui colonise toute sa planète se répand aux autres planètes du système. Il y est l'ennemi du zerg local.
  - → Le moteur doit gérer **plusieurs essaims par planète**, chacun avec ses couvées et son mucus.
- **Seule mauvaise fin**
  - Une planète entièrement colonisée (bastions, Métropoles, Capitale, Superviseurs) déclenche l'arrivée des **purificateurs**.
  - Ils détruisent la planète.
  - Sa race de zerg est alors projetée sur les autres planètes du secteur.
- **Budget de la Capitale** : chaque catégorie est votée au parlement par les joueurs.
- **Base active dans le mucus** : elle est attaquée très souvent. Le joueur est lourdement handicapé, mais continue de jouer.
- **Métropole vaincue** : elle peut devenir inaccessible.
- **Sabotage entre planètes** : au maximum possible.
- **Forts** : placés par le moteur, pour l'équilibrage.
- **Équilibrage** : écart minimal entre les planètes d'un même système.
- **Types de planète** (glacée, tempérée, aride) : reconnaissables à leur aspect. Certaines ont d'autres spécificités.
- **Vue de combat** : le système existant. Le joueur regarde le replay. La fiche de relief (B8) lui fournit le décor.
- **Pression du front** : une tâche commune. Celui qui n'y participe pas est pénalisé.
- **Véhicule immobilisé**
  - Laissé dans une marée montante, ou pris en partie dans des sables mouvants (événement), il reste bloqué jusqu'à la fin de la marée ou de l'événement.
  - Le joueur peut aussi payer le remorquage à la Métropole.
- **Marée** : elle monte sur plusieurs heures, reste fixe un temps, puis se retire. Quand un côté monte, l'autre descend.

### Cycle de marée recommandé (à valider)

Le cycle dure 24 h. Les deux côtés d'une planète marchent en miroir.

| Durée | Côté A | Côté B |
|---|---|---|
| 3 h | monte (6 paliers de 30 min) | descend (6 paliers) |
| 9 h | pleine marée, fixe | basse, fixe |
| 3 h | descend (6 paliers) | monte (6 paliers) |
| 9 h | basse, fixe | pleine marée, fixe |

- **6 paliers de 30 minutes** par passage : un trajet change de façon visible toutes les demi-heures. Le joueur voit venir la fermeture d'un axe, sans que la carte change sous ses roues à chaque minute.
- Les 9 h fixes laissent jouer de longues sessions sur une carte stable.
- La règle des 50 % s'applique à la pleine marée de chaque côté.

### Front de l'Essaim : questions encore ouvertes (planche « Portée »)

8. ~~Grand nid~~ : réglé, il peut être éradiqué.
9. ~~Budget~~ : réglé, vote au parlement.
10. ~~Base occupée~~ : réglé, assiégée très souvent, jamais perdue.
11. ~~Sabotage~~ : réglé, au maximum possible.
12. ~~Déplacer couvées et Superviseurs~~ : couvert par le moteur de cartes (B5).

### Trous repérés le 07/12, pas encore abordés

13. ~~Forts~~ : réglé, placés par le moteur.
14. ~~Rampants~~ : réglé, mêmes chemins que les véhicules ; les hordes volantes ignorent la marée.
15. **Heure de la pleine marée** : la même pour tous les joueurs d'un serveur, ou décalée selon la planète ? Un joueur absent à pleine marée ne doit pas tout perdre.
16. ~~Combat~~ : réglé, replay du système existant.
17. **Ce que le front pèse sur la fin du serveur** : un barème précis.
18. **Quand on inscrit tout cela dans DECISIONS** : une fois les questions 8 à 11 tranchées, dans la plage D700–D799.

### Questions nées des réponses du 07/12

19. **Les types de zerg** : en quoi diffèrent-ils ? Vitesse, part de volants, tenue au gel ou à l'eau, forme du mucus ? Le moteur doit le savoir pour calculer leurs routes.
20. **Les purificateurs** : que deviennent les joueurs de la planète détruite (bases, véhicules, argent) ? Ont-ils un délai pour fuir ?
21. **Une planète libérée** : une fois le grand nid éradiqué, que devient le mucus ? Un zerg voisin peut-il revenir ?
22. **La tâche commune** : laquelle (livrer le front, défendre un fort, financer), et quelle pénalité pour qui ne participe pas ?
23. **Une Métropole tombée** : où vont les bases qui lui étaient rattachées ? Peut-on la reprendre ?
24. **Un véhicule immobilisé** : peut-il être attaqué pendant qu'il est bloqué ? Combien coûte le remorquage ?
25. **Les hordes volantes** : comment les forts s'en défendent-ils ?
26. **Le cycle de marée proposé** (3 h de montée, 9 h fixes, en miroir) : est-il validé ?

### Réponses de Jonathan (07/12, suite)

- **Cycle de marée** : validé.
- **Pas de mouvement en direct.**
  - Marée : un changement d'image toutes les 3 h suffit.
  - Mucus : il suffit de voir qu'il s'est agrandi.
- **Rendu** : préférence pour des images précalculées, en choisissant les niveaux de zoom gardés. P1 (dessin en direct) passe donc en option.
- **Types de zerg** : ils diffèrent par le nom, la couleur, les stats et l'aspect du mucus. Chacun a des unités volantes, souterraines, de masse, résistantes, etc.
- **Ver de nidus** : une couvée crée un tunnel derrière le front, pour attaquer un fort par l'arrière ou un autre fort.
  - → Le moteur marque les zones où un ver de nidus peut sortir (B7).
- **Mucus lié à sa couvée**
  - Quand la couvée tombe, son mucus disparaît. Plus de couvée, plus de mucus.
  - Un zerg voisin peut ensuite s'implanter, et la guerre reprend.
  - → Il faut **un calque de mucus par couvée**.
- **Aucun bâtiment n'est détruit** : pris par le zerg, il tombe à 0 %, devient corrompu et inopérant. On peut le reprendre.
  - → La carte doit pouvoir montrer chaque bâtiment **corrompu**.
- **Ravitaillement des forts**
  - La Capitale ravitaille les forts : taxes, usines.
  - Le parlement peut réduire cet effort. Les joueurs ravitaillent alors eux-mêmes.
  - Les joueurs doivent toujours aider, sinon le front s'effondre et les attaques sur leurs bases augmentent.
- **Métropole tombée** : on peut la sauver. En attendant, les joueurs passent par une autre Métropole.
- **Véhicule bloqué** : il peut être attaqué. Le prix du remorquage sera équilibré plus tard.
- **Tourelles** : forts et bases ont des emplacements de tourelles terrestres et anti-air dans leur périmètre.
  - → Le moteur doit laisser la place libre autour.

### P1 révisé : images par couches (recommandation)

Les images sont faites à l'avance. Le joueur ne télécharge que les tuiles visibles à l'écran. Le chargement n'est donc pas plus lourd qu'aujourd'hui. Ce qui pèse, c'est le **stockage sur le serveur** et le **temps de fabrication**.

**1. Le fond sans mucus, une version par saison.**

**2. La marée ne refait que les tuiles qui changent.**
- Avec le cycle validé, il n'y a que 2 états de marée (côté A plein, côté B plein), changés toutes les 3 h si l'on veut un état intermédiaire.
- Seules les tuiles côtières sont refaites. Les autres sont communes aux deux états.

**3. Un calque de mucus transparent par couvée**, posé par-dessus le fond.
- Le serveur le regénère quand la couvée grandit ou recule, par exemple toutes les heures.
- Quand la couvée tombe, on retire le calque.
- La couleur et l'aspect du mucus dépendent du type de zerg, et plusieurs types peuvent coexister sur une même planète.

**4. Les niveaux de zoom, au choix.**

Poids mesuré : la tuile K42 de Teide fait 160 Mo pour un état.

| Niveau | Par état et par planète | 12 planètes, environ 8 états |
|---|---|---|
| K421 | environ 1 Go | environ 100 Go |
| K4210 complet | environ 7 Go | environ 700 Go |

Le K4210 complet est **trop lourd**. Pour l'avoir quand même, deux voies :
- **(a)** K4210 seulement autour des lieux où l'on regarde de près : bases, forts, Métropoles, couvées. C'est environ 5 % de la surface, soit environ 35 Go.
- **(b)** Dessiner seulement ce dernier niveau sur l'appareil, sur une petite zone.

27. **Le zoom K4210** : choisir entre (a), K4210 autour des lieux seulement, et (b), dessiné sur l'appareil pour ce seul niveau.

### Décisions de Jonathan (07/12, fin)

- **Zoom maximal : K421.** Le K4210 est abandonné, et la question 27 est réglée.
- **Bastions et bastions de repli** : le moteur place, pour chaque front de couvée :
  - un bastion au bord du mucus ;
  - plus loin, sur la ligne de train et sur terre ferme dans tous les états, un **bastion de repli** qui borne l'avancée si le premier tombe (planche « Repli »).
  - Les deux ont la place pour des tourelles terrestres et anti-air dans leur périmètre.
- **Équilibrage par système** (BIBLE) :

  | Système | Planètes |
  |---|---|
  | Hélia | Aliare, Teide, Celean |
  | Orvande | Veyra, Jademe, Ossane |
  | Kessir | Méride, Naesepe, Thalys |
  | Ysmar | Aurèle, Lazuria, Opaline |

- **Profils de saison** : glacé, tempéré ou aride, déduit de l'aspect actuel de chaque planète.

### Décisions finales avant le lancement (07/12)

- **Géographie refaite entièrement** par le moteur. **Aucune planète ne ressemble à une autre** : la graine et les réglages de chaque planète doivent donner des formes vraiment différentes (continents, archipels, côtes, montagnes).
  - Le relief est conçu dès le départ pour la marée : gués, chaussées et basses terres placés pour atteindre la règle des 50 %.
- **Première planète : Teide**, puis le reste du système Hélia (Aliare, Celean).
- **Le jeu est en développement, pas ouvert au public** : on peut tout changer (emplacements, bases, lignes), sans reprise des données existantes. La mise en production reste soumise à l'accord de Jonathan.
