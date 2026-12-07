# PUBS — les publicités et messages de l'écran de bord (D406 à D410)

Canevas : https://claude.ai/artifact/4128559tEB3ryUov837nAf (lecteur, brique Spot, planche des affiches) · copie : `maquettes/pubs/project/`.
Le lecteur affiche, pour chaque spot, **ce qu'il apporte**, **quand le diffuser** et son **message caché**.

## 1. À quoi servent les pubs
Une pub n'est pas du décor : chaque spot a au moins un rôle.
| Rôle | Ce que ça apporte au joueur | Exemple |
|---|---|---|
| **INFO** | apprend une règle sans tutoriel, au moment où elle sert | « Reviens, colon ! » (visa de 7 jours) quand le visa passe sous 2 jours |
| **GLOIRE** | donne un sens à ce qu'on fait : sa base est la frontière de l'Empire | « Tu es la frontière » |
| **HUMOUR** | rend le monde vivant et cynique (compagnies), sans casser le ton de l'Empire | « Le ROBX ne dort jamais. Il n'a pas le choix. » |
| **LORE** | raconte l'univers par l'écran : Purificateurs, Augmentés, Omniaques | « NNN Découverte » |
| **ÉVÉNEMENT** | annonce ce qui change maintenant : saison, marée, opération | bulletins des saisons |
| **SECRET** | récompense les curieux : un indice caché qui mène quelque part | image subliminale « 12.9 FM · 03 H 00 » |

Règle de ton : l'**Empire se glorifie au premier degré** (affiches de recrutement, héros, slogans martelés) ; l'**ironie** est réservée
aux compagnies, au BlackMarket et aux petites lignes qui défilent ; les **pirates** cassent l'image (bruit, terminal).

## 2. Quand les diffuser (proposition pour le code)
- **Boucle normale** : une pub toutes les ~55 s sur l'écran de bord, jamais pendant un appel ou une com rapide (D127).
- **Pubs déclenchées** (passent en priorité, une seule fois) : début de saison, grande marée, face-à-face, visa < 2 jours, ruche qui grandit
  près du joueur, ruche détruite sur la planète, attaque repoussée, première interception, nouvelle ligne de train, adhésion possible à une
  ligue, véhicule à sec, Entrepôt qui déborde, vente à Sellr (→ OreBay / CashCaillou).
- **Rareté** : les signaux piratés sont rares et au hasard ; « Station 7.7 » seulement la nuit ; « CALOS-92 » très rare, puis plus fréquent
  en fin de serveur (D45) ; « Club AG » au plus une fois par jour.
- Cliquer sur une pub de compagnie ouvre sa page de la Métropole (D127) ; une pub du BlackMarket ne s'ouvre que si l'adresse est connue.

