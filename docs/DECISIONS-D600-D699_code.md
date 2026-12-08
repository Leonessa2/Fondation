# Décisions D600 à D699 — Code

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.

**D600 · 06/12/2026 · Les flottes en saut dans la vue Espace ; acheter du carburant en escale** (conversation Code, en autonomie ;
suite de D598 et D599) :
- **Vue Espace** : une flotte en saut est tracée entre Teide et sa planète (« <flotte> → <ville> »), puis au retour (« <flotte> →
  base ») ; la ligne « <flotte> est ici » de Teide ne la compte plus. En escale, elle n'est plus tracée (elle est posée).
- **En escale**, sur la page de la flotte : « +100 kg de carburant · <prix> TX » et « +100 kg de charbon · <prix> TX », au cours du
  jour de la ville (le même calcul que les achats sur Teide). Le prix de la ville est connu même si elle n'est pas sur Teide.
- Le bouton « Vendre la soute » disparaît quand il ne reste que du carburant à bord (le carburant n'est pas vendu).
- PROVISOIRE : lots fixes de 100 kg ; seuls carburant et charbon s'achètent en escale (pas encore d'exotique d'Aliare ou de Celean à
  ramener : ce sera la contrebande au retour).

**D601 · 06/12/2026 · Contrebande au retour : rapporter l'exotique d'Aliare ou de Celean** (conversation Code, en autonomie ;
applique BIBLE §11.4, D283, D287 ; suite de D598 à D600) :
- **En escale**, la page de la flotte propose l'exotique de la planète : « +100 kg d'aliarium · 250 TX » (ou de céleanium), à
  **2,50 TX/kg**, pour ce qui rentre dans la soute (le lot se réduit à la place libre ; les achats de carburant aussi). On ne
  l'achète qu'en escale, jamais sur sa propre planète.
- **De retour sur Teide**, on décharge et on vend à l'acheteur de la Métropole (Sellr…) au prix d'ailleurs : **7,50 TX/kg**, sans
  cours du jour (le prix de l'exotique ne suit que le stock, D287). Exemple vérifié : 50 kg achetés 125 TX à Cendrelune, vendus
  375 TX bruts, 280 TX nets à Port-Sélène.
- **Les Superviseurs** (BIBLE §11.4) : à l'arrivée du retour, avec de l'exotique d'une autre planète à bord et pas tout en Furtif,
  ils la repèrent **4 fois sur 10** (tirage fixé par le retour). La flotte est alors **à l'Avis de Recherche pendant 48 h** ; sa
  page le dit, avec le temps qui reste. En escale, avant de rentrer, un avertissement donne ce risque.
- PROVISOIRE (Q-K42) : prix d'achat, chance de repérage, durée de l'avis ; l'Avis de Recherche n'a encore **aucun effet** (pas
  d'autres joueurs pour chasser ; la page de la compagnie : D602) ; pas de radar de la Capitale
  (D224) ; pas de stock partagé (le prix d'ailleurs reste au maximum) ; noms « aliarium » et « céleanium ».

**D602 · 06/12/2026 · La compagnie Avis de Recherche ouvre dans la Métropole** (conversation Code, en autonomie ; applique BIBLE
§9.2, D99 et la maquette « Compagnie » ; suite de D601) :
- Dans le quartier **Promenade** de chaque Métropole de Teide, en jeu libre : l'enseigne **Avis de Recherche** (affiche papier, encre
  rouge, D99). Sa page : « Avis en cours », une carte par flotte repérée par les Superviseurs (nom, exotique repéré, temps qui reste,
  « Voir la flotte »), ou « Aucun avis en cours ».
- PROVISOIRE (Q-K42) : on n'y voit que **ses propres flottes** (pas encore d'autres joueurs) ; **pas de prime** ni de « Voir sur la
  carte » (la maquette les propose ; ils attendent la chasse entre joueurs) ; image de vitrine provisoire (bannière du Périmètre).

**D603 · 06/12/2026 · Premier combat : attaquer une ruche de l'Essaim, avec le replay de la maquette** (conversation Code, demande de
Jonathan ; applique BIBLE §11, D40 et la maquette du replay validée le 05/12, maquettes/combat/combat_replay.html) :
- **Où** : une flotte arrêtée sur une ruche de l'Essaim (les ruches de la carte de Teide) voit, sur sa page, la ruche et sa horde
  (grouillants, cracheurs, béhémoths) et « Attaquer la ruche ». Les ruches ont 3 niveaux (PROVISOIRE : selon leur rang sur la carte) ;
  la horde grandit avec le niveau.
- **Qui se bat** : les véhicules **terrestres armés** de la flotte (tourelles dans l'équipement de combat), pas encore les aériens.
  Force = puissance de feu ; blindage = carcasse + équipements.
- **Le combat** : échanges simultanés, **12 salves au plus** ; chaque unité tire une fois par salve sur l'ennemi qu'elle frappe le mieux
  (la table de la maquette), 80 % de chances de toucher ; la ruche est mal visée tant que ses gardes tiennent. Tout est tiré d'un
  hasard fixé par l'heure, la ruche et la flotte : le replay montre exactement le combat joué. Fini quand la ruche tombe ou que tous
  les véhicules sont à 0 %.
- **Après** : les véhicules gardent leurs dégâts (D604) ; tous à 0 % → soute perdue, flotte rapatriée à la base (D40) ; ruche
  détruite → elle **repousse au bout de 3 jours**. Les 5 derniers combats sont gardés ; « Revoir le dernier combat ».
- **Le replay** : la maquette elle-même (terrain holographique de Teide « lisière de l'Essaim », barres de santé, salves, carte de
  résultat), fabriquée par code/outils/replay-combat.mjs et nourrie par le moteur. Sans onglets de démonstration, sans tactiques ni
  choix du lieu, sans « Rapport détaillé » (pas encore dans le jeu) ; bouton ✕ pour revenir au jeu.
- Équilibre vérifié par un test : 1 Buggy à 2 tourelles bat une ruche de niveau 1 trois fois sur quatre ; 3 Buggy armés battent
  le niveau 2 neuf fois sur dix ; le niveau 3 en demande plus. (Revu par D608 : la ruche tombait d'un tir ; blindage 75 %.)
- PROVISOIRE (Q-K43) : tous les chiffres ; pas de butin ; la horde se reforme entière après un combat perdu ; pas de déplacement
  « Attaquer » depuis la carte (il faut d'abord y emmener la flotte) ; pas encore de combats contre les joueurs, de défense de la base
  ni de combats aériens (les autres onglets de la maquette).

**D604 · 06/12/2026 · Réparer les véhicules à la base** (conversation Code, en autonomie ; applique BIBLE §11) : les dégâts d'un
combat restent sur les véhicules (« Aucun appareil n'est détruit », maquette du replay). Flotte arrêtée à la base : « Réparer les
véhicules · <prix> TX », **3 TX par point de dégâts**, tout d'un coup. PROVISOIRE (Q-K43) : le prix, réparation instantanée, pas de
Chantier ni de pièces ; un véhicule à 0 % ne se bat plus mais roule encore.

**D605 · 06/12/2026 · Une flotte étrangère repérée : le Superviseur donne l'alerte** (décision de Jonathan, 06/12) : quand une flotte
d'un joueur d'une autre planète est repérée sur notre planète, **le Superviseur qui la détecte donne l'alerte**. Cela répond en partie à
Q-K42 (effet de l'Avis de Recherche). À coder avec les autres joueurs sur la carte : aujourd'hui, aucune flotte étrangère ne vient sur
Teide (notre propre flotte déclenche déjà l'alerte quand elle arrive sur Aliare ou Celean avec de l'exotique, D284, D599).

**D606 · 06/12/2026 · Attaquer une ruche depuis la carte : la flotte y va et combat en arrivant** (conversation Code, en
autonomie ; suite de D603, demande de Jonathan « poursuit sur les combats ») :
- Sur la carte (zoom K42), la fiche d'une ruche propose « Attaquer la ruche : <flotte> » (bouton rouge) à côté de « Envoyer », qui
  devient le bouton secondaire (D597). La flotte part par le meilleur chemin ; sa page dit « En route pour attaquer la ruche ».
- À l'arrivée, le combat a lieu tout seul, à l'heure d'arrivée (même calcul que D603). Si le joueur regarde le jeu à ce moment, le
  replay s'ouvre ; sinon « Revoir le dernier combat » sur la page de la flotte. La ruche détruite entre-temps ou plus aucun véhicule en
  état de se battre : la flotte s'arrête simplement sur place, sans combat.
- Changer d'ordre (S'arrêter, Rentrer, Envoyer ailleurs) annule l'attaque. Flotte déjà sur la ruche : la fiche montre le bloc Combat
  de la flotte (« Attaquer la ruche » tout de suite).
- PROVISOIRE : pas d'avis de combat dans le Canal Radio ni de notification (à voir avec les alertes).

**D607 · 06/12/2026 · Les vagues de l'Essaim attaquent la base ; les tourelles du Périmètre la défendent** (conversation Code,
en autonomie ; applique BIBLE §5.4.3 (tourelles), §11.2 (échanges simultanés), D531 (dégâts généraux de la base), D605 (le
Superviseur repère) et la maquette du replay, onglet « Sol contre base ») :
- **Quand** : après la prise en main, une vague tous les 3 jours. Elle part de la ruche debout la plus proche de la base et emporte
  60 % de sa horde (grouillants, cracheurs, béhémoths ; la ruche reste chez elle).
- **Alerte** : le Superviseur le plus proche de la ruche la repère 6 h avant. Le Canal Radio l'annonce. « À faire » affiche
  « Une vague de l'Essaim arrive sur la base dans … ». Le Périmètre a un panneau « Essaim » : la horde, l'heure d'arrivée, le niveau de
  la ruche, les tourelles posées, et « Voir la ruche sur la carte ». La carte s'ouvre sur la fiche de la ruche, avec « Attaquer la
  ruche » (D606). **Détruire la ruche avant l'arrivée arrête la vague.**
- **Le combat** : celui de D603 (12 salves, échanges simultanés, même hasard fixé). Défendent : une unité par tourelle posée au
  Périmètre (force = puissance de feu de la tourelle × 0,045 ; blindage 30 %) et la base elle-même (blindage 88 %, ne tire pas, mal
  visée tant qu'une tourelle tient).
- **Issue** : les dégâts généraux de la base montent de (1 − santé de la base au combat) × 15 % ; ils baissent l'état de la base
  (D531) et se réparent comme d'habitude (Repair, équipe de maintenance). Les tourelles ne sont jamais détruites. Le Canal Radio donne
  l'issue. Si le joueur regarde, le replay s'ouvre (colonie de la maquette, chaque tourelle à la place d'une tour). Sinon, « Revoir la
  dernière vague » au Périmètre.
- **Équilibre** (20 essais, dégâts moyens par vague) : 3 tourelles repoussent toujours une ruche de niveau 1 ; contre le niveau 2,
  elles perdent (12 %). Avec 4 tourelles (Périmètre niveau 4) : 12 vagues sur 20 repoussées (2,5 %) ; avec 6 : toujours. Contre le
  niveau 3 : 6 tourelles, 13 sur 20 (2 %) ; 9 tourelles, toujours. Sans tourelle : 10 à 15 %.
- PROVISOIRE (Q-K44) : la fréquence, la part de horde, les chiffres, le plafond de 15 %, pas de murs ni de pièges (le plan de la base,
  BIBLE §11.2 bis) ; les bâtiments ne passent pas un par un hors service.

**D608 · 06/12/2026 · Le rapport détaillé d'un combat, salve par salve ; la ruche devient plus solide** (conversation Code, en
autonomie ; suite de D603 et D607, maquette « Rapport de combat » de Combat.dc.html) :
- **Où** : une page à part, adresse /rapport/<heure du combat>. On y arrive par « Rapport détaillé » à côté de « Revoir le combat »
  (page de la flotte, panneau « Essaim » du Périmètre) et par le bouton « Rapport détaillé » du replay, qui se ferme et l'ouvre.
- **Ce qu'elle montre**, comme la maquette : le titre (« Ruche de l'Essaim · niveau 2 » ou « Défense de la base »), la date, le lieu,
  le badge Victoire / Défaite / Repli ; la scène avec les deux camps (photo des véhicules et des tourelles), la santé et le nombre
  debout de chaque modèle, le compteur de salves, les tirs de la salve ; lecture, pas à pas, retour au début, une case par salve ;
  une phrase par salve (« Salve 4 : 9 tirs, 8 au but. Cracheurs : 1 hors de combat. ») ; le bilan par modèle (engagés, neutralisés,
  restants, dégâts infligés en points) ; « Après le combat » (ruche détruite et sa repousse, réparations et leur prix, dégâts de la
  base) et « Revoir le combat ». Tout vient du compte rendu enregistré du combat : rien n'est recalculé.
- **Correction de D603** : le rapport a montré que la ruche tombait d'un seul tir à la première salve. Son blindage passe de 20 % à
  75 %. Nouvel équilibre (20 essais par cas, victoires) : contre le niveau 1, 1 Buggy à 2 tourelles gagne 2 fois, 2 Buggy à
  2 tourelles toujours ; contre le niveau 2, 3 Buggy à 2 tourelles gagnent 14 fois ; le niveau 3 en demande plus. Exemple joué dans
  le jeu local : 3 Buggy contre une ruche de niveau 2, victoire en 11 salves, 2 Buggy à 0 %. Les vagues (D607) ne changent pas : la
  ruche ne part pas avec elles.
- PROVISOIRE (Q-K43) : le blindage de la ruche ; le rapport ne garde que le dernier combat de chaque sorte (celui qu'on peut revoir).

**D609 · 06/12/2026 · L'équipage : Graham et Charly au poste de navigation, compétences qui fatiguent, repos à la base**
(conversation Code, en autonomie ; applique BIBLE §7, D54, la maquette « Véhicule » et la fenêtre Équipage de la maquette Planète) :
- **Arrivée** : à la fin de la prise en main, Graham (pilote) et Charly (cartographe) rejoignent la colonie. Le Canal Radio
  l'annonce ; ils attendent à l'Entrepôt (catégorie « Équipage »). On les charge en soute au Quai, puis on les range au poste de
  navigation d'un véhicule depuis la page de la flotte (clic sur la soute), comme un androïde. Ils font aussi son travail (2 CPU).
- **Compétences** (une chacun, allumée au départ) :
  - Navigation (Graham) : toute la flotte roule 10,7 % plus vite, 131 → 145 km/h pour un Buggy (la page de la flotte affiche
    « 145 km/h +14 »).
  - Cartographie (Charly) : les gisements à moins de 6 km du chemin parcouru sont prospectés au passage (D555), sans s'arrêter
    dessus. Le Canal Radio annonce chaque gisement repéré.
- **Fatigue** : allumée, la compétence use la forme pendant les trajets (Graham 10 points par heure de route, Charly 12). À 0 %
  elle s'éteint : un Graham épuisé en route laisse la flotte finir à sa vitesse normale. **Repos** : 25 points par heure, flotte
  arrêtée à la base (ou équipier rangé à la base) ; rien loin de la base.
- **Où on les règle** : un clic sur Graham ou Charly au poste ouvre sa fiche (D575) : ce que fait sa compétence, allumée ou coupée,
  sa forme (jauge verte, orange, rouge), « Couper la navigation » / « Allumer la navigation », « Sortir vers la soute ». Sur la
  case, la forme remplace la quantité (« 88 % », liseré vert de la maquette Véhicule). En route, couper ou allumer fait repartir la
  flotte du point où elle est, à sa nouvelle vitesse. La maquette Planète actuelle n'a plus le bouton « Équipage » de la barre de
  flotte (allègement) : la fiche du poste le remplace.
- PROVISOIRE (Q-K45) : les chiffres, l'arrivée à la fin de la prise en main (en attendant les chapitres de l'histoire), l'équipage
  sans poids, la Navigation qui vaut pour toute la flotte ; pas encore Okoro (Piraterie) ni Ilsa, ni les points d'intérêt autres que
  les gisements (épaves, trésors).

**D610 · 06/12/2026 · Le Canal Radio garde son historique, même hors connexion** (conversation Code, en autonomie ; feuille
de route « Canal Radio : notifications et historique réels », maquette CanalRadio) :
- Le moteur tient un **journal** des 50 derniers événements de la base, chacun noté à l'heure où il arrive, même quand le joueur
  n'est pas connecté : cargo arrivé (vente payée, achat livré, Repair), flotte arrivée (hors attaque et prise en main) ou rentrée
  d'un saut, combat contre une ruche, vague de l'Essaim (repoussée ou dégâts), vague arrêtée par la chute de sa ruche,
  interception à l'approche d'une planète, arrivée de l'équipage, gisement repéré par la cartographie.
- Le Canal Radio affiche ce journal comme la maquette : heure (avec la date si ce n'est pas aujourd'hui), **source** en capitales
  (PÉRIMÈTRE, LEPLEIN, nom de la flotte, CHARLY…), le message, et un bouton qui mène où agir (RAPPORT, ENTREPÔT, CARTE, QUAI, MINE,
  FLOTTE). Liseré vert : bonne nouvelle ; orange : alerte ; bleu : information. Les messages de la session (ce que le joueur vient
  de faire) s'y mêlent, du plus récent au plus ancien.
- **Non lus** : à l'ouverture du jeu, ce qui est arrivé depuis la dernière lecture du Canal Radio compte au badge (retenu par le
  navigateur). En jeu, chaque nouvel événement s'affiche un instant et s'ajoute au badge.
- Remplace les annonces que l'interface déduisait elle-même pendant la session (cargos payés, issue des vagues, équipage,
  gisements), qui se perdaient au rechargement. L'annonce d'une vague repérée reste celle du Superviseur (D607).
- PROVISOIRE : 50 messages ; pas encore de filtres TOUS / TCHAT / BASE / PLANÈTE de la maquette (il n'y a pas encore de tchat ni de
  messages de la planète).

**D611 · 06/12/2026 · Les points d'intérêt : épaves, conteneurs perdus, cristaux repérés par la cartographie**
(conversation Code, en autonomie ; feuille de route « cartographie et points d'intérêt », maquette Planète) :
- En route, l'équipier qui cartographie (Charly, D609) **repère des points d'intérêt** près du chemin : tous les 20 km de chemin
  cartographié, 35 chances sur 100 d'en trouver un, à moins de 4,7 km du chemin (sur le chemin si l'endroit n'est pas praticable).
  Le tirage est fixé par le trajet : il ne se rejoue pas. Au plus 8 sur la carte.
- Trois sortes, avec ce qu'on y récupère : **épave** (60 kg de ferraille, 10 plaques), **conteneur perdu** (1 pompe de 1re
  génération, 40 kg de carburant), **gisement de cristaux** (25 kg de teidite).
- Sur la carte : le triangle orange de la maquette (remplacé par le rond orange en pointillés, D612), avec son nom, dans une nouvelle couche « Points d'intérêt » (cachée pendant la
  prise en main). Sa fiche donne, comme la maquette : repéré par, contenu estimé, expire dans (compte à rebours orange).
