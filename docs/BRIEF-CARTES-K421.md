# BRIEF — images finales des cartes, tout au K421 (D1026)

> Pour la conversation Code. Proposition de la conversation des cartes (11/12/2026), **à valider avec Jonathan** avant de coder.
> Images produites par `maquettes/outils/carte/d327/rendu/` (`LISEZMOI.md`, `lancer_k421.sh`). Teide d'abord (en cours de rendu le 11/12), les 11 autres planètes après son accord.

## Ce que Jonathan demande
« Une définition en K421 pour tout, que ce soit la map, le mucus, la forêt, l'eau. » Le jeu doit pouvoir afficher chaque couche à 4 px par unité au zoom le plus proche.

## Les images (une planète)
Rangées dans `rendu/sorties/<planète>/` :

| Couche | K421 (4 px/u) | K42 (2 px/u) | Fond (zooms K et K4) | États |
|---|---|---|---|---|
| Sol (sans forêts, sans eau) | `k421/sol/<saison>/<r>_<c>.webp` | `k42/sol/<saison>/<r>_<c>.webp` | `fond/sol/<planète>_<saison>.webp` | 4 saisons |
| Forêt (RGBA) | `k421/foret/<saison>/…` | `k42/foret/<saison>/…` | `fond/foret/…` | 4 saisons |
| Mucus (RGBA) | `k421/mucus/<saison>/…` | `k42/mucus/<saison>/…` | `fond/mucus/…` | 4 saisons |
| Eau (RGBA) | `k421/eau/<saison>_<A\|mi\|B>/…` | `k42/eau/…` | `fond/eau/…` | 12 états (D299) |

- **K421** : 8 rangées × 16 colonnes de 1 200 × 1 500 px ; tuile `<r>_<c>` = x de 300·c à 300·c + 300 u, y de 375·r à 375·r + 375 u.
- **K42** : 4 × 8 tuiles de 1 200 × 1 500 px (600 × 750 u, comme aujourd'hui) ; **fond** : 3 200 × 2 000 px. Les deux sont réduits des tuiles K421 : même image à tous les zooms.
- Une tuile de calque vide n'existe pas (au K421, un fichier `<r>_<c>.vide` la remplace) : rien à poser.

## Comment les empiler (proposition)
1. **Sol** de la saison.
2. **Forêt** de la saison, montrée là où la forêt existe à ce moment (les forêts changent en partie, D1023) : alpha de l'image × masque des forêts vivantes (à définir par le Code).
3. **Mucus** : alpha × couverture de chaque couvée selon son stade (règle 10 de `retouche/CRITERES.md`). L'image montre la nappe de toutes les ruches de `cartes-12/<planète>/lieux.json` à leur plus grande taille.
4. **Eau** de l'état courant (saison + marée A, mi ou B). Entre deux états, fondu enchaîné.

## Poids et chargement
- Au K421 : environ 0,3 à 0,6 Mo par tuile de sol, soit environ 50 Mo par saison et par planète (4 fois le K42). Les calques sont plus légers (tuiles vides sautées).
- **Charger à la demande** : seulement les tuiles K421 visibles à l'écran au zoom K421 (pas tout le jeu d'images, ni le motif `eager` actuel d'`images-carte.ts` pour les fichiers eux-mêmes). Aujourd'hui `images-carte.ts` lit `k42/<r>_<c>.webp` (4 × 8) et `teide_<saison>[_maree].webp`.

## Questions ouvertes
- Eau : une image par état (choix provisoire) ou une carte des hauteurs au K421, que le jeu couperait au niveau voulu ?
- Mucus : une image par saison (choix provisoire) ou une seule ?
- Où ranger ces images dans `code/client/src/images/carte/` (ou hors du paquet, servies à part) ?
