# Décisions D150 à D299 — Cartes (et Cartes des six autres planètes, D260+)

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.

### Cartes version 3 (conversation « Cartes v3 », 02/12/2026) — aperçu de Teide, en attente de l'avis de Jonathan
### Cartes v3, troisième aperçu (02/12/2026, après le message de Jonathan de 12 h 25)
### Cartes v3, quatrième aperçu (02/12/2026, après le message de Jonathan de 13 h 47)
### Cartes v3, cinquième aperçu (02/12/2026, après le message de Jonathan de 15 h 26)
### Cartes v3, sixième aperçu (02/12/2026, après le message de Jonathan de 16 h 32)
### Cartes v3, septième aperçu (02/12/2026, après le message de Jonathan de 17 h 17)
### Plage D400 à D499 : réservée à la conversation « Interface » (03/12/2026)
## Cartes des six autres planètes du secteur Hélia (conversation « Cartes des six autres planètes », D260 à D299)

**D150 · 01/12/2026 · Armement sol-air** (règle Q-D123, accord de Jonathan) : une flotte terrestre ne peut intercepter ou attaquer
un appareil aérien que si elle porte un **armement sol-air** (module à installer). Sans lui, « Intercepter » est grisé sur une cible aérienne,
avec la raison affichée. Le Buggy de démo n'en a pas : dans la maquette, il ne peut plus intercepter le raid aérien de Tarik.

**D151 · 01/12/2026 · Dangers dessinés par leur forme, selon le niveau de zoom** (remplace les cercles de D124–D125) :
chaque danger a une forme à lui, animée, et n'apparaît qu'au zoom où il sert.
| Danger | Forme | Zoom d'affichage | Qui est gêné |
|---|---|---|---|
| Tempête | spirale de nuages qui tourne et avance (cap et vitesse affichés) | 1 et 2,5 | aériens −50 % de vitesse, terrestres −30 % |
| Nuage magnétique | rubans d'aurore qui ondulent, lignes de parasites | 1 et 2,5 | radars brouillés : flottes et alertes invisibles dedans ; aériens sans pilote automatique (+25 % de durée) |
| Fumées de pollution | masse opaque brun-gris qui dérive | tous | personne n'y voit : terrain, colonies et flottes cachés (« ? ») ; on peut y passer |
| Coulée | langue incandescente, front lumineux et chevrons qui avancent, heure de coupure de la route | 2,5 et plus | terrestres : cases recouvertes = infranchissables |
| Vers | sol qui se soulève en ondes et sillons (sable, cendre ou glace selon la planète) | 2,5 et plus | terrestres (règle D124) |
| Horde de Grouillants | nuée de centaines de petites bêtes + trajet prévu en chevrons qui s'estompent (+5, +10, +15 min) | 6 et plus, ou dès qu'une flotte terrestre est choisie | terrestres (règle D125) |
Les hordes suivent un circuit fixe, connu d'avance : c'est une information d'itinéraire, utile seulement aux véhicules au sol.
Aperçu : maquettes/cartes_concepts/dangers_par_zoom.webp.

**D152 · 01/12/2026 · Fumées de pollution et nuages magnétiques** (nouveaux, demande de Jonathan) : les fumées viennent des zones
industrielles (raffineries, Métropoles) et dérivent avec le vent ; elles rendent une zone **complètement illisible**, sans bloquer le passage.
Les nuages magnétiques naissent des alignements et des tempêtes solaires ; ils brouillent les radars et la navigation des aériens.
Les deux se déplacent lentement et durent quelques heures (chiffres de démo).

**D153 · 01/12/2026 · Marées : la lune ouvre de petits raccourcis, le face-à-face les grands** (règle Q-OBST n°1) : chaque carte a des
**gués** posés dans les détroits et les baies, là où ils font gagner le plus de route.
- **Gués de lune** : ouverts quelques heures à chaque marée de lune (cycle de démo : 12 h, ouverts 3 h). Petits gains, réguliers.
- **Gués d'alignement** : ouverts seulement pendant un face-à-face avec une autre planète (D112) : les grands raccourcis.
- Chaque planète a sa version : Teide = grande marée (hauts-fonds découverts) ; Celean = nuit d'éclipse (détroits gelés) ;
  Aliare = sable qui se fige (les vers s'enfoncent) ; Dasihaul = lacs de lave qui croûtent.
- Les itinéraires se recalculent à l'ouverture et à la fermeture ; une flotte encore sur un gué qui se ferme est arrêtée et perd de l'état.
- La grille de passage a désormais 7 niveaux : 0 libre · 1 lent · 2 infranchissable · 3 gué d'alignement · 4 lent (banquise, sable mou…)
  · 5 pont · 6 gué de lune.

**D154 · 01/12/2026 · Réseau garanti pour les 150 colonies** : chaque planète a **150 emplacements de colonie**, espacés d'au moins
60 unités, tous sur la terre ferme et **tous reliés par la route sans compter sur les marées**. Quand une île serait coupée, l'outil pose
automatiquement un **pont** (le plus court possible) ; une île trop lointaine (plus de 26 cases de pont) ne reçoit pas de colonie.
Les gués (D153) n'offrent que des raccourcis en plus. Vérifié par l'outil à chaque génération de carte.

**D155 · 01/12/2026 · Les 3 Métropoles en triangle équilatéral, différent sur chaque planète** : les trois Métropoles sont à égale
distance à vol d'oiseau (triangle équilatéral, bords de carte compris), avec une taille, une orientation et une position propres à chaque
planète. L'outil choisit le triangle qui **équilibre aussi les trajets au sol** (écart visé ≤ 15 %). Celean v2 : côté 460 u, trajets 50 à 58 u.

**D156 · 01/12/2026 · Atelier « Vue Planète » séparé** (demande de Jonathan) : la vue Planète (PC et mobile) a son propre canevas, copie
de la maquette principale réduite à Planete, MobilePlanete et leurs briques, pour que la conversation Cartes avance sans toucher au
canevas principal. Les changements validés y sont reportés ensuite. Création et publication après le go de Jonathan.

**D157 · 02/12/2026 · Cartes : relief érodé et détail par matière au zoom proche** (demande de Jonathan : belle aux zooms K42 et K421) :
1) le relief des nouvelles cartes est **érodé par simulation** (l'eau creuse des vallées ramifiées jusqu'à la mer, cuvettes remplies) en
2400 × 1500, puis rendu en 4800 × 3000 par bandes ; les côtes restent celles de la grille de passage ; les glaciers sont recalculés pour
descendre les nouvelles vallées. 2) Au zoom proche, une **texture de détail par matière** (neige, roche, glace de glacier, banquise),
accrochée au terrain et dosée par des masques, s'ajoute à l'image (plus marquée de K4 à K421). Textures provisoires calculées par l'outil ;
pour la version finale, Jonathan pourra fournir des textures « sans raccord » faites à l'outil d'image IA (docs/IMAGES-A-PRODUIRE.md).
Outil : maquettes/outils/carte/v2/ (celean2.py → celean2_render.py → celean2_ero.py → celean2_hd.py ; textures.py).

**D158 · 02/12/2026 · Atelier Vue Planète créé** (suite de D156, go de Jonathan) : canevas https://claude.ai/artifact/9WTvV1yBPJkXZjSCKeQRRT,
copie de la v3.40 (Planète PC/mobile, Teide et Aliare, briques) + écran **Carte Celean** (zoom K à K421, marée au choix, grille,
colonies, Métropoles, dangers par zoom, trajet d'essai d'un véhicule terrestre). Copie locale : maquettes/atelier/project/.

**D159 · 02/12/2026 · Cartes : plaines majoritaires, chaînes de montagnes, colonies de l'Essaim** (retour de Jonathan sur Celean v2) :
- Environ **3/4 des terres sont des plaines** basses et douces ; les montagnes forment des **chaînes** le long des frontières de plaques
  (comme Teide et Aliare). Les glaciers ne naissent qu'en altitude.
- Chaque planète a des **zones colonisées par l'Essaim** (Celean : 3 zones sur les plaines, loin des Métropoles) : biomasse charnue, veines
  lumineuses, grappes de pustules, **nids en dôme** à orifice lumineux, et tentacules qui débordent sur le terrain autour.
  Ces zones sont **infranchissables au sol** (grille : niveau 7) ; l'outil vérifie qu'aucune ne coupe le réseau des colonies (sinon elle
  est réduite). Les **hordes de Grouillants** (D125) partent de ces nids et tournent autour (Q-OBST n° 8).
- Effet de bord : avec ces plaines, le face-à-face raccourcit 23 % des trajets entre colonies (8 % avant).

**D160 · 02/12/2026 · Une seule marée : la grande marée du face-à-face** (remplace les deux niveaux de D153, demande de Jonathan) :
- Il n'y a plus de « marée de lune » : la marée **est** le face-à-face (D112). En temps normal, rien n'est visible sur la carte.
- Pendant un face-à-face, la mer **se retire de baies entières** (pas des pistes : de vrais bassins qui se vident, avec vase, chenaux
  d'eau restante et glace échouée sur Celean) → **raccourcis** ; et ailleurs elle **noie des basses terres côtières** → passages
  **fermés**. Les itinéraires se recalculent ; une flotte sur une zone qui se ferme est arrêtée et perd de l'état.
- Garantie vérifiée par l'outil : toutes les bases et Métropoles restent reliées **dans les deux états** ; aucune colonie n'est posée
  sur une terre noyable. Celean : 4 baies qui se vident, 2 zones noyées ; 13 % des trajets raccourcis, 8 % rallongés.
- Grille : 3 = fond de baie (fermé en temps normal, ouvert au face-à-face) · 6 = basse terre noyable (ouverte en temps normal, fermée
  au face-à-face). Affichage : un calque « grande marée » apparaît en fondu au face-à-face.

**D161 · 02/12/2026 · L'Essaim prend la couleur de sa planète** (demande de Jonathan) : sur Celean, **Essaim de glace** (carapace
givrée bleu-gris, veines cyan pâle, grappes de cristaux, nids en flèches de glace) ; sur Aliare, **Essaim de sable** (à faire) ; Teide garde
l'Essaim violet. But : que les zones restent lisibles sans écraser le dessin de la carte.

**D162 · 02/12/2026 · Une horde = une icône** (remplace la nuée de points de D151) : la horde est montrée par une icône de bête
orientée dans son sens de marche, avec son trajet prévu en chevrons (+10, +20, +30 min) ; affichée au zoom K42 et plus, ou dès qu'un
trajet terrestre est en cours.

**D163 · 02/12/2026 · Une base abandonnée devient un nid de l'Essaim** (demande de Jonathan) : quand un joueur devient inactif et que
le délai de son visa est écoulé (D44), sa base tombe à 0 %, n'est plus réparée et **est attribuée à l'Essaim** : elle devient un **nid**.
Les nids renforcent l'Essaim (attaques plus fréquentes sur les bases voisines) : les joueurs ont donc intérêt à les détruire.
Remplace la simple « opération ferraille » : bombarder une base abandonnée reste possible tant qu'elle n'est pas colonisée ; une fois nid,
il faut la détruire (raid) ; récompense : ferraille + recul du miasme.

**D164 · 02/12/2026 · Le miasme : territoire de l'Essaim qui avance et recule** : le miasme est le territoire de l'Essaim sur la carte.
Il part du territoire d'origine (les zones de l'Essaim de chaque planète) et **grandit** chaque fois qu'un nid apparaît (D163), d'autant plus
que le nid est ancien ; il **recule** quand un nid est détruit. Au sol, le miasme est praticable mais dangereux (temps ×3 dans l'atelier,
attaques possibles) ; plus il y a de nids, plus les attaques sur les bases sont fréquentes. L'atelier montre une démo sur 10 semaines.

**D165 · 02/12/2026 · Les ruches de l'Essaim** : chaque planète a des **bases ruches** attribuées d'office à l'Essaim (Teide 9, Aliare 4,
Celean 4 dans l'atelier), au cœur du miasme, **infranchissables au sol**. Elles ne sont **attaquables et destructibles qu'en fin de scénario**
(trame de fin de serveur, D45) pour éliminer complètement la menace de la planète.

