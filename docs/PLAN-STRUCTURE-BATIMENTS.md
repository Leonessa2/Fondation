# Plan : la structure des bâtiments, des véhicules et des unités (Preda, 20/12/2026)

Décision : **D1324** (`DECISIONS-D1300-D1399_code.md`). Ce document recopie la règle donnée par Preda le 20/12, la
compare au jeu tel qu'il est codé, et la découpe en lots. Rien n'est inventé : ce qui manque est posé en question
(Q-K317 et suivantes) avec un choix PROVISOIRE quand il faut avancer.

## 1. La règle (Preda, 20/12)

### 1.1 Châssis des bâtiments (tous Fortifiés)

| Race | Châssis-Bâtiments |
|---|---|
| Terran | Capitale, Métropole, Bastion, Superviseur, Infrastructure gouvernementale, Colonie |
| Zerg | Couvée |

### 1.2 Bâtiments-Terran : où se trouve chacun

| Bâtiment | Capitale | Métropole | Bastion | Superviseur | Infra. gouv. | Colonie |
|---|---|---|---|---|---|---|
| Commandement | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ |
| Centrale | ✔ | | | | | ✔ |
| Relais énergétique | | ✔ | ✔ | ✔ | ✔ | |
| Entrepôt | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ |
| Quai | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ |
| Chantier | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ |
| Périmètre | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ |
| Labo | | | | | | ✔ |
| Recycleur | ✔ | | | | | ✔ |
| Caserne | ✔ | ✔ | ✔ | ✔ | | ✔ |
| Spatioport | ✔ | ✔ | ✔ | ✔ | | ✔ |
| Excavation | ✔ | | | | | ✔ |
| Raffinerie | ✔ | | | | | ✔ |
| Fonderie | ✔ | | | | | ✔ |
| Façonneuse | ✔ | | | | | Worker |
| Assembleuse | ✔ | | | | | Worker |
| Constructeur | ✔ | | | | | Worker |
| Fusionneur | ✔ | | | | | Worker |
| Bourse | ✔ | | | | | Trader |
| Lance-missile | ✔ | | | | | Raider |
| Radar | ✔ | | | ✔ | | Logistique |
| Gare | ✔ | | | ✔ | | Logistique |

« Worker », « Trader », « Raider », « Logistique » : la colonie de cette ligue seulement.

Précisions de Preda :
- **Relais énergétique** : il reçoit le courant de la Capitale. La Capitale produit le courant et l'envoie
  directement aux relais, qui consomment les MW nécessaires au bon fonctionnement de leur infrastructure.
- **Caserne** : elle génère des humains, indispensables à la création des Châssis-Units-Terran.
- **Labo** : on y choisit la recherche à faire et on y réunit les composants nécessaires pour lancer le projet dans
  le Chantier ; une fois le projet présent dans le Chantier, il se réalise en y allouant des ROBX. Exemples de
  recherches : débloquer une strate plus profonde pour la mine ou pour la pompe.
- Les équipements de la Centrale ne comptent pas de `tourelle_garnison`.
- Les catégories d'objets se nomment **Item-<race>-<bâtiment>** : « Équipements de Centrale » devient
  « Item-Terran-Central », « même principe pour le reste ».
- **Toutes les tourelles attaquent le sol et l'air** : plus de distinction contre Sol / contre Air.

### 1.3 Bâtiments-Véhicule (Terran et Zerg)

| Bâtiment-Véhicule | Indispensable |
|---|---|
| Navigation | oui |
| Générateur | oui |
| Quai (Preda, 21/12 : D1439) | oui |
| Poste de combat | non |
| Structure | non |
| Atelier | non |
| Stockage | oui |
| Cuve | non |
| Moteur ou Propulseur | oui |

Pas de radar de bord, pas de lance-missiles. Le **Sonar** est un module qui se place dans l'Atelier.

### 1.4 Châssis-Units

| Race | Type | Terrestre | Aérien |
|---|---|---|---|
| Terran | Marine | Preda-Sol | Preda-Air |
| Zerg | Kamikaze | Chancre | Vermine |
| Zerg | Masse | Grouillant | Nuée |
| Zerg | Artilleur | Cracheur | Gargouille |
| Zerg | Assaut | Cafard | Cafard ailé |
| Zerg | Tank | Béhémoth | Outre |

