# Décisions D1200 à D1299 — Gameplay

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier. Plage donnée par Preda le 16/12/2026, après D300–D399 (pleine à D399).

**D1200 · 16/12/2026 · La Fonderie dans la maquette ; l'Assembleuse en vue à 35°** (Preda : « travaille sur la fonderie et
améliore l'assembleuse graphiquement ») — maquette v29 (version 1797425167-6428), choix provisoires :
- **La Fonderie est une page de bâtiment** et le premier maillon de la chaîne (Fonderie › Façonneuse › Assembleuse ›
  Constructeur).
  - **Onglets** : Fonctionnement, un onglet par poste, Moules.
  - **Le four** : il fond 100 kg de minerai par heure, +12 % par niveau, d'après `donnees/production.toml [fonderie]`. Il faut 2 kg de minerai pour 1 kg de métal,
    et il reste 0,1 kg de déchets miniers.
  - **Une coulée** : 16 cubes, soit 16 kg (1 cube = 1 kg, Q-ING68). Elle prend 32 kg de minerai et environ 19 minutes au
    niveau 1.
- **Un poste de coulée par ligne de la Façonneuse** (Q-ING69).
  - **Son moule** est celui de l'entrée de la ligne. On le change depuis le poste ou depuis l'entrée de la ligne : la
    fenêtre de l'entrée mène au poste d'un clic. Une ligne sauvegardée continue de produire avec sa sauvegarde.
  - **Son métal** est celui du produit de la ligne (ferrite → fer, cuprite → cuivre).
  - **« Couler »** prend le minerai à l'Entrepôt et rend les coulées et les déchets miniers.
- **L'onglet Moules** montre les cinq moules : ceux du Worker, les pièces qui en sortent sans perte (D394) et l'origine de
  chacun (Q-ING70).
  - Le lingot est de base.
  - Le disque s'achète à la Métropole.
  - Le carré, l'étoile et le moulin se trouvent dans les épaves.
  - Tous se fabriquent aussi à l'Assembleuse (D393).
- **L'Assembleuse passe dans la vue à 35° de la Façonneuse.**
  - **Tables de travail en volume**, chacune avec son outil, qui descend quand elle travaille :
    - foret qui tourne ;
    - torche à arc ;
    - visseuse ;
    - galets de la Tréfileuse ;
    - réservoirs à tuyau et buse : carburant pour la Remplisseuse, couleur choisie pour le Peintre.
  - **Bras-portique** : chariot sur le rail ou socle, colonne, flèche télescopique et pince qui tient la pièce en l'air. La
    lettre du bras est au-dessus de sa tête.
  - **Rails d'acier et tapis en relief.**
  - Le clic tient compte de la perspective, comme sur la Façonneuse.
- **Questions ouvertes** :
  - la Fonderie demande-t-elle son propre mini-jeu (Q-ING71) ?
  - bannière de la Fonderie : image libre à trouver en ligne (Q-ING72).