**D166 · 02/12/2026 · Marais à marée sur toutes les planètes** (étend D160) : Teide a des **marais classiques** (au face-à-face, les marais
profonds s'assèchent en vase et roselières praticables ; ailleurs des prairies basses sont noyées) ; Aliare a des **marais de sable** (le sable
mouvant se fige en croûte praticable ; ailleurs du sable ferme devient mouvant). Mêmes garanties que D160 (toutes les bases joignables dans
les deux états). Résultat atelier : face-à-face = 9 % des trajets raccourcis sur Teide, 14 % sur Aliare, 13 % sur Celean.

**D167 · 02/12/2026 · Repères harmonisés (référence Teide) et noms des dangers selon le zoom** : sur toutes les cartes, mêmes repères que
Teide — rond colon (anneau couleur de ligue), carré Métropole, losange Capitale, hexagone Superviseur, triangle gisement, étoile « ma base » ;
nids et ruches avec un repère propre aux couleurs de l'Essaim de la planète. Les **vers** ont partout le look d'Aliare (voile rouge et sol
qui ondule) ; leur **nom n'apparaît qu'au zoom K421** (3 chiffres). Fumées de pollution plus grandes, sans « ? » (tout ce qu'elles couvrent
est caché). Tempête = masse nuageuse enroulée qui tourne, avec ombre et éclairs.

**D168 · 02/12/2026 · Toutes les bases placées, vérifiées, visibles seulement par l'administrateur** : chaque carte porte ses 150 bases ;
l'outil vérifie qu'elles sont toutes joignables par la route dans les deux états de marée et signale celles qui ne dépendent que d'un seul
passage (Teide 0, Aliare 9, Celean 28). Vue « TOUTES LES BASES (ADMIN) » dans l'atelier. Les Métropoles de Teide et d'Aliare sont replacées
en triangle équilatéral dans l'atelier (D155) ; la maquette principale garde les anciennes positions tant que ce n'est pas reporté.

**D169 · 02/12/2026 · Le miasme ne pousse qu'autour des ruches et des nids** : les cartes ne peignent plus l'Essaim. Le miasme est une texture
propre à chaque planète (violet sur Teide, sable sur Aliare, glace blanche sur Celean), posée par-dessus la carte : au départ seulement autour
des cœurs de ruche (infranchissables, plus sombres), puis autour de chaque base abandonnée colonisée (nid), et il recule quand un nid est détruit.
Une base humaine ou pas encore occupée n'est jamais dans le miasme : le halo d'un nid s'arrête avant la base humaine la plus proche,
et un petit cercle reste dégagé autour de chaque base. Raison : demande de Jonathan, le miasme doit montrer l'avancée réelle de l'Essaim.

**D170 · 02/12/2026 · La grande marée se fond dans le décor** : l'état « face-à-face » n'est plus un calque peint ; c'est la même carte recalculée
avec le niveau de l'eau abaissé dans les baies/marais concernés et monté dans les basses terres noyées, puis fondue sur la carte normale.
Les rivages sont ondulés (±1,5 case) pour ne jamais suivre la grille. La grille de passage (codes 3 et 6) ne change pas.

**D171 · 02/12/2026 · Lisibilité au démarrage** : les joueurs commencent sans ligue (bases toutes de la même couleur neutre ; la ligue viendra
avec le scénario) ; les noms des dangers du ciel (tempête, fumées, nuage magnétique) n'apparaissent qu'à partir de K4 ; les fumées ont des bords fondus.

**D172 · 02/12/2026 · Miasme invisible dans l'atelier : cause et correctif** : le miasme (et le détail par matière de Celean) était effacé dès que
la carte se répétait à l'écran (toujours le cas au zoom K dans le cadre 1440 × 1000, ou carte glissée) : le masque était appliqué répétition par
répétition, chacune effaçant les autres. Correctif : on dessine d'abord le masque entier, puis on le remplit (CarteCelean.dc.html et son modèle
CartesPlanetes.tpl.html). Testé dans un navigateur dans 4 situations. À publier dans l'atelier après le go.

**D173 · 02/12/2026 · Carte ×3, centrée sur la Capitale** (brief v3 §1, Q-C1) : chaque planète fait **4 800 × 3 000 unités** (×3 par côté,
surface ×9), bords toujours reliés ; grille de passage 480 × 300 cases de 10 unités. Les continents, mers et chaînes sont plus grands (pas l'ancienne
carte répétée 9 fois). 3/4 des terres restent des plaines (D159). La carte est calée pour que la Capitale soit au centre de l'image.

**D174 · 02/12/2026 · Un seul niveau d'eau pour les marées et les saisons** (brief v3 §4 et §5, Q-C3 ; renforce D160/D170) : toute la carte
dépend du niveau de l'eau, case par case.
- **Grande marée (face-à-face)** : l'eau se retire sur une moitié de la planète et monte sur l'autre (vases communicants). Sur Teide : 4,7 % des
  cases de la planète s'ouvrent et 4,5 % se ferment (chacune de ces surfaces vaut à peu près 40 % de l'ancienne carte entière).
- **Été** : les mers baissent partout (fonds découverts, marais asséchés). **Automne** : elles montent (basses terres et marais noyés).
  **Hiver** : l'eau peu profonde et les marais gèlent (glace praticable, lente) mais la neige ferme les cols. **Printemps** : les cœurs de forêt
  deviennent des fourrés impénétrables, le sous-bois dense ralentit.
- 4 saisons × 2 marées = **8 états** calculés d'avance. De grands **bassins plats** (marais, estrans, plaines inondables) sont prévus exprès :
  c'est là que la carte change le plus.
- Nouveaux codes de la grille : **8 = marais** (infranchissable), **9 = fourré** (infranchissable, printemps). Les codes 3 et 6 (D160) disparaissent :
  l'état de chaque case se déduit du niveau de l'eau.

**D175 · 02/12/2026 · Emplacements de base partout, jamais quadrillés** (brief v3 §1) : un emplacement n'est posé que sur une case « toujours
habitable » : au sec, hors marais, hors montagne et praticable **dans les 8 états**, et reliée au même réseau dans les 8 états. Semis irrégulier,
écart variable de 56 à 80 unités selon la région. Teide v3 : **892 emplacements** (37 % des terres sont habitables). Chaque emplacement a toujours
un voisin joignable par la route : au pire état, le plus proche est à 84 u en médiane (maximum 322 u), le deuxième à 102 u (maximum 469 u).
Deux vues : « tous les emplacements » et « bases actives seulement » (emplacements occupés par un joueur ou un robot).

**D176 · 02/12/2026 · Ouvrages garantis** (remplace les ponts automatiques de D154) : si une région habitable se retrouve coupée du réseau dans un
des 8 états, l'outil construit le plus court ouvrage (pont, chaussée, route de forêt, col aménagé ; 26 cases au plus) praticable dans tous les
états ; sinon la région ne reçoit pas d'emplacement. Teide v3 : 2 ouvrages seulement, le relief suffit presque partout.

**D177 · 02/12/2026 · Métropoles, Capitale à la fleur de lys** (brief v3 §2 ; précise D155) : les 3 Métropoles forment un triangle équilatéral
(Teide : côté 1 545 u) choisi parmi 500 essais pour équilibrer les trajets au sol (1 775 à 1 939 u entre elles, parts des bases 36 / 40 / 25 %).
La **Capitale** est l'emplacement où se rejoignent les trois périmètres : même temps de route vers les trois Métropoles (1 025 u, écart < 0,2 %).
Symbole de la Capitale : **fleur de lys dorée** (remplace le losange de D118). Aucun emplacement à moins de 130 u d'une Métropole ni à moins de
170 u de la Capitale. Les limites des trois périmètres peuvent s'afficher en pointillés.

**D178 · 02/12/2026 · Superviseurs** (brief v3 §2) : pris parmi les emplacements, semés irrégulièrement (300 à 400 u entre eux), à plus de 250 u
d'une Métropole et 300 u de la Capitale, aucun dans le coin infesté. Teide v3 : **44 Superviseurs**. Hexagone violet, **sans nom** sur la carte.
Le périmètre d'un Superviseur = les emplacements dont il est le plus proche ; il y prélève les taxes.

**D179 · 02/12/2026 · Ruches et coin infesté** (brief v3 §2 ; remplace les emplacements de D165) : les ruches (nids primaires) sont posées sur
des emplacements, donc reliées au réseau comme les bases.
- **Coin infesté** : une région d'environ 470 u de rayon (Teide : en bas à droite, à plus de 1 000 u de toute Métropole) où une ruche occupe
  environ un emplacement sur trois (21 ruches) : miasme presque continu.
- **Ailleurs** : 17 ruches, jamais à moins de 760 u de la Capitale ni de 480 u d'une Métropole, placées en bordure des périmètres des Superviseurs
  (lecture provisoire de « en bordure », voir Q-C5), avec un écart très variable (430 à 690 u). Toute base hors zone protégée a une ruche à moins de
  560 u ; distance médiane 250 u (8 bases sur 10 entre 110 et 380 u).

**D180 · 02/12/2026 · Le miasme ne prend que des emplacements déjà occupés** (brief v3 §3 ; précise D163, D164, D169) : l'Essaim ne s'étend que
sur un emplacement qui a été actif (joueur ou robot) puis abandonné. Un emplacement jamais occupé ne peut pas devenir un nid, et le miasme laisse
un rond dégagé autour de lui, même dans le coin infesté. Au début du serveur, le miasme n'entoure que les ruches.

**D181 · 02/12/2026 · Une planète = un biome très marqué ; Teide garde le rendu de l'ancienne Teide** (avis de Jonathan sur le premier aperçu,
jugé « beaucoup moins joli ») : chaque planète a une identité visuelle forte et unique. Teide v3 reprend les formules de l'ancienne carte
(relief sculpté ocre et brun, sommets clairs à ombres ardoise, coulées de lave, mers turquoise puis bleu nuit) ; la version « verte » du premier
aperçu est abandonnée. Ajouts dans le même esprit : cônes et cratères volcaniques, forêts réduites à des bosquets. Les collines des plaines sont
visuelles (elles ne gênent pas le passage) ; seuls les massifs clairs, l'eau profonde, les marais et les fourrés de printemps bloquent.
La grille a été recalculée avec ces bosquets : les 892 emplacements restent exactement les mêmes.

**D182 · 02/12/2026 · Cinq niveaux de zoom : K, K4, K42, K421, K4210** (demande de Jonathan : détail jusqu'à K4210) : largeur de vue 4 800,
1 920, 738, 282 et 107 unités. K4210 montre le sol à la même échelle que l'ancien K421 (1 unité ≈ 100 m, soit une vue d'environ 10 km).
Le détail n'est pas une texture collée : c'est du relief supplémentaire, de plus en plus fin, éclairé par le même soleil ; s'y ajoutent les arbres
un par un, la lave craquelée, les rides de sable et le réseau de lumière dans l'eau peu profonde.

**D183 · 02/12/2026 · Ponts anti-détour, destructibles plus tard** (accord de Jonathan, règle Q-C6) : aucun trajet entre deux emplacements voisins
ne doit être multiplié par plus de 3 par une marée ou une saison ; sinon l'outil pose un pont (26 cases au plus). Teide v3 : **32 ponts**
(30 anti-détour, 72 cases en tout). Il reste 8 trajets voisins sur 4 460 entre ×3 et ×4,1 (pont trop long). Condition posée par Jonathan : plus tard,
les joueurs pourront **détruire temporairement** un pont (règles à écrire, Q-C8).

**D184 · 02/12/2026 · 892 emplacements conservés** (réponse de Jonathan à Q-C2).

**D185 · 02/12/2026 · Correctif du miasme publié dans l'atelier** (go de Jonathan, 12 h 25) : CarteCelean.dc.html corrigé (D172) publié à 12 h 28
sur le canevas « Atelier Vue Planète ». Vérification à l'écran : par Jonathan (règle du 01/12).

