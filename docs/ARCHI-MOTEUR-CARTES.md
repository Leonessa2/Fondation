# Moteur de cartes — architecture proposée (07/12/2026)

> Statut : **validée par Jonathan le 07/12/2026** (les 6 points du §12). Condition : **avant de fabriquer le K421, un rendu exemple** lui est montré pour vérification. Rien n'est encore inscrit dans BIBLE ni DECISIONS.
> Suite du cahier `docs/BRIEF-OUTIL-CARTES.md`. Première planète : **Teide**.

## 1. En une phrase

Un seul moteur en **Node** (déjà installé sur le PC) fabrique, à partir d'**une graine et d'un fichier de réglages par planète**, toutes les couches de la carte, les lieux, les lignes, le mucus de chaque couvée, les forts et bastions, les zones d'événements, puis **vérifie tout** et **exporte** vers le jeu. Les images sont rendues à part, à la fin.

## 2. Les étapes du moteur (une couche = un fichier)

Chaque étape lit les fichiers des étapes d'avant et écrit les siens. Quand on change quelque chose, **on ne relance que les étapes qui suivent**.

| # | Étape | Ce qu'elle produit | Relancée quand… |
|---|---|---|---|
| 1 | **Relief** | altitude de chaque point (2 u par case, 2400 × 1500), forme des continents et des montagnes | on change la graine ou la forme |
| 2 | **Eau et sol** | mer, lacs, rivières, type de sol (roche, sable, forêt, volcan…), **côtés de marée A et B** | relief changé |
| 3 | **Passages de marée** | gués, chaussées et basses terres **sculptés dans le relief** jusqu'à atteindre la règle des 50 % | relief changé ou réglage de marée |
| 4 | **États** | une grille de passage (10 u par case, 480 × 300) pour **chaque saison × chaque état de marée** | eau, sol ou saisons changés |
| 5 | **Lieux** | Capitale, Métropoles, emplacements de base, départs, Superviseurs, gisements | on déplace ou ajoute un lieu |
| 6 | **Lignes de train** | le réseau, hors mucus (D222) | lieux déplacés |
| 7 | **Essaims** | plusieurs essaims par planète, leurs couvées, et pour chaque couvée une **carte d'avancée** du mucus | une couvée déplacée |
| 8 | **Front** | forts, bastions au bord du mucus, bastions de repli sur la ligne, sur terre ferme partout, avec la place des tourelles | couvées ou lignes changées |
| 9 | **Événements** | zones : épaves, coulées de boue et de magma, sables mouvants, sorties de ver de nidus, lacs gelés qui cèdent | relief ou lieux changés |
| 10 | **Contrôles et rapport** | marée 50 %, saisons, interconnexion, D199, D222, terre ferme, équilibrage du système | toujours |
| 11 | **Export jeu** | `cartes-jeu/<planète>/`, `code/donnees/carte_<planète>.toml`, grilles `.bin` | seulement si les contrôles passent |
| 12 | **Images** | K, K4, K42, K421, calques de mucus, tuiles de marée | à la demande, à la fin |

**Déplacer un lieu** : on écrit sa nouvelle place dans le fichier de réglages de la planète, et le moteur relance les étapes 5 à 11 en quelques secondes. Le relief, l'eau et les états ne bougent pas.

## 3. Graine et réglages par planète

Un dossier par planète : `maquettes/outils/carte/moteur/planetes/teide.json`.

- **graine** : un nombre. Même graine + mêmes réglages = exactement la même carte.
- **forme** : continents, archipels ou supercontinent, part de mer, chaînes de montagnes, volcans.
- **type** : tempérée, glacée ou aride (déduit de l'aspect actuel). Teide : **tempérée**.
- **saisons** : ce qui change à chaque saison (voir §5).
- **marée** : force, emplacement des côtés A et B, cible de 50 %.
- **lieux** : nombre de Métropoles, d'emplacements, de Superviseurs ; **lieux posés à la main** (ils passent avant le calcul automatique).
- **essaims** : type de zerg, couleur et aspect du mucus, nombre de couvées.
- **événements** : types autorisés sur cette planète.

**Pour que les planètes ne se ressemblent pas** : la forme des terres ne vient pas seulement de la graine, mais d'un **modèle de forme** choisi par planète (un grand continent coupé de mers intérieures, une ceinture d'îles, deux masses reliées par des isthmes, des plateaux et des canyons…). Le rapport compare les 12 planètes et signale celles qui se ressemblent trop.

