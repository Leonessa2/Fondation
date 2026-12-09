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

**D734 · 08/12/2026 · Maquette v5 PC : les pages bâtiments partent du jeu en ligne** (Jonathan, 08/12 : « créer une maquette V5
en important de la V4 les repères de la carte, les dangers de la carte et leur suite, les couleurs et tailles des repères ; puis
prends la version en ligne et concentre-toi sur l'ensemble des pages bâtiments de la base en vue PC, dans la résolution la plus
utilisée, voire inférieure » ; nouvelles maquettes faites avec le plugin /impeccable) :
- Artefact « Fondation — Maquette v5 PC (pages bâtiments, à valider) » (https://claude.ai/artifact/5ADP5PeDAWDmswcDc7sYcs),
  sources `maquettes/audit-ui/v5/` (LISEZMOI.md).
- Choix de Jonathan (questions du 08/12) : chaque page en **copie fidèle du jeu en ligne + même page corrigée** ; résolutions
  **1920 × 1080 et 1366 × 768**. Les copies sont des instantanés du vrai jeu (version e6ecdbc), pas des dessins.
- 19 pages : l'onglet de travail des 14 bâtiments, Combustible / Puissance / Outils de la Centrale, et une fois chacun les onglets
  communs Stockage et Niveau (sur le Centre d'exploitation minière).
- Corrections proposées (PROPOSITION, rien de codé) : C1 l'avis de 6 s (vague de l'Essaim…) ne couvre plus la barre des bâtiments,
  il s'affiche en bas ; C2 bandeau d'état 46 → 38 px ; en hauteur ≤ 860 px : C3 en-tête du bâtiment resserré (titre 48 → 34 px,
  chiffres à droite du titre, onglets 38 px) pour que la zone de travail se voie dès l'ouverture, C4 visiophone moins haut, C5 cartes
  de machines plus larges (flèches 84 → 40 px), C6 barre d'inventaire limitée à 56 px. Constat : en 1366 × 768, l'en-tête prenait
  ~550 px sur 768 et la ligne de travail était coupée par la barre d'inventaire. Rien n'est retiré ni ajouté au contenu.
- Planches carte reprises telles quelles de la v4 : PlaneteReperes, PlaneteDangers, PlaneteDangers2, PlaneteTailles.

**D735 · 08/12/2026 · Maquette v5 : 1366 × 768 seulement, remarques corrigées, changements repérés sur la planche** (Jonathan, 08/12 :
« corrige les remarques et focalise toi seulement sur 1366 × 768, le reste tu peux le supprimer » ; « je n'arrive pas à voir ce qui est
changé entre avant et après […] tu écris dans Edge ») :
- Même artefact, renommé « Fondation — Maquette v5 PC 1366 × 768 (pages bâtiments, à valider) ». Planches 1920 et planches carte
  retirées (choix provisoire : « le reste » compris comme tout ce qui n'est pas 1366 ; les planches carte restent dans la maquette v4
  et dans l'historique de l'artefact ; anciens fichiers dans `maquettes/audit-ui/v5/_corbeille/`).
- Trois colonnes par page : AVANT (jeu en ligne e6ecdbc), APRÈS (V5), et une note qui explique chaque pastille magenta numérotée
  posée sur la planche APRÈS ; même numéro = même changement partout ; note jaune = question sur le jeu.
- 14 changements (PROPOSITION, rien de codé ; détail dans `sources/corrections.css` et `sources/v5.js`) : 1 alerte en bas de la
  colonne de droite (avant : sur les boutons Fabriquer, Allumer le bouclier) ; 2 en-tête resserré ; 3 bandeau d'état plus fin, phrase
  passe-partout retirée (`fonction_texte`, `fonction_frein`, `stockage_texte`) ; 4 visiophone moins haut ; 5 cartes de machines
  plus larges ; 6 barre d'inventaire limitée ; 7 textes à 11 px minimum (noms des lieux du rail 9 → 11 px, forme du rail inchangée) ;
  8 gris discret éclairci ; 9 noms en entier sur deux lignes (Entrepôt, Périmètre) ; 10 onglet Niveau lisible ; 11 énergie de la base
  « 35 / 39 MW » dans le même ordre que l'en-tête ; 12 **bouton « Max »** au nombre voulu (Fonderie, Façonneuse : un clic au lieu
  de 17) ; 13 halos remplacés par un liseré net ; 14 rayures décoratives retirées, surcadence en aplat.
