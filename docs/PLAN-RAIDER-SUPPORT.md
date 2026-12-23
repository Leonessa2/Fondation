# Plan · Les ligues Raider et Support

23/12/2026. **Proposé à Preda, en attente de sa réponse. Rien n'est codé.** Branche locale `raider-support` (dossier `code-raider`), partie du site de test (`88d11792`).

## 1. Ce que j'ai constaté

Un Raider puis un Support joués sur une copie locale, de la première connexion à la ligue, puis sur une base que j'ai montée d'un coup au niveau 20.

- **Aucune des deux n'a de métier.** Dans une partie simulée de 30 jours, les quatre joueurs (Worker, Raider, Support, Trader) ont les mêmes bâtiments, aux mêmes niveaux.
- **Attaquer l'Essaim ne rapporte rien.** Deux Bombardiers contre une jeune ruche : 12 salves, sa garde détruite, 222 TX de réparations, « Rien à ramasser ».
- **Piller une colonie ne vaut pas la flotte** : environ 1 t de minerai, avec au moins 88 800 TX de véhicules.
- **Aider le front coûte de l'argent** : la Capitale rembourse la moitié de ce qu'on livre à un bastion.
- **Les quatre avantages du Support sont marqués « à venir »**, et il n'a plus de bâtiment à lui.
- **Le Chasseur offert au Raider arrive en carcasse** : environ 5 700 TX d'achats et 23 gestes avant de rouler.
- **Le seul vrai contenu propre aux deux** : leur épreuve de la semaine, 450 TX au plus. Celle du Support (placer ses appuis sur une grille) est la meilleure idée à porter sur le vrai front.

## 2. Le Raider : il va chercher

**Sa journée.** Il repère une ruche, choisit sa flotte et ses munitions, frappe, regarde le replay, ramène le butin, répare, repart. Une ruche garde ses blessures : on l'use en plusieurs fois.

**Son butin.** Il dépend des dégâts faits, et il faut de la place pour le rapporter : plus d'armes, ou plus de soute. Une ruche déjà vidée donne moins, il faut changer de proie.

**Ses proies**, toutes déjà sur la carte : les jeunes ruches, les petites hordes en route, les camps de bandits. Chaque jour, son tableau de chasse en montre trois à sa mesure.

| Il monte | Pourquoi | Il délaisse |
|---|---|---|
| Spatioport | plus de véhicules et de flottes | Fonderie |
| Périmètre | la base tient pendant qu'il est dehors | Façonneuse |
| Lance-missiles | ouvrir la ruche avant l'assaut | Assembleuse |
| Recycleur | tirer des matières de son butin : son usine à lui | Constructeur |
| Caserne | ses Marines | Fusionneur |

**Sa quête : la Balafrée.** Une bête s'échappe d'une ruche qu'il a attaquée. Elle revient ailleurs avec les blessures qu'il lui a faites, jusqu'à ce qu'il l'achève.

## 3. Le Support : il fait tenir

**Sa journée.** Il lit le front (quel bastion sera frappé, par quoi, à quelle heure), y place ses appuis, les fournit, puis voit ce qui a tenu grâce à lui.

**Ses appuis**, comme dans son épreuve mais sur la vraie carte : le radar aide les tourelles à toucher, l'atelier répare le bastion et les flottes des autres joueurs, le ravitailleur remplit les munitions. Chacun a une portée, consomme des plaques ou du carburant, et peut être attaqué.

**Sa paie.** Ce qui a vraiment servi : points réparés, munitions tirées, coup encaissé. Un appui posé au mauvais endroit ne rapporte rien.

| Il monte | Pourquoi | Il délaisse |
|---|---|---|
| Atelier | réparer les véhicules des autres | Fonderie |
| Quai et Entrepôt | recevoir et stocker plaques et munitions | Façonneuse |
| Spatioport | plus d'appuis dehors en même temps | Assembleuse |
| Cuisine | nourrir les garnisons | Constructeur |
| Périmètre | tenir sa propre base | Fusionneur |

**Sa quête : le bastion perdu.** Il choisit un bastion tombé et le remet debout : le faire nettoyer, le rebâtir, le garnir, tenir le premier assaut. Son nom reste sur la fiche du bastion.

