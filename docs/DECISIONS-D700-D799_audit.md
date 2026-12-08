# Décisions D700 à D799 — Audit graphique et UX

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.

**D700 · 06/12/2026 · Carte Planète : les bases des autres colons, la ligue seulement pour la tienne** (demande de Jonathan :
« prendre en compte les bases des autres joueurs et un filtre pour indiquer leur ligue ; pas d'illustration pour les bases des autres
joueurs ; on ne doit pas connaître les ligues des bases ennemies » ; maquette v4 PC) :
- Une base de colon = le rond du jeu (cœur sombre, petite maison claire, lib/Repere.svelte), jamais une image ; pas de nom sur la carte
  (il vient au survol) ; choisie : liseré et halo cyan (D595), fiche dans le visiophone (« La base d'un autre colon de Teide. »).
- L'anneau prend la couleur de la ligue (couleurs du jeu : Raider #e5484d, Trader #3d8bff, Worker #f0b429, Support #3fbf6f)
  **seulement pour les bases de ta ligue**. Toutes les autres sont grises : leur fiche dit « Ligue : inconnue ». Précise D118 (« anneau à
  la couleur de sa ligue ») : la couleur ne se voit que pour ta ligue.
- Filtres (la légende) : « Ta ligue · <nom> » et « Autres colons · ligue inconnue » remplacent « Autres colons ».
- Retouches du même jour (avis de Jonathan sur D596) : horde moins grosse ; tempête et cyclone en bras de nuages enroulés avec ombre ;
  incendie en front de feu déchiqueté, sol brûlé et panache de fumée.
- PROVISOIRE : un joueur sans ligue voit toutes les bases en gris. Rien n'est encore codé. Planche « Bases des autres colons ».

**D701 · 06/12/2026 · Carte Planète : une couleur, un rôle ; un seul rouge pour les dangers** (Jonathan : « il faut aussi une cohérence de
couleur sur les dangers, sur la propriété » ; maquette v4 PC) :
- Cyan = toi (ta base, tes flottes, leur route) et ce que tu choisis ; couleur de ta ligue = les bases de ta ligue, en anneau (D700) ; gris =
  les autres colons ; blanc, or, noir = les lieux du monde (Métropole, Capitale, Superviseur) ; orange = ce qui se ramasse (gisements,
  caisses, épaves) ; vert = les missions ; rose = l'Essaim (nids, ruches) ; rouge = le danger.
- **Tous les dangers ont le même liseré rouge**, celui de la horde (#ff4d5e) : la couleur par famille de D596 est abandonnée ; la famille
  se lit dans le pictogramme et la fiche ; les zones gardent leurs couleurs naturelles.
- Le rouge des colons Raider n'apparaît qu'en anneau, et seulement si c'est ta ligue : un rond n'est jamais un danger.
- À revoir en codant : le jeu dessine la mission en triangle orangé (lib/Repere.svelte), alors que le triangle est réservé au danger.

**D702 · 06/12/2026 · Carte Planète : la taille des repères suit le zoom, et aucun n'en cache un autre** (Jonathan : « quand on change de
niveau de zoom il faut que la taille des icônes s'adapte aussi pour qu'on ne masque pas une icône trésor avec une flotte » ; maquette v4 PC) :
- Une taille par zoom (K, K4, K42) pour chaque repère : en K tout est plus petit (gisement et colon = un point de 12 px), les caisses
  sont cachées en K, les ruches n'apparaissent qu'en K42 (D569). Le jeu garde aujourd'hui une seule taille par repère (lib/Repere.svelte).
- Quand deux repères se touchent, le plus important reste à sa place ; l'autre glisse de côté, relié à sa vraie place par un fil et un
  point. Ordre : ce que tu as choisi, tes flottes, la horde puis les dangers, ta base, Capitale et Métropoles, caisses et missions,
  Superviseurs, gisements et ruches, colons. Trois repères ou plus au même point = une pile avec le nombre ; un clic ouvre la liste.
- Les zones de danger passent toujours sous les repères ; un nom qui en couvre un autre attend le zoom suivant.
- PROVISOIRE : les tailles en px (planche « Couleurs et tailles des repères »). Rien n'est encore codé.

**D703 · 06/12/2026 · Carte Planète : une horde qui fait peur, et l'aurore boréale** (Jonathan : « l'icône choisie pour la horde
sauvage ne fait pas assez peur » ; « il manque l'aurore boréale » ; maquette v4 PC) :
- Horde : tête de bête de face (cornes, yeux jaunes en biais, gueule à crocs, mandibules) dans un anneau rouge hérissé ; la tête reste
  toujours droite, une pointe sur l'anneau donne le sens de marche (au lieu de tourner l'icône, D596). Écart à l'icône du jeu (D548).
- Aurore boréale : nouveau danger de la famille Ciel (rideaux verts à franges violettes qui ondulent) ; effet à décider (Q-K40).
- PROVISOIRE : à valider sur la maquette. Les zones jugées pas au niveau (incendie, coulée, vers, cyclone, tempête, nuage magnétique)
  attendent l'accord de Jonathan pour des photos libres NASA/USGS. Rien n'est encore codé.

