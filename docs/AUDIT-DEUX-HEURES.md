# Critique sévère des deux premières heures

22/12/2026, faite par Claude à la demande de Preda. Partie jouée sur la branche `premium` (la version de `main` et l'audit d'ergonomie réunis), avec une horloge de serveur avancée pour ne pas attendre en vrai.

**Ce qui a été joué** : inscription, prologue, prise en main entière sur PC (1366 × 768) et sur téléphone (390 × 844), puis le jeu libre sur PC : trois trouvailles, ventes, Excavation niveau 2, première horde, Métropole, Capitale.
**Ce qui n'a pas été vu** : un vrai téléphone, un petit PC, plusieurs joueurs en même temps, la suite au-delà des deux heures.

## Le verdict en trois lignes

Fondation a un univers, une carte et des combats en 3D dignes d'un grand jeu. Mais le joueur **regarde** plus qu'il ne **joue** : ses combats se passent sans lui, et sa base, l'écran qu'il voit le plus, est la page la moins belle. Le plus gros gain n'est pas d'ajouter des pages : c'est de faire compter ses choix et de montrer ce qui existe déjà.

## Les notes

| Sujet | Note | Pourquoi |
|---|---|---|
| Univers, ton, humour | 8 / 10 | L'Aide de camp, les enseignes et les choix du réveil donnent envie d'en savoir plus. |
| Beauté des grandes vues | 8 / 10 | Carte, Métropole, Capitale, combat en 3D : très haut niveau. |
| Beauté de la base | 3 / 10 | Du texte sur du noir. On ne voit jamais sa colonie. |
| Prise en main | 7 / 10 | Elle se termine sans blocage, avec de vrais choix. Elle reste très guidée. |
| Ergonomie sur PC | 6 / 10 | Claire, mais trop de clics pour les gestes répétés, et des chiffres écrits plusieurs fois. |
| Ergonomie sur téléphone | 6 / 10 | Tout se joue. Mais un tiers de l'écran part en barres, et des onglets à toucher sont hors de l'écran. |
| Combat | 3 / 10 | Magnifique à regarder, rien à décider. |
| Stratégie | 4 / 10 | Beaucoup de systèmes, peu de vrais dilemmes : la bonne réponse est presque toujours « tout prendre ». |
| Originalité | 7 / 10 | Assembleuse, Cuisine et Ferme sortent du lot. Rien ne les annonce au début. |
| Durée de vie | 5 / 10 | Énorme sur le papier. Mais après la première horde, la deuxième heure est vide. |

## Les défauts, du plus grave au plus léger

### A. Le joueur est spectateur
1. **Un combat se regarde, il ne se joue pas.** Entre l'annonce de la horde et le résultat, aucune décision ne compte.
2. **Aucun enjeu.** Mesuré sur des hordes normales : la base les repousse 100 fois sur 100 et perd environ 2 points d'état, en 2 à 5 salves.
3. **Les préparatifs de la première horde ne sont pas un choix.** Ils coûtent 60, 300 et 0 Tx et rapportent 250 Tx chacun : il faut toujours tout prendre.
4. **La deuxième heure est creuse.** La horde suivante arrive 14 à 22 heures plus tard, et rien ne permet d'aller chercher l'action.

### B. La base ne se voit pas
5. **L'accueil est un mur de cadres sur fond noir**, la moitié basse vide, alors que la colonie existe en 3D dans le replay.
6. **Le Périmètre, cœur de la défense, est une liste de lignes de texte.**
7. **Une victoire passe inaperçue.** Horde repoussée pendant que la page est fermée : au retour, l'accueil dit « Rien à signaler ».

