# Audit autocritique des animations de la carte Planète

06/12/2026. Ce document passe en revue les animations que j'ai faites pour la maquette v4 PC : les planches « Dangers de la carte » et
« Dangers de la carte · suite », décisions D703 à D713. Il est rédigé par la conversation qui les a produites, à la demande de Jonathan.

**Méthode.**
- Chaque planche a été figée à trois instants (0,4 s, 1,6 s et 3,1 s), puis j'ai comparé les vignettes.
- J'ai aussi mesuré le code produit : filtres, éléments animés, et comportement avec le réglage « moins de mouvement ».

**Limites.**
- Je n'ai pas regardé les animations tourner en continu à 60 images par seconde. La fluidité et les saccades ne sont donc pas jugées.
- Rien n'a été essayé dans le vrai jeu ni à tous les niveaux de zoom.

## Corrigé pendant l'audit

- **Le réglage « moins de mouvement » n'arrêtait pas tout.**
  - Le problème : il coupait les animations CSS, mais pas les 3 animations SVG (la surface de la radiation, la turbulence du nuage
    magnétique).
  - La correction : la planche les met en pause quand le système demande moins de mouvement.
  - La vérification : avec ce réglage, les 6 zones de la planche « suite » sont en pause ; sans lui, aucune.
  - Publié en version 1796552673-1204.

## Problèmes de fond (à trancher avant de coder)

1. **Trop cher pour une carte de jeu.**
   - Une seule planche de 13 zones contient 33 filtres de bruit (feTurbulence) et 21 déformations (feDisplacementMap).
   - Les zones de la planche « suite » animent jusqu'à 282 éléments (la pluie) et 105 (le vent).
   - Un filtre posé sur un groupe dont l'intérieur bouge est recalculé à chaque image. Sur la vraie carte, avec plusieurs zones à
     l'écran et le zoom jusqu'à 3,2 px par unité, ça risque de saccader, surtout sur un PC modeste.
   - Piste pour le code :
     - calculer une fois les textures de bruit (image ou canvas) au lieu de les recalculer en direct ;
     - limiter le nombre de zones animées en même temps ;
     - arrêter les zones hors de l'écran.
   - Ce point n'est pas mesuré dans le jeu : c'est une estimation à vérifier.
2. **Les événements « d'un instant » tournent en boucle.**
   - Explosion, point d'impact et séisme sont décrits comme « un instant », mais ils se répètent sans fin toutes les 4 à 6 s.
   - Sur une carte, une explosion qui revient sans cesse ressemble à plusieurs explosions et attire l'œil en permanence.
   - Proposition : jouer l'événement une fois quand il arrive, puis laisser une trace calme (cratère, fissures, fumée qui retombe).
3. **Toutes les zones bougent en même temps.**
   - Les cycles vont de 2,6 à 7 s, sans règle commune. Quand plusieurs dangers sont sur la carte, rien ne ressort et l'ensemble s'agite.
   - Proposition :
     - un rythme lent par défaut ;
     - l'animation complète seulement pour la zone choisie ou celle qui menace ta flotte ;
     - une échelle de durées partagée (par exemple lent 8 s, moyen 4 s, bref 1 s).
4. **Trop de cercles et d'ellipses en pointillés.**
   - Séisme, point d'impact, nuage magnétique (ellipse) et explosion (anneau) utilisent tous un cercle ou une ellipse, souvent en
     pointillés.
   - Or un halo autour d'un repère veut déjà dire « choisi » (la grammaire de la planche). Le cercle finit par ne plus rien dire.
   - Proposition : réserver le cercle au choix et au point d'impact, et retirer les autres.

## Défauts par animation (vus sur les vignettes)

