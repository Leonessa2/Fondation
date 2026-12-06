# GAMEPLAY — Bâtiments de la base (cahier des charges de Jonathan)

_Écrit le 02/12/2026 à partir des explications de Jonathan (20 h 30). Ce fichier est le point de départ de la conversation « Gameplay »._
_Ce qui est ici est la volonté de Jonathan : à transformer en règles chiffrées (BIBLE.md §5) et en décisions numérotées (DECISIONS.md)._

## Règles communes à tous les bâtiments
- **Amélioration (up) immédiate** : on profite tout de suite du niveau gagné ; un **temps de recharge (cooldown)** empêche d'enchaîner
  l'up suivant tout de suite. (Remplace l'idée « chantier qui dure » des maquettes.)
- **Chaque bâtiment consomme des Watts.**
- La plupart des bâtiments ont des **emplacements** pour des objets / outils / équipements (D129).
- **Un objet posé ne se retire pas depuis son emplacement (D575)** : on clique l'emplacement, et le panneau d'interaction (visiophone)
  propose « Retirer vers l'Entrepôt ».
- **Trop stocker abîme** : si le joueur met plus que la capacité d'un bâtiment, son état baisse (comme l'Entrepôt, D130).
- Fonctionnement en **débits horaires** (`/h`) entre équipements ; la production réelle est limitée par le **maillon le plus faible**.

## Centrale (énergie — esprit centrale thermique / nucléaire)
Pas un simple niveau qui donne de l'énergie : le joueur **installe et gère des équipements** reliés par des débits horaires.
1. **Pompes (Gen. X)** : fournissent un débit d'eau (`m³/h`). Pas de stockage : elles pompent dans les nappes phréatiques.
2. **Chaudière (Gen. X)** : consomme de l'eau (`m³/h`) et un **combustible** (`biomasse`, `charbon`, `carburant`, `gaz` ou `nucléaire`)
   pour produire de la **vapeur** (`/h`). Le joueur charge le combustible dans le **stockage du bâtiment**.
3. **Turbine (Gen. X)** : consomme de la vapeur (`/h`) pour produire l'**électricité (MW)**.
- **Règle de flux** : la production finale est limitée par le maillon le plus faible (pompes, chaudière, turbine, combustible).
- **Charge de la chaudière** réglable de 0 % à 100 % pour économiser le combustible :
  - plus on pousse vers 100 %, plus le combustible par MW coûte cher (rendement décroissant) ;
  - à charge modérée (60–80 %), le rendement est plus intéressant ;
  - à 0 %, combustible et production tombent à zéro ;
  - formule testée : `production_ratio = r` (r entre 0 et 1), `conso_combustible_ratio = r^1.3`, l'eau suit la demande réelle.
- **Surcadençage** : un réglage pousse au-delà du nominal mais fait **baisser l'état** (intégrité) du bâtiment.
- **Trop de combustible stocké** (au-delà de la capacité) : l'état du bâtiment baisse.
- **Origine des combustibles** : biomasse = en tuant des Zergs (via le Recycleur) ; charbon et gaz = extraction ;
  charbon et carburant (pétrole) = achetables à la Métropole ; nucléaire = missions / événements.

## Commandement
Emplacements pour des **androïdes ou des humains**, qui donnent de la **capacité CPU** ; ils coordonnent la base.
Les ups augmentent le **nombre de places**.

## Tour de drones
Fabrique des drones d'**exploration**, d'**espionnage** et de **réparation**. Son niveau fixe le **nombre de drones** utilisables et
leur **autonomie**. _(À travailler.)_

## Atelier (craft)
Crée les **crafts de blueprints** (plans). Ses ups : agrandissent son **petit stockage**, **accélèrent** le craft, permettent de prendre
**certains plans**, donnent **parfois un emplacement d'équipement**.

## Entrepôt
Ses ups agrandissent la **capacité de stockage**, comptée **au poids** (ex. 6 objets identiques = 6 kg) : un up donne beaucoup de place
(ex. +50 places), contrairement à l'Atelier.