### C. Des clics et des mots en trop
8. **Améliorer un bâtiment** : onglet, défilement (bouton hors de l'écran en 1366 × 768), bouton, puis confirmation dans le visiophone. Le prix n'est pas à côté du bouton.
9. **La fiche d'un lieu ne propose pas de flotte** : quand aucune n'est choisie, il faut fermer la fiche, choisir la flotte, puis rouvrir. (La carte qui s'ouvre sans flotte choisie est une décision de Preda, D1462 : elle reste.) La flèche d'une flotte sur la carte ne réagit pas au clic, alors que le texte dit de cliquer dessus.
10. **Le même chiffre partout** : État 98 % et Dégâts 2 % côte à côte ; l'état écrit quatre fois sur une page de bâtiment ; la horde annoncée trois fois sur l'accueil.
11. **« La base perdrait 1 points d'état »** : faute d'accord, au moment le plus tendu.

### D. Lisibilité du combat
12. **Les couleurs sont à l'envers.** Dans le replay, l'Essaim est en bleu et la base en rouge. Partout ailleurs, le bleu, c'est moi, et le rouge, c'est le danger.
13. **« Conservé »** dans le bilan ne veut rien dire pour un joueur.

### E. Téléphone
14. **Des onglets clignotent hors de l'écran** (Flottes, Défense) : le joueur cherche un bouton qu'il ne voit pas.
15. **Le bandeau « Chapitre terminé »** recouvre les commandes de la carte.
16. **Téléphone couché** : pas pensé, l'écran devient très étroit.

### F. Premières secondes
17. **La première image du prologue** (un vaisseau de bande dessinée dans un hangar) ne montre pas la porte de saut dont parle le texte.
18. **La fiche de sortie arrive en glissant de travers** depuis le bas à droite.
19. **L'accueil du site ne montre ni la 3D ni la carte** : le meilleur du jeu est caché.

## Les solutions, dans l'ordre où je les applique

| Lot | Ce qui change | Défauts visés |
|---|---|---|
| **1. Commander la défense** | Le combat se joue en trois temps. À chacun, un ordre de tir (barrage, tir concentré, surcharge, rempart) contre une manœuvre de l'Essaim. Tout se choisit **avant** l'attaque ; le combat se voit en replay, avec ce que chaque ordre a donné (Preda, 22/12 : jamais de combat en direct). | 1, 2, 3 |
| **2. L'Appeau** | Une balise du Périmètre : le joueur appelle lui-même une horde, palier après palier, sans fin. Trois étoiles par palier, payées une seule fois. | 2, 4 |
| **3. La base vivante** | L'accueil s'ouvre sur la colonie en 3D : son état, son dôme, l'heure du jour, la horde qui approche. Image fixe sur les petites machines. | 5, 7 |
| **4. Moins de clics** | Amélioration en un geste avec son prix, flotte proposée dans la fiche, flèches cliquables, chiffres en double retirés. | 8, 9, 10, 11 |
| **5. Combat lisible** | Le bleu pour moi, le rouge pour l'Essaim, des mots clairs dans le bilan. | 12, 13 |
| **6. Téléphone** | L'onglet utile vient de lui-même à l'écran, bandeaux qui ne couvrent rien, téléphone couché. | 14, 15, 16 |
| **7. Premières secondes** | Fiche qui apparaît droite, accueil qui montre le jeu. | 17, 18, 19 |

L'état d'avancement est en bas de cette page.

## Avancement

22/12/2026, branche locale `premium`, rien d'envoyé. Le détail est dans `DECISIONS-D1500-D1599_premium.md`.

| Lot | État |
|---|---|
| 1. Commander la défense | Fait (D1500, D1501, D1515). Ordres avant l'attaque, bilan dans le replay et le rapport. |
| 1 bis. Commander l'assaut | Fait (D1516, D1517) : les mêmes ordres pour une flotte qui attaque une couvée. |
| 2. L'Appeau | Fait (D1502). |
| 3. La base vivante | Fait (D1503, D1509). |
| 4. Moins de clics | Fait (D1506, D1507, D1510, D1513, puis D1521, D1522, D1524), sauf « État » et « Dégâts » côte à côte dans l'en-tête : la maquette les met là, à décider avec Preda. |
| 5. Combat lisible | Fait (D1512). |
| 6. Téléphone | Fait (D1505, D1508, D1513, D1518, D1519), debout et couché. Jamais essayé sur un vrai téléphone. |
| 7. Premières secondes | Fait (D1511, D1513). Les plans du prologue attendent les vidéos de Preda. |
| 8. Deuxième passage | Fait (D1520 à D1524) : carnet à 20 buts, flottes arrivées, roche en un clic, attaque perdue réparée, alerte de la Centrale. |
| 9. Montrer l'originalité tôt | Fait (D1525) : les épreuves de montage de l'Ordre, à la Capitale dès le jeu libre, sur PC et au doigt. |
| 10. Le joueur peu présent | Fait (D1527) : une machine à l'arrêt tire moins de courant, le Régulateur en profite. |
| 11. La stratégie entre colons | Fait (D1528) : les raids se décident ordre contre ordre, sans voir ceux d’en face, puis se regardent en replay. |

## Rejoué après les changements

22/12/2026, compte neuf, prise en main refaite sur PC et téléphone, puis la deuxième heure et un retour après 16 heures d'absence. **Ces notes sont celles de Claude, qui a fait les changements** : elles valent moins que l'avis d'un joueur qui découvre.

| Sujet | Avant | Après | Ce qui a changé, ce qui manque encore |
|---|---|---|---|
| Univers, ton, humour | 8 | 8 | Rien touché. |
| Beauté des grandes vues | 8 | 8 | Rien touché. |
| Beauté de la base | 3 | 7 | L'accueil s'ouvre sur la colonie en 3D. Les pages de bâtiment restent des tableaux. |
| Prise en main | 7 | 7 | Les blocages trouvés sont levés. Elle reste longue et très guidée. |
| Ergonomie sur PC | 6 | 7 | Les gestes répétés tiennent en un clic. Il reste beaucoup de pages et de mots. |
| Ergonomie sur téléphone | 6 | 7 | Debout et couché, tout se touche. Jamais essayé sur un vrai téléphone. |
| Combat | 3 | 6 | Les ordres donnés avant l'attaque changent l'issue, et le bilan dit pourquoi. Raids, trains et structures n'ont pas encore d'ordres. |
| Stratégie | 4 | 6 | Ordres, Appeau et assauts demandent de choisir. L'économie, elle, a encore souvent une seule bonne réponse. |
| Originalité | 7 | 8 | Le montage de la Façonneuse se joue dès le premier jour (épreuves de l'Ordre). Cuisine et Assembleuse restent loin : Commandement 25. |
| Durée de vie | 5 | 7 | L'Appeau, 22 buts, 12 épreuves et 36 médailles. Rien n'est mesuré avec de vrais joueurs ; le simulateur montre encore des parties qui plafonnent, surtout à cause du charbon. |

**Ce que ce deuxième passage a trouvé de plus grave** : une attaque annoncée pouvait disparaître sans jamais arriver (D1523). Le défaut est ancien et existe aussi dans la version de `main`.

## Le regard neuf (22/12/2026, l'après-midi)

Un deuxième Claude a rejoué deux heures sur la branche `premium`, avec trois comptes neufs, sur PC et téléphone, **sans rien savoir de ce qui avait été changé**. Ses notes sont sur 20, et bien plus dures que les miennes :

| Ergonomie | Beauté | Gameplay | Originalité | Stratégie | Envie d'y revenir |
|---|---|---|---|---|---|
| 10 | 15 | 9 | 15 | 8 | 9 |

Ce qu'il a aimé : le réveil de la base, les combats en 3D, le ton des dialogues, la carte de la planète, les épreuves au doigt, la difficulté de l'Appeau.

Ses 25 défauts, après vérification de chacun :

| Défaut | Suite |
|---|---|
| Finir la prise en main laisse des pages fermées ; la passer donne une base ruinée ; le menu du compte se referme | Corrigé (D1530 à D1532). **Existe aussi sur `main`.** |
| On paie un niveau, puis on découvre qu'il manque du CPU ou du courant | Corrigé (D1533) |
| Le meilleur du jeu, l'Appeau, est caché | Corrigé (D1534) |
| Messages transparents, places libres qui ne se touchent pas, bouton qui ne mène à rien, textes qui se contredisent, « Charger » qui ne livre pas | Corrigé (D1535) |
| Les vagues n'ont aucun poids | Corrigé (D1536 : la brèche) |
| Au retour, rien n'attend le joueur | Corrigé (D1537 : les imprévus ; D1538 : le bilan de l'absence) |
| Le fond de l'accueil reste noir après un combat | Corrigé (D1540) |
| Trop de barres au téléphone, et la page qui saute | En partie (D1542) : une barre de moins |
| Des progrès qui passent en silence | En partie : le but atteint attend la fin du replay, la carte de fin montre la biomasse et la brèche |
| Des contrats de gardes « 100 → 100 % » ; la sortie d'une épreuve qui se déplace sans qu'on le dise | Corrigé (D1541) |
| « TX » affiché au lieu de la monnaie d'Aliare | Fausse alerte : seulement sur le serveur de travail |
| Des niveaux de bâtiment qui n'apportent presque rien (Spatioport avant le niveau 10) | Laissé : l'écran le dit honnêtement, et c'est un choix d'équilibre à voir avec Preda |
| Les noms « Item-Terran-… » semblent techniques | Laissé : nom choisi par Preda (D1324) |
| Le replay affiche « Base 100 % » quand l'en-tête dit 84 % | Laissé : le replay compte les dégâts, l'en-tête compte aussi l'usure des bâtiments |
| Des photos de banque d'images | Laissé : en changer demande de télécharger, donc l'accord de Preda |
| La Capitale a douze portes ; trop d'échelles de chiffres | Laissé : à décider avec Preda |

**Trouvé en corrigeant** : « stockage plein » se répétait chaque seconde, et le compteur de messages montait tout seul (D1539). Ancien défaut, **aussi sur `main`**.

## Le second regard neuf (22/12/2026, le soir, sur la version D1542)

Un autre joueur neuf a rejoué deux heures. C'est un avis, pas une mesure ; les deux joueurs sont des Claude qui ne connaissaient pas le jeu.

| Note sur 20 | Premier regard | Second regard |
|---|---|---|
| Ergonomie (PC / téléphone) | 10 | 13 / 15 |
| Beauté | 15 | 16 |
| Gameplay | 9 | 13 |
| Originalité | 15 | 15 |
| Stratégie | 8 | 11 |
| Durée de vie | non notée | 12 |
| Envie d'y revenir | 9 | 12 |

Ses 25 défauts, après vérification de chacun :

| Défaut | Suite |
|---|---|
| Aux épreuves, la barre d'outils ne répond pas à la souris | Corrigé (D1543) |
| Le charbon acheté n'arrive pas dans la Centrale | La règle reste (D1435) ; la commande et « À faire » le disent |
| L'autonomie de la Centrale est fausse avec deux combustibles | Corrigé (D1543). **Existe aussi sur le site de test.** |
| Argent trop facile | Primes de l'Appeau baissées (D1544) ; le crédit de 10 000 reste (choix de Preda) |
| Les hordes ne font pas peur | Un peu plus grosses (D1544) |
| Une panne s'appelle « brèche de la horde » ; une équipe annoncée qui n'existe pas | Corrigé (D1543) |
| L'Appeau vide les munitions sans le dire ; condition des étoiles peu claire | Corrigé (D1543) |
| Cartes « But atteint » sur ce qu'il faut toucher ; messages périmés au retour | Corrigé (D1543) |
| Conseil faux sur le bouclier ; deux gisements promis qui n'existent plus | Corrigé (D1543) |
| Passer le prologue choisit la planète sans le dire | Le bouton la nomme (le clic unique est un choix de Preda) |
| Verrous du Labo découverts un par un | Dits ensemble (D1543) |
| « Une vraie vague » payée après un Appeau | Corrigé (D1543) |
| Prime de la horde absente du bilan ; véhicule à 30 % de dégâts sans alerte ; « Aucune arme » à côté de deux tourelles | Corrigé (D1543) |
| Téléphone : chances hors écran pendant le choix des ordres, onglets coupés | Corrigé (D1543) |
| Carte : les « forts » de la prise en main s'appellent « bastions » sur la carte | Corrigé pour le mot ; « K, K4, K42 » reste non expliqué |
| Petits textes incorrects (« 1 objets », « Siège de… » en double, location au Périmètre) | Corrigé (D1543) |
| Monnaie « TX » sur Aliare | Fausse alerte : vérifié, l'écran dit « AX » |
| Pas de chemin vers un deuxième véhicule | **Ouvert** : D914 interdit d'envoyer vers la Métropole ; à décider avec Preda |
| Textes de 10 à 11 px sur PC | **Ouvert** : taille de la maquette ; à décider avec Preda |
| Prise en main très guidée ; photos de banque d'images ; noms « Item-Terran-… » | Laissé : choix de Preda, ou accord nécessaire |

Ce qu'il ne faut pas toucher, selon lui : le réveil de la base, le replay 3D, les épreuves, le Fox en un clic, la difficulté de l'Appeau, la carte, les enseignes et l'écriture.

## L'avis de Preda (22/12/2026, le soir)

| Ajout | Avis | Suite |
|---|---|---|
| Ordres de tir, plan de défense, ordres de raid | Non ; une de ces fonctions, plus tard, par un module posé sur une ligne | Retirés ; quatre modules de tir (D1545, D1548) |
| L'Appeau et ses paliers | Non ; oui en missions de la Capitale | « Soulager le front » (D1545) |
| La brèche | Non : c'est l'état de la base qui doit ralentir | Retirée (D1545) |
| Épreuves de l'Ordre | Pour les Workers ; une épreuve par ligue, toutes en même temps chaque semaine, en plus de la guerre des drapeaux | Fait (D1549, D1550) |
| Ligues | Les ouvrir assez tôt | Commandement niveau 4 au lieu de 25 (D1552) |
| Barre du haut | Il y manquait la barre de dégâts | Toujours là, avec sa barre (D1551) |
| Les imprévus | Peut-être, une fois par jour, à la reconnexion | Fait (D1546) |
| Machines au ralenti, base en 3D à l'accueil | Non | Retirées (D1547) |
| Périmètre | Lignes pour les tourelles ; bouclier et radar à part ; pas de places libres ; module séparé des tourelles | Fait (D1548, D1551) |
| Carnet, page du site en 3D, photo de la Façonneuse, retour en jeu, bleu = toi, téléphone, « Passer » | Oui | Gardés |
| Moins de clics | À tester par Preda | En attente |
| Carte (D1507) | Sans réponse | Gardée en attendant |

Les notes et les solutions plus haut datent d'avant cet avis : elles parlent encore des ordres, des paliers et de la base en 3D.