**D1201 · 16/12/2026 · La Fonderie reste une page de réglage ; sa scène est refaite** (Preda : « la page réglage suffit pour
l'instant », réponse à Q-ING71 ; « améliorer la qualité graphique, rendre ça plus immersif et cohérent ») :
- **Pas de mini-jeu propre à la Fonderie pour l'instant.**
- **La scène du poste de coulée** (maquette v30, version 1797426344-ab43 ; refaite en 3D en v31, D1202) passe en pleine largeur, dans le langage des plateaux.
  - **Décor** : un mur de fond avec ses conduites, des flaques de lumière chaude au sol et une vignette.
  - **Minerai** : une trémie et un tapis d'alimentation.
  - **Four à arc** : creuset au bain animé, trois électrodes sous potence avec des arcs quand la Fonderie coule, la température
    du métal (fer 1 538 °C, cuivre 1 085 °C), une cheminée qui fume et un bac à déchets miniers.
  - **Poche sur portique** : elle se remplit au four, traverse, bascule et verse avec des étincelles.
  - **Moule** : la coulée se remplit puis refroidit, du blanc au métal, avec de la vapeur.
  - **Sortie** : la coulée est démoulée sur le tapis qui mène à la ligne de la Façonneuse.
  - **Étiquette d'étape** : elle suit le cycle et dit « aperçu » quand la Fonderie est à l'arrêt.

**D1202 · 16/12/2026 · « Déchets miniers », jamais « scories » ; le poste de coulée passe en vrai 3D** (Preda : « on a dit
qu'on utilise le mot déchets miniers plutôt que scories » ; « la représentation est encore très grossière et ne fait pas très
futuriste / usine ») :
- **Le mot** : ce qui reste de la fonte s'appelle **déchets miniers** partout dans la maquette (stock de l'Entrepôt, résultat
  d'une coulée, bac de la scène, notes) et dans D1200–D1201.
  - Les données du jeu (`code/donnees/objets.toml` id `scories`, `capitale.toml`, `production.toml`) et les pages du client
    (Raffinage, Recyclage, Fiche, image `obj_scories`) emploient encore « scories » : à reprendre par la session du code.
- **La scène du poste de coulée** (maquette v31, version 1797427113-a22d) est rendue sur la carte graphique (WebGL2, champ de
  distance comme les sprites de la vue Surface), environ 4 ms par image.
  - **Lumière** : ombres douces, occlusion, reflets ; lumières chaudes du bain, du jet et de la coulée.
  - **Halle** : dalles au sol, couloirs lumineux qui défilent quand la Fonderie coule, mur à nervures avec bandeau cyan et
    écrans, zone du four marquée au sol.
  - **Silo de minerai** et tapis d'alimentation où roulent les pierres.
  - **Four à induction** à la place du four à arc : creuset en céramique, bain en fusion, quatre bobines de cuivre qui
    s'allument quand la Fonderie coule, cage d'acier, bec de coulée. Pupitre derrière.
  - **Bac à déchets miniers** rayé jaune et noir, braises dedans.
  - **Bras robot articulé** (tourelle, deux segments, poignet) à la place du portique : il prend la poche au four, tourne,
    verse dans le moule avec des étincelles, revient.
  - **Poste de moulage** : la coulée prend la vraie forme du moule (lingot, disque, carré, étoile, moulin), passe du blanc au
    métal en refroidissant, avec de la vapeur, puis est éjectée sur le tapis de sortie.
  - **Hologramme** cyan de la forme du moule au-dessus du poste tant qu'il attend la coulée.
  - **Tapis de sortie** à chevrons lumineux jusqu'au portique « vers la ligne n » de la Façonneuse.
  - **Étiquettes** reliées à leur machine ; l'étape du cycle en haut à droite.
  - Sans WebGL2 (ou pendant la préparation), l'ancienne scène 2D s'affiche.

**D1203 · 16/12/2026 · Le poste de coulée ne montre que des tapis qui entrent et qui sortent** (Preda : « il ne faut pas
montrer l'entrée depuis l'Entrepôt ni la sortie vers l'Entrepôt, juste des tapis qui rentrent et qui sortent ») :
- **Plus de silo de minerai, de bac à déchets ni de portique « vers la ligne »** dans la scène.
- **Trois tapis traversent le bord du cadre** :
  - le minerai entre par la gauche et passe sous un capot d'entrée du four ;
  - les coulées sortent par la droite ;
  - les déchets miniers tombent par une goulotte rayée au pied du four et sortent vers l'avant, sur un tapis à chevrons ambre.
- **Qualité** (maquette v32, version 1797427626-3b7f) :
  - rendu 1,5 fois plus fin puis réduit, pour des bords lisses ;
  - halo calculé par la carte graphique sur tout ce qui brille (bain, bobines, coulée, écrans), à la place des lueurs dessinées à
    plat ;
  - usure des surfaces (tôles, sol) ;
  - deux conduites descendent du plafond sur la cage du four ;
  - pendant que le rendu se prépare, un écran sombre « Préparation du rendu… » remplace l'ancienne scène 2D.

**D1204 · 16/12/2026 · Autocritique du poste de coulée et corrections** (Preda : « fais une autocritique de tes graphismes et
améliore ») — maquette v33, version 1797429392-defd :
- **Matières** : tout avait le même aspect « plastique bleu ». Les métaux reflètent maintenant la halle selon l'angle :
  - cuivre des bobines ;
  - acier sombre des structures ;
  - chrome des vérins ;
  - bras peint en ambre.
- **Lumière** : elle venait plate d'un seul côté. Des projecteurs au plafond éclairent chaque poste, avec des faisceaux légers dans
  l'air, et la lumière générale a été baissée pour le contraste.
- **Sol** : les carreaux faisaient « jeu vidéo ». Le sol est fait de tôles 2 × 1 de teintes variées, avec un caillebotis sous les
  machines et de fines bandes de sécurité rayées autour.
- **Mur** : il répétait le même écran. Il a maintenant :
  - des panneaux de teintes variées, avec un joint ;
  - des grilles d'aération ;
  - un écran un panneau sur trois et des voyants ;
  - une conduite basse.
- **Four** : il ressemblait à un radiateur à ressort. Les bobines ont des entretoises isolantes et le four a des vérins de
  basculement. Le bain a une croûte qui flotte et des bords plus sombres. Le pupitre a un vrai écran (courbe, jauges).
- **Bras** : il ressemblait à une lampe de bureau. C'est maintenant un bras industriel peint ambre, plus épais, avec ses moteurs
  d'articulation en travers et un câble.
- **Produits** : le minerai est fait de pierres irrégulières et pailletées, et non plus de cubes. Les coulées sont en acier sombre,
  et non plus roses. Le jet de métal est plus épais.
- **Tapis** : les chevrons sont plus discrets et des rouleaux sont visibles sur les flancs.
- **Cadrage** : il est resserré sur les machines (moins de sol vide).
- **Calcul** : rendu à 1,3 fois puis réduit, scène à 30 images par seconde.

**D1205 · 16/12/2026 · Une scène animée qui explique la machine, en tête de l'onglet Fonctionnement des trois bâtiments**
(Preda : « cette animation plutôt sur la page Fonctionnement que dans Poste 1 ; pas besoin d'indiquer le minerai, les
déchets, le four, le bras… l'illustration doit le faire comprendre seule. Fais la même chose pour la Façonneuse et
l'Assembleuse, très cinématographique, jeu triple A ») — maquette v34, version 1797431024-ecd5 :
- **Fonderie** : la scène du poste de coulée passe dans Fonctionnement. Elle n'a plus aucune étiquette ni bandeau d'étape.
  L'onglet Poste ne garde que les réglages.
- **Aucun texte dans les scènes** : l'image seule montre comment la machine travaille.
- **Façonneuse** :
  - le lingot passe par un four de chauffe à induction et en sort rougeoyant ;
  - une scie circulaire le coupe en deux, avec une gerbe d'étincelles ;
  - une presse hydraulique aplatit les deux moitiés en plaques, avec un éclat d'étincelles et de la vapeur ;
  - les plaques repartent sur le convoyeur.
- **Assembleuse** : une cellule de trois bras robots autour d'un poste.
  - La pince prend le corps au poste d'alimentation et le pose sur la plaque.
  - La torche soude le pied pendant que le plateau tourne : arc bleu, étincelles, cordon rouge qui refroidit.
  - La pince pose le couvercle.
  - La visseuse serre les quatre vis.
  - La pièce finie repart sur le convoyeur.
  - Décor de la cellule : barrières lumineuses au fond et anneau lumineux au sol.
- **Rendu commun**, sur la carte graphique :
  - caméra en perspective qui glisse lentement ;
  - grande halle : sol poli qui reflète, verrières, piliers, poutres ;
  - projecteurs dont les faisceaux se voient dans la brume ;
  - étalonnage froid dans les ombres et chaud dans les lumières ;
  - halo, légère aberration sur les bords, grain de film ;
  - rendu à 30 images par seconde.

**D1206 · 16/12/2026 · Les trois scènes de Fonctionnement partagent l'angle et le décor de la Fonderie** (Preda : « fais une
autocritique des scènes Façonneuse et Assembleuse et améliore ; je voudrais le même angle de caméra que la Fonderie ») —
maquette v35, version 1797431985-601c :
- **Caméra** : vue fixe à 35°, sans perspective, comme au poste de coulée. La caméra glissante en perspective est abandonnée.
- **Décor** : celui de la Fonderie, repris tel quel.
  - Mur proche à nervures, avec son bandeau cyan, ses écrans, ses voyants et ses conduites.
  - Sol en tôles, caillebotis sous les machines, bandes de sécurité rayées, couloirs lumineux.
  - Tapis à chevrons cyan.
  - La grande halle (verrières, piliers), la brume grise et les poteaux lumineux de devant disparaissent.
- **Façonneuse** :
  - four de chauffe : ouïes rougeoyantes sur le dessus, deux conduites qui montent au mur ;
  - scie : montants plus épais, carter ambre ; un laser rouge marque la ligne de coupe sur le lingot avant la descente de la lame ;
  - presse : enclume, couronne ambre avec son liseré, voyant vert ou rouge, coulisseau rayé jaune et noir.
- **Assembleuse** :
  - cadrage resserré sur la cellule ; caillebotis et bandes de sécurité autour de chaque bras ;
  - caissons d'alimentation à liseré ambre ;
  - corps en acier sombre usiné, avec un anneau lumineux ;
  - mors de pince visibles, torche avec son tuyau, visseuse avec un anneau cyan, vis chromées.

**D1207 · 16/12/2026 · Scènes de Fonctionnement : bras hors du tapis, pièces tenues toujours visibles, chargement rapide**
(Preda : « les bras sont sur le tapis, des éléments pris par les bras disparaissent, optimise le chargement aussi ») —
maquette v36, version 1797433394-f729 :
- **Assembleuse**
  - Les deux bras sont posés derrière le tapis, sur leur caillebotis. Ils n'étaient plus sur le tapis lui-même.
  - L'alimentation (corps et couvercles) est placée derrière eux.
  - La visseuse descend d'une potence fixée à l'arrière et ne passe plus devant le produit. Ce n'est plus un troisième bras.
  - Le corps et le couvercle tenus par la pince sont dessinés à part : ils ne disparaissent plus en s'éloignant du produit.
- **Façonneuse** : la couronne de la presse est ajourée. On voit le coulisseau frapper les plaques.
- **Chargement** : sur ce PC, la préparation d'un rendu passe de 4 s à 1,0 s (Façonneuse), de 10 s à 1,4 s (Assembleuse) et
  de 19 s à 1,8 s (Fonderie).
  - Le compilateur recopiait cinq fois la description de la scène. Une seule boucle enchaîne maintenant ces étapes.
  - Les trois rendus se préparent en avance, l'un après l'autre, dès l'ouverture de la maquette.

**D1208 · 16/12/2026 · L'Assembleuse est réapprovisionnée en continu** (Preda : « il faudrait que quelque chose recharge
la table de l'Assembleuse pour qu'on ne se rende pas compte que c'est une boucle ») — maquette v37, version 1797433908-37ad :
- Deux convoyeurs à rouleaux arrivent de la gauche du cadre jusqu'aux postes d'alimentation : une file de corps et une file
  de couvercles.
- Après chaque prise de la pince, la file concernée avance d'un cran. La pièce suivante vient se placer au poste de prise.
- La fin du cycle est identique à son début : l'animation se raccorde sans saut.
- Les deux pièces fixes, qui ne bougeaient jamais, sont retirées.

**D1209 · 16/12/2026 · Mécanique crédible dans les scènes de Fonctionnement** (Preda : « la bascule du seau n'est pas
réaliste, il n'a pas d'anse qui le tienne sur le côté ; le lingot saute sur le tapis ; les pinces passent au travers de
l'objet ») — maquette v38, version 1797434418-12f7 :
- **Fonderie, poche de coulée** :
  - elle est tenue par un étrier en U pendu au poignet du bras ;
  - deux tourillons, un de chaque côté, la portent ; elle bascule autour d'eux grâce à un motoréducteur placé à l'avant ;
  - elle a un bec verseur, deux cerclages et un rebord.
- **Fonderie, démoulage** :
  - le tapis de sortie est surélevé, sur pieds, à la hauteur du dessus du moule ;
  - une plaque d'éjection soulève la coulée au ras du moule ;
  - un pousseur hydraulique la fait ensuite glisser sur le tapis. La coulée ne saute plus.
- **Assembleuse, pince** :
  - les doigts se ferment sur le bord de la pièce (rayon de la pièce plus épaisseur du doigt) et ne la traversent plus ;
  - ils descendent juste ce qu'il faut : le haut du corps, la tranche du couvercle.

**D1210 · 16/12/2026 · Finitions des scènes de Fonctionnement et boucle sans raccord** (Preda : « fais les améliorations
de qualité que tu proposes ; les pinces sont différentes entre la fin et le début ») — maquette v39, version 1797434944-ac70 :
- **Raccord de boucle** : la pince passe du réglage du corps à celui du couvercle, puis revient, en douceur et pendant que le
  bras est au repos. La fin du cycle est identique à son début.
- **Ombres de contact** sous tout ce qui est posé : coulées, lingots, plaques, palettes, files d'approvisionnement.
- **Matières** :
  - crasse dans les creux et éclats de peinture sur les pièces ambre ;
  - poussière au pied du four ;
  - revenu du métal (paille puis bleu) autour du moule ;
  - rougeoiement du bord du moule après la coulée.
- **Jet de métal** : épais à la sortie du bec, fin en bas, avec quelques gouttes.
- **Soudure** :
  - le produit ne tourne plus ;
  - la torche est coudée et montée sur le dernier axe du bras ; le poignet se place au-dessus du poste et seul l'outil fait
    le tour de la pièce ;
  - la visseuse se range plus haut pour lui laisser la place.

**D1211 · 16/12/2026 · Page du Constructeur et sa scène ; tapis de la Fonderie plus rapides** (Preda : « les déchets
n'avancent pas assez vite en dehors de la Fonderie et les minerais devraient rentrer un peu plus vite ; fais le Constructeur
aussi ») — maquette v40, version 1797436023-9d0f :
- **Fonderie** : le minerai et les déchets miniers avancent à la vitesse des chevrons de leur tapis, que le poste coule ou
  non. Il y a huit tas de déchets au lieu de six.
- **Constructeur** : le dernier maillon de la chaîne devient un onglet et a sa page, au format des autres.
  - La page n'a pour l'instant que l'onglet Fonctionnement, avec sa scène animée, toujours à l'angle de la Fonderie.
  - Un chariot autonome amène un châssis nu.
  - Deux bras à ventouse y posent quatre modules électroniques, pris sur deux convoyeurs qui sortent du mur.
  - Une trappe s'ouvre au sol, le panneau de couverture monte, un palan suspendu le pose sur le châssis.
  - Un balayage teste l'électronique : les voyants passent de l'orange au vert.
  - Le chariot repart. La fin du cycle est identique à son début.
- **Q-ING73** (ouverte) : le mini-jeu du Constructeur, ses lignes et ses réglages restent à définir.

**D1212 · 16/12/2026 · Le Constructeur monte une tourelle de combat** (Preda : « fais une autocritique de la scène du
Constructeur et améliore ; on fabrique des tourelles de combat ou des missiles, des choses très complexes ») — maquette v41,
version 1797436629-8c2c :
- **Rôle** : le Constructeur fait les objets les plus complexes, comme les tourelles de combat, les missiles et les châssis,
  avec beaucoup de pièces électroniques.
- **Autocritique de la v40** :
  - le châssis plat et sa plaque ne se lisaient pas comme un objet complexe ;
  - les gestes (prendre une boîte, la poser) répétaient ceux de l'Assembleuse ;
  - la scène n'avait pas de point focal, et le test par balayage ne prouvait rien.
- **Nouvelle scène** (cycle de 18 s, angle de la Fonderie, fin identique au début ; l'ancienne scène est gardée dans
  outils/scene-constructeur-v40.src.js) :
  1. Un chariot autonome amène un socle blindé octogonal.
  2. Le bras gauche y insère un noyau électronique, qui s'allume.
  3. La trappe s'ouvre, le plateau monte la tête blindée, et le palan la pose sur la couronne.
  4. Le bras droit prend un double canon sur sa file, le tourne et le glisse dans le mantelet.
  5. Calibrage : la tourelle pivote, lève ses canons et tire un laser de visée rouge ; le voyant passe de l'orange au vert.
  6. Le chariot repart.
- **Q-ING74** (ouverte) : les missiles passent-ils tous au Constructeur ? La liste de l'Assembleuse contient encore les
  missiles d'assaut I et II et les contre-mesures I et II.

**D1213 · 16/12/2026 · Constructeur spectaculaire sous l'emblème de Preda ; fente des déchets ; plus de trait bleu au sol ;
brief des animations des bâtiments** (Preda : « les déchets sortent magiquement d'un mur, il faut une fente, réaliste,
physique réelle ; supprime le trait bleu au sol ; du spectaculaire pour le Constructeur ; l'emblème de Preda sur les tourelles ;
un univers futuriste qui voue un culte fanatique à l'Impératrice ») — maquette v42, version 1797437776-3072 :
- **Règle générale** : aucun objet n'apparaît ni ne sort d'un mur plein ; il passe par une ouverture réelle, au cadre visible.
  La physique doit être crédible (chute, rebonds, recul, inertie).
- **Fonderie** : les déchets miniers quittent le four par une gaine qui descend dans un caisson de vidange posé contre son
  socle. Le tapis entre dans le caisson et ressort par une fente, à l'avant, éclairée par la chaleur. Les déchets refroidissent
  en avançant : leur lueur orange s'éteint.
- **Façonneuse, Assembleuse, Constructeur** : les lignes bleues pointillées du sol sont retirées. Au Constructeur, il ne reste
  que les deux rails de guidage du chariot.
- **Constructeur** (cycle de 22 s, fin identique au début) :
  - Le montage de la tourelle reste celui de D1212.
  - **Tir d'essai** : la tourelle se calibre, puis se verrouille au laser sur un **tunnel de tir** blindé, suspendu dans l'axe du
    tir. Il porte une collerette rayée et un gyrophare, allumé pendant l'essai.
  - Six coups alternés : recul de chaque tube, flamme de bouche, traçantes qui entrent dans le tunnel, impacts qui
    l'éclairent, fumée, gerbes d'étincelles.
  - Les **douilles** sont éjectées par le flanc. Elles suivent une vraie trajectoire (chute, rebonds, glissade) et finissent dans
    un **bac à douilles** du chariot, qui les emporte.
  - Un **pendule amorti** fait balancer les rubans de prière selon les accélérations du chariot, la rotation de la tourelle et
    le recul.
  - Une fois l'essai réussi, le voyant passe au vert et une **lumière dorée** descend sur la tourelle : l'emblème s'illumine.
- **Emblème de Preda** (fleur de lys dans un sceau rond à double anneau et perles, D416 et LANGUE-PREDACIENNE §6) :
  - sur la tourelle, sur le dessus et sur les deux flancs (émail rouge, or) ;
  - en or sur la face avant du socle ;
  - en grand sceau sur le mur du fond, entre deux oriflammes rouges à fleur de lys et queue d'aronde.
- **Culte** : un sceau de cire et des rubans de prière sont noués à la tourelle et au coude des bras (signes de l'Ordre des
  Bénédictrices). Il n'y a ni crâne, ni texte, ni Impératrice montrée (D414).
- **Brief** : `docs/BRIEF-ANIMATIONS-BATIMENTS.md` prépare une conversation dédiée aux scènes animées des 16 bâtiments de la
  colonie (règles de Preda, moteur à réutiliser, méthode, texte d'ouverture).

**D1214 · 16/12/2026 · Constructeur robotisé, gothique et néons, sans emblèmes** (Preda : « je n'aime pas trop les emblèmes
et la déco, enlève ; les câbles rendent mal ; davantage de robotique, on ne voit pas la différence de niveau entre Assembleuse et
Constructeur ; plus de bras, de détails ; tu peux laisser le sceau de cire ; un peu plus de gothique et de néon sur la machine »)
— maquette v43, version 1797439439-c29c. Remplace la partie « emblème » de D1213.
- **Retiré** : fleurs de lys et sceaux de Preda (tourelle, socle, mur), oriflammes. **Gardé** : le sceau de cire et ses
  rubans de prière, sur la tourelle et au coude des bras.
- **Plus de câbles** : le palan à câbles devient un **portique robotisé**. Son rail est porté par la poutre gothique, avec un
  chariot, un mât télescopique rigide à quatre étages et un plateau à ventouses. Il se gare à l'arrière, mât rentré, pour ne
  pas cacher la tourelle. Le plateau élévateur de la trappe monte plus haut (+0,5).
- **Plus de robotique**, avec quatre bras et le portique (l'Assembleuse n'en a que deux) :
  - bras arrière gauche : noyau électronique ;
  - bras arrière central : il serre à la **visseuse** quatre boulons sur le dessus de la tête, un à un (approche, contact,
    vissage avec étincelles, retrait) ;
  - bras arrière droit : double canon ;
  - bras avant droit, plus grand : il prend le **module de visée** (boîtier, objectif) au bout d'un convoyeur qui arrive de la
    droite, et le pose sur la tête.
  Le calibrage, le tir d'essai, les douilles et la lumière dorée de D1213 restent.
- **Gothique et néon** :
  - un portique à piliers fasciculés, avec chapiteaux et une poutre portant une **arcature d'ogives** soulignée de **néons
    rouges** ;
  - un néon vertical sur chaque pilier ;
  - un anneau néon au pied de chaque bras, un néon le long du bras ;
  - des néons sur le mât et le plateau du portique.
- Compilation du shader : la géométrie des bras est regroupée par matériau, sans `continue` dans la boucle, pour rester au
  niveau de la v42 malgré deux bras de plus.

**D1215 · 16/12/2026 · Constructeur : autocritique** (Preda : « fais une autocritique du Constructeur et améliore ») —
maquette v44, version 1797439813-0493.
- **Défaut de crédibilité corrigé** : les piliers du portique gothique étaient plantés dans le couloir du chariot, qui les
  traversait en arrivant et en repartant. Le portique recule (z −1,4) et s'élargit (piliers à x ±3,9, au-delà des files
  d'approvisionnement). Son arcature est abaissée pour rester dans le cadre.
- **Quart gauche vide** : un deuxième chariot attend son tour dans la file, avec le socle suivant. Le chariot de la cellule
  part de la file. Le suivant arrive (2–4 s) pendant le montage. La boucle reste invisible : à la fin, le chariot en attente
  est exactement là où le cycle le reprend.
- **Tourelle peu lisible** : elle se fondait dans le chariot sombre. Son blindage et son socle sont maintenant plus clairs et ses
  boulons en laiton. Une lampe de travail froide éclaire la cellule.
- **Reste à surveiller** : pendant le transfert de la tête (5–9 s), le mât du portique passe devant la tourelle.

**D1216 · 16/12/2026 · Constructeur à cadence infernale, textures attachées aux objets** (Preda : « corrige, cherche à
améliorer, et rends-le sur une cadence infernale ; il y a un problème de texture, quand les objets se déplacent la texture
reste fixe ») — maquette v45, version 1797441489-e9cd.
- **Textures** : le grain, les joints et les bandes des objets mobiles étaient calculés dans le repère de la halle, si bien que
  l'objet glissait sous une texture immobile. Désormais, chaque point touché est exprimé dans le repère de l'objet mobile le
  plus proche :
  - pour un bras : tourelle, bras, avant-bras et outil, chacun avec son propre repère ;
  - chariots, têtes, canons (avec la hausse et le recul), noyaux, modules et étages du mât.
  Les rayures des tapis à rouleaux avancent avec les pièces, d'un nombre entier de rayures par cycle, pour que la boucle ne se
  voie pas. **Règle pour toutes les scènes animées : tout ce qui bouge porte sa texture.**
- **Plus rien devant la tourelle** : la tête n'arrive plus par une trappe à l'avant, qui obligeait le mât à descendre devant la
  tourelle. Elle arrive sur un **berceau du chariot**, à côté du socle. Au premier arrêt, le portique la soulève pendant qu'un bras
  insère le noyau. Le chariot avance d'un cran, puis la tête est posée. Le portique ne quitte plus l'axe du chariot et se gare à
  l'arrière. La trappe, les portes et l'élévateur sont supprimés. Le chariot qui attend montre aussi sa tête sur son berceau.
- **Cadence infernale** : le cycle passe de 22 s à 11 s. Chaque bras tient la pièce suivante prête avant l'arrivée du chariot :
  - le noyau, au-dessus du premier arrêt ;
  - le double canon, en retrait à droite ;
  - le module de visée, sur le côté droit, bras tendu pour ne pas masquer la bouche des canons.
  Les gestes s'enchaînent sans attente (insertions en 0,2 à 0,3 s, quatre boulons en 1,4 s), et la rafale d'essai est de six
  coups en 0,6 s. Pendant les essais, chaque bras retourne chercher sa pièce suivante, si bien que la cellule n'est jamais
  immobile.

**D1217 · 16/12/2026 · Constructeur : autocritique de la v45** (Preda : « fais une autocritique du Constructeur et
améliore ») — maquette v46, version 1797441717-d683.
- **Berceau** : une fois la tête enlevée, il restait une grande dalle ambre vide qui ressemblait à un bloc provisoire. Il devient
  un socle sombre à quatre patins de centrage ambre, avec ses deux rails latéraux.
- **Avant-plan vide** : une **barrière immatérielle** de sécurité ferme l'avant de la cellule. Elle se compose de poteaux
  gothiques à pinacle et de trois faisceaux néon. Elle est assez basse pour ne masquer ni le chariot ni la tourelle, et parallèle
  au passage du chariot, qui ne la traverse pas.
- **Contrôle visible** : un **scanner d'inspection**, suspendu à la poutre gothique, balaie la tourelle montée d'un trait de
  lumière cyan avant le calibrage (5,3–5,7 s). Le trait se lit sur tout ce qu'il touche (tête, canons, module, et un bras s'il
  passe dessous). Un faisceau en éventail relie le scanner à la tourelle.
- **Reste à surveiller** : le bras avant droit traverse encore l'avant de la tourelle pendant la pose du module (≈ 0,8 s).

**D1218 · 16/12/2026 · Scènes animées de l'Excavation, de la Raffinerie et du Recycleur** (Preda : « propose-moi ce que
montrerait la scène de l'Excavation, de la Raffinerie et du Recycleur, avant de coder », puis « Je valide ») — nouvelle maquette
`maquettes/atelier-idees/animations-batiments/` (BRIEF-ANIMATIONS-BATIMENTS.md), v3, artefact
https://claude.ai/artifact/MCshKgJUmtCEofzvzh38e3 (version 1797442572-3e34). À valider ; rien dans le jeu.
- **Moteur** : celui de la maquette d'ingénierie, copié dans `outils/moteur.src.js`. Même caméra (D1206), cycle de 12 s pour
  les trois scènes, boucle vérifiée en pixels (0,9999 contre 0,0001 : écart égal à celui du milieu du cycle).
- **Excavation** : deux ROBX sur chenilles abattent un front de taille au tambour à pics (le bras monte et descend, la roche
  garde l'arc du tambour). Les éclats tombent sur la pelle, les bras de ramassage les poussent dans la chaîne, la queue les
  verse sur un tapis transversal, puis un transfert les envoie vers le tunnel de l'Entrepôt. Quand un tambour touche une veine
  d'exotique, la roche jette une lueur dorée et les voyants du robot passent à l'or.
- **Raffinerie** : tapis incliné depuis l'Entrepôt, concasseur à mâchoires et ses deux volants, crible vibrant, puis la
  **Séparatrice**, une trieuse à lumière dorée avec des souffles d'air. Il y a trois sorties : l'exotique part sous une arche
  gothique vers son tunnel, les minerais habituels vers le tunnel du milieu, et les déchets miniers par une trappe du sol. Les
  pertes sont la poussière aspirée par deux hottes. Les proportions suivent GISEMENTS.md §3.
- **Recycleur** : des bacs de déchets miniers arrivent sur un convoyeur à rouleaux. Le **bras chargeur** (le module, D837) en
  prend un, le vide dans le broyeur à deux arbres, puis le repose sur le convoyeur de retour. L'aimant suspendu retire la
  ferraille du broyat et l'envoie sur son tapis, vers un tunnel. La poussière passe par une trémie et un cyclone, puis descend
  dans le sol.
- **Règles du brief appliquées** :
  - **sans câbles**, avec du gothique et des néons rouges (D1214) : portail du tunnel de sortie, portique de la Séparatrice,
    arche de l'exotique, portique de l'aimant, néons du bras chargeur ;
  - sceaux de cire et rubans de prière ;
  - tout ce qui bouge porte sa texture (D1216), grâce à des matériaux sans motif pris dans la pièce, et à des roches texturées
    par leur normale.
- **Emblème de Preda** : un seul par scène, à l'étançon, à la Séparatrice et au broyeur, parce que Preda l'a demandé
  « là où il a sa place ». Cela va contre D1214 et reste à trancher (Q-ANI7).
- **Compilation** (Edge, à froid) : Excavation 4,6 s, Raffinerie 2,8 s, Recycleur 2,9 s, contre 4,5 à 4,8 s pour le
  Constructeur. L'Excavation dépasse encore l'objectif de 3 s.
- **Questions** : Q-ANI1 à Q-ANI7, dans les notes « À valider » de chaque scène.

**D1219 · 16/12/2026 · Constructeur : néon froid, sans moulures, ombres nettes, bras avant articulé** (Preda : « néon rose
c'est pas très beau, les moulures aussi c'est laid ; il y a un problème avec les ombres, je vois des auréoles partout ; les
poteaux sont inutiles ; le bras le plus près de l'écran ne se comporte pas de façon crédible ») — maquette v47, version
1797442881-cd4f. Remplace en partie D1213, D1214 et D1217.
- **Néon** : le rose devient un blanc bleuté froid, moins intense. Les anneaux néon au pied des bras sont retirés.
- **Moulures retirées** : l'arcature en ogives, les colonnettes, les chapiteaux et les cannelures disparaissent. Le portique
  garde deux piliers lisses à néon et la poutre qui porte le rail du portique de levage et le scanner.
- **Auréoles** : elles venaient de trois causes, toutes corrigées :
  - les cercles de sécurité peints au sol autour de chaque bras ;
  - une occlusion ambiante à longue portée (jusqu'à 0,46 u), qui assombrissait le sol en halo autour de chaque objet ;
  - une ombre de contact trop large sous les chariots.
  Les cercles sont retirés. L'occlusion est ramenée à une courte portée (0,22 u), dans cette scène seulement. L'ombre de contact
  est resserrée. Les ombres portées sont plus nettes (pénombre plus courte).
- **Barrière immatérielle retirée** avec ses poteaux.
- **Bras avant droit** : son poignet allait en ligne droite d'une pièce à l'autre, à travers son propre socle, d'où des postures
  repliées et penchées en arrière. Il se déplace maintenant comme un vrai robot : sa base tourne et le bras s'allonge ou se replie
  en arc autour du socle. Sa pose d'attente est confortable : bras ouvert vers la droite, sans masquer la bouche des canons.

**D1220 · 16/12/2026 · Scènes de Fonctionnement légères, image fixe, et Constructeur à créer dans le jeu** (Preda, à propos
de la scène du Constructeur : « c'est parfait tu peux le faire intégrer à la conversation Code », puis « avant, optimise au
maximum les performances pour que ce soit très léger à charger et à traiter, et trouve une alternative comme une image fixe pour
très petite config. Il faut créer le Constructeur et coder ce qui est nécessaire ») — maquette v48, version 1797443825-94fa.
Note : la décision de la v47 portait le numéro D1218, déjà pris par les scènes de l'Excavation ; elle est renumérotée D1219.
- **Qualité choisie par mesure** : cinq niveaux (Très haute, Haute, Moyenne, Basse, Image fixe). Chaque niveau fixe la
  définition du rendu (× 1,3 à × 0,5) et le nombre de pas de l'ombre, de l'occlusion, des faisceaux et de la marche du rayon.
  Les premières images sont chronométrées sur la carte graphique, puis une toutes les 5 s. On retient le plus beau niveau qui
  tient en 22 ms par image ; au-delà de 40 ms en Basse, on passe à l'image fixe. Le choix est gardé par appareil et par scène.
  Un petit bouton en haut à droite de la scène permet de le forcer.
- **Image fixe** de chaque scène (WebP 1396 × 404, 53 à 60 Ko). Elle s'affiche dès l'ouverture, pendant que le rendu se prépare,
  et à la place du rendu sur les petites configurations ou sans WebGL2. En « Image fixe », rien n'est compilé.
- **Pause** de la scène hors de l'écran.
- Coût mesuré (RTX 2080 Super) : Constructeur 13,4 ms en Très haute, 9,9 ms en Haute, 3,7 ms en Basse ; Fonderie 10,9 ms en
  Haute ; Façonneuse 4,5 ms en Très haute.
- **Intégration confiée à la conversation Code** : `docs/BRIEF-SCENES-FONCTIONNEMENT.md` (lot 21).
  - Moteur des scènes en module chargé à la demande.
  - Scènes de la Fonderie, de la Façonneuse et du Constructeur en tête de leur onglet Fonctionnement.
  - **Création du bâtiment Constructeur** : kit, données, page avec l'encart « À définir » et la scène ; mini-jeu à venir,
    Q-ING73.
  - Choix provisoire de l'Atelier : la scène de l'Assembleuse est portée mais pas branchée, le bâtiment n'existant pas encore.

**D1221 · 16/12/2026 · Excavation, Raffinerie, Recycleur : sans culte, vues resserrées, Recycleur à balles** (Preda : « j'aime
pas du tout les arch et symbole que ta fait pour le coté imperatrice, ne t'en occupe plus » ; la Raffinerie : « il suffit de
zoomer sur les 3 bâtiments broyeuse et trieuse » ; le Recycleur « doit broyer et compacter pour envoyer à la fonderie, pas besoin
d'une grande ligne, focus toi sur le bras » ; l'Excavation « plutôt un forage qui va descendre de plus en plus profond, dans
lequel des VCS décrochent des blocs veinés pour l'Entrepôt ou la Raffinerie ») — maquette animations-batiments v4, version
1797443880-823d. Remplace la partie « décor » de D1218.
- **Plus rien du culte de l'Impératrice dans ces scènes** : ni emblème, ni arche gothique, ni rosace, ni sceau, ni ruban, ni
  néon rouge. Q-ANI7 est close.
- **Raffinerie** : la caméra garde le même angle mais se resserre sur les trois machines (concasseur, crible, trieuse). La trieuse
  a un portique simple, avec une caméra de tri et une rampe de lumière froide. L'arche de l'exotique est supprimée, et les tapis
  de sortie quittent l'image.
- **Recycleur** : la scène est refaite autour du **bras chargeur**, plus grand et plus détaillé : tourelle qui pivote,
  contrepoids, moteurs, vérin.
  - Le bras prend le bac, le vide dans le broyeur à deux arbres et le repose sur le convoyeur de retour.
  - Le broyat glisse par une goulotte dans une **presse à balles**. Le plateau descend et compacte une balle, qu'on voit se
    former à travers la porte à barreaux.
  - La porte se lève, l'éjecteur pousse la balle sur le tapis, et le tapis l'emmène **vers la Fonderie** par un tunnel.
  - L'aimant, la ferraille et le cyclone sont supprimés.
  - Le rôle affiché dans le jeu (« un peu de ferraille, le reste en poussière ») ne correspond plus à la scène : Q-ANI8.
- **Excavation** : à refaire en forage. La proposition est soumise à Preda avant d'être codée. En attendant, l'ancienne scène
  reste, sans décor.
- **Compilation** (à froid) : Raffinerie 2,5 s, Recycleur 2,2 s.

**D1222 · 16/12/2026 · Excavation en forage, Recycleur repris** (Preda : « le recycleur a des gros problèmes de réalisme, et ne
fait pas très futuriste, les pinces du bras passent au travers et les effets sont moches » ; pour l'Excavation : « oui essaye ») —
maquette animations-batiments v5, version 1797444939-96d9.
- **Excavation = forage** :
  - Le puits est vu en coupe, avec le même angle de caméra : la paroi avant est enlevée.
  - Sur la plateforme de forage, deux robots ouvriers sur chenilles découpent au **laser** le contour d'un bloc veiné
    d'exotique dans la paroi du fond. La saignée rougeoie puis refroidit.
  - Chaque robot glisse ses deux doigts dans la saignée, arrache le bloc et le pose dans la **benne**. La benne monte sur ses
    rails vers la surface (Entrepôt ou Raffinerie), puis redescend vide.
  - La plateforme **descend d'un étage**, et dessous, le tambour de forage ronge le fond du puits.
  - Les niches laissées par les blocs remontent avec la paroi. Tout est calculé dans le repère de la plateforme, et la paroi
    se répète d'un étage à l'autre : la boucle ne se voit pas (vérifié en pixels).
  - Question ouverte : Q-ANI9 (le geste « laser puis arrachage » est-il le bon ?).
- **Recycleur** :
  - La pince à crochets pivotants, qui traversait le bac, est remplacée par **deux mors qui coulissent**. Chaque mor a un
    berceau entaillé qui porte un tourillon par-dessous. La pince s'ouvre complètement avant que le bras remonte.
  - Les points et nuages dessinés par-dessus l'image sont supprimés. Les déchets qui tombent du bac et les éclats dans la
    goulotte sont de **vrais objets 3D**, et le bac se vide face à la caméra.
  - Allure futuriste, dans la ligne du Constructeur (D1219) : broyeur et presse en panneaux graphite, liserés néon froid,
    écran de contrôle sur la presse, bandes néon le long du bras et anneau néon au pied.
- **Compilation** (à froid) : Excavation 1,6 s, Recycleur 3,0 s, Raffinerie 2,5 s.

**D1223 · 16/12/2026 · Excavation : le monte-charge** (Preda, sur le forage de D1222 : « j'imagine ça plutôt avec un
monte-charge rond géant dont on ne voit pas les extrémités, qui descend le long des parois, où des SCV détachent des parois et
chargent dans un conteneur déjà bien plein qui se trouve au premier plan au milieu du monte-charge et dont on ne voit que la
moitié. Conditions éreintantes et dangereuses, lumière qui vient du haut, plateforme peu éclairée, vieille, rouillée ») —
maquette animations-batiments v6, version 1797446904-60a0. Remplace la scène de forage de D1222 ; le Recycleur de D1222 reste.
- **Le lieu** :
  - un puits rond géant, vu depuis son monte-charge ;
  - le monte-charge est un plateau rond, rouillé et peu éclairé, dont on ne voit pas les bords ;
  - il descend sur deux rails à crémaillère scellés dans la paroi, avec un chariot et une lampe orange qui grésille sur chaque rail ;
  - la lumière tombe du haut du puits.
- **Le travail** : deux robots ouvriers à chenilles, au dessin original, dans l'esprit d'un engin de chantier piloté (pas
  une copie du SCV) :
  - chacun creuse au marteau-piqueur une saignée autour d'un bloc veiné ;
  - il glisse sa pince dans la saignée, arrache le bloc, recule et fait demi-tour ;
  - il jette le bloc dans le conteneur plein, au premier plan et coupé à moitié par le cadre ;
  - le bloc roule sur le tas vers la moitié cachée du conteneur.
- **Le danger** : les éclats du marteau et quelques cailloux tombés d'en haut passent dans le vide entre le plateau et la paroi.
- **Puis** le monte-charge descend d'un étage. Les niches déjà prises remontent avec la paroi, qui se répète d'un étage à
  l'autre ; la boucle ne se voit pas (vérifié en pixels).
- **Préparation du rendu** : environ 2,8 s, au niveau des autres scènes.
- **Question ouverte** : Q-ANI9 (comment le conteneur plein est évacué).

**D1224 · 16/12/2026 · Excavation : plus sombre, plus futuriste** (Preda, sur D1223 : « va falloir augmenter la qualité et
les rendre plus futuristes, et l'ambiance doit être sombre et angoissante ») — maquette animations-batiments v7, version
1797447311-6e6c. Le déroulé de D1223 ne change pas.
- **Robots** :
  - carapace graphite à panneaux, plaques d'épaules jaunes et noires usées ;
  - visière, liserés de néon froid sur le corps, les bras et les chenilles ;
  - pile d'énergie à anneaux lumineux dans le dos ;
  - marteau à impulsion dont les bobines s'allument à chaque coup.
- **Ambiance** :
  - paroi presque noire et ruisselante ;
  - lumière pâle qui tombe de très haut, dans une brume légère ;
  - le plateau est éclairé surtout par les lampes des robots ;
  - plateau en tôles graphite rouillées, néons de guidage à moitié morts, lampe orange qui grésille ;
  - lueur des veines dans le vide sous le plateau ;
  - conteneur blindé graphite avec un liseré de néon dont un segment est mort.
- **Préparation du rendu** : environ 2,9 s, au niveau du Recycleur. La boucle reste invisible (vérifié en pixels).

**D1225 · 16/12/2026 · Raffinerie et Recycleur dans la même ambiance que l'Excavation** (Preda : « fais les autres
pages », après D1224) — maquette animations-batiments v8, version 1797447752-5534. Le déroulé des deux scènes ne change pas.
- **Décor commun** : sol et murs de la halle deux fois plus sombres, bandes de danger usées et écaillées.
- **Machines** :
  - carénages en graphite à panneaux, avec des restes de peinture jaune écaillée (concasseur, crible, trieuse, broyeur, presse) ;
  - plus de doré ;
  - le bras du Recycleur passe en graphite, seule sa tourelle garde un jaune terni.
- **Lumière** :
  - brume plus dense dans les faisceaux ;
  - une lampe froide vacille de temps en temps ;
  - un éclairage orangé de service s'ajoute aux néons froids.
- **Préparation du rendu** : mesurée à environ 3 à 3,4 s sur ce PC, chargé ; à la même heure, l'Excavation, que ce lot
  ne touche pas, passait elle aussi de 2,9 à 3,3 s. Les boucles restent invisibles (vérifié en pixels).

**D1226 · 16/12/2026 · Scène animée de la Centrale, au charbon** (Preda : « Oui, la Centrale », puis « Le charbon ») —
maquette animations-batiments v9, version 1797448157-ddc2. Une ligne de la salle des machines, d'après GAMEPLAY-BATIMENTS.md,
dans la même ambiance sombre que l'Excavation.
- **Pompes** : deux pompes à pistons (bielle, manivelle, volant) au-dessus du puits de la nappe, sous une grille ; l'eau file
  le long du mur dans un tuyau à section vitrée.
- **Chaudière** : le charbon descend du silo dans la trémie, la grille à chaîne l'emmène dans le foyer ; par le hublot, les
  morceaux s'embrasent puis finissent en cendres. Le feu est la seule lumière chaude et il bat sur la salle.
- **Turbine** : carter ouvert sous une grille, cinq étages d'ailettes qui tournent, alternateur aux bobines de néon froid ;
  le courant repart par des conduits rigides dans le sol.
- Aucune jauge ni aucun chiffre : la température reste à imaginer ensemble (D995). Boucle de 12 s vérifiée en pixels,
  préparation du rendu 1,9 s.
- À valider : Q-ANI10 (une scène par combustible ?), Q-ANI11 (montrer autant de lignes que le joueur en a posé ?).

**D1227 · 16/12/2026 · Centrale en trois plans qui tournent, dystopiques et monumentaux** (Preda : « non ça va pas pour
la centrale, on va faire une rotation entre 3 petites scènes […] dystopique, épique, futuriste, usée et vieillie par des
années d'utilisation, qu'on ressente de la puissance et qu'on soit impressionné ») — maquette animations-batiments v10,
version 1797450694-ccf0. Remplace la ligne unique de D1226.
- **Rotation** : trois plans de 8 s, séparés par un passage au noir ; la boucle dure 24 s. Même angle de caméra (D1206) ;
  chaque plan avance lentement vers la machine, celui des turbines tremble.
- **Plan 1, les pompes de la nappe** : une batterie de groupes qui continue hors du cadre ; dans chaque groupe, trois pompes
  à piston plongeur sur un pont au-dessus d'un puits, un vilebrequin, un volant et un moteur. L'eau noire ondule au fond,
  l'eau refoulée file dans des sections vitrées.
- **Plan 2, la chaudière au charbon** : mur de tôles et de tubes, ballon de vapeur et soupapes qui crachent. La gueule du
  foyer est ouverte sur le feu. Un convoyeur verse le charbon en pluie dans la trémie, et la grille à chaîne l'emmène dans
  le feu. La pompe alimentaire aspire l'eau sous le sol et la refoule dans le ballon. Des braises jaillissent du foyer.
- **Plan 3, les turbines** : groupe turbo-alternateur sur sa table de béton ; les aubes filent sous les vitres de contrôle.
  Les barres de sortie montent vers le poste, et leurs traversées usées crachent des arcs.
- Échelle : 1 u ≈ 3 m. Les garde-corps, les échelles et les portes donnent la taille humaine.
- Chaque plan a son propre rendu, préparé après le précédent. Le premier s'affiche en 2,8 s ; les trois sont prêts en
  13 s environ, avant d'être nécessaires. Les raccords passent par le noir (vérifié en pixels).
- À valider : Q-ANI10 (une scène par combustible ?). Q-ANI12 : Preda parle de GW, alors que les règles comptent la
  puissance en MW ; l'image n'affiche aucun chiffre.

**D1228 · 17/12/2026 · Fonderie : toutes les formes de shapez2 en moules** (Preda : « il manque des moules à la fonderie,
j'avais dit toutes les shapes de shapez2 ») — maquette v49 :
- Trois moules de plus, les formes du mode hexagonal de shapez2 : **Hexagone**, **Fleur** (8 pétales) et **Pignon** (8 dents ;
  nommé ainsi pour ne pas se confondre avec le produit « engrenages », qui sort de l'étoile). Lettres H, F, G dans les codes.
- Ils restent en 8 secteurs sur deux étages, soit 16 cubes (D387), pas en 6 parties comme dans shapez2.
- La Fonderie compte maintenant 8 moules (lingot, disque, carré, étoile, moulin, hexagone, fleur, pignon). Les trois nouveaux
  se trouvent dans les épaves et se fabriquent à l'Assembleuse (Q-ING70) ; le Worker équipé les a.
- Aucune pièce ne sort encore sans perte de ces trois moules : à décider (Q-ING75). Dans shapez2, le moulin s'appelle
  aujourd'hui « losange » (même lettre W) : voir D1229.
- Vignettes, scène 3D du poste de coulée et hologramme du moule à jour. Le jeu (D1144) n'a encore que les cinq premiers.

**D1229 · 17/12/2026 · Le moule Moulin devient Losange** (Preda, réponse à Q-ING76 : « Passer à Losange ») — maquette v49.1 :
le moule s'appelle **Losange** (8 pointes × 2), comme la forme W de shapez2 aujourd'hui ; l'objet « Moule losange », les textes
d'origine et le produit hélices suivent. La forme dessinée ne change pas. L'identifiant interne reste `moulin` (sauvegardes,
jeu D1144) ; le Code pourra renommer l'affichage de la même façon.

**D1230 · 25/12/2026 · Façonneuse, Assembleuse et Constructeur : mises en scène refaites** (Preda : « j'aimerai que tu retravaille /
ameliore la qualité visuelle des mise en scene de la façonneuse, assembleuse et constructeur ») — maquette
`maquettes/atelier-idees/scenes-ateliers/`, portée dans le jeu le jour même (« tu peut envoyer deja ça ») :
- **De vrais volumes** : les pièces sont sculptées (chanfreins, boulons, carters, vérins), avec de vraies matières, des ombres
  portées et un sol qui reflète. L'ancien rendu dessinait des formes par calcul, d'où l'aspect lisse et les jaunes brûlés.
- **Gardé** : l'angle à 35° sans perspective, le cadre 1396 × 404, les néons froids, ni emblème, ni moulure, ni câble qui pend.
- **Façonneuse** (7 s) : four à induction ouvert sur le métal, scie circulaire sur portique, presse à quatre colonnes qui frappe
  deux fois.
- **Assembleuse** (11 s au lieu de 10) : bras à pince, bras soudeur, visseuse sur portique, anneau de contrôle. Les gestes sont
  recalés pour que les bras ne se croisent jamais.
- **Constructeur** (11 s) : la chorégraphie validée en D1220 ne change pas ; tourelle, chariot, bras et tunnel de tir sont refaits.
  Le sceau de cire et ses rubans restent sur la tourelle.
- **Qualité automatique** : quatre niveaux, puis l'image fixe si la machine est trop lente. « Haute » coûte environ 2 ms par image
  sur la carte graphique de Preda.
- **Dans le jeu** : `client/src/lib/scenes/ateliers/`, copié de la maquette par `outils/scenes-ateliers.mjs` (41 Ko compressés, chargés à
  l'ouverture d'un de ces ateliers). Bannière en « Haute » au mieux, 24 images par seconde ; bouton de qualité au téléphone.
- **Deuxième passage** (« refaire un passage partout pour ameliorer », 25/12) : grain et usure des matières, faisceaux et lueurs dans
  l'air, étincelles de la presse, mobilier d'atelier au pied des murs, éclair du tir retenu au Constructeur.
- **Fonderie refaite** (8 s) avec le même moteur : tapis de minerai, four à induction, poche portée par un bras, moule creusé à la
  forme de la recette (cinq formes, fer ou cuivre), vérin, refroidissement, sortie des déchets. L'hologramme bleu de la forme est
  retiré : le creux du moule la montre. Au téléphone, le cycle garde la même vitesse à l'arrêt.
- L'ancien moteur (`lib/scenes/moteur.js`) et `outils/scenes-fonctionnement.mjs` sont supprimés.

**D1231 · 25/12/2026 · Centrale et Recycleur : nouvelles scènes en maquette, vignettes du téléphone** (Preda : « ok pour 1 et 2,
mais les scenes de la central et recycleur etait pas folle, si tu peut faire mieux hesite pas. non pas besoin pour le son ») —
maquette `maquettes/atelier-idees/scenes-ateliers/`, moteur de D1230. Remplace les scènes de D1225 et D1227, jamais entrées dans le jeu.
- **Centrale au charbon** (8 s, un seul plan) : trémie, grille à chaîne et gueule de feu ouverte ; pompe à trois pistons ; ballon de
  vapeur ; turbine de neuf étages, carter ouvert d'un quart ; alternateur aux bobines de cuivre ; arcs entre les traversées de sortie.
- **Recycleur** (8 s) : grappin à cinq griffes sur pont roulant, broyeur à deux rouleaux à crocs, éclats sur tapis montant, presse à
  quatre colonnes, porte levée, balles de ferraille.
- **Dans le jeu** (Preda, 25/12 : « Oui, envoie tout, puis poursuit avec d'autre batiment ») : bannière sur PC ; au téléphone, à la suite
  de la Salle des machines pour la Centrale, en bas de la page pour le Recycleur. Vues en 1920 (Centrale), 1366, 1024 et 390. Pas de son.
- **Vignettes** de la liste du téléphone : Fonderie, Façonneuse, Assembleuse et Constructeur montrent une vue tirée de leur scène
  3D (`VIGNETTES`, `lib/images.ts`). Centrale et Recycleur aussi. Les autres emplois des photos ne changent pas.

**D1232 · 25/12/2026 · Raffinerie et Fusionneur : nouvelles scènes en maquette** (Preda : « poursuit avec d'autre batiment ») — même
maquette et même moteur que D1231, à la place des photos actuelles. PROVISOIRE : choix des deux bâtiments fait par Claude.
- **Raffinerie** (8 s) : blocs de roche sur un tapis montant, concasseur à mâchoires et son volant, tambour à barreaux qui brasse les
  pierres, portique de lecture, trois vérins qui poussent teidite (rose), ferrite (rouille) et cuprite (vert) dans leurs bacs ; les
  déchets restent sur le tapis.
- **Fusionneur** (8 s) : cinq modules identiques (D1605) soulevés et serrés entre deux aimants à bobines de cuivre, chauffés à blanc ;
  il en sort un seul, plus gros, qui refroidit sous des buses.
- Boucles sans saut. Coût par image, Très haute à Basse : 4,1 / 2,1 / 1,1 / 0,6 ms et 3,3 / 1,9 / 1,0 / 0,5 ms (RTX 2080 SUPER).
- **Rien dans le jeu** tant que Preda ne les a pas jugées. Pas de son.

**D1233 · 25/12/2026 · Raffinerie et Fusionneur en jeu, après une passe de critique** (Preda : « oui tu peut mettre les deux, puis fait une
passe de critique et amelioration ») — même branchement que D1231 : bannière sur PC, bas du Fonctionnement au téléphone, vignettes.
- **Raffinerie** : bacs entiers dans l'image, tambour clair avec un tube de lumière derrière les pierres (il était noir sur noir), concasseur
  habillé (ouïes, trappes ambre), poussière deux fois plus légère pour voir la roche se casser, vérins de tri plus gros.
- **Fusionneur** : chaque module est une cage d'acier autour d'un cœur, seul le cœur chauffe (le module entier avait l'air d'un bloc de
  plastique rouge) ; voyants éteints pendant la chauffe, rallumés une fois froid ; refroidissement en potence, sans poteau devant, vapeur visible.
- **Cadrage jugé dans le jeu, pas dans la maquette** : la fusion tombait derrière les onglets ; elle est remontée au centre de la bannière.
  À 1024 px de large, l'encart des chiffres en couvre encore une partie.

**D1234 · 25/12/2026 · Entrepôt et Cuisine, scènes animées en maquette** (Preda : « poursuit avec d'autres batiments ») — choix des deux
bâtiments fait par Claude. Raffinerie et Fusionneur (D1233) en ligne sur le test le 25/12 (`58e1b009`).
- **Entrepôt** (18 s) : deux transstockeurs devant des rayonnages pleins (caisses, lingots, bobines, fûts) ; chacun prend la caisse arrêtée
  sur le tapis, la range, en sort une autre et la repose. Rayons gris exprès : en jaune, ils cachaient les machines.
- **Cuisine** (8 s) : denrées sur un tapis montant, trancheur, grande marmite brassée, doseur, presse à sceller, tunnel chaud. La scène ne
  montre **aucune recette** : toutes les denrées passent ensemble, et la déduction de D1433 reste entière.
- Quatre matières ajoutées au moteur (soupe, fruit, verdure, racine). Boucles sans saut. Coût, Très haute puis Basse : 5,3 / 0,7 ms et 3,9 / 0,6 ms.
- **Passe de critique** (Preda : « Critique-les d'abord », 25/12) : fourches qui passent sous la caisse sans traverser l'étagère ni le tapis, un
  voyant sur sept allumé dans les rayons, rayons assombris, gyrophare quand un chariot roule, lingots de fonte et de cuivre ; ragoût qui bout,
  reflets brûlés retirés (surface, tuyau, tiges), quatre contenus de barquette au lieu d'un, dessus du tunnel habillé. Coût : 5,1 / 0,9 ms et 4,0 / 0,6 ms.
- **Dans le jeu** (Preda : « oui met les deux ») : bannières sur PC, vignettes, et au téléphone sous le contenu pour l'Entrepôt, en bas du
  Fonctionnement pour la Cuisine. Pas de son. Envoi sur le test à demander.

**D1235 · 25/12/2026 · Quai et Labo, scènes animées en maquette** (Preda : « oui met les deux puis fait la suite ») — choix des deux bâtiments
fait par Claude, à juger par Preda avant de les mettre en jeu.
- Première version refusée (« c'est bof ») : un seul bras et trois composants au Labo, un petit cargo vu en entier au Quai.
- **Consigne de Preda** : un labo **industriel** où des centaines d'androïdes travaillent ; un quai vu comme un **chantier naval**, où l'on comprend
  qu'on charge des vaisseaux ou des véhicules **sans jamais en voir la forme entière**.
- Deuxième version refusée aussi : « non c'était pas une bonne idée pour le labo », et au Quai « je ne veux pas d'androïde, il faut que ce soit
  tout automatique avec des bras, comme le reste ». **Règle : aucun personnage dans les scènes d'atelier**, seulement des machines.
- **Quai** : troisième version refusée aussi (chantier naval à quatre bras) : « ce n'est pas le rôle du Quai que de réparer le véhicule », et un bras
  qui pose sur un tapis qui pourrait entrer tout seul ne sert à rien. **Règle : la scène montre le vrai rôle du bâtiment (ici : charger et
  décharger), et chaque machine y est utile.** Quatrième version en maquette (24 s) :
  un portique de port prend un conteneur sur le tapis, l'empile sur le pont d'un cargo géant coupé par le cadre, en reprend un autre et le
  repose sur le tapis, qui l'emmène à l'Entrepôt.
- **Quai, cinquième version** (« améliore-la profondément », Preda, 25/12), en maquette, à juger : le cargo a maintenant une **cale ouverte et éclairée**.
  Le portique, plus massif, descend le conteneur sur une navette qui l'emporte sous le pont, puis remonte celui qu'une seconde navette a amené.
  Arche de contrôle sur le tapis d'arrivée ; éclairage de nuit, projecteurs qui suivent la charge.
  Passe suivante (« améliore encore ») : un bras pose les verrous d'arrimage sur les conteneurs qui partent à bord, un autre les retire au
  retour ; pinces d'amarrage, butoirs, passerelle du portique ; nacelle en retrait, cale plus lumineuse.
  Troisième passe : deux grands volets de soute relevés, sur vérins ; flanc blindé en relief ; lueur chaude là où les navettes passent sous le pont.
  Quatrième passe : verrous lumineux qui apparaissent puis disparaissent sous les bras, treuil qui tourne avec la charge, navette qui plie sous
  le poids, quatre sortes de conteneurs (dont le groupe froid), brume froide dans la cale.
- **Labo** (22 s) : **le prototype éclaté**, choisi par Preda parmi trois pistes (les autres : banc d'essai d'un moteur, accélérateur). Une machine en
  cinq tronçons sur un rail ; deux bras les écartent et les passent au lecteur, un troisième sort le cœur lumineux, puis tout est remonté. Un
  témoin s'allume sur le banc pour chaque pièce lue.
- **Labo dans le jeu**, envoyé sur le test avec l'Entrepôt et la Cuisine (D1234), accord de Preda du 25/12.
- Moteur : 1024 pièces mobiles possibles au lieu de 256. Boucles sans saut. Coût, Très haute puis Basse : Quai 4,6 / 0,8 ms, Labo 3,8 / 0,7 ms.
- **Correctif du moteur** (dans la branche, pour toutes les scènes) : si la carte graphique lâche une scène, l'image fixe s'affiche aussitôt,
  au lieu d'une surface blanche.

**D1236 · 25/12/2026 · Scènes d'atelier plus légères, Labo remis en scène, vaisseau reconnaissable au Quai** (Preda : « optimise les scenes pour
qu'elle soit le plus legere possible sans perdre en qualiter. et essaye d'ameliorer profondement le labo ») — moteur et Quai (« magnifique j'adore, upload le ») dans le jeu, Labo refusé
- **Moteur, même image** (écart moyen nul sur les douze scènes ; quelques points isolés par image) : 14 à 23 % de temps de carte graphique en
  moins, en Très haute. La caméra ne bouge pas : les triangles jamais vus sont écartés au chargement et le reste rangé du plus proche au plus
  loin ; ombre, relief et contact au sol ne se refont que là où des pièces bougent ; places des prises d'ombre écrites d'avance ; copie des
  volumes en mémoire vive rendue après le chargement. Essayé et retiré, sans gain : profondeur d'abord, ombre écourtée.
- **Labo, refusé** (« pas très epic », pas cohérent : pourquoi analyser sans fin la même pièce, d'où vient-elle ; pas un labo industriel de colonie ;
  y mettre « un coté alchimie ») (24 s) : même prototype éclaté, posé en diagonale. Deux bras écartent les tronçons ; un **anneau d'analyse** à cheval sur le banc les
  parcourt, s'arrête sur le cœur et le pousse à pleine puissance ; les mesures filent dans le sol jusqu'aux treize baies de calcul du fond, qui
  s'allument ; les bras remontent tout. Le troisième bras, le pupitre et les bouteilles ont disparu.
- **Quai** : retouches demandées par Preda. Plus de caisses sur le pont ni de réacteur. À droite, la coque s'arrondit en proue et la **vitre
  courbe en est la peau**, dans la continuité de la silhouette, sans rien qui dépasse ni antenne.
- Coût mesuré côte à côte, Très haute puis Moyenne : Quai 3,9 → 3,1 et 1,2 → 0,9 ms ; Labo 2,5 → 2,4 et 0,8 → 0,8 ms (scène plus riche).

**D1237 · 25/12/2026 · Labo « Grand Œuvre », cinq scènes corrigées, une fleur de lys partout** (retours de Preda du 25/12) — en maquette, à juger, rien dans le jeu
- **Labo, réinventé côté alchimie** (36 s) : le minerai de la colonie arrive par le mur du fond ; un bras le verse dans un grand creuset de verre ;
  des cornues de verre et de cuivre y ajoutent leurs essences, le bain change de couleur sous les arcs ; un treuil en tire lentement un cristal
  et le pose sur la ligne qui repart vers la colonie. Trois minerais, trois cristaux : turquoise, or, rubis.
- **Fusionneur** : les aimants passaient à travers les modules du lot voisin. Lots plus serrés : aucun contact sur tout le cycle (281 avant).
- **Centrale** : le ballon de vapeur recule, le tapis de charbon est dégagé. L'eau se voit : un réservoir de verre nourrit les pompes, et la vapeur
  refroidie y retombe en filet.
- **Cuisine** : plus de seconde cuisson. Après la presse, un tunnel enveloppe chaque barquette de papier kraft et en fait une ration ; un bras les
  empile sur un monte-charge, qui descend d'une couche par cycle vers les réserves.
- **Entrepôt** (36 s) : une ligne d'arrivée, une ligne de départ. Un transstockeur range ce qui arrive, l'autre sort une charge rangée plus tôt.
- **Passe de critique** : liquides plus profonds (veines, fond sombre, moins de grain), eau couleur d'eau, étincelles et arcs au Labo, éclair du
  Fusionneur adouci : on voit le module naître. Labo 1,9 ms et Cuisine 2,1 ms par image en Haute, 0,6 ms en Basse (RTX 2080 SUPER).
- **Fleur de lys** : un seul petit emblème par scène, sur le mur, une machine ou la coque (fonction `lys` de `hall.js`).

**D1238 · 25/12/2026 · Centrale et Labo recomposés, emblèmes sculptés** (retours de Preda du 25/12 au soir) — en maquette, à juger, rien dans le jeu ; remplace le Labo et la Centrale de D1237
- **Refusé** : le Labo « Grand Œuvre » (mise en scène mitigée), puis un essai de grande sphère de verre à anneaux (« très laid »), abandonné.
- **Labo** (16 s) : une recherche devient réelle. Une couronne projette le plan de lumière au centre d'un cercle ; un bras y pose un par un les quatre
  composants venus de la colonie, un autre les soude ; le métal remplace la lumière, un anneau scelle l'ensemble, le prototype part à droite.
- **Centrale** (8 s) : le feu brûle à vue sous un grand tambour de verre où l'eau bout ; la vapeur entre par le haut de la volute et fait tourner une
  grande roue à trente aubes, vue de face ; l'alternateur est derrière ; une pompe ramène l'eau.
- **Emblème** : une petite fleur de lys taillée, coulée dans le métal de son support, ton sur ton ; Preda la veut **très discrète** : ni doré, ni lumière,
  ni médaillon (fonction `coulee` de `moteur/embleme.js`).
- Haute 1,9 ms, Basse 0,6 ms par image (RTX 2080 SUPER) ; boucles sans saut.

**D1239 · 25/12/2026 · Retour aux premières versions, aliments moins plastiques** — sur le test le 25/12 ; annule le Labo et la Centrale de D1238
- **Preda préfère les premières versions** : Labo « prototype éclaté » (celui du jeu, D1235) et Centrale à turbine ouverte (celle du jeu, avec le tapis
  de charbon dégagé et le réservoir d'eau de D1237). Ne plus les recomposer sans demande. Les deux essais écartés sont dans `essais/`.
- **Cuisine** : vraies tranches (peau, chair, cœur, pépins ; rondes, demies, quartiers), légumes à teinte inégale et tachée, ragoût épais avec herbes et
  yeux de gras. Haute 2,0 ms, Basse 0,6 ms par image.
- L'emblème très discret de D1238 est gardé dans les douze scènes.
- **Peinture usée partout** (demande de Preda : « l'infrastructure est usée ») : éclats, métal à nu, un peu de rouille, rayures et coulures sur les bras,
  les machines et, plus légèrement, les murs. Ce qui sort des lignes reste neuf (pièces marquées, `marque`).

**D1240 · 25/12/2026 · Labo : la salle d'autopsie de l'Essaim** — idée de Preda ; sur le test le 25/12
- Les carcasses arrivent du front par un sas, sur des plateaux. Une arche les lit en coupe, un laser les ouvre, une seringue prélève leur essence et la
  verse au carrousel d'analyse, puis un four les réduit en cendres. Trois bêtes différentes (Grouillant, Cracheur, une volante), cycle de 36 s.
- Ce sont les bêtes validées du replay (D1726), dans leur pose de mort, tirées par `outils/carcasses.mjs` (72 Ko en ligne pour les trois depuis D1241).
- **L'ancienne scène du Labo (prototype éclaté) est gardée pour le Lance-missiles** (`moteur/lance-missiles.js`), à la demande de Preda. Remplace D1239 pour le Labo.
- Haute 2,2 ms, Basse 0,7 ms par image (RTX 2080 SUPER).

**D1241 · 25/12/2026 · Fusionneur : la presse à cinq enclumes ; chargement des scènes** — sur le test le 25/12, aspect à valider
- Demande de Preda : une scène plus travaillée, cohérente et réaliste, sans l'anneau du fond « qui sert pas à grand chose ».
- Un bras prend une **plaque** au distributeur et la loge au centre d'une table tournante. L'autre bras pose autour **cinq batteries identiques** (la
  règle du jeu). Cinq vérins en étoile les poussent sur la plaque, une **seconde plaque** s'enfile par-dessus avec ses tirants, et la presse soude le
  tout. L'ensemble sort encore rouge, refroidit et s'allume sur le tapis. Cycle de 25,5 s.
- Les deux plaques viennent des retours de Preda : le résultat doit être cohérent, « pour pas que sa es l air magique ». La pièce finale est exactement
  les cinq batteries entre leurs deux plaques, et chaque élément se voit arriver.
- L'ancienne scène est dans `essais/fusionneur-deux-aimants.js`. Haute 2,6 ms, Basse 1,0 ms par image (RTX 2080 SUPER).
- **Chargement** : chaque page ne télécharge que sa scène. Le programme de la carte graphique, qui faisait presque toute l'attente, ne contient plus que les
  matières utiles : un commun à huit ateliers, un propre à la Fonderie, à la Centrale, à la Cuisine et au Labo. Première scène prête en 1,3 s au lieu de
  2,3 s, les suivantes du même programme en 0,15 s ; plus long blocage de la page 0,12 s au lieu de 0,5 s. Image identique (écart mesuré : 2 sur 255 au
  plus sur onze scènes ; au Labo, l'arrondi des bêtes).
- Les bêtes du Labo sont pliées (`moteur/plis.js`) : 72 Ko au lieu de 159, mêmes triangles.

**D1242 · 25/12/2026 · Labo : le four a de vraies lances à flammes** — sur le test le 26/12, aspect à valider

- Retour de Preda : « le feu traverse les plaques pas encore brûlées ». Les flammes sortaient de points fixes, sous les plateaux.
- Rien ne brûle pendant que la ligne avance. Portes fermées, six buses au fond du foyer, au-dessus des plateaux, tirent sur la bête ; le feu prend sur son
  corps (jamais sur le plateau nu), retombe avec elle et s'éteint sur les braises. La bouche du four est plus haute, pour qu'on voie la rampe.
- Avis de Preda le 25/12 au soir : « le lance-flammes n'est pas assez impressionnant ». Refait le 26/12 : la rampe de six buses devient **trois lances à
  flammes sur rotule**. Elles pointent la bête une fois les portes fermées, s'allument, balaient la carcasse d'un bout à l'autre, puis se relèvent. Le feu
  redouble là où un jet passe ; escarbilles, fumée sous le linteau, lueur sur le sol de la salle.
- Moteur : deux sortes de flamme en plus dans `nuances.js` (5 = jet, 6 = grand feu vif), opaques, donc sans tache blanche quand elles se croisent.
- Cadrage (26/12, maquette, pas encore dans le jeu) : la vue du Labo se décale de 1,25 vers la droite. En 1366, le four tient entre l'autopsie et l'encadré
  des chiffres ; en 1024, on voit le bas du four et les flammes sous l'encadré. `outils/habillage.html` montre une scène sous le titre, l'encadré et les onglets.

**D1243 · 26/12/2026 · Ateliers : cinq corrections de logique** — dans le jeu, envoyé sur le test le 26/12, aspect à valider

- Retours de Preda. **Labo** : la seringue remplit la fiole placée dessous, plus la voisine. **Recycleur** : le cube ne se remplit plus tout seul ; les
  éclats tombent, s'entassent, le bélier les écrase et la balle est ce tas pressé. **Fonderie** : les cailloux brûlants (les déchets retirés du bain) et leur
  petit tapis sont supprimés. **Constructeur** : rouleaux élargis et rallongés, le noyau tient dessus en entier.
- **Un seul lingot** : celui de la Fonderie fait foi (`LINGOT`, exporté par `fonderie.js`), la Façonneuse reçoit le même. Sous la presse, la plaque
  s'allonge de ce qu'elle perd en épaisseur (volume constant).

**D1244 · 26/12/2026 · Entrepôt : le grand coffre** — dans le jeu, envoyé sur le test le 26/12, aspect à valider

- Une grille d'acier remplie de bacs sur trois étages, vue de haut ; on y voit minerais, lingots, bobines, fûts, cartes. Quatre navettes roulent dessus :
  deux descendent dans les puits ce qui arrive, deux remontent ce qui part. Six bacs par cycle de 36 s, rangés à six endroits et repartis dans un autre ordre.
- Trajets sans collision trouvés par `outils/navettes.mjs`. Coût : 4,8 ms en Très haute, 1,0 ms en Basse. Remplace les transstockeurs.

**D1245 · 26/12/2026 · Lance-missiles : assembler, dresser, monter** — dans le jeu, envoyé sur le test le 26/12, aspect à valider

- Quatre tronçons arrivent sur un banc et s'accostent ; deux bras les soudent, un troisième pose la charge dans sa baie. Le missile fini glisse sur la rampe,
  qui se dresse, déploie les ailettes et monte par la trappe, prête au tir. Le suivant s'assemble pendant ce temps. Cycle de 16 s. Coût : 3,4 et 0,7 ms.
- **Le missile ne part pas** (choix provisoire) : le tir reste un geste du joueur. L'ancien « prototype éclaté » n'est plus utilisé.

**D1246 · 26/12/2026 · Lance-missiles : le tir** — refusé par Preda le 26/12, remplacé par D1247

- Retour de Preda sur D1245 : « pas assez spectaculaire ». Tout se joue maintenant sur une seule rampe, au centre : quatre tronçons s'y accostent, deux bras
  les soudent, un troisième pose la charge. La rampe se dresse à 22°, un écran pare-flammes sort du sol, la salle s'éteint, le compte à rebours s'allume le
  long du rail : mise à feu missile retenu, puis départ. L'écran rougi refroidit dans la fumée, la lumière revient. Cycle de 16 s.
- **Le missile part pour de bon** (choix provisoire, contraire à D1245) : le rôle du bâtiment est de tirer. La scène tourne en boucle, sans lien avec les tirs du joueur.
- Rampe inclinée et non verticale : la bannière est large et basse, la flamme la traverse de gauche à droite.

**D1247 · 26/12/2026 · Lance-missiles : l'arsenal** — maquette, pas dans le jeu ; décor du mur de missiles jugé « un peu bof » par Preda le 26/12, remplacé par D1248

- Règles données par Preda : le Lance-missiles **ne fabrique rien**, il **entrepose et tire** ; le missile **ne s'allume jamais** à l'écran ; la scène doit
  occuper toute la largeur ; la fleur de lys, discrète, doit se voir. D1245 et D1246 sont donc abandonnées.
- Un mur de 57 alvéoles garde les missiles, pointe vers la salle, voyant vert quand l'alvéole est pleine. Une tourelle double roule sur toute la largeur,
  tire une paire à elle, revient au centre en pivotant, se dresse à 38° et éjecte les deux missiles au gaz froid, moteur éteint. Les suivants avancent dans
  leurs alvéoles. Cycle de 30 s : une paire à gauche, puis une paire à droite au rang du dessus.
- Fleur de lys gris clair sur le pilier du mur, entre le titre et les chiffres. Coût : 3,6 ms en Très haute, 1,0 ms en Basse.


**D1248 · 26/12/2026 · Lance-missiles : les barillets** — maquette, pas dans le jeu ; remplace le mur de D1247 ; « un peu mieux » selon Preda le 26/12, tir et réserves des bords remplacés par D1249

- Autocritique de D1247 : 57 pointes identiques (« des œufs »), missiles tirés de la même couleur que le mur, aucune profondeur, bas et côtés vides,
  tourelle longtemps occupée à rouler, mécanisme caché par les onglets du jeu.
- De chaque côté du poste de tir, un barillet blindé couché garde six missiles, deux par face, vus en entier. Le volet roule vers l'arrière, une paire
  glisse droit sur la rampe double, le barillet tourne d'un cran. Le toit s'ouvre, la rampe se dresse à 28° dans la lumière du jour et éjecte les deux missiles
  au gaz froid, moteur éteint. Cycle de 28 s : barillet de gauche, puis de droite. Deux autres barillets, coupés par le cadre, tiennent les bords.
- La tourelle ne roule plus : les missiles arrivent dans l'axe de la rampe. Au fond, un puits de réserve donne la profondeur. Les faces vides se regarnissent
  sous le sol, volet fermé (choix provisoire : ce regarnissage ne se voit pas).
- Fleur de lys gris clair sur le pilier du fond, entre le titre et les chiffres. Coût : 4,2 ms en Très haute, 0,9 ms en Basse (D1247 : 3,6 et 1,0).

**D1249 · 26/12/2026 · Lance-missiles : le conduit** — maquette, pas dans le jeu ; refusé par Preda le 26/12 (rampe, bords mal gérés), remplacé par D1250

- Demandes de Preda : le missile ne démarre pas à l'écran, il part dans un conduit ou une rampe en hauteur ; aucun stockage qui ne puisse atteindre le lanceur.
- La rampe se dresse à 25°, le manchon d'un conduit blindé, tenu en hauteur par deux colonnes, vient s'y accoler, et un poussoir y envoie la paire, moteur
  éteint. On la voit monter derrière les meurtrières, suivie par des voyants verts, vers les tubes de tir hors du cadre. Le toit ne s'ouvre plus.
- Les deux barillets des bords et le puits de réserve sont retirés : il reste les deux barillets reliés à la rampe. Aux bords, la fin de la fosse et la centrale
  hydraulique ; au fond, un mur à membrures.
- Le regarnissage reste caché sous le sol, volet fermé (choix provisoire). Coût : 3,5 à 4,2 ms en Très haute, 0,8 à 0,9 ms en Basse.

**D1250 · 26/12/2026 · Lance-missiles : la file et le tube** — maquette, pas dans le jeu ; « mieux, mais pas assez épique et un peu mou » selon Preda le 26/12, tube et rythme remplacés par D1251

- Autocritique de D1249 : la rampe coupait l'image en biais et passait sur le barillet droit, les missiles sortaient du cadre au moment intéressant, les
  barillets cachaient les missiles, trop de mécanismes à la fois, la réserve se remplissait sans qu'on le voie, les bords étaient du remplissage.
- Ni rampe ni barillets. Les missiles attendent debout sur leur sabot, en file des deux côtés d'un grand tube de lancement vertical. Une poutre soulève toute
  la file, l'avance d'un pas et la repose ; le premier missile entre dans le tube, deux coques blindées tournent et se ferment, un piston le monte dans le
  conduit, moteur éteint. Cycle de 28 s : file de gauche, puis de droite.
- Les bords servent : deux casemates blindées ferment l'image, les missiles suivants en sortent. Plus de regarnissage caché.
- Fleur de lys sur le pilier à droite du tube. Coût : 3,4 à 4,0 ms en Très haute, 0,7 ms en Basse. Essai automatique des contacts entre pièces ajouté.

**D1251 · 26/12/2026 · Lance-missiles : le canon magnétique** — dans le jeu, envoyé sur le test le 26/12 avec l’accord de Preda (« ça peut aller »)

- Autocritique de D1250 : tout bougeait à la même vitesse douce, le missile montait comme dans un ascenseur, rien autour ne réagissait.
- La file de missiles debout et les casemates restent. Le tube devient un canon géant à bobines de cuivre, suspendu à deux mâts : il tombe sur le missile,
  heurte le sol (étincelles, air chassé, secousse), quatre griffes le verrouillent.
- La salle s'assombrit et se charge : des jauges bleues montent sur toute la largeur, des bords vers le canon, les bobines s'allument de plus en plus vite.
  Puis le missile est arraché vers le haut en une demi-seconde, moteur éteint, poussé par un bélier ; les jauges se vident d'un coup, un souffle balaie le sol.
- Cycle de 16 s au lieu de 28, un départ toutes les 8 s. Fleur de lys sur le mât de droite. Coût : 3,5 à 4,1 ms en Très haute, 0,7 à 0,8 ms en Basse.

**D1252 · 26/12/2026 · Excavation : la grande vis, au fond du sous-sol** — dans le jeu, envoyé sur le test le 26/12 avec l'accord de Preda (« tu peut envoyer »)

- Deux versions **refusées par Preda le 26/12** : plateforme d'acier et mur de blocs qui s'abat, mécha qui s'éveille ; puis galerie où quatre ROBX décrochent des blocs,
  mécha endormi. Repartie d'une feuille blanche. Puis retour de Preda sur la grande vis : ce doit être **les pierres de la Raffinerie**, **les ROBX doivent travailler**, la mine
  est « sympa » mais à enrichir ; repris le jour même.
- Une vis de forage de deux mètres prend son élan, tombe dans son puits et mord la roche. Elle cale sur une couche dure, la brise d'un coup (étincelles, lampes qui
  vacillent, poussière qui tombe de la voûte, pierres qui sautent), puis remonte rougie, ses filets chargés de roche.
- Un couloir d'acier arrive sur ses rails et bute dessous. La vis se dévisse par à-coups : toute la charge s'écroule, glisse et part sur le tapis vers la surface. Cycle de 15 s.
- 89 blocs, gros, moyens et petits, taillés comme ceux que broie la Raffinerie : gangue grise, éclats roses, verts et bruns. Leur chute est calculée d'avance (`outils/avalanche.mjs` : poids, chocs, frottements).
- Trois ROBX au front de taille, derrière le tapis : chacun dégage un bloc au marteau, le tire à la pince, pivote et le pose sur le tapis, en 7,5 s, décalé des deux autres.
- Grotte taillée à facettes, filons des trois minerais en vrais éclats qui sortent de la roche, déblais au pied du front de taille, traces de vieux forages dans la paroi, ancien puits vidé au premier plan ; fleur de lys ton sur ton sur le cintre entre deux ROBX. Ni câble, ni engin à l'arrêt.
- La bannière remplace la photo de l'Excavation (D1643 n'y voulait pas de visuel animé : la demande du 26/12 passe devant).
- La Raffinerie prend ses pierres dans `roche.js` : même rendu, valeur pour valeur. Deux motifs ajoutés aux matières communes, sans effet sur les autres scènes.
- Deuxième reprise (« essaye d'améliorer ») : cadrage décalé pour voir deux ROBX en entier à côté de l'encadré, lumière sur les robots, tapis prolongé.
- Coût : 4,1 ms par image en Très haute, 2,9 en Haute et 1,2 en Basse sur la RTX 2080 SUPER.

**D1253 · 26/12/2026 · Périmètre : la batterie du rempart, la nuit** — dans le jeu, envoyé sur le test le 26/12 avec l'accord de Preda (« parfait »)

- Trois canons en ligne sur le mur de la colonie, vus en biais. Un obus monte de la soute, un refouloir le pousse dans la culasse, la tourelle se pointe.
- Le projecteur fouille la plaine et trouve la horde, qui rampe puis charge. Les trois pièces tirent coup sur coup : l'éclair montre toute la plaine, la horde
  disparaît dans le feu. Les tubes rougissent, la douille brûlante redescend par le chemin de l'obus. Cycle de 18 s.
- Les bêtes sont les Grouillants du replay, allégés (`outils/grouillant.mjs`). Fleur de lys ton sur ton sur la tourelle du milieu.
- La scène montre toujours une attaque, même quand la page dit « aucune horde en vue » (PROVISOIRE : la horde se retire facilement).
- Moteur commun : matière `terre` (plaine de cendre, bords brûlés), 72 matières au lieu de 64, voile de profondeur réglable (`voile`), métal chauffé en dégradé.
  Les autres scènes gardent leurs réglages d'avant.
- La bannière remplace la photo. Coût : 2,8 ms par image en Très haute, 0,5 ms en Basse sur la RTX 2080 SUPER.

**D1254 · 26/12/2026 · Spatioport : le pont d'envol** — dans le jeu, envoyé sur le test le 26/12 avec l'accord de Preda (« parfait »)

- Le hangar est sous le pont. Les panneaux s'ouvrent, le monte-charge remonte un Chasseur ; la navette de la catapulte revient l'accrocher, le déflecteur se dresse
  derrière lui, les réacteurs montent en puissance, puis la catapulte l'arrache au pont.
- Une Canonnière rentre, se pose au même endroit et descend se ranger. Les panneaux se referment : l'échange se fait dessous. Cycle de 22 s.
- Les vaisseaux sont ceux du replay, allégés (`outils/vaisseaux.mjs`) ; deux Intercepteurs attendent sur le pont. Fleur de lys ton sur ton sur le mur pare-souffle.
- L'encadré des chiffres du Spatioport est deux fois plus large qu'ailleurs : la piste monte vers la droite pour que le décollage passe au-dessus.
- Correction du 26/12, demandée par Preda : la flamme du départ s'arrête sur le panneau et s'y étale, elle ne le traverse plus.
- La bannière remplace la photo. Coût : 2,5 ms par image en Très haute, 0,4 ms en Basse sur la RTX 2080 SUPER.

**D1255 · 26/12/2026 · Quai : le port spatial dans son enceinte ; l’ancienne scène passe à la Gare** — envoi sur le test accordé par Preda le 26/12 (« apres tu pourra envoyer »)
- Preda (26/12) : « le quai va devenir la gare » ; pour le Quai, « des plateforme de quai de differente taille disposer sur la base en exterieur », « des vaisseau qui vienne charger decharger », « rien de symetrique ». Une première version (aires à pétales, planète dans le ciel) est refusée : « je doit surtotu voir l’horizon pas les autres planetes », « y a pas de rampe pour decharger, on devrai voir les fortification aussi », « les petales autour sont inutile », « il faut une msie en scene grandiose ». Une deuxième (porteurs roulants, rempart d’un seul côté) est « une bonne mise en scene », mais « il manque juste la muraille au fond car on doit ce trouvé a l’interieur de la colonnie », pas de véhicule qui décharge « ou alors tres peut », « surtout des bras mecanique, grue », et « les tourelle de défense ne ressemble pas a ça ».
- Gare : la scène du 25/12 (le long convoi sous son portique) y est reprise telle quelle (`gare.js`, clé `ga`), avec son image fixe et sa vignette. L’image `sup_gare` reste pour la Gare des Superviseurs et la locomotive.
- Quatrième retour (26/12) : « le design du cargo n’es pas assez travailler », « la rampe devrai etre en demi tour », puis « plutot a gauche » ; « j’aime pas la façon que les contener sortent de la boite ni les planche robot » (« on dirait des jouet ») ; conteneurs trop petits à côté du bras, « de la place perdue » ; « il y a un reacteur qui a moitier dans la carcasse » ; reflets de lumière « rend mal ».
- Quai : l’esplanade est fermée par trois murs ; l’horizon, les montagnes et le soleil couchant restent visibles au-dessus. Quatre aires rondes de tailles et de hauteurs différentes, chacune à son rythme ; vue rapprochée. Le cargo est redessiné d’une feuille blanche : coque lisse, nez en biseau à cockpit panoramique, réacteurs sur mâts, quatre soufflantes qui basculent. Il se pose, sa proue s’abat ; un bras sort les conteneurs, un second en charge d’autres. Ils arrivent et partent trois par trois, sur deux ponts élévateurs au ras de l’aire, comme sur un porte-avions. Rampe d’accès en demi-tour à gauche. Plus aucun véhicule. Cycle de 36 s.
- Les tourelles sont celles du jeu, le modèle unique du replay (`tourelle.js`, écrit par `outils/vaisseaux.mjs`), espacées, tournées vers l’extérieur. Le Périmètre (D1253, validé) garde ses trois canons : à trancher avec Preda.
- Première scène en vraie perspective (option `recul` de `rendu.js` et `nuances.js`, dérogation à D1206) avec un paysage peint (`decor-quai.webp`, 64 Ko, `outils/decor.html`). Les seize autres scènes sont inchangées (comparées point par point).
- Fleur de lys ton sur ton sur le rempart. Reflets du sol étalés comme sur un sol mouillé (variante perspective seulement). La poussière de l’atterrissage est éclairée par le soleil et les jets : nappe rasante, bourrelet qui roule vers le bord, vapeur des vérins (demande de Preda). Coût : 4,5 ms par image en Très haute, 1,1 ms en Basse sur la RTX 2080 SUPER.

**D1256 · 26/12/2026 · Fleurs de lys : quatre scènes reprises** — envoi sur le test accordé par Preda le 26/12

- Retour de Preda : « un poil trop voyante sur la tourelle du périmetre », à descendre ; Excavation, « peinte sur la caisse de chargement plutot » ; Assembleuse, « un peut dans le vide » ; Fonderie, « elle deborde sur le poteaux ».
- Périmètre : peinte à plat (sans relief ni cerne), un tiers plus petite, plus basse, juste au-dessus de la barre d’onglets de la page.
- Excavation : la plaque du mur disparaît ; la fleur est peinte sur le flanc de la caisse et la suit dans ses allers-retours.
- Assembleuse et Fonderie : fleur sur une petite plaque boulonnée au mur (`plaque`, dans `embleme.js`) ; à la Fonderie, au milieu d’un panneau plein, loin des poteaux et du panneau des chiffres.

**D1257 · 27/12/2026 · Caserne : le colosse équipé devant le dortoir, scène animée** — demande de Preda ; envoi sur le test accordé le 27/12

- Demandes de Preda : « qu’une units a la fois », équipée « comme la scene de tychus starcraft 2 » ; tuyaux de plein dans le dos ; épée tronçonneuse ; « des colosses repris de justice », pantalon orange ; montage caché « dans une epaisse fumée ». Retirés à sa demande : les chaînes, le cigare, la visière qui s’ouvre.
- Fond, demande de Preda : « une salle dortoir séparée par une vitre de la salle d’équipement ». Derrière la cloison vitrée, un couloir de couchettes à trois étages file jusqu’au fond, surveillé par une caméra à œil rouge sur rail ; des armures attendent en niches de chaque côté. Remplace la nef d’usine.
- Retours de Preda, repris le 27/12 : quatre bras de plus verrouillent et soudent ; buste et épaulières s’emboîtent en deux temps ; les coudes des bras ne basculent plus et ne traversent plus le corps ; pendant le plein il arme un poing puis l’autre et les regarde ; l’épée lui est remise directement (« je n’aime pas le passage où on lui présente des armes et il hésite » : retiré) ; il descend lame tournante, dans une fumée bien plus épaisse.
- Retour de Preda du 27/12 sur les épaulières (« celle ci amène un genre de boule sur les avant bras ce n’es pas realiste ») : la boule était une plaque du bras du replay restée collée à l’épaulière, retirée ; l’épaulière, creuse, est doublée d’un rembourrage. Envoi sur le test accordé par Preda le 27/12.
- Côté droit (« mal exploité ») : un robot affûte l’épée suivante à la meule, et un élévateur range une armure d’une niche à l’autre (`armurerie.js`).
- Fichiers : `caserne.js`, `armurerie.js`, `dortoir.js` (le fond), `armure.js`, `recrue.js`. Réglage `bordDoux` des fumées, nul par défaut. Cycle de 31,45 s. Coût : 4,2 / 2,7 / 1,0 ms (Très haute, Haute, Basse) sur la RTX 2080 SUPER.

**D1258 · 27/12/2026 · Bourse : le poste du trader, scène animée** — demande de Preda ; envoi sur le test accordé le 27/12

- Preda a refusé la première version (la Comptable des Cours : « ne me convient pas du tout ») et demandé « un setup de trader », d’après une image de salle de contrôle ronde.
- Une salle ronde, un bureau en arc, un seul grand écran courbe (« je préfère que les 6 écrans soient réunis en un seul »). Il suit une valeur à la fois, bougie par bougie : diamants, or, AstroCasse, cuivre. Quand l’or s’envole, les deux ailes se resserrent ; au sommet l’ordre part et une onde verte court du poste au plafond.
- Les autres écrans suivent « les cours des matériaux et entreprises » : seize matériaux avec leurs images du jeu, huit entreprises avec le symbole et la couleur de leur enseigne (D1788), prix, sens et variation. Prix inventés pour le décor, pas ceux du serveur. Des chiffres, aucun mot.
- Retours de Preda : « des problemes d’animation » (défilement par à-coups, chiffres qui sautent, passage au grand graphique trop sec : repris, cycle porté de 24 à 32 s) ; couleur « un peu trop neuve » (le blanc devient un acier gris écaillé et rouillé, dalles encrassées, une dalle éteinte, une qui flanche, bandes de danger).
- Fichier : `bourse.js` (clé `bo`). Images des matériaux : `decor-bourse.webp`. Écrans calculés par le motif 28 de `nuances.js`, absent des autres scènes. Coût : 2,8 / 1,8 / 0,5 ms.

**D1259 · 27/12/2026 · Chantier : la muraille réparée, scène animée** — envoyée sur le site de test le 27/12 avec l’accord de Preda (« Envoie les deux »)

- Preda : « fait plutot le chantier d'abord ». Un portique géant sur chenilles arrache le pan éventré de la muraille, en pose un neuf ; deux bras et deux ROBX le soudent, puis tout avance jusqu’à la brèche suivante. Derrière : la plaine, les feux, les hérissons d’acier. À gauche, le mur déjà réparé ; à droite, ce qui reste à faire.
- Fleur de lys sur l’armoire du portique. Boucle invisible : une travée par cycle.
- Repris le 27/12 à la demande de Preda (« regarde si tu peut ameliorer le chantier ») : vraie perspective au lieu d’une vue de haut, ciel de guerre, tourelles du jeu qui tirent sur les piliers, obus au loin, bras qui découpent le pan avant l’arrachage.
- Retour de Preda : « il y a un probleme avec les robx […] il ne ce deplace pas alors que la scene oui ». Les ROBX roulent maintenant pour de vrai : chenilles animées, trajet dans leur axe, soudure en longeant le mur, puis route avec le portique jusqu’à la travée suivante.
- Retour de Preda : « une hordes titanesque au loin quand on leve la paroit […] sa legitimerai les tirs des tourelles » et « les robots non pas un comportement tres naturelle […] il faudrai voir d'autre equipe ». Derrière le mur : une marée de Grouillants fauchée par le barrage, et des Béhémoths qui dépassent la muraille ; l’un s’effondre quand la travée est ouverte (bêtes du replay, D1726).
- Trois équipes de ROBX : à la brèche, deux arrosent, reculent quand la tôle cède, meulent la rainure, reculent avant la pose, puis soudent ; à droite, deux éteignent et préparent la brèche suivante ; à gauche, un ponce le panneau posé. Un drone pose une caisse d’obus près d’une tourelle.
- Fichiers : `chantier.js` (clé `ch`), avec `tourelle.js` et `horde.js`. Cycle de 16 s. Coût en Haute : 2,6 à 3,2 ms sur la RTX 2080 SUPER.

**D1260 · 27/12/2026 · Commandement : la salle de contrôle tactique, scène animée** — demande de Preda (« une piece de commandement tactic, inspire toi de la salle de mission control de la nasa ») ; envoyée sur le site de test le 27/12 avec l’accord de Preda (« Envoie les deux »)

- Remplace la salle vitrée devant le port, écartée le même jour. Reprise d’une feuille vierge : gradins en arc, 39 pupitres à trois moniteurs, un androïde à presque chaque poste (Preda : « pas des robx mais plutot des android »), face à un mur d’écrans géants : la carte de Teide au centre, quatre caméras de la base à gauche (Quai, Gare, Spatioport, Excavation), quatre à droite (Périmètre, Fonderie, Centrale, Raffinerie ; Preda les a voulues à la place de la planète), tours de serveurs aux bouts. Œil rouge de l’aide de camp dans un pilier.
- Trois menaces entrent sur la carte : la salle passe à l’ambre, les androïdes se redressent et regardent la carte. Poste après poste, chacun donne son accord au vert ; quand toute la salle est verte, les ripostes partent, trois impacts, puis le calme revient. Aucun texte. Fleur de lys sous l’œil.
- L’androïde est un RoboCop futuriste (demande de Preda, après un essai dans l’esprit d’Optimus ; dessin original, sans insigne ni logo) : armure noire satinée à plaques biseautées, lames gris acier, rachis en chevrons, casque à facettes, visière laquée barrée d’une ligne rouge qui s’arrête après les tempes (plus loin, elle ferait des yeux derrière la tête). Le collier et le voyant du dos prennent la couleur du poste. Fauteuil à cinq branches.
- 117 moniteurs, tous différents (demande de Preda) : 18 familles d’affichage, cinq teintes, écrans partagés ; un balayage lumineux les fait vivre.
- Fichiers : `commandement.js` (clé `cm`), `androide.js` (écrit par `outils/androide.mjs`) et `decor-commandement.webp` (181 Ko, images des écrans, fabriquées par `outils/decor-commandement.html`). Cycle de 24 s. Coût en Haute : 3,2 à 4 ms de carte graphique (le Quai, au même moment : 2,2 à 2,7) ; juste sous la limite de 4 ms, le jeu passe donc parfois en Moyenne.
- Moteur commun, sans effet sur les autres scènes : motif 27 (écrans, voyants, tracés) dans `nuances.js`, réglages `sc.matieres` et `sc.dedans` (salle fermée) dans `rendu.js`.

**D1261 · 27/12/2026 · Commandement, Chantier et Quai : trois retouches** — demandes de Preda (« le robot en bas a gauche pret de l ecran doit etre supprimer », « l'essaim a ces yeux mal fait », « le quai es pas assez usée ») ; envoyées sur le site de test le 27/12 avec l’accord de Preda (« Envoie les trois »)
- Commandement : l’androïde du fond, collé au bord des écrans de gauche, est retiré avec son poste (Preda l’a entouré sur une capture).
- Chantier : les yeux de l’Essaim ne passent plus par l’allègement des modèles (il en faisait de grands triangles orange) ; `outils/horde.mjs` pose un petit œil par côté, orbite sombre et braise au milieu, qui suit la tête.
- Quai : une usure à part (motif 29 de `nuances.js`, employé par cette scène seule) : peinture qui part par plaques, rouille, crasse, coulures, sur les murs, cargos, bras et conteneurs ; au sol, traces de pneus, huile, suie, dalles fendues.
- Coût inchangé (Quai 2,0 ms, Chantier 2,8 ms en Haute).
- Caserne : les épaulières (« un genre de boule sur les avant bras ») sont corrigées à part (`9314ef69`).