## 4. Ce qui relie les trois ligues

- **Chaque jour** : le Worker fabrique munitions, plaques et missiles ; le Raider et le Support les consomment. Près d'un atelier du Support, le Raider enchaîne ses assauts sans rentrer.
- **Chaque semaine, une opération par planète** : une ruche et le bastion d'en face. Les Raiders usent la ruche, les Supports tiennent le bastion, les Workers fournissent les deux. Chacun est payé pour sa part. Elle s'ajoute aux épreuves et à la guerre des drapeaux.
- **Seul sur sa planète**, chacun peut jouer : les ruches et les bastions de l'État suffisent.

## 5. Les gains

- **La règle** : à niveau et temps de jeu égaux, les trois ligues gagnent à peu près autant, à 15 % près. Repères du Worker : 4 500 TX par jour au niveau 5, 9 000 au 10, 25 000 au 20.
- **Pas d'emballement** : la place en soute, l'usure et les ruches qui se vident limitent les gros joueurs. Je suivrai la courbe que la conversation d'origine est en train de lisser.
- **Réservé aux membres de la ligue**, comme les commandes du Worker. Les autres peuvent toujours se battre et livrer, comme aujourd'hui.
- **Le véhicule offert arrive monté**, sans munitions.

## 6. Trois choix pour Preda

1. **De quoi vit le Raider ?** Ma proposition : d'abord de l'Essaim ; les raids contre les colonies des autres planètes restent, en plus. L'autre voie : d'abord des autres joueurs, avec de vraies pertes pour eux.
2. **Quel bâtiment pour le Support ?** Ma proposition : l'Atelier, qui existe déjà. Tout le monde le garde, seul le Support y répare les véhicules des autres. L'autre voie : un bâtiment neuf.
3. **L'opération de la semaine est-elle commune aux trois ligues ?** Ma proposition : oui. L'autre voie : chaque ligue garde sa semaine à elle.

## 7. L'ordre des lots

1. Raider : butin des ruches, tableau de chasse, véhicule offert monté.
2. Support : appuis sur le vrai front, paie, Atelier.
3. Opération de la semaine.
4. Les deux quêtes.

À chaque lot : essais, images aux trois tailles, Wiki. Tout reste en local.

## Annexe · Les mesures

Banc : `crates/moteur/tests/banc_raider.rs`, à lancer avec `cargo test -p moteur --test banc_raider -- --ignored --nocapture`. Prix des flottes armées en Gen I.

| Contre une jeune ruche (niveau 5) | Santé ôtée | Réparations |
|---|---|---|
| 1 Bombardier (7 200 TX) | 6 % | 132 TX |
| 2 Bombardiers | 12 % | 68 TX |
| 4 Bombardiers | 25 % | 77 TX |
| 8 Bombardiers | 51 % | non relevé |

Une ruche du niveau 5 avec toute sa garde demande 24 Bombardiers pour tomber ; à partir du niveau 15, 24 véhicules n'y suffisent plus.

| Contre une horde en route | Résultat |
|---|---|
| 10 bêtes (niveau 5) | 1 Bombardier la détruit, 167 TX de réparations |
| 15 bêtes (niveau 10) | 2 Bombardiers, 253 TX |
| 25 bêtes (niveau 20) | 4 Bombardiers, 216 TX |
| 380 à 950 bêtes (vers un bastion) | 8 Cuirassés y restent, à chaque essai |

Les grandes hordes ne sont donc pas des proies pour un joueur seul : c'est le bastion, aidé par les Supports, qui les reçoit. Une telle horde lui ôte 5 à 15 % d'état par coup.

Simulation, 30 jours, trois connexions par jour, TX en caisse : Worker 285 864 · Support 138 257 · Trader 15 799 · Raider 9 336. Le Raider simulé attaquait chaque jour avec un seul Buggy et perdait à chaque fois : son chiffre dit surtout que le raid ne nourrit pas.

Pas essayé en vrai : la flotte envoyée en soutien d'un bastion, la réparation d'une structure, un raid contre un autre joueur (mesuré au banc seulement).