- **Récupérable par n'importe quel équipage**, même sans compétence : une flotte arrêtée dessus a le bouton « Récupérer en soute » ;
  le contenu va dans sa soute (refusé si la soute déborde), le point disparaît.
- Il disparaît aussi **3 jours** après la fin du trajet où on l'a repéré.
- Le Canal Radio l'annonce comme la maquette : « CHARLY · Repéré : épave en G53 / I66. Récupérable par n'importe quel équipage. »,
  avec le bouton CARTE.
- PROVISOIRE (Q-K46) : tous les chiffres, les trois sortes et leur contenu.

**D612 · 06/12/2026 · Carte Planète : les repères de la maquette v4 passent dans le jeu** (Jonathan : « ajoute les nouveautés
de la maquette » ; conversation Code ; applique D595, D700, D701, D702) :
- **Formes et couleurs (D701)** : ta base = son image dans un rond cyan ; ta flotte = la photo du véhicule dans un rond cyan ;
  Métropole = carré blanc « M » ; Capitale = losange doré à étoile ; Superviseur = hexagone noir à tour blanche ; gisement = rond
  orange à pierre (plein une fois prospecté) ; caisses d'une mission, épave, conteneur, cristaux = rond orange en pointillés avec une
  caisse ; ruche = losange rose. Le triangle orangé de la mission et des points d'intérêt (D611) disparaît : le triangle est réservé au danger.
- **Où livrer** : une fois la marchandise en soute, la carte montre le lieu de livraison en rond vert coché (pas pendant la prise en main).
- **Taille selon le zoom (D702)**, en px pour K, K4, K42 : flotte 30, 44, 52 ; horde et base 30, 40, 48 ; Capitale 26, 32, 40 ;
  Métropole 20, 28, 34 ; caisses et points d'intérêt cachés en K, puis 24, 30 ; Superviseur 16, 24, 30 ; gisement 12 (un point), 24, 30 ;
  ruche seulement en K42, 26 ; colon 12, 22, 28.
- **Aucun repère n'en cache un autre (D702)** : les flottes gardent leur place, puis dans l'ordre ce que tu as choisi (ou ce que l'IA
  montre), la horde, ta base, Capitale et Métropoles, caisses et points d'intérêt, Superviseurs, gisements et ruches, colons. Celui qui
  en toucherait un plus important glisse de côté, relié à sa vraie place par un fil et un point. Une flotte arrêtée sur un lieu ne se
  pousse plus de côté : c'est le lieu qui glisse. Trois repères ou plus au même point font une **pile** avec leur nombre ; un clic
  ouvre la liste, on y choisit le repère.
- **Bases des autres colons (D700)** : rond gris ; l'anneau prend la couleur de ta ligue seulement pour les bases de ta ligue (le
  serveur ne dit que « de ta ligue » ou non). Filtres : « Ta ligue · <nom> » (si tu en as une) et « Autres colons · ligue inconnue » ;
  la fiche dit « Ligue : inconnue ».
- **Choisi (D595, D707)** : le symbole grandit un peu, liseré et halo cyan ; la horde garde un liseré rouge.
- Pas encore repris : les zones de danger animées et la nouvelle horde (D703 à D714, à valider), les chevrons de trajet prévu.
- PROVISOIRE : l'ordre de glissement (huit directions, jusqu'à trois écarts) et le seuil de la pile (4 px à l'écran).

**D613 · 06/12/2026 · Carte Planète : la nouvelle horde de la maquette v4 passe dans le jeu** (Jonathan : « tu peux poursuivre en
faisant les adaptations de la maquette » ; conversation Code ; applique D703, D706, D707, D720, validés en D721) :
- **Horde sauvage** : la tête de bête de profil fournie par Jonathan (`client/src/images/horde_tete.webp`, réduite à 96 px de large,
  5 Ko) dans le disque presque noir à pointes, liseré rouge et anneau fin, comme la planche « Dangers de la carte ». La tête reste droite
  et regarde vers où va la horde (retournée vers la droite). Elle « respire » (zoom léger en 1,9 s), arrêté si le système demande
  moins de mouvement. Tailles de D612 (30, 40, 48 px), tête à 92 % du disque. L'ancien anneau rouge autour de l'icône est retiré.
- **Choisie** : le liseré reste rouge, un halo cyan l'entoure (D707).
- **Sens de marche** : la pointe de l'anneau le donne. PROVISOIRE (Q-K47) : la horde du jeu ne bouge pas (elle est posée sur le
  chemin pendant la prise en main) ; sa pointe et sa tête visent ta base, qu'elle menace.