**D186 · 02/12/2026 · Plus de ponts : des passages naturels** (demande de Jonathan : « ça rend mal » ; remplace D176 et D183, Q-C8 sans objet) :
là où une marée ou une saison couperait un groupe d'emplacements, ou multiplierait un trajet voisin par plus de 3, l'outil retouche le relief
lui-même : isthme ou banc émergé dans l'eau, col ouvert dans la montagne, clairière dans les fourrés. Rien n'est dessiné par-dessus la carte.
Teide v3 : 28 passages (69 cases en tout), pire détour entre voisins ×2,9 ; tous les emplacements restent habitables et reliés dans les 8 états.

**D187 · 02/12/2026 · Métropoles : disposition B** (Q-C9 ; le « go » de Jonathan a été lu comme un accord à la recommandation — à corriger s'il voulait
autre chose) : même triangle équilatéral, plus grand (côté 1 696 u) et mieux placé. Métropole la plus proche : 1 017 u en médiane (1 371 avant),
2 264 u pour les 10 % les plus loin (3 022 avant), 2 593 u au pire (3 348 avant). Capitale à 1 277–1 316 u des trois. Parts des bases : 36 / 39 / 25 %.
La carte est recentrée sur la nouvelle Capitale ; 21 emplacements trop proches des nouveaux lieux retirés, 21 remis autour des anciens : toujours
**892**. Rôles refaits avec les mêmes règles : 41 Superviseurs, 39 ruches dont 21 dans le coin infesté (maintenant en bas à gauche).

**D188 · 02/12/2026 · Les Superviseurs sont des tours** (demande de Jonathan, « comme Code Lyoko » : référence seulement, dessin original) : sur la carte,
un Superviseur est une tour (fût d'acier effilé, deux bagues violettes, balise lumineuse, ombre au sol), toujours sans nom. Remplace l'hexagone (D118, D178).

**D189 · 02/12/2026 · Le mucus de l'Essaim est calculé, plus collé** (demande de Jonathan : améliorer surtout le mucus ; remplace les textures
provisoires de D169) : tapis de chair violet sombre en lobes et en cellules, veines roses lumineuses, pustules, bord en tentacules avec un film
humide, reflets mouillés ; son relief est éclairé par le même soleil que la carte et il se précise à chaque niveau de zoom. Chaque ruche a un
monticule strié à orifice lumineux. Givre en hiver. Règles inchangées (D180) : rond dégagé autour d'un emplacement jamais occupé, rien sur l'eau.

**D190 · 02/12/2026 · Saisons très marquées** (demande de Jonathan ; précise D174) : **printemps** = plaines vertes, prairies fleuries, fourrés, neige
sur les sommets, rivières pleines ; **été** = sécheresse dorée (la saison la plus proche de l'ancienne Teide, prise comme référence des images),
sols craquelés, fonds marins blancs de sel, rivières à sec ; **automne** = végétation rousse, sols détrempés, inondations boueuses, brume sur les
basses terres ; **hiver** = neige partout, banquise, rivières et lacs gelés.

**D191 · 02/12/2026 · Détails ajoutés au relief de Teide** : cônes volcaniques avec cratère (lac de lave, lac d'eau ou cendre, liseré de soufre),
coulées de basalte sombre autour des fissures, strates sur les pentes, bancs de sable et récifs dans les hauts-fonds, double ligne d'écume.

**D192 · 02/12/2026 · Mucus : on repart de l'Essaim de l'ancienne Teide, une couleur par planète** (Jonathan : le mucus calculé de D189 « ne plaît pas
du tout », celui d'avant « était une bonne base », le vouloir plus proche de celui de StarCraft ; remplace D189) : le mucus reprend la peinture de
l'ancienne carte (chair sombre, veines claires, pustules en grappes) et il est de nouveau **peint dans le relief** (mêmes ombres que le sol), avec
ce qui fait un tapis vivant : membrane en cellules bombées, bord épais et sombre, reflets mouillés, monticule à orifice lumineux sur chaque ruche.
StarCraft reste une référence d'esprit : aucune texture n'est reprise. **Une palette par planète** (D161) : Teide violet-framboise, Aliare sable et
rouille, Celean glace bleutée. Règles inchangées (D180).

**D193 · 02/12/2026 · Saisons : marquées, mais la planète reste reconnaissable** (corrige D190, jugé « trop différent d'une saison à l'autre ») :
l'ocre et le relief de Teide dominent dans les quatre saisons ; la saison n'ajoute qu'une couche : herbe et fleurs dans les creux au printemps,
sécheresse en été, roux, inondations et brume légère en automne, neige sur les hauteurs et givre par plaques en plaine en hiver (plus de carte
toute blanche). **Bouton de saison** : visionneuse autonome maquettes/cartes_concepts/v3/teide_v3_saisons.html (4 saisons, marée, repères, zoom) ;
le même bouton ira dans l'atelier quand Teide v3 y sera branchée.

**D194 · 02/12/2026 · Symboles** (demande de Jonathan ; annule la fleur de lys de D177 et les tours dessinées de D188) : la **Capitale** reprend le
losange doré à étoile ; le **Superviseur** est un symbole : hexagone violet avec une petite tour blanche, toujours sans nom.

**D195 · 02/12/2026 · Métropoles : même profil de délais pour toutes les bases — disposition C** (demande de Jonathan avec son exemple « 1 à 3 /
5 à 7 / 6 à 9 minutes » ; remplace D187) : les trois Métropoles sont réparties à égale distance en faisant le tour de la planète (1 887 u entre
elles). Chaque base a ainsi **une Métropole proche, une moyenne, une lointaine**, quelle que soit sa région. Délais par la route (90 % des bases,
unité = 390 u) : la plus proche **0,7 à 4**, la deuxième **4 à 7**, la troisième **7 à 10** ; les trois régions donnent presque les mêmes fourchettes
(parts des bases 28 / 34 / 38 %). Limites, dites à Jonathan : avec des emplacements partout, la fourchette de la plus proche ne peut pas être aussi
serrée que « 1 à 3 » (il faudrait vider les zones situées entre deux régions) ; et aucun point n'est à égale distance des trois : la Capitale est
l'emplacement dont les trois délais sont les moins écartés (1 114 / 2 382 / 2 421 u). Carte recentrée sur la Capitale ; 894 emplacements
(24 retirés près des nouveaux lieux, 26 remis), 47 Superviseurs, 35 ruches dont 16 dans le coin infesté.

**D196 · 02/12/2026 · Passe « qualité » du rendu : vallons creusés par l'eau, arbres un par un** (go de Jonathan : « tu peux travailler sur
l'amélioration de la qualité graphique ») : l'outil fait couler l'eau sur le relief visuel de toute la planète (erode3.py) et creuse de vrais
vallons ramifiés, avec des crêtes nettes. **Visuel seulement** : le relief de jeu, les côtes, la grille de passage et les emplacements ne changent
pas. S'y ajoutent, à partir du zoom K42 : arbres dessinés un par un avec leur volume et un sous-bois, buissons épars, sédiments clairs dans les
creux et roche rousse sur les crêtes, lits à sec dans les vallons, image plus nette ; sol craquelé plus discret. Le relief creusé se voit dès K4 ;
la vue K (planète entière) garde son aspect. Limite dite à Jonathan : tout est calculé, sans images ; le saut suivant au zoom proche demande des
textures de matière fournies par lui (liste à mettre dans IMAGES-A-PRODUIRE.md s'il le veut).

**D197 · 02/12/2026 · Visionneuse : un seul bouton « Marée », éteint par défaut** (demande de Jonathan ; précise D193 et D160) : il n'y a pas de
marée en temps normal ; le bouton montre la grande marée du face-à-face quand on l'allume. L'ancien libellé « Marée ordinaire » désignait déjà
l'état sans marée et prêtait à confusion.

**D198 · 02/12/2026 · Superviseurs : icône noire, deux fois moins nombreux** (demande de Jonathan ; précise D178 et D194) : l'hexagone devient
noir (petite tour blanche, liseré blanc). Un Superviseur sur deux redevient un emplacement de base : il en reste **23**, les plus écartés les uns
des autres (au moins 470 u entre deux).

**D199 · 02/12/2026 · Mucus continu entre ruches voisines ; aucun emplacement libre dans ou près du coin infesté** (demande de Jonathan : « il faut
que ce soit logique » ; remplace le « rond dégagé même dans le coin infesté » de D180 et précise D179) :
- Deux ruches côte à côte, ou séparées par une seule base (moins de 200 u), sont **liées** : le mucus couvre toute la zone entre elles, sans trou.
- Sous ce mucus continu, et à moins de 110 u du coin infesté, il n'y a **plus aucun emplacement disponible** (ni base, ni Superviseur ; les
  Métropoles en étaient déjà loin). Les 71 emplacements concernés sont « endormis » : ni affichés, ni attribués (voir Q-C13 pour leur sort).
- Une ruche isolée garde sa petite nappe (environ 50 u) ; un emplacement jamais occupé à côté d'elle reste dégagé (D180 inchangé pour ce cas).
- Teide : coin infesté de 14 ruches liées (plus une paire à part), 823 emplacements en tout (761 bases, 23 Superviseurs, 35 ruches, 3 Métropoles,
  Capitale) ; l'emplacement libre le plus proche du coin est à 117 u du mucus.

**D200 · 02/12/2026 · Zones de départ** (choix de Jonathan, piste 1 de Q-C11) : un nouveau joueur n'est installé que sur un emplacement dont les
trois délais par la route suivent le profil de son exemple : Métropole la plus proche **1 à 3**, la deuxième **5 à 7**, la troisième **6 à 9**
(unité 400 u). Teide : **315 emplacements de départ** (68 autour de la Métropole 1, 88 autour de la 2, 159 autour de la 3 : voir Q-C12). Les autres
emplacements servent à l'expansion. Les lieux ne bougent pas (disposition C, D195).

**D201 · 02/12/2026 · Mucus qui se marie avec la carte** (Jonathan : pas satisfait de D192, le vouloir fondu dans la carte « comme avant », avec
une image de référence de sol craquelé façon StarCraft — référence seulement, rien n'en est repris) : croûte en plaques irrégulières à fissures
sombres ; le relief et les teintes du sol restent visibles dessous ; bord mince et translucide, cœur épais ; le mucus coule dans les vallons,
s'amincit sur les crêtes et lance des racines dans le sol autour. Palette de Teide assombrie (lie-de-vin, veines magenta). Les palettes d'Aliare
et de Celean suivent le même principe.

**D202 · 02/12/2026 · Passe « qualité » n° 2** (go de Jonathan : « continue à faire deux ou trois passes ») : houle du large, sable mouillé et laisse
de mer sur l'estran, sol craquelé beaucoup plus discret (il faisait « pavés »). Toujours visuel seulement.

**D203 · 02/12/2026 · Mucus organique et gluant** (Jonathan : « c'est déjà mieux », mais il doit avoir l'air organique et gluant ; précise D201) :
les plaques craquelées deviennent une chair en lobes bombés, avec des flaques de bave lisse entre les amas, des filaments tendus d'un lobe à
l'autre, des reflets mouillés (éclats nets et reflet large), un bord brillant et des gouttes détachées autour de la nappe. Le fondu dans le
relief (D201) et la couverture continue (D199) ne changent pas.

**D204 · 02/12/2026 · 68 emplacements de départ par Métropole** (choix de Jonathan ; règle Q-C12) : même nombre autour de chacune, soit **204**
emplacements de départ ; pour les Métropoles 2 et 3, on garde ceux dont le profil est le plus au milieu des fourchettes. Les 111 autres emplacements
au bon profil restent en réserve (non signalés).

**D205 · 02/12/2026 · Passe « qualité » n° 3** : côtes rocheuses là où le relief touche la mer (falaise sombre striée, ressac blanc au pied),
rides du vent sur le sable sec, cailloux et blocs avec leur ombre au zoom proche, lave (berges figées sombres, coulée striée, lueur sur le sol
autour). Visuel seulement.

**D206 · 02/12/2026 · Mucus validé, veines bombées** (Jonathan : « le mucus me va si tu peux encore renforcer le bombé des veines ») : les veines
deviennent des boudins lisses et luisants, plus hauts que la chair, avec une ombre à leur pied. Le mucus de Teide est considéré comme acquis
(D199, D201, D203) ; Aliare et Celean reprendront le même principe avec leur palette.

**D207 · 02/12/2026 · Passe « qualité » n° 4, la dernière avant les tuiles** (demande de Jonathan) : touffes d'arbres en volume dès le zoom K4
(plus de pointillé), arbres épars dans les herbages autour des forêts, ruban de verdure le long des rivières, chenaux humides et croûtes de sel
sur les grandes plaines basses, image plus nette dès K4. Visuel seulement. Le rendu de Teide est figé là pour le découpage en tuiles.

**D208 · 02/12/2026 · Go de Jonathan pour les tuiles et le branchement de Teide v3 dans l'atelier** (publication : second go à demander). Ordre
retenu : 1) tuiles, 2) écran « Cartes des planètes » de l'atelier avec les boutons Saison / Marée / Départs, 3) Vue Planète PC et mobile (elle
tourne sur une planète de 1 600 × 1 000 u, à passer à 4 800 × 3 000 u : gros chantier à part).

**D209 · 02/12/2026 · Tuiles de Teide v3 et planche « Carte de Teide v3 » dans l'atelier** (suite du go D208 ; rien de publié) :
- **Images de base** : 8 états (4 saisons × marée oui / non) en 3 200 × 2 000, pour les zooms K et K4.
- **Tuiles fines du zoom K42** : 9 600 × 6 000 par état, découpées en 8 × 4 tuiles de 1 200 × 1 500 ; calculées pour les 4 saisons sans marée (avec
  marée, le zoom K42 montre l'image de base agrandie, en attendant).
- **Nouvelle planche** `maquettes/atelier/project/CarteTeideV3.dc.html`, à côté de l'écran « Cartes des planètes » (qui garde les cartes v2) :
  boutons Saison, Marée, Emplacements, Départs, Lieux, zoom K / K4 / K42, glisser, molette, pincement sur mobile. Elle affiche d'abord un aperçu
  léger inclus dans la planche, puis l'image complète, puis les tuiles fines des seules zones visibles.
- Les images ne sont envoyées au canevas qu'au moment de publier (après le second go de Jonathan).
- La Vue Planète (PC et mobile) reste sur l'ancienne Teide : son passage à 4 800 × 3 000 u est un chantier séparé.

**D210 · 02/12/2026 · Planche « Carte de Teide v3 » publiée dans l'atelier** (go de Jonathan à 18 h 51) : publiée à 18 h 57 (version
1796234241-86b0). 144 images envoyées au canevas : 8 aperçus légers, 8 images de base, 128 tuiles fines K42 (4 saisons sans marée) ; leurs
adresses sont dans maquettes/outils/carte/v3/atelier/assets_teide_v3.json. Les aperçus légers sont eux aussi des ressources du canevas (aucune
image incluse dans la planche). Les autres planches n'ont pas été touchées. Vérification à l'écran par Jonathan (PC et mobile).

**D211 · 02/12/2026 · Passe « qualité » n° 5 (essai, pas encore dans les tuiles)** (Jonathan, 19 h 51 : « améliore encore les graphismes » ;
rouvre le rendu figé en D207) : champs de dunes aux crêtes ombrées dans les plaines sèches, grandes coulées de basalte figé (surface cordée,
fissures encore chaudes par endroits, soufre sur les bords), ombrage des vallées à grande échelle, un peu plus de couleur et de contraste,
dorsales sous-marines, deuxième ligne de déferlement. Visuel seulement. Montrée sur une planche avant / après ; les 8 images de base et les
128 tuiles K42 publiées (D210) sont encore à l'ancien rendu : à recalculer (environ 1 h 30) et à republier après le go de Jonathan.

**D212 · 02/12/2026 · Teide reste telle que publiée ; la passe n° 5 n'est pas appliquée à Teide** (Jonathan, 19 h 59 : « c'est bon comme
actuelle, fais les autres planètes maintenant ») : annule la fin de D211 (rien à recalculer ni à republier pour Teide). L'outil garde la passe
n° 5 (dunes, dalles, grandes ombres) mais seulement pour les autres planètes ; contrôle fait : avec le nouvel outil, Teide sort identique au
pixel près au rendu publié (5 vues comparées, écart 0).

