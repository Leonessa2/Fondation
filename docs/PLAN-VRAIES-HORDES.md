# Les vraies hordes dans les tranchées : ce qui changerait dans l'équilibre

Proposition du 31/12/2026. **Preda a dit oui le 31/12 ; c'est codé (D2061).** Le texte qui suit est l'étude d'origine : les chiffres retenus sont dans D2061 et `donnees/tranchees.toml`. Les règles sont dans `PLAN-DEFENSE-COLONIE.md`.

## En bref
- **Aujourd'hui, une horde ne se perd pas.** Dès que la moitié de ses places de tourelle sont prises, avec des munitions, une base repousse toutes les hordes du banc, à tous les niveaux essayés. Les dégâts se réparent seuls en moins d'un quart d'heure.
- **Avec les tranchées, bien ou mal défendre compte vraiment.** On peut donc perdre une attaque. C'est le vrai choix à faire.
- **Trois réglages sont à changer avant de brancher quoi que ce soit** : la taille des hordes, le coût du chantier et les munitions.
- **Mon conseil** : oui, mais d'abord les hordes seulement, pas les raids entre joueurs, et après une semaine d'essai à blanc sur le site de test.

## Ce que fait le jeu aujourd'hui
Mesuré le 31/12 sur le vrai moteur (`banc_des_hordes_a_sa_mesure`, 20 hordes par ligne).

| Base | Tourelles | Repoussées | Dégâts par horde |
|---|---|---|---|
| Sortie de la prise en main | 3 | 20 sur 20 | 0,2 % |
| Bâtiments au niveau 5 | 0 | 0 sur 20 | 3,7 % |
| Bâtiments au niveau 5 | 4 | 20 sur 20 | 1,0 % |
| Bâtiments au niveau 20 | 0 | 0 sur 20 | 3,5 % |
| Bâtiments au niveau 20 | 8 | 20 sur 20 | 1,6 % |
| Bâtiments au niveau 50 | 0 | 0 sur 20 | 5,0 % |
| Bâtiments au niveau 50 | 15 | 20 sur 20 | 1,5 % |

- La base se répare seule de 20 points par heure. Une horde repoussée coûte donc 1 à 9 minutes de réparation, une horde perdue 15 minutes au plus.
- Une horde arrive 14 à 22 heures après la précédente.
- Sa taille suit pour moitié la défense du joueur, pour moitié le niveau de sa base (D2047).
- Les flottes à la base ne se battent pas contre les hordes, seulement contre les raids.

## Ce que donnent les tranchées
Mesuré dans l'exercice, huit attaques de plus en plus dures, six parties par ligne.

| Façon de jouer | Attaques tenues sur 8 |
|---|---|
| Ne rien faire | 3 |
| Creuser et piéger au hasard | 5,3 |
| Bien jouer | 7,2 |

L'écart entre un bon et un mauvais joueur passe de presque rien à plus du double. « Bien jouer » vient d'un joueur automatique qui essaie beaucoup : un humain fera sans doute un peu moins bien.

## Ce qui changerait

### 1. La taille des hordes
**Le problème.** Si la taille continue de suivre la défense, creuser fait venir plus d'ennemis : le joueur travaille des semaines pour rester au même point.

**Proposition.**
- La taille vient du **niveau de la base** seul, avec la même montée douce de 14 jours pour un nouveau joueur.
- Elle bouge ensuite un peu selon le dernier combat : une horde écrasée, la suivante est 10 % plus grosse ; une horde qui passe, la suivante est 15 % plus petite, car la couvée n'envoie pas plus que nécessaire. Toujours entre 60 % et 120 % de la taille normale.
- Creuser au-delà de ce plafond est donc un vrai gain, et un joueur en difficulté souffle. Cela respecte ta demande : « une pression constante mais toujours gérable ».

