# BRIEF — Animations illustratives des bâtiments de la colonie

_Écrit le 16/12/2026 pour une conversation dédiée, à la demande de Jonathan. À lire en entier avant de commencer._

## 1. Ce qu'on veut

Chaque bâtiment de la colonie a sa **scène animée illustrative**, comme celles des pages Fonderie, Façonneuse, Assembleuse et
Constructeur de la maquette « Lignes programmables » (D1205 à D1220). Le joueur voit le bâtiment **travailler** : des machines, des
bras, des tapis, des chariots, de la lumière, de la vapeur. Il n'y a ni texte, ni étiquette, ni chiffre dans l'image.

Le niveau attendu est celui d'un **jeu triple A, cinématographique** ([[autocritique-visuelle]]). Jonathan juge sur l'image : il faut
qu'elle soit belle, crédible et vivante.

**Référence à ouvrir en premier** : la maquette `maquettes/atelier-idees/ingenierie/index.html`, onglet Fonctionnement de la Fonderie,
de la Façonneuse, de l'Assembleuse et du Constructeur. Le serveur d'aperçu « ingenierie » (port 5195) l'affiche ; adresses directes
`#fonderie`, `#faconneuse`, `#assembleuse`, `#constructeur`.

## 2. Les bâtiments concernés

Il y a les 16 bâtiments de la colonie du jeu (`code/client/src/types/IdBatiment.ts`, rôles dans `code/client/src/textes/fr.json`).
Les rôles ci-dessous sont ceux du jeu. Ce que montre chaque scène est **à proposer à Jonathan et à faire valider avant de coder**.

| Bâtiment | Rôle dans le jeu | Statut |
|---|---|---|
| Commandement | Le cerveau de la base : Aide de camp et opérateurs donnent le CPU | à faire |
| Centrale | Produit l'énergie (pompes → chaudière → turbine, GAMEPLAY-BATIMENTS.md) | maquette v10 (D1227) : trois plans qui tournent (pompes, chaudière au charbon, turbines), à valider |
| Tour de drones | Fabrique et loge les drones | à faire |
| Entrepôt | Stocke tout, au poids | à faire |
| Quai | Charge et décharge les vaisseaux | à faire |
| Spatioport | Accueille les vaisseaux | à faire |
| Excavation (foreuse) | Ses robots extraient des roches brutes | maquette v7 (animations-batiments, D1223–D1224) : monte-charge sombre et futuriste, à valider |
| Raffinerie | Roches brutes → minerais, déchets miniers, pertes | maquette v8 (D1225) : resserrée, sombre et futuriste, à valider |
| Fonderie | Fond un minerai en lingots | **fait** (maquette ingénierie) |
| Façonneuse | Lingots → pièces | **fait** |
| (Assembleuse, Constructeur) | Pièces → produits ; objets très complexes (tourelles, missiles) | **faits** |
| Chantier | Améliorations de la base, équipe de maintenance, presse | à faire |
| Atelier (véhicules) | Améliorations des équipements des véhicules | à faire |
| Fusionneur | Fusionne des équipements identiques | à faire |
| Recycleur | Broie les déchets : un peu de ferraille, le reste en poussière | maquette v8 (D1225) : broie et compacte vers la Fonderie, sombre et futuriste, à valider |
| Bourse | Cours des actions des compagnies (ligue Trader) | à faire |
| Périmètre | Défend la base (tourelles) | à faire |

Ordre conseillé : la chaîne de production d'abord (Excavation, Raffinerie, Recycleur), puis la Centrale, puis le reste.

## 3. Les règles de Jonathan (non négociables)

1. **Crédibilité mécanique et physique réelle.** Tout objet porté a un support visible : une pince, une ventouse, un tapis, un
   plateau, un crochet. Rien ne saute, rien ne flotte, rien ne traverse rien. Une pince qui saisit un objet le touche, elle ne passe
   pas au travers.
2. **Rien n'apparaît ni ne disparaît par magie.** Un objet qui entre ou sort de la scène passe par une **ouverture réelle** : une
   fente, une trappe, un sas, un tunnel avec son cadre, assez large pour l'objet. Il ne sort pas d'un mur plein (défaut relevé sur la
   Fonderie le 16/12).
3. **La boucle ne se voit pas.** La dernière image du cycle est identique à la première. Si une réserve se vide, quelque chose la
   recharge à l'image (D1208).