**D213 · 02/12/2026 · Un seul outil pour toutes les planètes** (maquettes/outils/carte/v3) : la planète se choisit par `PLANET=teide|aliare|celean`
(planet.py : nom, graine, mots des saisons) ; tous les fichiers de travail s'appellent `<planète>3_…` ; `planete.sh` enchaîne toute la
fabrication. Mêmes règles partout (les biomes sont visuels). Ajustements valables pour les nouvelles planètes : **68 départs au plus par
Métropole** (comme Teide, D204) ; le choix des Métropoles regarde le plus petit nombre de départs des trois et l'existence d'une Capitale à
égale distance ; les passages naturels tardifs peuvent être plus longs (cas tenaces) ; `crible.py` juge une graine avant de lancer la chaîne.

**D214 · 02/12/2026 · Celean v3 (aperçu, rien de publié)** : graine 7319, monde de glace. 849 emplacements (786 bases dont 204 de départ,
68 par Métropole, + 129 en réserve), 21 Superviseurs, 38 ruches (12 dans le coin infesté), 3 Métropoles à 1 887 u, Capitale à 2 000–2 270 u
des trois, 59 emplacements endormis, 46 passages naturels, détour entre voisins ×3,0 au pire. Habillage : roche froide et toundra, manteau de
neige qui change avec la saison, glaciers bleus en altitude seulement, mers bleu nuit, Essaim de glace (D161). **Saisons** — printemps : dégel,
glaces dérivantes au large (décor, on n'y marche pas) ; été : toundra à nu, les mers baissent ; automne : premières neiges, crues, brume ;
hiver : tout est blanc, banquise praticable (même règle que Teide). Fait : les 8 vues complètes et la visionneuse
(maquettes/cartes_concepts/v3/celean_v3_saisons.html). Reste : planche, carte 4800, vues de près, puis tuiles et planche d'atelier après le go.

**D215 · 02/12/2026 · Aliare v3 : habillage prêt, planète à retirer** : habillage « désert ferreux » fait dans l'outil (sols sable et rouille
à strates, épineux, dunes, **mers de sable mouvant** ridées avec entonnoirs, sable ferme clair au bord = haut-fond praticable ; hiver : le
sable mouvant se fige en croûte praticable ; automne : crues et tempêtes de sable ; pas de lave ; Essaim de sable). Mais la planète tirée avec
la graine 4107 est **écartée** : ses mers en longues diagonales rallongent trop les trajets au sol (troisième Métropole à 3 600–5 200 u, aucune
Capitale à égale distance, 45 départs au mieux par Métropole). À faire : cribler d'autres graines (crible.py), relancer la chaîne, puis les
aperçus. Essai de rendu (sur la planète écartée) : maquettes/cartes_concepts/v3/aliare_v3_essai_rendu.jpg.

Les plages D150–D299 (Cartes) et D300–D399 (Gameplay) étant prises, l'Interface a numéroté jusqu'à D149 puis continue à **D400**.

**D216 · 03/12/2026 · Aliare v3 : nouvelle planète (graine 4112), aperçu complet, rien de publié** (suite de D215) : 12 graines passées au
crible (crible.py : nombre de départs possibles autour de chaque Métropole, Capitale à égale distance, longueur des détours) ; la 4112 est la
meilleure. Résultat : **864 emplacements** (808 bases dont **204 de départ, 68 par Métropole**, + 118 en réserve), 24 Superviseurs, 28 ruches
(8 dans le coin infesté), 3 Métropoles à 1 888 u, **Capitale à 2 000–2 060 u des trois**, 46 emplacements endormis, 40 passages naturels.
Détour entre voisins : ×3,4 au pire (objectif ×3 ; Teide ×2,9, Celean ×3,0) — un seul trajet, laissé tel quel. Habillage désert ferreux (D215) ;
les **mers de sable mouvant sont mauves** pour se détacher du sol orange (sable clair et ferme au bord = praticable). Limite connue : le mucus
d'une ruche isolée (ambre) se détache moins du sol que sur Teide et Celean. Images : maquettes/cartes_concepts/v3/aliare_v3_*.

**D217 · 03/12/2026 · Celean v3 : aperçu complet** (suite de D214) : planche, carte des emplacements, coin infesté, mucus K421 / K4210,
quatre saisons de près, visionneuse. Deux retouches avant le rendu final : terres inondées de l'automne en eau bleutée (au lieu d'un voile gris)
et rides du sol sans couture au bord de la carte (valable aussi pour Aliare). Images : maquettes/cartes_concepts/v3/celean_v3_*.
Tuiles et planches d'atelier d'Aliare et de Celean : seulement après le go de Jonathan (environ 1 h 30 de calcul par planète, puis publication).

**D218 · 03/12/2026 · Repère des ruches à la couleur de l'Essaim de la planète ; Aliare : mucus sable pâle et marais de sable refaits**
(retours de Jonathan, 12 h 17) :
- **Repère des ruches** : même forme partout, couleur de l'Essaim local — magenta sur Teide (inchangé), **or sur Aliare**, **bleu glace sur
  Celean** (cartes, légende, visionneuse ; réglage `ESSAIM` dans planet.py).
- **Aliare, nids de l'Essaim** : le mucus passe de l'ambre au **sable pâle** (veines crème, bord sombre) pour se détacher du sol orange (remplace
  la limite notée en D216).
- **Aliare, marais de sable** : comme on n'y passe pas, ils prennent le **même mauve que les mers de sable mouvant**, à plat (plus d'ombres de
  collines), avec entonnoirs serrés, bord sombre et îlots de croûte claire à touffes sèches ; l'hiver ils se figent en plaques claires fendillées
  (praticables, lents). Les mares enfermées dans un marais prennent son aspect. Les terres noyées (automne, grande marée) suivent la règle des
  mers : sable clair là où ça porte, mauve là où c'est profond. Règles inchangées (visuel seulement).
- Aperçus d'Aliare entièrement recalculés ; ceux de Celean refaits pour les repères. Versions du matin : `_corbeille/apercu_0312_matin`.

**D219 · 03/12/2026 · Tuiles K42 et planches d'atelier d'Aliare et de Celean, prêtes, PAS publiées** : l'avis de Jonathan sur les retouches D218
n'est pas arrivé : les aperçus sont gardés tels quels. Tuiles du zoom K42 calculées pour les 4 saisons sans marée (128 par planète, 1 200 × 1 500 px,
même découpage que Teide ; environ 1 h 35 par planète), sauvegardées en zip par saison (`cartes_concepts/v3/tuiles/<planète>_k42_<saison>_0.zip`).
Planches « Carte d'Aliare v3 » et « Carte de Celean v3 » faites à partir d'un modèle commun (`atelier/CartePlaneteV3.tpl.dc.html` + `build6.py` :
titre, mots des saisons et couleur des ruches lus dans planet.py) ; la planche de Teide publiée n'est pas touchée. Place prévue dans l'atelier :
sous Teide (x = 6 080 ; y = 1 080 et 2 160). Vues dans le visionneur sans erreur. **Publiées le 03/12 à 16 h 45 (go de Jonathan, version 1796312707-ee79)** : 288 images envoyées au canevas,
adresses dans `atelier/assets_<planète>_v3.json`. Validées par Jonathan le 03/12 à 17 h 05 : Aliare et Celean v3 sont figées (comme Teide, D212).

**D220 · 04/12/2026 · Zoom K42 net aussi pendant la marée** (demande de Jonathan, 03/12 17 h 06) : tuiles K42 des 8 états (4 saisons × marée oui / non)
pour Teide, Aliare et Celean ; 384 tuiles de plus, publiées le 04/12 à 6 h 31 (go de Jonathan, version 1796362265-6d80). Les planches ne changent pas
autrement : elles prenaient déjà la tuile de l'état affiché quand elle existe.

**D221 · 04/12/2026 · Pas de Vue Planète en maquette sur les cartes v3 : un paquet de données pour le code à la place** (accord de Jonathan, 14 h 08) :
la vraie carte se fait dans le jeu (Claude Code, J3) ; refaire la maquette aurait fait doublon. Les Cartes livrent `cartes-jeu/` (Teide, Aliare, Celean) :
grilles de passage des 8 états (PNG), lieux, passages, règle de déplacement, 100 trajets de référence par planète, chemins des images. Outil :
`maquettes/outils/carte/v3/export_jeu.py`. Mot déposé dans LaPoste pour le Code. Les six autres planètes suivront au même format.