### 2. Le nombre de créatures
Une vraie horde compte à peu près 1 à 25 créatures (estimation d'après sa force). L'exercice en montre 110 à 340 : les pièges sont faits pour des foules.

**Proposition** : une créature du jeu = **un groupe de dix** à l'écran. Les couvées gardent leur production et leur stock, rien n'apparaît par magie.

### 3. Ce qu'on risque
On garde les 5 % de dégâts au plus et aucun bâtiment détruit. Le risque se déplace :

| Aujourd'hui | Avec les tranchées |
|---|---|
| Quelques minutes de réparation | Des pièges cassés, à réparer avec du fer |
| 10 kg de munitions par tourelle et par combat | Des munitions comptées au tir |
| Aucun véhicule engagé | Les véhicules postés dehors peuvent tomber |

**But visé** : un joueur qui s'occupe de sa défense gagne environ 3 attaques sur 4. C'est déjà ce que vise la horde réveillée par la toxine.

### 4. Le chantier
C'est le réglage le plus éloigné du vrai jeu.

| | Exercice | Vrai jeu |
|---|---|---|
| Un Robx rapporte par jour | 20 kg de fer | 2,9 tonnes de minerai brut (Gen I) |
| Robx au départ | 12 | 3 |
| Attaques en 26 jours | 8 | environ 35 |

À une tuile par Robx et par jour, chaque tuile coûterait près de 3 tonnes de minerai, et un débutant devrait arrêter un tiers de sa mine.

**Proposition de départ** : une tuile = 8 heures d'un Robx Gen I, moins avec un meilleur Robx (environ 2 heures en Gen V). Les six tranchées de départ sont offertes par la prise en main. Les prix des pièges, 20 à 130 kg de fer, seraient à revoir de la même façon.

### 5. Les munitions
Mesuré le 31/12 : 432 combats de l'exercice, réserves pleines, de 6 à 110 tuiles, 5 ou 9 tourelles.

| | Munitions par tourelle et par combat |
|---|---|
| Vrai jeu, aujourd'hui | 10 kg, toujours |
| Exercice, en moyenne | 5 kg |
| Exercice, quand le joueur joue bien (48 combats) | 5 kg |
| Exercice, la tourelle la plus sollicitée | 34 kg |

- **Contrairement à ce que je pensais, creuser ne fait pas exploser la consommation** : 5 kg avec les six tranchées de départ, 6 kg avec 110 tuiles.
- Les véhicules ennemis coûtent deux fois plus que les petites créatures : environ 7 kg contre 3 kg.
- Une tourelle postée dehors s'est vidée au moins une fois dans un combat sur trois, contre un sur dix quand toutes sont dans la base.
- **Tel quel, les Workers vendraient donc deux fois moins de munitions.** Proposition : doubler le poids d'un tir et du chargeur. Le combat reste le même, et la moyenne revient aux 10 kg d'aujourd'hui.

### 6. Les flottes
- Poster une troupe devient utile contre les hordes, ce qui n'existe pas aujourd'hui.
- Le risque : que tout le monde garde ses flottes à la maison au lieu de voyager.
- **Proposition** : par défaut, une flotte reste sous le bouclier et n'entre pas dans le calcul de la horde. La poster dehors est un choix, avec un vrai gain et une vraie perte possible.

### 7. D'où ils viennent
Dans l'exercice, l'arrivée est annoncée avec un pourcentage. Dans le vrai jeu, la horde marche déjà sur la carte. **Proposition** : elle entre par le côté d'où elle arrive vraiment, et ses groupes s'écartent ensuite vers le côté faible. Regarder la carte et avoir un radar deviennent utiles.

## Qui gagne, qui perd

| Joueur | Ce qui change | À surveiller |
|---|---|---|
| Débutant | Peut perdre une attaque pour la première fois | La horde de la prise en main reste gagnée d'avance |
| Joueur régulier | Un projet de base, jour après jour | Que creuser ne devienne pas une corvée |
| Joueur souvent absent | Ses pièges s'usent sans lui | Réparation automatique tant qu'il a du fer |
| Grande base sans défense | Perd plus souvent, sans perdre plus à la fois | Rien de grave : 5 % au plus |
| Worker | Fabrique pièges et munitions, en vend plus | Que les autres joueurs ne dépendent pas tous de lui |
| Logistic | Livre fer et munitions | — |
| Support | Poste sa flotte chez les autres | Qu'il ne perde pas sa flotte chaque jour |
| Raider | Rien au début | Voir les raids ci-dessous |

## Ce qui ne changerait pas
- Les bastions, les couvées, les Superviseurs, les Métropoles et la Capitale gardent leur combat actuel.
- Le serveur calcule, le joueur regarde ensuite : aucun ordre pendant l'attaque.
- Une attaque par jour environ, 5 % de dégâts au plus.
- La garnison reste à l'abri tant que le bouclier tient.

## Les raids entre joueurs : plus tard
Des tranchées pleines de pièges rendraient une base très dure à prendre par la route, alors que les flottes aériennes passeraient au-dessus. Tout le métier de Raider changerait d'un coup. **Conseil** : laisser les raids comme aujourd'hui, regarder un mois de vraies hordes, puis en reparler.

## Le calcul sur le serveur
Mesuré le 31/12 sur le PC de Preda, un combat à la fois, 60 tuiles et 24 pièges.

| | Temps par combat |
|---|---|
| Combat actuel du jeu | moins d'une milliseconde |
| Combat de tranchées, version de la maquette | 0,4 seconde en moyenne, 0,9 au pire |
| Le même en Rust (estimation) | 0,2 seconde en moyenne, 0,45 au pire |

- L'estimation vient d'un morceau du calcul, le déplacement de la foule, écrit dans les deux langages : Rust y va 2,1 fois plus vite. Le combat entier n'est pas porté, et le serveur du jeu peut être plus lent que ce PC.
- **Une attaque par colonie et par jour passe sans peine** : 1 000 colonies demanderaient environ 3 à 4 minutes de calcul par jour, sur un seul cœur.
- **Rejouer le combat n'est plus possible** comme aujourd'hui : une quinzaine de fois pour tailler la horde (3 secondes), quarante fois pour afficher les chances (8 secondes). La taille selon le niveau (point 1) règle le premier cas. Pour le second, quelques essais suffiront, calculés sur l'appareil du joueur.
- Il faudra une file d'attente : jamais deux gros combats en même temps sur le serveur.
- Un terrain de 48 tuiles avec ses pièges pèse environ 4 Ko par colonie.

## Dans quel ordre
1. **Porter les règles en Rust**, avec les mêmes résultats que l'exercice pour la même partie.
2. **Régler avec le simulateur** : taille, chantier, prix des pièges, munitions. But : 3 attaques gagnées sur 4 pour un joueur qui s'en occupe.
3. **Une semaine à blanc sur le site de test** : le serveur calcule les deux combats, seul l'ancien compte. On compare.
4. **Basculer les hordes** sur le site de test, avec un réglage pour revenir en arrière.
5. **Tes retours**, puis la production si tu le décides.
6. **Les raids**, seulement après.

## Décidé par Preda le 31/12
- **On peut perdre une attaque**, si l'on joue mal ou si l'on préfère investir ailleurs.
- **Personne n'a tous les pièges** : on en trouve sur les épaves, on en achète, et seul un Worker en fabrique.
- **Les tuiles restent tirées au hasard** : le terrain est compliqué, on creuse là où il le permet.
- **La cinématique d'une attaque montre les vrais aménagements** : tranchées, pièges, bunkers et tourelles de la colonie attaquée, que l'attaquant soit une horde ou un joueur. Le serveur devra donc les garder et les joindre au combat ; aujourd'hui, ceux du terrain d'exercice restent dans le navigateur.
- **Tout se montre, presque rien ne s'écrit** : le chantier, les choix et l'ennemi se comprennent à l'image.

Mesuré dans la maquette (4 parties de 8 attaques, joueur automatique) : sans Constructeur, avec une épave et trois offres par attaque, 25 attaques tenues sur 32 ; avec le Constructeur, 29 sur 32.

## Ce que Preda doit décider
1. ~~Accepter que l'on puisse perdre une attaque~~ : oui, le 31/12.
2. **La taille selon le niveau de la base**, et non plus selon la défense ? Conseil : oui.
3. **Les raids laissés de côté** pour commencer ? Conseil : oui.

Tous les autres chiffres sont des réglages, que Claude mesure et propose.
