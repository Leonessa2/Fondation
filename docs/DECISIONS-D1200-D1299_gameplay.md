# Décisions D1200 à D1299 — Gameplay

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier. Plage donnée par Jonathan le 16/12/2026, après D300–D399 (pleine à D399).

**D1200 · 16/12/2026 · La Fonderie dans la maquette ; l'Assembleuse en vue à 35°** (Jonathan : « travaille sur la fonderie et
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

**D1201 · 16/12/2026 · La Fonderie reste une page de réglage ; sa scène est refaite** (Jonathan : « la page réglage suffit pour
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

**D1202 · 16/12/2026 · « Déchets miniers », jamais « scories » ; le poste de coulée passe en vrai 3D** (Jonathan : « on a dit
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

**D1203 · 16/12/2026 · Le poste de coulée ne montre que des tapis qui entrent et qui sortent** (Jonathan : « il ne faut pas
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

**D1204 · 16/12/2026 · Autocritique du poste de coulée et corrections** (Jonathan : « fais une autocritique de tes graphismes et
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
(Jonathan : « cette animation plutôt sur la page Fonctionnement que dans Poste 1 ; pas besoin d'indiquer le minerai, les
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

**D1206 · 16/12/2026 · Les trois scènes de Fonctionnement partagent l'angle et le décor de la Fonderie** (Jonathan : « fais une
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
(Jonathan : « les bras sont sur le tapis, des éléments pris par les bras disparaissent, optimise le chargement aussi ») —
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

**D1208 · 16/12/2026 · L'Assembleuse est réapprovisionnée en continu** (Jonathan : « il faudrait que quelque chose recharge
la table de l'Assembleuse pour qu'on ne se rende pas compte que c'est une boucle ») — maquette v37, version 1797433908-37ad :
- Deux convoyeurs à rouleaux arrivent de la gauche du cadre jusqu'aux postes d'alimentation : une file de corps et une file
  de couvercles.
- Après chaque prise de la pince, la file concernée avance d'un cran. La pièce suivante vient se placer au poste de prise.
- La fin du cycle est identique à son début : l'animation se raccorde sans saut.
- Les deux pièces fixes, qui ne bougeaient jamais, sont retirées.

**D1209 · 16/12/2026 · Mécanique crédible dans les scènes de Fonctionnement** (Jonathan : « la bascule du seau n'est pas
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

**D1210 · 16/12/2026 · Finitions des scènes de Fonctionnement et boucle sans raccord** (Jonathan : « fais les améliorations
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

**D1211 · 16/12/2026 · Page du Constructeur et sa scène ; tapis de la Fonderie plus rapides** (Jonathan : « les déchets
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

**D1212 · 16/12/2026 · Le Constructeur monte une tourelle de combat** (Jonathan : « fais une autocritique de la scène du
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
brief des animations des bâtiments** (Jonathan : « les déchets sortent magiquement d'un mur, il faut une fente, réaliste,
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
  colonie (règles de Jonathan, moteur à réutiliser, méthode, texte d'ouverture).