**D222 · 04/12/2026 · Lignes planétaires de ravitaillement (idée de Jonathan, enregistrée)** : la Capitale peut entreprendre, comme chantier
planétaire (D23), des lignes (train) Métropole → Superviseur → Superviseur ; un joueur y confie sa marchandise, convoyée jusqu'à la Métropole
contre une taxe. Règles de Jonathan : première ligne toujours depuis une Métropole ; chaque ligne relie au plus proche possible ; la Capitale peut
être reliée ; lignes indestructibles ; un Superviseur peut être tenu par une Alliance (part des taxes) et endommagé jusqu'à 0 % (envois ralentis,
jusqu'à être moins rentables que le transport par soi-même). Détail dans BIBLE §12.2 bis ; points à chiffrer : QUESTIONS Q-LIG1 à Q-LIG8
(choix provisoires). Pas encore dans les maquettes ni le code : à planifier (tracé sur les cartes, règles chiffrées par le Gameplay, écran de la
Capitale, puis le Code après J3).
Premier tracé sur Teide (04/12, 15 h 20, règle Q-LIG1 provisoire) : 24 lignes, 16 800 u en tout ; Métropole 1 : 7 Superviseurs + la Capitale,
Métropole 2 : 4, Métropole 3 : 12 ; détour par la ligne par rapport à la route directe : ×1,12 en médiane, ×1,79 au pire ; ligne la plus longue
1 281 u. Aperçu : maquettes/cartes_concepts/v3/lignes_teide_apercu1.jpg (+ .json) ; outil : maquettes/outils/carte/v3/lignes.py.
**Réseau d'un seul tenant (demande de Jonathan, 15 h 20)** : les réseaux des trois Métropoles doivent être reliés entre eux, pour qu'un joueur
puisse envoyer sa marchandise vers la Métropole de son choix et profiter des cours différents de chaque Sellr. Jonctions « au plus proche »
(jamais Métropole–Métropole) : sur Teide, Superviseur 2 ↔ 17 (M1–M3, 919 u ; 2 ↔ 19 ferait 941 u) et 20 ↔ 6 (M1–M2, 1 012 u) ; la 3e possible,
24 ↔ 21 (M2–M3, 1 348 u), n'est pas retenue (provisoire, Q-LIG9). Aperçu : lignes_teide_apercu2.jpg ; outil : lignes_jonction.py.
**Pas de branche morte (demande de Jonathan, 15 h 26 : sinon personne ne financerait la branche)** : chaque Superviseur en bout de ligne est
raccroché au point le plus proche qui n'est pas sur son propre chemin vers sa Métropole ; on recommence jusqu'à ce qu'il n'en reste aucun. Sur Teide :
8 raccords (7 900 u), dont la 3e jonction M2–M3 (24 ↔ 21) ; réseau final 34 lignes, 26 600 u ; chaque Superviseur est sur une boucle (aucune
ligne dont la coupure isolerait une partie du réseau). Aperçu : lignes_teide_apercu3.jpg ; outil : lignes_boucles.py.
**Retouches de Jonathan (15 h 33)** : **aucune ligne dans le mucus** de l'Essaim (masque : mucus_masque.py) ; 13 → 18 au lieu de Capitale → 18 ;
jonctions 2 ↔ 19 (au lieu de 2 ↔ 17), 9 ↔ 3 et 18 ↔ 16 ; 20 ↔ 6 gardée. Les raccords « pas de branche morte » sont recalculés ensuite : 4 ↔ 2,
10 ↔ 17, 24 ↔ 21, 23 ↔ 1 (par-delà le bord, au lieu de 23 → 8 qui traversait le coin infesté). Réseau : 32 lignes, 28 600 u, tout en boucles,
rien dans le mucus. Aperçu : lignes_teide_apercu4.jpg (+ .json) ; outil : lignes_v4.py (les numéros restent ceux de l'aperçu 1).
**15 h 37** : ligne M1 → 2 supprimée, 2 branché sur M2 (3 029 u, par le sud et par-delà le bord, hors du mucus) ; raccords inchangés.
Réseau : 32 lignes, 31 300 u, tout en boucles. Aperçu : lignes_teide_apercu5.jpg ; outil : lignes_v5.py.
**15 h 39 (remplace 15 h 37)** : M1 → 2 remis ; 4 ↔ M2 ajouté (2 642 u, par le sud et par-delà le bord). Le raccord 2 ↔ 4 disparaît (plus besoin).
Réseau : 32 lignes, 30 600 u, tout en boucles, rien dans le mucus. Aperçu : lignes_teide_apercu6.jpg (+ .json) ; outil : lignes_v6.py.
**Critique demandée par Jonathan (15 h 41) — variante A proposée, pas encore validée** : 18 ↔ 16 (2 215 u) ne sert à aucun trajet utile
(seulement à boucler) → remplacé par 18 ↔ 12 (917 u) ; ajout M3 ↔ 24 (1 364 u), qui rend inutile le raccord 24 ↔ 21. Effet : M2–M3 par le
réseau ×1,51 → ×1,16 la route directe ; envoi vers une autre Métropole que la sienne : ×1,36 → ×1,26 en médiane ; total 30 600 → 29 300 u.
Aperçu : lignes_teide_apercu7_variante.jpg ; outils : lignes_v7.py, lignes_mesure.py, lignes_critique.py.
**Simulation « plus de Superviseurs » (question de Jonathan, 16 h 10)** : avec 29, 35 ou 47 Superviseurs au lieu de 23, la règle « au plus
proche » fait plus de zigzags : détour médian ×1,09 → ×1,19–1,26, et des trajets jusqu'à ×4 ; le réseau s'allonge (26 800 → 34 800 u). Ajouter
des Superviseurs ne rend donc pas les trajets plus directs. Le vrai levier est la **vitesse du train** : une ligne suit la route au sol, elle
ne peut jamais être plus courte ; mais avec un train 3 fois plus rapide qu'un véhicule, le convoyage est plus rapide que d'y aller soi-même pour
73 % des bases (59 % à ×2, 77 % à ×4) — les autres sont tout près de leur Métropole. Choix provisoire Q-LIG11. Outils : lignes_simu_superviseurs.py,
lignes_vitesse.py.
**Validé par Jonathan (16 h 17)** : **variante A** pour Teide et **train ×2** la vitesse d'un véhicule terrestre (convoyage plus rapide que

**Autres planètes (règle automatique, lignes_auto.py)** : arbre « au plus proche » depuis les 3 Métropoles ; pour chaque paire de Métropoles, la jonction (≤ 3 000 u, jamais Métropole–Métropole) qui rend le trajet le plus direct ; raccords contre les branches mortes ; puis on retire les lignes en trop tant que tout reste relié, sans branche morte, et chaque trajet Métropole–Métropole ≤ 1,25 × le direct. Aliare : 36 lignes, 33 800 u. Celean : 31 lignes, 28 500 u. Aperçus en attente de validation.

**Version équilibrée (04/12, 16 h 40, demande de Jonathan « que tout soit équilibré »)** — outil lignes_equil.py, mêmes seuils sur toutes les planètes : aucune ligne > 2 000 u ; trajet Métropole–Métropole ≤ 1,20 × la route ; détour de chaque Superviseur ≤ 1,6 × ; ni branche morte ni ligne dont la coupure isole une partie ; réseau le plus court possible avec ça (l'arbre « au plus proche » est gardé). 1,20 est le plus bas seuil tenable partout avec des lignes ≤ 2 000 u (Teide bloque à 1,19). Résultats : Teide 38 lignes 32 700 u (1 360 u par Superviseur, 65 % des bases gagnantes à ×2) ; Aliare 38 lignes 32 900 u (1 320 u, 65 %) ; Celean 33 lignes 26 000 u (1 180 u, 75 %). La variante A de Teide (29 300 u) ne tient pas ces seuils (ligne de 2 640 u, M1–M3 ×1,23, détour max ×1,79). Aperçus lignes_<planète>_equilibre. En attente du choix de Jonathan.

**Règle ajoutée par Jonathan (04/12, 16 h 42) : deux lignes ne se croisent jamais.** Elles ne se chevauchent pas non plus et ne passent pas sur un lieu où elles ne s'arrêtent pas ; seules deux lignes qui partent du même lieu peuvent partager la voie juste au départ (fourche). Outil lignes_sanscroisement.py (mêmes seuils que la version équilibrée, plusieurs essais, on garde le plus court). Résultats, zéro croisement vérifié : Teide 37 lignes 32 100 u (65 % des bases gagnantes à ×2) ; Aliare 38 lignes 33 100 u (65 %) ; Celean 32 lignes 26 400 u (77 %). La variante A de Teide a un croisement (22↔21 et 23↔1) : elle ne respecte plus la règle. Aperçus lignes_<planète>_sanscroisement, en attente de validation.

**Validé par Jonathan (04/12, 16 h 49)** : tracé sans croisement pour Teide, Aliare et Celean (Teide remplace la variante A) → cartes-jeu/<planète>/lignes.json et carte.json (section « lignes »). Puis, à sa demande, même outil sur les six autres planètes (aperçus lignes_<planète>_sanscroisement, zéro croisement vérifié) : Jademe 35 lignes 30 400 u ; Méride 38 / 30 800 ; Naesepe 40 / 32 800 ; Ossane 43 / 36 300 ; Thalys 40 / 34 400 ; Veyra 35 / 30 700 (bases gagnantes à ×2 : 66 à 81 %). Deux cas réglés provisoirement : un Superviseur coupé par l'eau au printemps ou à l'automne (Naesepe, Veyra) → longueur = moyenne des saisons où la route existe (Q-LIG13) ; Naesepe 28 est au fond d'un cul-de-sac (une seule sortie) → terminus permis (Q-LIG14). Ces six réseaux iront dans cartes-jeu quand leurs cartes auront leur paquet de jeu.

**Dessin à l'écran (validé par Jonathan, 04/12, 19 h 21)** : tracé lissé en courbes ; « voie ferrée » (de loin fil clair cerné d'ombre, de près ballast, traverses, deux rails) à **60 % d'opacité** pour ne pas gâcher le décor ; 100 % au survol ou quand un envoi y circule ; pointillé pour une ligne en projet ; **filtre « Lignes »** dans la Vue Planète pour afficher ou cacher. Essais : lignes_teide_design_essai1 et essai2.
d'y aller soi-même pour environ 6 bases sur 10). Réseau de Teide ajouté au paquet du jeu : cartes-jeu/teide/lignes.json (+ section « lignes »
dans carte.json). Ensuite : même travail pour Aliare et Celean.

**D223 · 04/12/2026 · Baptiser les lieux de la carte** (idée retenue par Jonathan, 19 h 40) : le premier joueur qui cartographie un repère
sans nom (lac, col, sommet, vallon, ruine) peut le baptiser ; le nom s'affiche pour tous sur la carte. Modération : liste de mots interdits et
signalement (Q-CAR1). Fierté gratuite, pas d'avantage de jeu. BIBLE §3.2.

**D224 · 04/12/2026 · Chantiers de la Capitale : équipements installés dans les Superviseurs** (idée retenue, 19 h 40) : en plus des lignes
(D222), la Capitale finance des équipements posés dans les Superviseurs, d'abord le **radar** (voit les flottes et les ruches de la région),
puis d'autres (relais de communication, défense, entrepôt de gare…). Un Superviseur sous contrôle d'une Alliance profite de ses équipements ;
endommagé, ils marchent moins bien. Liste et chiffres : Q-CAR2. BIBLE §12.1.

**D225 · 04/12/2026 · Mucus vivant : un front qui bouge** (idée retenue, 19 h 40 ; démo maquettes/cartes_concepts/v3/mucus_vivant_demo.html) :
chaque ruche a une **force** ; sans attaque elle grandit chaque jour (jusqu'à ×3,2 dans la démo) et sa nappe s'étend, les nappes voisines se
rejoignent ; le mucus ne pousse ni sur la mer profonde ni sur les sommets. Les joueurs attaquent une ruche pour lui retirer de la force ; à zéro
elle meurt, son mucus recule, et elle repousse plus tard, faible. Sous le mucus : pas de nouvelle base, un Superviseur s'abîme (D222 : train
ralenti), un tronçon de ligne est ralenti ; quand le mucus recule, les emplacements « endormis » se réveillent. Chiffres provisoires : Q-CAR3.
BIBLE §14 bis.