**D704 · 06/12/2026 · Carte Planète : les zones de danger sont des animations, jamais des photos** (Jonathan : « non je ne veux pas
d'image réelle pour ces marqueurs de carte, je veux une animation travaillée » ; maquette v4 PC) :
- Dessin et mouvement en SVG/CSS, sous le triangle rouge : tempête et cyclone = nuages enroulés qui tournent (le cœur plus vite que les
  bras), éclairs dans la tempête, œil qui pulse dans le cyclone ; incendie = front déchiqueté qui rampe, flammes qui dansent et penchent
  avec le vent, braises et panache ; coulée = langue de lave qui s'élargit, plaques de croûte qui glissent, fentes qui brillent, front qui
  fume ; vers = voile rouge (D167), une bosse court sous le sol avec son sillage, le sol se soulève sur son passage ; nuage magnétique =
  masse violette et turquoise qui dérive, lignes de champ qui courent, arcs qui claquent ; aurore boréale = rideaux qui ondulent et scintillent.
- Tout s'arrête si le système demande moins de mouvement. Remplace les photos NASA/USGS proposées (refusées).
- PROVISOIRE : à valider ; les autres zones (brouillard, fumées, explosion, inondation, éboulement, séisme) restent fixes. Rien n'est encore codé.

**D705 · 06/12/2026 · Carte Planète : toutes les zones de danger sont animées** (Jonathan : « oui anime tout et améliore la qualité » ;
maquette v4 PC ; complète D704) :
- Brouillard de guerre : deux nappes de brume qui glissent l'une sur l'autre, bords effilochés ; il cache toujours ce qu'il couvre.
- Fumées de pollution : un cœur brun-noir opaque, une texture qui roule, des volutes qui partent avec le vent.
- Explosion (en boucle) : éclair blanc, onde de choc, boule de feu qui gonfle puis noircit en fumée, débris projetés, cratère qui rougeoie.
- Inondation : l'eau monte puis se retire, reflets qui coulent, frange d'écume, ronds dans l'eau.
- Éboulement : cône d'éboulis en deux tons, blocs qui roulent vers le bas de la pente avec leur ombre, poussière qui monte.
- Séisme : le sol tremble par secousses, des failles s'ouvrent depuis l'épicentre en rougeoyant, ondes en anneaux, poussière.
- Qualité : nuage magnétique enrichi (texture qui roule, lignes de champ qui luisent) ; lave en croûte noire et fentes incandescentes.
- PROVISOIRE : à valider. Rien n'est encore codé.

**D706 · 06/12/2026 · Carte Planète : retouches des zones animées et horde qui respire** (avis de Jonathan sur D705, maquette v4 PC) :
- Nuage magnétique refait : nuage ionisé violet et turquoise, deux pôles qui brillent, boucles d'un champ magnétique où courent des
  particules, éclairs ramifiés qui illuminent le nuage.
- Séisme : de vraies fissures (fentes sombres plus larges vers l'épicentre, lèvres claires, ramifications) qui s'ouvrent depuis l'épicentre.
- Éboulement : rochers taillés et ombrés qui dévalent en rebondissant, tas de blocs au pied.
- Incendie plus petit (0,72) et plein : le foyer brûle partout, plus de centre vide.
- Vers : on ne voit plus le ver, seulement son tracé qui avance, et le sol qui se soulève sur son passage.
- Inondation : l'eau monte et se retire sur place ; plus rien ne glisse de gauche à droite (les reflets miroitent).
- Horde sauvage : un léger zoom-dézoom en continu (elle « respire »), arrêté si le système demande moins de mouvement.
- PROVISOIRE : à valider. Rien n'est encore codé.

**D707 · 06/12/2026 · Carte Planète : liseré toujours rouge, zones resserrées, point d'impact** (2e avis de Jonathan sur D706,
maquette v4 PC) :
- Le liseré d'un danger reste rouge même quand il est choisi : l'anneau de la horde et le contour des triangles ne passent plus au cyan ;
  le choix se voit à un halo cyan autour du liseré. Remplace « Choisi : liseré cyan ».
- Incendie : la zone ne dépasse que légèrement de son triangle.
- Inondation : elle s'étend moins (zone plus petite, montée plus faible).
- Séisme : les fissures s'ouvrent très lentement (16 s), à part des secousses.
- Éboulement : fondu dans la carte (éboulis aux bords flous qui teintent le sol, roches aux couleurs du terrain, contours et ombres adoucis).
- Tempête : de vrais éclairs ramifiés (tracé déchiqueté, branches, halo bleuté, double éclat) qui illuminent la cellule.
- Nuage magnétique refait en entier : un nuage de brouillage. Voile violet aux bords effilochés, neige d'écran qui grésille, bandes de
  parasites qui défilent, ondes dédoublées cyan et magenta, petits arcs sur le bord, clignotements.
- Nouveau danger proposé, « Point d'impact » (famille Ciel) : une mire marque l'endroit exact, un cercle se resserre dessus, un bolide
  arrive sur sa trajectoire en pointillés, puis éclair, onde de choc, éclats et cratère qui rougeoie ; la mire reste. Effet à décider.
- PROVISOIRE : à valider. Rien n'est encore codé. Le point d'impact est une lecture de « il faut un point d'impact qui soit juste ».

**D708 · 06/12/2026 · Carte Planète : radiation, pluie, neige, vent fort, balise de détresse ; fissures qui tremblent ; essai du mucus
animé** (demandes de Jonathan, maquette v4 PC, nouvelle planche « Dangers de la carte · suite ») :
- Séisme : les fissures tremblent elles-mêmes (vibration continue, bords qui frémissent) ; secousses du sol plus fortes. Elles s'ouvrent
  toujours lentement (D707).
- Nouveaux dangers proposés, même grammaire (triangle au liseré rouge, la zone garde ses couleurs) :
  - Radiation (famille Sol) : sol empoisonné vert-jaune, lueur qui crépite comme un compteur, périmètre en tirets qui tourne, particules.
  - Pluie (Ciel) : ombre du nuage, rideaux de pluie à deux vitesses, ronds qui éclatent au sol, sol mouillé qui luit.
  - Neige (Ciel) : flocons qui tombent en se balançant, le sol qui blanchit.
  - Vent fort (Ciel) : filets d'air qui filent dans un sens, poussière emportée, voile de sable ; le cap est affiché.
- Balise de détresse : un signal, pas un danger. Une gélule (forme qu'aucun autre repère n'a), à la couleur de qui appelle (cyan pour
  ta flotte, gris pour un autre colon, D701), un feu qui clignote et des ondes.
- Essai : animer le mucus déjà dessiné sur la tuile du jeu, sans nouvelle image. Il est repéré à sa couleur (beaucoup de rouge et de bleu,
  peu de vert) et seul lui est animé. Quatre variantes : il ondule, il luit (respire, reflet humide, points brillants), il bulle, tout ensemble.
- PROVISOIRE : à valider, effets à décider. Rien n'est encore codé. Le choix de la variante du mucus revient à Jonathan.

**D709 · 06/12/2026 · Carte Planète : mucus qui grouille, radiation sans bord, pluie, neige et vent vastes** (avis de Jonathan sur
D708, maquette v4 PC) :
- Mucus : l'ondulation est retenue comme base (« le meilleur choix ») ; proposé : il grouille. Deux mouvements l'un sur l'autre, une
  ondulation lente qui a des spasmes brusques et un fourmillement fin et rapide ; le bord du mucus bouge avec ; il s'éclaire à chaque
  spasme. Montré à côté de l'ancienne ondulation et au zoom suivant. Les variantes « il luit » et « il bulle » sont retirées.
  Revu le même jour (Jonathan : « bcp trop intense et rapide », « ondulation doit être un peu plus lente ») : ondulation ralentie
  (cycle de 7,5 s) ; « il grouille » calmé (deux légers spasmes toutes les 9 s, frémissement fin et lent, éclat à peine visible).
- Radiation refaite : plus de bulles ni de zone délimitée. Un sol empoisonné en taches, une lueur vert-jaune en nappes qui dérivent et
  crépitent, qui s'estompe vers l'extérieur ; de brèves étincelles en croix.
- Pluie et neige : vastes, elles s'estompent sur les bords.
- Vent fort : vaste et estompé de même ; des filets d'air fins (plus de traits grossiers), du sable fin.
- PROVISOIRE : à valider. Rien n'est encore codé.

**D710 · 06/12/2026 · Vue Galaxie : plan cinématique en perspective (VALIDÉ par Jonathan le 06/12 : « c'est bon on reste sur ça »)** (demande de Jonathan : « retravaille la vue
intergalactique […] une vue cinématique, triple A », deux images d'inspiration : disque incliné en grille, territoires lumineux) :
- **Même carte** que D114, D115, D401, D404, D405 (même graine, mêmes noms, mêmes territoires, Hélia au carrefour, brume, textures des factions,
  secteurs perdus, Essaim probable) ; seule la façon de la montrer change.
- **Caméra en perspective** au-dessus du disque incliné (environ 30°), Hélia au premier plan à droite, noyau et Essaim derrière ; dérive lente
  façon plan-séquence. Glisser = tourner autour ; molette = zoom, molette avant au plus près = retour au système (comme D114).
- **Arrivée** : la caméra recule depuis Hélia jusqu'à la galaxie entière, la carte s'allume depuis Hélia ; **retour** (clic sur Hélia,
  ↩ HÉLIA, Échap) : on replonge dans Hélia.
- Rendu WebGL2 : nébuleuses de fond, bras spiraux, 50 000 étoiles en relief, carte holographique tracée au calcul (nette à tout zoom), noms des
  territoires posés sur le disque, brume animée en trois couches, faisceau de repère et échos sur Hélia. « Moins de mouvement » coupe dérive
  et travelling.
- Cadre du jeu inchangé (en-tête, colonne de gauche, vue Espace active) ; pas de légende ni de texte ajouté (D115) ; survol = nom + territoire.
- Retouches du même jour (demande de Jonathan) : vrai éclat lumineux sur tout ce qui brille (halo diffusé en six niveaux, courbe douce qui garde
  les couleurs) ; bras de la galaxie plus présents, remplissage des secteurs plus discret ; le noyau se fond dans le premier anneau ;
  **frontières lumineuses** là où l'Essaim, les Purificateurs et l'Empire se touchent (Hélia est à leur point de rencontre).
- 2e série (Jonathan : « le centre est un peu trop lumineux », « poursuis tous tes points ») : centre adouci ; brume en quatre couches à des
  hauteurs différentes ; noms des territoires nets (texture fine) avec une ombre sombre qui les détache des traits ; secteurs perdus plus
  discrets ; l'arrivée part des **trois systèmes du secteur** (Orvande, Hélia, Kessir, D145, D401), nommés, avant de reculer ; planche
  **mobile** (390 × 844, carte plein écran avec GALAXIE et ↩ HÉLIA comme l'ancienne vue mobile ; toucher = nom du secteur).
- Couleurs des étoiles : Hélia jaune, Orvande rouge, Kessir bleue (D145 ; d’abord notées provisoires, voir D717).
- Chargement (Jonathan : « regarde si tu peux améliorer les performances de chargement ») : les shaders se compilent pendant que
  les étoiles et la brume se fabriquent, les noms des territoires sont dessinés une seule fois (après le chargement des polices) et
  hors du démarrage, tampons d’étoiles et masque de brume allégés. Première image vers 170 à 200 ms au lieu de 260 à 330 ms, noms vers
  250 à 320 ms au lieu de 340 à 500 ms (mesures navigateur, cache chaud). Le moteur garde ses repères de temps dans window.__gxPerf.
- Maquette v4, planches « Galaxie.dc.html » et « GalaxieMobile.dc.html » (sources : maquettes/audit-ui/v4/sources/galaxie_moteur.js et gen_galaxie.js).

**D711 · 06/12/2026 · Carte Planète : le mucus ondule seulement dans ses boyaux ; radiation, pluie, neige et vent retravaillés** (avis de
Jonathan sur D709 : « grouille tu peux retirer c'est nul », « les ondulations doivent être plus concentrées et ciblées, les boyaux sont fins »,
« améliore radiation, pluie, neige et vent » ; maquette v4 PC, planche « Dangers de la carte · suite ») :
- Mucus : « il grouille » est retiré. Une ondulation fine et lente (8 s), à l'échelle des boyaux, remplace tout l'intérieur du mucus :
  le fond sombre, uni, ne se voit pas bouger, seuls les boyaux se tordent ; le bord du mucus, le sable et la mer restent fixes. Montré à
  l'échelle exacte du jeu : en K42 (2,6 px par unité) et au zoom le plus fort (z 8, 3,2 px par unité) ; K42 est le dernier niveau et sa
  tuile la plus fine du jeu. Corrigé le même jour (Jonathan : « la qualité du mucus est étrange ») : un premier essai agrandissait la tuile
  2× avec renforcement des contours (halos) et posait une copie déformée sur l'image fixe (boyaux en double).
- Radiation : un cœur qui luit et crépite, des émissions douces qui s'en échappent (sans trait de bord), une brume verte qui monte, un sol
  assombri qui s'estompe, de brèves étincelles.
- Pluie, neige, vent : ils passent par rafales (densité qui varie et se déplace). Pluie en traits fins à traîne sur trois plans, gouttes
  qui éclatent au sol ; neige en flocons doux sur trois plans (les proches plus gros et plus rapides), sol qui blanchit par plaques ; vent en
  fines lignes de vitesse à traîne, quelques longs filets d'air, sable fin.
- PROVISOIRE : à valider. Rien n'est encore codé.

**D712 · 06/12/2026 · Carte Planète : mucus qui ondule nettement, radiation en zone verte qui ondule, pluie irrégulière** (avis de Jonathan
sur D711 : « les ondulations sont tellement fines et lentes que je ne les remarque pas », « radiation : il faut que ce soit une zone verte
avec ondulation, pas un nuage avec des étoiles », « pluie est trop régulière » ; maquette v4 PC, planche « Dangers de la carte · suite ») :
- Mucus : l'ondulation est plus ample (déformation 3 à 10 fois plus forte qu'en D711) et plus rapide (cycle de 4,5 s au lieu de 8 s) ;
  les boyaux se tordent nettement. Le reste de D711 tient : tout l'intérieur ondule, seuls les boyaux se voient bouger ; bord, sable et mer fixes.
- Radiation : une nappe verte au bord net mais irrégulier, dont la surface ondule lentement ; des ondes claires partent du centre et
  s'élargissent jusqu'au bord ; un cœur un peu plus clair qui pulse. Plus de brume, d'émissions ni d'étincelles (remplace la radiation de D711).
- Pluie : chaque goutte a sa place, sa longueur, sa vitesse et son moment (plus de motif qui se répète) ; plus dense, sol moins assombri.
- Même jour, après le relevé de défauts de la planche (DEFAUTS-PlaneteDangers2.md) : le badge « Proposition » passe de 10 à 11 px sur toutes
  les planches qui l'utilisent (Dangers, Dangers · suite, Épave). Restent tels quels, car copiés du jeu (Rail.svelte) : les étiquettes de la
  colonne de gauche en 9 px, le halo cyan de la case ouverte, la colonne sans marge sur les côtés. Le point lumineux de la balise de détresse
  garde son halo : c'est le signal.
- PROVISOIRE : à valider. Rien n'est encore codé.

**D713 · 06/12/2026 · Carte Planète : on n'anime pas le mucus ; radiation plus transparente et plus lente** (avis de Jonathan sur
D712 : « je ne valide pas l'ondulation, laissons tomber, ça rend mal », « radiation doit être un peu plus transparente et animée plus
lentement » ; maquette v4 PC, planche « Dangers de la carte · suite ») :
- Mucus : l'essai d'ondulation (D708, D709, D711, D712) est abandonné et retiré de la planche. Le mucus reste l'image fixe de la carte.
- Radiation : la nappe verte laisse voir le terrain (opacité baissée d'environ un tiers) ; tout est plus lent : les ondes partent du
  centre toutes les 2,3 s et mettent 7 s à atteindre le bord (au lieu de 4,2 s), la surface ondule sur 16 s (au lieu de 9 s), le cœur
  pulse sur 3 s.
- Même jour, audit autocritique des animations (docs/AUDIT-ANIMATIONS-CARTE.md) : quand le système demande moins de mouvement,
  les animations SVG (radiation, nuage magnétique) s'arrêtent aussi, plus seulement les animations CSS. Les autres points de l'audit
  attendent l'avis de Jonathan.
- PROVISOIRE : à valider. Rien n'est encore codé.

**D714 · 06/12/2026 · Carte Planète : corrections issues de l'audit des animations** (Jonathan : « oui, corrige », sur les points 1 à 5
de docs/AUDIT-ANIMATIONS-CARTE.md ; maquette v4 PC, planches « Dangers de la carte » et « suite ») :
- Cyclone : un grand œil vide, où l'on voit la mer sous un voile, entouré d'un mur blanc ; des bandes plus fines et plus serrées. Il ne
  ressemble plus à la tempête.
- Moins de cercles : plus d'ellipses en pointillés au nuage magnétique ni au séisme, plus d'anneau de choc à l'explosion. Le cercle reste
  au choix (halo) et à la mire du point d'impact.
- Explosion, point d'impact, séisme : joués une seule fois, puis la trace reste calme (brûlure ou cratère qui rougeoit lentement, fumée qui
  monte, fissures ouvertes). Sur la planche, survoler la carte rejoue l'événement.