| Animation | Ce qui va | Ce qui ne va pas |
|---|---|---|
| Horde | Lisible, respire doucement | Rien de notable |
| Tempête | Spirale nette, éclairs | Presque la même image que le cyclone |
| Cyclone | Spirale et œil | On le confond avec la tempête : seule la taille change |
| Nuage magnétique | Couleur propre (violet) | Trop chargé : nuage, ellipse en pointillés et éclairs en même temps |
| Brouillard | Bord doux | Ne bouge presque pas ; ressemble à une tache grise |
| Fumées de pollution | Sens de dérive | Presque invisibles sur fond sombre, trop pâles |
| Incendie | Flammes vivantes | Plus petit que le triangle du repère, qui le cache en grande partie |
| Explosion | Les trois temps se lisent (anneau, lueur, fumée) | Tourne en boucle (voir point 2) ; anneau en trop (point 4) |
| Coulée | Lave et traînée convaincantes | Le repère cache la tête de la coulée |
| Inondation | Eau claire | Bord blanc « mousseux » qui fait bruit ; bouge très peu |
| Éboulement | Rochers qui tombent | Rien de notable |
| Séisme | Fissures qui tremblent | Les fissures ne se voient qu'à un instant sur trois ; l'ellipse en pointillés prend toute la place |
| Vers | Lueur rouge sous le sol | Le corps en anneaux ressemble à une chaîne ou à des bulles |
| Aurore boréale | Belle, lente, lisible | Rien de notable |
| Point d'impact | Viseur clair, météore | Rien de notable |
| Radiation | Zone verte transparente, ondes lentes (D713) | Rien de notable depuis D713 |
| Pluie | Irrégulière, vaste | 282 éléments animés : la plus coûteuse (point 1) |
| Neige | Vaste, s'estompe | Les plaques blanches font nuage ou brouillard ; les flocons sont trop petits pour dominer |
| Vent fort | Lignes fines, sens clair | Les bandes de sable marron font traînées sales |
| Balise de détresse | Simple, couleur de la flotte | Rien de notable |

## Sur ma façon de travailler

- **Le mucus.**
  - J'ai enchaîné cinq essais (D708, D709, D711, D712, puis abandon en D713). Je ne l'ai vu à l'échelle réelle du jeu qu'au quatrième.
  - Le premier rendu agrandissait l'image et doublait les boyaux.
  - J'aurais dû montrer tout de suite un essai à la vraie échelle, et dire plus tôt que l'image fixe du jeu n'offrait pas assez de
    matière pour une animation propre.
- **Des réglages trop timides, puis trop forts.**
  - Ondulation trop large, puis trop fine, puis plus visible ; « grouille » trop intense.
  - Je réglais à l'œil sur des images figées, sans voir le mouvement réel. Il faudrait une vidéo courte de chaque essai avant de le
    montrer.
- **Des corrections de lisibilité oubliées.**
  - La pluie était trop pâle sur la planche.
  - J'ai vérifié les gros plans isolés avant la planche entière, alors que c'est la planche qui compte.

## Ce que je propose de faire ensuite (à valider)

1. Différencier le cyclone de la tempête (œil marqué et bandes plus serrées, ou couleur propre).
2. Retirer les ellipses en pointillés du séisme et du nuage magnétique, et l'anneau de l'explosion.
3. Faire jouer explosion, impact et séisme une seule fois, puis laisser une trace calme.
4. Agrandir l'incendie et la tête de la coulée pour qu'ils dépassent du repère.
5. Fumées plus visibles ; neige avec des flocons plus présents et moins de plaques ; vent sans bandes marron.
6. Pour le code : une règle de coût (textures précalculées, nombre maximal de zones animées, arrêt hors de l'écran) et une échelle de
   durées commune.

## Suite donnée (06/12/2026, décision D714)

Jonathan a dit « oui, corrige » pour les points 1 à 5. Publié en version 1796553288-c23e.

1. **Cyclone** : un grand œil vide, où l'on voit la mer sous un voile, entouré d'un mur blanc ; des bandes plus fines et plus serrées. Il
   ne ressemble plus à la tempête.
2. **Cercles retirés** : plus d'ellipses en pointillés au nuage magnétique ni au séisme, plus d'anneau de choc à l'explosion.
3. **Événements joués une fois** : l'explosion, le point d'impact et le séisme ne tournent plus en boucle.
   - Après l'événement, la trace reste : brûlure ou cratère qui rougeoit lentement, fumée qui monte, fissures ouvertes.
   - Sur la planche, survoler la carte rejoue l'événement. C'est vérifié : les 3 événements se relancent.
4. **Taille** : l'incendie et la tête de la coulée dépassent maintenant du repère.
5. **Fumées, neige, vent** : fumées grises et plus opaques ; neige en flocons plus gros, avec moins de plaques ; vent sans bandes marron.

Le point 6 (coût dans le jeu, échelle de durées commune) relève du code et n'est pas encore décidé.

## Validation (06/12/2026, décision D721)

Jonathan a validé toutes les animations, sauf le séisme. Celui-ci est refait : plus de secousse ni de cailloux qui sautent. Des ondes douces
se répandent depuis l'épicentre autour d'une faille qui s'ouvre une fois puis reste immobile. Le point 6 reste à décider.

Puis (06/12/2026, décision D722) : Jonathan a validé toutes les animations, séisme compris.
