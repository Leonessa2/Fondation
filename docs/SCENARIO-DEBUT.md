# Scénario du début de partie (prise en main)

**Version en vigueur : le déroulé du 04/12/2026 (D529), codé et joué en local sur PC et téléphone.** Il remplace les étapes 1 à 5 du
premier jet (D524, gardé plus bas pour la suite : Quais, Repair, maintenance…). Les répliques sont provisoires : chacune porte un
**numéro affiché dans le visiophone** (« E1M3 » = étape 1, message 3) ; pour en retoucher une, donner son numéro. Elles sont dans
`client/src/textes/fr.json`, section `jeu.tutoriel.scenes`.

## Déroulé en vigueur (D529)
Pendant tout le chapitre, on ne voit que ce que l'IA a déjà rouvert : pas de page de l'avant-poste, pas de bouton Retaper ni de
réglages, pas de chiffres ; les bâtiments, la Métropole et les ressources de la barre du haut apparaissent un à un. Ce que le joueur
doit cliquer **clignote** (une fois que l'IA a fini de parler).

| Étape | Ce que fait le joueur | Ce qui se passe | Répliques |
|---|---|---|---|
| 1 | Clique sur son **Hexatag** (seul objet visible, dans le Commandement), puis sur **Transférer** dans le visiophone | L'IA s'installe dans le Commandement et fait le bilan de la base | E1M1 à E1M5 |
| 2 | Ouvre la **Centrale** (apparue en clignotant), clique sur **Allumer** | Zone **Stockage** avec le charbon ; la Centrale niv 0 produit ses premiers MW sans entamer le stock ; le Commandement se rallume | E2M1 à E2M3 |
| 3 | Ouvre l'**Entrepôt** (reconnecté par l'IA) | Seulement le minerai brut, et des cases grisées « Non répertorié » ; aucune mesure | E3M1 à E3M3 |
| 4 | Clique sur **MÉTRO**, entre chez **Sellr** (seule compagnie), ouvre l'offre Minerai brut, clique sur **Vendre** | L'offre s'affiche dans le visiophone : quantité (fixée pendant la prise en main), prix, **taxe 20 %**, **course du cargo**, net | E4M1 à E4M3 |
| 5 | — | Sellr répond au visiophone ; le **décompte du cargo** apparaît sous le visiophone | E5M1, E5M2 |
| 6 | Ouvre le **Canal Radio** (bouton qui clignote) | La ligne « Commande passée à Sellr pour 300 minerai brut à 0,5 TX l'unité » clignote ; plus de zone de tchat | E6M1, E6M2 |
| 7 | Attend le cargo (30 s) | Sellr paie et détaille sa facture ; l'IA annonce la Foreuse | E7M1, E7M2 |
| 8 | Ouvre la **Foreuse**, clique sur **Relancer** ; puis va à l'Entrepôt | Les **robots d'entretien** y apparaissent (on ne peut pas les poser depuis là) | E8M1 à E8M3 |
| 9 | Retourne à la Foreuse, clique sur un robot dans la **barre rapide** | Le robot est assigné à la Foreuse | E9M1, E9M2 |
| 10 | — | « La Foreuse tourne, on va pouvoir vendre de nouveau. » Fin du chapitre | E10M1, E10M2 |

**Choix provisoires du Code (à valider par Jonathan)** :
- L'**Hexatag** est dessiné par un hexagone en attendant l'image de Jonathan.
- « Zerg » est écrit **« l'Essaim »** dans la réplique E1M4 (Zerg est une marque d'un autre jeu).
- Chiffres : 300 de minerai × 0,5 = 150 TX, taxe 30, course 20, **100 TX reçus** ; cargo 30 s pendant la prise en main, 90 s ensuite ;
  3 commandes à la fois (`donnees/metropole.toml`, section `[regles]`). Robot d'entretien : 8 de minerai par heure.
- À la fin du chapitre, les autres bâtiments **restent débranchés** (sinon la Raffinerie avalerait le minerai à vendre) ; le joueur peut
  vendre librement, et un lien « Reconnecter toute la base » ouvre tout en attendant la suite du scénario.
- Les achats à la Métropole restent immédiats pour l'instant ; seules les ventes partent par cargo.
- Si le joueur va plus vite que l'IA, les répliques s'empilent : aucune n'est perdue.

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

## Précisions de Jonathan (03/12 au soir, D525)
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
10. Commande de test : **vitesse du temps ×1, ×5, ×10** (serveur de test, compte de Jonathan seulement).
11. La prise en main **peut être passée** (réponse de Jonathan, 03/12 au soir).

## Retours sur l'interface
- Les **boutons des vues** (Espace, Planète, Lieu, Composant) doivent être **en haut** du rail, pas au milieu.
- La **barre de l'Entrepôt** (en bas) ne propose **que les objets utilisables ou déposables dans le bâtiment de la vue active**.
  Pas de nombre d'objets, pas de capacité en tonnes, pas de filtre.
- Pour ses essais, Jonathan a besoin d'une **commande pour accélérer le temps** sur sa session (précisé le 03/12 au soir).
  Elle ne doit exister que sur le serveur de test et pour son compte, jamais pour les autres joueurs.
