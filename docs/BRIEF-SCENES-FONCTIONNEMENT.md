# BRIEF — Scènes animées du « Fonctionnement » et bâtiment Constructeur

> Préparé le 16/12/2026 par la conversation « Atelier d'idées » pour la conversation Code (lot 21).
> Jonathan valide la scène du Constructeur (« c'est parfait », maquette v47) et demande son intégration, avec deux consignes
> (16/12) :
> - « optimise au maximum les performances pour que ce soit très léger à charger et à traiter, et trouve une alternative comme
>   une image fixe pour les très petites configs » : fait dans la maquette v48 (D1220) ;
> - « il faut créer le Constructeur et coder ce qui est nécessaire ».

## 1. Ce qu'il faut faire, en une phrase

Porter dans le client le **moteur des scènes 3D** de la maquette d'ingénierie, avec ses niveaux de qualité et son image fixe.
Afficher la scène de chaque bâtiment **en tête de son onglet Fonctionnement** : Fonderie, Façonneuse et Constructeur. Pour cela,
**créer le bâtiment Constructeur**, qui n'existe pas encore dans le jeu.

## 2. La référence : la maquette v48 (elle fait foi)

- Dossier : `maquettes/atelier-idees/ingenierie/`. Aperçu : `node outils/serve.js 5195`, puis `#fonderie`, `#faconneuse`,
  `#assembleuse` ou `#constructeur`. `&cyc=0.42` fige le cycle à un instant donné, pour comparer des captures.
- Artefact : https://claude.ai/artifact/5Ed4FmdTpFhLQWen2dRxbT (version 1797443825-94fa).
- Tout est dans le script de `index.html`, lignes 3539 à 4576 : environ 100 Ko, soit 34 Ko une fois compressé.

  | Rôle | Éléments (numéros de ligne de la v48) |
  |---|---|
  | Qualité et image fixe | `QUAL`, `QG`, `qNiv`, `qAppliquer`, `qDebut`, `qFin`, `qPose`, `qImage` (3546 et suivantes) |
  | Moteur commun | `VUE3`, `vueGL` (3585) : contexte, compilation en arrière-plan, cibles de rendu, halo. `posteGL` (3722) : halo, grain, sortie |
  | Fonderie | `GLSL_POSTE` (3539), `dessinePoste` (3646), repli 2D `dessinePoste2D` (3405) |
  | Décor commun des scènes | `GLSL_SC_A` (3739 : outils, matières, halle), `GLSL_SC_B` (3798 : marche du rayon, ombres, éclairage) |
  | Façonneuse | `GLSL_SCF` (3843), `dessineScF` (4101) |
  | Assembleuse | `GLSL_SCA` (3930), `dessineScA` (4128) : **à porter mais pas à brancher** (section 5) |
  | Constructeur | `GLSL_SCC` (4197), `dessineScC` (4451) ; source lisible : `outils/scene-constructeur.src.js` |
  | Outils | `pretGL` (4060), `camGL` (4070), `projO` (4076), `etincelles` (4083) |
  | Images fixes | `images/scene-o.webp` (Fonderie), `scene-sf.webp` (Façonneuse), `scene-sa.webp` (Assembleuse), `scene-sc.webp` (Constructeur) : 1396 × 404, 53 à 60 Ko chacune |

- Le Constructeur a des réglages qui ne valent que pour lui : occlusion courte et ombre plus nette. Ils sont appliqués par
  remplacement de texte dans `GLSL_SC_B` (voir `scene-constructeur.src.js`). Il faut les garder tels quels : c'est la
  correction des « auréoles » (D1219).
- `outils/retouche-v48.js` montre exactement ce qui a changé entre la v47 et la v48 pour les performances.
- Décisions : D1205 à D1220 dans `docs/DECISIONS-D1200-D1299_gameplay.md`. Règles de crédibilité des animations :
  `docs/BRIEF-ANIMATIONS-BATIMENTS.md`. **Ne rien redessiner** : le rendu est validé, on le porte tel quel.

## 3. Performances : ce que la v48 fait déjà, et ce qu'il faut garder

| Mesure | Comment |
|---|---|
| Rien à charger tant qu'on n'ouvre pas l'onglet | Dans le jeu, mettre le moteur et les shaders dans un module à part (`import()` dynamique) chargé à la première ouverture d'un Fonctionnement qui a une scène. Un shader n'est compilé que pour la scène affichée. |
| Image tout de suite | L'image fixe (environ 55 Ko) s'affiche dès l'ouverture, pendant que le shader compile en arrière-plan (`KHR_parallel_shader_compile`). La scène la remplace dès qu'elle est prête. |
| Qualité choisie par mesure | Les 2 premières images sont chronométrées sur la carte graphique (`readPixels`), puis 1 image toutes les 150. Le niveau retenu est le plus beau qui tient en 22 ms par image ; il est vérifié tout de suite, et on descend d'un cran au-delà de 28 ms. Si même « Basse » dépasse 40 ms : image fixe. Le niveau est gardé par appareil et par scène (`localStorage`, clé `fo-qualite`). |
| Cinq niveaux | Très haute : définition × 1,3, 44 pas d'ombre, 5 d'occlusion, 12 de faisceau. Haute : × 1, 30/5/8. Moyenne : × 0,75, 16/3/4. Basse : × 0,5, sans ombre portée, 2 d'occlusion, sans faisceau, marche plus courte. Image fixe : aucun rendu 3D. |
| Choix du joueur | Un petit bouton en haut à droite de la scène fait défiler : auto, très haute, haute, moyenne, basse, image fixe. Dans le jeu, l'idéal est de le ranger aussi dans les Options, avec le réglage de qualité des autres vues WebGL s'il existe. |
| 30 images par seconde au plus | Inutile d'aller au-delà pour ces scènes. |
| Pause | Une scène hors de l'écran (`IntersectionObserver`) ou dans un onglet caché ne calcule rien. |
| Repli | Sans WebGL2 ou en cas d'échec de compilation : l'image fixe (la Fonderie garde son dessin 2D). |

Coût mesuré sur le PC de Jonathan (RTX 2080 Super, 1396 × 404 affichés) :

| Scène | Très haute | Haute | Basse |
|---|---|---|---|
| Constructeur | 13,4 ms | 9,9 ms (retenu en auto) | 3,7 ms |
| Fonderie | — | 10,9 ms (retenu en auto) | — |
| Façonneuse | 4,5 ms (retenu en auto) | — | — |

À ajouter dans le jeu, ce que la maquette ne peut pas faire :
- **libérer le contexte WebGL** quand on quitte la page du bâtiment (`WEBGL_lose_context`), pour ne pas cumuler les contextes
  avec la Galaxie, l'Espace ou la vue Lieu ;
- **`prefers-reduced-motion`** : montrer l'image fixe (choix provisoire, Q-K à poser) ;
- respecter le budget de mémoire vidéo du jeu (6 Go au plus, `rendu-gpu`). Une scène prend moins de 20 Mo : trois cibles de
  rendu à la définition × 1,3 au plus.

## 4. Le bâtiment Constructeur (à créer)

Ce que dit la maquette (page `#constructeur`) :
- Rôle : « Construit les objets les plus complexes (tourelles de combat, missiles, châssis), avec de nombreuses pièces
  électroniques. » C'est le dernier maillon de la chaîne Fonderie › Façonneuse › Assembleuse › Constructeur (D397, D1212). Les
  châssis, dont celui du train, sont faits au Constructeur (D1212).
- Page : un seul onglet, **Fonctionnement**. Il contient un encart orange « À définir » (« Le mini-jeu du Constructeur, ses
  lignes et ses réglages ne sont pas encore définis. Cette page montre comment il fonctionne. »), puis la scène.
- Son mini-jeu, ses lignes et ses recettes ne sont **pas définis** (Q-ING73). Il ne produit donc rien pour l'instant, et
  **aucune recette existante ne change de bâtiment** dans ce lot (Q-ING74 : missiles et contre-mesures).

Ce qu'il faut coder, au plus près du modèle des autres bâtiments de la chaîne (`fonderie`, `faconneuse`) :
- `donnees/batiments.toml` : `id = "constructeur"`, `famille = "industrie"`, `role = "autre"`, en kit (`kit_constructeur`).
- `IdBatiment` côté Rust (`crates/moteur/src/types.rs`) et côté client (`client/src/types/IdBatiment.ts`), écrans
  (`client/src/lib/ecrans.ts`), icône (`client/src/lib/icones.ts`, celle de la maquette : `ICONES_B.c`), textes
  (`client/src/textes/fr.json`).
- La vente du kit au même endroit que les kits Fonderie et Façonneuse.
- Le Wiki : une fiche illustrée par l'image fixe de la scène (`wiki-a-jour`).
- La page du bâtiment : l'onglet Fonctionnement avec l'encart et la scène, comme dans la maquette.
- La prise en main n'en parle pas (pas encore de mini-jeu).

**Valeurs provisoires**, à poser en Q-K : énergie, prix et stockage. Proposition : celles de la Façonneuse (12 MW, 350 TX,
800 kg).

## 5. Ce qui n'est pas dans ce lot

- **L'Assembleuse** : le bâtiment n'existe pas et ses recettes sont en refonte. On porte sa scène avec les autres (elle partage
  le moteur), mais on ne la branche nulle part. Choix provisoire de l'Atelier, à confirmer par Jonathan.
- Le mini-jeu du Constructeur (Q-ING73).
- Toute retouche du rendu : la maquette fait foi. Si un détail ne passe pas dans le client (taille, police du calque 2D),
  le signaler plutôt que le corriger à la main.

## 6. Vérifications attendues

1. Comparer chaque scène à la maquette, au même instant du cycle (`cyc`), sur une capture à taille réelle.
2. Mesurer le temps d'une image à chaque niveau (le chronométrage de `qFin` le donne), et noter les chiffres dans la décision.
3. Forcer « Image fixe », puis désactiver WebGL2 dans le navigateur : l'image s'affiche dans les deux cas, sans erreur dans la
   console.
4. Ouvrir et quitter dix fois la page d'un bâtiment : le nombre de contextes WebGL ne grimpe pas.
5. La console reste vide.

## 7. Questions à poser à Jonathan (Q-K)

- Énergie, prix et stockage du Constructeur (proposition : ceux de la Façonneuse).
- Qui vend le kit Constructeur, et à partir de quand ?
- Réglage de qualité : seulement le bouton dans la scène, ou aussi une ligne dans les Options ?
- `prefers-reduced-motion` : image fixe, ou scène quand même ?