- L'incendie et la tête de la coulée sont plus grands que le repère, qui ne les cache plus.
- Fumées de pollution grises (et non plus brunes sur une terre brune), plus opaques ; neige en flocons plus gros, avec moins de plaques
  blanches ; vent sans les bandes de sable marron.
- PROVISOIRE : à valider. Rien n'est encore codé. Points 6 de l'audit (coût et échelle de durées) : pour le code, pas encore décidés.

**D715 · 06/12/2026 · Carte Planète : retour du cyclone d'avant, séisme qui secoue en continu, neige refaite** (avis de Jonathan
sur D714 : « je préférais le cyclone d'avant », « le séisme, tu peux laisser la fissure fixe une fois qu'elle a terminé, mais je veux
l'animation en continu pour le reste », « la neige a un problème d'animation » ; maquette v4 PC) :
- Cyclone : retour à la version d'avant D714 (bandes et petit œil blanc). Il ressemble de nouveau à la tempête.
- Séisme : le sol secoue et la poussière monte en continu ; les fissures s'ouvrent une fois puis restent, fixes. Survoler la carte de la
  planche rejoue leur ouverture. Il n'est plus « joué une fois » comme l'explosion et le point d'impact.
- Neige : le défaut venait d'un motif répété, avec les flocons rangés en lignes régulières qui tombaient tous d'un bloc. Elle est refaite
  flocon par flocon, comme la pluie (D712) : 280 flocons sur trois plans, chacun avec sa place, sa taille, sa vitesse, sa petite dérive et
  son moment.