**D226 · 04/12/2026 · Zones d'influence des Alliances : la carte politique** (idée retenue, 19 h 40) : chaque région de Superviseur prend la
couleur de l'Alliance qui le contrôle (neutre = gouvernement de la planète) ; un filtre « Influence » de la Vue Planète l'affiche ou la cache.
Les régions existent déjà dans les données (rattachement des cases au Superviseur). BIBLE §12.2.

**D227 · 05/12/2026 · Quatrième système : Ysmar (proposition, à valider par Jonathan)** (demande de Jonathan, 17 h 44 : « créer 3 nouvelles
cartes » → 4e système de 3 planètes ; biomes proposés par Claude) : étoile **Ysmar, naine blanche** (lumière crue et froide, nébuleuse
autour ; les autres étoiles sont jaune, naine rouge, double bleue). Planètes de la plus chaude à la plus froide :
- **Ondaline** : archipel tropical (lagons turquoise, sable blanc, récifs de corail rose, palmeraies) ; relief en archipel (mer 58 %, nombreuses
  petites îles) ; Essaim **indigo**. Reprend l'habillage « corail » essayé puis abandonné pour Naesepe (D269).
- **Ambrel** : forêt d'automne éternelle (canopées rouges, orange et ambre, rivières sombres) ; grand continent humide ; Essaim **sarcelle**.
- **Quésil** : plaines d'acier, lacs de vif-argent, veines de rouille, givre ; plateaux découpés ; Essaim **émeraude**.
Minerais exotiques proposés : Ondalinium, Ambrélium, Quésilium. Planche : maquettes/cartes_concepts/v3/ysmar_biomes_planche_v1.jpg (biomes posés
sur le terrain d'essai de Teide : le relief propre à chaque planète vient au calcul). Réglages ajoutés dans outils/carte/v3/planet.py et render3.py.
Ensuite, après le go : calcul planète par planète (relief, emplacements, rendus, ~1 h 30 chacune), comme les six autres (REPRISE-CARTES-6-PLANETES.md).
**Revu le 05/12 (18 h 05, Jonathan : « des couleurs qu'on n'a pas faites, très différentes des précédentes, plusieurs planches »)** : la première
proposition (vert-turquoise, rouge-orange, gris) est écartée car trop proche de Jademe, Méride/Veyra et Ossane. Neuf palettes inédites sur trois
planches (maquettes/cartes_concepts/v3/ysmar_planche_A/B/C.jpg ; clés ysmar_a1 … ysmar_c3 dans render3.py) : A1 rose (lichens roses, mers vin),
A2 or (savanes or vif, eaux émeraude), A3 pourpre (forêts aubergine, mers turquoise vif), B1 cobalt (forêts bleues, mers ambre), B2 turquoise
(mousse cyan sur craie, mers indigo), B3 pastel (menthe, rose, lilas, mers opale), C1 noir et or, C2 émeraude et cuivre (mers bleu nuit),
C3 prisme (bandes orange, jaune, vert autour de bassins bleu vif). Jonathan en choisit trois ; noms des planètes ensuite.
**Choix de Jonathan (18 h 24)** : A3, B1, B3, C1, « il faut en éliminer un ». Recommandation de Claude : **éliminer A3 Pourpre** (le violet se
confond avec Thalys, lilas) ; garder **B1 Cobalt**, **B3 Pastel** (v2 plus contrastée, sinon lignes et Essaim peu lisibles) et **C1 Noir et or**
(v2 : sol noir, seules les forêts sont dorées). Planche : ysmar_planche_finale.jpg. Noms proposés (de la plus chaude à la plus froide) :
**Aurèle** (C1), **Lazuria** (B1), **Opaline** (B3). En attente de la confirmation de Jonathan.
**Validé par Jonathan (18 h 47)** : A3 éliminée ; « go pour la structure, fais-m'en des bien travaillées ». Fait le 05/12 au soir :
- Reliefs propres (planet.py) : **Aurèle** graine 6401, continents découpés par des mers rondes et fortes chaînes (mer 36 %) ; **Lazuria**
  graine 6503, un grand continent percé de vastes mers intérieures d'ambre et de hauts-fonds (mer 35 %, 3 × 3 plaques, bassins) ; **Opaline**
  graine 6604, archipel de grandes îles reliées par des hauts-fonds (mer 46 %, 16 × 10 plaques). Graines choisies au crible (détours, départs).
- Touches propres au rendu (render3.py) : Aurèle = basalte en orgues, fissures et éclats d'or ; Lazuria = mers d'ambre en volutes, reflets et
  bulles ; Opaline = lagons d'opale aux reflets changeants (rose, vert d'eau, bleu, lilas).
- Chiffres : Aurèle 944 emplacements, 204 de départ, 24 Superviseurs, 34 ruches ; Lazuria 741, **159 de départ (53 par Métropole, moins que les
  68 habituels, à cause des mers d'ambre)**, 19 Superviseurs, 25 ruches ; Opaline 770, 204 de départ, 25 Superviseurs, 40 ruches (archipel :
  quelques trajets entre voisins très longs, comme Ossane).
- Aperçus : maquettes/cartes_concepts/v3/<planète>_v3_planche.jpg, _saisons.html, etc. ; images de base dans tuiles/. Restent : avis de Jonathan,
  planches d'atelier et tuiles K42, lignes planétaires, paquet cartes-jeu. Minerais exotiques proposés : Aurélium, Lazurium, Opalinium. Opaline rendue le 06/12 (7 h 45) : les trois aperçus sont complets.
