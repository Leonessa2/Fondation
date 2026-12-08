# Organisation du projet

## Le principe
Un jeu de cette taille ne se fait pas en une fois. On avance par **tranches jouables** :
chaque phase se termine par quelque chose qu'on peut ouvrir et tester, puis on ajoute la couche suivante.
Les documents de ce dossier sont la mémoire du projet : chaque session (quelle que soit la conversation)
commence par lire `REPRISE.md`, puis les documents utiles. Ainsi rien ne se perd d'une conversation à l'autre.

## Qui fait quoi
**Claude** (projet claude.ai « Jeu Fondation »)
- tient le game design à jour (`BIBLE.md`), propose les règles chiffrées et l'équilibrage ;
- écrit tout le code, les tests, la mise en ligne, et le wiki admin ;
- tranche les décisions techniques et les note dans `DECISIONS.md` ;
- ne pose une question que si elle bloque ou évite une casse (sinon : choix provisoire noté dans `QUESTIONS.md`).

**Toi**
- valides les grandes orientations et les maquettes ;
- joues aux versions de test et donnes ton ressenti (c'est le plus précieux) ;
- choisis les noms (jeu, factions, personnages) ;
- fournis les **images** (vaisseaux, personnages, bâtiments, items) : Claude ne fabrique pas d'images
  type illustration. Un outil d'image IA (Midjourney, etc.) fera l'affaire ; Claude te donnera la liste
  exacte des images à produire, leur format et des descriptions prêtes à coller ;
- donnes le « go » avant toute mise en ligne ou redémarrage de service.

## Un seul projet Claude pour commencer, plusieurs ensuite
- **Phases 0 à 3** : tout dans ce projet « Jeu Fondation ». Au début, interface et serveur changent
  ensemble à chaque étape ; les séparer créerait des allers-retours et du temps mort.
- **À partir de la phase 4** (le socle existe), découpage possible sur le modèle du réseau VeVe :
  - *Fondation – Serveur* : règles du jeu, base de données, calculs ;
  - *Fondation – Interface* : écrans, ergonomie, mobile ;
  - *Fondation – Contenu* : univers, textes RP, chapitres, équilibrage, wiki ;
  - l'infrastructure (VPS, Coolify, DNS) reste au projet *Serveur* du réseau existant.
  Une carte `RESEAU.md` sera alors créée, comme pour VeVe.

## Conversations en parallèle (depuis le 01/12/2026)
- **Conversation principale** : interface, game design, règles, documents, tout sauf les cartes.
- **Conversation « Cartes »** : cartes de surface des planètes (images pré-calculées, terrains, grille de passage, vers, hordes) —
  point de départ : docs/BRIEF-CARTES.md.
- **Conversation « Gameplay »** (depuis le 02/12/2026) : règles chiffrées des bâtiments et de l'économie, banc d'essai jouable,
  puis le code du serveur — point de départ : docs/GAMEPLAY-BATIMENTS.md. Numéros de décisions : **D300 à D399**
  (D200–D215 ont été pris par les Cartes ; les Cartes continuent à D216…).
- **Conversation « Interface »** (depuis le 03/12/2026) : interface PC et mobile, maquettes — point de départ : docs/BRIEF-INTERFACE.md.
  Numéros de décisions : D140 à D149, puis **D400 à D499**.
- **Conversation « Code »** (depuis le 03/12/2026, dans Claude Code) : le code du jeu (serveur Rust, moteur, interface Svelte), les tests,
  la construction et la mise en ligne — point de départ : docs/BRIEF-CODE.md et docs/PLAN-RUST.md. Numéros de décisions : **D500 à D599**.
  Le code est dans `code\` (dépôt GitHub **public** `Leonessa2/Fondation`, D515) ; `code\docs` est une **copie** de ce dossier `docs` (D510), refaite par `code\outils\copier-docs.ps1` (premier niveau seulement : les fichiers de décisions restent donc au premier niveau de `docs`).
- **Conversations Claude Code ouvertes depuis le 06-07/12** : « Audit graphique et UX » (D700–D799, maquettes `maquettes/audit-ui/`), « Sprites de la vue Surface » (dessins des colonies, Superviseurs, forts, Capitale), « Moteur de cartes » (`maquettes/outils/carte/moteur/`). Chacune a sa section dans REPRISE.md.
- Fichiers partagés (Planete.dc.html, MobilePlanete.dc.html) : relire la copie du dossier avant de modifier, ne toucher qu'à sa partie,
  noter le changement dans REPRISE.md. Une seule publication à la fois (chacune après le go de Jonathan).

## Où vit quoi
| Quoi | Où |
|---|---|
| Documents, décisions, reprise | ce dossier (`D:\Programme\Claude\Projects\Jeux\Fondation`) |
| Code | dépôt GitHub **public** `Leonessa2/Fondation` (D515 : lisible par tous, donc rien de sensible dedans), copie locale dans `code/` |
| Construction | GitHub Actions (le VPS ne compile pas : il sert seulement) |
| Hébergement | VPS Hostinger via Coolify, base PostgreSQL sur le même VPS |
| Adresse | `fondation.digitalcollectible.net` (jeu) ; un sous-domaine de test sera ajouté |

## Règles de fonctionnement
1. Rien ne part en ligne, rien ne redémarre, sans ton « go » explicite. Exception (03/12/2026) : les maquettes sont publiées directement sur leurs canevas, sans attendre le go.
2. Toute décision qui change le jeu est écrite dans le fichier de décisions de sa plage (`docs/DECISIONS-…`, voir l'index `DECISIONS.md`) avec sa raison.
3. Une question = un choix provisoire. Le travail ne s'arrête pas en attendant ta réponse.
4. Fin de chaque session : la conversation **réécrit sa propre section** de `REPRISE.md` (5 lignes maximum, jamais d'ajout en dessous), ajoute ses décisions **à la fin du fichier de sa plage** (`docs/DECISIONS-Dxxx-Dyyy_….md` ; jamais dans `DECISIONS.md`, qui n'est plus qu'un index), coche la feuille de route.
7. Aucun journal ne grossit sans fin : un fichier qui dépasse 150 Ko est découpé ou archivé dans `_corbeille`. On ne lit jamais en entier un fichier de plus de 100 Ko : on cherche dedans.
5. Le jeu doit tourner seul, sans Claude : tâches automatiques côté serveur, aucune action manuelle requise.
6. Images et noms de Nyne / SpaceOrigin / StarCraft : **références seulement**. Rien n'est repris tel quel
   dans le jeu commercial (voir `QUESTIONS.md`).