### 1.5 Bâtiments-Units (Terran et Zerg)

Armement · Structure · Sac · Sol ou Air · Expérience.

## 2. Le jeu tel qu'il est codé (20/12)

- **Colonie** (`donnees/batiments.toml`) : Commandement, Centrale, Tour de drones, Entrepôt, Quai, Spatioport,
  Excavation (`foreuse`), Raffinerie, Fonderie, Façonneuse, Assembleuse, Constructeur, Chantier, Atelier (des
  véhicules), Bourse, Fusionneur, Recycleur, Périmètre. Tous les colons ont tous les bâtiments.
  - à retirer : **Tour de drones**, **Atelier** (des véhicules) ;
  - à ajouter : **Labo**, **Caserne**, **Lance-missile**, **Radar**, **Gare** ;
  - à réserver à une ligue : Façonneuse, Assembleuse, Constructeur, Fusionneur (Worker), Bourse (Trader),
    Lance-missile (Raider), Radar et Gare (Logistique).
- **Structures d'État** (`donnees/chantiers.toml`, `batiments_etat.rs`, D891, D1193) : chaque structure a ses
  bâtiments-chantiers, avec d'autres noms : Bastion = Dépôt, Enceinte, Générateur, Commandement, Caserne ;
  Superviseur = Gare, Douane, Dépôt ; Capitale = Centrale, Eaux, Usine à gaz, Arsenal, Résidence, Raffinerie ;
  Métropole = Port ; Capitale et Métropoles = Rempart, Enceinte, Caserne, Dépôt, Commandement.
  - même schéma partout : Dépôt / Réserve → **Entrepôt**, Enceinte → **Périmètre**, Rempart → **Chantier**,
    Générateur du bastion → **Relais énergétique**, Port → **Quai** ;
  - la Douane, les Eaux, l'Usine à gaz, l'Arsenal, la Résidence ne sont pas dans la liste de Preda (Q-K318).
- **Énergie des structures** : aucune ; la Capitale n'envoie pas de courant (le Relais est nouveau).
- **Recherches** (`recherches.rs`, D988) : les strates plus profondes existent déjà, débloquées autrement (Q-K319).
- **Véhicules** (`donnees/flottes.toml`) : Navigation (`veh_poste`), Générateur, Propulseur (`veh_turbine`),
  Moteur, Poste de combat (`veh_combat`), Structure, Réservoir, Lance-missiles, Radar de bord, Cuve. La soute fait
  partie du châssis.
  - à retirer : **Radar de bord**, **Lance-missiles** (D982), et le Réservoir, absent de la liste (Q-K320) ;
  - à ajouter : **Atelier** (modules, dont le Sonar) et **Stockage** (la soute devient un bâtiment-véhicule).
- **Tourelles** : deux familles par arme, contre Sol et contre Air (D841, D972) → une seule tourelle par arme.
- **Unités** : les Zergs ont déjà leurs 5 classes × sol/air (D842, D843). Les Terrans n'ont que des « escouades »
  de Prédaciens (D1114, D1159) ; les Marines Preda-Sol / Preda-Air et leurs Bâtiments-Units sont nouveaux.

## 3. Lots

| Lot | Contenu | Dépend de |
|---|---|---|
| S1 | Noms des catégories d'objets « Item-Terran-… » ; la tourelle de garnison hors des équipements de Centrale — **codé (D1324)** | — |
| S2 | Tourelles : une seule par arme, contre le sol et l'air (objets, combat, bases migrées, client, Wiki) — **codé (D1326)** | — |
| S3 | Véhicules : retirer radar de bord et lance-missiles — **codé (D1327)**  ; Atelier (Sonar), Stockage — **codé (D1329)**, PROVISOIRE (Q-K320, Q-K323) | — |
| S4 | Colonie : retirer Tour de drones et Atelier — **codé (D1328)** ; bâtiments réservés aux ligues — **déjà en place** (D1146 : kits Worker et Trader) | — |
| S5 | Colonie : Labo (recherches lancées au Chantier, ROBX alloués) — **codé (D1332)** | S4 |
| S6 | Colonie : Caserne, Radar, Gare, Lance-missile — **codé (D1333)**, effets en attente (Q-K327) | S4 |
| S7 | Structures d'État : mêmes noms que la colonie — **codé (D1330)** ; liste de Preda par structure — en attente de Q-K318 | — |
| S8 | Relais énergétique : la Capitale envoie ses MW aux relais — **codé (D1331)** | S7 |
| S9 | Unités Terran : Marines Preda-Sol / Preda-Air, Bâtiments-Units — **codé (D1334)** ; Caserne (humains) — maquette d'abord | S6 |

