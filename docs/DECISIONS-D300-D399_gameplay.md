# Décisions D300 à D399 — Gameplay

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.


**D300 · 03/12/2026 · Cahier des charges des bâtiments de Jonathan transformé en fiches chiffrées** (docs/GAMEPLAY-BATIMENTS.md →
BIBLE §5.4 et §8.7). Toutes les valeurs sont des **premières propositions** : on les règle au banc d'essai, puis en jeu.

**D301 · 03/12/2026 · Améliorations immédiates + temps de recharge** (volonté de Jonathan ; remplace les « chantiers qui durent » de BIBLE §5.2,
des maquettes et de la feuille de route phase 3) : l'up est payé et appliqué tout de suite, puis le bâtiment entre en **recharge**
R(n) = 1 min × 1,16^(n−1) × multiplicateur du bâtiment (2 min au niv 5, 17 min au 20, 1 h 15 au 30, 24 h au 50 ; ≈ 7 jours cumulés de 1 à 50).
La recharge est **par bâtiment** : on peut améliorer plusieurs bâtiments en parallèle ; ce sont les TX, le CPU et l'énergie qui freinent.
Rétrogradation immédiate, rend 80 %, recharge de moitié. Raison : le joueur profite tout de suite de son choix (rythme rapide au début, D34),
sans écran d'attente, et la recharge empêche d'enchaîner.