**Validé par Jonathan (06/12, 7 h 37 : « je valide »)** : les trois cartes ; Lazuria gardée à 53 départs par Métropole. Fait ensuite : paquets
cartes-jeu/aurele|lazuria|opaline (export_jeu.py, tout relié dans les 8 états) avec leurs lignes (D222, sans croisement) : Aurèle 37 lignes
30 600 u ; Lazuria 31 lignes 29 300 u (Superviseur 20 en terminus) ; Opaline 39 lignes 36 700 u (Superviseur 26 en terminus, 3 lignes uniques vers
des îles à un seul passage, trajet Métropole 1–2 à ×1,88 car l'archipel ne permet pas mieux avec des lignes ≤ 2 000 u : Q-LIG16). Aperçus
lignes_<planète>_sanscroisement.jpg. Restent : planches d'atelier + tuiles K42 (publication sur go), avis de Jonathan sur les lignes. **Publié le 06/12 (go de Jonathan, 7 h 48)** : planches d'atelier d'Aurèle, Lazuria et Opaline dans le canevas des cartes, sous Ossane, avec zoom K42 (sans marée). Le même jour (12 h 10, go de Jonathan), les lignes de train sont dessinées sur les 12 planches de l'atelier (voie ferrée à 60 %, bouton LIGNES). **Équilibrage sans recalcul (06/12, 12 h 10, Jonathan : « recalculer prendrait trop de temps, trouve une alternative »)** :
Lazuria passe à **68 départs par Métropole (204)** en élargissant de 7 % les fourchettes de délais vers les Métropoles qui définissent une zone
de départ (outil roles4_tol.py, TOL=0.07 ; relief, emplacements, Superviseurs et ruches inchangés). Opaline reçoit un **viaduc** M2–11 de
2 795 u, seule ligne au-delà de 2 000 u : le pire trajet entre Métropoles passe de ×1,88 à ×1,40, réseau de 37 lignes (35 500 u), toujours
sans croisement (Q-LIG17). Fichiers cartes-jeu mis à jour ; anciennes versions dans les _corbeille. Planches d'atelier refaites et publiées (go de Jonathan, 12 h 57). **Validé par Jonathan (06/12, 12 h 59)** : Aurèle, Lazuria et Opaline, cartes et lignes.
**Équité des lignes vérifiée sur les 12 planètes (06/12, 20 h 15, demande de Jonathan)** : docs/EQUITE-LIGNES.md (outil equite.py). Mêmes règles et
mêmes seuils partout (Opaline seule exception, viaduc, ×1,40) ; d'une planète à l'autre, la gare la plus proche est à 302–353 u (médiane), 39–49 %
des bases sont à moins de 300 u d'une gare, 65–81 % des bases gagnent du temps en train. Les écarts entre zones de départ d'une même planète
(ex. Méride 15–37 %, Veyra 51–99 %) viennent de l'emplacement des Superviseurs, pas des lignes (Q-LIG18). **Lignes des 12 planètes validées.**

**D260 · 03/12/2026 · Six planètes, mêmes règles, un décor par planète** : Jademe, Naesepe, Méride, Thalys, Veyra et Ossane passent par la même
chaîne que Teide, Aliare et Celean (relief ×3, 204 départs, Capitale à égale distance des trois Métropoles, passages naturels, coin infesté,
emplacements endormis). Mer profonde et marais infranchissables, haut-fond lent, banquise l'hiver, crues d'automne, sécheresse d'été :
**partout pareil**. Seuls changent l'habillage (render3.py, `SKINS`), les mots des saisons et la couleur de l'Essaim (planet.py `ESSAIM`,
render3.py `MUCUS`), pris sur la couleur de la planète dans la vue Espace. Le rendu de Teide est contrôlé identique (cmp_teide.py : écart 0) ;
Aliare et Celean ne passent par aucune ligne nouvelle.

**D261 · 03/12/2026 · Graines retenues au crible** (crible_p.sh, 5 ou 6 graines par planète ; meilleure note, détours faibles, Capitale
équilibrée) : Jademe 5102, Naesepe 5204, Méride 5302, Thalys 5403, Veyra 5503, Ossane 5605.

**D262 · 03/12/2026 · Jademe : jungle et marais sous une naine rouge** : sous-bois vert dense sur toutes les plaines, couronnes d'arbres dès
K4, quelques arbres rouges (lumière d'Orvande), latérite rouge sur les versants, basalte vert-gris en altitude, mers vert-de-jade sombres.
La vraie jungle (lente au printemps) reste nettement plus sombre que le sous-bois. Essaim **vert jade luminescent**, bord noir.
Résultat : 852 emplacements, 204 départs, 21 Superviseurs, 36 ruches (16 dans le coin infesté), 59 passages naturels.

**D263 · 03/12/2026 · Naesepe : l'archipel se fait par le décor** (piste du brief) : le relief garde le même rapport terre / mer ; les
basses terres deviennent des **platiers de corail** (sable blanc, têtes de corail colorées, mares claires : on y roule normalement), les
hauteurs restent des îles vertes, les hauts-fonds turquoise (lents), le large bleu saphir. En automne les crues noient les platiers : l'archipel
apparaît. Essaim **turquoise sombre** à veines lumineuses (plus sombre que les lagons, pour ne pas les confondre).

**D264 · 03/12/2026 · Méride : soufre et acide** : sol de cendre brune, croûtes de soufre ocre, fumerolles, lacs et mers d'acide vert-turquoise
laiteux. Le soufre est ocre-orangé, jamais vert-jaune : l'Essaim **vert-jaune acide** reste la seule tache de cette couleur.

**D265 · 03/12/2026 · Thalys : croûte de cristaux irisés** : sol de givre gris-bleu, champs de cristaux à facettes (cyan, rose, violet, or),
éclats au zoom, forêts de flèches de cristal, mers d'encre violette. Essaim **lilas**.

**D266 · 03/12/2026 · Veyra : sel, crépuscule, nuit — dégradé est-ouest purement visuel** : la carte se referme sur elle-même ; le côté
face à Orvande est un désert de sel blanc craquelé, le dos une nuit de glace bleue plus sombre, et entre les deux deux bandes de crépuscule
où pousse une végétation rouge. Les règles ne changent pas d'une bande à l'autre. Mers de saumure rose (même couleur sur toute la planète).
Essaim **ivoire rosé**, bord brun.

**D267 · 03/12/2026 · Ossane : la carte est celle de sa grande lune** (choix provisoire, Q-OSS) : une géante gazeuse n'a pas de sol ; la
surface jouable est une grande lune sous Ossane : cendre gris-mauve, forêts de champignons pâles, mers d'hydrocarbures ambrées. Essaim **violet**.

**D268 · 03/12/2026 · Chaque planète a sa propre structure** (demande de Jonathan, 15 h 50) : en plus du décor, le relief change de forme
d'une planète à l'autre (planet.py, `relief` ; lu par world3.py et fields3.py) : part de mer, taille et forme des plaques, force des chaînes,
grands bassins plats, climat plus ou moins humide. Les seuils de passage restent les mêmes partout ; chaque planète repasse au crible (204 départs).
Jademe : un grand continent, mers intérieures, beaucoup de basses terres humides (marais). Naesepe : plateau criblé de petits lacs.
Méride : longues failles nord-sud. Thalys : hauts plateaux, peu de mers, chaînes fortes. Veyra : bandes de mer est-ouest. Ossane : terre
dominante, mers rondes comme des cratères. Teide, Aliare et Celean ne changent pas.

**D269 · 03/12/2026 · Biomes revus après la planche de comparaison** (réponses de Jonathan, 15 h 45 ; remplace en partie D262 à D267) :
**chaque Essaim est une race différente, avec sa propre couleur**, et aucune planète ne doit pouvoir être confondue avec une autre.
- Jademe : jungle plus présente et d'un vert plus clair (D262 ajusté).
- Naesepe : abandon du corail ; Naesepe devient le monde **soufre et acide** (l'ancien habillage de Méride), Essaim vert-jaune acide.
- Méride : monde de **magma et de feu** : sol de basalte noir, mers de lave jaune-orange (croûte sombre fissurée sur les hauts-fonds, lente ;
  figée en hiver, praticable), Essaim **rouge sang incandescent**.
- Veyra : Essaim **cuivre** (D266 ajusté).
- Ossane : **lune grise** (poussière, cratères, mers noires), Essaim **noir** (remplace D267).
Couleurs des neuf Essaims : Teide magenta, Aliare sable, Celean bleu glace, Jademe jade, Naesepe vert-jaune, Méride rouge sang, Thalys lilas,
Veyra cuivre, Ossane noir. Planche : maquettes/cartes_concepts/v3/biomes_comparaison_v2.jpg.
À reporter par la conversation Interface : fiches de Méride et de Naesepe dans la vue Espace (Espace.dc.html : « Soufre et acide » et
« Océan et archipels » ne correspondent plus).

**D270 · 03/12/2026 · Jademe : la jungle est abandonnée** (« toujours aussi laide », Jonathan, 17 h 11) ; essai d'une planète de fleurs
avec Essaim **brun** (planche maquettes/cartes_concepts/v3/biomes/…, non retenue : « pas convaincu »).

**D270 · 03/12/2026 · Jademe : essai « planète des fleurs » avec Essaim brun** (demande de Jonathan, 17 h 11 : la jungle ne lui plaisait pas) ;
non retenu, mais l'Essaim brun chocolat est gardé.

**D271 · 03/12/2026 · Jademe = la planète verte : prairies et oasis** (Jonathan, 17 h 30, puis « c'est mieux, essaye d'améliorer ») :
prairies ondulées sous le vent, bosquets et arbres isolés, fleurs des champs au zoom, oasis (petite mare, palmiers, halo de sable : décor),
versants verts, roche claire en altitude, lacs et mers bleu clair. Essaim **brun chocolat** (remplace le jade de D262 et D269).

**D271 · 03/12/2026 · Jademe = planète verte : prairies et oasis** (Jonathan, 17 h 40 puis 18 h 07) : prairies ondulées sous le vent,
versants verts, bosquets et arbres isolés, fleurs des champs au zoom, oasis (mare, palmiers, halo de sable, décor seulement), lacs clairs,
Essaim **brun chocolat**. Remplace D262. Essais : cartes_concepts/v3/jademe_prairie_essai2.jpg (version retenue).
Naesepe : la graine 5201 donnait 65 départs par Métropole (au lieu de 68) : graine 5202 essayée.

**D272 · 03/12/2026 · Jademe : plaines de terre nue** (Jonathan, 17 h 58 : « couleur terre un peu plus claire que celle du zerg ») :
grandes plaines brun clair (sillons, craquelures au zoom) entre les prairies, toujours plus claires que l'Essaim brun. Décor seulement.

**D272 · 04/12/2026 · Les six planètes ont leurs aperçus complets** : graines définitives Jademe 5103, Naesepe 5202, Méride 5305,
Thalys 5401, Veyra 5505, Ossane 5601 (planet.py). 204 départs partout sauf Méride (201 : 67 par Métropole, le crible n'en trouve pas plus
avec cette structure ; écart jugé négligeable). Détour maximal entre bases voisines : Thalys ×3,4, Ossane ×3,9 (comme Aliare ×3,4, D216 ;
à revoir si Jonathan le juge gênant). Rien de publié.

**D273 · 04/12/2026 · Méride à 201 départs : validé par Jonathan. Ossane ×3,9 : sans effet pour les joueurs** : vérifié saison par saison,
les seuls trajets voisins rallongés de plus de ×3 sur Ossane vont **d'une ruche à ses voisins** (une ruche et un emplacement endormi du coin
infesté), et seulement **au printemps** (fourrés). Entre deux bases de joueurs, le pire détour est ×2,85. Rien à corriger.

**D274 · 04/12/2026 · Six planches d'atelier publiées au fur et à mesure (go de Jonathan, 8 h 05 puis 9 h 50)** : « Carte de Jademe v3 »,
Naesepe, Méride, Thalys, Veyra, Ossane, dans l'atelier « Vue Planète », sous Celean (x = 6 080 ; y = 3 240 à 8 640). Zoom K42 net sans la marée
(4 saisons). Pour ces six planètes, les tuiles K42 sont **regroupées par 4** (grille 4 × 2, 2 400 × 3 000 px) : 40 images envoyées par planète
au lieu de 136, même rendu à l'écran. Modèle : atelier/CartePlanete6.tpl.dc.html (CartePlaneteV3 avec la grille lue dans les adresses),
build7.py, assets6.py (adresses retrouvées par empreinte), canevas6.py, tuiles_42.py. Les tuiles K42 avec marée restent à faire.

**D275 · 05/12/2026 · Paquets « cartes-jeu » des six autres planètes (demande de Jonathan, 3 h 51)** : `cartes-jeu/jademe/`, `naesepe/`,
`meride/`, `thalys/`, `veyra/`, `ossane/`, au format D221 (export_jeu.py inchangé). Contrôle : toutes les bases, Métropoles et la Capitale
reliées dans les 8 états sur les six ; 100 trajets de référence chacune ; départs 204 (Méride 201, D273). Lignes planétaires (D222) : les tracés
« sans croisement » du 04/12 sont mis tels quels dans `lignes.json` avec le statut « proposition, à valider par Jonathan » (bouts vérifiés : chaque
ligne relie bien deux Superviseurs / Métropoles / la Capitale ; les passages sur l'eau sont les ponts du train, comme sur les trois planètes validées,
Q-LIG13). Zoom K42 : sans marée seulement pour ces six planètes ; en grande marée le jeu reprend les tuiles sans marée (noté dans carte.json).
Outil d'ajout : maquettes/outils/carte/v3/ajout_lignes.py. Mot à Claude Code dans LaPoste.

**D276 · 05/12/2026 · Équilibrage des roches pour les gisements (proposition, demande de Jonathan, 8 h 46)** : avec les chiffres du Code
(D549), une roche vaut de 0,08 à 3,20 TX/kg une fois raffinée (×40) : intenable pour des gisements. Proposé : parts de minerai précieux
baissées (or, platine, terres rares, diamants) pour qu'aucune roche ne dépasse 1,3 TX/kg ; RM06 sans or (cuivre + platine) pour ne plus
doubler RM01 ; les gisements de roches pauvres s'extraient plus vite (× 1/valeur, plafond × 1,6). Résultat : la meilleure ligne de mine de
chaque base vaut 1,00 à 1,25 TX/kg sur les 9 planètes. Détail : docs/GISEMENTS.md §2. À reporter dans roches.toml par le Code après validation.

**D277 · 05/12/2026 · Carte des gisements (proposition)** : chaque emplacement de base et chaque endormi a 2 gisements, un de volume (8 roches
de métaux de base, par régions géologiques d'une douzaine de bases) et un rare (13 roches, dispersées : jamais le même que les 8 voisins les
plus proches). Même nombre de chaque roche rare dans les 3 territoires ; les 8 roches de volume dans chaque territoire. Chaque planète a ses
roches de volume favorites (identité géologique → commerce entre planètes). But : coopération entre voisins (rares), commerce entre régions
(volume) et entre planètes. 9 planètes : maquettes/cartes_concepts/v3/gisements/ (images + JSON). Outil : maquettes/outils/carte/v3/gisements/.

**D278 · 05/12/2026 · Gisements dans le jeu (proposition)** : sources des lignes du Centre d'exploitation minière, à côté du sous-sol ; on voit
d'abord les siens, les autres se découvrent par la cartographie (D111) ; ceux des emplacements endormis ne s'exploitent pas tant que
l'emplacement dort ; aucun gisement aux Superviseurs, Métropoles, Capitale.

**D279 · 05/12/2026 · Gisements : principe validé par Jonathan (9 h 57) et réglages finaux** : D276 (correction des roches), D277 et D278
validés : 2 gisements par base (volume + rare), liés à l'emplacement, inépuisables ; tous les minerais présents sur chaque planète, avec des
spécialités. Remplace le modèle provisoire du Code (D555, 12 gisements communs à prospecter ; Q-K25 tranchée). Réglages après une étude
complète (docs/GISEMENTS.md §2 à §5) : **le charbon brut n'est plus un gisement** (0,08 TX/kg : une base qui l'aurait gagnerait 35 % de moins) ;
la roche carbonée RM08 (charbon + uranium, extraite ×1,54) le remplace parmi les gisements de volume ; 12 roches rares ; **règle des voisins :
aucun des 6 plus proches** n'a le même gisement rare (avec 8, impossible dès qu'une planète a une spécialité rare) ; **spécialités** : chaque
minerai est la spécialité de 2 planètes (tableau §4). Résultat : revenu de 282 à 331 TX/h par base (×1,17), territoires et planètes à ±1 %,
chaque minerai à au moins 0,71 × la moyenne sur chaque planète, spécialités 1,3 à 1,9 ×. Pertes de raffinage : 5 % partout.

**D280 · 05/12/2026 · Les recettes tiennent compte des gisements** (demande de Jonathan : « il faut le prendre en compte dans les crafts ») :
budget de minerais des recettes calé sur la production de l'univers (fer 385, cuivre 249, aluminium 161, titane 75, lithium 58, terres rares
35, uranium 24, or 8, platine 4, diamants 2 kg pour 1 000 kg, ± 30 %) ; minerais introduits par génération (Gen I fer et cuivre → Gen V
diamants) ; dès la Gen III, au moins 3 minerais venant des spécialités d'au moins 2 planètes ; familles d'objets par minerai. Détail :
docs/GISEMENTS.md §6. À appliquer par le Gameplay et le Code quand les recettes au-delà du fer et du cuivre seront écrites.

**D281 · 05/12/2026 · Même production sur toutes les planètes** (Jonathan, 10 h 29 : « je préfère que chaque planète produise en même
quantité que les autres ») : les spécialités de D279 sont abandonnées ; mêmes proportions de gisements partout. Le reste de D279 tient
(2 gisements par base, RM08 à la place du charbon brut, règle des 6 voisins). Contrôle : chaque minerai à ±3 % sur les 9 planètes.