- Détecteur /impeccable : 0 remarque sur les planches V5 (marges serrées restantes = faux positifs, mis de côté par fichier) ;
  copies AVANT mises de côté (documentation de l'existant).
- Questions laissées sur les planches : Raffinerie (la barre rapide dit « Rien dans l'Entrepôt ne sert » alors que l'Entrepôt garde
  21 roches) ; Fonderie (« Commande terminée » en orange alors que rien ne cloche).

**D736 · 08/12/2026 · Maquette v5 validée ; deux retouches ; fiche pour le Code** (Jonathan, 08/12 : « oui je valide et les ferai
implanter » ; « j'ai du mal à être concentré sur la salle des machines de la Centrale, c'est peut-être dû au fond transparent » ;
Raffinerie « c'est normal » ; « Commande terminée » en orange « sera à corriger ») :
- Les 14 changements de D735 sont **validés**.
- 15 (nouveau) : les panneaux de la Centrale (quatre onglets) prennent le fond des autres bâtiments, rgba(4, 10, 22, 0,8) + flou 12 px
  (avant : 2 % de blanc, la photo de fond se mêlait aux machines).
- 16 (nouveau) : « Commande terminée » n'est plus un état à surveiller : bandeau neutre, en-tête « À l'arrêt » point vert, pas de point
  orange dans la barre des bâtiments (frein `commande_finie` traité comme `sans_recette` / `sans_robot`).
- Raffinerie : la phrase « remplis-le depuis la barre rapide » reste (normal).
- Fiche de mise en place pour le Code : `docs/BRIEF-V5-PAGES-BATIMENTS.md`.

**D737 · 08/12/2026 · Maquette v5 : en-tête et vignette « Base » d'origine** (Jonathan, 08/12 : « je préférais la taille du nom des
bâtiments avant, et l'espacement qu'il y avait, ça respire davantage. Le fond sombre est beaucoup mieux » ; « et le contour de
l'icône Base je la préfère comme avant aussi ») :
- Retiré : n° 2 (en-tête resserré : titre 48 px et espacement d'origine) et la partie « bandeau plus fin » du n° 3 (hauteur 46 px
  d'origine ; la phrase passe-partout reste retirée) ; dans le n° 13, la vignette du lieu choisi garde son halo d'origine.
- Gardé : le fond sombre de la Centrale (n° 15) et tout le reste de D735/D736.
- Photos AVANT et APRÈS reprises au même moment du jeu de test (le jeu avait avancé : énergie, dégâts). Fiche du Code mise à jour :
  `docs/BRIEF-V5-PAGES-BATIMENTS.md`.

**D738 · 08/12/2026 · Maquette v5 Métropole et Capitale : une identité par enseigne, un panier plus simple** (Jonathan, 08/12 :
« fait la métropole et la capital, si tu peut améliorer ces page et donnée une vraie identité a chaque entreprise et façiliter le
panier du joueur ») — **PROPOSITION, à valider, rien de codé** :
- Nouvel artefact « Fondation — Maquette v5 PC 1366 × 768 (Métropole et Capitale, à valider) » :
  https://claude.ai/artifact/DCfPpvrQ7ZPSJJyCjGnMSa — 29 pages en 1366 × 768 (Métropole, 3 quartiers, 16 enseignes, 2 paniers
  ouverts au visiophone, Capitale et ses 8 institutions), même présentation que D735 : AVANT (jeu en ligne e6ecdbc), APRÈS, note.
  Les pastilles continuent la numérotation des pages bâtiments (21 à 31) ; les corrections 1 à 16 validées s'appliquent aussi.
- 21 **identité par enseigne** : logo (un signe dessiné + le nom dans sa police), couleurs, photo teintée à ses couleurs, forme propre
  (Agency arrondie, Defense Steel à coins coupés, Avis de Recherche en affiche de papier, Comptoir en page de journal…) ; prix et
  boutons du catalogue dans sa police. Sous le slogan, seulement ce que le jeu sait (nombre d'articles, fourchette de prix, délai de
  livraison 1 min 30). Seize polices libres (licence SIL OFL, Google Fonts) : une par enseigne.
- 22 article déjà au panier : « − 1 + » sur sa carte (avant : bouton qui ajoutait encore, sans retrait).
- 23 visiophone : en-tête de panier compact aux couleurs de la marque (« Ton panier chez Agency · 2 articles »).
- 24 solde sous le total ; s'il ne suffit pas, le bouton dit « Il te manque N TX » et paraît désactivé.
- 25 Métropole : bouton « Commander · N TX » sur chaque panier en cours (toujours un cargo par panier, un Quai libre, D574).
- 26 Métropole : logos des enseignes sous chaque quartier, un clic au lieu de deux (D568).
- 27 Quartiers : chaque carte d'enseigne porte son logo et sa propre photo (avant : photos en double, Tiki Bar sans image).
- 28 Capitale : les 8 institutions tiennent dans l'écran (4 par ligne) ; 29 les 8 onglets tiennent sur une ligne ;
  30 identité impériale (titres Cinzel, or), surtitre « Commerce / Gouvernement » retiré ; 31 Sellr : le bandeau défilant donne les
  cours du jour.
- Photos ajoutées : Preum's (tableau de liège) et Avis de Recherche (mur de planches), Wikimedia Commons (docs/IMAGES.md) ; Repair,
  Recyclage, CoyoTech et Chambre reprennent des images déjà dans le jeu.
- Détecteur /impeccable : 640 remarques sur les copies AVANT → 236 sur l'APRÈS ; le reste vient du jeu tel qu'il est (halo bleu du
  rail, bandeau défilant, étiquettes 10 px de Preum's et du Parlement) ou des identités voulues (polices Fraunces, Space Grotesk).
- Questions laissées sur les planches : la Chambre de Commerce existe aussi à la Métropole (/metropole/port_selene/chambre) sans
  figurer au Quartier marchand, on garde les deux ? ; à la Capitale, la vignette « Base » du rail reste allumée avec « Capitale ».
- Fiche pour le Code (à appliquer seulement après validation) : `docs/BRIEF-V5-METROPOLE-CAPITALE.md`. Sources :
  `maquettes/audit-ui/v5-ville/sources/` (`ville.css`, `ville.js`).

**D739 · 08/12/2026 · Maquette v5 Métropole et Capitale : pages d'enseigne refaites, mentions retirées** (Jonathan, 08/12 :
« je ne veux pas dans les métropoles qu'on marque "ton acheteur : sellr, livré par cargo en 1min" etc. » ; « ni que tu mettes les
entreprises sous les images » ; « les pages des entreprises je préférerais qu'elles utilisent toute la largeur comme les pages
bâtiment, et que leur design soit plus travaillé […] n'hésite pas à y mettre les illustrations que tu veux, on est dans un univers
sci-fi/futuriste » ; « je ne suis pas satisfait des présentations ») — **PROPOSITION, à valider** :
- Même artefact (https://claude.ai/artifact/DCfPpvrQ7ZPSJJyCjGnMSa), planches APRÈS refaites.
- 21 refait : page d'enseigne construite comme une page bâtiment — illustration sci-fi de la marque sur toute la largeur derrière
  l'en-tête (16 images Pixabay, une par enseigne, `docs/IMAGES.md`), plaque de l'enseigne à ses couleurs et dans sa police, encadré
  « Ton solde / Ton panier ici » à la forme de l'encadré des bâtiments, catalogue pleine largeur sur 4 colonnes, blocs propres sur le
  panneau sombre. La ligne « N articles · de X à Y TX · livré par cargo » est retirée.
- 26 remplacé : plus de puces d'enseignes sous les quartiers ; retrait des mentions « Ton acheteur : Sellr », « Livré par cargo en
  1 min 30 », « 5 missions affichées », du chiffre « Livraison », de « Ici · Livré par cargo » et des phrases de livraison du
  visiophone. « N paniers en cours » reste (état du joueur).
- Le reste de D738 est inchangé. Fiche du Code mise à jour : `docs/BRIEF-V5-METROPOLE-CAPITALE.md`.

**D740 · 08/12/2026 · Maquette v5 Métropole : plus d'écran de quartier, barre des enseignes, Tiki Bar à heure fixe** (Jonathan,
08/12 : « le problème de la Métropole c'est qu'on rentre coup sur coup dans [des] menus, on doit choisir le quartier puis choisir
l'entreprise, et les présentations se ressemblent » ; « il faudrait aussi pouvoir passer d'une entreprise à l'autre (peut-être mettre
la même barre de raccourcis en haut que bâtiment mais pour entreprise) » ; puis, avec une capture d'un autre jeu (quartier en cartes :
grande image, nom dessous, flèche, badge « Fermé · Ouvre en fin de journée » et cadenas) : « présentation comme ça peut-être ? le Tiki
Bar ouvre qu'à une heure précise ») — **PROPOSITION, à valider** :
- 32 : la Métropole montre les 15 enseignes sur sa page, sous le nom de leur quartier, en cartes (illustration de l'enseigne, logo
  dessous, flèche ; badge « Panier · N articles » sur l'image). Plus d'écran de quartier : les adresses `/metropole/<ville>/<quartier>`
  ne servent plus. La page défile ; la planche APRÈS la montre entière (1366 × 1240).
- 33 : barre des enseignes en haut de chaque page d'enseigne, sur le modèle de la barre des bâtiments : « ‹ Port-Sélène », puis les
  signes groupés par quartier ; l'enseigne ouverte montre son nom dans sa police ; point bleu = panier en cours ; enseigne fermée grisée.
- 34 : le Tiki Bar n'ouvre qu'à une heure précise. Fermé : carte grisée, « Fermé · Ouvre à 18 h », cadenas ; sur sa page, encadré
  « Ouvre à 18 h » et boutons « Offrir » en attente. 18 h était provisoire : **20 h, heure réelle**, d'après Jonathan (D741) ; heure de
  fermeture à décider (Q-K110).
- 26 complété : la phrase « Ventes et achats voyagent par cargo… » du bas de la Métropole est retirée aussi.
- Sources : `maquettes/audit-ui/v5-ville/sources/` (version D739 gardée dans `sources/d739/`).

**D741 · 08/12/2026 · Maquette v5 Métropole : toute la largeur, Gen I seulement, onglet Services, Sellr en fenêtres** (Jonathan,
08/12 : « le Tiki Bar ouvre à 20 h heure réelle » ; « je ne pense pas qu'il faille changer la police d'écriture dans la page Métropole
des entreprises, on peut changer une fois qu'on est sur leur page » ; « tu n'exploites pas toute la largeur de la page (le côté
visiophone) » ; « les Métropoles ne vendront que la Gen 1, tout le reste devra être crafté par les Workers » ; « pas besoin de mettre
le nom dans la barre rapide » ; pour Sellr, le catalogue au cours actuel avec au-dessus une fenêtre de ce qu'on peut réellement vendre
(l'Entrepôt, Sellr envoie une flotte) et, si on est à quai, une fenêtre par flotte pour vendre sa cargaison ; « beaucoup d'entreprises
proposent des services […] il faudrait peut-être un menu dédié ») — **PROPOSITION, à valider**, sauf les règles dites par Jonathan :
- **Règle** : le Tiki Bar ouvre à **20 h, heure réelle** (fermeture : Q-K110). Maquette montrée à 19 h (fermé).
- **Règle** : les Métropoles ne vendent que la **Gen I** ; les Gen II et suivantes sont fabriquées par les Workers. Les textes du jeu
  qui parlent de Gen II à V (Defense Steel « de la Gen I à la Gen V ») sont à reprendre.
- Métropole : nom des enseignes dans la police du jeu ; la police de chaque marque reste pour sa page. Barre des enseignes : signes
  seuls, sans nom.
- 38 : toute la largeur. Comme sur les pages bâtiments (`.droite.dessus` + `.place-visio`), le visiophone est posé sur la page des
  enseignes et sur la Métropole ; une réservation de sa hauteur le long du bord droit, et ce qui passe dessous prend toute la largeur.
- 36 : onglets « Catalogue / Services » sur les enseignes qui ont les deux (Sellr, LePlein, CoyoTech, Centre de Recyclage).
- 37 : Sellr — « Dans ton Entrepôt » (lots à cocher, un cargo de Sellr vient chercher ; le visiophone fait le compte), une fenêtre par
  flotte arrêtée à Port-Sélène (vente de la soute, D630 ; exemple « Buggy » sur la planche), puis tout le catalogue au cours du jour
  (39 offres, ce qui est en stock en jaune).
- Sources : `maquettes/audit-ui/v5-ville/sources/` (version D740 gardée dans `sources/d740/`).

**D742 · 08/12/2026 · Maquette v5 : Tiki Bar de 20 h à 2 h, Comptoir sans annonces vides, Capitale comme la Métropole, plus de planches AVANT**
(Jonathan, 08/12 : « il ferme à 2 h du matin » ; « supprime "Annonces de la planète · Aucune annonce pour l'instant" dans le comptoir » ;
« tu peux te concentrer sur la Capitale maintenant, et supprimer les "Avant" »). À valider.
- **Règle** : le Tiki Bar est ouvert de **20 h à 2 h du matin, heure réelle** (règle Q-K110). Carte et page fermées en dehors.
- Comptoir : quand aucune annonce n'est publiée, le titre « Annonces de la planète » et la ligne « Aucune annonce pour l'instant »
  ne s'affichent plus.
- 28 : Capitale en cartes, comme les enseignes de la Métropole (illustration 96 px, nom Rajdhani 17 px or, flèche, 2 lignes de
  description), 4 par ligne, les 8 dans l'écran ; visiophone posé sur la page, toute la largeur.
- 29 : barre des institutions en haut de chaque institution, comme la barre des bâtiments et celle des enseignes : « ‹ Capitale » puis
  les 8 institutions en noms courts (nom entier au survol), l'institution ouverte soulignée d'or. Les onglets sous la bannière
  disparaissent, ainsi que le lien retour de l'en-tête.
- 38 : toute la largeur aussi à la Capitale et dans les institutions.
- Le canevas ne montre plus que les 26 planches V5 (plus de planche « avant » du jeu en ligne) ; les notes disent « Dans le jeu en
  ligne : … » là où elles comparaient. Planches AVANT gardées dans `maquettes/audit-ui/v5-ville/avant/` ; sources D741 dans
  `sources/d741/`.

**D743 · 08/12/2026 · Maquette v5 : Chambre de Commerce à la Capitale seulement, Capitale dans l'écriture du jeu, barre du haut**
(Jonathan, 08/12 : « la Chambre reste à la Capitale seulement » ; « j'aime pas la police ou la couleur d'écriture des services à la
Capitale, et utilise toute la largeur de la page » ; « pas besoin du nom de la planète sous le nom du jeu » ; « enlève l'icône plugin
et remplace-la par le smartphone »). À valider.
- **Règle** : la Chambre de Commerce n'existe qu'à la Capitale (confirme D626). Sa vitrine de la Métropole
  (`/metropole/port_selene/chambre`) disparaît ; l'adresse mène à `/capitale/chambre`.
- 30 : la Capitale et ses institutions reprennent la police et les couleurs du jeu (titres comme les bâtiments, noms des cartes en
  blanc, trait bleu, onglet ouvert souligné de bleu). La police Cinzel dorée de D738 est abandonnée.
- 38 : toute la largeur dans les institutions aussi : la réservation du visiophone s'arrête au bas du visiophone (elle descendait de
  quelques pixels et rétrécissait tout le contenu placé juste dessous).
- 39 (nouveau), barre du haut sur toutes les pages : sous « Fondation », seulement la date et l'heure (« Automne, jour 24 · 21:16 »),
  plus le nom de la planète ; l'icône « Extensions » (D105) est remplacée par le **smartphone** (D17 : les applications ; D105 : la musique y est).
  Ce que le smartphone ouvre reste à définir.
- Sources D742 dans `maquettes/audit-ui/v5-ville/sources/d742/`.

**D744 · 08/12/2026 · Maquette v5 : le smartphone ouvert, horaires des enseignes** (Jonathan, 08/12 : « pour l'instant non, pas d'autre
enseigne » ; « l'icône du smartphone révèle un smartphone avec des applications (la playlist etc.), tu l'avais fait dans les premières
maquettes »). À valider.
- **Règle** : pour l'instant, seul le Tiki Bar a des horaires (20 h – 2 h, heure réelle). Q-K110 réglée.
- 40 (nouveau) : un clic sur l'icône du smartphone (barre du haut, D743) l'ouvre juste dessous, par-dessus la page. On reprend le
  smartphone de la maquette v3.6 (`maquettes/principale/project/BarreBas.dc.html`, INTERFACE.md) : accueil avec l'heure, le morceau en
  cours et les applis Bloc-note, Messages, Journal (l'Historique), Calculs, Radio, AG, Tiki Bar, Réglages ; l'appli Radio porte la
  playlist (pochette, lecture, volume, liste). La musique continue téléphone fermé, point bleu sur l'icône. Deux planches : accueil et
  Radio. Pochettes provisoires : images du jeu (Port-Sélène, Capitale, volcan, quai).
- Sources D743 dans `maquettes/audit-ui/v5-ville/sources/d743/`.

**D745 · 08/12/2026 · Vignette « Base » à la Capitale, morceaux de la Radio** (Jonathan, 08/12 : « "Base" qui reste allumée à la Capitale
est à corriger » ; « les morceaux de la radio ne sont pas encore créés »).
- À corriger dans le jeu : à la Capitale, la vignette « Base » du rail de gauche reste allumée en même temps que « Capitale » ; seule
  « Capitale » doit l'être.
- Radio du smartphone : les morceaux n'existent pas encore ; titres et pochettes de la maquette (D744) restent provisoires.

**D746 · 09/12/2026 · Maquette V5 Métropole et Capitale : corrections de la revue critique** (revue /impeccable du 09/12, 24/40 ;
Jonathan, 09/12 : commencer par « Cohérence et textes », échéances réelles en « Comptes à rebours », corriger « Tout »). À valider.
- Rail : à la Capitale, seule « Capitale » est allumée (D745 corrigé dans la maquette).
- 41 : sous « Il te manque N TX », un lien « Vendre ton Entrepôt chez Sellr › » avec ce que la vente rapporterait (≈, après taxe et course).
- 42 : état après « Commander » (nouvelle planche) : « Commande envoyée · N TX payés · le cargo arrive à ta base dans 1 min 30 »,
  solde baissé tout de suite, carte de l'enseigne « En route », manques des autres paniers recalculés.
- 43 : abonnement de LePlein : combustible obligatoire, choisi au-dessus du bouton ; bouton « Choisis le combustible » tant qu'il manque.
- 44 : encadré d'enseigne sans panier : la 2e case dit ce que l'enseigne fait pour le joueur (dégâts, gardes, missions, primes, ferraille,
  drones) ; le visiophone y montre la liste des paniers, plus le plan de la base.
- 45 : Repair : curseur « Points à réparer », calcul et « Réparer · N TX ». Question : 1 point = 1 % de dégâts ?
- 46 : Parlement : cadenas et « 0 voix » sur chaque choix avant le J4, « quorum non atteint », ouverture du vote en compte à rebours.
- 47 : rayons d'un ou deux articles fusionnés en une grille, rayon en étiquette (Latter Electronics, CoyoTech).
- 48 : Comptoir : l'annonce se prépare dans le visiophone (quantité, prix, prix de Sellr, net après taxe, « Mettre en vente · N TX »).
- 49 : **Règle** : toute échéance en heure réelle s'affiche en compte à rebours (« dans … »), jamais en jour et heure : Tiki Bar
  (« ouvre dans 52 min »), Capitale (vote, commandes), Effort de guerre, Bureau des commandes.
- 50 : **Règle** : tutoiement partout, « vous » réservé aux slogans des marques ; plus de codes internes (LP-ABO, RE-001, PR-001…) ni de
  notes de travail à l'écran ; « points de drapeau », « revente », « à venir » ; espace insécable dans « Gen I ».
- 51 : **Règle** : un seul modèle de bouton, « verbe · montant », en capitales comme le jeu ; tout paiement immédiat au-delà du solde dit
  « Il te manque N TX » en orange.
- Bandeau défilant : seulement chez Sellr (ses cours), immobile si le joueur réduit les animations. Note « Gen I seulement » dite une
  fois, à côté de « Zone industrielle » sur la Métropole. Recyclage ouvert sur ses Services. Sellr : flotte à quai en bandeau, catalogue
  en trois groupes au même format, bouton « Vendre le lot · N TX ». Classements : portées en contrôle segmenté sur fond sombre. Preum's :
  missions faites estompées, statut en badge. Capitale : descriptions courtes, plus d'or, « Contribuer » désactivé lisible.
- Smartphone : style du jeu (tuiles à coin coupé), bouton « Ranger le smartphone », icône de 32 px ; l'appli Radio devient « Playlist »
  (la bande « Canal radio » porte déjà le mot).
- Images : illustrations sci-fi libres (Pixabay) à la place des photos réelles chez Defense Steel, CoyoTech, Effort de guerre, Régie des
  réseaux et Radars des Superviseurs (docs/IMAGES.md). Photos de minerai du Comptoir recadrées sur la roche.
- Slogan proposé pour l'Avis de Recherche : « Contrebandiers et pillards : leur tête a un prix. »
- Questions ouvertes : prix et effet des cadeaux du Tiki Bar ; sens de « ni humains » au Comptoir ; nom entier de « AG ».
- Sources D746 dans `maquettes/audit-ui/v5-ville/sources/d746/`.

**D747 · 09/12/2026 · Maquette V5 Métropole et Capitale : 2e revue critique** (revue /impeccable du 09/12 après D746 : 26/40, contre
24/40 ; Jonathan, 09/12 : commencer par « Chiffres justes », corriger « Tout » (78 défauts), questions en notes jaunes). À valider.
- **Règle** : un chiffre a une seule source. Les cours de Sellr et la valeur de l'Entrepôt sont lus sur sa page et repris partout
  (soute d'une flotte à quai, rachat proposé au Comptoir, sortie vers Sellr) ; le visiophone de Sellr reprend les kilos et valeurs du
  tableau ; cours à 3 décimales partout.
- Coop Minière montrée avec son panier (avant : « panier vide » sur sa page, 1 article sur la Métropole).
- **Règle** : un seul modèle de bouton désactivé (pointillé gris, raison écrite dedans) ; le manque de TX reste orange, hachuré.
- Sortie vers Sellr (41) : dit si la vente suffit (« il manquerait encore ≈ N TX ») ; aussi sous Open Security et la Régie des
  réseaux. Open Security : prix écrit au-dessus de chaque contrat.
- Après « Commander » : la ligne du panier n'est plus que son état. Visiophone des pages sans panier : prix, chevron, total,
  « Commander depuis Port-Sélène ».
- Textes : « Le vote ouvre dans … », « À l'ouverture / à la clôture de la semaine », « pour les membres », Avis en un paragraphe au
  tutoiement, quorum neutre avant le vote, « Offrir » au Tiki Bar avec un cadenas dans la barre, « Faire enlever · 21 TX ».
- Mise en page : Recyclage sur panneau, titres des institutions alignés, gouttière à droite, filtres des Classements en un seul
  contrôle, missions faites de Preum's lisibles, texte courant hors chasse fixe.
- Images : tourelle laser (Pixabay 6576252) et « Superviseurs contre les vers » (Pixabay 7216478), docs/IMAGES.md.
- Questions Q-D747-1 à 14 (docs/QUESTIONS.md), en notes jaunes sur les planches.

**D748 · 09/12/2026 · Maquette V5 Métropole et Capitale : 3e revue critique** (revue /impeccable après D747 : 26/40, 59 défauts ;
Jonathan, 09/12 : les restes de D747 d'abord, tout corriger, **questions regroupées dans une seule note**). À valider.
- Restes de D747 : le visiophone des enseignes sans panier (Latter, CoyoTech, Defense Steel, AstroCasse) est le même que partout ;
  le bouton désactivé suit le modèle commun même quand Svelte retire l'attribut (classe) et dit la raison (« Ouvre dans 52 min »,
  « Indique un montant ») ; après « Commander », la sortie Sellr compte le manque depuis le solde débité.
- **Captures** : chaque planche de panier part de paniers vides (clé `fondation.paniers.Leonessa` du profil Edge vidée avant), la page
  entière de la Métropole est prise juste après sa planche : les paniers ne s'accumulent plus d'une capture à l'autre.
- Institutions : même marge de titre que les enseignes, encadré du solde à droite, plus d'or (bleu) ; Capitale en blanc, titre aligné.
- Comptoir comparé net à net ; soute de Sellr avec les kilos ; visiophone de Sellr compact ; séparateur de milliers visible (espace
  insécable au lieu de l'espace fine, invisible en Exo 2) ; vignettes d'objets avec un seul traitement (bords assombris).
- Textes : « Le vote ouvre dans » au Parlement, Avis avec une suite (Open Security), doublons retirés (Open Security, Preum's,
  CoyoTech), comptes de test renommés.
- Image : charbon (Pixabay 1601287), docs/IMAGES.md.
- **Questions pour Jonathan** : toutes dans une note jaune en haut de la maquette, numérotées ; les notes de planche y renvoient.
  Nouvelles : Q-D748-1 à 9 (docs/QUESTIONS.md).

**D749 · 09/12/2026 · Date « J31 » ; Effort de guerre = la guerre des drapeaux, une par saison** (Jonathan, 09/12). Maquette V5.
- La date du jeu s'écrit **« J31 »** au lieu de « Jour 31 » (barre du haut : « Automne, J31 · 11:36 » ; smartphone).
- **Effort de guerre** : c'est la **guerre des drapeaux**, une compétition organisée **chaque saison** (donc chaque semaine réelle,
  D831) par l'Imperium, à la gloire de l'Impératrice. Les trois planètes s'affrontent : voler les drapeaux ennemis et les rapporter.
  La planète qui s'illustre le plus reçoit de l'Imperium des **crédits d'ordres de manœuvre** (un service à demander : frappe tactique,
  crédits…) ; la **dernière** reçoit des **allocations** de l'Imperium pour développer ses infrastructures.
- Maquette : « Saison · Automne » au lieu de « Semaine 3 », « Saisons précédentes », « Règles de la saison », sous-titre qui dit
  qui organise, encadré « Ce que rapporte la saison » (sans montant) ; carte de la Capitale « La guerre des drapeaux, chaque saison. »
- Le jeu écrit « l'Impératrice », sans son nom (D414) : la page ne dit pas « Préda ».
- Questions ouvertes : Q-D749-1 à 5 (2e planète, destinataire et usage des crédits, liste et prix des services, où les demander,
  destination des allocations). Rien n'est codé dans le jeu : à reporter dans le Wiki quand la règle sera implantée.

**D750 · 09/12/2026 · Réponses de Jonathan aux 40 questions de la maquette V5** (Métropole et Capitale). À valider.
- **Barre du haut** = ce que le joueur possède ; elle ne perd jamais le TX. « Minerai » = le contenu de l'Entrepôt (2 055 kg sur
  la maquette). Le solde quitte l'encadré des enseignes (il reste aux institutions et dans les calculs du visiophone).
- **Paniers** : 2 × ROBX = 2 articles ; pas de bouton « Commander tout ». Une commande en route ne s'annule pas ; le délai du cargo
  est un vrai décompte. Un abonnement payé ne se résilie pas et **ne se renouvelle pas**.
- **Repair** : ce que répare un point dépend du niveau de la base (somme des niveaux de ses bâtiments).
- **Sellr** : la soute se vend au cours du jour. **Comptoir** : « ni humains » = pas d'équipiers à vendre (Charly, Graham).
- **Agency** : ne reprend rien (pas de revente) ; la puissance de la turbine dépend de la chaudière ; rayon « Centrale » (nom proposé).
- **Centre de Recyclage** : ne recycle que les **déchets** ; la ferraille se vend chez Sellr.
- **CoyoTech** : un seul radar (« Radar de bord » retiré). **Defense Steel** : deux rayons, contre sol et contre air.
- **AstroCasse** : « Tu en as : 1 » sur le Buggy ; la revente se fera ailleurs.
- **Preum's** : le niveau d'une mission est sa **difficulté**. **Tiki Bar** : cadeaux = badges décoratifs payés en TX ; le
  compte à rebours en heure réelle est voulu. **Avis de Recherche** : une rubrique pour les contrebandiers.
- **Capitale** : un nouveau colon ne la voit pas. **L'or des institutions est accepté** (rétabli, D748 annulé sur ce point).
- **Rang** : le niveau du joueur est son rang, gagné en accomplissant les chapitres du jeu (Chambre : « Rang 25 requis »).
  « à venir » = avantage ni créé ni élaboré.
- **Bureau des commandes** : **une commande par jour**, prix différents chaque jour ; elle demande plusieurs minerais et se
  livre **en entier** ; certains y sont payés moins que chez Sellr, mais la commande complète vaut plus.
- **Angie** = l'IA de Teide (peut-être retirée plus tard). État : « l'Impératrice » ou « l'Imperium » selon le cas, jamais
  « l'Empire ». « exotique » = minerai exotique. **Prime Support** = prime pour l'interception d'un pillard qui enchaîne les vols
  sans être arrêté. « 0 % » = état de la flotte (dégâts à 100 %).
- **Effort de guerre** : crédits d'ordres de manœuvre et allocations sont versés à la **Capitale** de la planète ; l'ordre se
  demande au **Parlement** ; les allocations financent les chantiers planétaires.
- **AG** = le groupe de joueurs qui finance le développement du jeu. La pastille du Canal radio = du nouveau dans le canal.
- **Choix provisoires** (Jonathan : « fais quelque chose de cohérent », « ce que tu recommandes », « trouves-en un ») :
  taxe de l'Imperium 20 % sur les ventes et 10 % sur le combustible acheté ; **ce que le joueur paie est arrondi au TX inférieur** ;
  rayon d'Agency « Centrale ».
- Questions restantes : Q-D750-1 à 11 (docs/QUESTIONS.md). Rien n'est codé dans le jeu.

**D751 · 09/12/2026 · 2e salve de réponses de Jonathan (maquette V5)**. À valider.
- **Taxe de l'Imperium validée** : 20 % sur les ventes (Sellr, Comptoir), 10 % sur le combustible acheté.
- **Comptoir** : une annonce se retire tant qu'aucun colon ne l'a achetée.
- **Preum's** : le bouton dit ce qu'il fait (« Voir la mission »).
- **Bureau des commandes** : le **premier colon qui livre la commande complète remporte l'offre**.
- « Recrue », « Major », « capitaine » sont des **rangs** (correspondance à définir).
- La 2e planète de la guerre des drapeaux reçoit quelque chose (à définir).
- **Choix provisoires** (Jonathan : « à toi de voir ») : badges du Tiki Bar 50 (Badge rose), 80 (Alcool), 120 (Chaton),
  200 TX (Poupée maudite) ; Prime Support 150 TX par interception, un pillard est « en série » à partir de 3 vols sans être arrêté.
- Encore ouverts : points Repair par niveau de base, rang d'accès à la Capitale, jour réel ou jour du jeu pour la commande,
  rangs de Recrue/Major/capitaine, gain de la 2e planète, liste et prix des ordres de manœuvre.
- La maquette V5 n'est pas dans le jeu : c'est une retouche des captures. La mettre en ligne demande de la coder (client Svelte).