## 4. La marée

Le cycle validé (24 h, en miroir, 3 h de montée, 9 h fixes) donne **trois images de la carte** :

| État | Durée par jour | Côté A | Côté B |
|---|---|---|---|
| **A plein** | 9 h | pleine marée | marée basse |
| **mi-marée** | 2 × 3 h | à mi-hauteur | à mi-hauteur |
| **B plein** | 9 h | marée basse | pleine marée |

- Les deux côtés sont deux moitiés de la planète, avec une bande de passage entre elles.
- 4 saisons × 3 états = **12 grilles de passage** par planète (aujourd'hui 8).
- Le serveur passe d'un booléen « marée haute » à ces trois états (changement dans `marees.rs` et `trajets.rs`, plus tard, avec ton accord).

**Comment le moteur atteint les 50 %** : il ne se contente pas de mesurer, il **sculpte**. Il repère les endroits où un trajet important passe près de la mer, puis y abaisse le terrain jusqu'à la zone de marée (une chaussée qui se noie, une basse terre) ou y crée un gué qui n'existe qu'à marée basse. Il mesure, ajuste, recommence, jusqu'à la cible dans chaque saison.

**La mesure** (même méthode que `maquettes/front-essaim/reel.js` et `essais.json`) :
- environ 60 trajets de référence : base → Métropole, base → Capitale, Métropole ↔ Métropole, Métropole → Capitale ;
- chemin calculé avec exactement les règles du serveur (`trajets.rs` : 8 voisins, diagonales, cases lentes ×2,5) ;
- un trajet « change » si sa durée varie de plus de 15 % ou s'il change de route ;
- **comparaison entre A plein et B plein**, dans chacune des 4 saisons ; cible : 45 à 55 % des trajets changent ;
- au moins 2 axes majeurs (Métropole ↔ Métropole ou Métropole ↔ Capitale) changent de route ;
- dans les 12 états, toute base rejoint sa Métropole et la Capitale.

## 5. Les saisons de Teide (tempérée)

| Saison | Effet sur les trajets |
|---|---|
| Printemps | fourrés denses dans certaines forêts (lents ou fermés) |
| Été | rivières basses : des gués s'ouvrent |
| Automne | crues : les gués et des fonds de vallée ferment |
| Hiver | lacs gelés : de vrais raccourcis ; cols enneigés fermés |

Contrôle : au moins un lac gelé qui raccourcit un trajet de plus de 20 %, et au moins un chemin qui ferme dans la saison opposée.

## 6. Essaims et mucus

- Une planète peut avoir **plusieurs essaims** (type de zerg, couleur, aspect du mucus).
- Chaque couvée appartient à un essaim et a sa **carte d'avancée** : pour chaque case, à quelle « force » de la couvée le mucus l'atteint (il suit le terrain, pas un simple cercle).
- Le jeu choisit la force du moment ; l'étendue du mucus en découle, sans recalcul.
- Images : pour chaque couvée, **quelques stades de mucus précalculés** (par exemple 5, du plus petit au plus grand), en calque transparent. Le jeu affiche le stade qui correspond. Couvée tombée = calque retiré.
- D199 (rien attribué sous le mucus) et D222 (aucune ligne dans le mucus) sont vérifiés **au stade le plus grand**.

## 7. Forts, bastions et bastions de repli

Pour chaque front de couvée :
- un **bastion** au bord du mucus (stade moyen), sur terre ferme dans les 12 états ;
- plus loin, sur une ligne de train, un **bastion de repli** qui borne l'avancée si le premier tombe ;
- un rayon libre autour des deux (et des bases) pour les tourelles terrestres et anti-air ;
- des **forts** répartis pour que chaque Métropole et la Capitale soient couvertes de façon équilibrée.

## 8. Export vers le jeu (même format qu'aujourd'hui, élargi)

`cartes-jeu/<planète>/` :
- `lieux.json`, `lignes.json`, `gisements.json`, `essais.json` (mêmes champs qu'aujourd'hui, plus les forts, bastions, bastions de repli, essaims et couvées) ;
- `grille_<saison>_<A|mi|B>.png` (12 grilles, mêmes codes qu'aujourd'hui) ;
- `relief.bin` : altitude, sol, eau, côté de marée en tout point (pour le décor des combats et la vue Lieu, B8) ;
- `mucus/<couvée>.bin` : la carte d'avancée de chaque couvée ;
- `evenements.json` : zones et points d'événements ;
- `rapport.json` et `rapport.html` : contrôles et équilibrage, lisibles.

`code/donnees/carte_<planète>.toml` (comme aujourd'hui) et les grilles `.bin` pour le serveur, écrits par le même bouton.

## 9. Images

- Niveaux gardés : **K, K4, K42, K421** (K421 maximal).
- **Fond sans mucus**, une version par saison, à mi-marée.
- **Tuiles de marée** (A plein, B plein) **seulement là où la côte change** ; ailleurs on garde la tuile commune.
- **Calques de mucus** transparents, par couvée et par stade, couleur de l'essaim.
- **Le style reste celui du jeu actuel** : les images seront dessinées en reprenant le rendu v3 (`render3.py`) qui a fait les cartes publiées, dans **Docker** (il demande Python, numpy et opencv), mais en lisant les couches du nouveau moteur. Le mucus en est sorti et dessiné à part.
- Poids estimé pour une planète : environ 4 à 6 Go au K421 sur le serveur (4 saisons + tuiles côtières de marée). Le joueur ne télécharge que ce qu'il voit.

## 10. Outillage

- **Node** pour tout le calcul (étapes 1 à 11) : rien à installer, et le même code tourne dans l'**éditeur** (page web de l'atelier, plus tard) où l'on glisse les lieux.
- **Docker** seulement pour les images (étape 12), avec le rendu v3 repris.
- Dossier : `maquettes/outils/carte/moteur/` (la chaîne v3 reste à côté, intacte).
- Une commande : `node moteur.mjs teide` (tout), `node moteur.mjs teide --depuis lieux` (à partir d'une étape), `node moteur.mjs teide --controles`.
- Durée visée : relief et états en quelques minutes ; déplacement d'un lieu et contrôles en moins d'une minute.

## 11. Ordre de travail proposé

1. Étapes 1 à 4 sur Teide (relief, eau, marée sculptée, 12 grilles) + mesure de la marée → **premier contrôle : 50 % dans chaque saison**.
2. Étapes 5 à 8 (lieux, lignes, essaims, bastions) + contrôles D199, D222, terre ferme, interconnexion.
3. Étapes 9 à 11 (événements, rapport, export).
4. Images (étape 12), puis Aliare et Celean pour équilibrer Hélia.
5. Plus tard, avec ton accord : changement du serveur (3 états de marée) et mise en production.

## 12. Ce que je te demande de valider

1. **Node pour le calcul, Docker pour les images** (rendu v3 repris pour garder le style).
2. **Trois états de marée** (A plein, mi-marée, B plein), donc 12 grilles par planète.
3. **La mesure des 50 %** : entre A plein et B plein, dans chaque saison, cible 45 à 55 %.
4. **Mucus en stades précalculés** par couvée (5 stades), plutôt qu'un calque refait chaque heure par le serveur.
5. **Teide tempérée**, avec les saisons du §5.
6. **L'ordre du §11** : la marée d'abord.