## 3. Messages cachés (propositions, Q-PUB3)
| Spot | Message | Où il mène |
|---|---|---|
| Teide a besoin de toi | image subliminale « ELLE TE VOIT » | ambiance (rien) |
| Signal libre (Résistants) | image subliminale « 12.9 FM · 03 H 00 » | une émission cachée des Résistants sur cette fréquence à 3 h (D42 : chacun peut écouter) |
| La Veuve | image subliminale de son adresse blk:// ; « demandez le noir » au Tiki Bar | une façon de découvrir le BlackMarket hors scénario (D104) |
| Station 7.7 | « Écho 42 · 17 · 03 » + image « K42 · 17 · 03 » | un repère de carte : cache, épave ou lieu à baptiser (D223) |
| CALOS-92 | binaire = « CALOS » ; image « NOUS VOYONS HÉLIA » | annonce une trame de fin de serveur (Omniaques) |
| Pavillon noir | image subliminale « HÉLIA · PORTE 3 » | la troisième porte de saut, vers les autres secteurs (Contrebandiers, Q-PUB7) |
Une image subliminale dure 0,2 s : on la voit en mettant la pub sur pause (il faudra un bouton pause sur l'écran de bord).

## 4. Catalogue (61 spots, D412)
- **Empire prédacien (21)** : Tu es la frontière · L'Essaim vient · Engagez-vous dans les Légions ! · Chaque kilo est une balle ! ·
  Teide a besoin de toi · Une planète qui respire ! · Parce que tu veilles · Reviens, colon ! (visa) · Le rail unit Teide ! · Donne-lui ton nom
  (baptême) · Jour de la Couronne · Opération Recyclage (inactifs) · Rentre avant lui ! (interception) · Bonjour, Teide (Angie) · Ciel de feu (frappe) ·
  Le Superviseur voit (radar) · Une région, une Alliance · Le sable bouge (vers) · Alerte horde · Le Grand Registre (fin du cycle) · Celean.
- **Bulletins officiels (6)** : Printemps · Été · Automne · Hiver · Grande marée · Face-à-face.
- **Compagnies (25)** : Linoi Repair · Coop Minière · Le Plein · Preum's · Tiki Bar · Latter Electronics · NNN · NNN Découverte · Seconde Peau ·
  Agency · Club AG · Open Security · CoyoTech · Defense Steel · OreBay · CashCaillou · Centre de recyclage · Le Comptoir · Chambre de Commerce · Sellr · Avis de Recherche · Bourse de Teide · Hexatag · Port-Sélène · Éternité.
- **Signal piraté (9)** : Ghost·Net · Convoi Zéro · La Veuve · Les Rats de K12 · Doc Suture · Station 7.7 · CALOS-92 · Pavillon noir · Signal libre.

## 5. Direction artistique (D411, D412)
D412 : proclamations centrées ; une police par marque ; pirates en panneau de terminal, titres en double image rouge/cyan.
Photo plein cadre étalonnée, sujet à droite, texte à gauche ; en-tête de l'émetteur, accroche en petites capitales, chiffre-clé, titre en
capitales condensées, texte de lecture, sceau (Empire) ou logo (compagnies), appel encadré, référence administrative, petites lignes qui
défilent. Réticules de visée sur les cartes. Animations sobres. Pas de personnage dessiné. L'Impératrice n'est jamais montrée (Q-PUB6).

## 6. Technique
Une seule brique `Spot` (données + dessin) ; deux formats : carré (écran de bord) et 16:9 (Métropole, chargement) ; image fixe pour les
affiches. Tout le texte est dans les données du spot : facile à traduire et à brancher sur les vrais chiffres (compteur de dons, prix de
rachat, jours de face-à-face). Images provisoires du projet et dessins en code ; images définitives : IMAGES-A-PRODUIRE.md § Pubs in-game.

## 7. Autres supports (D413)
- **Radio** (canevas, planche « Radio de Teide ») : 14 émissions sur 4 stations. Dans le jeu : la radio du véhicule et de la base ; les
  fréquences 12.9 et 7.7 ne se trouvent qu'en balayant à la main. Les chiffres (ruches, prix) sont lus en direct.
- **Enseignes** (planche « Enseignes de la Métropole ») : décor de la Métropole ; les prix et le bandeau NNN sont lus en direct.
- **Visiophone** (planche « Messages du visiophone ») : notifications déclenchées par la situation du joueur (ruche proche, cargo plein,
  position, classement, assurance qui expire, 3 h du matin pour les Résistants).
- **Petites annonces** (planche « Petites annonces ») : une édition par jour du serveur, au kiosque ; les annonces liées à un événement
  sont écrites par le serveur.
- **Pistes qui traversent les médias** : Hélène-Sept (radio Fond-de-Puits, annonces 12 et 18, balise K42 de la Station 7.7) ;
  Mireille (radio, annonce 17) ; la 12.9 (radio libre, message masqué, démenti officiel n° 22) ; HÉLIA · PORTE 3 (Pavillon noir,
  annonce 16, Station 7.7 « Tango Hélia Neuf ») ; CALOS (signal piraté, enseigne de l'hôtel).

## 8. Autocritique et chemin vers un niveau « triple A » (05/12/2026)
**Sujets — ce qui n'allait pas**
- Trop de spots répétaient la même idée (gloire, tenir). Corrigé en partie (D417) : rivalités, sciences, beauté, objets, musique.
- Pas d'histoire qui avance : chaque pub est isolée. À faire : des **campagnes** sur plusieurs semaines (ex. l'enquête Hélène-Sept,
  une ruche qui grossit semaine après semaine, une rivalité qui s'envenime avant la course aux drapeaux).
- Les pubs ne dépendent pas encore de la planète du joueur. À faire : **chaque planète a sa propagande** (Teide, Aliare, Celean),
  et l'on capte celle des autres au face-à-face.
- Il manque encore : la vie des Métropoles (faits divers, sport, mode), les Purificateurs vus de près, les Synthétiques, les Omniaques.
**Rendu — ce qui n'allait pas (et reste le principal frein)**
- **Images** : photos provisoires de sources différentes (banques d'images, IA, 3D) ; pas d'unité de lumière, de couleur ni d'époque.
  C'est le premier écart avec un jeu triple A. Remède : une **bible visuelle** (palette, lumière, matières, objectifs de caméra) et des
  images produites dans ce style, en commençant par une trentaine d'images phares (IMAGES-A-PRODUIRE.md).
- **Mise en page** : un même gabarit pour 89 spots. Remède : un système graphique par campagne (Empire, Institut, NNN, chaque marque).
- **Mouvement** : fondus, balayages et une coupe de montage. Un vrai spot, c'est 3 à 5 plans avec des mouvements de caméra, des
  transitions et du texte animé au rythme du son. Remède : passer chaque spot en « montage » de 3 images.
- **Son** : voix de synthèse et bruitages générés. Remède : vraies voix (comédiens ou voix générées de qualité), musique et ambiances.
- **Emblème** : refait (D416), correct en vectoriel ; une version finale par un graphiste ou une IA d'image le rendra plus riche.
**Ordre proposé** : 1) bible visuelle + 30 images phares ; 2) montage en plans des 20 meilleurs spots ; 3) son ; 4) versions par planète ;
5) intégration dans l'écran de bord avec les vraies données.

## 9. Nouvelles pistes (06/12/2026, D424, D425)
- **Formats** : bulletin météo (4 cartes), avant / après (marée), médailles (hauts faits), pub détournée (piratage en direct),
  réclame rétro « l'âge d'or » (papier crème, soleil rayonnant, macaron, dessin animé, ruban de mentions légales).
- **Groupes du lecteur** : « Faits divers et événements » et « L'âge d'or · réclames rétro » s'ajoutent. 136 spots.
- **Pistes suivantes possibles** : vrais indices de jeu dans les pubs (Q-PUB11) ; Boulon en quête (le retrouver dans les dunes) ;
  bouchons dorés PrédaCola comme objet à collectionner ; enseigne néon PrédaCola dans la Métropole.
- **D426** : 9 réclames rétro de plus (145 spots), rendu « film d’instruction » (amorce, sépia, rayures), néons PrédaCola et Abri, réclames rétro à la radio.
- **D428** : « La Gazette de la Lisière », 6 pubs pixel art de survie en communauté (151 spots).
- **D429** : DA unifiée : réclames rétro en néon et Gazette en écran ambré, dans le cadre commun des spots.