## Quai
- Son niveau fixe **quels vaisseaux il peut recevoir** pour charger / décharger. Le **niveau d'un vaisseau = somme des niveaux de ses
  composants** ; ex. vaisseau niv. 60 → Quai niv. 6 requis.
- Un vaisseau plus haut que le Quai peut toujours **larguer** sa cargaison sur la colonie, mais **pas de transfert base → vaisseau**.
- Le Quai **répare les vaisseaux** ; il a des **emplacements pour des robots**.

## Spatioport
Fixe le **nombre de flottes** utilisables (**1 tous les 10 niveaux**). **Produit** les vaisseaux et les **stocke**.

## Périmètre
Emplacements pour des **tourelles terrestres ou aériennes**. Équipement **dôme** activable temporairement : consomme énormément de Watts.

## Fusionneur
Crée un **équipement de vaisseau de haut niveau d'un coup** au lieu de l'améliorer un par un. Ex. : 30 « postes de commandement » en
stock → un poste de commandement niv. 5 (niv. 1 = 1 objet, niv. 2 = 2 objets de plus pour l'up, etc.). **Produit des déchets.**

## Recycleur
- Recycle les **débris de vaisseaux** tombés sur la colonie quand on fait perdre du % à un attaquant.
- **Broie les Zergs** pour produire de la **biomasse**.
- Permet de **supprimer des objets**, de **jeter du minerai** ou les **déchets** de l'exploitation et des bâtiments de production.

## Foreuse
Ses ups permettent d'installer **davantage de ROBX** (de différentes générations) pour produire du **minerai brut**.
Les ROBX utilisent du **GPU**.

## Raffinerie
- Ses ups augmentent son **stockage** et la **quantité de minerai traité**.
- Chaque planète produit **un minerai propre** et **deux minerais communs**. La Raffinerie produit aussi des **déchets**.
- **Tri large**, **tri fin**, et même **tri sélectif** débloquable en installant des **outils**.

## Fonderie
Transforme les minerais en **lingots**. Ses ups : plus de **stockage** et de **minerai traité** ; **plusieurs recettes**.

## Façonneuse (fusionnée avec l'Assembleur)
Même principe que Satisfactory : combinaison de **2 à 4 objets**. Ses ups : plus de **stockage**, plus de **cadence**, et une **place
d'outil tous les 10 niveaux**.

## Bâtiments de ligue
- **Bourse** — ligue **Trader**.
- **Radar** — ligue **Support** : déploie des **stations radar** qui détectent tous les vaisseaux en vol dans leur rayon (selon la
  puissance) ; une station peut être **prise pour cible** ; à 0 % d'état elle ne marche plus et doit être **réparée**.
- **Lance-missiles** — ligue **Raider** : lance des missiles vers des **flottes**, des **colonies**, des **Capitales** ennemies, des
  **vaisseaux en orbite**, des **bases zergs**.

## Ce qui change par rapport aux décisions récentes — **tranché le 03/12/2026 : D300 à D314** (fiches : BIBLE §5.4 et §8.7)
- **Surcadence** : retirée partout le 02/12 (D137, D138) ; elle **revient pour la Centrale** (surcadençage qui use l'état).
- **Façonneuse + Assembleur** fusionnent (la vue Composant en a encore deux).
- **Familles / ligues** : D138 classe Fonderie, Façonneuse, Assembleur en « Ligue Worker » ; ici les bâtiments de ligue sont Bourse
  (Trader), Radar (Support), Lance-missiles (Raider). À clarifier : quel bâtiment pour la ligue Worker ?
- **Améliorations immédiates + temps de recharge** au lieu de chantiers qui durent (maquettes et feuille de route phase 3).
- **Nouvelle ressource GPU** (pour les ROBX), à côté du CPU du Commandement.
- **Quai** : réparation des vaisseaux et emplacements de robots ; règle niveau du vaisseau = somme de ses composants.
- **Entrepôt au poids (kg)** au lieu de cases.
- **Tour de drones** : confirmée (D138), à détailler.
- **Caserne** : retirée (Q-SOL toujours ouverte).