4. **Pas de trait bleu décoratif au sol** (retiré le 16/12). La lumière vient des machines, des voyants, du métal chaud, des écrans.
5. **L'univers.** Un Empire futuriste qui voue un **culte religieux fanatique à l'Impératrice**. Elle n'est jamais nommée ni montrée
   (D414). Dans les scènes, ce culte se voit par :
   - des **néons froids** (blanc bleuté) sur les machines ; le néon rose et les moulures gothiques (ogives, cannelures,
     chapiteaux) ont été essayés puis refusés (D1219) ;
   - des **sceaux de cire** à rubans de prière noués aux machines (signe de l'Ordre des Bénédictrices).
   **Pas d'emblèmes, de fleurs de lys peintes ni d'oriflammes** : Jonathan les a essayés puis refusés (D1214). Pas de crânes, aucun
   mot de Warhammer.
   **Scènes des bâtiments de la colonie (D1221)** : plus rien du culte, ni emblème, ni arche, ni rosace, ni sceau, ni ruban (Jonathan :
   « ne t'en occupe plus »).
5 bis. **Pas de câbles qui pendent** : des mâts, des bras et des portiques rigides, robotisés. Plus le bâtiment est avancé, plus il
   y a de bras, de gestes et de détails (le Constructeur en a plus que l'Assembleuse, D1214). Rien de garé devant le sujet : la
   caméra plonge, et tout ce qui est devant et en hauteur le cache.
5 ter. **Tout ce qui bouge porte sa texture** : grain, joints et bandes se calculent dans le repère de l'objet mobile, jamais dans celui
   de la pièce (sinon l'objet glisse sous une texture fixe, D1216). Les rayures d'un tapis avancent avec les pièces.
6. **Pas de texte dans l'image.** Les explications vont dans les notes de la page, jamais dans la scène.
7. **« Déchets miniers »**, jamais « scories ».
8. **Illustrations** : les scènes sont dessinées en WebGL2 (champ de distance). Aucune photo, aucun SVG.

## 4. Le moteur à réutiliser

Tout est dans le `<script>` de `maquettes/atelier-idees/ingenierie/index.html`. On copie le moteur dans le dossier de la nouvelle
maquette, par exemple `maquettes/atelier-idees/animations-batiments/`, sans casser celle d'ingénierie.

### Plomberie commune
- `vueGL(cle, SRC, NOMS)` crée le canevas WebGL2 et un canevas HUD dans une boîte `.fo-vue`. La compilation est parallèle
  (KHR_parallel_shader_compile), puis viennent la lueur et le grain (`posteGL`).
- `VUE3` : SS 1.3, 1396 × 404, élévation .6109, lacet .16. **Même angle de caméra pour toutes les scènes** (demande de Jonathan, D1206).
- Les rendus sont préparés à l'avance, l'un après l'autre (`setTimeout`).
- Le rendu tourne à 30 images/s (`pretGL`).

### Shader
Le shader se compose de `GLSL_SC_A` + `halleSC(zm, zl)` + le code propre à la scène + `GLSL_SC_B` :
- `GLSL_SC_A` : primitives (`sdBox`, `sdCap`, `sdCyl`, `sdTor`, `rq`, `rot`…), `U()`, bruit `vn`.
- `halleSC` : le hall commun (mur du fond nervuré, bandeau cyan, dalles, grilles, bandes de danger d'après `zone()`).
- `GLSL_SC_B` : caméra orthographique, **une seule boucle** de marche de rayon, puis normale, occlusion, ombre, matériaux, spots,
  lumières ponctuelles, reflets, volume, ACES, vignette.
- Chaque scène fournit `KEYD`, `DENS`, `zone()`, `NSP`, `NPL`, `spotP`, `ptL`, `ptC`, `map`, `materiau`, `contact`.

### Côté JS
`camGL(V, t, cible, ech)`, `projO` (point 3D → HUD), `etincelles`, `vapeur`, `scCl`, `scDoux`, `scMix`. Le cycle se gèle avec
`FO.cyc` (adresse `&cyc=0.42`).

### Modèle à suivre
`outils/scene-constructeur.src.js` : une scène complète dans un seul fichier, avec l'IK des bras, les transferts pince → support,
les files d'approvisionnement qui avancent d'un cran, la trappe, le palan et le HUD.

### Pièges connus
- Appeler `map()` **une seule fois** dans le shader (la v35 l'appelait 5 fois : 19 s de compilation ; la v36, 1,8 s).
- Chaque objet a sa boîte englobante (`bb`) pour sauter le calcul quand le rayon est loin.
- Mesurer le temps de compilation dans Edge. Objectif : moins de 3 s par scène sur le PC de Jonathan.

## 5. Méthode de travail

1. Pour chaque bâtiment, proposer à Jonathan en quelques lignes ce que la scène montre : les étapes du cycle, les machines, les
   objets qui entrent et sortent, et par où. Attendre sa validation.
2. Coder la scène dans `outils/scene-<batiment>.src.js`, puis l'insérer dans la page par un script `outils/retouche-vNN.js`. Garder
   une copie de chaque version (`outils/vNN/index.html`).
3. **Autocritique en captures** à 1920 × 1080 :
   - au moins cinq instants du cycle ;
   - les instants 0.999 et 0.001, qui doivent être identiques ;
   - une liste écrite des défauts (supports, traversées, apparitions, échelle, lumière, lisibilité) ;
   - corriger, puis recommencer.
4. Publier dans l'artefact, noter la décision (plage D1200–D1299, grep du dernier numéro juste avant d'écrire), puis mettre à jour
   le LISEZMOI de la maquette.
5. Les questions ouvertes prennent un numéro et vont dans les notes « À valider » de la page. Ne jamais inventer de règle de jeu.

## 6. Texte à coller pour ouvrir la conversation

> Je veux une scène animée illustrative pour chaque bâtiment de la colonie, au niveau des scènes Fonderie, Façonneuse, Assembleuse
> et Constructeur de la maquette « Lignes programmables » (maquettes/atelier-idees/ingenierie). Lis d'abord docs/BRIEF-ANIMATIONS-BATIMENTS.md
> en entier, ouvre ces quatre scènes pour voir le niveau attendu, puis propose-moi ce que montrerait la scène de l'Excavation, de
> la Raffinerie et du Recycleur, avant de coder. Crédibilité mécanique, physique réelle, rien qui apparaît par magie, boucle
> invisible, néons froids, sceaux de cire, pas de moulures, d'emblèmes ni de câbles, pas d'auréoles d'ombre.
