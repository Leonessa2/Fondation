# BRIEF — Coder la Façonneuse (lignes programmables) dans le jeu

> Préparé le 16/12/2026 par la conversation « Atelier d'idées » pour la conversation Code (lot 20 de D963).
> Jonathan valide le passage de la **Façonneuse** au jeu (16/12, après la maquette v23).
> **Mis à jour pour la v27 (16/12, D398)** : sortie rejet, Formeuse à la taille exacte, trois chemins retirés. La référence est
> maintenant `outils/reference-v27.json` (22 montages) ; `reference-v23.json` est périmée.
> **L'Assembleuse n'est pas dans ce lot.** Ses recettes sont en cours de refonte : elles utiliseront toutes les pièces de la
> Façonneuse.

## 1. Ce qu'il faut faire, en une phrase

Remplacer les recettes fixes de la Façonneuse (`[[faconneuse.recette]]` plaque et fil : 2 lingots → 1 pièce) par des
**lignes que le joueur monte lui-même** : des machines sur un plateau, des coulées de 16 cubes venues de la Fonderie. La ligne
sauvegardée fixe ce que la production rend, ce qu'elle perd, ce qu'elle coûte et le temps qu'elle prend.

## 2. La référence : la maquette v23 (elle fait foi)

- Dossier : `maquettes/atelier-idees/ingenierie/`. Aperçu : `node outils/serve.js 5195`, puis `#faconneuse`.
- Artefact : https://claude.ai/artifact/5Ed4FmdTpFhLQWen2dRxbT (version 1797413425-3f0f).
- **`moteur.js`** : le calcul pur (lignes 1 à 700 environ pour la Façonneuse ; la partie `A_*` est l'Assembleuse, hors lot).
  C'est le modèle à porter en Rust.

  | Rôle | Éléments de `moteur.js` |
  |---|---|
  | Lire et écrire une forme | `lire`, `ecrire`, `GEO` |
  | Gestes sur une forme | `gravite`, `presser`, `marier`, `centrer`, `canon` |
  | Données | `MOULES`, `MATRICES`, `F_OUTILS` (machines et réglages), `F_COMMANDES` (pièces, chemins), `F_TEST` = 12 coulées |
  | Montage | `fPoser`, `fRetirer`, `fRegler`, `fDeplacer`, `fVerifier` |
  | Simulation | `fDepart`, `fPas` (un cycle), `fAvis` / `fRefus` (refus d'une pièce, avec sa raison), `fPose`, `fTraite` (le geste d'une machine) |
  | Mesures | `fMesures`, `fMesuresPlan` |

- **`exemples.js`** : 22 montages, un ou plusieurs chemins par pièce.
- **`outils/reference-v27.json`** : pour chaque montage, les produits, les cycles, la perte, les cubes perdus, les cases et les
  MW. **Ce sont les tests de non-régression du portage** : le moteur Rust doit retrouver exactement ces chiffres.
  - Les régénérer : `node outils/essai-v18.js` (sortie texte).
- **`index.html`** : la page (montage plein écran, barre d'outils, fiche de droite, pupitre du test). C'est la disposition à
  suivre.
- `LISEZMOI.md` : l'historique v2 à v23 et les questions Q-ING encore ouvertes (section « Questions pour Jonathan »).
- Décisions : D335 à D394 dans `DECISIONS-D300-D399_gameplay.md`. Beaucoup ont été remplacées en route (Tronçonneuse,
  Refendeuse, Fraiseuse, Jointeuse, Trieur, Rogneuses, tôle, IPN, tuyaux… n'existent plus). **En cas de conflit, la v23 et
  la décision la plus récente l'emportent.** Les plus utiles : D387, D388, D389, D391, D392, D393, D394.

## 3. Les règles validées

### Le bâtiment et ses lignes

- **Lignes.** Une ligne tous les 10 niveaux (D339, D341) : niveau 1 = 1 ligne. Une machine posée sur une ligne ne sert pas aux
  autres (D349). Le stock de machines est partagé entre les lignes (provisoire, Q-ING17).
- **Le cycle de vie d'une ligne : configurer → tester → sauvegarder → produire** (D342).
  - Le test passe 12 coulées (`F_TEST`).
  - « Sauvegarder » ne s'allume que si tout ce qui arrive à la sortie est la pièce voulue et si rien ne reste bloqué.
  - Une ligne vide ou non sauvegardée ne produit rien (D337).
  - On peut reconfigurer pendant la production : la production en cours garde l'ancienne sauvegarde (D357).
- **Ordre du montage : la sortie d'abord, puis l'entrée** (D367).
  - La sortie = la pièce voulue.
  - L'entrée = le moule et le métal. Un métal par pièce (D353).
- **La production** :
  - **Ce qui sort.** La ligne sauvegardée donne des pièces par coulée et des cubes perdus par coulée. Les cubes perdus
    deviennent des **débris de métal** (fer ou cuivre) dans l'Entrepôt (D344, D359), vendables ou broyables plus tard.
  - **Le temps** (D356) : `BASE_S[pièce] × (1 + cases / 100) × (1 − (niveau − 1) / 200)` secondes réelles par pièce. Les
    valeurs de `BASE_S` sont dans `index.html`, provisoires (Q-ING26).
  - **Le coût** : la somme des MW des machines posées (`F_OUTILS[k].mw`).
  - **Le garde-fou** (D343) : la production est refusée si l'Entrepôt n'a pas assez de coulées.
  - **La chauffe actuelle (D977)** : à garder ou non → question à Jonathan (proposé : la garder telle quelle par-dessus).

### Les coulées (Fonderie)

- Chaque coulée fait **16 cubes** (D387). Deux géométries :
  - **rect** : plateau de 8 colonnes × 4 rangs ; le lingot fait 4 × 2 × 2, au milieu ;
  - **rond** : 8 secteurs × 2 étages ; les moules disque, carré, étoile et moulin, dont chaque cube a la forme de son moule.
- **Moules** (D386, D393) : lingot (le seul du débutant), disque, carré, étoile, moulin.
  - Pour ce lot (provisoire, à faire confirmer) : un objet `moule_<forme>` dans l'Entrepôt, que la Fonderie pose sur une de
    ses lignes. On l'obtient par le panneau d'essai ; plus tard par l'achat (rare), les épaves sur la carte, ou la fabrication
    par l'Assembleuse.
  - Ce qu'a une Fonderie aujourd'hui (`lingot_fer`, `lingot_cuivre`) devient la coulée « lingot ».

### Machines, générations, réglages

- **Origine des machines.** Fabriquées par les Workers (D358), ou achetées à une nouvelle enseigne industrielle de la Métropole
  (D340, Q-ING28).
  - Pour ce lot : un objet par sorte (par exemple `machine_coupeuse_g2`) dans l'Entrepôt, compté comme stock de la Façonneuse.
  - Le stock de départ du débutant (provisoire, `STOCK_F.debutant` dans `index.html`) : 16 tapis, 1 Aiguilleur, 2 Coupeuses,
    1 Formeuse, 1 Tourneuse, 1 Empileuse, Poubelle illimitée.
- **Les familles** (D388) : peu de machines, beaucoup de réglages. Chiffres de `F_OUTILS` (provisoires) :

  | Famille | Gen. 1 | Gen. 2 |
  |---|---|---|
  | Tapis | tapis 0,1 MW | tapis rapide 0,25 ; pont 0,2 |
  | Aiguilleur | alterne 0,3 | alterne / trier 0,4 |
  | Coupeuse | garde l'est ou le nord, le reste en débris ; 0,8 | 2 cases, ouest \| est, nord \| sud, échange ; 1,2 |
  | Formeuse (matrices) | disque, plaque, barre, vis ; le reste en débris ; 1,5 | + engrenage, croisillon, hélice ; le reste sort sur le côté ; 2 |
  | Presse | en largeur / en longueur (l'étage du haut s'écrase dans celui du dessous) ; 1,8 | — |
  | Tourneuse | ¼, ½ ; 0,5 | + anti, ⅛, centrer ; 0,7 |
  | Empileuse | dépiler, empiler, marier bout à bout ; 1,2 | + marier côte à côte, tenons ; 1,6 |
  | Peintre | le dessus ; 1 | + tout, émail ; 1,6 |
  | Bains | pompe r / g / b 0,4 ; tuyau 0 | mélangeur 0,6 |
  | Poubelle | 0,2 | — |

- **Les refus.** Une machine refuse ce qu'elle ne peut pas traiter : la ligne s'arrête et dit pourquoi, et la case est marquée
  (D348). Tous les textes de refus sont dans `fRefus` et `fAvis`.
- **Toutes les machines prennent par l'arrière** et rendent par l'avant. Les côtés servent aux sorties de côté (D392).
- **L'Empileuse** (empiler, marier) garde la première pièce jusqu'à en recevoir une identique : même forme, même nombre de
  cubes, même métal. Sinon elle la refuse (D392).
- **La Formeuse** (D394, D398) : une matrice ne prend qu'une pièce aux **dimensions exactes** de son empreinte (lingot : longueur,
  largeur, hauteur, dans un sens ou dans l'autre ; rond : nombre d'étages), de la même géométrie, avec assez de cubes. **La pièce
  garde la forme de ses cubes.** Ce qui dépasse de l'empreinte part au rejet. Elle ne change jamais le volume (c'est la Presse).
- **La sortie rejet** (D398) : Coupeuse Gen. 1, Formeuse, Presse, Tourneuse, Empileuse, Peintre. Elle reçoit les pièces refusées
  et les cubes en trop, sur le côté réglé (l'Empileuse qui dépile : le côté opposé au haut). Si elle ne donne sur rien, un refus
  arrête la ligne et les cubes en trop partent en débris. Dans `moteur.js` : `rej`, `aRejet`, `rejetBranche`, `refusMatrice`,
  `dimsF` ; `fAvis` accepte une pièce refusée quand le rejet est branché, `fPose` la met aussitôt dans les sorties.
- **Ce que le joueur voit** (D377) : seulement les machines qu'il possède. Un chemin qui demande une machine inconnue n'apparaît
  pas.

### Le catalogue (D394) : une pièce optimale par moule

| Moule | Pièces |
|---|---|
| Lingot | plaque 8 × 4 × 1 (32 cubes, 2 coulées ; Presse obligatoire), barre, fil (cuivre), vis, poutre 8 × 1 × 2, câbles bleus et rouges (cuivre peint) |
| Rond | disque, demi-disque, engrenage (un disque et 4 dents, 12 cubes), rouleaux de câble bleus et rouges (cuivre) |
| Carré | écrou (seul chemin : le moule carré, depuis D398) |
| Étoile | croisillon |
| Moulin | hélice (cuivre) |
| (couleurs) | plaques rouges, disques jaunes (mélange rouge + vert) |

- **La sortie** accepte la pièce dans n'importe quel sens (`canon`).
- **Les pièces existantes** du jeu (`plaque`, `fil`) gardent leur identifiant. Les autres sont de nouveaux objets dans
  `objets.toml`, avec un poids par cube à fixer (question).
- La peinture sert aux commandes des marques et aux recettes colorées (D393).

## 4. Le code actuel touché

- `donnees/production.toml`, section `[faconneuse]` : les recettes `plaque` et `fil` disparaissent au profit des lignes.
- **Les recettes d'assemblage** (`munitions*`, `module_*`, `ligue = "worker"`) sont de l'assemblage. Elles iront à l'Assembleuse
  dans le lot suivant. **Les laisser fonctionner d'ici là** (proposé : un onglet « Assemblages (provisoire) » sur la page de la
  Façonneuse), sans rien casser.
- Le moteur :
  - `donnees.rs` : `ReglesFaconneuse`, `RecetteFaconneuse` ;
  - `etat.rs` : `EtatRecette faconneuse` ;
  - `bilan.rs` : la machine `Faconneuse`, sa capacité, la chauffe ;
  - `modules_ligne.rs` (plans Gen II) ;
  - `actions.rs` : le choix de recette ;
  - `temps.rs`.
- Le client : `PageBatiment.svelte`, `Reglage.svelte`, `Atelier.svelte`, `batiments.ts`, `chiffres.ts`, `usages.ts`,
  `Wiki.svelte`, `fr.json`.
- La Fonderie : le choix du moule par ligne.

## 5. Architecture proposée (à adapter au code)

1. **Moteur** : un module `moteur::faconneuse` qui porte la partie F de `moteur.js`.
   - Données dans `donnees/faconneuse.toml` (machines, réglages, matrices, moules, pièces, `BASE_S`, stock de départ).
   - Tests : les 22 montages de `exemples.js`, traduits en données d'essai, doivent redonner `reference-v27.json`.
2. **WASM** : `simuler_ligne(plan, pièce, moule, métal)` → les états cycle par cycle, pour l'animation et la fiche du client ;
   `mesurer_ligne`.
3. **Serveur** : « Sauvegarder » envoie le plan.
   - Le serveur rejoue les 12 coulées, refuse si ce n'est pas conforme, et enregistre le plan et ses mesures.
   - Une migration ajoute les lignes de la Façonneuse : plan, mesures, sauvegarde en production.
   - La production lit les mesures sauvegardées.
4. **Client** : la page de la ligne = le montage de la v23 : plateau isométrique en canvas, barre d'outils, fiche de droite,
   pupitre du test. On garde :
   - le bouton « Forme unique » [F] ;
   - le clic droit (lâcher, puis retirer) ;
   - les raccourcis écrits entre crochets (D390) ;
   - la grille de fond.

   La page du bâtiment suit `Batiment.svelte` (onglets Fonctionnement / Ligne n / Stockage / Niveau, D346).
5. **Suivre le reste du jeu** :
   - la prise en main a la même présentation (règle D869), avec le tuto « Barres · Gen. 1 » (exemple `barres_g1`) ;
   - le Wiki : une section Façonneuse illustrée ;
   - le simulateur : le joueur automatique monte une ligne d'exemple, sinon les constats seront faux ;
   - le panneau `/admin` : donner des moules et des machines.

## 6. Hors de ce lot

- L'Assembleuse et ses recettes (en cours à l'atelier).
- Les débouchés du stock (D393) : course aux commandes publiques de la Capitale, traders, annonces.
- Les marques qui passent commande, Latter Electronics.
- L'origine réelle des moules (épaves, fabrication) et des machines (enseigne, fabrication).
- Le classement planétaire par pièce (D357, Q-ING29).

## 7. Questions à poser à Jonathan avant ou pendant le lot (à numéroter en Q-K)

1. Garder la chauffe D977 en plus du temps des lignes ?
2. Le poids d'un cube, donc d'une pièce, pour le stockage en kg.
3. Le prix et l'origine des machines et des moules pour ce lot : objets d'essai seulement, ou une enseigne tout de suite ?
4. La cadence de la Fonderie : une coulée toutes les 4 cycles (`cadence`), à relier au débit réel de la Fonderie ?
5. Les valeurs de `BASE_S` (Q-ING26), et les noms et tailles des nouvelles pièces (Q-ING63).

## 8. C'est fini quand

- Le moteur Rust redonne `reference-v27.json` pour les 22 montages.
- Une ligne se monte, se teste, se sauvegarde et produit dans le jeu d'essai (http://localhost:8080) :
  - les pièces et les débris arrivent dans l'Entrepôt ;
  - les MW sont comptés à la Centrale.
- Les recettes d'assemblage (munitions, modules) marchent toujours.
- Prise en main, Wiki, simulateur et `/admin` sont à jour.
- `cargo test`, `clippy`, `npm run verifier` et `npm run build` passent.
- Rien en production sans le go de Jonathan.
