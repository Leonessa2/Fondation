# Fiche pour le Code : maquette v5, pages bâtiments en 1366 × 768 (D734–D736)

**Validé par Jonathan le 08/12/2026** (D736, retouché en D737). **Mis en place le 10/12/2026 (D870).** La maquette fait foi : https://claude.ai/artifact/5ADP5PeDAWDmswcDc7sYcs.
Chaque ligne du canevas montre AVANT (jeu en ligne), APRÈS (V5) et une note. Les pastilles magenta numérotées
correspondent aux numéros ci-dessous.

Les corrections sont écrites en CSS sur le jeu **e6ecdbc** (image en ligne du 08/12) : `maquettes/audit-ui/v5/sources/corrections.css`
(classes Svelte de cette version) et `sources/v5.js` (changements de contenu). Le code local est plus récent :
**reprendre l'intention, pas les classes `svelte-xxxx`**. Les règles marquées « écran bas » ne valent que pour une hauteur
≤ 860 px. Toutes les autres valent partout.

| N° | Ce qui change | Où, dans `code/client/src` |
|---|---|---|
| 1 | L'avis de 6 s (vague de l'Essaim…) s'affiche **en bas de la colonne de droite**, sur sa largeur (268 px en 1366), au-dessus de la barre d'inventaire. Il ne couvre plus la zone de travail. | `pages/Jeu.svelte` (`.avis`) |
| 2 | ~~En-tête resserré~~ **retiré (D737)** : garder la taille du nom du bâtiment (48 px) et l'espacement d'origine, « ça respire davantage ». | — |
| 3 | Bandeau d'état à **sa hauteur d'origine** (46 px, D737). **La phrase passe-partout disparaît** : `verdicts.fonction_texte`, `verdicts.fonction_frein`, `verdicts.stockage_texte` ne s'affichent plus (le verdict seul suffit). Les phrases utiles restent (marge de puissance, autonomie, niveau suivant, stockage presque plein). | `Batiment.svelte` (`verdict`, `.etat-ligne`), `textes/fr.json` |
| 4 | Écran bas : visiophone 150 → 96 px de haut. | `pages/jeu/Visio.svelte` |
| 5 | Écran bas : salle des machines de la Centrale, flèches entre étages 84 → 40 px, en-têtes d'étage sur une ligne, « 2e emplacement · niveau 3 » plus compact. | `pages/jeu/Centrale.svelte` / `Salle.svelte` (`.etages`) |
| 6 | Écran bas : barre d'inventaire limitée à 56 px de haut quand elle porte des objets. | `pages/jeu/Inventaire.svelte` (`.dock`) |
| 7 | **Aucun texte sous 11 px** : noms des lieux du rail (9 → 11 px, letter-spacing 0, la forme du rail ne change pas), étiquettes de la barre du haut (TX…), « Visiophone », « Replier », « Plan de la base », pastilles « En marche / En attente / Vide / À charger », « d'origine », étiquettes des jauges de la Centrale, noms des objets de la barre d'inventaire. | `Rail.svelte`, `BarreHaut.svelte`, `Visio.svelte`, `Centrale.svelte`, pages des bâtiments, `Inventaire.svelte` |
| 8 | Gris discret `#6f88ad` → `#93abcc` pour les emplacements fermés, les lignes fermées, les étapes faites des Premiers pas et le « puis » du combustible (contraste ≥ 4,5:1). | `Centrale.svelte`, Premiers pas |
| 9 | Noms en entier sur deux lignes au plus, au lieu de l'ellipse ; la vignette s'allonge (`height: auto; min-height`). Pour la tourelle du Périmètre, le nom passe au-dessus de la puissance. | `ContenuEntrepot.svelte` (`.objet .nom`), Périmètre (`.place .nom`) |
| 10 | Onglet Niveau : flèches entre colonnes 88 → 32 px, texte des cartes en 13 px. Les libellés ne se coupent plus mot par mot. | `NiveauBatiment.svelte` (`.grille`, `--fleche`) |
| 11 | Centrale > Puissance : le badge « Énergie de la base » affiche **demande / production** (35 / 39 MW), dans le même ordre que l'en-tête. | `Centrale.svelte` (`.badge-c`) |
| 12 | **Bouton « Max · N »** à droite du « + » du nombre voulu (Fonderie, Façonneuse, partout où il y a `.commande`). N = ce que le jeu calcule déjà (« De quoi en faire N avec ce qui est chargé »). Un clic met le nombre voulu à N. | `pages/jeu/Atelier.svelte` (`.commande .pas`) |
| 13 | Plus de halo flou : **la vignette du lieu choisi (« Base ») garde son halo d'origine (D737)** ; avatar = anneau 3 px à 16 % ; point des onglets sans halo ; repère de la jauge = contour noir 1 px ; survol des boutons = anneau 2 px. | `BarreHaut.svelte`, `Batiment.svelte`, `Centrale.svelte`, style global `.fd .btn:hover` (pas `Rail.svelte`) |
| 14 | Plus de rayures décoratives : hachures de la barre du haut → simple trait de 1 px ; écran du visiophone sans lignes de balayage ; zone « surcadence » de la Centrale (jauge et légende) en aplat orange à 32 %. | `BarreHaut.svelte`, `Visio.svelte`, `Centrale.svelte` |
| 15 | **Centrale : panneaux au même fond que les autres bâtiments**, `rgba(4,10,22,0.8)` + `backdrop-filter: blur(12px)` (avant : 2 % de blanc, presque transparents). Vaut pour les quatre onglets. | `Centrale.svelte` (`.cjx > .panel`) |
| 16 | **« Commande terminée » n'est plus un problème** : bandeau gris neutre, en-tête « À l'arrêt » avec un point vert, pas de point orange dans la barre des bâtiments. Dans le code : traiter `commande_finie` comme `sans_recette` / `sans_robot` (frein « discret ») dans `lib/batiments.ts` (statut `ok`), et dans `Batiment.svelte` (`ton`) ne pas passer en orange pour un frein discret. | `lib/batiments.ts` (~l. 187), `Batiment.svelte` (~l. 204) |

Restent tels quels : la Raffinerie qui dit « remplis-le depuis la barre rapide » (normal, Jonathan, 08/12) ; la colonne de gauche
(forme inchangée, seuls ses textes passent à 11 px).

Vérification conseillée : 1366 × 768 et 1920 × 1080, les 19 pages de la maquette. On compare à `maquettes/audit-ui/v5/captures/corr/1366x768/`.
