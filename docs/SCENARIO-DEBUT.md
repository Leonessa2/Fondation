# Scénario du début de partie (prise en main)

**Version en vigueur : la troisième révision du 04/12/2026 (D531), ses finitions (D532) et la quatrième série de retouches de
Preda (D533), codées et jouées en entier en local, sur PC et sur téléphone ; complétées par D538 et D539 (trois Métropoles).** Là où les règles plus bas disent « Sellr » pour la première vente, lire **CashCaillou**, à Val-Nadir. Les répliques sont provisoires : chacune porte un **numéro affiché dans le visiophone** (« E8M3 » = étape 8, message 3) ;
pour en retoucher une, donner son numéro. Elles sont dans `client/src/textes/fr.json`, section `jeu.tutoriel.scenes`.

**Depuis D1345 (20/12)**, les répliques sont resserrées (157 → 117), le Canal Radio se montre sans aller-retour et « Passer » reste toujours accessible : voir DECISIONS-D1300-D1399_code.md. Les numéros de répliques du tableau ci-dessous peuvent ne plus exister.

**Depuis D2005 (28/12)**, la prise en main a sept chapitres et une réplique par geste. Ne se jouent plus : 3, 4 (D1360), 5, 9, 12, 14, 15, 18, 39 et 44 à 46. Le déroulé : 0 transférer · 1, 2 rallumer la Centrale · **6 choisir la salle à sauver**, MÉTRO · 7 vendre à CashCaillou · 8 le geste du pilote · 10 Repair · 11, 13 l'Excavation et son robot · 16, 17 la maintenance · 19 la nuée, le bâtiment à remettre à neuf · 20 la charge de la Centrale · 21, 22 Preum's et la prime du Fixer · 23 la carte · 24 à 28 le Fox · 29 à 37 la mission, la horde, le carburant · 38 la Raffinerie · 40 à 42 le Périmètre · 43 la horde et le crédit · 47 jeu libre. Les tableaux plus bas sont anciens.

**Depuis D543, l'histoire est dans docs/HISTOIRE.md** : l'arrivée du joueur (E0M1 à E0M5) et les raisons de chaque geste. Le déroulé
ci-dessous reste juste pour les étapes et les gestes ; l'IA s'appelle désormais Rixe.

## Règles de mise en scène (D531)
- **Les répliques s'enchaînent quand le joueur fait le geste demandé** (entrer chez Sellr, ouvrir une offre, cliquer sur BASE…). Le
  bouton « Suite » ne sert qu'aux répliques d'explication ; une consigne n'a pas de bouton, seulement un lien « Passer la prise en main ».
- **Un bâtiment n'apparaît (en clignotant) qu'au message où l'IA l'annonce** : Centrale, Quai, Entrepôt, Foreuse, Spatioport ; de même
  le bouton MÉTRO et le Canal Radio (invisible et impossible à ouvrir avant son étape).
- **Tout s'ouvre dans le visiophone, jamais ailleurs** : Hexatag, offre de Sellr, offre de Repair, fiche « Retaper », fiches d'objets.
- **Les boutons de remise en route** (Allumer, Rebrancher, Réactiver, Relancer, Activer) sont **à la place du bouton Retaper**, en bas à
  droite de la bannière du bâtiment (sur téléphone : en tête du bâtiment déplié).