**D282 · 05/12/2026 · Un minerai exotique par planète, 40 % de chaque roche** (Jonathan) : Téidite (Teide), Aliarium, Céléanium, Jadémium,
Naesépium, Méridium, Thalysium, Veyrium, Ossanium. Chaque roche de la planète, sous-sol compris, donne 40 % d'exotique ; les minerais
habituels tombent à ¼ des parts de D276 (« petite quantité ») ; pertes 5 % ; plus de vitesse bonus en gisement. L'exotique sert à être
vendu (pas de recette pour l'instant, Q-EXO2). Remplace le « minerai propre » de D314 et le tri large / fin (Q-GIS6). Tableau : GISEMENTS.md §3.

**D283 · 05/12/2026 · Cours de l'exotique selon le volume** : chez soi 1,5 TX/kg (plancher) ; sur une autre planète, à chaque Métropole :
7,5 × 50 t / (50 t + V), V = kg vendus là en 24 h glissantes, jamais sous 1,5. Une base : ≈ 250 TX/h en vendant tout chez elle, ≈ 520 à
970 TX/h si son exotique part ailleurs. Effort de Guerre : +20 % pour la planète gagnante. Chiffres provisoires (Q-EXO3).

**D284 · 05/12/2026 · Voler l'exotique, intercepter les vendeurs** (Jonathan) : les raids pillent l'exotique (règles de pillage actuelles)
et le pillard le vend chez lui ; un vendeur qui arrive sur une autre planète déclenche une alerte pour tous ses habitants (minerai, tonnage,
Métropole visée), se pose sur la zone des étrangers à 30 min de vol au moins de la Métropole, et qui le met à 0 % récupère sa soute.
Parades : escorte, Furtif (pas d'alerte générale), Trader local. Détail : GISEMENTS.md §6 ; choix provisoires Q-EXO4 à Q-EXO6.

**D285 · 05/12/2026 · Recettes : D280 revu** : plus de « spécialités de 2 planètes » ; dès la Gen III, au moins 3 minerais dont 2 venant de
gisements rares différents (coopération entre voisins) ; budget de minerais recalculé (GISEMENTS.md §8).

**D286 · 05/12/2026 · L'argent, 12e minerai** (Jonathan, 10 h 38, Q-GIS1) : rachat Sellr 8 TX/kg (provisoire) ; la roche RM06 « Minerai
polymétallique argentifère » donne argent + cuivre (0,10 et 0,25 avant le ¼ de D282, soit 0,025 et 0,0625 à côté des 40 % d'exotique).
Le platine ne vient plus que de RB06 et RM01. Production d'une base : argent ≈ 0,26 kg/h.

**D287 · 05/12/2026 · Cours de l'exotique recalé (autocritique)** : la formule de D283 (prix divisé par 2 à 50 t vendues en 24 h) ne se
serait jamais fait sentir avec 50 joueurs réels au plus. Désormais chaque Métropole a un stock de chaque exotique étranger, augmenté par
les ventes, écoulé de 5 %/h ; cours = 7,5 × 10 t / (10 t + stock), plancher 1,5 TX/kg. 1 vendeur continu : 6,0 ; 5 : 3,4 ; 20 : 1,5.

**D288 · 05/12/2026 · Trois zones d'atterrissage pour les étrangers (autocritique)** : chaque Métropole en a 3, à 30 min de vol au moins ;
le vendeur choisit, la zone n'est révélée qu'à son atterrissage (l'alerte donne tout de suite la Métropole visée et le tonnage). Les bots
de la planète interceptent comme des joueurs. Évite qu'une poignée de joueurs postés sur une seule zone bloque tout export.

Autocritique complète et 4 idées proposées (commandes des Métropoles, filon riche, port franc ou douane, droit d'extraction) :
docs/GISEMENTS.md §9 et §10. Carte interactive des gisements : maquettes/cartes_concepts/v3/gisements/carte_gisements.html.

**D289 · 05/12/2026 · Commandes des Métropoles** (Jonathan, 10 h 52) : chaque lundi à 12 h, chaque Métropole publie 3 commandes de minerais
habituels (dont au moins un rare), valables 7 jours, remplies à plusieurs ; quantité = production de 4 bases ayant le gisement pendant 3 jours ;
payées × 2 (volume) ou × 3 (rare) le prix de Sellr ; livraison comme une vente Sellr, ouverte à tous. But : donner de la valeur aux gisements
tout de suite et faire coopérer les voisins. Détail : GISEMENTS.md §11.

**D290 · 05/12/2026 · Taxe sur l'exotique étranger** (Jonathan, 10 h 52) : loi du Parlement de chaque planète, 0 à 30 % par paliers de 5 %
(0 % par défaut), sur toute vente d'exotique étranger dans ses Métropoles, pillards de la planète compris ; recette au Trésor public ;
cours affiché après taxe. Détail : GISEMENTS.md §12.
Refusées par Jonathan : filon riche, droit d'extraction, port franc avec escorte.

**D291 · 05/12/2026 · Les 80 emplacements du lancement équilibrés** (demande de Jonathan, 10 h 52 : « c'est avec ceux-là qu'on va débuter
sur chaque planète ») : 27/27/26 par Métropole parmi les 204 de départ, profil D200 au plus près du milieu, à 250 u au moins d'une ruche,
même distance moyenne à sa Métropole dans les 3 territoires ; dans chaque territoire, les 12 gisements rares (2 ou 3 de chaque) et les 8 de
volume (mosaïque de départ) : tous les minerais présents dès le premier jour ; voisins occupés : pas le même gisement rare. Contrôle chiffré :
GISEMENTS.md §13. Marqués « lancement » dans cartes-jeu/<planète>/gisements.json.

**D292 · 05/12/2026 · Les premiers colons d'une planète s'installent du même côté** (question de Jonathan, 11 h 56) : dans un même territoire,
tous les minerais et les 12 roches rares sont présents entre joueurs, le voisin est à 77 u et le minerai manquant à 138 u, contre 108 u et
394 u en répartissant 9 joueurs par territoire. Ordre d'installation 1 à 80 (champ « ordre » de cartes-jeu/<planète>/gisements.json) :
Métropole 1, puis 2, puis 3 ; dans un territoire, chaque nouveau colon près des autres avec une roche rare encore absente (12 roches dès
12 colons). Les bots complètent les autres territoires. Détail : GISEMENTS.md §14.

**D293 · 08/12/2026 · Teide se dessine à la main dans un éditeur** (Jonathan : « la carte ne va pas, il faut que tu me crées un éditeur
pour que je le fasse moi-même ») : page `maquettes/outils/carte/editeur/Editeur-Teide.html` (s'ouvre d'un double-clic, sans serveur).
Grille de 400 × 400 cases de 10 u ; pinceaux de terrain (mer, estran, plage, plaine, colline, pente, col enneigé, sommet, lac), retouches
de relief, couches (rivière, marais, fourré cœur et lisière, gué, clairière, fond de vallée), pose et déplacement des lieux ; affichage
des 4 saisons × 3 marées avec les règles de passage du plan v6 (`travail/teide/v6/regles6.py`, calées sur trajets.rs), routes entre villes,
mesure marée / saisons sur les 12 états, contrôles des distances du plan v6. Enregistre au format `cartes/*.json` (version 1, h × 100 en
int16, couches en bits, lieux en u). Point de départ : la structure C (`cartes/teide_C_depart.json`). Le moteur reprendra ce fichier
pour la suite (emplacements, essaims, lignes, export) une fois la géographie validée par Jonathan.

**D294 · 08/12/2026 · Bastions du front : un jeu fixe, placé une fois pour toutes** (Jonathan, d'après la maquette « Front de l'Essaim »,
planche Teide encerclée, D848) : un bastion actif devant chaque couvée isolée, du côté de la voie de train ; **pas un bastion par couvée
du grand nid** (« ça ferait trop ») : le grand nid a quelques bastions, **plus loin** que ceux des couvées (« pas de bastion trop proche
du grand nid, il faut un rayon plus large ») ; **un bastion de repli pour deux bastions actifs** ; un bastion (actif ou de repli) **autour
de chaque Métropole et de la Capitale**, sans être trop près d'un bastion existant. **Aucun autre bastion n'est créé en jeu** : un bastion
tombé doit être reconquis, donc leur emplacement compte beaucoup. Remplace les chaînes de forts sur anneaux de la retouche n° 3 (essai).
Distances et nombre de bastions du grand nid : choix provisoires dans `maquettes/outils/carte/retouche/CRITERES3.md`.

**D295 · 08/12/2026 · Forêt dense d'équilibrage : saisons et règles de pose** (Jonathan, 08/12 ; suite de D327 et D328, retouche D327 dans
`maquettes/outils/carte/d327/`, elle-même encore proposition) : **la forêt d'été camoufle au printemps et en été, la forêt d'hiver en automne
et en hiver** (remplace pour la forêt dense le choix provisoire de D328, où la forêt d'été allait jusqu'à l'automne). Règles de pose : pas de
bois à moins de 15 km d'un Superviseur ; un plafond d'angle mort par Superviseur (65 %, cible du brief) ; des bois placés sur les routes les
plus courtes entre les bases ; **la forêt peut pousser entre 3 et 25 km d'un fort** (lecture provisoire : pas de bois à moins de 3 km d'un
fort, la règle des 15 km ne vaut pas pour les forts).

**D296 · 08/12/2026 · La forêt dense reste, même si elle allonge les raids au sol** (Jonathan, 08/12 : « il faut que la forêt soit présente,
c'est une mécanique de gameplay utile en fin de jeu » ; suite de D327, D295, Q-D327-4) : la forêt dense d'équilibrage est posée sur toutes
les planètes à la part réglée sur le rapport sol / air (0,6–0,7) ; on ne la réduit pas pour tenir la durée sol / air (≤ 1,6) ni l'angle
mort du réseau (22–28 %) : ces deux cibles du brief passent après. Retouche D327 elle-même encore en proposition.

**D297 · 08/12/2026 · Cartes de surface : on garde le format v3, sans volcan ni marais lent, rendu à la fin** (Jonathan, 08/12 ; suite de D327) :
- **Format** : on garde 4 800 × 3 000 u des cartes v3 (« j'apprécie le design des map v3 ») ; le passage à 4 000 × 4 000 ne se fait que s'il
  devient plus utile et plus simple.
- **Pas de volcan** (« ça rend mal »). **Fleuves, rivières et lacs** sur les cartes.
- **Pas de marais qui ralentit** : les 16 marais de D327 venaient d'un malentendu (Jonathan parlait des marées) et sont retirés. Un terrain
  lent pourra venir plus tard, sous un autre nom et en plus des marées.
- **Merveilles** mises de côté (« je ne suis plus trop sûr de t'en faire faire »).
- **Rendu graphique** (tuiles, décor) lancé une seule fois, quand les cartes sont prêtes et finies.

**D298 · 08/12/2026 · Une marée différente par saison, qui coupe de grands axes** (Jonathan, 08/12 ; précise D160, D174) :
- Chaque saison a trois temps : un côté haut, l'autre bas → équilibre → l'inverse.
  **Été** : haut-gauche haute, bas-droite basse ; **hiver** : le contraire de l'été (haut-droite haute, bas-gauche basse) ;
  **printemps** : gauche haute, droite basse ; **automne** : l'inverse du printemps.
- La marée doit **dévier le chemin sur de gros axes** : couper par exemple tout l'accès à un autre continent, pour obliger à passer par une
  route un peu plus longue ailleurs.
- Toujours : **chaque point de la carte est joignable par deux chemins différents**, qui ne sont ni parallèles ni ne se croisent.

**D299 · 08/12/2026 · Marée en 3 temps dans le jeu ; un ou deux barrages par planète** (Jonathan, 08/12 ; suite de D298) :
- **3 temps de marée** par saison (un côté haut → équilibre → l'inverse) : les cartes passent de 8 à **12 états** (4 saisons × 3 temps).
  Le serveur (gestion de la marée et des trajets) sera adapté au moment de l'export des cartes.
- **Barrages** : quelques grandes étendues d'eau (lacs de retenue) tenues par **un ou deux barrages** par planète ; chaque barrage se
  déverse dans un **canal** qui se ramifie en **rivières et cours d'eau**. En temps normal ces ramifications ne bloquent rien.
  **Barrage détruit** : les ramifications montent et rendent le territoire plus difficile à traverser ; la gravité **dépend de la saison**.
- Plage D150–D299 pleine : les décisions Cartes continuent dans `DECISIONS-D1000-D1099_cartes.md`.