Chaque lot : une décision, tests, client, Wiki, simulateur, docs. Une maquette d'abord pour les écrans nouveaux
(Labo, Caserne, Relais, Unités), comme le veut la règle « la maquette fait foi ».

## 4. Ce qui attend Preda

- S3 (suite), S4 : les réponses à Q-K320, Q-K321, Q-K323.
- S5, S6, S8, S9 : écrans nouveaux (Labo, Caserne, Radar, Gare, Lance-missile, Relais, unités) : une maquette à valider d'abord.
- S7 : les structures d'État ne changent pas sans validation (D822, D829) ; Q-K318.

## 5. Questions

- **Q-K317** : les catégories hors d'un seul bâtiment (robots, outils, modules, documents…) : quel bâtiment donne leur
  nom ? Proposition PROVISOIRE : celui qui les reçoit (robots → Item-Terran-Excavation, outils → Item-Terran-Chantier,
  androïdes et baies → Item-Terran-Commandement, défense → Item-Terran-Périmètre, véhicules → Item-Terran-Véhicule).
- **Q-K318** : la Douane du Superviseur, les Eaux, l'Usine à gaz, l'Arsenal et la Résidence de la Capitale ne sont pas
  dans la liste : retirés, ou fondus dans un autre bâtiment (Centrale, Caserne…) ?
- **Q-K319** : les strates plus profondes se débloquent aujourd'hui sans Labo : passent-elles toutes par le Labo ?
- **Q-K320** : le Réservoir des véhicules (eau, carburant, D976) n'est pas dans la liste : fondu dans le Stockage ?
- **Q-K321** : les drones (Tour de drones retirée) : où vont-ils ?

## 6. Architecture des unités (Preda, 21/12) — validée, codée (D1417)

Preda (21/12, Q-K328) : « ce ne sont pas des réglages, il faut voir une architecture comme les Châssis-Bâtiment-Terran ;
ce sont des bâtiments qui composent l'unité, dans lesquels on peut mettre des items qui définiront ses caractéristiques ».

Même schéma que la colonie et le véhicule : **châssis → bâtiments → items**. Le châssis seul ne fait presque rien ; ce sont
les items rangés dans ses bâtiments qui donnent ses chiffres.

| Bâtiment-Unit | Items qu'il reçoit | Ce qu'ils décident | Aujourd'hui |
|---|---|---|---|
| **Armement** | une arme (Normale, Perçante, Siège, Magique ; Gen. 1 et 2) et ses munitions | type d'attaque, puissance | codé (D1116) |
| **Structure** | une armure (légère, moyenne, lourde) | type d'armure, défense | codé (D1116) |
| **Sac** | un sac, dans lequel on range le reste | ce que l'unité porte | à faire : c'est la soute du châssis |
| **Sol ou Air** | des bottes, ou un réacteur dorsal | elle marche ou elle vole, sa vitesse | à faire : c'est deux châssis différents |
| **Expérience** | Recrue, Vétéran, Élite | multiplicateur gagné au combat | codé (D1116) |

- **Preda-Sol** et **Preda-Air** : la même unité ; l'item du bâtiment « Sol ou Air » dit laquelle c'est, comme le Moteur ou le
  Propulseur d'un véhicule (D840).
- La Caserne forme les recrues (D1338) ; l'unité sort nue, on la monte ensuite.
- Les items se nomment **Item-Terran-Unit**.
- Même schéma pour les unités de l'Essaim (§ 1.5) : leurs bâtiments sont remplis d'avance par la couvée.
- Bases enregistrées : les Marines d'avant reçoivent les items qui leur rendent leurs chiffres d'aujourd'hui.