- **Écran gris tant que la Centrale est éteinte** ; l'allumage fait revenir le bleu.
- **L'état des bâtiments n'est pas affiché** pendant le chapitre (ils sont à 100 %). Seuls existent les **dégâts généraux de la base**
  (99 % à l'arrivée), affichés dans la barre du haut à partir du constat de l'IA. Repair et l'équipe de maintenance ne réparent que ces
  dégâts ; l'état propre à un bâtiment dépendra de la surcadence, du surstockage…
- **Pas de vrai délai** pour les vaisseaux pendant le chapitre : la ligne sous le visiophone affiche « en cours… » et le vaisseau arrive
  quand le scénario le dit. Pas de lien de retour vers l'avant-poste dans la Métropole : on revient par BASE.

## Retouches de Preda (D533)
- **Cadre jaune** autour du chiffre dont parle l'IA dans la barre du haut (Watt, Dégâts, TX) : il guide le regard, au lieu de clignoter.
- Le bouton **Suite clignote** tant qu'il faut faire avancer le dialogue.
- **« Passer la prise en main »** n'est proposé qu'à la toute première réplique ; ensuite il disparaît.
- **Effet de glitch** à chaque prise de parole dans le visiophone (image qui saute, parasites, texte qui se cale).
- Les enseignes **Sellr** et **Repair** clignotent vraiment (leur coin coupé masquait le contour).
- Canal Radio : la ligne de la commande ne pulse plus quand il faut refermer le canal.
- **Robots d'entretien** : la page Foreuse montre ses **emplacements** ; la barre rapide n'a qu'un objet « ×3 » ; un clic ouvre sa
  **fiche dans le visiophone** (description, chiffres à la Foreuse et à la maintenance, bouton « Mettre dans : Foreuse »).
- **Stockage de la Foreuse** : quand Repair a parlé, l'IA prévient qu'il est plein ; le joueur le **vide vers l'Entrepôt**
  (200 de minerai : c'est la deuxième vente). Ensuite seulement on retire les robots.
- **Équipe de maintenance** : les robots retirés retournent dans l'Entrepôt ; depuis le Commandement, on les prend dans la
  **barre rapide de l'Entrepôt** et leur fiche propose « Affecter à la maintenance ».
- **Retaper** : le chemin est indiqué pas à pas (BASE clignote, puis la Foreuse, puis Retaper, puis « Retaper maintenant »).

## Finitions (D532)
- **Textes pour téléphone** : une réplique peut avoir une variante `tel` quand celle du PC désigne un endroit de l'écran qui n'existe
  pas sur téléphone (MÉTRO, Canal Radio, Base, barre rapide, Retaper).
- **L'IA explique les chiffres du haut** au moment où ils apparaissent, et le chiffre **clignote** : Watt (E2M3, E17M1), Dégâts
  (E3M2, E13M1), TX (E8M3, E16M1).
- **Pilote de Sellr** : 3 répliques au lieu de 6. **Deuxième vente** : Sellr confirme (E15M1) et le pilote paie (E16M1) ; l'IA
  annonce d'abord le minerai retrouvé (E14M1).
- **« Passer la prise en main »** demande un second clic de confirmation.
- **Page rechargée** : le visiophone reprend à la réplique en cours, pas au début de la scène.
- **Retaper** : plus de recharge pendant le chapitre (rien ne fait attendre le joueur).
- Sur téléphone, le lien **Base** reste dans la Métropole (c'est le seul chemin de retour) ; sur PC il est caché.

## Déroulé en vigueur (numéros d'étapes et de répliques à jour de D533)

| Étape | Ce que fait le joueur | Ce qui se passe | Répliques |
|---|---|---|---|
| 1 | Clique sur son **Hexatag**, puis **Transférer** (visiophone) | Écran gris ; seul le Commandement est visible, marqué « Éteint » | E1M1 |
| 2 | Lit, puis ouvre la **Centrale** (elle apparaît à E2M1) et clique sur **Allumer** | L'écran passe du gris au bleu | E1M2 à E1M4, E2M1, E2M2 |
| 3 | Ouvre le **Commandement**, clique sur **Rebrancher** | Le **Watt** est encadré en haut de l'écran ; le Commandement est opérationnel | E2M3, E2M4 |
| 4 | Ouvre le **Quai** (il apparaît à E3M4), clique sur **Réactiver** | L'IA montre sa zone **Opérateur** (9 CPU) ; constat : 99 % de dégâts ; 1 Quai = 1 commande à la fois | E3M1 à E3M4 |
| 5 | Ouvre l'**Entrepôt** (il apparaît à E3M7) | Minerai brut seul, cases « Non répertorié » (image de bruit) | E3M5, E3M7 |
| 6 | Clique sur **MÉTRO** (apparaît à E4M3) | L'IA ne connaît que Val-Nadir, la Métropole la plus éloignée, et CashCaillou (« des voleurs ») | E4M1 à E4M3 |
| 7 | Entre chez **CashCaillou**, ouvre l'offre, clique sur **Vendre** | Chaque geste fait passer la réplique ; offre détaillée dans le visiophone | E5M1 à E5M3 |
| 8 | Lit, puis ouvre le **Canal Radio** | La ligne « CashCaillou · en cours… » clignote sous le visiophone ; la barre du Canal Radio s'allume en jaune | E6M1, E6M2, E7M1 |
| 9 | **Referme** le Canal Radio (la flèche clignote) | La ligne de la commande pulse | E7M2, E7M3 |
| 10 | Va chez **Repair**, ouvre **Remise en état**, clique sur **Valider** | Le pilote de CashCaillou rabote le prix (83 TX reçus) ; offre de Repair dans le visiophone : points réparés, dégâts après passage, trajet, somme | E8M1 à E8M7 |
| 11 | Clique sur **BASE**, ouvre la **Foreuse** (elle apparaît à E9M4), clique sur **Relancer** | Repair est en route | E9M1 à E9M5 |
| 12 | Va à l'**Entrepôt** | Les robots d'entretien y apparaissent | E10M1 |
| 13 | Lit (le robot clignote), retourne à la **Foreuse**, clique sur l'objet « ×3 » de la barre rapide puis une fois sur « Mettre dans : Foreuse » (visiophone, quantité au choix : D538) | La page montre les emplacements ; les 3 robots sont à la Foreuse | E11M1 à E11M3 |
| 14 | Lit l'IA puis Repair ; clique sur **Vider vers l'Entrepôt** dans la Foreuse | Repair a ramené les dégâts à 25 % ; le stockage de la Foreuse se remplit pendant qu'ils parlent, n'est plein (200) qu'à E13M2, puis passe à l'Entrepôt | E12M1, E13M1, E13M2 |
| 15 | Clique sur les robots en place, puis « Retirer vers l'Entrepôt » (quantité au choix) | Les robots retournent dans l'Entrepôt | E13M3, E13M3B |
| 16 | Ouvre le **Commandement**, prend les robots dans la barre rapide, « Affecter à la maintenance » (quantité au choix ; impossible de les remettre à la Foreuse : D538) | Le temps estimé des réparations s'affiche | E13M4 |
| 17 | Clique sur **Réparer la base** | Les dégâts baissent peu à peu | E13M5 |
| 18 | Laisse la souris sur **MÉTRO** (flèche sur téléphone), clique sur le **cœur** de Port-Sélène, puis MÉTRO, **Sellr**, et vend | L'IA a découvert une Métropole plus proche ; Port-Sélène devient la favorite | E14M1 à E14M5 |
| 19 | Clique sur **BASE**, ouvre la **Foreuse**, clique sur **Retaper** puis valide | Sellr, très amical, offre la course et invite à prendre un contrat ; la Foreuse passe au niveau 1 | E15M1 à E15M6 |
| 20 | Ouvre la **Centrale**, découvre la **Salle des machines**, clique sur **Réglages généraux**, monte la charge dans le visiophone puis **Valider** (D538) | L'IA signale que Sellr a payé 80 TX, course offerte (plus de pilote : D534) ; charge de 50 % à ce que le joueur choisit, 100 % au plus | E16M1 à E16M4 |
| 21 | Ouvre le **Spatioport** (il apparaît à E17M2), clique sur **Activer** | — | E17M1, E17M1B, E17M2 |
| 22 | Va à la **Métropole**, entre chez **Preum's**, ouvre la mission « Caisses perdues » | L'IA fouille les hangars et propose des contrats : au premier qui accomplit la mission (D541) | E18M1 à E18M5 |
| 23 | Ouvre la vue **Planète** | « Celle-ci est parfaite, à deux pas de chez nous » ; la mission est marquée sur la carte | E19M1, E19M2 |
| 24 | Fait **glisser** la carte, passe en **K4**, puis en **K42**, découvre les coordonnées et la légende, clique sur la **mission** | Base, Métropoles, Capitale, Superviseurs, Essaim et mission apparaissent un à un | E20M1 à E20M11 |
| 25 | — | Jeu libre ; il manque un véhicule pour partir (suite à écrire) | E21M1 |

**Choix provisoires du Code (à valider par Preda)** :
- **Hexatag** : dessiné par un hexagone en attendant l'image de Preda. « Zerg » est écrit **« l'Essaim »** (E1M3).
- **Première vente** : 300 de minerai annoncés à 150 TX ; le pilote enlève 15 % (10 % qualité + 5 % cours), puis 20 % de taxe et
  20 TX de course : **83 TX reçus**. Chiffres dans `donnees/metropole.toml`.
- **Repair** : 1,12 TX le point de dégâts ; pendant le chapitre le montant est fixé à tout ce que le joueur peut payer
  (74 points pour 83 TX : la base passe de 99 % à **25 %** de dégâts). Ensuite le joueur choisit le nombre de points.
- **Arrivée des vaisseaux pendant le chapitre** : le cargo de Sellr arrive quand on referme le Canal Radio ; Repair arrive quand les
  3 robots sont à la Foreuse ; le cargo de la 2ᵉ vente arrive quand un bâtiment est retapé. Hors chapitre : 90 s de trajet.
- **Équipe de maintenance** : chaque robot répare 2 points de dégâts par heure (3 robots : 25 % en 4 h 10). Les robots qui y sont
  affectés ne travaillent plus à la Foreuse (on peut les y remettre après le chapitre).
- **Dégâts et production** : les dégâts ne freinent pas la base pendant le chapitre ; ensuite ils réduisent l'état général.
- **Stockage de la Foreuse** : il n'existe pour l'instant que dans la prise en main (200 de minerai à vider, pour la deuxième
  vente). En jeu libre le minerai va encore droit à l'Entrepôt : la vraie règle (capacité, arrêt quand c'est plein) reste à décider.
- **Robots à poser un par un** : la fiche pose un robot par clic (3 clics), comme dans le reste du jeu.
- **Retaper** : premier niveau gratuit et sans recharge pendant le chapitre ; un seul bâtiment suffit.
- **Quais** : 1 commande à la fois au niveau 0, une de plus par niveau du bâtiment Quai. Repair occupe un Quai pendant son trajet.
- **Téléphone** : la fiche (Retaper, objets) s'ouvre dans la bande du visiophone, au-dessus de la barre du bas.
- À la fin du chapitre, les autres bâtiments **restent débranchés** ; un lien « Reconnecter toute la base » ouvre tout.
- Les achats à la Métropole étaient immédiats ; depuis D553 ils arrivent eux aussi par cargo (même délai qu'une vente, un Quai occupé).

## Suite : la première flotte, puis les déchets (D544, D545, D552 ; étapes 21 à 47)
Numéros en vigueur : le Spatioport vient maintenant **après** la carte.
Noms en vigueur (D548) : la Foreuse s'appelle **Centre d'exploitation minière**, Total s'appelle **LePlein**.

| Étape | Ce que le joueur fait | Messages |
|---|---|---|
| 21 à 23 | lit l'annonce, ouvre la vue Planète, découvre la carte | E17M1 à E20M11 |
| 24 | quitte la carte, active le Spatioport | E21 |
| 25 | clique sur la carcasse du Buggy au Spatioport, ouvre FLOTTE 1 (résumé de la flotte), forme la flotte, entre dans le Buggy | E22M1 à M4B |
| 26 | découvre la vue du Buggy, sa Navigation et le stockage de ses équipements, va au Quai, charge le générateur, la turbine, deux cellules d'énergie et un moteur Z8 | E22M5 à M9 |
| 27 | revient au Buggy, installe les équipements puis range les cellules et le moteur ; découvre la masse | E22M10 à E23M1E |
| 28, 29 | découvre les chiffres du véhicule, revient au résumé de la flotte (seule la flotte va sur la carte), les trajets et la marée, envoie le Buggy | E23, E24 |
| 30, 31 | charge les caisses, part vers Port-Sélène | E25, E26 |
| 32 à 34 | une horde barre la route : s'arrête, la contourne | E27 à E29 |
| 35 | décharge les caisses ; le Fixer paie | E30, E31 |
| 36, 37 | achète du carburant chez Total, l'emporte, rentre | E31, E32 |
| 38, 39 | retire les robots de la maintenance (base à 0 % de dégâts), les pose à la Foreuse | E33, E34 |
| 40 | décharge le carburant | E35 |
| 41, 42 | rebranche le Périmètre, prend les 3 tourelles dans l'Entrepôt et les y met | E36, E37 |
| 43 | prend du minerai brut dans l'Entrepôt et le met dans la Raffinerie | E38 |
| 44 | l'IA montre les minerais raffinés et annonce le problème des déchets ; le joueur relance le Recycleur | E39 |
| 45 | prend les scories dans la barre rapide et les met dans le Recycleur | E40 |
| 46 | voit sortir la ferraille, passe le Recycleur en automatique | E41 |
| 47 | jeu libre : l'IA lui laisse la main | E42 |

**Fait (D552)** : les déchets (scories) se donnent au Recycleur, qui en tire un peu de ferraille (E39M3 et E40 à E42 écrites par le
Code, à relire par Preda).
**La suite à écrire** : la Fonderie, la Façonneuse, le Chantier et les autres bâtiments restent débranchés (lien « Reconnecter toute
la base ») ; puis les combats (tourelles, hordes, missions de niveau 2 et plus).

## Premier jet (D524) — la suite reste à coder à partir de son point 6

## Idée générale
- Dans Fondation, on **n'améliore pas** un bâtiment : on le **retape** peu à peu pour l'utiliser à plein potentiel. C'est la même
  mécanique que les niveaux, présentée autrement. Les bâtiments sont envahis de végétation et très abîmés.
- Le joueur est guidé par **l'IA / l'androïde qui l'accompagne**, qui parle dans la **minimap / visiophone**. Les compagnies (Sellr,
  Repair) y apparaissent aussi, avec leur logo.
- La minimap / visiophone **ne doit pas se recharger d'une page à l'autre** : on doit pouvoir suivre ce qui s'y passe en naviguant.

## Départ
- Le joueur ne commence qu'avec **Commandement, Centrale et Entrepôt**. Deux de ces bâtiments sont **à l'arrêt**.
- L'androïde s'installe dans le Commandement : **un robot y est placé automatiquement**, ce qui donne les premiers points de CPU.
- **Il n'y a pas de GPU : seul le CPU existe.**

## Déroulé
1. **Relancer la Centrale.** Le joueur prend l'objet **charbon** dans la barre rapide de l'Entrepôt et l'assigne à la Centrale.
2. **Vendre le minerai restant.** L'IA dit qu'il faut retaper la base et vendre le minerai qui reste dans l'Entrepôt. Elle envoie le
   joueur sur la page **Métropole** ; le seul service disponible est **Sellr**. Dans Sellr, la quantité totale de minerai brut est
   **déjà remplie** : le joueur n'a plus qu'à cliquer sur VENDRE.
3. **Sellr dans le visiophone** : « commande bien reçue, nous envoyons un cargo réceptionner la marchandise et payons comptant au
   chargement ».
4. **L'IA** explique qu'on retrouve cette action dans le **Canal Radio**, et le **décompte avant l'arrivée** à droite de la page, dans
   les **notifications**.
5. **L'IA** a trouvé d'autres bâtiments sur les plans de la base : il faut s'y rendre pour les **reconnecter**. La **Foreuse** apparaît
   dans la liste des bâtiments.
6. **Les Quais** (expliqués par le robot) : ils fixent le **nombre de commandes** que l'on peut recevoir en même temps. Pour l'instant
   3 quais fonctionnent, donc **3 commandes** (livraison ou vente) à la fois ; il faudra les retaper. Le Quai fixe aussi **quel vaisseau
   peut se poser** : on restaure du plus petit au plus gros (exemple : Quai 3 = vaisseau 30 pour la fonction transfert).
7. **Arrivée du cargo Sellr** (idée de dialogue) :
   - IA : « Ha, voilà notre argent ! »
   - Pilote Sellr : « Alors, pour 300 de minerai brut, 50 TX. » (monnaie de la planète : TX sur Teide) « Je vois que vous n'avez pas
     souscrit de contrat avec nous, il faudra donc payer la course : moins xx pour le transport. Et évidemment les 20 % de taxes de
     l'Imperium. Voilà vos ?? TX crédités ! En vous remerciant. »
   - IA : « Et après c'est nous les voyous… Tout juste de quoi payer les services de Repair. On ne peut pas faire autrement, passe
     commande à la Métropole. »
8. **Les robots d'entretien.** IA : « Hey <pseudo>, en parcourant les registres du hangar, je vois qu'il resterait des robots
   d'entretien. Ils sont bien détériorés mais on devrait pouvoir s'en servir ! » Le joueur va dans l'Entrepôt et clique sur les
   objets robot. IA : « On va pouvoir s'en servir pour relancer la Foreuse et avoir de quoi vendre. Ils pourront aussi aider aux
   réparations. » → aller dans la Foreuse et y assigner les **3 robots d'entretien**.
9. **Repair arrive** : elle remonte l'état de la base à **75 %** et explique que le chantier est plus important que prévu ; elle a
   réparé à la hauteur des crédits payés.
10. **Équipe de maintenance.** L'IA : pour remettre sur pied toute la colonie, il faut réaffecter une partie des robots d'entretien de
    la Foreuse à **l'équipe de maintenance dans le Commandement**. Le joueur le fait.
11. **Deuxième vente.** IA : « Ça tombe bien, la partie d'Entrepôt qu'on a d'utilisable est pleine : vends-la à ces escrocs de Sellr. »
12. **Retaper.** IA : il faut réhabiliter petit à petit chaque partie des bâtiments, « vois ce que tu peux rénover sans trop d'effort »
    → le joueur apprend à retaper (monter) l'Entrepôt.
13. **Charge de la Centrale.** IA : « J'ai calculé : nous allons devoir allouer plus de puissance à nos infrastructures » → le joueur
    apprend à faire varier la charge. « Qui dit plus de puissance dit plus grosse consommation : notre stock de combustible ne nous
    fera tenir que quelques jours, on doit trouver de quoi s'alimenter rapidement. »

*(suite à venir)*

## Précisions de Preda (03/12 au soir, D525)
1. À l'arrêt au départ : **Commandement** et **Centrale** ; l'Entrepôt fonctionne.
2. L'IA est **l'IA personnelle du joueur** (pas un personnage de la maquette) ; c'est elle qui relance le Commandement.
3. Sans GPU, c'est le **CPU** qui limite les robots : chaque robot au travail coûte 1 CPU, en plus du CPU des niveaux.
4. Les **robots d'entretien ne sont pas des ROBX** : des robots très faibles, utiles seulement pendant la prise en main, qui
   disparaissent du jeu ensuite.
5. Équipe de maintenance : chaque robot affecté remonte lentement l'état de la base ; Repair le remonte d'un coup contre des TX.
6. Cargo : **instantané pendant la prise en main** ; ensuite 1 à 2 minutes, selon la distance entre la Métropole et la base.
7. Les **achats** arrivent aussi par cargo (même délai, un Quai occupé).
8. Un **contrat** Sellr = abonnement payant qui supprime le prix de la course ; la **taxe de 20 %** de l'Imperium vaut pour toutes les ventes.
9. Départ : **0 TX**, 300 de minerai brut, un peu de charbon, 3 robots d'entretien dans l'Entrepôt (remplace les 5 000 TX offerts).
10. Commande de test : **vitesse du temps ×1, ×5, ×10** (serveur de test, compte de Preda seulement).
11. La prise en main **peut être passée** (réponse de Preda, 03/12 au soir).

## Retours sur l'interface
- Les **boutons des vues** (Espace, Planète, Lieu, Composant) doivent être **en haut** du rail, pas au milieu.
- La **barre de l'Entrepôt** (en bas) ne propose **que les objets utilisables ou déposables dans le bâtiment de la vue active**.
  Pas de nombre d'objets, pas de capacité en tonnes, pas de filtre.
- Pour ses essais, Preda a besoin d'une **commande pour accélérer le temps** sur sa session (précisé le 03/12 au soir).
  Elle ne doit exister que sur le serveur de test et pour son compte, jamais pour les autres joueurs.