**D302 · 03/12/2026 · Échelle commune des bâtiments** : niveaux 1 à 50 (ligue : 1 à 30) ; coût TX = B × 1,18^(n−1) + matériaux par palier de
10 niveaux ; énergie c0 × (1 + 0,15 × (n−1)) MW + objets posés ; **1 CPU par tranche de 5 niveaux** (le CPU du Commandement devient la limite
globale de la base, comme dans la BIBLE d'origine : « le Commandement limite le reste »). Tableau complet : BIBLE §5.4.2.

**D303 · 03/12/2026 · Énergie en MW, délestage en cas de déficit** : l'unité affichée est le **MW** (l'en-tête garde l'icône « Watt »).
Si la Centrale ne suffit pas, le Commandement et la défense (Périmètre, Lance-missiles, Radar) sont servis d'abord, les autres bâtiments
tournent au prorata de l'énergie reçue. Raison : un manque d'énergie doit ralentir la base, pas la livrer sans défense.

**D304 · 03/12/2026 · Centrale = pompes → chaudières → turbines ; charge 0–100 % ; surcadençage 100–150 % qui use** (volonté de Jonathan ;
la surcadence retirée par D137/D138 **revient pour la Centrale seulement**) : 5 générations d'équipements, eau 1 m³ → 1 t de vapeur,
maillon le plus faible, combustible ∝ charge effective^1,3 (formule testée par Jonathan), usure 10 × (charge − 1)^1,5 %/h au-delà de 100 %,
MW × état, 5 combustibles (biomasse, charbon, gaz, carburant, nucléaire), stock 1 t × niveau. Détail : BIBLE §8.7.
Raison : faire de l'énergie un vrai petit jeu de réglage (économiser ou pousser) au lieu d'un chiffre qui monte avec le niveau.

**D305 · 03/12/2026 · Surcharge au poids pour tous les bâtiments** (généralise D130, demande de Jonathan « trop stocker abîme ») :
au-delà de la capacité, −10 % d'état par tranche de 10 % en trop (malus qui disparaît quand on range) ; au-delà de 30 % en trop, plus aucun
dépôt. Remplace la règle « −10 % par case en trop » de D130 (les cases n'existent plus, voir D306).

**D306 · 03/12/2026 · Entrepôt au poids** (volonté de Jonathan) : capacité en tonnes, 10 t × 1,12^(n−1) (20 t au niv 7, 86 t au 20, 2 580 t au 50) ;
6 objets identiques de 1 kg = 6 kg. Remplace la grille de cases de D129 pour la règle (l'affichage en cases de l'inventaire peut rester,
c'est l'affaire de la conversation principale).

**D307 · 03/12/2026 · Nouvelle ressource GPU, fournie par les baies de calcul du Commandement** (le cahier dit « les ROBX utilisent du GPU »
sans dire d'où il vient ; choix provisoire Q-G1) : le Commandement a des places de **baies de calcul** (1 + ⌊n/10⌋) ; une baie donne
4 à 24 GPU selon sa génération et consomme 5 MW. Chaque ROBX demande 1 à 8 GPU selon sa génération. Le CPU (personnel) coordonne la base ;
le GPU fait tourner les robots.

**D308 · 03/12/2026 · La Façonneuse absorbe l'Assembleur ; Fonderie et Façonneuse ouvertes à tous ; famille « Industrie »** (volonté de
Jonathan ; corrige D138) : la chaîne devient Foreuse → Raffinerie → Fonderie → Façonneuse (2 à 4 entrées). Ces bâtiments sont la boucle de
base de **tous** les joueurs (BIBLE §8.2–8.3), ils ne sont donc plus « Ligue Worker » : la famille s'appelle **Industrie**. La vue Composant
(Façonneuse + Assembleur, famille Ligue Worker) est à mettre à jour par la conversation principale.

**D309 · 03/12/2026 · Bâtiments de ligue : Bourse (Trader), Radar (Support), Lance-missiles (Raider), Usine (Worker, nom provisoire)**
(volonté de Jonathan pour les trois premiers ; le quatrième tranche la question « quel bâtiment pour la ligue Worker ? ») : l'**Usine** est une
seconde chaîne d'assemblage réservée aux Workers (recettes de haut niveau, cadence plus forte, nombre de lots dans la Boutique Worker).
Un joueur n'a **que le bâtiment de sa ligue** ; s'il change de ligue, l'ancien s'éteint, niveau gardé. Le Lance-missiles n'est donc plus
un bâtiment de défense commun à tous (corrige D131 / D138).

**D310 · 03/12/2026 · Quai : niveau du vaisseau = somme de ses composants ; vaisseau accepté si niveau ≤ 10 × niveau du Quai** (volonté de
Jonathan) : un vaisseau trop haut peut **larguer** sa cargaison, mais rien ne passe de la base au vaisseau. Le Quai **répare** les vaisseaux
à quai avec ses robots (2 %/h par robot) et a 1 + ⌊n/5⌋ places de robots. Complète D28.

**D311 · 03/12/2026 · Spatioport : 2 flottes au départ, +1 tous les 10 niveaux** (volonté de Jonathan « 1 tous les 10 niveaux », calée sur la
démo : 2 flottes au niv 8, la 3ᵉ au niv 10) : 7 flottes au niv 50. Il produit les vaisseaux et les stocke au hangar.

**D312 · 03/12/2026 · Fusionneur : un objet de niveau k coûte 2^k − 1 objets identiques** (volonté de Jonathan : « niv 1 = 1 objet, niv 2 = 2 de
plus… », son exemple de 30 objets → niv 5 arrondi à la règle : il en faut 31). Niveau maximal produit 2 + ⌊n/10⌋, 10 % de déchets.
Remplace « 3 objets identiques → 1 de niveau supérieur » de D131.

**D313 · 03/12/2026 · Réparation par les drones de la Tour** (précise D130 et D138) : chaque drone de réparation donne +1 %/h de structure
pendant son autonomie (30 min + 6 min × niveau), Boîte à outils posée +1 %/h permanent. Remplace « +1 %/h par niveau » de D130, trop fort
avec 50 niveaux.

**D314 · 03/12/2026 · Raffinerie : tri large, fin, sélectif** (volonté de Jonathan) : chaque planète a un minerai propre et deux communs ;
tri large 45 / 25 / 30 % de déchets ; tri fin (outil) ajoute 10 % de minerai propre ; tri sélectif (outil avancé) multiplie la part d'un
minerai choisi par 1,5. Débit 150 kg/h × (1 + 0,12 × (n−1)).

**D315 · 03/12/2026 · Les bancs d'essai du Gameplay ont leur propre canevas** (go de Jonathan) : « Fondation — Bancs d'essai Gameplay »,
https://claude.ai/artifact/8nLBpTbAjG1DoYEbggNqFK, séparé de la maquette principale et de l'atelier des Cartes. Premier banc : la Centrale.

**D316 · 03/12/2026 · Centrale v2 : des lignes « 1 pompe → 1 chaudière → 1 turbine »** (volonté de Jonathan après le premier banc ; remplace la
partie « emplacements » de D304) : la Centrale a **1 + ⌊n/5⌋ lignes** (1 au niv 0, 2 au niv 5… 11 au niv 50). Chaque ligne a **3 emplacements**,
un pour une pompe, un pour une chaudière, un pour une turbine ; chaque équipement a sa **génération** (d'origine, puis I à V). Une ligne produit
autant que son **équipement le plus faible** (c'est lui qu'on affiche en orange). Pour garder le 1 pour 1, la pompe est doublée : Gen I 40 m³/h
(2 MW) … Gen V 256 m³/h (8 MW). Génération maximale acceptée selon le niveau : I dès le niv 1, II au 8, III au 18, IV au 28, V au 38.
Raison : on comprend d'un coup d'œil (une ligne = un circuit eau → vapeur → électricité) et on progresse en changeant une pièce à la fois.

**D317 · 03/12/2026 · Niveau 0 : la base est offerte propre** (volonté de Jonathan) : tous les bâtiments communs sont **déjà posés au niveau 0**
à l'arrivée et consomment **le quart** de leur c0 (28 MW pour toute la base). La Centrale niv 0 a une **ligne d'origine** (pompe, chaudière et
turbine « d'origine », génération 0) qui produit **20 m³/h → 20 t/h → 40 MW, sans combustible** (chaudière à récupération), soit 39 MW nets :
la base tourne dès la première seconde. Le combustible devient nécessaire dès qu'on pose une chaudière Gen I. L'équipement d'origine peut être
retiré (il part à l'Entrepôt) et reposé sur une autre ligne. Complète D302 (niveaux 0 à 50).

**D318 · 03/12/2026 · Le stock de combustible est un emplacement à part, avec un ordre de priorité** (volonté de Jonathan ; remplace « un seul
combustible brûle à la fois » de D304) : la Centrale a un **stock de combustible** (capacité 1 t × niveau, 1 t au niv 0) où l'on dépose plusieurs
combustibles. Un réglage simple les **classe par priorité** : chaque chaudière brûle le **premier combustible de la liste qu'elle sait brûler**
et qui est en stock ; quand il est épuisé, elle passe au suivant toute seule. Le nucléaire ne va que dans une chaudière Gen IV ou V (les autres
prennent le combustible suivant). Ordre par défaut : biomasse, charbon, gaz, carburant, nucléaire (le moins cher d'abord).

**D319 · 03/12/2026 · Puissance : mode AUTO par défaut, réglage à la main en option** (précise D304) : en **AUTO**, la Centrale règle sa charge
pour produire **juste ce que la base consomme** (jamais plus de 100 %) : pas de combustible gaspillé, rien à comprendre pour un débutant.
En **MANUEL**, un seul curseur de 0 à 150 % : zone verte 60–80 % (économe), zone orange au-delà de 100 % (surcadençage qui use l'état, D304).

**D320 · 03/12/2026 · La Centrale se gère dans sa page de la vue Composant** (présentation, à reprendre par la conversation principale) :
en-tête du bâtiment (niveau, état, MW, AMÉLIORER), bandeau **Énergie de la base** (production / consommation), **Salle des machines** (une
rangée par ligne, eau → vapeur → électricité animées, équipement faible en orange, lignes verrouillées avec le niveau requis), **Combustible**
(stock en cases + priorités ▲▼) et **Puissance** (AUTO / MANUEL). Un clic sur un équipement ou une case vide ouvre l'**écran de bord** à droite :
caractéristiques et choix d'un équipement de l'Entrepôt (D138). Planche : canevas « Fondation — Bancs d'essai Gameplay ».

**D321 · 03/12/2026 · Le joueur commence avec le stock de combustible plein de charbon** (volonté de Jonathan) : 1 t de charbon dans la Centrale
niv 0. La chaudière d'origine reste sans combustible (D317, choix provisoire Q-G11) : ce charbon sert à la première chaudière Gen I.

**D322 · 03/12/2026 · Emplacements d'outils dans la Centrale** (volonté de Jonathan) : **1 + ⌊n/10⌋ emplacements** (1 au niv 0, 6 au niv 50).
Trois premiers outils (provisoire Q-G13), un seul de chaque compte : **Régulateur automatique** (débloque le mode AUTO), **Économiseur**
(−10 % de combustible), **Refroidisseur** (usure du surcadençage ÷ 2). Ils se fabriquent à l'Atelier. Retirer le Régulateur repasse en MANUEL.

**D323 · 03/12/2026 · Puissance : MANUEL de base, réglage à valider, puis verrou de 5 min** (volonté de Jonathan ; remplace D319) :
de base la Centrale est en **MANUEL** (100 % au départ). Un nouveau réglage (charge ou passage en AUTO) ne s'applique qu'après **VALIDER** ;
ensuite on ne peut plus le changer pendant **5 min** (provisoire Q-G12). En **AUTO** (Régulateur posé), la charge suit toute seule la
consommation, sans verrou. Raison : un vrai choix à assumer, et l'outil AUTO devient un objectif.

**D324 · 03/12/2026 · Rust confirmé pour le serveur ; règles en module partagé ; le VPS ne compile jamais** (go de Jonathan) : serveur Rust
(axum + sqlx, PostgreSQL), interface Svelte + TypeScript ; les règles du jeu forment un module Rust « moteur » compilé aussi en WebAssembly
pour l'interface ; construction et image Docker sur GitHub Actions (ghcr.io), Coolify ne fait que télécharger et lancer. Connexion par email +
mot de passe (Brevo). Première version entre amis = base + carte + flottes (choix de Jonathan), par jalons J1 à J4 (docs/BRIEF-CODE.md).
Le code se fait dans Claude Code sur le dépôt privé Leonessa2/Fondation. Raison : VPS de 2 vCPU / 8 Go partagé (≈ 2,7 Go et 18 % de CPU déjà pris),
calculs lourds à venir (trajets sur la grande carte, hordes, combats).

**D325 · 08/12/2026 · Le relief masque le radar : réponses de Jonathan sur le banc d'essai** (atelier d'idées ; idée de Jonathan du 08/12 :
« implanter l'idée de relief montagneux pour bloquer les ondes radar des Superviseurs afin d'offrir des passages sans détection possible
de flottes, qui pourra être comblée par la surveillance des lieux par les Support avec une flotte radar » ; banc
https://claude.ai/artifact/3vRr7ebVuaw795YsmDHMYx, sources maquettes/atelier-idees/relief-radar/, questions Q-RAD) :
- **Pas de conduite différente** : pas de rase-mottes ni de croisière au choix. Une flotte au sol roule, une flotte aérienne vole à sa
  hauteur de vol, toujours la même (3 000 m d'altitude dans l'essai, PROVISOIRE Q-RAD2).
- **La flotte radar est une flotte ordinaire** : un pillard qui l'a dans son rayon de détection la voit et peut l'attaquer
  (rayon d'une flotte dans l'essai : 9 km, la portée d'embuscade D691, PROVISOIRE Q-RAD5).
- **Pas de nouveaux points de radar** : les Chantiers planétaires équipent les Superviseurs existants, ils ne posent pas de relais.
- Pas encore : la règle n'est pas validée en entier ni codée ; à écrire pour le Code après l'avis de Jonathan sur le banc v2
  (sonar D826 : ajouter la ligne de vue sur les cases de montagne).

**D326 · 08/12/2026 · Le relief masque le radar : idée validée** (Jonathan, 08/12 : « le relief masque le radar est une idée validée ! » ;
suite de D325, banc v2 https://claude.ai/artifact/3vRr7ebVuaw795YsmDHMYx) : seules les cases de montagne coupent les ondes des
Superviseurs (ligne de vue depuis l'antenne) ; un pillard caché par le relief n'est pas montré sur la carte et ne peut pas être
intercepté ; la parade est la flotte radar de la ligue Support, flotte ordinaire que le pillard peut repérer et attaquer. Chiffres
de l'essai encore provisoires (Q-RAD2, Q-RAD5, Q-RAD6). Pas encore codé : fiche pour le Code à écrire.

**D327 · 08/12/2026 · Sol contre air : vitesse et forêt d'équilibrage** (Jonathan, 08/12 : « les terrestres sont surtout handicapés par
le relief de la map et empêchés d'aller en ligne droite, mais les véhicules aériens vont 1,5 fois plus vite quand même » ; suite de D326,
Q-RAD10) : un véhicule aérien va **1,5 fois plus vite** qu'un terrestre (en plus de la ligne droite). Les cartes seront retouchées avec
une **nouvelle forêt dense** qui camoufle les flottes au sol et sert à équilibrer sol et air devant les Superviseurs (critère : sur un même
raid, autant de temps passé à vue). Recette mesurée : montagnes comme aujourd'hui (13 % des terres à 1 300–2 300 m, 4 % à 2 300–3 000 m,
3,2 % au-dessus), Opaline ramenée à cette recette ; forêt dense ≈ 5 % des terres praticables (3 à 8 % selon la planète), Naesepe et
Veyra 17 à 20 % ou un Superviseur déplacé. À remesurer après la retouche. Pas encore codé.

**D328 · 08/12/2026 · Idées voisines du radar : réponses de Jonathan** (atelier d'idées ; suite de D326, D327) :
- **Mucus** (« les Superviseurs ne couvrent pas là où il y a du mucus ») : les zones de mucus sont hors de la surveillance des Superviseurs.
  L'idée « l'Essaim pond dans les angles morts » est donc sans objet (refusée).
- **Feux de forêt (retenue, à maquetter)** : les brasiers de la Tempête solaire (D827) peuvent embraser la forêt dense ; brûlée, elle ne
  camoufle plus jusqu'à ce qu'elle repousse ; la fumée cache tout tant que le feu dure ; coupe-feu (Support) et feu allumé (pillard) proposés.
- **Tempêtes (retenue, modifiée)** : « les tempêtes empêchent le sonar du Superviseur de fonctionner ». Choix provisoire : un Superviseur
  sous une tempête ne montre plus aucune flotte dans son rayon tant qu'elle le couvre (autre lecture possible : seules les flottes dans la
  tempête sont cachées).
- **Météorite (retenue, à maquetter)** : le cratère d'une chute de météorite (D636) est entouré quelques heures d'un nuage magnétique où
  aucun radar ne voit ; course au métal, embuscades possibles.
- **Deux types de forêt (retenue)** : une **forêt d'hiver** et une **forêt d'été**. Choix provisoire : **chacune camoufle à sa saison**
  (forêt d'été du printemps à l'automne, forêt d'hiver l'hiver), posées à des endroits différents : les routes discrètes changent de place
  avec la saison. Mesure (12 planètes) : l'hiver bloque le sol dès 1 800 m, il faut alors **≈ 12 % de forêt d'hiver** (8 à 15 %) contre
  **≈ 5 % de forêt d'été** pour garder l'équilibre sol / air ; une forêt d'hiver qui camouflerait toute l'année ferait pencher l'été vers le sol.
  Règle Q-RAD8 (« en hiver ? »).
- Sans réponse : le ver comme couverture du sonar, la fausse balise de détresse. Rien n'est codé.

**D329 · 08/12/2026 · Tempête, météorite, feu : réponses sur le banc v5** (Jonathan, 08/12 : « le Superviseur dessous ne voit plus
rien, nuage 10 km ok ; la forêt repousse au changement de saison ; les pillards peuvent allumer un feu » ; suite de D328, Q-RAD11) :
- **Tempête** : tant qu'elle couvre la tour d'un Superviseur, il ne montre plus aucune flotte dans tout son rayon (lecture « sup ») ;
  les flottes radar voient toujours.
- **Météorite** : nuage magnétique de **10 km** autour du cratère, où aucun radar ne voit (durée gardée à 3 h, celle de la pluie de
  météorites, provisoire).
- **Feu de forêt** : la forêt brûlée **repousse au changement de saison**.
- **Les pillards peuvent allumer un feu.** Question de Jonathan : à quoi bon brûler la forêt qui les cache ? Usages proposés (Q-RAD12).
Rien n'est codé.

**D330 · 08/12/2026 · Le feu allumé par un pillard : bombe incendiaire du marché noir** (Jonathan, 08/12 : « l'écran de fumée et le
barrage, abîmer le Superviseur et priver un rival ; pour déclencher un feu il faudra lâcher une bombe spéciale issue du marché noir
depuis sa flotte » ; suite de D329, Q-RAD12) :
- Un pillard allume un feu en **lâchant depuis sa flotte une bombe spéciale achetée au marché noir** (D638) ; le feu prend dans la forêt
  dense et la brûle jusqu'au changement de saison (D329).
- Usages retenus : **écran de fumée** (la fumée cache tout, aériens compris, pendant le feu), **barrage** (forêt en feu infranchissable
  pour les poursuivants au sol), **abîmer un Superviseur** (feu à moins de 4 km de sa tour, comme un brasier D827), **priver un rival** de
  son couloir discret. Non retenu : débusquer une flotte cachée.
- À préciser (Q-RAD13) : prix et rareté de la bombe, quelles flottes peuvent la lâcher, trace laissée (PNN, Avis de Recherche).
Rien n'est codé.

**D331 · 08/12/2026 · La bombe incendiaire : choix validés** (Jonathan, 08/12 : « je valide » ; suite de D330, Q-RAD13) : la bombe
incendiaire est **chère et rare** au marché noir ; **toute flotte** peut la lâcher, au sol comme en l'air, sur une forêt dense à moins de
**1 km** d'elle ; **une bombe = un feu** ; le PNN annonce un « feu criminel » après coup et, si la flotte a été vue en la lâchant, le pillard
part à l'**Avis de Recherche**. Prix exact à chiffrer avec le marché noir. Rien n'est codé.

**D332 · 08/12/2026 · L'eau se charge dans une cuve** (Jonathan, 08/12 : « il faut charger l'eau avec un véhicule qui contient une
cuve » ; suite de D827, D330, Q-RAD14) : pour éteindre un feu, l'eau prise à une Métropole se charge dans une **cuve**, pas dans la soute.
Seul un véhicule équipé d'une cuve peut en charger. Choix provisoires (Q-RAD14) : la cuve est un **module** (D840 : les modules s'ajoutent
à certains véhicules) qui se pose sur un Ravitailleur, un Stockeur ou un Logistique ; avec un Propulseur, le véhicule **largue** l'eau en
volant au-dessus du feu ; avec un Moteur, il l'arrose depuis le bord ; on charge l'eau dès qu'un feu brûle sur la planète. Change D827
(eau chargée dans la soute) : à reprendre par le Code avec la fiche. Rien n'est codé.

**D333 · 08/12/2026 · Un largage éteint les flammes sur 2 km** (Jonathan, 08/12 : « oui, 2 km » ; suite de D332, Q-RAD14) : un largage
(ou un arrosage depuis le bord) éteint les flammes **sur 2 km autour du point visé** ; le reste du feu continue de brûler et d'avancer.
Un feu pris tôt s'éteint d'un largage ; un grand feu demande plusieurs passages ou plusieurs flottes à cuve. Une forêt mouillée ne
reprend pas feu. Capacité d'une cuve à chiffrer. Rien n'est codé.

**D334 · 08/12/2026 · Une cuve pleine = un largage** (Jonathan, 08/12 : « un seul largage » ; suite de D332, D333, Q-RAD14) : une cuve
pleine permet **un seul largage** (ou un seul arrosage depuis le bord), qui éteint 2 km ; ensuite le véhicule retourne remplir sa cuve à
une Métropole. Plusieurs véhicules à cuve dans une flotte font plusieurs largages par passage. Rien n'est codé.

**D335 · 14/12/2026 · Lignes programmables : vérins sur rail et outils automatiques** (Jonathan, 14/12 : « on garde les vérins
sur rail et les outils automatiques » ; atelier d'idées, maquette `maquettes/atelier-idees/ingenierie/`, Q-ING10 et Q-ING11) : dans
le mini-jeu de l'Assembleuse, les bras sont des **vérins** (pince à 1, 2 ou 3 cases, allonger / raccourcir, saisir / lâcher) qui
**glissent sur des rails** (avancer / reculer) ; les bras pivotants de la v1 sont abandonnés. Les **outils travaillent seuls** dès
qu'une pièce est posée sur leur case (perçage, soudure, vissage, tréfilage) : seuls les bras se programment sur la ligne de temps.
Le reste de l'idée (Façonneuse et Assembleuse comme mini-jeux, Q-ING1 à Q-ING9) attend sa réponse. Rien n'est codé dans le jeu.

**D336 · 14/12/2026 · Façonneuse et Assembleuse redeviennent deux bâtiments** (Jonathan, 14/12, Q-ING1 : « deux bâtiments » ;
atelier d'idées, maquette `maquettes/atelier-idees/ingenierie/`) : revient sur D308 (Façonneuse qui absorbait l'Assembleur) pour
les lignes programmables. **Façonneuse** : lingots → pièces standard (vis, plaques, fils) ; **Assembleuse** : pièces standard →
produit. Chaîne : Foreuse > Raffinerie > Fonderie > Façonneuse > Assembleuse > Constructeur. Rien n'est codé.

**D337 · 14/12/2026 · Une ligne ne produit que si le joueur l'a montée** (Jonathan, 14/12, Q-ING4 : « obligatoire ») : une ligne
vide ne produit rien ; le joueur pose les machines (Façonneuse) ou pose et programme les bras (Assembleuse) avant toute
production. Pas de ligne « au plus simple » posée d'office. Rien n'est codé.

**D338 · 14/12/2026 · La chute de la Façonneuse part en ferraille au Recycleur** (Jonathan, 14/12, Q-ING3) : le métal d'un lingot
mal découpé n'est pas perdu : il part en ferraille, que le Recycleur reprend avec une perte (taux à chiffrer). Rien n'est codé.

**D339 · 14/12/2026 · L'Assembleuse gagne une ligne tous les 10 niveaux** (Jonathan, 14/12, Q-ING12 : « l'assembleuse donne
1 ligne tous les 10 niveaux ») : provisoirement lu comme 1 ligne à la construction, puis une de plus aux niveaux 10, 20… (1 + ⌊n/10⌋,
11 lignes au niveau 100). Le nombre de lignes de la Façonneuse reste à fixer (même règle provisoire dans la maquette). Rien n'est codé.

**D340 · 14/12/2026 · Machines et tapis des lignes achetés à la Métropole** (Jonathan, 14/12 : « les machines doivent être achetées
à la Métropole à une entreprise, le nombre qu'on peut en placer dépend de combien on en a, pareil pour les tapis » ; lignes
programmables) : machines de la Façonneuse et de l'Assembleuse, bras, rails et tapis s'achètent à la Métropole auprès d'une
entreprise (laquelle : Q-ING16). On ne pose sur une ligne que ce qu'on possède ; plus de « places d'outils » fixes. Maquette,
provisoire : le stock d'un bâtiment est partagé entre ses lignes (Q-ING17). Rien n'est codé.

**D341 · 14/12/2026 · La Façonneuse gagne aussi une ligne tous les 10 niveaux** (Jonathan, 14/12, Q-ING12 : « oui ») : même règle
que l'Assembleuse (D339). Rien n'est codé.

**D342 · 14/12/2026 · Configurer, valider, sauvegarder, puis produire** (Jonathan, 14/12, Q-ING13) : la page du bâtiment liste
toutes les lignes disponibles ; chacune a un bouton **Configurer** qui ouvre la page de montage (le mini-jeu). Le joueur y monte
sa ligne ; si le **prototype est validé** (tout le flux est conforme au produit voulu), il **sauvegarde** et revient à la page du
bâtiment, où le bouton **Produire** donne le temps de réalisation et le résultat de sa configuration (par ex. 1 lingot de fer
→ 1 vis et x débris de métal). Pas de temps d'arrêt pour changer de produit : une ligne réglée pour des plaques ne sort
simplement pas de vis ; seul un flux entièrement conforme permet de lancer la production réelle. Pour s'améliorer, le joueur
reconfigure. Rien n'est codé.

**D343 · 14/12/2026 · Un seul exemple, pour le tutoriel ; garde-fou de production** (Jonathan, 14/12, Q-ING14) : une ligne d'exemple
sert au tutoriel ; ensuite le joueur se débrouille. Le serveur veille à ce qu'une production ne donne jamais plus que ce que la
matière permet (contrôle de la matière entrée contre les pièces et débris sortis), en garde-fou contre un bug ou un abus.
Rien n'est codé.

**D344 · 14/12/2026 · Débris de métal : vendus ou broyés par un autre bâtiment** (Jonathan, 14/12, Q-ING15) : la chute de la
Façonneuse s'appelle **débris de métal** ; elle pourra être vendue ou broyée, rôle d'un autre bâtiment, hors de ce chantier
(précise D338). Rien n'est codé.

**D345 · 14/12/2026 · Les machines coûtent des MW, les bras des MW et du CPU** (Jonathan, 14/12) : chaque machine posée sur une
ligne consomme de la puissance (MW) ; chaque bras consomme des MW et du CPU. Chiffres de la maquette provisoires (Q-ING18).
Rien n'est codé.

**D346 · 14/12/2026 · La page de la Façonneuse et de l'Assembleuse se présente comme les pages bâtiments du jeu** (Jonathan,
14/12, capture de l'Excavation) : bannière, retour vers la base, nom, rôle, niveau et état, chiffres (production, lignes prêtes),
onglets Fonctionnement / Ligne n / Stockage / Niveau, tableau des lignes avec « Ouvrir › ». Configurer et Produire sont dans
l'onglet de chaque ligne. Pas de consommation affichée sur la page (D917). Bannière de l'Assembleuse provisoire (Q-ING22) ;
stockage commun aux deux bâtiments dans la maquette seulement (Q-ING21). Rien n'est codé.

**D347 · 14/12/2026 · Les tapis tournent** (Jonathan, 14/12 : « un design pour les tapis qui tournent vers la case d'à côté ») :
un tapis nourri par un seul côté se dessine en virage vers sa sortie (quart d'anneau, chevrons qui suivent la courbe). Le
fonctionnement ne change pas : un tapis prenait déjà par le côté. Rien n'est codé.

**D348 · 14/12/2026 · Façonneuse : une machine refuse ce qu'elle ne peut pas utiliser ; entrée et sortie à placer ; Poubelle**
(Jonathan, 14/12) : une machine ne laisse pas passer un élément qu'elle ne peut pas utiliser (Presse = ½ lingot seulement,
Tréfileuse = ¼, Moule à vis = ⅛, Découpeuse = au moins ¼, aucune ne reprend une pièce finie) ; ce refus est une cause d'arrêt.
Une machine à deux sorties doit avoir ses conditions d'entrée et ses conditions de sortie valides : si l'une des deux sorties
de la Découpeuse ne donne sur rien, la ligne ne démarre pas (de même pour tout tapis ou machine). Nouvelle machine
**Poubelle** pour jeter (le métal jeté part en débris, Q-ING24). L'entrée s'appelle « Entrée » (plus « Fonderie ») ; l'entrée et
la sortie sont des cases qu'on place et déplace (Façonneuse et Assembleuse). La sortie ne prend que le produit voulu. Rien n'est codé.

**D349 · 14/12/2026 · Une machine posée sur une ligne ne sert pas aux autres** (Jonathan, 14/12) : le stock acheté est partagé
par le bâtiment, mais une machine posée sur la ligne 1 n'est plus libre pour la ligne 2 (répond à Q-ING17). Le rayon affiche les
machines libres ; poser, charger l'exemple, annuler ou rétablir au-delà est refusé. Rien n'est codé.

**D350 · 14/12/2026 · Le produit voulu filtre le lingot de l'entrée** (Jonathan, 14/12 : « on peut pas faire des vis en
cuivre ») : on choisit d'abord ce qu'on veut faire sortir, puis le lingot à traiter (fer ou cuivre, choisi à la Fonderie) parmi
ceux que ce produit permet. Provisoire : vis en fer ; plaques, fils, plaques et fils en fer ou en cuivre (Q-ING23). Rien n'est codé.

**D351 · 14/12/2026 · Tapis droit qui reçoit par le côté** (Jonathan, 14/12) : un tapis droit nourri aussi par un côté montre un
raccord sur ce côté (rebord ouvert, petit chevron) ; un tapis nourri seulement par un côté reste en virage (D347). Rien n'est codé.

**D352 · 14/12/2026 · Bouton du test refait** (autocritique demandée par Jonathan, 14/12) : le gros bouton rond « Lancer » devient
un bouton rectangulaire « Regarder le test » qui dit son état (pause, reprendre, revoir, test impossible), avec l'avancement du
test, « Un pas », « Début » et « Vitesse » écrits en toutes lettres. Il ne se confond plus avec « Produire ». Rien n'est codé.

**D353 · 14/12/2026 · Un métal par produit** (Jonathan, 14/12, Q-ING23) : vis et plaques en fer, fils en cuivre seulement ; plus de
produit « plaques et fils » mélangé. Le produit voulu fixe le lingot de l'entrée. Les produits ajoutés par D355 sont en fer
(provisoire). Le métal jeté à la Poubelle part en débris de métal (Q-ING24, confirme D348). Rien n'est codé.

**D354 · 14/12/2026 · La forme du bloc compte : Tronçonneuse et Refendeuse** (Jonathan, 14/12, Q-ING2 et Q-ING20) : un lingot =
2 × 4 cubes. La **Tronçonneuse** coupe en travers (lingot → deux blocs 2 × 2 pour la Presse), la **Refendeuse** dans la longueur
(lingot → deux barres 1 × 4). Une barre = 4 cubes alignés et peut sortir telle quelle (produit « Barres »). 2 × 1 = fil
(Tréfileuse), 1 × 1 = vis. Les deux machines remplacent la Découpeuse. Rien n'est codé.

**D355 · 14/12/2026 · Formeuse à matrices, tuyaux et poutres** (Jonathan, 14/12) : le Moule à vis devient la **Formeuse**, dans
laquelle on insère une matrice : Matrice Vis (un cube), Matrice Disque (ne prend que des plaques → disque cranté). Nouveaux produits
voulus par Jonathan « comme Satisfactory » : tuyaux (plaque roulée) et poutres (lingot entier profilé) ; choix provisoire : ce sont
deux matrices de la Formeuse (Tuyau, Poutre) plutôt que deux machines (Q-ING25). Rien n'est codé.

**D356 · 14/12/2026 · Temps et coût d'une production** (Jonathan, 14/12, Q-ING5) : le coût en MW et CPU dépend des machines
utilisées ; le temps dépend d'une valeur de base de la pièce attendue, de la surface utilisée et du niveau du bâtiment. Formule et
valeurs de base provisoires dans la maquette (Q-ING26). Rien n'est codé.

**D357 · 14/12/2026 · Réponses diverses sur les lignes** (Jonathan, 14/12) : les pièces passent de la Façonneuse à l'Assembleuse
par l'Entrepôt (Q-ING21) ; on peut reconfigurer une ligne pendant qu'elle produit, la production en cours garde l'ancienne
sauvegarde (Q-ING19) ; une machine retirée revient aussitôt au stock (Q-ING6) ; le CPU des bras vient du personnel du bâtiment
(Q-ING18) ; chacun monte ses lignes, pas de partage de configuration pour l'instant (Q-ING8) ; classement planétaire par produit
de la meilleure ligne de chaque Worker (Q-ING7). Bannière de l'Assembleuse : image libre trouvée en ligne, à proposer (Q-ING22).
Rien n'est codé.

**D358 · 14/12/2026 · Les Workers fabriquent les machines, par générations** (Jonathan, 14/12, Q-ING9 et Q-ING16) : les produits
de l'Assembleuse viennent des recettes du jeu ; il y a des générations de machines que les Workers pourront produire eux-mêmes
(exemple : la Façonneuse fait un disque cranté et des plaques, avec des vis et de l'électronique on assemble une découpeuse),
dans l'esprit de Satisfactory. On peut aussi les acheter à une nouvelle enseigne industrielle de la Métropole. À détailler
(liste des pièces et des générations, enseigne et prix). Rien n'est codé.

**D359 · 14/12/2026 · Mains vides ; débris de chaque métal ; tapis = surface** (Jonathan, 14/12) : on doit pouvoir n'avoir rien
dans les mains (un second clic sur la machine tenue, ou Échap, la repose ; plus rien n'est pris au départ). Il y a des débris de
tous les métaux (débris de fer, de cuivre ; une pièce bimétal jetée donnera des débris mélangés). Mettre plein de tapis n'est pas
économe : la surface allonge le temps (D356) et les tapis prennent des MW ; l'exemple du tuto devient compact. Rien n'est codé.

**D360 · 14/12/2026 · Essai de la superposition (à confirmer, Q-ING31)** (idée de Jonathan, « pas sûr que ce soit bon ») : le
lingot est épais, deux couches de 4 × 2 (16 cubes). Les pièces fines font une couche (vis 1 × 1 × 1, fil 2 × 1 × 1, plaque
2 × 2 × 1, barre 4 × 1 × 1 ; disque et tuyau viennent de la plaque) ; seule la poutre garde les deux couches (lingot entier).
Machines : **Dédoubleuse** (sépare les couches), **Empileuse** (pose un bloc sur un autre), **Soudeuse** (soude deux blocs côte à
côte), **Fraiseuse à réglage** (retire des rangées). **IPN** : 4 lingots, deux soudés devant, deux de ces blocs empilés
(4 × 4 × 4), puis la Fraiseuse retire les deux rangées du milieu de chaque côté : ailes de 4, âme de 2, 48 cubes, 16 en débris.
Le bimétal n'est pas à la Façonneuse : l'Assembleuse mariera plaque de métal et circuit électronique. Plateau vu à 35° (vue
penchée sur tout le plateau). Rien n'est codé.

**D361 · 14/12/2026 · Peu de machines, plusieurs façons de s'en servir** (Jonathan, 14/12 : « condenser les machines pour les
exploiter selon différents sens plutôt que d'en avoir plusieurs ») : la Façonneuse passe de dix machines à quatre machines à
réglages. **Coupeuse** (en travers, dans la longueur, dans l'épaisseur ; remplace Tronçonneuse, Refendeuse, Dédoubleuse),
**Jointeuse** (dessus, à côté ; remplace Empileuse et Soudeuse), **Formeuse** (matrices Vis, Fil, Disque, Tuyau, Poutre ; la
Tréfileuse devient la matrice Fil), **Fraiseuse** (Profil I, Vis, Disque, Poutre). La Presse disparaît : la plaque 2 × 2 × 1 sort
telle quelle de la Coupeuse, comme la barre. Les réglages s'ouvrent sur la machine dès qu'on la pose ; un clic sur une machine
posée les rouvre (avec Tourner, Retirer). Maquette v10 ; à confirmer (Q-ING34, Q-ING35).

**D362 · 14/12/2026 · Une recette, plusieurs chemins** (Jonathan : « il faut qu'une recette puisse se créer avec plusieurs
machines différentes, rares seront les Workers à posséder toutes les machines ») : chaque produit liste ses chemins avec les
machines qu'ils demandent (vis : Formeuse ou Fraiseuse ; plaques et barres : Coupeuse seule ; poutre : Formeuse ou Fraiseuse).
La Fraiseuse est plus lente et plus gourmande que la Formeuse. La fiche dit au Worker s'il a les machines d'un chemin.
Autres doublures à décider (Q-ING36).

**D363 · 14/12/2026 · Interface de la Façonneuse (v10)** (Jonathan) : l'entrée est un sas iris qui s'ouvre quand le lingot
monte ; les tapis ont du relief ; le pupitre « Flux de la ligne » est retiré, le test et les mesures sont condensés dans la fiche
à droite (temps, pièces, débris, MW, surface, machines, comparés à la sauvegarde) ; mode d'emploi retiré (Façonneuse et
Assembleuse). Plateau 16 × 15. La sortie en sas reste une question (Q-ING37).

**D364 · 14/12/2026 · Autocritique de la v10, appliquée en v11** (Jonathan : « les machines ont l'air très plates ; fais une
autocritique puis applique tes recommandations ») : la caméra tourne un peu vers la droite pour qu'on voie le flanc des machines
et des blocs ; chaque machine a sa silhouette (Coupeuse : disque debout dans sa fente ; Jointeuse : portique et tête de
soudure ; Formeuse : presse en C dont le piston descend ; Fraiseuse : colonne, bras et broche) ; effets adoucis. Maniabilité :
glisser une machine posée la déplace avec son sens et son réglage ; la molette tourne la machine tenue ou choisie. Recettes : la
Fraiseuse devient un vrai compromis (vis dans un bloc 1 × 1 × 2, disque dans un bloc 2 × 2 × 2 : pas de dédoublage, une machine
et des tapis en moins, mais la moitié du métal en débris) ; les chemins affichent les chiffres de leur exemple. Questions
Q-ING38 (ce compromis) et Q-ING39 (Coupeuse « en quatre »).

**D365 · 14/12/2026 · Entrée sans sas** (Jonathan : « je préférais le design d'entrée précédent ») : retour de la case
« ENTRÉE » d'avant la v10 (flèche, métal) ; le sas iris est retiré, la question d'une sortie en sas (Q-ING37) tombe.

**D366 · 14/12/2026 · Façonneuse en conditions réelles** (Jonathan : « le Worker n'aura au début qu'une ou deux machines ;
la poubelle est illimitée ») : la maquette part d'un Worker débutant (2 Coupeuses, 1 Formeuse avec ses matrices, 24 tapis) ;
un bouton « Équipé » garde l'ancien stock pour comparer. La poubelle est illimitée. Les montages d'exemple tiennent dans ce
stock : plaques et barres (deux Coupeuses), disques (deux Coupeuses et la Formeuse), poutres (la Formeuse seule) ; l'exemple
du tuto devient les plaques. Le stock reste commun à toutes les lignes (Q-ING40), le stock de départ est provisoire (Q-ING41).

**D367 · 14/12/2026 · Sortie d'abord, puis entrée** (Jonathan) : une ligne neuve se configure par la sortie (on y choisit le
produit, son icône s'affiche dessus), puis par l'entrée (on y choisit le lingot, qui s'affiche dessus) ; avant, aucune
machine ne se pose. Plus de choix du produit ni du métal dans la colonne de droite : un clic sur la sortie ou l'entrée les
rouvre.

**D368 · 14/12/2026 · Page de la Façonneuse (v12)** (Jonathan) : plateau moins incliné, sans grille de page derrière lui ;
Nouveautés et Questions retirées des pages (elles restent dans le LISEZMOI) ; la colonne de droite ne garde que la taille
attendue de la pièce, le plan du lingot et les chemins ; le test et les mesures passent dans une barre sous le plateau. La barre
d'outils (Sélection, Retirer, Sens, Tourner, Annuler, Rétablir, Vider) est séparée de la barre des machines. Tout élément
(machine, tapis, entrée) se choisit d'un clic et s'oriente au clavier : flèches = sens, R = quart de tour, Suppr = retirer.

**D369 · 14/12/2026 · Un débutant, une ligne** (Jonathan : « oui, un Worker débutant n'aura qu'une ligne pour commencer ») :
c'est la règle de D339 (une ligne à la construction du bâtiment, une de plus tous les 10 niveaux). Dans la maquette, « Débutant » =
bâtiment niveau 1 (une ligne), « Équipé » = niveau 25 (trois lignes). Q-ING40 répondue.

**D370 · 14/12/2026 · Stock de départ** (Jonathan : « le stock de départ doit contenir aussi des tapis ») : 16 tapis, 2 Trieurs,
1 Coupeuse Gen. 1, 1 Formeuse Gen. 1 (toutes ses matrices), poubelle illimitée. Les chemins comptent aussi les tapis qui manquent.
Chiffres provisoires (Q-ING41 reste ouverte pour les quantités).

**D371 · 14/12/2026 · Générations de machines** (Jonathan : « il existe des machines de différentes générations qui offrent des
configurations différentes, ex. Coupeuse Gen. 1 une sortie, Gen. 2 deux sorties ») : chaque machine a une Gen. 1 et une Gen. 2
(fabriquées par les Workers, déjà validé). Coupeuse : Gen. 1 = une case, une sortie, les deux moitiés sortent l'une après l'autre ;
Gen. 2 = deux cases, deux sorties en parallèle. Formeuse : Gen. 1 = une matrice ; Gen. 2 = deux matrices montées, elle prend
l'une ou l'autre forme. Jointeuse : Gen. 1 = dessus seulement ; Gen. 2 = dessus ou à côté. Fraiseuse : Gen. 1 = vis, disque,
poutre ; Gen. 2 = + profil I, plus rapide. L'IPN demande donc la Gen. 2. Chiffres provisoires (Q-ING42).

**D372 · 14/12/2026 · Peu de machines : boucles de recoupe** (Jonathan : « on n'aura pas de grande quantité de matière au début, ni
beaucoup de machines, il faut imaginer des combinaisons alternatives pour un même résultat ») : deux nouveautés.
1. Le **Trieur**, un tapis à calibre : ce qui a la taille réglée (ou une pièce finie) passe tout droit, le reste part sur sa droite.
2. La matrice **Tôle** de la Formeuse : elle lamine un lingot en tôle 4 × 4 × 1.
Une seule Coupeuse placée dans une boucle avec un Trieur recoupe jusqu'à la bonne taille. Le tapis où la boucle revient la sert
d'abord : rien d'autre n'y entre tant qu'elle n'est pas vide. Si la boucle est trop courte, le test dit de l'allonger.
Exemples : plaques et barres avec le stock du début ; vis avec une Coupeuse et une Fraiseuse, ou sans débris avec deux Coupeuses ;
disques avec une seule Formeuse Gen. 2. Chaque produit a 2 à 4 chemins. Une boucle prend moins de place et d'énergie mais
plus de temps (vis : 458 cycles sur 9 cases et 4,6 MW, contre 143 cycles sur 18 cases et 11,8 MW en Gen. 2).

**D373 · 14/12/2026 · Menu des machines par famille** (Jonathan : « dans le menu Machines, on clique sur la machine qu'on veut et on
accède à un sous-menu avec toutes ses générations et variantes ») : le menu de gauche montre les familles (Tapis, Trieur,
Coupeuse, Jointeuse, Formeuse, Fraiseuse, Poubelle). Un clic ouvre le sous-menu de la famille. Chaque variante y figure, même
celles que le Worker n'a pas, avec :
- son nom et sa génération ;
- ce qui la distingue ;
- son temps et sa puissance ;
- ses machines libres.
Choisir une variante la prend en main. La carte de la famille retient la dernière variante prise : la touche 1 à 7 la reprend
directement.

**D374 · 14/12/2026 · Trieur à gauche ou à droite** (Jonathan) : le Trieur renvoie ce qui ne passe pas à gauche ou à droite, au
choix (dans sa fenêtre, ou touche C). La boucle de recoupe peut donc passer au-dessus ou au-dessous de la ligne. Q-ING43
répondue.

**D375 · 14/12/2026 · Tapis Gen. 2 et autres variantes** (Jonathan : « des tapis Gen. 2 doivent exister ; pousse le concept ») :
- **Tapis rapide** (Gen. 2) : deux cases par cycle, pour les longs retours de boucle. Le montage des disques passe de 299 à
  259 cycles.
- **Aiguilleur** (Gen. 2) : envoie un bloc sur deux tout droit, l'autre sur le côté choisi. Si une voie est prise, il prend
  l'autre. Il sert à partager le travail entre deux branches : deux paires de Coupeuses Gen. 1 font 32 plaques en 46 cycles,
  contre 70 pour une seule paire (Q-ING33 « aiguilleur » répondue).
- **Coupeuse double** (Gen. 2, Q-ING39) : deux lames, en quatre d'un coup (T+É, T+L ou L+É). Une seule machine fait les plaques
  en 51 cycles sur 4 cases.
Chiffres provisoires (Q-ING42).

**D376 · 14/12/2026 · Sous-menu dans la colonne** (Jonathan : « j'aurais préféré que le sous-menu s'ouvre dans la colonne et non dans
une fenêtre à côté ») : les sortes d'une famille s'ouvrent sous les cartes, dans la colonne Machines. Une famille d'une seule
sorte se prend d'un clic, sans sous-menu.

**D377 · 14/12/2026 · La surprise de découvrir** (Jonathan : « il ne faut pas mettre les machines qu'il n'a pas encore ») : le menu,
le sous-menu et les chemins de la fiche ne montrent que les sortes que le Worker possède. Un chemin qui demande une machine
inconnue n'apparaît pas. S'il n'en reste aucun, la fiche dit : « de nouvelles machines t'en ouvriront ».

**D378 · 14/12/2026 · Le Trieur est pour le haut niveau** (Jonathan : « le trieur aide beaucoup trop, ce sera à réserver au haut
niveau ») : il n'est plus dans le stock de départ, qui redevient deux Coupeuses Gen. 1, une Formeuse Gen. 1 et 16 tapis (tuto :
plaques avec deux Coupeuses). Le niveau exact où il arrive reste à fixer (Q-ING46).

**D379 · 14/12/2026 · Le Pont, pas de tampon** (Jonathan) : le Pont est un tapis Gen. 2 où deux flux se croisent. Ce qui va dans son
sens passe sur le tablier, ce qui va en travers passe dessous, et chaque bloc file tout droit. Exemple : la boucle de recoupe
remonte à travers la ligne. Pas de tampon.

**D380 · 14/12/2026 · Tôle 6 × 4 × 1** (Jonathan : « la tôle doit être 6 de long × 4 de large × 1 de haut ») : 24 cubes, plus qu'un
lingot (16). La Formeuse (Tôle) garde donc trois lingots pour en faire deux tôles, sans rien perdre ; un compteur « 1 / 3 »
s'affiche sur elle. Choix provisoire (Q-ING47).
Une longueur de 6 ne se coupe pas en deux moitiés paires : la Coupeuse gagne le réglage « Tranche de 2 » (6 → 2 + 4,
4 → 2 + 2). Le test passe à 12 lingots, multiple de 3 (tôle) et de 4 (IPN).
Les barres et les fils ne se font plus depuis la tôle : ces deux chemins et leurs exemples sont retirés.

**D381 · 14/12/2026 · La perte d'abord** (Jonathan : « je veux que la progression se fasse en réduisant la perte ; il faut que le
joueur ait de la perte, puis qu'il améliore petit à petit pour produire davantage avec ce qu'il a, avant de multiplier son
infrastructure ») : la perte est la mesure principale d'une ligne, en % du métal (quartiers qui n'arrivent pas à la sortie).
Piste retenue : la perte géométrique (le lingot ne tombe pas juste). Une ligne de débutant perd ; la progression consiste à
perdre moins.

**D382 · 14/12/2026 · Façonneuse : système de formes** (Jonathan : « reproduis fidèlement le système de shapez2 ; le lingot a un
plateau, un bourrelet en dessous ») :
- **Les pièces.** Une pièce est faite de couches, 4 au plus. Chaque couche a 4 quartiers : NE, SE, SO, NO. Chaque quartier a une
  forme et une teinte.
- **Le code.** On l'écrit couche par couche, du bas vers le haut, séparées par « : » ; ex. RuRu---- ou P-P-P-P-:RuRuRuRu.
- **Les formes.** R carré (fer), C arrondi (cuivre), S pointe, W biseau, P tenon, c émail. Teintes : brut, rouge, vert, bleu,
  cyan, magenta, jaune, blanc, noir.
- **Les règles, reprises telles quelles.**
  - Gravité : rien ne flotte.
  - L'émail est fragile : il se brise s'il tombe ou s'il est coupé.
  - Les tenons soutiennent sans lier.
  - Les couches au-delà de 4 sont jetées.
  - La coupe se fait toujours entre est et ouest : les pièces gardent leur orientation.
- **Les machines.** Rogneuse (détruit l'ouest), Coupeuse (deux sorties), Échangeuse (échange les moitiés ouest), Tourneuses
  (¼ horaire en Gen. 1 ; ¼ dans les deux sens et ½ tour en Gen. 2), Empileuse (dessous par l'arrière, dessus par un côté),
  Tenonneuse, Anodiseuse (teint la couche du dessus), Émailleuse (comble vides et tenons d'émail).
- **Les bains.** Pompes rouge, vert ou bleu ; tuyaux ; Mélangeur, avec la table des mélanges reprise. Les machines à bain se
  nourrissent par un côté.
- **Le lingot.** Une couche de 4 quartiers (RuRuRuRu pour le fer, CuCuCuCu pour le cuivre), posée comme chaque pièce sur un
  plateau sombre à bourrelet.
- **Les produits.** 9 produits (équerres, coins, plaques épaisses, rondelles, plaques rouges, jaunes, bicolores, équerres
  émaillées, socles à tenons) ; 14 montages d'exemple.
- **Ce qui part.** Formeuse, Fraiseuse et Jointeuse sont retirées de la maquette ; le Trieur laisse passer le produit attendu.
- **Ce qui reste à Fondation.** Les noms, le dessin et la charte : seules les règles sont reprises.

**D383 · 14/12/2026 · Progression du débutant** (choix provisoire, Q-ING49) :
- **Stock de départ.** Deux Rogneuses, deux Tourneuses Gen. 1, une Empileuse, un Aiguilleur et 16 tapis.
- **Le tuto.** Équerres avec une Rogneuse : 50 % de perte.
- **Perdre moins.** La Coupeuse (Gen. 2) ne perd rien : Coupeuse et deux Tourneuses font 2 équerres par lingot au lieu de 1.
- **Multiplier ensuite.** Deux Rogneuses derrière un Aiguilleur vont plus vite, mais perdent toujours 50 %.
- **Les coins.** 75 % de perte avec les Rogneuses, 0 % avec trois Coupeuses et cinq Tourneuses.

**D384 · 14/12/2026 · Façonneuse : plateau rectangulaire** (Jonathan : « il faut travailler sur un plateau rectangulaire, avec une entrée en
lingot, un rectangle à deux étages ») :
- **Le plateau.** 4 colonnes (ouest → est) sur 2 rangées (nord, sud), 4 étages au plus ; une case = un cube de métal, de tenon ou d'émail.
- **Le lingot.** Il remplit le plateau sur deux étages : 4 × 2 × 2 = 16 cubes.
- **Les règles de D382 restent** : gravité, émail, tenons, plafond de 4 étages, Rogneuse (détruit l'ouest), Coupeuse (ouest | est,
  Gen. 2), Échangeuse, Empileuse, Tenonneuse.
- **Ce qui change avec le rectangle.**
  - La Tourneuse ne fait plus qu'un demi-tour : l'ouest passe à l'est, le nord au sud.
  - Nouvelles machines : Refendeuse (coupe nord | sud, Gen. 1), Dédoubleuse (sépare l'étage du bas du reste, Gen. 1) et Centreuse
    (ramène d'une colonne vers le milieu une pièce tout entière d'un côté, Gen. 2).
  - La sortie accepte la pièce attendue où qu'elle soit sur le plateau.
- **Le code d'une pièce.** Les étages du bas vers le haut, séparés par « : » ; dans un étage, la rangée nord puis la rangée sud, séparées
  par « / ».

**D385 · 14/12/2026 · Moules de la Fonderie ; la Façonneuse fait les pièces de l'Assembleuse** (Jonathan : « la fonderie pourra être
configurée avec des moules pour sortir des formes différentes ; de base ce sera un lingot, et avec ça on fait les éléments dont
l'Assembleuse a besoin »). Ce qui est provisoire relève de Q-ING53 à Q-ING55.
- **Les moules.** Le moule de base est le lingot. Dans la maquette, deux autres moules (provisoires) : la plaque coulée (4 × 2 × 1) et le
  cube (2 × 2 × 2, au milieu du plateau). Un Worker débutant n'a que le lingot.
- **Les produits.** Ce sont les pièces de l'Assembleuse. Ils remplacent les 9 produits de D382.

  | Pièce | Taille | Métal |
  |---|---|---|
  | Plaque | 2 × 2 × 1 | fer |
  | Barre | 4 × 1 × 1 | fer |
  | Fil | 4 × 1 × 1 | cuivre |
  | Vis | un cube sur un tenon | fer |

- **Stock du débutant.** 2 Rogneuses, 1 Refendeuse, 1 Dédoubleuse, 1 Tourneuse, 1 Empileuse, 1 Aiguilleur, 16 tapis. Pas de Coupeuse,
  qui vient avec la Gen. 2.
- **La perte (rien n'est imposé).**

  | Pièce | Montage | Perte |
  |---|---|---|
  | Plaques | Rogneuse | 50 % |
  | Plaques | Coupeuse | 0 % |
  | Plaques | moule plat | 0 %, deux fois moins de gestes |
  | Barres | une moitié à la poubelle | 50 % |
  | Barres | les deux moitiés vers la même Dédoubleuse | 0 % (ce que le débutant peut faire seul) |
  | Vis | Rogneuses | 75 % |
  | Vis | Coupeuses | 0 %, mais lent |
  | Vis | moule cube | 0 %, deux fois plus vite |

- **Ce qui sort de la maquette.** Les bains (pompes, mélangeur) restent dans le moteur mais ne sont plus dans les stocks : aucune pièce
  de l'Assembleuse n'est teinte (Q-ING51).

**D386 · 14/12/2026 · Les formes de shapez2 deviennent des moules de la Fonderie** (Jonathan : « garde-les pour la Fonderie, ce
seront des entrées potentielles de la Façonneuse ; le plateau doit être adapté à la forme de la pièce de départ ») :
- **Les moules.** Lingot (rectangle 4 × 2), Disque, Carré, Étoile, Moulin. Le lingot reste le moule de base ; un débutant n'a que lui.
- **Les plateaux.** Le plateau suit la forme de départ : un rectangle de 4 × 2 cases pour le lingot ; pour les autres moules, un rond,
  un carré, une étoile ou un moulin en 8 secteurs de 45°. Les moitiés et les étages gardent ce plateau jusqu'à la sortie.
- **Les produits.**

  | Produit | Moule | Métal | Peinture |
  |---|---|---|---|
  | Plaques, barres, vis | lingot | fer | — |
  | Fils | lingot | cuivre | — |
  | Disques, demi-disques | disque | fer | — |
  | Engrenages | étoile | fer | — |
  | Hélices | moulin | cuivre | — |
  | Plaques rouges | lingot | fer | rouge |
  | Disques jaunes | disque | cuivre | jaune (mélange rouge + vert) |

- **À la sortie.** Une pièce du lingot est acceptée où qu'elle soit sur le plateau, une pièce ronde dans n'importe quel sens.
- **La sortie ne propose** que les produits dont le Worker a le moule (et un Peintre s'il faut teindre) : le reste est une surprise.
- Ces produits sont provisoires (Q-ING57).

**D387 · 14/12/2026 · Seize cubes par coulée** (Jonathan : « si avec le lingot on est à 16 cubes, il faut que chaque forme donne
autant au départ, pour que, s'il y a des rejets, on soit toujours sur 16 ») :
- Chaque moule donne 8 cases par étage sur 2 étages, soit 16 cubes : le lingot fait 4 × 2 × 2, les autres 8 secteurs × 2.
- La perte se compte toujours sur 16. Remplace les moules « plaque coulée » et « cube » de D385, qui en donnaient 8.

**D388 · 14/12/2026 · Peu de machines, plus de réglages** (Jonathan : « il faut essayer de ne pas avoir 50 machines et plutôt donner
plus de possibilités aux machines » ; « il faut prendre en compte la peinture et le mélange des couleurs ») :
- **Huit familles** : Tapis, Aiguilleur, Coupeuse, Tourneuse, Empileuse, Peintre, Bains (Pompe, Tuyau, Mélangeur), Poubelle.

  | Machine | Gen. 1 | Gen. 2 |
  |---|---|---|
  | Coupeuse | garde l'est ou le nord ; l'autre moitié part en débris | ouest \| est ou nord \| sud en gardant tout, ou échanger les moitiés ouest |
  | Tourneuse | ¼ de tour (rond) ou demi-tour | aussi l'autre sens, ⅛ de tour, ou recentrer (lingot) |
  | Empileuse | dépiler (le bas devant, le reste sur le côté) ou empiler | aussi poser des tenons |
  | Peintre | teint le dessus | aussi tout teindre, ou émailler |
  | Aiguilleur | une pièce sur deux | aussi trier : remplace le Trieur |

- **Ce qui disparaît** : Rogneuse, Refendeuse, Dédoubleuse, Centreuse, Échangeuse, Tenonneuse, Anodiseuse, Émailleuse et Trieur
  deviennent des réglages.
- **La peinture revient**, avec ses Pompes (rouge, vert, bleu) et le Mélangeur (table des mélanges de D382).
- **Le stock du débutant** : 2 Coupeuses Gen. 1, 1 Tourneuse, 1 Empileuse, 1 Aiguilleur, 16 tapis.
- **La perte** :

  | Produit | Gen. 1 | Gen. 2 |
  |---|---|---|
  | Plaques, barres, demi-disques | 50 % | 0 % |
  | Vis | 88 % | 0 % (596 cycles) |

- Avec le bon moule, disques, engrenages et hélices ne perdent rien.
- **L'animation** :
  - la coulée arrive chaude (orange) et refroidit ;
  - la pièce s'ouvre sous la lame, et la seconde moitié glisse vers la seconde case ;
  - la moitié perdue tombe de la table ;
  - la Tourneuse fait tourner la pièce ;
  - l'Empileuse soulève l'étage du haut ;
  - le Peintre colore la pièce peu à peu ;
  - les pièces glissent à vitesse constante, et chaque livraison affiche « +1 ».

**D389 · 16/12/2026 · La Formeuse à matrices revient ; clic droit ; grille de fond** (Jonathan : « il faut remettre la Formeuse
avec la matrice » ; « quand je clique droit, ça déséquipe ce que j'avais en main, puis si je n'ai rien en main, ça retire l'élément
sélectionné du plateau » ; « étends la grille en fond et rends-la un peu plus sombre pour les cases inutilisables ») :
- **La Formeuse** presse dans sa matrice le nombre de cubes voulu, pris par le haut de la pièce. La pièce formée sort devant, sur le
  plateau de la matrice, encore chaude.

  | Matrice | Cubes pressés | Gen. |
  |---|---|---|
  | Disque | 8 | 1 et 2 |
  | Barre (ou fil) | 4 | 1 et 2 |
  | Vis (sur son tenon) | 1 | 1 et 2 |
  | Engrenage | 8 | 2 |
  | Hélice | 8 | 2 |

  - Gen. 1 : le reste du métal part en débris. Gen. 2 : il sort sur le côté choisi, rien de perdu.
  - Une pièce qui n'a pas assez de cubes pour la matrice est refusée.
  - Un Worker sans moule peut donc faire des pièces rondes. La sortie propose les produits d'une matrice qu'il possède.
  - Le débutant reçoit une Formeuse Gen. 1.
  - Les chemins :

    | Produit | Machines | Perte |
    |---|---|---|
    | Disques | Formeuse Gen. 1 | 50 % |
    | Disques | 2 Formeuses Gen. 2 | 0 % |
    | Engrenages | 2 Formeuses Gen. 2 | 0 % |
    | Barres | Formeuse Gen. 1 | 75 % |

- **Clic droit** : il lâche ce qu'on tient (machine ou Retirer). Les mains vides, il retire ce qui est sous la souris, sinon l'élément
  choisi. Il en va de même sur l'Assembleuse (lâcher, puis retirer la case).
- **La grille** continue sous toute la zone de travail. Les cases hors de la ligne sont plus sombres, et un liseré marque le bord
  de la ligne.

**D390 · 16/12/2026 · Matrice Plaque ; raccourcis entre crochets** (Jonathan : « la Formeuse doit avoir une matrice Plaque » ;
« quand tu mets un raccourci, mets-le entre [ ] ») :
- **La matrice Plaque** presse 4 cubes en plaque 2 × 2 × 1. Elle existe en Gen. 1 et en Gen. 2, et sert aussi aux plaques rouges.

  | Montage | Plaques par lingot | Perte |
  |---|---|---|
  | 1 Formeuse Gen. 1 | 1 | 75 % |
  | 4 Formeuses Gen. 2 en escalier | 4 | 0 % (61 cycles) |

  Le Worker équipé reçoit une quatrième Formeuse Gen. 2.
- **Les raccourcis** s'affichent partout entre crochets : [Échap], [Suppr], [R], [1]…[9], [Ctrl+Z], [Maj] + clic. Cela vaut
  pour les touches des cartes de machines, les infobulles et la ligne d'aide.

**D391 · 16/12/2026 · Plaque 8 × 4 × 1, Presse, mariage, plusieurs chemins** (Jonathan : « une plaque doit faire 4 de large,
8 de long et 1 de haut » ; « ajoute la presse : une presse écrase un étage, ce qui reporte les cubes de l'étage dans l'étage
inférieur » ; « il faut plusieurs moyens de faire une plaque : marier plusieurs lingots entre eux puis couper dans la tranche ;
le jeu doit proposer plusieurs solutions, plus ou moins optimisées, et le Worker se débrouille avec les machines qu'il a ») :
- **Le plateau du lingot** passe à 8 colonnes × 4 rangées. Le lingot (4 × 2 × 2, 16 cubes, D387) est posé au milieu ; les moules
  ronds gardent 8 secteurs. Les coupes restent au milieu du plateau, donc barres, fils et vis ne changent pas.
- **La plaque** fait 8 × 4 × 1 = 32 cubes, soit deux coulées. La plaque rouge aussi.
- **La Presse** (Gen. 1) écrase l'étage du haut dans celui du dessous. Chaque cube va dans la case libre la plus proche, en
  s'écartant du milieu. Deux réglages : en largeur (vers le nord et le sud ; un lingot devient 4 × 4 × 1) ou en longueur (vers
  l'ouest et l'est ; 8 × 2 × 1). Elle ne prend que les pièces du lingot, et ce qui sort du plateau part en débris.
- **Marier** : l'Empileuse pose la pièce venue du côté contre celle venue de l'arrière. Gen. 1 : bout à bout (deux lingots font
  8 × 2 × 2). Gen. 2 : aussi côte à côte. Ce qui dépasse du plateau part en débris.
- **La matrice Plaque** de la Formeuse presse 32 cubes, donc deux lingots mariés.
- **Les chemins de la plaque** (aucun ne perd de métal ; machines, surface et énergie diffèrent) :

  | Chemin | Machines | Cases | MW |
  |---|---|---|---|
  | Presse en largeur, puis marier bout à bout | Presse, Aiguilleur, Empileuse | 8 | 3,8 |
  | Marier bout à bout, puis Presse en largeur | Aiguilleur, Empileuse, Presse | 8 | 3,8 |
  | Marier, couper dans la tranche (dépiler), remarier côte à côte (sans Presse) | Aiguilleur, 2 Empileuses, Empileuse Gen. 2 | 13 | 5,2 |
  | Marier, puis Formeuse (matrice Plaque) | Aiguilleur, Empileuse, Formeuse : le stock du début | 8 | 3,5 |

- **Ce qui part** : les anciennes plaques 2 × 2 × 1 et leurs montages. Le tuto devient « Barres · Gen. 1 », et la ligne 1 du
  débutant fait des plaques avec son stock.

**D392 · 16/12/2026 · Forme unique ; l'Empileuse accumule** (Jonathan : « fais un bouton pour que je ne voie pas les cubes mais
une forme unique » ; « l'Empileuse n'a pas besoin de faire rentrer par plusieurs côtés : elle accumule jusqu'à avoir le stock
nécessaire. Il ne faut pas qu'elle puisse prendre des cubes en nombre différent ou de forme différente ») :
- **Forme unique** : un bouton de la barre d'outils, avec la touche [F], montre chaque pièce d'un seul bloc, sans les arêtes de
  ses cubes. Il vaut pour le plateau, la fiche et les vignettes, et le choix est gardé d'une visite à l'autre.
- **L'Empileuse** (empiler, marier) prend tout par l'arrière. Elle garde la première pièce et attend la suivante. Elle refuse une
  pièce qui n'est pas identique (forme, nombre de cubes, métal) : la ligne s'arrête et dit pourquoi.
- **Les montages des plaques** perdent leur Aiguilleur et leur boucle de côté :

  | Chemin | Cases | MW | Cycles |
  |---|---|---|---|
  | Presse puis marier | 3 | 3,1 | 53 |
  | Marier puis Presse | 3 | 3,1 | 53 |
  | Couper dans la tranche | 7 | 4,4 | 59 |
  | Formeuse | 3 | 2,8 | 52 |

  Aucun ne perd de métal.

**D393 · 16/12/2026 · Cap de la maquette : la Façonneuse d'abord ; moules, débouchés, peinture** (Jonathan, en réponse aux
questions bloquantes, après le choix de poursuivre la maquette plutôt que d'intégrer) :
- **La Façonneuse d'abord.** On fait d'abord le catalogue complet de ce que la Façonneuse peut produire. Les recettes de
  l'Assembleuse viendront ensuite, une fois tous ces éléments connus.
- **Les formes et les moules.** La Fonderie sort toutes les formes de base de shapez2 (rond, carré, étoile, moulin) en plus du
  lingot. Certaines formes sont plus efficaces que d'autres pour une pièce donnée (par exemple, le rond pour les engrenages).
- **L'origine des moules.** Très peu s'achètent. D'autres se trouvent en ramassant des épaves et d'autres choses sur la carte.
  Les Workers avancés en fabriquent à l'Assembleuse. Le but : que chaque Worker vive une expérience différente.
- **Les débouchés du stock.**
  - remplir le plus vite possible les commandes publiques de la Capitale (une course) ;
  - vendre aux traders, qui revendent dans leur boutique ;
  - passer des annonces pour vendre ;
  - s'en servir pour produire des machines plus complexes.
- **La peinture** sert aux commandes des marques, et aux recettes qui demandent une couleur précise (exemple : rouleau de câble
  électrique bleu ou rouge pour l'électricité). On la garde.
- **Questions closes ou caduques** : Q-ING25, 30, 32, 35, 36, 38, 46, 47, 48 et 49 (Fraiseuse, Trieur, Rogneuses, tôle, tuyaux et
  poutres n'existent plus) ; Q-ING53 et 58 (moules), Q-ING55 et 59 (peinture et émail gardés), Q-ING57 (produits : le catalogue
  de la Façonneuse d'abord).

**D394 · 16/12/2026 · Catalogue de la Façonneuse : une pièce optimale par moule** (Jonathan : « tu peux le développer encore pour
qu'on ait au moins une pièce dans chaque forme de moule qui soit optimale ? ») :
- **La règle des matrices.** La Formeuse presse d'abord les cubes qui tombent dans l'empreinte de sa matrice, puis les plus
  hauts. La pièce garde la forme de ses cubes. Des cubes ronds font un engrenage rond ; des cubes carrés font un engrenage
  carré, que la sortie refuse. Chaque moule a donc ses pièces faciles.

  | Moule | Pièces où il est le meilleur départ |
  |---|---|
  | Lingot | plaque, barre, fil, câbles bleu et rouge, poutre 8 × 1 × 2 (nouvelle), vis |
  | Rond | disque, demi-disque, engrenage (revu : un disque et 4 dents, 12 cubes), rouleaux de câble bleu et rouge (nouveaux) |
  | Carré | écrou (nouveau : 8 secteurs carrés × 1) ; sans ce moule, une Formeuse Gen. 1 en tire un du lingot, avec 50 % de perte |
  | Étoile | croisillon (nouveau : 4 branches × 2, deux par coulée, rien de perdu) |
  | Moulin | hélice |

- **Ce qui disparaît.** Le disque et l'engrenage tirés du lingot par la Formeuse : leurs cubes carrés en font un écrou ou un
  engrenage carré. Les exemples disques_forme1, disques_forme2 et engrenages_forme sont retirés.
- **Les montages.** Un par nouvelle pièce : cables_bleus, cables_rouges, poutres, rouleaux_bleus, rouleaux_rouges, ecrous,
  ecrous_forme et croisillons. L'engrenage est refait. Les 25 montages vont au bout.
- **Toujours provisoires** (Q-ING63) : les noms, les tailles et les temps des nouvelles pièces.

**D395 · 16/12/2026 · Les produits de l'Assembleuse prennent toutes les pièces de la Façonneuse** (Jonathan : « je valide la
liste, mets-la dans la maquette ») :
- **La liste validée** est la proposition v2 de `maquettes/atelier-idees/ingenierie/PRODUITS-ASSEMBLEUSE.md`. Chacune des 17 pièces
  de la Façonneuse y sert au moins une fois. Elle contient :
  - trois pièces intermédiaires : le circuit électronique, le faisceau électrique et la fixation (une vis et un écrou) ;
  - les munitions, les modules de ligne, la pompe, la chaudière et la turbine Gen I, le train, les missiles et les
    contre-mesures ;
  - les machines des lignes (fabriquées par les Workers) ;
  - les moules de la Fonderie : chacun se fabrique avec la pièce qu'il donne le mieux.
- **Dans la maquette (v24)**, trois produits remplacent le stator, la bobine et le support :

  | Produit | Recette | Pas par pièce, un bras |
  |---|---|---|
  | Circuit électronique (exemple du tuto) | plaque percée, 2 câbles bleus soudés, 2 vis | 47 |
  | Pompe Gen I | 2 plaques, une hélice, un engrenage et 2 câbles rouges soudés, 2 fixations vissées | 89 |
  | Coupeuse | 2 plaques, un engrenage et un circuit soudés, 4 vis | 77 |

- **La Visseuse** fixe les vis et les fixations ; la Soudeuse soude tout le reste.
- **Les montages d'exemple sont générés depuis la recette.**
  - La base arrive à gauche ; chaque autre pièce a son entrée, en bas.
  - Un bras sur rail pose la base sur la Soudeuse, y soude les pièces, la porte à la Visseuse, puis la pose sur le tapis de la
    sortie.
- **Toujours provisoires** : les quantités, les prix des pièces, et les autres produits de la liste, qui restent à mettre en
  maquette.

**D396 · 16/12/2026 · Toute la liste de l'Assembleuse dans la maquette** (Jonathan : « autres produits ») :
- **37 produits** de la liste validée (D395), dans la maquette v25, un montage d'exemple chacun :

  | Catégorie | Produits |
  |---|---|
  | Pièces intermédiaires | circuit électronique, faisceau électrique, fixation |
  | Munitions | 7 sortes |
  | Modules de ligne | vidage, ravitaillement |
  | Équipements Gen I | pompe, chaudière, turbine |
  | Train | moteur rail, wagon |
  | Raiders | missiles I et II, contre-mesures I et II |
  | Machines des lignes | tapis, Aiguilleur, Coupeuse, Formeuse et sa matrice, Presse, Tourneuse, Empileuse, Peintre, pompe de bain, Poubelle, bras à vérin |
  | Moules de la Fonderie | disque, carré, étoile, moulin |

- **Rythmes avec un bras**, en pas par pièce : de 29 (munitions de siège, munitions magiques) à 185 (wagon).
- **La fiche** range les produits par catégorie dans une liste. Le bouton « Poser l'exemple » met le montage du produit choisi
  sur la ligne.
- **Hors maquette pour l'instant**, à trancher avec Jonathan :
  - les Gen II et le châssis de train, à qui il faut un plan (un plan est-il une pièce posée sur la ligne ?) ;
  - le carburant du missile (un fluide, que l'Assembleuse ne sait pas encore verser).
- **Stocks d'essai de la maquette** : 36 rails, 3 Soudeuses, 3 Visseuses, et des pièces pour tous les produits.

**D397 · 16/12/2026 · Châssis au Constructeur ; fluides et couleur à l'Assembleuse** (Jonathan : « les châssis sont construits par
le Constructeur, ils demandent de nombreuses pièces électroniques, c'est un tout autre niveau de complexité » ; « oui,
l'Assembleuse peut gérer les fluides et la couleur ») :
- **Les châssis** (dont celui du train) ne sont pas faits à l'Assembleuse. C'est le Constructeur qui les fait, le maillon suivant
  de la chaîne, avec beaucoup de pièces électroniques. Ils sortent de la liste de l'Assembleuse. Q-ING64 reste ouverte
  pour les Gen II, qui demandent un plan.
- **Deux outils automatiques** à l'Assembleuse (maquette v26) :
  - **La Remplisseuse** verse 5 de carburant par pas dans la pièce posée sur elle, jusqu'à 20. La sortie exige la dose exacte
    de la recette : le bras doit laisser la pièce le bon nombre de pas.
  - **Le Peintre** peint toute la pièce de sa couleur : rouge, bleu, vert ou jaune. On en change en cliquant dessus avec le
    Peintre en main. La sortie vérifie la couleur quand la recette la demande.
- **Le missile d'assaut I** prend ses 10 de carburant, qui viennent de l'Entrepôt.
- **Exemple de commande de marque** (D393) : la pompe Gen I bleue.
- **Toujours provisoires** : le débit, la capacité, un seul fluide (le carburant), quatre couleurs, la peinture non comptée.

**D398 · 16/12/2026 · Sortie rejet ; Formeuse à la taille exacte ; plans des Gen. II** (Jonathan : « certaines machines doivent
disposer d'une sortie rejet » ; la Formeuse ne devrait pas accepter 8 × 2 × 2 pour la plaque ; « le plan permet de définir le
produit fini : sans plan de pompe Gen. 2, impossible de faire une pompe Gen. 2, même si on connaît la composition ») :
- **La sortie rejet** (Façonneuse, maquette v27).
  - **Machines** : Coupeuse Gen. 1, Formeuse, Presse, Tourneuse, Empileuse et Peintre.
  - **Ce qu'elle reçoit** (réponse « les deux ») : les pièces que la machine refuse, et les cubes en trop.
  - **Son côté** se règle comme celui de l'Aiguilleur ([C]). L'Empileuse qui dépile envoie son rejet du côté opposé au haut
    dépilé.
  - **Si elle ne donne sur rien** : un refus arrête la ligne, et les cubes en trop partent en débris, comme avant.
  - **À l'écran** : une flèche rouge, pâle quand le rejet ne donne sur rien.
  - **Pas encore** : le trop-plein de la Presse et de l'Empileuse part toujours en débris.
- **La Formeuse à la taille exacte** (réponse « taille exacte ») : une matrice ne prend qu'une pièce aux dimensions de son
  empreinte.
  - Pour le lingot : longueur, largeur et hauteur, dans un sens ou dans l'autre. Pour le rond : le nombre d'étages.
  - Il faut assez de cubes pour remplir l'empreinte, et une pièce de la même géométrie.
  - Ce qui dépasse de l'empreinte part au rejet : les 4 cubes de l'engrenage, le second croisillon.
  - Elle ne change donc plus le volume : changer le volume, c'est le rôle de la Presse.
- **Ce qui disparaît** : trois chemins qui pressaient un volume (plaques par la Formeuse, barre et écrou tirés du lingot par la
  Formeuse Gen. 1), avec leurs montages.
  - La matrice Plaque ne fait plus qu'une finition, sur une plaque déjà 8 × 4 × 1.
  - Le débutant n'a plus de chemin vers la plaque : il lui faut une Presse.
  - La ligne 1 par défaut est l'exemple du tuto (barres Gen. 1).
- **Les plans** (Assembleuse) : pompe, chaudière et turbine Gen. II = 2 équipements Gen. I, 2 plaques et un faisceau, sur une
  Gen. I de base. Leur recette reste fermée sans leur plan, même si on la connaît. La maquette a un bouton qui donne les
  plans. En jeu, leur origine reste à décider.

**D399 · 16/12/2026 · Les plans s'obtiennent de plusieurs façons** (Jonathan, réponse à Q-ING66 : « plusieurs moyens ») : un plan
de Gen. II s'achète, se trouve dans une épave sur la carte ou s'obtient par la recherche. Comme pour les moules (D393), chaque
Worker n'aura pas les mêmes plans au même moment. La maquette v28 l'écrit dans la fiche de l'Assembleuse. Les prix, les taux de
découverte dans les épaves et le coût de la recherche restent à fixer.
**La plage D300–D399 est pleine** : la suite va dans D1200–D1299 (`DECISIONS-D1200-D1299_gameplay.md`, donnée par Jonathan le 16/12).