- Pas repris, faute de quoi le montrer dans le jeu :
  - les chevrons du trajet prévu (+10, +20, +30 min) : aucune horde du jeu ne se déplace ;
  - les zones de danger animées (tempête, cyclone, nuage magnétique, brouillard, fumées, incendie, explosion, coulée, inondation,
    éboulement, vers, aurore, point d'impact, radiation, pluie, neige, vent, séisme, balise de détresse) : le jeu n'a aucun de ces
    dangers, et leurs effets restent à décider (Q-K40, D721). Le séisme en ondes (D721) attend d'ailleurs sa validation.
- Vérifié dans le jeu local : horde posée près de Leonessa, vue en K4 et K42, tête tournée vers la base, pointe juste, halo cyan quand
  elle est choisie ; Leonessa remise comme avant.

**D614 · 06/12/2026 · Carte Planète : couleur de l'Essaim, tailles logiques ; ligues à la moitié du jeu** (Jonathan) :
- **Essaim** (« adapter sa couleur à la couleur de son nid ou rester sur du rouge ») : les deux. Les **ruches et nids** prennent la
  couleur de l'Essaim de leur planète (D161, D192) : Teide violet-framboise, Aliare sable et rouille, Celean glace bleutée. La
  **horde** reste rouge : c'est un danger (D701).
- **Tailles** (« une Métropole est beaucoup plus grosse que notre base, donc c'est notre point de référence ; une flotte et un
  Superviseur sont plus petits que notre base ; une horde est massive et peut avoir la taille d'une base ») — en px, K / K4 / K42 :
  ta base 30 / 40 / 48 (la référence) ; Métropole 40 / 46 / 64 ; Capitale 44 / 50 / 72 ; flotte 24 / 32 / 38 ; Superviseur
  18 / 26 / 32 ; horde 30 / 40 / 48 ; base d'un autre colon de la taille d'un Superviseur, 18 / 26 / 32. Remplace les tailles de D702
  pour ces repères. Retouche du même jour (Jonathan : « en K4 Capitale et Métropole sont beaucoup trop grosses, une colonie d'un
  autre joueur doit être de la taille d'un Superviseur ») : Métropole et Capitale ramenées de 54 et 60 à 46 et 50 px en K4.
  PROVISOIRE : les chiffres exacts.
- **Ligues** (« les joueurs commencent toujours sans ligue, c'est à la moitié du jeu qu'on choisit sa ligue ») : la Chambre de
  Commerce n'accepte une adhésion qu'avec le **Commandement au niveau 25** (la moitié du niveau 50). Avant, sa page le dit et le
  bouton reste éteint ; le moteur refuse (« Les ligues s'ouvrent plus tard »). PROVISOIRE (Q-K48) : le niveau 25 comme repère
  de la moitié du jeu.
- Séisme : validé (D722) ; il passe dans le jeu avec les autres dangers (D615).

**D615 · 06/12/2026 · Les dangers de la carte passent dans le jeu, avec leurs effets** (Jonathan : « je te laisse décider des
effets, tu me feras un compte rendu » ; « séisme est validé » ; dessins validés en D721 et D722) :
- **Dans le moteur** (`crates/moteur/src/dangers.rs`, `donnees/dangers.toml`) : 18 sortes de dangers. Ils naissent et s'éteignent
  tout seuls, tirés au sort toutes les 6 h (10 places, 60 % de chance chacune), à un endroit praticable. Ils sont les mêmes pour
  tous les colons de la planète, et rien n'est gardé dans l'état d'une base. Aucun pendant la prise en main.
- **Effets** (PROVISOIRE, Q-K40), calculés au départ du trajet avec les dangers présents à ce moment-là :
  - **infranchissables** (la route les contourne, comme la horde) : cyclone, incendie, coulée, inondation, éboulement ;
  - **ralentissent** (vitesse perdue dedans, au sol / en vol) : tempête 30 / 50 %, pluie 15 / 10 %, neige 30 / 20 %,
    vent fort 10 / 30 %, nuage magnétique 10 / 20 %, séisme 20 % au sol, vers 20 % au sol ;
  - **abîment** (état perdu par chaque véhicule, appliqué à l'arrivée) : point d'impact 30 %, explosion 25 %,
    radiation 20 % au sol et 10 % en vol, vers 15 % au sol, séisme 10 % au sol ;
  - les vers et le séisme ne gênent pas ceux qui volent ;
  - **cachent** ce qu'ils couvrent sur la carte (sauf ta base, tes flottes, la horde, les dangers) : brouillard de guerre, fumées,
    nuage magnétique ;
  - **aurore boréale** : sans danger, un spectacle ;
  - un véhicule ne perd jamais plus de 90 % d'état à cause des dangers ; le Canal Radio raconte chaque danger traversé.
- **Sur la carte** : triangle au liseré rouge et pictogramme blanc (22, 34, 40 px en K, K4, K42, D702), zone animée dessous.
  - Les zones sont celles de la maquette, copiées telles quelles par `outils/dangers-dessins.mjs` (rien n'est redessiné,
    séisme en ondes compris).
  - Elles suivent le zoom (2 px par unité sur la planche) et ne se chargent que s'il y a un danger (317 Ko, 52 Ko compressés).
  - « Moins de mouvement » arrête aussi les animations SVG (D713).
  - Nouvelle couche « Dangers » dans les filtres.
  - Fiche du danger : famille, « Se dissipe dans », effet.
  - Le trajet proposé dit ce qu'il traverse (« Tempête : +12 min », « Vers : +4 min, −15 % d'état »).
- Pas fait : la balise de détresse (un signal, pas un danger : il faut d'abord les appels à l'aide) ; un danger qui apparaît en cours
  de route n'est pas pris en compte ; la flotte avance d'un pas régulier même quand une partie du trajet est ralentie (l'heure
  d'arrivée, elle, est juste) ; dangers seulement sur Teide (pas sur les planètes qu'on visite).
- Vérifié : tests du moteur (les mêmes dangers pour tous et qui passent, contournement, ralentissement, dégâts à l'arrivée et
  message radio) ; dans le jeu local, dangers en K, fiche, triangle et zone de fumées animée en K42.

**D616 · 06/12/2026 · Carte Planète : retour aux tailles de repères d'avant** (Jonathan : « reviens à la taille qu'on avait avant car
les réglages que je t'ai fait faire ne sont pas bons, gère les tailles toi-même ») :
- Les tailles de D614 (Métropole et Capitale plus grandes que la base, colons à la taille d'un Superviseur, flottes plus petites)
  sont abandonnées. On revient aux tailles de la maquette v4 (D702, déjà codées en D612), en px pour K / K4 / K42 : flotte 30 / 44 / 52 ;
  horde et base 30 / 40 / 48 ; Capitale 26 / 32 / 40 ; Métropole 20 / 28 / 34 ; Superviseur 16 / 24 / 30 ; gisement 12 / 24 / 30 ;
  colon 12 / 22 / 28 ; danger 22 / 34 / 40.
- Les tailles reviennent à la conversation Code : elle les retouche au besoin, en les notant ici.
- Le reste de D614 (couleur de l'Essaim par planète, ligues au Commandement 25) tient.

**D617 · 06/12/2026 · Carte Planète : la flotte en « F1 », jamais plus grosse que ta base** (Jonathan : « le buggy et toute autre flotte
ne doivent pas être plus gros que la base du joueur, et plutôt que mettre une illustration, la mention F1 pour flotte 1 serait plus adaptée ») :
- Sur la carte, une flotte est un rond cyan marqué « F1 », « F2 »… (son numéro), sans photo ni dessin du véhicule.
- Sa taille passe de 30 / 44 / 52 à 26 / 34 / 40 px en K / K4 / K42 : toujours plus petite que ta base (30 / 40 / 48).
- La colonne de gauche garde ses vignettes de flottes (non demandé).

**D618 · 06/12/2026 · Carte Planète : ta base s'appelle « Base »** (Jonathan : « mets seulement Base comme nom sur la carte pour ma
base plutôt que Avant-poste de Leonessa ») : le repère de ta base et sa fiche sur la carte disent « Base ». Le nom complet reste
ailleurs (page de la base, visiophone).

**D619 · 06/12/2026 · Pages bâtiment : la mise en page de la maquette v4, lue de gauche à droite** (Jonathan : « fais les
mêmes mises en page que la maquette pour les pages des bâtiments de la base ; la lecture se fait de gauche à droite, au pire de haut
en bas ») :
- Comparées une à une aux planches v4 (1920 × 1080) : Fonderie, Centrale, Foreuse, Raffinerie, Façonneuse, Chantier, Fusionneur,
  Recycleur, Spatioport, Périmètre, Tour de drones et Entrepôt suivaient déjà la maquette (circuit entrée → machine → sortie).
- **Commandement** : les opérateurs deviennent des cartes côte à côte, comme la maquette : l'IA (« IA +9 CPU · opératrice »), puis
  une carte en pointillés « Place libre · humain ou androïde » par place, → « calcul » → le CPU de la base.
- **Quai** : la longue liste du haut vers le bas devient un circuit : à gauche, les objets de l'Entrepôt en cartes (3 par rangée,
  chacune avec son bouton Charger, − n + et Tout) → « charger » → à droite, la soute de la flotte (poids / maximum, Vider).
  La maquette ne montre que le cas « aucune flotte à quai » : le reste est PROVISOIRE, dans le même dessin que les autres circuits.
- Laissé tel quel (non demandé) : la colonne « Chargé » de l'Atelier du Chantier (la maquette met les modules à gauche, le jeu les
  garde en dessous) ; le bandeau « Prochaine action conseillée » et la ligne d'état de l'Entrepôt.

**D620 · 06/12/2026 · Pages bâtiment : les colonnes restent sur une ligne, même sur un écran plus étroit** (Jonathan : « en
1920 × 1080 les colonnes sont verticales alors que j'aimerais qu'elles soient horizontales ; essaie de gagner un peu de place pour tout
faire tenir sur une ligne, c'est plus facile à comprendre pour le joueur ») :
- La cause : les circuits (entrée → machine → sortie) passaient l'un sous l'autre dès que leur cadre faisait moins de 900 px. Avec le
  Canal Radio ouvert, ou l'affichage Windows agrandi (125 % : un écran 1920 × 1080 donne 1536 px de large), le centre fait ~770 px.
- Maintenant, ils ne passent l'un sous l'autre que sous **620 px** (téléphone, très petite fenêtre). Entre 620 et 900 px, on gagne de
  la place pour garder une seule ligne : flèches de 88 à 52 px, colonnes d'entrée et de sortie resserrées (140–170 px et 160–190 px),
  au Quai deux cartes d'objets par rangée et une soute de 200–240 px.
- Vérifié dans le jeu local en 1536 × 864 avec le Canal Radio ouvert : Fonderie, Raffinerie, Centre d'exploitation, Recycleur, Quai,
  Commandement, Fusionneur, Centrale. Au-dessus de 900 px, rien ne change.

**D621 · 06/12/2026 · Barre des bâtiments : les symboles seuls sur un petit écran** (Jonathan : « en petite résolution d'écran,
qu'on ne voie que les icônes de la barre de navigation des bâtiments, et qu'elles aient toutes la même largeur, ça ferait plus beau ;
sans le texte dessous ») :
- Quand la barre fait moins de 1 300 px de large (ex. écran 1280 × 800, ou 1536 px avec le Canal Radio ouvert), le nom sous chaque
  symbole disparaît ; les cases ont toutes la même largeur et remplissent la barre d'un bout à l'autre (53 px chacune en 1280).
- Le nom reste en info-bulle au survol et pour les lecteurs d'écran. Le trait entre les familles et le point d'alerte restent.
- Au-dessus de 1 300 px, rien ne change (symbole au-dessus du nom, D563–D566).

**D622 · 06/12/2026 · Onglet Niveau : les cartes restent lisibles sur un écran plus étroit** (suite de D620, « poursuis les
adaptations de la maquette ») : entre 620 et 900 px, les trois cartes « Aujourd'hui → Au niveau suivant → Sur la base » restent
côte à côte, mais chaque ligne met le libellé au-dessus et le chiffre dessous, à droite : plus de mots coupés un par un
(« Énergie / de / la / base »). Au-dessus de 900 px, la ligne reste comme la maquette (libellé à gauche, chiffre à droite).

**D623 · 06/12/2026 · Barre des bâtiments : elle reste en haut quand la page défile** (Jonathan : « que cette barre d'icônes
puisse descendre quand je défile vers le bas, afin de changer rapidement de page sans devoir remonter ; mets un effet de noir dégradé
à partir d'en dessous de la barre aussi ») :
- Sur les pages bâtiment, la barre des bâtiments reste collée en haut de la page quand on défile : un clic suffit pour changer de
  bâtiment, où qu'on soit dans la page.
- Elle a un fond noir (presque opaque), et sous elle un dégradé noir de 40 px : la page passe dessous en s'assombrissant.
- Valable sur grand et petit écran (avec ou sans les noms, D621).

**D624 · 06/12/2026 · Centrale : les onglets Combustible, Puissance et Outils au dessin de la maquette v4** (suite de « poursuis les
adaptations de la maquette ») :
- **Combustible** : en-tête « Combustible » avec le stock en badge (ex. 758 kg / 1,0 t) et « Réglages généraux › » à droite ; une
  jauge « Rempli » à une couleur par combustible, avec sa légende ; l'**ordre de priorité** en cartes numérotées 1 à 5, reliées par
  « puis », de gauche à droite (photo du combustible quand il y en a dans la Centrale) ; l'aide « La chaudière brûle le premier
  combustible de la liste qu'elle accepte. » au pied. Le stock de l'Entrepôt reste noté en vert (+… kg) à côté (en plus de la maquette).
- **Puissance** : « Énergie de la base » met la jauge à gauche (graduée : 0, la demande, la capacité, le maximum) et les quatre chiffres
  à droite (Produit, Consommé, Capacité, Réserve) ; dessous, côte à côte, « Qui consomme ? » toujours ouvert, en deux colonnes, et
  « Puissance » (turbines, pompes, combustible brûlé, autonomie, usure, état). Le bouton « Régler la puissance » reste (en plus de la
  maquette, qui règle depuis le visiophone) sous les chiffres.
- **Outils** : une carte par emplacement (« + Poser un outil · emplacement 1 »), au lieu d'une ligne.
- Sous 640–700 px de large, ces parties passent l'une sous l'autre.

**D625 · 06/12/2026 · Plan de la Base : deux rangées de deux cadres, comme la maquette v4** (suite de « poursuis les adaptations
de la maquette ») : la page de la base passe de blocs empilés à deux rangées lues de gauche à droite : l'anneau d'état et ses trois
jauges | les chiffres clés (Énergie, CPU, Robots au travail, Entrepôt, Minerai brut, 3 par ligne) ; puis « À faire » | « Recharges en
cours ». Chaque partie a son cadre. Sous 700 px de large, les cadres passent l'un sous l'autre. Le titre de la page ne change pas.

**D626 · 06/12/2026 · Pas de vente directe ; la Chambre de Commerce à la Capitale ; l'Entrepôt en cartes ; le Quai à sélection**
(Jonathan : « la chambre du commerce sera à la Capitale. Tu peux enlever les informations au-dessus et en dessous des flèches. On ne
peut pas vendre directement à Sellr, il faut soit passer commande à la Métropole, soit charger son minerai ou ce qu'on veut vendre
dans la soute d'une flotte et aller à la Métropole vendre. Fais les modifs dans l'Entrepôt, et présente ça en items, pas en tableau.
Dans le Quai, des boutons dépassent de leur cadre ; ajoute des filtres et un système pour sélectionner ce qu'on veut transférer. Il
faut que le véhicule soit à la base pour transférer des choses dedans, et que son niveau le permette. ») :
- **Vente** : plus aucun bouton de vente dans la base. Vendre se fait à la Métropole : par commande, ou en y amenant la marchandise
  dans la soute d'une flotte.
- **Chambre de Commerce** (les ligues) : elle n'est plus dans les rues des Métropoles ; on l'ouvre depuis la fiche de la **Capitale**,
  sur la carte de la Planète (bouton « Chambre de Commerce »).
- **Flèches des circuits** : plus rien écrit au-dessus ni au-dessous (ex. « +9 CPU » et « calcul » au Commandement).
- **Entrepôt** : les objets en **cartes** (photo, nom, quantité, valeur chez l'acheteur), avec les filtres ; un clic ouvre la fiche.
  Le tableau, les cases à cocher et « Vendre la sélection » sont retirés.
- **Quai** : à gauche, les filtres et les objets en cartes ; un clic coche ou décoche (par défaut, ce qui tient dans la place
  restante). À droite, la soute : ce qu'elle contient, puis « À transférer » avec − / + pour chaque objet, le poids choisi et la place
  restante, et « Transférer dans la soute ». Seules les flottes **à la base** sont proposées, et la place vient du niveau de la soute.
  Les boutons restent dans leur cadre.

**D627 · 06/12/2026 · Les bâtiments travaillent en lignes ; deux hangars ; le bouclier dôme ; une seule taille de case** (Jonathan :
« le chantier ne crafte pas directement, le chantier permet d'installer une ligne d'un équipement, et cet équipement, par exemple une
presse, peut crafter ; il existe différents équipements qui peuvent faire autre chose. Le fusionneur fonctionne comme la façonneuse :
tu choisis le plan pour ta ligne, puis tu as ton entrée de matière, le plan, puis ce qui sort dans le stockage. Le recycleur a
plusieurs lignes possibles aussi. Le Spatioport va contenir aussi les véhicules, donc un hangar pour les véhicules air, un pour les
véhicules sol. Le Périmètre a une ligne pour les tourelles et une ligne pour activer le bouclier dôme, qui peut être activé ou
désactivé, il consomme énormément. » et « toutes les items de stockage doivent avoir la même taille et forme ») :
- **Cases d'objets** : une seule taille (124 × 128 px, photo de 70 px) pour l'Entrepôt, le Quai, le Stockage des bâtiments, les
  robots du Centre minier, les tourelles, les hangars et les équipements du Chantier. Les robots n'ont plus une case plus large.
- **Chantier** : il ne fabrique plus lui-même. Chaque emplacement d'équipement (1, +1 tous les 5 niveaux, D572) est une **ligne**
  (« Ligne 1 · Presse »). Une ligne vide montre « Installer un équipement » (il se pose depuis l'inventaire, en bas). Une ligne qui a
  une presse montre le circuit de fabrication (ce qui est chargé → le plan → son stockage). La ligne suivante est annoncée avec son
  niveau. PROVISOIRE : le moteur ne garde qu'un plan pour le Chantier, donc une seule presse travaille (Q-PROD7).
- **Fusionneur** : la ligne a un **plan** choisi : une famille (Pompe, Chaudière, Turbine, ROBX, Baie de calcul, Androïde) et une
  génération de départ (ex. « Gen I → Gen III »). Elle se lit : les 10 cases à remplir → le plan (« Fusionner ») → son stockage
  (« Vider vers l'Entrepôt »). PROVISOIRE : le plan choisi est gardé par le navigateur, pas par le moteur (Q-PROD8).
- **Recycleur** : « Ligne 1 · Scories » avec son état, et « Ligne 2 · s'ouvre au niveau 5 ». PROVISOIRE : une ligne de plus tous les
  5 niveaux ; le moteur ne fait tourner qu'une ligne (Q-PROD9).
- **Spatioport** : deux hangars côte à côte, **aérien** et **terrestre** ; chaque véhicule va dans le sien. PROVISOIRE : les deux se
  partagent les places du Spatioport (Q-PROD10).
- **Périmètre** : « Ligne 1 · Tourelles » et « Ligne 2 · Bouclier dôme », avec un interrupteur Allumer / Éteindre. Allumé, il
  consomme **30 MW** (une tourelle : 1 à 3 MW) et la base ne prend plus que **25 %** des dégâts d'une vague de l'Essaim. Si
  l'allumer dépasse ce que fournit la Centrale, la page le dit avant. Codé dans le moteur (action « bouclier », testé). PROVISOIRE
  (Q-PROD11). Visible après la prise en main.

**D628 · 06/12/2026 · Le plan du Fusionneur gardé par le jeu ; la Capitale ; le fil des quartiers reste en haut** (Jonathan : « non, le
plan utilisé est gardé par le jeu », « peux-tu ajouter la Capitale », « quand je suis dans un quartier de la Métropole, que l'en-tête de
navigation descende avec moi pour pouvoir repartir facilement en arrière ») :
- **Fusionneur** : le plan choisi est gardé par le jeu (moteur : action « choisir_plan_fusion », état « plan_fusion », testé), plus par
  le navigateur. Il est le même sur tous les appareils. Un plan impossible (génération trop haute, objet sans génération) est refusé.
  Remplace le choix provisoire de D627 (Q-PROD8 close).
- **Capitale** : une vignette « Capitale » sous « Métro » dans la colonne de gauche (après la prise en main) et l'adresse /capitale.
  La page suit D77 : un bandeau (« Capitale impériale · siège du gouvernement », photo de la Capitale), puis les **institutions** en
  vitrines : Chambre de Commerce (ouverte : les ligues, D626), Parlement, Décrets et registre, Chantiers planétaires, Effort de guerre
  (« Bientôt » : pas encore faits), Classements (ouvre le dossier, où est le classement, D540). Dans un service, un bandeau
  « ‹ Capitale » reste en haut. Sur la carte de la Planète, la fiche de la Capitale a le bouton « Entrer ».
- **Quartiers de la Métropole** : le fil « ‹ Port-Sélène · Quartier marchand · Zone industrielle · Promenade » reste collé en haut
  quand la page défile, avec un fond noir et un dégradé dessous (comme la barre des bâtiments, D623).

**D629 · 06/12/2026 · Le fil des quartiers sur toute la largeur ; la Capitale au dessin de la Métropole** (Jonathan : « il y a un
problème avec la barre qui reste collée en haut dans la Métropole, elle ne prend pas toute la page » ; « la Capitale doit être aussi
jolie que la Métropole ») :
- **Fil des quartiers** : il va d'un bord à l'autre de la page (jusqu'au visiophone), sur une seule ligne. Dans un quartier, la page ne
  garde plus de place vide à droite pour le visiophone, qui n'y est pas posé dessus : les vitrines s'élargissent.
- **Capitale** : même dessin que la rue d'une Métropole : la photo de la Capitale en grand décor, le titre géant (« Capitale », carré
  doré), sa phrase, ses chiffres (Institutions 6, Ouvertes 2), puis les six institutions en grandes cartes illustrées, liseré doré,
  « Entrer › » ou « Bientôt » (carte grisée). Images provisoires : celles déjà dans le jeu (Métropole, Capitale, Commandement,
  Atelier, Périmètre, Spatioport), à remplacer.

**D630 · 06/12/2026 · Vendre la soute d'une flotte arrêtée dans une Métropole** (essai de la vente demandé par Jonathan ; suit D626) :
- Une flotte arrêtée dans une Métropole de Teide peut vendre sa soute à l'acheteur de cette ville (à Port-Sélène : Sellr), sans
  passer par le Quai ni attendre un cargo. Avant, seule une flotte en escale sur une autre planète pouvait vendre (D600).
- Le prix est celui du rachat de l'acheteur, multiplié par le cours du jour de la ville ; la taxe de la ville est retirée. Le
  carburant reste dans la soute (il sert au retour). Ce que l'acheteur ne rachète pas reste aussi dans la soute.
- Dans la boutique de l'acheteur, un bloc « {flotte} est ici · sa soute » liste ce qui sera vendu et le gain net, avec un bouton
  « Vendre la soute ». Moteur : action « vendre_escale » élargie, testée (`la_soute_se_vend_en_metropole`).
- Essai dans le jeu local : Buggy chargé de 210 kg d'hématite au Quai, envoyé à Port-Sélène (12 min), soute vendue à Sellr :
  50 TX brut, 40 TX net, solde 161 → 201 TX ; le Buggy est rentré. Corrigé au passage : une page cachée (onglet en arrière-plan)
  ne montrait le résultat d'une action qu'au rechargement ; la réponse du serveur s'affiche maintenant tout de suite.
- Chaque ligne de la soute montre le gain net (taxe déduite), comme le bouton.

**D631 · 06/12/2026 · La Cartographie de Charly : une trouvaille fatigue, privée 5 minutes, publique ensuite, 1 heure en
tout** (Jonathan : « elle a un rayon de détection et quand elle se déplace d'un point A à un point B, elle a des chances de faire
apparaître des choses ; on n'a plus qu'à envoyer une flotte rapide pour récupérer. À chaque fois qu'elle détecte un gisement sa
fatigue augmente ; les gisements doivent être adaptés selon son niveau de développement ; un gisement qu'elle fait apparaître est
privé, seul le joueur le voit, au bout de 5 minutes il tombe dans le domaine public, après une heure il disparaît ») ; remplace
une partie de D609 et D611 :
- **Comment** : Charly au poste de navigation d'un véhicule (terrestre ou aérien), cartographie allumée. En route, tous les
  20 km, 35 chances sur 100 de repérer quelque chose à moins de 4,7 km du chemin (son rayon). Rien de changé pour les gisements de
  la Foreuse qu'elle prospecte au passage (D555).
- **Fatigue** : elle ne s'use plus en roulant ; **chaque trouvaille lui coûte 20 points de forme** (5 trouvailles au plus en
  pleine forme). À 0 %, elle ne trouve plus rien ; elle se repose à la base (25 points par heure, D609).
- **Contenu adapté au niveau** : la quantité grossit avec le niveau du Commandement (× 1 + 0,5 × niveau), et les objets à
  génération montent d'un cran tous les 5 niveaux (pompe 1 → pompe 2 au niveau 5). Le contenu est fixé quand elle le repère.
- **Privé, puis public** : pendant **5 minutes**, seul le joueur le voit ; ensuite **tous les colons de la planète** le voient
  sur leur carte (« Repéré par Charly · Avant-poste de … »), et le premier qui arrête une flotte dessus le récupère (« Récupérer
  en soute (repéré par …) »). Il disparaît **1 heure** après avoir été repéré. La fiche le dit : « Visible : par toi seul,
  encore 3:12 » puis « par tous les colons de Teide », et « Expire dans ».
- **Le bon duo** : Charly repère, une flotte rapide récupère ; au sol, le Buggy avec Graham (+10,7 % de vitesse) va plus vite
  qu'un véhicule aérien, mais il subit la carte (détours, eau, Essaim).
- **Serveur** : la carte demande chaque minute les points publics des autres colons ; une récupération verrouille les deux
  bases ensemble, le premier arrivé l'emporte (« Trop tard : quelqu'un l'a déjà récupéré »).
- **Rappel (Jonathan)** : la Fonderie, la Façonneuse et le Fusionneur sont des bâtiments de la ligue Worker (déjà le cas dans le
  jeu). Le Chantier n'est pas la suite de la Façonneuse : il baisse le coût et l'attente des améliorations, mobilise les robots
  de la mine pour réparer la colonie après une attaque (équipe de maintenance), et installe des équipements de chantier qui
  fabriquent des plans précis (D572, D627 : déjà le cas dans le jeu).
- PROVISOIRE (Q-K46) : tous les chiffres.

**D632 · 06/12/2026 · Les saisons de Teide changent chaque semaine** (Jonathan : « les saisons des planètes doivent changer
toutes les semaines ») :
- **Rythme** : printemps, été, automne, hiver, une semaine chacune ; la saison change le **lundi à 0 h (temps universel)**.
  Repère PROVISOIRE (Q-K47) : la semaine du 30 novembre 2026 est l'été, celle du 7 décembre l'automne.
- **La carte change** : le fond, les tuiles fines K42 et la **grille de passage** sont ceux de la saison (cartes v3 de la
  conversation Cartes, sans marée). L'eau monte ou gèle, des marais et des fourrés s'ouvrent ou se ferment : un trajet au sol
  ne prend pas le même chemin d'une semaine à l'autre. Les bases, les Métropoles et la Capitale restent reliées en toute saison
  (garanti par la conversation Cartes). Au printemps et en automne, l'eau recouvre quelques gisements (9 cas sur Teide) : on ne
  peut pas s'y arrêter cette semaine-là.
- **Trajets** : un trajet garde le chemin choisi au départ ; le suivant suit la carte de la nouvelle saison. Une flotte restée
  sur une case que la saison a noyée repart de la terre la plus proche, sans perte (PROVISOIRE, Q-K47).
- **Interface** : la barre de la carte affiche la saison et le temps avant la suivante (« Été · automne dans 7:22:36 ») ; le
  Canal Radio annonce chaque changement (NNN). Les autres planètes, visitées depuis l'Espace, restent en été pour l'instant.

**D633 · 06/12/2026 · La barre rapide des flottes, des trajets de deux minutes, le rayon de Charly** (Jonathan : « en bas, à la
place de "Buggy à l'arrêt", une barre rapide de sélection pour sélectionner mes flottes et pouvoir lancer des actions comme se
déplacer librement » ; « un joueur doit mettre en gros deux minutes pour rallier la Métropole d'où il est » ; « ajoute son
rayon de détection, ça doit apparaître autour d'elle, pas sur elle ») :
- **Barre rapide** (vue Surface) : une puce par flotte (« F1 Buggy », le compte à rebours si elle roule) ; un clic la choisit,
  un second clic centre la carte sur elle. À droite, ce que fait la flotte choisie et ses ordres : **Se déplacer** (le clic
  suivant sur la carte choisit la destination : une fiche « Point choisi » s'ouvre avec le trajet et « Envoyer »), **Rentrer**
  (vers la base, un clic) et **S'arrêter** en route. Pendant la prise en main, seul « S'arrêter » reste, comme avant.
- **Vitesse** : la carte de Teide fait désormais **53 km de large** (90 unités = 1 km, six fois moins qu'avant) ; le Buggy
  roule toujours à 131 km/h et rejoint Port-Sélène depuis la base en **2 minutes environ** (12 min 22 avant). La fatigue de
  pilotage de Graham passe à 60 points par heure de route (même fatigue par trajet qu'avant). Le rayon de Charly devient 1 km.
- **Rayon de Charly** : la carte dessine son **rayon de détection** autour de la flotte (cercle vert plein et qui pulse quand
  elle cartographie le trajet, pointillé quand elle attend à bord, compétence allumée). Ses trouvailles apparaissent **autour
  d'elle**, à une distance de 40 à 100 % de son rayon, dans une direction tirée au sort, **jamais sur elle ni sur son chemin** ;
  sur l'eau ou la roche, on essaie six directions, sinon rien n'est trouvé.
- **Repos de Charly** (rappel de Jonathan : « si Charly n'est pas complètement épuisée, elle doit pouvoir récupérer quand
  même ») : c'est déjà le cas, elle reprend 25 points par heure à la base quelle que soit sa forme (D609).

**D634 · 06/12/2026 · Les marées de Teide ; les saisons favorisent des catastrophes et des temps** (Jonathan : « ajoute les
marées ; elles doivent redessiner les déplacements possibles avec les buggys, afin d'ouvrir des routes et d'en fermer d'autres ;
elles changent aussi le comportement des hordes ; une marée dure plusieurs heures » ; « les saisons favorisent des catastrophes et
des météos ») :
- **Rythme** (PROVISOIRE, Q-K49) : un cycle de **12 h 25**, dont **6 h 12 de marée haute** ; il glisse d'environ une heure par
  jour, la mer n'est donc pas haute à la même heure d'un jour à l'autre. Repère : une marée haute commence le lundi 23/11/2026 à
  0 h (temps universel).
- **Les routes changent** : à marée haute, la carte, les tuiles fines K42 et la **grille de passage** sont celles « avec marée »
  de la conversation Cartes (une par saison). Des gués sont noyés, des bancs se découvrent ailleurs : sur Teide en été, environ
  4 500 cases se ferment et 4 200 s'ouvrent. Les bases, les Métropoles et la Capitale restent reliées à toute marée (vérifié par
  un test). Comme pour la saison, un trajet garde le chemin choisi au départ ; une flotte noyée repart de la terre la plus proche.
  Pendant la prise en main, la mer reste basse.
- **Les hordes** : l'Essaim ne traverse pas l'eau. Une vague contre la base (D607) qui arriverait à marée haute **attend la
  marée basse** : elle tombe au moment où la mer redescend.
- **Interface** : à côté de la saison, la barre de la carte affiche « Marée haute · descend dans 3:12:40 » ou « Marée basse ·
  monte dans … » ; le Canal Radio (NNN) annonce chaque changement (une seule annonce après une longue absence).
- **Saisons et dangers** (PROVISOIRE, Q-K49) : le poids de chaque danger de la carte (D615) est multiplié selon la saison du
  moment : la **neige** ×5 en hiver et jamais en été, l'**incendie** ×3 en été, l'**inondation** ×3 et la **pluie** ×2,5 au
  printemps, le **brouillard** ×2,5 et le **vent** ×2,5 en automne, l'**aurore** ×3 en hiver, etc. (`donnees/dangers.toml`,
  ligne `saisons` de chaque sorte).

**D635 · 06/12/2026 · Les images de la base, de F1 et des cristaux sur la carte** (Jonathan : « remplace ma base cercle compris,
par cette image, et utilise ce spritesheet pour animer la flotte F1, et utilise l'autre image pour les ressources sur la carte » ;
« grossis-la et mets le nom avec un contour noir et sans fond » ; « la bonne taille en K42, mais elle grossit trop en K4 et elle
est énorme en K ») :
- **La base** : l'image de la station de Jonathan remplace le repère rond (anneau compris). Sa largeur suit le zoom :
  **33 px en K, 68 px en K4, 144 px en K42**. Le nom « Base » est posé dessous, en blanc **cerné de noir, sans fond**.
- **F1** : la flotte F1 est dessinée avec la planche d'images de Jonathan (16 directions, ombre à part) ; elle se tourne vers
  sa destination, plane doucement, et la flotte menée porte une ellipse cyan. Les autres flottes gardent leur repère rond.
- **Les gisements** : un cristal de l'image de Jonathan (6 couleurs × 3 tailles) remplace leur symbole ; la taille suit le zoom,
  un gisement pas encore acquis est terne. Couleur par roche (PROVISOIRE, Q-K50) : blanc pour le platine, la bauxite, la
  pegmatite et l'argent ; or pour l'or et les sulfures ; rouge pour l'hématite, la chalcopyrite, la cuprite, la téidite et les
  cristaux ; noir pour le charbon, le titane, le carbone et la ferrite ; glace pour le lithium et les diamants ; vert pour
  l'uranium et les terres rares.

**D636 · 06/12/2026 · Les événements publics de la planète : épaves, pluie de météorites, détresse, nid de l'Essaim** (Jonathan :
« des épaves publiques de temps en temps, annoncées comme un crash ou une attaque de l'Essaim, avec les coordonnées » ; « pluie de
météorites : du minerai raffiné éparpillé sur une grande zone » ; « un nid à détruire avant l'éclosion » ; « détresse : ramener les
survivants à la Métropole ») :
- **Les mêmes pour tous** : les événements naissent tout seuls, par périodes de **3 h** ; chaque sorte a sa chance d'arriver à
  chaque période (tirage fixe, donc identique pour tous les colons de la planète). Ils ne tombent que sur une **terre reliée aux
  Métropoles** par la route, à marée haute comme à marée basse et sur les deux saisons qu'ils traversent.
- **Le Canal Radio les annonce** (NNN) avec leurs coordonnées ; sur la carte, chacun est un repère avec sa fiche (contenu,
  « Visible : public », « Expire dans … » ou « Éclosion dans … »). Rien pendant la prise en main.
- **Premier arrivé, premier servi** : une flotte arrêtée dessus reçoit l'ordre « Ramasser » ; le serveur note qui l'a pris
  (table `butins_pris`) et le repère disparaît pour tous les autres.
- **Les sortes** (PROVISOIRE, Q-K50) :
  - **crash** d'un cargo (55 %, 2 h) : ferraille, plaques, fil de cuivre ;
  - **attaque de l'Essaim** contre un convoi (30 %, 2 h) : ferraille, plaques, carburant ; annonce en rouge ;
  - **pluie de météorites** (15 %, 3 h) : 12 morceaux sur 5 km autour du point d'impact, chacun 30 kg d'un minerai raffiné
    (ferrite, cuprite ou téidite) ;
  - **détresse** (20 %, 4 h) : 4 survivants à embarquer (80 kg chacun) ; une flotte arrêtée dans une Métropole reçoit
    « Déposer les survivants » et la ville paie **120 TX par survivant** ; « Décharger » à la base les laisse à bord ;
  - **nid de l'Essaim** (20 %, 6 h avant l'éclosion) : seule une **flotte armée** le détruit (« Détruire le nid · +200 TX ») ;
    sa biomasse se ramasse. Ce qui se passe à l'éclosion reste à décider (Q-K50).

**D637 · 06/12/2026 · F1 se déplace comme un drone ; le rond de détection est vu incliné** (Jonathan : « l'image que je t'ai
donnée pour représenter la flotte 1 est un sprite de drone, fais-le se comporter comme il devrait, car là il ne se déplace pas
comme un drone » ; « le rond de détection ne doit pas être un cercle droit, il doit être légèrement incliné à 45° pour être
plus cohérent ») :
- **Le vol** : F1 file **tout droit** vers sa destination, au plus court (la planète fait le tour), **par-dessus l'eau, le
  relief, la saison et la marée**. Elle ne contourne que la horde et ce qui arrête aussi ce qui vole (le **cyclone**, seul
  danger « infranchissable aussi en vol » pour l'instant). Les dangers qu'elle traverse lui font leurs effets « en vol » (D615).
  Une flotte de vaisseaux qui volent fait de même.
- **Comment** (PROVISOIRE, Q-K51) : le véhicule de F1 reste le Buggy de la prise en main, avec la mention « survole » ; il
  n'en devient pas un vaisseau pour autant (pas de saut vers une autre planète, pas de combat aérien). Les marées et les routes
  (D634) ne gênent plus F1 ; elles gêneront les véhicules qui roulent (Maraudeur…).
- **Sur la carte** : le drone pivote en douceur vers son nouveau cap (un demi-tour par seconde) ; en route il **prend de la
  hauteur** (le corps monte, l'ombre s'écarte, pâlit et se floute) et oscille plus vite ; à l'arrêt il se pose presque.
- **Le rond de détection** de Charly (D633) est dessiné **vu à 45°**, comme la station et le drone : une ellipse aplatie
  (hauteur = largeur × 0,71). Ce qu'elle repère reste dans un vrai cercle autour d'elle, jamais sur son chemin (même tout droit).

**D638 · 06/12/2026 · Le camp de marché noir** (concept de Jonathan du 06/12 : « un marché noir temporaire s'installe
quelque part sur la carte ; on ne le détecte qu'en passant près de lui avec un vaisseau ; on ne commerce avec lui qu'avec le
vaisseau sur place ; le découvrir est une quête secondaire ; on y achète des équipements prohibés par le régime, on y fait de
bonnes affaires ; on peut le signaler à la Capitale contre une récompense ; la Capitale envoie alors une flotte visible : il
faut déguerpir, sinon amende ; on peut garder le secret pour en profiter, mais le camp est temporaire ») :
- **Le camp** : il peut s'installer une fois toutes les **12 h** (70 % de chances) et reste **6 h**, au même endroit pour
  tous les colons de la planète, sur une terre reliée aux Métropoles (PROVISOIRE, Q-K52).
- **La découverte** : une flotte qui passe à moins de **2 km** du camp (en route ou arrêtée) le découvre ; le Canal Radio le
  note avec ses coordonnées (« Toi seul le sais : profites-en, ou dénonce-le à la Capitale »). Le camp apparaît alors sur la
  carte, pour ce colon seulement (« Visible : toi seul (secret) », « Lève le camp dans … »).
- **Le commerce** : seulement avec une flotte arrêtée dessus, **sans taxe**, un lot à la fois (100 kg en vrac, sinon 1).
  Interdits par le régime : le **poste de combat** (aucune enseigne ne le vend), l'**aliarium** et le **céléanium**
  (contrebande, D601). Bonnes affaires, environ un tiers moins cher : carburant, androïde, robot minier.
- **Dénoncer** : depuis la fiche du camp, « Dénoncer à la Capitale · +150 TX ». Le premier qui dénonce touche la prime
  (le serveur le retient) ; ensuite personne ne peut plus le dénoncer. La **flotte de la Capitale** part aussitôt, visible de
  tous sur la carte (losange or et rouge « Forces de l'ordre »), et arrive au camp en **20 min**. Chaque flotte encore au
  camp à son arrivée coûte **400 TX d'amende** à son colon ; le camp est alors fermé. La fiche le dit : « déguerpis avant
  l'arrivée des forces de l'ordre ».
- Reste à faire avec les inspections de la Capitale (contrebande à bord) et l'Avis de Recherche : un colon pris avec des
  articles interdits.

**D639 · 06/12/2026 · Un nid de l'Essaim qui éclot** (suite de D636 : « un nid à détruire avant l'éclosion ») :
- Si personne ne le détruit à temps, le nid **éclot** : le Canal Radio l'annonce à tous. Les bases à moins de **15 km**
  voient la **vague de l'Essaim** (D607) arriver **30 min après l'éclosion** au plus tard (après la marée basse, D634) ;
  l'annonce les prévient (« vague imminente, prépare tes défenses »). PROVISOIRE (Q-K50).
- Le serveur sait quels nids ont été détruits ; il applique l'éclosion à la prochaine action du colon.

**D640 · 06/12/2026 · Les inspections de la Capitale ; les déchets jetés dans la nature** (Jonathan : « inspections de la
Capitale (contrebande, déchets jetés dans la nature = haut fait / badge) ») :
- **Inspection** : une flotte qui arrive dans une Métropole ou à la Capitale est fouillée **35 fois sur 100** (même tirage à
  chaque calcul). Les articles **interdits** (ceux du marché noir, D638 : poste de combat, aliarium, céléanium) sont **saisis**
  dans la soute et le colon paie **250 TX d'amende** ; sinon « rien à signaler ». Le Canal Radio le raconte. Une flotte de
  furtifs passe toujours. Pas d'inspection pendant la prise en main.
- **Déchets** : une flotte arrêtée **loin de la base et des villes** peut « Jeter les déchets dans la nature » (scories,
  ferraille) : la soute se libère, et le colon obtient le haut fait **Pollueur** (D641).
- Chiffres PROVISOIRES (Q-K53).

**D641 · 06/12/2026 · Les hauts faits (badges)** (Jonathan : « badges = hauts faits illustrés par des images drôles ou
troll, aussi donnés par l'équipe d'animation ») :
- Un haut fait s'obtient **une fois** ; le Canal Radio l'annonce ; le **dossier** (section Badges) les liste, du plus récent
  au plus ancien, avec leur nom, leur texte et la date. Leurs **images viendront de Jonathan** : en attendant, nom et texte.
- Pour l'instant (PROVISOIRE, Q-K53) : Pollueur (déchets jetés dans la nature), Contrebandier malchanceux (saisie à une
  inspection), La Balance (camp dénoncé), Flibustier (achat au marché noir), Fouineur (camp découvert), Pris la main dans le
  sac (amende au camp), Ferrailleur (épave publique ramassée), Exterminateur (nid détruit), Bon Samaritain (survivants
  ramenés) ; et deux que seule l'**équipe d'animation** décerne : Coup de cœur, Légende locale.
- **L'équipe d'animation** décerne un haut fait à un colon (par le nom de sa base) avec la clé `ANIMATION_CLE` du serveur
  (adresse `POST /api/animation/haut-fait`). Sans clé configurée, l'adresse n'existe pas.

**D642 · 06/12/2026 · Le Tiki Bar : des cadeaux entre colons** (Jonathan : « les compagnies petit à petit » ; BIBLE §9.2 :
« Tiki Bar : divertissement, cadeaux à un autre joueur (badge rose « fleurs », chaton, alcool, poupée maudite) ») :
- Première compagnie ajoutée de la liste de la BIBLE : une enseigne de la **Promenade**, dans chaque Métropole, ouverte en jeu
  libre. On y choisit un **colon de la planète** puis un cadeau : **badge rose « fleurs »** (40 TX), **chaton** (120 TX),
  **alcool** (80 TX), **poupée maudite** (200 TX) — prix PROVISOIRES (Q-K54).
- L'expéditeur paie ; le destinataire le reçoit dans son **dossier** (section Badges, « Cadeaux reçus » : combien de chaque,
  et le dernier à en avoir offert) ; le Canal Radio prévient l'un et l'autre. Pas de cadeau à soi-même.
- Images des cadeaux à fournir par Jonathan. Compagnies suivantes de la BIBLE, une à une : LePlein (abonnement), Comptoir,
  Centre de recyclage, Defense Steel, Open Security, CoyoTech.

**D643 · 06/12/2026 · Defense Steel : les lasers du Périmètre** (conversation Code, en autonomie ; BIBLE §9.2 : « Defense Steel :
lasers pour le Périmètre ») :
- Nouvelle enseigne du **quartier industriel**, orange militaire (D72). Elle vend les **Tourelles Gen I à V** (800, 1 600, 3 200,
  6 400 et 12 800 TX ; rachat à 40 %), livrées par cargo comme les autres achats, puis posées au Périmètre depuis l'Entrepôt.
- Puissance au combat : 15 × (1 + génération), soit 30 à 90 (la règle de combat existait déjà) ; consommation 3 MW (déjà dans la
  Centrale). Poids 180 à 300 kg. Image : celle de la tourelle d'origine, en attendant mieux.
- L'équipement de combat des véhicules n'accepte toujours que la tourelle d'origine.
- PROVISOIRE (Q-K55) : prix, poids, puissance.

**D644 · 06/12/2026 · LePlein : l'abonnement « plein automatique »** (conversation Code, en autonomie ; BIBLE §9.2 : « LePlein :
vente de carburant + abonnement (plein automatique) ») :
- À LePlein (Promenade), en jeu libre, une carte **Abonnement · plein automatique** au-dessus des combustibles : **120 TX pour
  7 jours** (le prolonger ajoute 7 jours à la fin), et un choix **« Combustible du plein »** (charbon, carburant, ou aucun).
- Tant que l'abonnement court et qu'un combustible est choisi, LePlein regarde la Centrale **toutes les heures**, absence comprise :
  sous **25 %** de sa capacité, il commande de quoi la **remplir** (ou ce que les TX permettent). Le cargo occupe un Quai et
  arrive avec le délai habituel de la Métropole favorite ; **pas de frais de livraison** ; le combustible et la taxe de
  l'Imperium sont payés à la commande. Une seule livraison de LePlein à la fois. Le Canal Radio note chaque plein.
- Rien ne se commande si tous les Quais sont pris ou si les TX manquent ; on réessaie l'heure suivante.
- PROVISOIRE (Q-K56) : prix, durée, seuil.

**D645 · 06/12/2026 · Le Comptoir : des objets à prix fixe entre colons** (conversation Code, en autonomie ; BIBLE §8.4 :
« achat / vente à prix fixe entre joueurs (annonces, 1 TX minimum ; l'article quitte la soute dès la mise en vente) ») :
- Nouvelle enseigne du **quartier marchand** (maquette Métropole : « Équipements à prix fixe entre colons »), ouverte en jeu libre.
- **Mettre en vente** : un objet de l'Entrepôt, une quantité (entière, sauf le vrac), un **prix total** d'au moins 1 TX. L'objet
  **quitte l'Entrepôt aussitôt**. 20 annonces au plus par colon. On peut **retirer** son annonce : l'objet revient.
- **Acheter** : les annonces des autres colons de la planète, les plus récentes d'abord. Le premier qui paie l'emporte. L'acheteur
  paie à la commande et reçoit l'objet **par cargo** (un Quai occupé, le délai de sa Métropole favorite). Le vendeur touche le prix
  **moins la taxe de l'Imperium** (20 %) ; le Canal Radio le prévient.
- Les annonces sont gardées par le serveur (table `comptoir_annonces`) ; recommencer sa base efface les siennes.
- Pas encore : offres d'échange, boutiques Worker et Trader (BIBLE §8.4). PROVISOIRE (Q-K57).

**D646 · 06/12/2026 · Le Centre de recyclage : l'occasion** (conversation Code, en autonomie ; BIBLE §8.4 : « rachète vieux
vaisseaux et robots usés, paiement immédiat, collecte gratuite ; le stock d'occasion dépend de ce que les joueurs ont vendu ») :
- Nouvelle enseigne du **quartier industriel** (vert recyclage), ouverte en jeu libre. À ne pas confondre avec le **Recycleur** de la base.
- **Céder au Centre** : vaisseaux, véhicules, robots, équipements, baies, défense, machines, modules de l'Entrepôt (pas le vrac),
  un par un, rachetés à **30 % du prix neuf** (le plus haut des enseignes), moins la taxe de l'Imperium ; **payé tout de suite**,
  sans cargo (collecte gratuite).
- **D'occasion** : ce que les colons de la planète ont cédé forme un **stock commun** (table serveur `recyclage_stock`), revendu à
  **60 % du prix neuf**, livré par cargo (un Quai occupé). Le premier qui achète la dernière unité l'emporte.
- PROVISOIRE (Q-K58) : les deux pourcentages et la liste des catégories (`donnees/recyclage.toml`).

**D647 · 06/12/2026 · Open Security : des gardes pour un temps** (conversation Code, en autonomie ; BIBLE §9.2 : « Open Security :
contrats de défense temporaire ») :
- Nouvelle enseigne du **quartier industriel**, cyan sur marine (D72), ouverte en jeu libre. Trois contrats : **Patrouille**
  (2 gardes, 24 h, 300 TX), **Escouade** (3 gardes, 3 jours, 750 TX), **Garnison** (5 gardes, 7 jours, 2 000 TX).
- Pendant le contrat, quand une **vague de l'Essaim** arrive, les gardes tiennent le Périmètre **avec les tourelles** : ils tirent
  (puissance 45, comme une tourelle Gen II), encaissent comme elles et protègent la base ; ils apparaissent au rapport de combat
  (« Gardes Open Security »). Signer pendant un contrat en cours **prolonge** sa fin et garde le plus grand nombre de gardes.
- La page rappelle les gardes en poste, le temps qui reste et l'heure de la prochaine vague.
- PROVISOIRE (Q-K59) : prix, durées, nombre et force des gardes (`donnees/open_security.toml`).

**D648 · 06/12/2026 · CoyoTech : drones d'espionnage et d'exploration** (conversation Code, en autonomie ; BIBLE §9.2 et §11.1 :
« Drones (CoyoTech) pour estimer les défenses avant d'attaquer ») :
- Nouvelle enseigne du **quartier industriel**, violet « classifié » (D72). Elle vend deux drones (nouvelle catégorie d'objet
  « drone ») : **drone d'espionnage** (250 TX) et **drone d'exploration** (200 TX), livrés par cargo. Au-dessus du catalogue, un
  panneau **« Lancer un drone »** (on les lance là où on les achète, D568).
- **Espionnage** : on choisit un colon de la planète ; le drone rapporte ses **tourelles** (par génération), ses **gardes**
  Open Security, son **bouclier**, son nombre de **flottes** et une **puissance de défense estimée à ±15 %**. Les 10 derniers
  rapports restent affichés. La cible le **repère** avec 20 % de chances, plus 10 % par niveau de sa **Tour de drones** (90 % au
  plus) ; elle apprend alors d'où il venait (Canal Radio).
- **Exploration** : le drone trouve le **gisement inconnu le plus proche** de la base, comme si une flotte l'avait prospecté.
- La réservation de CoyoTech à la ligue Support (« Drones et radar · Catalogue CoyoTech ») n'est pas appliquée : aucune enseigne n'est
  encore réservée à une ligue. Images des drones à fournir.
- PROVISOIRE (Q-K60) : prix, chances de repérage, précision du rapport.

**D649 · 06/12/2026 · Le Parlement, première version** (conversation Code, en autonomie ; BIBLE §12.3, D23, D290 ; maquette
« Capitale · Parlement » ; Jonathan : « la politique en dernier ») :
- La carte **Parlement** de la Capitale s'ouvre en jeu libre, au dessin de la maquette : à gauche la **session** (cycle de 7 jours en
  barre J1…J7, phase et compte à rebours) puis les **lois** (titre, texte, option en vigueur, options en boutons avec leur part des
  voix, quorum ✓/✗, statut) ; à droite le **Trésor public** et les citoyens actifs.
- **Une session par semaine**, du lundi au dimanche (temps universel, comme les saisons, D632) : J1–J3 débat, **J4–J6 vote**
  (modifiable jusqu'à la clôture), J7 promulgation. **Quorum : 30 % des colons actifs** (ceux qui ont joué dans les 7 jours), au
  moins une voix ; sans quorum, ou à égalité en tête, la règle en vigueur reste.
- Trois lois, celles de la BIBLE qui ont déjà prise dans le jeu : **taxe sur l'exotique étranger** (0 à 30 % par 5, D290 : retirée
  du prix de rachat de l'exotique d'une autre planète dans les Métropoles de la planète) ; **compagnies ouvertes aux Traders
  étrangers** (oui par défaut : une flotte d'une autre planète, en escale, peut acheter aux compagnies ; non = refusé) ; **taxe sur
  leurs achats** (0, 4, 8, 12 %). Les taxes votées vont au **Trésor public** de la planète.
- Le serveur garde les votes, promulgue les sessions closes (à la première lecture ou action qui suit), tient le Trésor, et écrit
  les lois en vigueur de chaque planète dans la base avant chaque action.
- Pas encore (maquette) : propositions libres des colons, débat sur la fréquence, **ambassade** (élection de l'ambassadeur et du
  suppléant), **aides publiques**, historique du Trésor, registre des lois. PROVISOIRE (Q-K61).

**D650 · 06/12/2026 · L'Ambassade élue et les aides publiques** (RETIRÉE par D825 ; conversation Code, en autonomie ; BIBLE §12.3, D23 ; maquette
« Capitale · Parlement », colonne de droite) :
- La colonne de droite du **Parlement** montre l'**Ambassade de la planète** (les deux portraits, nom et rôle, le programme entre
  guillemets, la fin du mandat et la prochaine élection), les **aides publiques** (nom, ACTIVE / INACTIVE / SUSPENDUE, taux, plafond,
  à quoi elle sert) et le **Trésor public** (solde, barres des recettes et des versements des 7 derniers jours, totaux).
- **Élection** : un **binôme** se présente (le colon comme ambassadeur, un autre colon de la planète comme suppléant, choisi dans une
  liste, et un **programme** de 160 caractères au plus, sans retour à la ligne). **Mandat de 4 sessions** (4 semaines) ; l'élection a
  lieu pendant la **dernière session du mandat** : candidatures du J1 au J3 (modifiables), **vote du J4 au J6** (une voix par colon,
  modifiable), prise de fonction à la clôture. Le binôme **le plus voté** l'emporte ; à égalité, le premier inscrit ; sans aucune voix,
  personne n'est élu pour ce mandat et les aides restent comme elles étaient.
- **Aides publiques**, réglées par l'ambassadeur **ou** son suppléant en fonction (activation, taux, plafond, dans des bornes) :
  **aide à l'implantation** (une part du prix des améliorations de bâtiments, remboursée jusqu'au plafond **par colon, une fois pour
  toutes** : ce sont donc les premiers bâtiments ; taux 30 % au plus, plafond 5 000 TX au plus) ; **aide au transport local** (une part
  des **frais de livraison** des achats, plafond **par colon et par semaine** ; 50 % et 1 000 TX au plus). Le versement arrive tout de
  suite dans les TX du colon, avec un message au Canal Radio.
- Les aides sont **payées par le Trésor public** de la planète : il est débité de ce qui est versé ; **caisse vide = aides suspendues**
  (le versement s'arrête à ce que le Trésor a ; deux colons ne dépensent pas la même caisse). Une aide jamais réglée est inactive.
- Le serveur garde les candidatures, les votes, les élus par mandat, les réglages et les mouvements du Trésor ; il élit à la première
  lecture ou action qui suit la clôture. Les portraits sont provisoires (ceux de l'avatar, choisis d'après le nom, D550).
- Pas encore : la **Prime Raider** de la maquette (elle attend une loi et le métier de Raider), la modération locale de l'ambassadeur,
  le registre des anciens mandats. PROVISOIRE (Q-K62).

**D651 · 06/12/2026 · Les chantiers planétaires, première version : les radars des Superviseurs** (conversation Code, en autonomie ;
BIBLE §12.1, D23, D224 ; maquette « Capitale · Chantiers ») :
- La carte **Chantiers planétaires** de la Capitale s'ouvre en jeu libre, au dessin de la maquette : en haut **mon civisme** et mon
  **rang sur la planète** ; puis une carte par chantier (image, étiquette, « NIV n → n+1 », nom, à quoi il sert, effet actuel → suivant,
  jauges des **TX** et des **pièces** réunies, nombre de contributeurs, bouton **Contribuer**). Sous les jauges, deux cases : les TX et
  les pièces de l'Entrepôt à donner.
- Les colons d'une planète financent **ensemble** chaque niveau ; un don ne prend jamais plus que ce qui manque ; le niveau monte dès
  que les deux jauges sont pleines, pour **toute la planète**. Chaque don rapporte du **civisme** : 1 point par 100 TX (une pièce compte
  pour son prix de rachat chez Sellr). Le rang compte les colons de la planète qui ont plus de points.
- Premier chantier : les **radars des Superviseurs** (D224) ; ils relèvent la chance que les Superviseurs repèrent l'exotique d'une autre
  planète au retour d'une flotte (D601, Avis de Recherche) : 40 % sans radar, **+6 points par niveau**, 5 niveaux (70 % au bout).
  Niveaux : 20 000 TX + 200 fils de cuivre, 50 000 + 400, 100 000 + 700, 200 000 + 1 000, 400 000 + 1 500. La maquette demande des
  « Circuits », qui n'existent pas : du **fil de cuivre** en attendant. Image provisoire : la bannière du Périmètre.
- Le serveur tient l'avancement de chaque planète (verrouillé pendant un don) et les dons (civisme, contributeurs) ; il écrit
  l'avancement dans la base avant chaque action.
- Pas encore (maquette) : les autres chantiers (relais NNN blindé, stations de pompage, dômes anti-mucus, batteries orbitales, route
  express), car leurs effets n'existent pas encore dans le jeu ; les **lignes planétaires** (D222) ; le financement par le Trésor ; le
  badge et le classement de civisme dans l'onglet Classements. PROVISOIRE (Q-K63).

**D652 · 07/12/2026 · Les événements publics à ramasser suivent l'activité des colons** (Jonathan, relecture de Q-K50 : « le spawn
d'event publics à collecter (crash, détresse etc) doivent être indexés sur l'activité entreprise sur la vue surface des joueurs de la
planète ainsi que sur l'accomplissement des events publics en cours ») :
- Les événements **à ramasser** (épave d'un crash, détresse, conteneurs…) ne tombent plus à heure fixe : leur nombre suit
  l'**activité des colons dans la vue Surface** de la planète, et les **événements en cours** qui n'ont pas encore été faits freinent
  les nouveaux. Pas d'activité ou des événements qui traînent = peu d'apparitions ; beaucoup d'activité et tout ramassé = davantage.
- Ils apparaissent **dans des coins différents** de la carte, pour que **chaque colon** en ait un pas trop loin et pour **pousser
  les colons à se déplacer**.
- Remplace le tirage « toutes les 3 h » de D636 pour ces événements. Chiffres (mesure de l'activité, nombre d'apparitions) :
  PROVISOIRE (Q-K64).

**D653 · 07/12/2026 · Les événements planétaires une fois par jour réel** (Jonathan : « les events planétaires comme pluie de
météores, incendie, nouveau nid etc une fois par jour réel ») :
- Les grands événements de la planète (pluie de météorites, incendie, nouveau nid de l'Essaim…) arrivent **une fois par jour
  réel**, pour toute la planète. Remplace le tirage « toutes les 3 h » de D636 pour eux.

**D654 · 07/12/2026 · Les couvées de l'Essaim sont des bases qui grandissent** (Jonathan : « les couvées (nids de zerg) sont comme
des bases de joueurs, les anciennes sont très haut niveau avec de lourdes défenses et armées qui protègent, alors que les nouvelles
sont petites et peuvent être rasées en coopérant entre joueurs ») :
- Une **couvée** (nid de l'Essaim) vit comme une base de colon : elle **monte en niveau avec le temps**, avec ses défenses et une
  armée qui la protège. Une **jeune** couvée est petite et se rase **en coopérant** entre colons ; une **ancienne** est de très haut
  niveau, lourdement défendue.
- Sur la carte, un **symbole qui évolue** avec l'âge : **triangle → étoile à 4 branches → étoile à 5 branches → étoile à 6
  branches → tête de mort** pour les anciennes (idée de Jonathan, « tu vois l'idée » : à dessiner).
- Rejoint les ruches (D606, D608) et le nid qui éclot (D639) : un nid non détruit **devient une couvée**. Paliers, durées et
  forces : PROVISOIRE (Q-K65).

**D655 · 07/12/2026 · Le Buggy aura son dessin ; on crée des unités drones** (Jonathan, relecture de Q-K51 : « le buggy aura sa
propre animation et design, le design actuel n'était qu'un test et représentait une animation et design de drone. on va créer des
unités drones ») :
- Le dessin et le vol de F1 (D635, D637) sont ceux d'un **drone** : ils iront aux futures **unités drones** (nouveau type de
  véhicule : nom, soute, vitesse à poser).
- Le **Buggy** recevra **son propre dessin et sa propre animation** et redeviendra un véhicule au sol (routes, eau et marées
  le gênent). Q-K51 close.

**D656 · 07/12/2026 · Le camp de marché noir, deuxième version** (Jonathan, relecture de Q-K52) :
- Le camp ne s'installe **jamais près d'une Métropole ni de la Capitale**, et autant que possible **loin des Superviseurs**.
- **Dénoncer** rapporte aussi un **badge** (en plus de la prime).
- Les **forces de l'ordre arrivent en 10 min**. Elles **attaquent tous les vaisseaux de colons encore dans le camp** : ces flottes
  tombent **automatiquement à 0 %** et **perdent leur cargaison** (achetée ou possédée), sauf ce qui ne se perd jamais (les
  **humains**, les objets de **quête**, etc.). Ceux qui prennent l'amende reçoivent un **autre badge** et c'est **inscrit au
  casier** (D657).
- La **mobilisation des flottes** de la planète est évoquée **à demi-mot** au Canal Radio (un message qui laisse deviner, sans
  nommer le camp).
- Articles : l'aliarium, le céléanium et le carburant sont retenus ; les autres restent à trouver. On y ajoutera un **service très
  cher pour effacer son casier**.
- Sur la carte, une **illustration** prise en ligne sert d'image au camp, en attendant le modèle de Jonathan.
- Chiffres : PROVISOIRE (Q-K52).

**D657 · 07/12/2026 · Le casier ; les inspections se font à la base ; la police de Teide prend en chasse** (Jonathan, relecture
de Q-K53 : « les inspections pour déchets et contrebande sont sur la base du joueur pas sur ses flottes. un vaisseau qui rentre
sur Teide depuis une autre planète peut se faire courser par la police de Teide ») :
- Chaque colon a un **casier** : amendes, saisies et infractions y sont inscrites. Il compte pour créer une équipe (D667) ; un
  service très cher du marché noir l'efface (D656).
- Les **inspections** (déchets et contrebande) visent **la base du colon**, plus ses flottes en ville : remplace l'inspection à
  l'arrivée en ville de D640.
- Un vaisseau qui **revient d'une autre planète** peut être **pris en chasse par la police de Teide**. Ses vaisseaux **ne
  peuvent être ni interceptés ni attaqués**, mais on leur échappe en **rentrant à sa base avant d'être rattrapé**. Rattrapé :
  articles interdits **saisis**, **amende**, **inscription au casier**. Rejoint les Superviseurs et l'Avis de Recherche (D601).
- Chiffres (chance de poursuite, vitesse de la police, fréquence des inspections de base) : PROVISOIRE (Q-K66).

**D658 · 07/12/2026 · Les déchets : les jeter en cachette, ou payer pour les faire enlever** (Jonathan : « une mécanique de
gameplay qui nous permette de jeter dans la nature (charger flotte, partir un peu plus loin sur la carte et vider la soute) et un
moyen d'échapper au contrôle ») :
- **Jeter** : charger les déchets dans une flotte, partir un peu plus loin sur la carte, **vider la soute** (D640 garde ce geste).
- **Le contrôle** : le contrôleur part de l'**historique des ventes de minerai à Sellr** pour estimer la **quantité de déchets
  produite**. Il cherche ces déchets **dans le stock de la base**, puis les **factures d'enlèvement** (Centre de recyclage, D664).
  Ni déchets ni facture : **sanction** (amende, casier).
- Il faut aussi **un moyen d'échapper au contrôle** : à trouver (Q-K67).

**D659 · 07/12/2026 · Beaucoup de hauts faits, beaucoup décernés par l'équipe** (Jonathan : « il y aura de nombreux hauts faits
(badges) et de nombreux aussi décernés par l'équipe ») : la liste de D641 n'est qu'un début ; l'équipe d'animation en décernera
beaucoup (`ANIMATION_CLE`).

**D660 · 07/12/2026 · Les cadeaux du Tiki Bar restent symboliques** (Jonathan, relecture de Q-K54 : « tout ce qui est achetable au
Tiki Bar est juste symbolique d'un joueur à un autre, il faudra un cooldown ») :
- Aucun effet de jeu. Un **délai** empêche un colon de recevoir trop souvent **le même cadeau de la même personne**. Durée :
  PROVISOIRE (Q-K54).

**D661 · 07/12/2026 · Les générations ne creusent pas trop l'écart** (Jonathan, relecture de Q-K55 : « les tourelles ont une
puissance de P1 / P1,5 / P2, il ne faut pas trop creuser l'écart entre les différentes générations afin qu'un combat contre une
génération au-dessus puisse être comblé avec une quantité plus importante de vaisseaux de génération inférieure ») :
- La puissance monte **par demi-palier** d'une génération à la suivante (P1, P1,5, P2…) : **le nombre compense la génération**.
  Vaut pour les tourelles de Defense Steel et, par la même idée, pour les vaisseaux. Remplace les puissances 30 à 90 de D643.
  Gen IV et V : PROVISOIRE (Q-K55).

**D662 · 07/12/2026 · Les véhicules au sol s'arment comme les aériens** (Jonathan : « les véhicules terrestres fonctionnent comme
ceux aériens, on peut les équiper d'armement anti-aérien ou anti-sol ou anti-infanterie ») : trois familles d'armes pour les
véhicules au sol comme pour les vaisseaux : **anti-aérien**, **anti-sol**, **anti-infanterie** (suite de D150).

**D663 · 07/12/2026 · Le carburant fait aller plus vite ; LePlein suit les cours** (Jonathan, relecture de Q-K56) :
- **LePlein** : ses **prix fluctuent**, avec **frais de livraison** et **taxe**.
- **Les flottes consomment du carburant** pour un **déplacement beaucoup plus rapide** ; sans carburant, le vaisseau avance à
  **cadence normale**. La cadence normale est volontairement **un peu lente** (« un peu mou du genou ») pour donner envie d'acheter
  du carburant.
- Le but : que les **Traders** aient intérêt à acheter le carburant aux **Workers** et à le revendre **moins cher que la Métropole**
  (qui le vend à prix fixe).
- Chiffres (vitesse normale, gain avec carburant, consommation) : PROVISOIRE (Q-K68).

**D664 · 07/12/2026 · Comptoir et Centre de recyclage, deuxième version** (Jonathan, relecture de Q-K57 et Q-K58) :
- **Comptoir** : il doit faciliter les échanges sans **handicaper le Trader** : ouvert à tous, sans prise de tête, mais avec **frais
  de livraison** et **taxe**. Ne s'y vendent **ni les humains ni la contrebande** (c'est un marché surveillé).
- **Centre de recyclage** : c'est le service de la Métropole qui **enlève les déchets légalement** (il remet une **facture**, D658) ;
  on peut les **apporter soi-même** pour éviter les frais de livraison. On y **revend à prix cassé** les équipements de génération
  précédente dont on ne se sert plus, pour avoir l'argent **tout de suite** au lieu d'attendre un acheteur au Comptoir.

**D665 · 07/12/2026 · Open Security loue une flotte de soutien** (Jonathan, relecture de Q-K59) :
- On loue une flotte **plus ou moins grande** en **soutien sur sa base** pour une durée, quand on craint une attaque de **colons
  ennemis** ou de **l'Essaim**. Elle met un **délai à arriver**, s'**ajoute à la défense** de la base et **encaisse les coups** ;
  elle peut tomber à 0 % et elle s'en va.
- Première location : une **quête** ou un **badge**.

**D666 · 07/12/2026 · Chaque compagnie a un catalogue public et un catalogue par ligue** (Jonathan, relecture de Q-K60 :
« CoyoTech comme d'autres entreprises de la Métropole doit pouvoir fournir un catalogue public et un catalogue pour ligue privée ») :
- Les compagnies de la Métropole (CoyoTech et les autres) ont un **catalogue public** et un **catalogue réservé à une ligue**.
- Les drones de CoyoTech et le Parlement (Q-K61) restent en l'état : Jonathan ne sait pas encore où ils vont.

**D667 · 07/12/2026 · Le gouvernement bâtit les infrastructures ; on peut créer une équipe** (Jonathan, relecture de Q-K62 et
Q-K63) :
- **Le gouvernement** sert à lancer des **infrastructures planétaires** : **relier les Métropoles aux Superviseurs** (lignes
  planétaires, D222) pour faciliter la vente et baisser les coûts ; des **infrastructures énergétiques** de la Capitale qui vendent
  des **MW réguliers par abonnement** à la Capitale. D'autres idées de ce genre sont à trouver.
- **Créer une équipe** : on le demande au **service administratif de la Capitale**. Il faut **acheter un emplacement** sur la
  planète et avoir un **casier vierge** (D657) et des **points de réputation**. La **base de l'équipe** se gère **à plusieurs** ; le
  chef donne des **rôles** qui ouvrent des droits d'action.
- Chiffres et lien avec les Alliances (BIBLE §12.2) : Q-K69.

**D668 · 07/12/2026 · Une équipe, c'est l'Alliance** (Jonathan, Q-K69 : « c'est l'alliance de la bible qui peut prendre un
superviseur sur sa planète et attaquer les planètes ennemies pour contrôler les leurs ») : l'équipe de D667 est l'**Alliance** de la
BIBLE §12.2. Elle peut prendre un **Superviseur de sa planète** et **attaquer les planètes ennemies** pour contrôler les leurs.
Chiffres (emplacement, membres, réputation) : PROVISOIRE (Q-K69).

**D669 · 07/12/2026 · Gen IV et V des tourelles : P2,5 et P3** (Jonathan : « ok, on équilibrera par la suite au pire ») : la
puissance des tourelles Gen I à V suit P1, P1,5, P2, P2,5, P3 (D661). PROVISOIRE.

**D670 · 07/12/2026 · Échapper au contrôle des déchets** (Jonathan, Q-K67) :
- **Ne pas vendre son minerai** à une compagnie de la Métropole : le contrôleur (D658) ne peut alors pas estimer ce que le colon
  a produit.
- Acheter au **marché noir** un **reçu de déchets traités** ; il en existe **de plusieurs quantités**. Le contrôleur l'accepte
  comme une facture. Prix et quantités : PROVISOIRE (Q-K67).

**D671 · 07/12/2026 · La vitesse d'une flotte : état, carburant, surcharge** (Jonathan, Q-K68 : « une flotte avec un état à
100 % va à une cadence, exemple 120 km/h ; elle peut prendre du carburant dans son réservoir et si le joueur a décidé de
l'utiliser elle ira à 160 et consommera ce carburant ; quand elle n'en a plus elle tombe à 120 ; si son état baisse à cause de
dégâts reçus ou de surcharge sa vitesse diminue jusqu'à une certaine limite ; à 100 % de dégâts la flotte rentre à 90 ») :
- **Vitesse normale** à 100 % d'état (exemple 120 km/h) : elle doit **déjà suffire** pour ne pas ennuyer les nouveaux.
- **Réservoir** : la flotte emporte du carburant ; si le colon **choisit de l'utiliser**, elle va plus vite (exemple 160 km/h) et
  le consomme ; réservoir vide = retour à la vitesse normale.
- **Dégâts et surcharge** font baisser la vitesse jusqu'à un **plancher** (exemple : à 100 % de dégâts, elle rentre à 90 km/h).
  Le carburant **compense** intelligemment une surcharge ou des dégâts.
- Le **type de carburant** utilisable est **limité selon le niveau du vaisseau**.
- Remplace l'idée « un peu mou du genou » de D663 : la vitesse normale n'est pas punitive, le carburant est un bonus.
  Chiffres : PROVISOIRE (Q-K68).

**D672 · 07/12/2026 · La police de Teide : le frisson de temps en temps** (Jonathan, Q-K66 : « la police a un % de chance de se
lancer à la poursuite de ceux repérés par les Superviseurs, l'idéal est d'offrir juste le frisson de la course poursuite de temps
en temps ») : seule une flotte **repérée par les Superviseurs** (D601, D651) peut être poursuivie, et seulement **une fois sur
quelques-unes**. Précise D657. Chance : PROVISOIRE (Q-K66).

**D673 · 07/12/2026 · L'Avis de Recherche vise les pillards d'autres planètes** (Jonathan : « les avis de recherche sont des
primes mises sur la tête de joueurs ennemis d'autres planètes qui viennent effectuer des raids sur les bases de chez nous et
piller du minerai ou attaquer nos infrastructures / flottes ») :
- Un colon **d'une autre planète** qui **raide** une base de chez nous (pillage, attaque d'infrastructures ou de flottes) voit une
  **prime** mise sur sa tête. Elle pousse nos colons à **lui rendre la monnaie de sa pièce** : l'**intercepter**, ou à défaut
  **aller piller sa base** (prime moins importante).
- L'avis **diminue avec le temps**.
- **Corrige D601 et D602** : un colon repéré par les Superviseurs avec de l'exotique ne va plus à l'Avis de Recherche ; il risque
  la **police de Teide** (D672). La page de l'Avis de Recherche (D602) attend les raids entre planètes.

**D674 · 07/12/2026 · Le symbole d'une couvée suit son niveau** (Jonathan, Q-K65 : « les symboles doivent être indexés sur le
niveau de la couvée, la cadence de développement de la couvée je ne sais pas ») : le symbole (D654) dépend du **niveau** de la
couvée, pas de son âge en jours. La vitesse à laquelle elle monte de niveau : PROVISOIRE (Q-K65).

**D675 · 07/12/2026 · Premières corrections codées après la relecture** (conversation Code, suite de D656, D660, D661, D664) :
- **Camp de marché noir** : il ne s'installe jamais à moins de **8 km** d'une Métropole ou de la Capitale, et si possible pas à
  moins de **3 km** d'un Superviseur. Les forces de l'ordre arrivent en **10 min** ; chaque flotte encore au camp **tombe à 0 %**,
  rentre à la base, perd sa soute sauf ce qui ne se perd jamais (**humains, survivants, équipage** ; les objets de quête quand il y
  en aura) et paie l'amende. Le Canal Radio de **tous les colons** de la planète parle à demi-mot d'une **mobilisation** au départ
  des forces de l'ordre, sans dire où. Les badges existent déjà : « Balance » pour qui dénonce, « Main dans le sac » pour qui
  paie l'amende. Le casier et l'illustration du camp viendront ensuite.
- La même règle « ce qui ne se perd jamais » vaut pour une flotte vaincue par l'Essaim (D603).
- **Tiki Bar** : un colon ne reçoit pas deux fois le même cadeau de la même personne en moins de **24 h**.
- **Comptoir** : ni humains, ni équipage (Graham, Charly), ni contrebande (les articles interdits du marché noir), ni les stocks
  internes des bâtiments ; l’acheteur paie la **livraison** (la course
  de sa Métropole favorite, moins les frais de port de sa ligue : avantage Trader), remboursée en partie par l'aide au transport
  (D650).
- **Tourelles** : la règle 15 × (1 + génération) donne déjà **P1, P1,5, P2, P2,5, P3** de la Gen I à la Gen V : rien à changer.
- Chiffres PROVISOIRES (Q-K52, Q-K54).

**D676 · 07/12/2026 · Tout se montre en images** (Jonathan : « tu peux télécharger toute image pour illustrer les entreprises
et autres pour le jeu ; la liste des objets dans le Comptoir doit être avec leur illustration, il faut que ce soit toujours très
visuel pour préserver l'immersion et la facilité de compréhension du joueur ») :
- Le **Comptoir** choisit l'objet à vendre en **cartes illustrées** (image, nom, quantité), plus de liste déroulante ; ses annonces
  et le **Centre de recyclage** montrent l'image de chaque objet, ou son dessin au trait s'il n'en a pas, jamais une case vide.
- **47 images** prises sur Wikimedia Commons : les 21 minerais, les ressources raffinées, les pièces, les drones, les survivants,
  et le **camp de marché noir** (un feu de camp au fond d'un canyon rouge, la nuit), montré en médaillon sur la carte et en tête
  de sa fiche. Sources dans IMAGES.md. « Humain » et « carburant » gardent leur dessin (pas de portrait d'une personne réelle).
- Règle pour la suite : toute liste d'objets se montre en cartes avec l'image de l'objet.

**D677 · 07/12/2026 · Les événements suivent l'activité ; un événement planétaire par jour** (codé, suite de D652 et
D653) :
- **Événements à ramasser** (crash, convoi attaqué, détresse) : la planète a une période d'**une heure**. À la première lecture
  d'une période, le serveur fixe pour toute la planète combien il en naîtra : **un pour deux colons actifs** dans la dernière heure
  (au moins un), **moins ceux qui attendent encore** d'être ramassés, **six au plus**. Le nombre ne bouge plus ensuite : tous les
  colons voient les mêmes. La sorte est tirée selon des poids (crash 55, convoi 30, détresse 20).
- Chacun tombe dans un **secteur différent** de la carte (coupée en 3 × 2), pour que chaque colon en ait un pas trop loin et que
  les colons se déplacent.
- **Événements planétaires** (pluie de météorites, nouveau nid) : **un par jour réel**, l'un ou l'autre à parts égales. L'incendie
  et les autres catastrophes restent les dangers de la carte (D615), avec leur propre rythme.
- Table `activite_evenements` (migration 0011). PROVISOIRE (Q-K64).

**D678 · 07/12/2026 · Casier, inspection de la base, police de Teide, déchets** (codé, suite de D656, D657, D658, D664, D670, D672) :
- **Casier** (Dossier, en rouge) : chaque amende y est inscrite (camp, police, contrebande, déchets). Le **marché noir l'efface**,
  flotte arrêtée au camp : **5 000 TX**.
- **Inspection de la base** : une chance de **40 %** tous les **2 jours**. La contrebande de l'Entrepôt (articles prohibés) est
  saisie, amende de **250 TX**. Puis le **compte des déchets** : chaque kg vendu à un acheteur de **sa planète** laisse supposer
  **0,2 kg** de déchets (roche brute) ou **1 kg** (minerai raffiné, ressource) ; le contrôleur les cherche **à la base**, dans les
  **factures du Centre de recyclage** et dans les **reçus du marché noir** (déposés et rendus à l'inspection). Au-delà de
  **10 %** d'écart : **1 TX par kg** manquant, au moins **150 TX**. Ce qui reste en stock devra être justifié la fois suivante.
  L'ancienne inspection à l'arrivée en ville (D640) est retirée.
- **Police de Teide** : une flotte repérée par les Superviseurs au retour d'une autre planète est prise en chasse **35 fois sur
  100**. La police part de la Capitale **15 min** avant que la flotte se pose, à **1,5 unité/s** : si elle n'arrive pas à la base
  avant la flotte, elle est **semée** ; sinon la contrebande de la soute est saisie, **400 TX** d'amende, au casier. Le Canal
  Radio annonce la chasse et son issue. Le carburant (D679) aide à la semer.
- **Enlèvement des déchets** au Centre de recyclage : **0,1 TX par kg**, plus la course du camion pour ceux de l'Entrepôt ; sans
  course pour une flotte arrêtée en ville. La facture compte pour le contrôleur.
- **Reçus de déchets traités** (100, 500, 1 000 kg) vendus au camp de marché noir **6, 25 et 45 TX** : des papiers sans poids,
  illustrés d'un vieux reçu tamponné (Wikimedia Commons, domaine public).
- Tous ces chiffres : PROVISOIRE (Q-K66, Q-K67).

**D679 · 07/12/2026 · La vitesse d'une flotte : état, charge, carburant au choix** (codé, suite de D671) :
- **Vitesse normale** : celle des équipements à 100 % d'état (131 km/h pour un Buggy), inchangée.
- **Dégâts** : chaque véhicule perd jusqu'à 25 % (plancher 75 % : 131 → 98 km/h à 100 % de dégâts, à l'image de 120 → 90).
  **Charge** : une soute pleine coûte 15 % ; jamais sous le plancher. La flotte va au pas du plus lent.
- **Réservoir** : sur la fiche de la flotte, le colon choisit d'**utiliser le carburant** de la soute : **+33 %** (120 → 160),
  **0,5 kg par km** et par véhicule qui roule ou vole ; payé au départ, le reste **rendu** si la flotte s'arrête ou change de
  route ; réservoir vide en chemin, elle reprend sa vitesse. Le carburant multiplie la vitesse : il compense les dégâts et la
  charge. Basculer en route recalcule le trajet.
- **Type de carburant selon le niveau du véhicule** (somme des niveaux de ses équipements, soute comprise) : la règle est en
  place, avec pour l'instant un seul carburant (celui de LePlein, dès le niveau 1). Chiffres et liste : PROVISOIRE (Q-K68).

**D680 · 07/12/2026 · Les couvées de l'Essaim grandissent ; leur symbole suit leur niveau** (codé, suite de D654 et D674) :
- Une couvée (les ruches de la carte) a un **niveau de 1 à 5** ; elle en prend un tous les **2 jours** (palier_s) depuis sa
  naissance. **Détruite**, elle renaît **au niveau 1** à sa repousse (3 jours). À l'arrivée d'un colon, les couvées ont déjà un
  âge (selon leur rang sur la carte) : jeunes et anciennes se mêlent. Les bases d'avant voient l'horloge partir à leur prochain
  calcul.
- La **horde** d'une couvée et la **vague** qui en part suivent son niveau (nombre de base + par_niveau par niveau) ; le compte
  rendu d'un combat garde le niveau du moment.
- Sur la carte : **triangle** (1), **étoiles à 4, 5 et 6 branches** (2 à 4), **tête de mort** (5), aux couleurs de l'Essaim de la
  planète, sur un **médaillon sombre** pour se lire sur l'infestation (choix provisoire, à dessiner par l'équipe si besoin).
- Pas encore : la couvée **partagée** entre colons (chacun voit ses propres destructions, comme avant), le **rasage en coopération**,
  et le nid qui éclot (D639) qui **crée** une couvée. Cadence et forces : PROVISOIRE (Q-K65).

**D681 · 07/12/2026 · L'Avis de Recherche ne montre plus ses propres flottes** (codé, suite de D673) : une flotte repérée par les
Superviseurs au retour d'une autre planète n'est plus mise à l'Avis de Recherche ; elle risque la police de Teide (D678). La page
de l'Avis de Recherche explique les primes sur les pillards d'autres planètes et attend les raids entre planètes ; les anciens avis
d'une flotte restent visibles jusqu'à leur fin, marqués « ancien avis ». Le Saut prévient du risque de police, plus de l'avis.

**D682 · 07/12/2026 · Les couvées sont partagées : on les rase en coopérant** (codé, suite de D654 et D680) :
- Le serveur tient **une seule couvée par ruche** pour toute la planète : sa naissance (donc son niveau) et ce qui lui **reste de
  santé**. Chaque colon qui l'attaque **l'entame pour tous** : le combat suivant, d'un autre colon, part de la santé qui reste.
  Plusieurs petites flottes viennent ainsi à bout d'une couvée qu'aucune ne raserait seule.
- **Rasée** par un colon, elle l'est pour tous, jusqu'à sa repousse (jeune, pleine santé). Chaque coup n'est compté qu'une fois,
  même si la base le renvoie (tables `couvees` et `couvee_coups`, migration 0012).
- Une couvée **entamée** le dit dans sa fiche sur la carte et sur la page Combat de la flotte : « Déjà entamée par les colons de la
  planète : il lui reste N % de sa santé ».
- Un coup porté sur une couvée déjà entamée ailleurs entre-temps la laisse **debout, à peine** (1 % de santé) : seul un combat la
  rase. Les couvées existantes gardent l'âge que le premier colon leur voyait.

**D683 · 07/12/2026 · Un nid qui éclot devient une couvée** (codé, suite de D639 et D654) :
- Un nid de l'Essaim qui éclot **sans avoir été détruit** devient une **couvée** à l'endroit du nid, la même pour tous les colons
  de la planète. Elle naît au **niveau 1** à l'éclosion et grandit comme les ruches (D680) ; sa horde et ses vagues suivent son
  niveau. L'éclosion garde ses effets de D639 (Canal Radio, vague plus tôt pour les bases proches).
- On la voit sur la carte sous le nom « **Couvée née d'un nid · niveau N** », avec le même symbole que les ruches ; on l'attaque
  comme une ruche (fiche de la carte, page de la flotte). Le compte rendu du combat garde où elle était.
- **Rasée, elle ne repousse pas** : passé le temps de repousse des ruches (3 jours), elle disparaît de la carte. Les ruches de la
  carte, elles, repoussent toujours au niveau 1. PROVISOIRE (Q-K65).

**D684 · 07/12/2026 · Aliare et Celean s'ouvrent aux nouveaux colons** (codé ; Jonathan : « Oui, ouvre-les ») :
- À l'**inscription**, le joueur choisit sa planète parmi **Teide, Aliare et Celean**, sur trois cartes illustrées (photo de la
  planète, nom, une ligne tirée de la vue Espace). Sans choix, il rejoint la **moins peuplée** (à égalité : Teide, puis Aliare,
  puis Celean). On ne change plus de planète ensuite ; « Recommencer » repart sur la même. Les colons déjà installés restent sur
  Teide (colonne `comptes.planete`, migration 0013).
- Chaque planète a **sa carte** (cartes-jeu v3 : Capitale, Superviseurs, ruches, 3 Métropoles, 80 emplacements de lancement), ses
  **8 visages** (4 saisons × marée, D632, D633) pour les chemins et pour le fond de la vue Planète, et **son minerai exotique** à
  la place de la téidite (Aliarium, Céleanium). Les **sauts** mènent vers les deux autres planètes ouvertes.
- La base, le nid, les 12 gisements et les lieux des missions sont **transposés de Teide** (même écart à la Métropole ou à la
  Capitale la plus proche, puis la case atteignable par la terre la plus proche, loin des ruches) : outil `outils/carte-planete.mjs`.
  La prise en main entière se joue sur Aliare et sur Celean (testé par le moteur).
- Les Métropoles d'Aliare (Cendrelune, Ferrocq, Haute-Rouille) et de Celean (Givremont, Port-Boréal, Clairfrimas) prennent **rang
  pour rang** les compagnies, délais et prix de celles de Teide (Port-Sélène, Hautbourg, Val-Nadir) ; elles gardent leurs noms.
- Les **textes** qui nomment Teide, ses villes ou la téidite se lisent avec la planète, les villes et l'exotique du colon (« la police
  d'Aliare », « Direction Cendrelune »). La vue Espace suit sa planète (« MA PLANÈTE », les deux autres « PLANÈTE RIVALE ») ; un
  colon d'Aliare peut visiter la surface de Teide.
- PROVISOIRE (Q-K70) : tout ce qui est transposé ou repris de Teide ; les tuiles fines K42 d'Aliare et de Celean ne sont qu'en
  été sans marée (les autres saisons montrent le fond seul de près) ; les cartes de l'inscription n'ont pas de maquette.
- Ce que ça ouvre : des colons sur plusieurs planètes rendent possibles les **raids entre planètes** (primes de l'Avis de
  Recherche, D673) et les **Alliances** (Q-K69), pas encore codés.

**D685 · 07/12/2026 · Raids entre planètes** (codé ; suite de BIBLE §11.2 ter, D35, D673 ; Jonathan : « poursuit le
développement sans t'arrêter ») :
- Une flotte **armée en escale** dans une Métropole d'une autre planète peut **raider une colonie** de cette planète : sur la vue
  Surface de la planète visitée, les bases de ses colons s'affichent ; leur fiche donne l'abri éventuel, la prime et le bouton
  « Raider avec F… ». La flotte roule de la Métropole jusqu'à la colonie (vitesse de la flotte, D679), se bat à l'arrivée, puis
  revient à son escale. Le combat se joue quand l'assaillant ou la base raidée ouvre le jeu.
- **Défense** : les tourelles du Périmètre, les gardes Open Security en poste (D647) et les flottes garées à la base. La base
  elle-même est une unité dont la santé est son **état** (100 − dégâts) ; le bouclier dôme réduit la perte.
- **Pillage** : seulement si la flotte n'est pas à 0 % et si la base finit sous le **seuil de pillage** ; minerai brut ou raffiné
  (roches et ressources, sauf scories, ferraille et lingots), jamais de TX ; selon la place en soute × l'état moyen de la flotte ;
  plafonné pour tout le **train** (les raids des 60 s qui suivent le premier, l'arrivée des forces de sécurité) à 25 % du minerai
  stocké. Base tombée à **0 %** : **sécurisée** 8 h. Sinon, un **délai par assaillant** et par colonie, sauf pendant un train ouvert.
- **Abris** : une colonie en prise en main ou sous **protection débutant** (3 jours après sa création) ne se raide pas.
- **Primes** (D673) : chaque raid qui touche une colonie pose une prime sur la tête du pillard, chez la planète raidée
  (200 TX + 100 TX par tonne pillée, qui baisse jusqu'à rien en 7 jours). Un colon de cette planète qui raide à son tour la
  colonie du pillard touche **50 %** de la prime restante, versée par l'Imperium ; l'avis est alors levé. L'Avis de Recherche
  montre les pillards recherchés par sa planète, avec un lien vers leur planète.
- **Rapport et replay** : un seul compte rendu par raid, gardé par les deux bases (D35) : état de la base avant et après,
  pillage, base sécurisée, prime ; le replay montre la colonie (tourelles, gardes, flottes garées, dôme) face aux véhicules.
  Canal Radio : raid subi, raid mené, raid annulé (colonie hors d'atteinte à l'arrivée).
- Serveur : migration 0014 (`raids`, `trains`, `primes`), routes `GET /colonies/{planete}`, `GET /pillards`, `POST /raid`.
- PROVISOIRE (Q-K71) : tous les chiffres (`[combat.raid]` de `flottes.toml` : blindage de la base 0,98, seuil et plafond 25 %,
  délai 2 h, protection 3 jours, sécurisée 8 h, primes) ; le seuil de pillage ; le retour instantané à l'escale ; pas encore
  d'interception des pillards (§11.2 quater) ni de grade Major ; les raids ne visent que les colonies d'une **autre** planète.

**D686 · 07/12/2026 · Pillage gradué, replay dans le rapport, décors des planètes** (codé ; réponses de Jonathan à Q-K71 et
à la capture du rapport) :
- **Le rapport de combat s'ouvre sur le replay** (« il faut remplacer la toute première scène de combat par celle qu'on voit quand on
  clique sur rejouer ») : la scène salve par salve est retirée ; le replay est intégré en haut du rapport (sans ✕ ni « Rapport
  détaillé », on y est déjà), « Voir en plein écran » l'ouvre en grand. Le détail chiffré reste en dessous.
- **Pillage gradué** (Jonathan : « à partir d'un état de dégâts à 75 % on récupère 5 à 10 % de ce qu'on est en mesure de porter, et à
  100 % de dégâts entre 80 et 100 % ») : au seuil de pillage (base à 25 % d'état), le pillard remplit 5 à 10 % de sa place en soute ;
  base à 0 %, 80 à 100 %. Entre les deux, les bornes suivent l'état de la base en ligne droite, avec un tirage dans la fourchette
  (déterministe, rejoué à l'identique). La place compte toujours l'état de la flotte, et le plafond de 25 % du minerai stocké par
  train reste. Chiffres dans `[combat.raid]` de `flottes.toml` (`part_au_seuil_pct`, `part_a_zero_pct`).
- **Décor de la planète** : un raid ou une défense sur Aliare ou Celean se joue sur le relief de cette planète, plus sur la plaine
  de Teide. Les terrains sont tirés de la grille de la carte et du fond v3 par `outils/decor-replay.mjs` (emplacement de base le
  plus plat, mini-carte et globe), puis intégrés au replay par `outils/replay-combat.mjs`.
- **Planète contre planète** (Jonathan : « de base on va faire planète contre planète », porte ouverte au combat sur une même planète
  selon le nombre de joueurs) : la règle de D685 reste.
- **Protection** : Jonathan veut protéger les colonies **jusqu'à un certain grade**, les grades venant avec le développement et
  l'histoire. Les grades n'existent pas encore dans le jeu : la protection de 3 jours et la prise en main restent en attendant
  (Q-K71).

**D687 · 07/12/2026 · À l'abri des raids jusqu'au grade Major** (codé ; Jonathan, à « quel grade met fin à l'abri ? » :
« Major ») :
- Un colon est **à l'abri des raids tant qu'il n'est pas Major**, et il faut **être Major pour raider** une colonie d'une autre
  planète (BIBLE §4.2) : le même seuil dans les deux sens, personne ne raide en restant intouchable. La protection de 3 jours
  (D685) disparaît ; la prise en main reste un abri à part.
- Grades dans le jeu : **Recrue**, puis **Major**. On devient Major en **finissant la prise en main** (l'histoire) avec
  **1 500 points de classement** (le développement de la base ; environ tous les bâtiments au niveau 3). Le Dossier montre le
  grade ; la fiche d'une colonie dit « Protégée tant que son colon n'est pas Major » ; un Recrue qui visite une autre planète
  lit ce qu'il lui faut pour raider, à la place du bouton.
- PROVISOIRE (Q-K71) : comment on gagne les grades (Jonathan n'a pas encore dit : chapitres, niveau, les deux ?), les
  1 500 points (`points_major` de `[combat.raid]`), les grades entre Recrue et Major, et Capitaine.

**D688 · 07/12/2026 · Intercepter les pillards en route** (codé ; suite de BIBLE §11.2 quater, D40, D43, D673, D685 ;
Jonathan : « poursuit le développement sans t'arrêter ») :
- Un raid en route est **vu par tous les colons de la planète visée** (les radars des Superviseurs le suivent) : sur la carte de
  la planète, le pillard est un losange rouge sur sa route en pointillés, de la Métropole où il était en escale jusqu'à la
  colonie visée. Sa fiche dit qui il vise (« Ta base » si c'est toi), quand il arrive, combien de véhicules, la prime sur sa tête,
  et le trajet pour le rejoindre.
- **« Intercepter avec F… »** : une flotte armée de la planète part au **premier point de sa route qu'elle atteint avant lui**.
  Refusé si elle n'y arrive plus à temps (« Trop tard »), si elle est en saut, sans arme, ou pendant la prise en main. Le
  pillard ne s'intercepte pas lui-même ; un colon d'une autre planète non plus.
- La rencontre se joue à son heure, quand l'un des trois colons ouvre le jeu : combat au sol entre les deux flottes, sur le
  relief de la planète. Pillard à 0 % : soute perdue, rapatrié, pas de raid. Sinon il continue, blessé, et le raid se joue à
  l'arrivée. Une flotte qui a reçu un autre ordre abandonne la poursuite ; une poursuite pas jouée à temps s'arrête là.
- **Prime** : l'intercepteur qui touche le pillard touche **toute la prime** de sa tête (`prime_interception_pct = 100`,
  payée par l'Imperium comme pour D673), et l'avis est levé.
- Rapport des deux côtés (« Interception » ou « Interceptée »), avec le replay face à face, « Pillard arrêté », « Prime
  touchée », « Raid manqué ». Le Canal Radio prévient l'intercepteur, le pillard et le colon visé.
- PROVISOIRE (Q-K71) : la route du pillard en ligne droite (comme le raid), 24 points essayés le long de sa route ; tous les
  colons de la planète voient les pillards (pas encore de composant de détection ni de radars améliorés par la Capitale) ; le
  pillard n'est pas prévenu qu'on le poursuit (composant de détection, D43, pas encore modélisé) ; 100 % de la prime ; pas
  d'interception pendant le saut entre planètes (déjà D599) ni d'embuscade sur un point vide (D52).

**D689 · 07/12/2026 · Couvrir la base d'un voisin** (codé ; suite de D60, BIBLE §11.3, D685 ; maquette principale
`Planete.dc.html`, ordre « Couvrir » ; Jonathan : « poursuit le développement sans t'arrêter ») :
- Sur la carte de sa planète, la fiche de la base d'un autre colon propose **« Couvrir avec F… »** pour chaque flotte armée.
  La flotte part chez lui (« F1 part couvrir … Sur place, elle défendra sa base en cas d'attaque », texte de la maquette) ;
  arrivée, elle est **« En couverture · {base} »** (barre des flottes, page de la flotte, fiche de la base). Un autre ordre
  met fin à la couverture. Refusé sans arme, en saut, pendant la prise en main, chez soi ou sur une autre planète.
- Un pillard qui raide cette base trouve la flotte en couverture **avec les défenseurs** (après les tourelles, les gardes et
  les flottes du colon) : elle tire, encaisse, et ses blessures restent sur elle ; à 0 %, elle est rapatriée chez son colon (D40).
- Rapport du colon raidé : « Renfort de {base} » au bilan (camp : la base qui couvre), ligne « Renforts » ; les réparations
  ne comptent que ses propres véhicules. Rapport du pillard : « La base était couverte par des voisins ». Canal Radio du colon
  qui couvre : « F1 a défendu … : pillard repoussé » (ou passé, ou flotte tombée).
- Le serveur tient la liste des couvertures (migration 0016) ; l'état de la flotte fait foi au moment du raid (en poste
  seulement) ; le colon qui couvre joue aussi les raids de la base qu'il couvre quand il ouvre le jeu.
- PROVISOIRE (Q-K72) : pas encore de **prime Support** (la maquette parle d'une prime de la planète aux flottes Support,
  et la Capitale d'une loi « Prime Support : 40 TX par heure de couverture, doublée s'ils combattent » : elle attend que le
  Parlement puisse voter cette loi) ; le colon couvert n'est pas prévenu quand une flotte arrive chez lui ; pas de réparation
  sur place ni de relève (§11.3) ; pas de limite au nombre de flottes en couverture chez un même colon.

**D690 · 07/12/2026 · Les avantages du Raider comptent** (codé ; suite de D593, D685 ; maquette principale `Ligues.dc.html` ;
Jonathan : « poursuit le développement sans t'arrêter ») :
- Avec les raids, les deux premiers avantages du Raider de la maquette sont appliqués et marqués « actif » à la Chambre de
  Commerce : **Soute de pillage +15 %** (le butin d'un raid, jamais plus que la place libre en soute) et **Délai entre deux
  raids −20 %** (le délai de 2 h par colonie, D35, passe à 1 h 36).
- Restent « bientôt » : la prime de meute (il n'y a pas encore de drapeaux), les défenses de base (catalogue Defense Steel), et
  tous les avantages du Support : la couverture est ouverte à tous (D60, D689) et sa prime attend une loi (Q-K72) ; la
  réparation sur place, le ravitaillement en orbite et le catalogue CoyoTech n'existent pas encore.
- PROVISOIRE (Q-K29) : les deux chiffres de la maquette, tels quels.

**D691 · 07/12/2026 · L'embuscade** (codé ; suite de D52, D688, BIBLE §11.2 quater ; maquette principale `Planete.dc.html`,
« EMBUSCADE », « EN EMBUSCADE » ; Jonathan : « poursuit le développement, on fera la loi plus tard ») :
- Sur un point libre de sa planète (« Se déplacer » puis un clic sur la carte), une flotte armée a **« Embuscade avec F… »** : elle
  s'y rend en posture d'attaque (texte de la maquette : « Aucune cible fixe ici… engage la première flotte hostile qui passe à
  portée ») ; arrivée, elle est **« En embuscade »** (barre des flottes, page de la flotte, fiche du point).
- Quand un pillard part raider la planète (D685), ou si un raid est déjà en route quand l'embuscade est posée, le serveur regarde
  si sa route passe à **moins de 90 u (≈ 1 km)** du point, après l'arrivée de la flotte : elle l'attend alors à l'heure de son
  passage (« Embuscade · 1:04 »), et le combat se joue comme une interception (D688) : pillard à 0 % rapatrié sans raid, prime
  sur sa tête touchée.
- Rapport « Embuscade · {pillard} » (et « Embuscade de {intercepteur} » pour le pillard), replay « Embuscade ». Après le combat,
  la flotte reste en embuscade pour le pillard suivant ; un autre ordre la lève (migration 0017 : `embuscades`).
- PROVISOIRE (Q-K71) : le rayon de 90 u (`rayon_embuscade_u`) ; une flotte n'attend qu'un pillard à la fois ; seuls les raids
  sont des proies (pas encore les livraisons ni les drapeaux) ; le pillard n'est pas prévenu (D43, composant de détection pas
  encore modélisé) ; pas de résumé à confirmer avant l'ordre (D52 : défense connue, fenêtre d'1 minute), la fiche du point dit
  déjà ce qui va se passer.

**D692 · 07/12/2026 · Le radar de bord : le pillard se sait pris en chasse** (codé ; suite de D43, D688, D691 ; maquette
principale `Ligues.dc.html`, cadeau Support « Radar · Module » ; Jonathan, à « je code le module Radar avec des chiffres
provisoires ? » : « Oui, code-le ») :
- Un nouvel équipement de véhicule, le **Radar de bord** (`veh_radar`) : il se monte comme le poste de combat, depuis la soute
  d'une flotte arrêtée. Il ne prend pas de CPU, 1,5 MW, 60 kg, et ne range rien.
- On l'obtient chez **CoyoTech** (drones d'espionnage et d'exploration, D648) : 1 200 TX, rachat 480 TX ; et la **ligue Support**
  l'offre à l'adhésion avec son Ravitailleur (le cadeau « Radar · Module » de la maquette, enfin au catalogue).
- **L'alerte d'interception (D43)** : une flotte en raid dont un véhicule porte le radar est prévenue, au Canal Radio
  (« Radar de bord »), dès qu'un colon la prend en chasse : « Radar de F1 : {colon} te prend en chasse, rencontre dans 12 min »,
  ou « t'attend en embuscade sur ta route » (D691). La fiche de la colonie visée, sur la carte de la planète, montre la même
  ligne « Radar » avec le compte à rebours, sous « Raid · en route ». Une seule alerte par poursuite (migration 0018 :
  `interceptions.signale`). Sans radar, rien ne change : le pillard découvre l'interception au rapport de combat.
- Image : photo libre d'un radar SHORAR sur camion (Wikimedia Commons, CC BY 3.0, docs/IMAGES.md).
- PROVISOIRE (Q-K73) : prix, énergie, poids ; le radar prévient seulement le pillard (pas encore les livraisons, ni les autres
  flottes en vol, ni une portée : la maquette dit « portée 3 ») ; on ne peut toujours pas fuir (D43 : rentrer avant la rencontre
  attend les ordres en vol pendant un raid) ; l'alerte par un Superviseur de sa planète (D43) attend les radars de la Capitale.

**D693 · 07/12/2026 · Le demi-tour du pillard** (codé ; suite de D43, D692 ; Jonathan : « poursuit le développement ») :
- Sur la route de son raid, le pillard peut **faire demi-tour** (page de la flotte, panneau Saut ; fiche de la colonie visée
  sur la carte de surface) : sa flotte rentre à sa Métropole d'escale **au même pas**, le retour prend le temps déjà roulé. Pas
  de raid, pas de combat à la colonie ; un seul demi-tour, et plus une fois arrivé.
- **La règle de D43** (« le serveur compare les deux temps d'arrivée ») : un poursuivant qui arrive au point de rencontre
  **après** le retour du pillard est **semé** (sa poursuite s'arrête là où en est sa flotte, une embuscade reste tendue ; Canal
  Radio : « Le pillard de … a fait demi-tour à temps : F1 ne le rattrapera pas ») ; celui qui y arrive **avant** le rattrape
  quand même, et le combat se joue à l'heure prévue. Un pillard qui rentre ne s'intercepte plus et ne tombe plus dans une
  embuscade.
- **Avec le radar de bord (D692)**, le choix est éclairé : sous le bouton « Faire demi-tour · retour dans … », chaque poursuite
  vue dit « Demi-tour maintenant : tu sèmes … » ou « … te rattrape quand même ». Sans radar, on fait demi-tour à l'aveugle.
- Les colons de la planète visée voient le pillard repartir sur la carte (« Fait demi-tour · rentre dans … »), sans bouton
  d'interception.
- En passant : la clé « interception » du journal était en double dans les textes ; l'étiquette « Interception » du Canal Radio
  affichait une phrase entière. Corrigé (`source_interception`).
- PROVISOIRE (Q-K74) : le retour au même pas et en ligne droite ; un demi-tour ne compte pas comme un raid (pas de délai, pas de
  prime) ; on ne fait demi-tour que pendant un raid (pas encore pendant une livraison ou une mission).

**D694 · 07/12/2026 · Les bâtiments corrompus par l'Essaim** (codé ; suite de D607 ; Jonathan, réponses du 07/12 dans
BRIEF-OUTIL-CARTES : « aucun bâtiment n'est détruit : pris par le zerg, il tombe à 0 %, devient corrompu et inopérant. On peut
le reprendre ») :
- Une vague de l'Essaim **qui atteint la base** (pas repoussée par les tourelles) **prend un bâtiment** : il tombe à 0 %,
  il est **corrompu** et ne fonctionne plus (la Foreuse ne fore plus, les machines s'arrêtent, un Périmètre pris ne tire plus).
  Rien n'est détruit ; les dégâts généraux de la base restent comme avant.
- On le **reprend** depuis sa page : bandeau « Pris par l'Essaim », bouton « Reprendre · X TX » ; il revient à 100 % et repart.
  La base le signale dans « À faire » (« Pris par l'Essaim : Fusionneur ne fonctionne plus », bouton Reprendre) ; le Canal
  Radio le dit avec la vague (« Pris par l'Essaim : Fusionneur. »).
- Le bâtiment pris est tiré au hasard parmi ceux qui sont construits et pas encore pris (le même tirage pour une même vague).
- PROVISOIRE (Q-K75) : un bâtiment par vague ; le Commandement, la Centrale et l'Entrepôt ne sont jamais pris (la base reste
  jouable) ; la reprise est immédiate et coûte 150 TX par niveau (`donnees/flottes.toml`, `[combat.defense]`).

**D695 · 07/12/2026 · Le véhicule pris par la marée, et le remorquage** (codé ; suite de D633, D634 ; Jonathan, réponses du
07/12 dans BRIEF-OUTIL-CARTES : « véhicule bloqué par la marée montante … il peut être attaqué ; remorquage payant à la
Métropole ») :
- **Une flotte au sol arrêtée sur un gué** quand la mer change, et que l'eau recouvre, est **prise par la marée** : elle ne
  repart pas avant la marée suivante (page de la flotte : « Prise par la marée · … · libre dans 3:32:46 » ; Canal Radio : « La
  mer a recouvert la flotte : libre dans …, ou remorquage »).
- **En route** : la route est tracée sur la carte du départ ; si la mer change en chemin et que la suite passe sous l'eau, la
  flotte s'arrête au bord de l'eau, ou reste prise là où la mer l'a trouvée (Canal Radio : « La marée a coupé la route »). Une
  attaque de ruche prévue au bout n'a pas lieu ; on ne part pas couvrir un voisin, intercepter ou tendre une embuscade par une
  route que la marée couperait.
- **Le remorquage**, acheté à la Métropole, la ramène à la base tout de suite (bouton « Remorquage · 300 TX » sur la page de
  la flotte).
- Ce qui **survole** n'est jamais pris : F1 (Buggy, D637), les drones, les vaisseaux. La marée prend les véhicules qui roulent
  (Maraudeur). Pas pendant la prise en main.
- PROVISOIRE (Q-K76) : 300 TX le remorquage, jusqu'à la base ; une flotte prise n'est **pas encore attaquée** ; une case que la
  saison ferme (et pas la marée) ne prend pas la flotte : elle rejoint la terre la plus proche comme avant (D633) ; pas de
  sables mouvants pour l'instant.

**D696 · 07/12/2026 · La voie lente : l'équipe de maintenance purge les bâtiments pris** (codé ; suite de D694, D531 ;
principe de Jonathan « une voie facile, une voie exigeante », confort contre marge) :
- Un bâtiment pris par l'Essaim se reprend de deux façons : **tout de suite contre des TX** (D694), ou **sans frais** par
  l'équipe de maintenance du Chantier. Une fois l'ordre « Réparer la base » donné, elle purge d'abord les bâtiments pris, un à
  un (leur état remonte de 0 à 100 %, puis ils repartent), et répare ensuite les dégâts généraux de la base.
- Ce qu'elle a déjà purgé ne se paie plus : la reprise immédiate coûte la part qui reste (Foreuse niveau 2 purgée à 40 % :
  180 TX au lieu de 300).
- La page de l'équipe le dit (« D'abord, elle purge ce que l'Essaim a pris : … Sans frais, mais lentement ») et le temps
  estimé compte la purge ; le bandeau du bâtiment pris rappelle les deux voies.
- PROVISOIRE (Q-K75) : la purge va au même pas que la réparation (2 % par heure et par robot).

**D697 · 07/12/2026 · Les réseaux de la Capitale, et ses bâtiments en vue Composant** (codé ; Jonathan, 07/12 : « développer
la Capitale, vois ses bâtiments dans une vue composant, et permettre au joueur dans sa centrale de se connecter au réseau de la
Capitale s'il a souscrit un abo à la Capitale pour l'élec, le gaz, l'eau etc. » ; principe confort contre marge) :
- **Chaque service ouvert de la Capitale se montre comme un bâtiment de la base** (dessin de D577) : bannière fondue derrière le
  titre, famille (Commerce, Gouvernement, Planète, Services), nom, rôle en une phrase, solde à droite, puis une barre des bâtiments
  de la Capitale pour passer de l'un à l'autre d'un clic (Chambre de Commerce, Parlement, Chantiers planétaires, Régie des
  réseaux). Les services pas encore ouverts (Décrets, Effort de guerre) restent « Bientôt » sur l'accueil de la Capitale.
- **Nouveau bâtiment : la Régie des réseaux** (`/capitale/reseaux`). Trois abonnements, à la semaine, prolongeables à tout
  moment (la semaine s'ajoute à celle qui court) ; à la fin de la semaine payée, le réseau se coupe tout seul :
  - **Électricité** : 20 MW livrés à la base ; la Centrale en produit d'autant moins et brûle moins ;
  - **Eau** : 20 m³/h ajoutés à l'étage des pompes de chaque ligne ; les pompes travaillent et consomment moins ;
  - **Gaz de ville** : les chaudières qui acceptent le gaz le brûlent par le tuyau, sans stock ni livraison ; le prix suit les
    chaudières installées au moment de payer.
- **Dans la Centrale**, onglet Puissance : ligne « Réseau de la Capitale » (réseaux branchés, MW reçus) et lien vers la Régie.
  Le WATT de la barre du haut, le Résumé, la Défense, le niveau des bâtiments et les alertes comptent le courant du réseau.
- **Confort contre marge** : brancher la base coûte cher chaque semaine et rapporte peu, produire soi-même (Centrale, pompes,
  combustible) demande du travail et revient moins cher.
- Pas de migration : l'abonnement est rangé dans les contrats de l'état (`reseau_<id>` = fin de l'abonnement).
- PROVISOIRE (Q-K77) : prix (électricité 1 500 TX/semaine pour 20 MW, eau 400 TX/semaine pour 20 m³/h par ligne, gaz 200 TX
  + 60 TX par thermie de chaudière), quantités, bannière de la Régie (image de la Centrale).

**D698 · 07/12/2026 · Les Décrets et le registre des lois, à la Capitale** (codé ; suite de D23, D649, D697 ; maquette
« Capitale · Décrets et registre ») :
- Le bâtiment **Décrets et registre** s'ouvre (`/capitale/decrets`), dans la vue Composant de la Capitale (D697).
- **Décrets en vigueur**, en cartes comme la maquette (source en étiquette, durée à droite), seulement ce que le jeu applique
  vraiment : deux décrets de l'**Impératrice**, permanents, sur toutes les planètes — le **plafond de pillage** (au plus 25 %
  du minerai stocké par raid, jamais de TX ; chiffre lu dans les données) et l'**abri des jeunes colonies** (pas de raid
  contre un capitaine qui n'est pas Major, et il faut l'être pour raider, D687) ; puis chaque **loi du Parlement** telle
  qu'elle s'applique, avec la session et la part des voix qui l'ont adoptée, ou « Règle de départ ».
- **Registre des lois** : chaque loi mise aux voix lors d'une session close (N° L-01, L-02…, option la plus votée, voix,
  part des voix pour), avec son issue : En vigueur, Remplacée, Maintenue, Égalité, Sans quorum. Le serveur le refait à
  partir des votes et des colons actifs gardés à chaque clôture, avec la règle de la promulgation : pas de migration.
- Pas encore : les **décrets d'Angie** (temporaires : couvre-feu Essaim, semaine du minerai après l'Effort de Guerre…), faute
  d'événement qui les déclenche dans le jeu (Q-K78).

**D699 · 07/12/2026 · L'Effort de Guerre, première version : la course aux drapeaux** (codé ; BIBLE §13, D23 ; maquette
« Capitale · Effort de Guerre ») :
- **La semaine** va du mardi 0 h au lundi 23:59 (temps universel). Chaque colon **Major** (le grade du raid, D687) reçoit son
  drapeau. Un **raid réussi** (il pille ou abîme la base) en prend un à la colonie raidée : d'abord le sien s'il y est, sinon
  celui de la colonie ; au plus un par planète d'origine (3 au plus). Seuls ceux qui sont à la base de la colonie se prennent.
- Le drapeau pris **voyage dans la soute** de la flotte et ne compte qu'une fois **rentré à la base** (déposé à la première
  action du joueur après le retour). Si la flotte qui le porte **tombe à 0 %** (raid repoussé, pillard intercepté), il rentre
  chez son colon. Le Canal Radio le dit des deux côtés (pris, emporté, déposé, perdu).
- **À la clôture**, la planète dont les colons détiennent le plus de drapeaux à la base gagne la semaine (seule en tête) ;
  chaque drapeau d'un autre colon gardé jusqu'au bout rapporte un **Flag Point** à son détenteur.
- **La page Effort de Guerre** s'ouvre à la Capitale (`/capitale/effort`) au dessin de la maquette : les trois planètes face à
  face (drapeaux, Flag Points), la semaine et le temps avant la clôture ; drapeaux en transit ; semaines précédentes (barres,
  gagnante) ; mon drapeau (verrouillé tant qu'on est Recrue) ; porte-drapeaux de ma planète ; règles.
- Le serveur tient les drapeaux (migration 0019 : `drapeaux`) ; le moteur dit les règles (`moteur::effort`).
- PROVISOIRE (Q-K79) : le grade (Major plutôt que « Capitaine » de la maquette), la semaine du mardi au lundi en temps universel,
  ce qui compte (drapeaux à la base seulement). Pas encore : les **bonus de la planète gagnante** (extraction, minerai
  exotique), le temps qui reste aux drapeaux en transit et les boutons Intercepter / Escorter (pas d'interception sur le
  chemin du retour), la prime Raider quand un allié prend un drapeau sur la même cible (BIBLE §13).
- Numérotation : la plage D600–D699 de la conversation Code est pleine ; elle continue en **D800–D899** (D700–D799 : conversation
  « Audit graphique et UX » et vues Galaxie / Espace).