- PROVISOIRE : à valider. Rien n'est encore codé.

**D717 · 06/12/2026 · Vue Galaxie : brume aux couleurs des races, l’Empire s’appelle « Prédaciens », systèmes avec planètes (planètes VALIDÉES par Jonathan le 06/12 : « Oui, valide »)**
(demande de Jonathan, sur D710) :
- La brume prend la **couleur de la race** du territoire qu’elle couvre (dorée chez les Purificateurs, bleue chez les Prédaciens, violette
  sur l’Essaim) ; un secteur hors des cartes prend la couleur de la faction qu’il cache. Les secteurs sans maître et les limites inconnues
  gardent la brume neutre.
- Le nom du territoire **EMPIRE** devient **PRÉDACIENS** sur la carte ; la fiche au survol dit « PRÉDACIENS · EMPIRE DE L’IMPÉRATRICE PREDA »
  (D404, D414).
- Validé après une planche de test (retirée) : à l’arrivée, les trois systèmes montrent leurs planètes sur leurs orbites,
  éclairées par leur étoile, de la plus chaude à la plus froide (D400). Hélia, étoile jaune : Aliare (orange), Teide, Celean (glace),
  ceinture d’astéroïdes. Orvande, naine rouge : orbites serrées, disque de poussière rouge, Veyra (sel face à l’étoile, glace de nuit),
  Jademe (jungle), Ossane (géante violette à tempête rouge). Kessir, géante bleue : orbites larges, Méride (soufre), Naesepe (océan),
  Thalys (cristaux irisés) (D145). La caméra part plus près (31 au lieu de 44 sur PC ; 56 sur mobile pour que les trois systèmes tiennent dans l’écran étroit). Pas de nom de planète
  affiché.
- Les couleurs des étoiles ne sont plus provisoires : D145 les donne (Hélia jaune, Orvande rouge, Kessir bleue).
- Sources : maquettes/audit-ui/v4/sources/galaxie_moteur.js (planètes si data-planetes="1", mis sur les planches PC et mobile) et gen_galaxie.js.

**D718 · 06/12/2026 · Carte Planète : le séisme refait autour d'une faille ; le cyclone de D714 revient** (Jonathan : « tu peux
mettre la nouvelle version du cyclone finalement », « tout est presque parfait sauf le séisme, repense-le complètement » ; maquette v4 PC,
planche « Dangers de la carte ») :
- Cyclone : retour à la version de D714 (grand œil vide où l'on voit la mer, mur blanc, bandes fines et serrées). Remplace le retour en
  arrière de D715. (Numérotée D718 : D716 et D717 ont été prises en même temps par la conversation « Vue Galaxie ».)
- Séisme : il n'y a plus d'étoile de fissures autour du repère. Le dessin est refait autour d'une faille.
  - Une longue faille traverse la zone en passant par l'épicentre, avec une lèvre éclairée, une lèvre dans l'ombre et quelques fissures
    secondaires. Elle s'ouvre une fois depuis le centre, puis reste.
  - Puis des répliques en continu, toutes les 3,6 s :
    - le sol secoue ;
    - une onde de soulèvement douce part de l'épicentre (une bande de relief floue, pas un cercle en pointillés) ;
    - de la poussière claire jaillit le long de la faille ;
    - des cailloux sautent ;
    - les lèvres de la faille frottent.
  - Survoler la carte de la planche rejoue l'ouverture de la faille.
- PROVISOIRE : à valider. Rien n'est encore codé.

**D719 · 06/12/2026 · Vue Galaxie : caméra fixe, pas de dézoom au-delà de la vue d’ensemble, quatre secteurs de plus aux Prédaciens**
(demande de Jonathan, sur D710 et D717) :
- Le joueur ne change plus l’angle de la caméra (plus de glisser pour tourner, plus de léger décalage qui suit la souris) ; seule la lente
  dérive automatique reste (sauf « moins de mouvement »).
- La molette ne recule plus au-delà de la vue d’ensemble ; elle sert seulement à s’approcher (et, tout près, à revenir à Hélia comme avant).
- L’Empire prédacien gagne **quatre secteurs côté Purificateurs**, au niveau de son nom (BRAOS-33, OROS-92, BRAOS-62, CALUNE-77, qui
  étaient sous la brume) : 25 secteurs prédaciens au lieu de 21 (corrige le compte de D404 sur cette vue). Le nom PRÉDACIENS garde sa place.

**D720 · 06/12/2026 · Carte Planète : la horde prend une tête de bête de profil ; la faille du séisme s'ouvre lentement, une seule fois**
(Jonathan, image à l'appui : « pour l'icône de hordes sauvages je veux quelque chose comme ça » ; « pour le séisme déploie lentement la
fissure, puis ne la rejoue pas et laisse une fumée légère et des tremblements autour se répéter, mais la fissure ne doit pas bouger ni
trembler » ; maquette v4 PC) :
- Horde : le pictogramme de tête vue de face est remplacé par la tête de bête de profil que Jonathan a fournie (image détourée,
  `v4/sources/horde_tete.png`). Le disque à pointes, le liseré rouge et la pointe qui donne le sens de marche restent.
  - La tête reste droite et regarde vers où va la horde (retournée quand la horde part vers la droite).
  - Le fond du disque passe de rouge sombre à presque noir et la tête est un peu éclaircie, sinon la tête rouge se perd dans le disque.
- Séisme (précise D718) :
  - La faille s'ouvre lentement (6 s) depuis l'épicentre, une seule fois. Elle n'est jamais rejouée, même au survol de la planche.
  - Elle ne bouge plus et ne tremble plus : seul ce qui l'entoure secoue.
  - Autour, en continu : une fumée légère monte le long de la faille, décalée bouffée par bouffée ; toutes les 3,6 s une réplique fait
    secouer le sol, sauter les cailloux et jaillir un peu de poussière, avec une onde douce plus discrète qu'avant.
  - Les lèvres qui frottaient sont retirées.
- PROVISOIRE : à valider. Rien n'est encore codé. (Numérotée D720 : D719 a été prise par la conversation « Vue Galaxie ».)

**D721 · 06/12/2026 · Carte Planète : animations des dangers VALIDÉES, sauf le séisme, refait en ondes qui se répandent** (Jonathan :
« tu peux valider toutes les animations sauf séisme, je ne veux pas que ça sursaute, fais plutôt des ondes qui se répandent » ; maquette
v4 PC) :
- VALIDÉ : les animations des zones de danger telles que publiées en D703 à D720, sur les planches « Dangers de la carte », « Dangers de la
  carte · suite », « Dangers en K4 » et « Couleurs et tailles des repères ».
  - Elles portent sur : horde (tête de bête de profil, D720), tempête, cyclone, nuage magnétique, brouillard de guerre, fumées de
    pollution, incendie, explosion, coulée, inondation, éboulement, vers, aurore boréale, point d'impact, radiation, pluie, neige, vent
    fort, balise de détresse.
  - L'explosion et le point d'impact sont joués une fois, puis la trace reste (D714).
  - Seul le dessin est validé. Les effets en jeu marqués « Effet à décider » sur les planches restent à décider. Le coût dans le jeu et
    l'échelle de durées commune (point 6 de l'audit, docs/AUDIT-ANIMATIONS-CARTE.md) aussi.
- Séisme (remplace les répliques de D718 et D720) : plus rien ne sursaute. Le sol ne secoue plus et les cailloux ne sautent plus ; la
  poussière par à-coups est retirée.
  - La faille s'ouvre lentement une fois (6 s), puis reste immobile. Elle n'est jamais rejouée.
  - Ensuite, en continu : des ondes douces se répandent depuis l'épicentre, quatre à la fois, décalées de 1,3 s.
  - Chaque onde est une bande claire suivie d'une bande sombre, floue ; elle grandit et s'efface en allant vers le bord de la zone.
  - La fumée légère le long de la faille reste.
  - PROVISOIRE : à valider. Rien n'est encore codé.

**D722 · 06/12/2026 · Carte Planète : toutes les animations VALIDÉES, séisme compris ; essai d'un nid qui s'éveille** (Jonathan :
« je valide toutes les animations », puis la demande d'un essai : un nid qui se réveille, représenté par une multitude de petits yeux qui
s'éveillent sur la zone du nid ; maquette v4 PC, planche « Dangers de la carte · suite ») :
- VALIDÉ : le séisme en ondes de D721. Toutes les animations des zones de danger publiées en D703 à D721 sont donc validées.
  - Seul le dessin est validé. Les effets en jeu (« Effet à décider »), le coût dans le jeu et l'échelle de durées commune restent à
    décider.
- ESSAI (sous les cartes de la planche) : un nid de l'Essaim qui s'éveille, sur la biomasse rose de K42 (la tuile du jeu). Il est montré
  deux fois : à l'échelle du jeu, et agrandi 2,5 fois.
  - Au centre, le repère rose de l'Essaim en losange (D569), et non un triangle de danger.
  - Autour, environ 85 petits yeux, groupés par bêtes de un à trois yeux. Ils sont fermés au départ : on ne voit qu'une fente sombre.
  - Ils s'ouvrent de 1 à 6 s environ, d'abord près du nid puis vers le bord de la biomasse. L'œil s'ouvre d'un coup, se plisse, puis se
    rouvre, et une lueur ambrée s'allume autour.
  - L'iris est jaune-orangé, avec une pupille fendue.
  - Ensuite, en continu, chaque bête cligne à son rythme, et un peu moins de la moitié regardent à gauche et à droite.
  - Une lueur douce monte sous le nid pendant l'éveil.
  - L'éveil est joué une fois, puis le nid reste éveillé. Survoler la carte le rejoue.
  - PROPOSITION à valider. Restent à décider : quand un nid s'éveille dans le jeu, et ce que ça change. Rien n'est encore codé.

**D723 · 06/12/2026 · Carte Planète : le nid qui s'éveille refait, des milliers de tout petits yeux roses** (Jonathan, sur l'essai de
D722 : « beaucoup plus petit, il faut de la couleur du mucus, pas d'yeux fermés, juste des milliers de petits yeux sur l'ensemble du
nid » ; maquette v4 PC, planche « Dangers de la carte · suite ») :
- Environ 1 850 yeux par nid, répartis au hasard sur toute la biomasse de la carte (pas sur la mer ni sur le sable). Ils remplacent
  les 85 yeux de D722.
- Les yeux sont très petits : de 1 à 2,5 px de large à l'échelle du jeu. On les voit comme une poussière rose qui scintille ; de près,
  ce sont des yeux en amande avec une pupille fendue.
- Ils ont la couleur de la biomasse : un iris rose, clair au centre et magenta au bord. Il n'y a plus d'iris jaune-orangé.
- Pas d'yeux fermés : rien ne se voit avant l'éveil. Chaque œil naît en s'ouvrant d'un coup, se plisse, puis se rouvre.
- L'éveil va du nid vers le bord de la biomasse, en 6 s environ. Ensuite, environ un œil sur sept cligne à son rythme ; il n'y a plus de
  regards à gauche et à droite.
- Le reste ne change pas depuis D722 : le losange rose de l'Essaim au centre, l'éveil joué une fois et rejoué au survol, l'affichage à
  l'échelle du jeu et agrandi 2,5 fois.
- PROPOSITION à valider. Rien n'est encore codé. Près de 1 850 éléments animés par nid, c'est lourd : dans le jeu, il faudra plutôt une
  texture précalculée (point 6 de l'audit des animations).

**D724 · 06/12/2026 · Carte Planète : l'idée du nid qui s'éveille est abandonnée** (Jonathan : « laisse tomber, je ne veux pas poursuivre
cette idée » ; maquette v4 PC) :
- L'essai de D722 et D723 (les petits yeux qui s'ouvrent sur la biomasse autour d'un nid) est retiré de la planche « Dangers de la
  carte · suite ». La planche revient à ses six cartes : radiation, pluie, neige, vent fort et les deux balises de détresse.
- D722 et D723 ne sont plus suivies. La validation de toutes les animations des dangers (D722, premier point) reste valable.
- Pour mémoire, le générateur de l'essai est gardé dans `v4/sources/part_dangers2.nid723.js` et `fix722.js`. La planche ne l'utilise pas.

**D725 · 06/12/2026 · Vue Galaxie : moins de calcul à image identique, mode « appareil très limité »** (Jonathan : « fais les mesures,
pas de compromis sur la qualité ; pour les PC et mobiles très limités, couper les animations et autres mesures ») :
- Mesures : sur le PC de Jonathan (RTX 2080 Super), la vue coûte presque rien ; les mesures automatiques (navigateur sans fenêtre) ne
  savent pas chiffrer finement le coût d’une image, on a donc vérifié l’image et compté le travail.
- Sans perte : la brume et les bruits du disque ne sont plus calculés là où ils ne se voient pas (hors brume, hors disque). Environ
  27 → 16 bruits calculés par point de la carte (≈ 40 % de calcul en moins) ; image identique, vérifiée au pixel près (écart maximal 1/255).
- Appareil très limité (peu de mémoire ou de cœurs annoncés, ou images trop lentes au démarrage) : animations coupées (dérive, brume,
  scintillement, échos, planètes immobiles), arrivée en simple fondu, image redessinée seulement quand elle change (survol, zoom),
  résolution un peu plus basse (0,75). Les autres appareils gardent tout.

**D726 · 06/12/2026 · Vue Espace : plan cinématique en relief (À VALIDER)** (demande de Jonathan : « refais la vue Espace en rendu
cinématique, qualité triple A », même niveau que la vue Galaxie D710, D717, D719, D725) :
- **Même contenu** que la vue Espace du jeu (D145, D148, D149, D400, D401, D569, D570 ; textes des fiches repris de
  code/client/src/lib/espace/systeme.js) : secteur Hélia en triangle, onglets **ORVANDE · HÉLIA · KESSIR**, planètes de la plus chaude
  à la plus froide (Hélia : Aliare, Teide, Celean et la ceinture ; Orvande, naine rouge : Veyra, Jademe, Ossane et le disque de poussière
  rouge ; Kessir, géante bleue : Méride, Naesepe, Thalys), **deux portes de saut inactives par système** et les **voies pointillées** entre
  les portes (D401 ; voies retirées par D728), brume au-delà des portes et nuage d'astéroïdes juste avant (D148). Seule la mise en scène change.
- **Disposition du jeu** (Espace.svelte) : barre « SECTEUR HÉLIA · horloge · lecture · RECADRER · GALAXIE », onglets dessous, fiche de
  250 px qui suit l'astre choisi (nom, statut, « Avant-poste de Leonessa est ici » sur Teide, texte, lignes, SUIVRE et VUE SURFACE ;
  INACTIVE sur une porte), coins, nom et statut à côté des planètes, étiquette « SYSTÈME · 3 PLANÈTES » sur les systèmes lointains.
  Cadre du jeu inchangé (en-tête, colonne de gauche, vue Espace active). Rien d'ajouté.
- **Rendu WebGL2** repris du moteur Galaxie (fond nébuleux teinté selon le système, étoiles en relief, éclat, grain, chargement des
  shaders en parallèle) ; en plus : planètes et soleils calculés au pixel en vraie sphère (bord lissé, éclairage par leur étoile, jour et
  nuit, lueur du crépuscule, atmosphère, nuages et leur ombre, reflets sur l'eau, l'acide et les cristaux), soleils granuleux avec taches,
  couronne qui respire et trait d'objectif caché quand une planète passe devant ; anneaux de glace de Celean avec l'ombre de la planète ;
  portes en anneau de métal éclairé, feux éteints et halo qui pulse ; ceintures en vrais cailloux éclairés ; orbites lissées avec une
  traînée derrière la planète.
- **Mise en scène** : à l'ouverture, la caméra plonge sur Hélia et se pose sur Teide éclairée de trois quarts, le soleil dans le champ
  (un clic passe l'arrivée) ; un onglet = un voyage de la caméra jusqu'à l'autre système ; glisser = tourner, molette = zoom, au-delà
  du dézoom maximal = vue Galaxie (D400), double-clic = suivre.
- **Appareil très limité** (comme D725) : animations coupées, orbites à l'arrêt (le bouton lecture les relance), arrivée et voyages
  sans travelling, image redessinée seulement quand elle change, résolution 0,75. « Moins de mouvement » coupe aussi les travellings.
- **Mobile** (390 × 844) : vue plein écran, barre et onglets en haut, fiche sous les onglets, caméra plus haute pour garder Teide et
  le soleil dans l'écran étroit.
- Choix provisoires : deux portes par système et voies pointillées comme le demande Jonathan (D401), alors que D402 avait ajouté une
  troisième porte « hors secteur » et retiré les traits (le jeu affiche aujourd'hui trois portes) — à trancher ; les orbites gardent les
  petites inclinaisons du jeu ; la ceinture d'Hélia reste entre Teide et Celean (comme le jeu) ; le nord de Teide est teinté de violet
  (l'Essaim, d'après sa fiche) ; glisser pour tourner reste possible ici (la caméra fixe de D719 ne vaut que pour la Galaxie).
- Maquette v4, planches « Espace.dc.html » et « EspaceMobile.dc.html » (sources : maquettes/audit-ui/v4/sources/espace_moteur.js et
  gen_espace.js ; captures dans v4/captures/espace).

**D727 · 06/12/2026 · Vue Espace : atmosphères, soleils vivants, gros plan, plongée dans la planète (À VALIDER)** (demande de Jonathan :
« fais toutes ces améliorations », et une animation sur « VUE SURFACE » qui fait entrer dans la planète ; suite de D726) :
- **Atmosphères** : la lumière traverse l'air (diffusion calculée le long du regard) : liseré bleuté côté étoile, surface un peu voilée,
  lumière rougie au ras du crépuscule. Épaisseur de l'air propre à chaque monde (Ossane et Méride les plus épaisses, Celean presque nue).
- **Étoiles vivantes** : la granulation bouillonne (deux tailles de cellules qui naissent et meurent), facules claires près du bord,
  protubérances en arcs posées sur le bord qui tournent avec l'étoile (taches, cellules marquées et arcs retirés : D728) ; la couronne de Kessir (géante bleue) est plus vaste, avec de
  grands jets irréguliers.
- **Gros plan** : de près, le relief accroche la lumière rasante, les nuages font leur ombre au sol, la mer a une houle fine et des
  reflets (soleil et ciel). Les planètes d'un même système se font de l'ombre (éclipses). L'ombre des anneaux de Celean existait déjà.
- **Villes de nuit** (ajout de la maquette, VALIDÉ le 06/12, D728) : sur Teide et Aliare, mondes colonisés,
  trois foyers de lumière et leurs environs, sur la terre seulement, côté nuit.
- **Portes de saut** en vraie structure : anneau blindé à panneaux, anneau intérieur et rayons, deux anneaux de renfort, huit mâchoires,
  quatre antennes ; feux de position éteints (porte inactive, D401).
- **Ceinture** : de près, les cailloux deviennent de vrais rochers à facettes éclairés par l'étoile (700 au plus, les plus gros) ;
  au loin ils restent des points.
- **Vol entre deux systèmes** : on accélère, on file, puis on freine longuement ; flou de vitesse vers la destination (les étoiles
  s'étirent). Plus de flou ni de vol si « moins de mouvement » ou appareil très limité.
- **Arrivée depuis la Galaxie** : la vue Espace s'ouvre sur les trois systèmes du secteur, vus comme à la fin de la Galaxie, puis
  plonge sur Hélia et Teide. Dans la vue Galaxie, « ↩ HÉLIA » (ou clic sur Hélia, Échap) ouvre maintenant la vue Espace au bout de sa
  plongée (avant : elle rejouait sa propre arrivée ; elle le fait encore si la vue Espace ne s'ouvre pas).
- **Plongée dans la planète** sur « VUE SURFACE » (Teide → vue Planète, Méride → visite) : la caméra se place du côté éclairé et
  descend en accélérant jusqu'à ce que la planète remplisse l'écran, entre dans l'air, traverse les nuages, voile clair, puis noir, et la
  vue surface s'ouvre (3,6 s). Sans animation si « moins de mouvement » ou appareil très limité.
- **Chargement** (mesuré sur la vraie carte, RTX 2080 SUPER, navigateur intégré) : un programme par planète au lieu d'un seul gros
  (3,9 s de compilation à froid → 1,2 s), et l'image démarre sans attendre les planètes. Première image 0,17 s quand les programmes
  sont déjà en cache, 1,0 s à la toute première visite (planètes à 1,2 s).
- La bande d'en-tête répétée en bas de certaines captures vient de l'outil de capture, pas de la page (vérifié : une seule barre,
  page de 1080 px).
- Sources : maquettes/audit-ui/v4/sources/espace_moteur.js, gen_espace.js ; galaxie_moteur.js et gen_galaxie.js (lien vers l'Espace).
  Captures : #plonge=0.6 fige la plongée, #vol=0.45 fige le vol vers Kessir.

**D728 · 06/12/2026 · Espace ↔ Galaxie enchaînées, soleils sans taches, plus de voies entre les portes (À VALIDER)** (demande de Jonathan :
« marie la transition entre la vue galactique et Espace », en partant de la dernière version de la Galaxie ; suite de D727) :
- **Sortie de l'Espace** (bouton GALAXIE ou molette au-delà du dézoom maximal) : la caméra recule depuis le système regardé, se relève,
  le noir se fait, et la vue Galaxie s'ouvre **sur ce même système** (Orvande, Hélia ou Kessir), au même cadrage : les deux vues
  partagent la disposition des trois systèmes (même triangle, tournée et mise à l'échelle). La Galaxie continue de reculer jusqu'à la vue
  d'ensemble, comme son arrivée habituelle. 2,6 s. Sans animation si « moins de mouvement » ou appareil très limité.
- **Retour vers l'Espace** (« ↩ HÉLIA ») : la vue Espace reprend exactement le dernier plan de la Galaxie (les trois systèmes vus de
  loin) avant de plonger sur Teide.
- Le point de vue passe d'une planche à l'autre par la mémoire de la page, le stockage de la session ou le nom de la fenêtre ; s'il
  n'arrive pas, chaque vue garde son arrivée habituelle (Galaxie : depuis Hélia).
- **Soleils** : plus de taches sombres ni de réseau de cellules marqué ; les petits arcs détachés au bord (protubérances de D727) sont
  retirés. Le carré blanc qui apparaissait une fraction de seconde sur le soleil : au centre exact du disque, un calcul d'angle
  dépassait 1 d'un cheveu, et la formule des facules (D727) donnait alors une valeur impossible sur un pixel, que l'éclat étalait en carré
  (reproduit sur la RTX 2080 SUPER, corrigé le 06/12 : valeurs bornées partout, et toute valeur impossible est effacée avant l'éclat).
  Corrigé aussi : le disque de l'étoile était coupé net quand la caméra passait très près ; il grandit maintenant comme celui des planètes. Par prudence aussi : reflets adoucis sur les faces plates
  des portes, grains de poussière et étoiles dessinés ronds, et une valeur hors norme ne peut plus s'étaler dans l'éclat.
- **Portes de saut** : plus de voies en pointillé entre elles (demande de Jonathan, comme D402 : plus de traits).
- **Vol d'un système à l'autre** (D727) : apprécié par Jonathan (« j'aime beaucoup l'effet »).
- **Villes de nuit** sur Teide et Aliare : VALIDÉES (« ok pour que les villes s'allument la nuit »).
- Sources : maquettes/audit-ui/v4/sources/espace_moteur.js, galaxie_moteur.js (régénérés par gen_espace.js et gen_galaxie.js, qui donnaient
  exactement la Galaxie en ligne avant ce changement). Captures : #sortie=0.6 fige la sortie ; dans la Galaxie, #de=kessir part de Kessir.

**D729 · 06/12/2026 · Vue Espace : six finitions d'image (À VALIDER)** (Jonathan : « oui, les six » ; suite de D728, seule la mise en
scène change) :
- **Passage Espace ↔ Galaxie plus fondu** : en sortant de l'Espace, l'image prend d'abord les teintes violettes de la Galaxie, et le noir
  arrive plus tard et dure moins (0,36 s au lieu de 0,7 s) ; la Galaxie s'ouvre plus vite quand on vient de l'Espace (0,22 s). Même chose
  dans l'autre sens : noir raccourci au départ de la Galaxie, et l'Espace s'ouvre en 0,32 s au lieu de 1 s.
- **Brume autour des systèmes** : une nappe douce au lieu d'un coton marbré ; plus claire côté étoile, elle s'éclaire quand on regarde
  vers l'étoile à travers elle ; le grain fin n'apparaît que de près.
- **Surface des soleils** : grands courants lents qui déforment la surface et grandes plages plus claires ; le bord fonce dans la couleur
  de l'étoile ; toujours aucune tache ni réseau de cellules marqué. De très près, le disque est un peu moins éblouissant pour qu'on voie ce relief.
- **Profondeur** : quelques grains de poussière tout près de la caméra, dans la lumière du système ; ils défilent au premier plan quand
  on tourne autour d'un système ou qu'on vole.
- **Couleur propre à chaque système** : teinte d'ensemble légère, chaude à Hélia, rouge à Orvande, froide à Kessir ; elle passe de
  l'une à l'autre en douceur pendant les vols.
- **Face nuit des planètes** : un très léger reflet de lumière, renvoyé par les autres planètes du système, venu de leur direction.
- Retouches suivantes (Jonathan : « poursuis ») : le trait de lumière horizontal de l'étoile s'efface quand l'étoile est grande à
  l'écran (il barrait le disque de près) ; reflet du soleil sur les océans plus large et plus doux (ce n'est plus une tache blanche) ;
  de près, nuages de Teide et des mondes océans plus détaillés sur les bords, et plus clairs là où ils sont épais.
- **Surface des soleils VALIDÉE** le 06/12 (Jonathan : « la surface du soleil est parfaite, il me plaît bien comme ça ») : ne plus y toucher.
  Le reste de D729 attend encore sa validation. Clic sur une planète : il ouvre la fiche, et c'est SUIVRE qui amène la caméra (Jonathan
  l'a confirmé : rien à changer).
- Sources : maquettes/audit-ui/v4/sources/espace_moteur.js et galaxie_moteur.js (régénérés). Captures : v4/captures/espace/v6_*.png, v7_*.png.

**D730 · 07/12/2026 · Vue Lieu : décor précalculé depuis la map Unity + couche vivante, caméra façon Warcraft 3 / StarCraft 2 (VALIDÉ par Jonathan : « ça m'a convaincu, on va partir sur ça »)**
(demande de Jonathan ; complète D62 et D74, la vue Lieu reste une scène décorative, pas un tableau de bord) :
- Le décor de la vue Lieu est tiré de la map Unity de Jonathan (essai : Demo_Corporation_01 de SciFiWorlds, map non définitive), rendu une fois
  en images : décor, masque des bâtiments (clic, survol), profondeur, relief, ruines. Aucune 3D lourde dans le navigateur.
- Caméra fixe en perspective, inclinée d'environ 45°, objectif serré (façon Warcraft 3 / StarCraft 2), cadrage de la capture Unity de Jonathan.
- Clic sur un bâtiment = petite fiche dans la même vue (rôle, état, chiffres de sa page, « Ouvrir la page ») ; survol = contour.
- Ce qui bouge est en 3D légère par-dessus, caché par les bâtiments grâce à la carte de profondeur : Rampants de l'Essaim, tirs des tourelles,
  fumée, feu, neige ; bâtiment abîmé puis détruit (ruine).
- Outils : `maquettes/audit-ui/v4/sources/lieu/` (lire_scene.mjs → cuire.js → gen_lieu.mjs), maquette `v4/lieu-essai/`, artefact
  « Fondation — Vue Lieu (essai) ». Correspondance objets de la map ↔ bâtiments du jeu : choix provisoire de Claude.
Pourquoi : immersion d'une vraie scène 3D pour le prix d'images superposées.

**D731 · 07/12/2026 · Vue Lieu : tapis roulants et bras en décor seulement (choix de Jonathan : « Tapis en décor »)**
Des tapis, bras de chargement, camions ou drones peuvent animer la vue Lieu pour montrer l'activité de la base, mais ils n'ont aucun effet
sur le jeu. D63 reste en vigueur : chaque machine puise dans l'Entrepôt et y dépose sa production, sans ligne de production.

**D732 · 07/12/2026 · Vue Espace sans heure ni pause, GALAXIE en tête ; un seul système à la transition ; Galaxie plus nette**
(demande de Jonathan : « retire le jour et l'heure dans la vue Espace, enlève le bouton pause, mets le bouton Galaxie au-dessus des
boutons de chaque système ; vérifie la qualité, la Galaxie pourrait être mieux ; la transition Espace / Galaxie mérite d'être
améliorée, on voit deux fois les systèmes solaires » ; suite de D728, D816 ; planches et jeu) :
- **Barre de la vue Espace** : plus de jour ni d'heure, plus de bouton pause (le temps des orbites avance toujours). Elle se lit
  maintenant « ‹ GALAXIE | SECTEUR HÉLIA | RECADRER » : GALAXIE en premier, en bleu, juste au-dessus des onglets Orvande, Hélia,
  Kessir, comme le niveau au-dessus des systèmes.
- **Transition** : la Galaxie dessinait à nouveau les planètes et les orbites du système que l'Espace venait de montrer, à d'autres
  places ; on voyait donc le système deux fois, à l'aller comme au retour (« ↩ HÉLIA »). Elle ne les dessine plus que pendant sa
  propre arrivée (ouverte directement, D717) ; en venant de l'Espace ou en y retournant, seules les étoiles des trois systèmes restent.
- **Netteté** : dans le jeu, la Galaxie (et l'Espace) passaient pour de bon en définition réduite (70 %) quand le chargement de la
  page ralentissait leurs premières images. Le test de vitesse prend maintenant la médiane des images, sans celles d'un onglet caché
  ni les à-coups du chargement. L'image suit aussi la densité de l'écran jusqu'à 1,5 (budget d'environ 3,3 millions de pixels : une
  planche 1920 × 1080 reste à 1,26 comme avant).
- Pas vérifié en mouvement (le navigateur de l'atelier ne déroule pas les animations quand il est masqué) : à regarder par Jonathan.
  Choix provisoires dans Q-K93.
- Sources : maquettes/audit-ui/v4/sources/espace_moteur.js, galaxie_moteur.js, gen_espace.js ; planches et jeu régénérés
  (gen_espace.js, gen_galaxie.js, gen_client.js).

**D733 · 07/12/2026 · Vue Espace : RECADRER à gauche, GALAXIE à droite** (maquette v4 et jeu ; Jonathan, 07/12 : « inverse
Galaxie et le bouton Recadrer de place ») :
- La barre au-dessus des onglets des systèmes se lit « RECADRER · SECTEUR HÉLIA · ‹ GALAXIE » (PC et mobile). Changé dans
  gen_espace.js, planches et copie du jeu (cinematique.js) refaites par gen_espace.js et gen_client.js.
