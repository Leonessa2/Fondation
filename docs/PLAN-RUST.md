# PLAN-RUST — Plan technique de Fondation (phase 2)

_Écrit par la conversation Gameplay le 03/12/2026 (D324). C'est le plan que suit Claude Code. Il se lit avec docs/BRIEF-CODE.md
(contenu et jalons), docs/TECHNIQUE.md (vue simple), docs/BIBLE.md et docs/DECISIONS.md (les règles)._

## 0. Principes (ne pas déroger)
1. **Le serveur est l'arbitre** : le navigateur ne décide jamais rien (ressources, temps, combats). Il affiche et demande.
2. **Les règles sont écrites une seule fois**, dans le module `moteur` (Rust pur). Le serveur l'utilise ; l'interface l'utilise en
   WebAssembly pour les aperçus (« si je pose cette pompe… »). Mêmes chiffres partout.
3. **Les chiffres d'équilibrage sont des données, pas du code** : fichiers `donnees/*.toml` (bâtiments, générations, combustibles,
   coûts, recharges). Changer un chiffre = changer un fichier, pas une formule. Le wiki admin sera généré depuis ces fichiers.
4. **Pas de calcul en boucle chaque seconde.** Le temps avance « à la demande » : l'état d'une base est recalculé quand on la lit ou
   qu'on agit, depuis la dernière date connue. Ce qui doit arriver à une heure précise (fin de trajet, rencontre) est un **événement daté**.
5. **Le VPS ne compile jamais** : GitHub Actions construit, teste et publie l'image Docker ; Coolify télécharge et lance.
6. **Budget sur le VPS** (2 vCPU, 8 Go, déjà ≈ 2,7 Go et 18 % pris) : serveur du jeu < 100 Mo de mémoire au repos, PostgreSQL limité à
   512 Mo, image Docker < 60 Mo, réponse d'une action < 50 ms.
7. **Aucun secret dans le dépôt ni dans le chat** : Jonathan pose lui-même les clés dans Coolify et dans les secrets GitHub.

## 1. Le dépôt `Leonessa2/Fondation` (public — D515)
```
fondation/
├── Cargo.toml                 espace de travail Rust (workspace)
├── crates/
│   ├── moteur/                LES RÈGLES : Centrale, production, Entrepôt, améliorations, énergie, trajets, Essaim, combats
│   │   ├── src/…              pur Rust, sans réseau ni base ; déterministe (même entrée → même sortie)
│   │   └── tests/             tests chiffrés tirés de la BIBLE et des bancs d'essai (voir §8)
│   ├── moteur-wasm/           enveloppe WebAssembly du moteur pour l'interface (wasm-bindgen)
│   └── serveur/               le serveur web : comptes, API, base de données, événements, temps réel
├── donnees/                   chiffres d'équilibrage (TOML) + cartes (grilles de passage)
├── migrations/                schéma PostgreSQL (sqlx migrate)
├── client/                    l'interface : Svelte 5 + TypeScript + Vite
├── docs/                      copie des documents du jeu (BIBLE, DECISIONS, BRIEF-CODE, ce plan…)
├── Dockerfile                 construction en plusieurs étapes → une seule petite image
└── .github/workflows/         ci.yml (tests à chaque envoi) · image.yml (image Docker → ghcr.io)
```
Langue : noms de code en anglais court ou français au choix du développeur, **mais tous les commentaires, messages et documents en
français**. Le texte affiché au joueur vit dans `client/src/textes/fr.json` (une seule langue au départ, traduisible plus tard).

## 2. Les briques choisies (et pourquoi)
| Rôle | Choix | Pourquoi |
|---|---|---|
| Serveur web | **axum** + **tokio** | standard Rust, léger, rapide |
| Base de données | **PostgreSQL 16** + **sqlx** (requêtes vérifiées à la compilation) | « tout ou rien » pour chaque achat ; une seule base |
| Mots de passe | **argon2** | chiffrement de référence |
| Session | cookie `HttpOnly`, `Secure`, `SameSite=Lax` + jeton de session en base | pas de jeton dans le navigateur lisible par un script |
| Mails | API **Brevo** (reqwest) | Jonathan l'a déjà ; clé posée par lui dans Coolify |
| Temps réel | **WebSocket** (axum) | Canal Radio, fin de recharge, arrivée de flotte, sans recharger la page |
| Types partagés | **ts-rs** (types TypeScript générés depuis Rust) | l'interface et le serveur parlent exactement la même langue |
| Règles dans le navigateur | **wasm-bindgen** + **wasm-pack** | aperçus calculés par le vrai moteur |
| Interface | **Svelte 5 + TypeScript + Vite** | décidé (TECHNIQUE.md) |
| Limitation d'abus | **tower-governor** (limite de requêtes) | protège un petit VPS |
| Journal | **tracing** | erreurs lisibles dans les journaux Coolify |

Un seul programme sert **l'API et les fichiers de l'interface** (axum sert le dossier `client/dist`) : une seule application dans Coolify.

## 3. Le moteur (`crates/moteur`)
Chaque domaine est un module avec : des **données** (chargées des TOML), un **état** (ce qui est en base), et des **fonctions pures**.
- `energie` : Centrale (lignes pompe → chaudière → turbine, générations, charge, AUTO/MANUEL, verrou de 5 min, surcadençage, usure,
  combustibles et priorités, outils), demande de la base, délestage. **Référence de calcul : maquettes/centrale-en-jeu/source/logic.js**
  (fonctions `calc`, `charge`, `step`) — à reproduire à l'identique.
- `batiments` : niveaux 0–50, coûts B × 1,18^(n−1), recharges 1 min × 1,16^(n−1) × multiplicateur, CPU, emplacements (BIBLE §5.4).
- `production` : Foreuse (ROBX, GPU), Raffinerie, Fonderie, Façonneuse, Entrepôt au poids et surcharge (BIBLE §5.4 ; le banc d'essai de la
  chaîne viendra de la conversation Gameplay).
- `temps` : **avancer(état, de, à)** — la fonction clé. Elle avance la base par morceaux : elle calcule le prochain « point de rupture »
  (stock de combustible vide, Entrepôt plein, recharge finie, état sous 50 %…), avance jusque-là avec des débits constants, recalcule,
  recommence. Résultat exact quelle que soit la durée d'absence du joueur, sans boucle à la seconde.
- `carte` : grilles de passage et recherche de chemin (§6).
- `essaim` : hordes sur des boucles fixes, position calculée à partir de l'heure (pas de simulation continue) ; rencontres (§6).
- `combat` : déterministe (graine fixée), plus tard ; base possible : formules d'OGameX (licence MIT, mention conservée).
Le moteur ne lit jamais l'heure lui-même : on lui donne toujours « maintenant » → tests reproductibles.

## 4. Les données (`donnees/`)
- `batiments.toml` (c0, B, multiplicateur de recharge, emplacements par niveau…), `centrale.toml` (générations, combustibles, outils,
  verrou), `production.toml`, `metropole.toml` (prix de départ), `planetes.toml` (nappe : Teide 100 %, Celean 85 %, Aliare 70 %).
- Chargées au démarrage du serveur, intégrées au WASM pour l'interface, et vérifiées par les tests.
- `cartes/teide/` : grilles de passage des 8 états (4 saisons × 2 marées), emplacements (`teide3_sites.json`), passages, Métropoles,
  Capitale, ruches. **Source : la conversation Cartes** (outil maquettes/outils/carte/v3, fichiers `*_sites.json`, `*_passages.json`,
  grilles `net3`). Format à convenir avec elle par un MESSAGE dans LaPoste : une grille binaire par état, 1 case = 4 u (1 200 × 750 cases
  pour Teide), 1 bit « passable au sol » + 1 bit « passable en l'air ».

## 5. La base de données (première version)
| Table | Contenu |
|---|---|
| `comptes` | email, hash du mot de passe, pseudo, email confirmé, date |
| `sessions` | jeton, compte, expiration |
| `bases` | compte, planète, emplacement (x, y), nom, **date du dernier calcul** |
| `batiments` | base, type, niveau, intégrité, fin de recharge |
| `objets` | base, endroit (Entrepôt / bâtiment + case), type, génération, quantité (équipements, outils, robots, combustibles, minerais…) |
| `centrales` | base, mode, charge, fin du verrou, réglage en attente, ordre des combustibles |
| `flottes` | compte, base, nom, sol/air, position de départ, heure de départ, chemin, heure d'arrivée, ordre en cours |
| `evenements` | heure, type, cible, données (jsonb), traité ou non |
| `metropole` | ressource, prix, stock |
| `journal` | compte, heure, texte (Canal Radio, notifications) |
Un **index sur `evenements(heure) where non traité`**. Chaque action du joueur = une transaction : avancer la base jusqu'à « maintenant »,
vérifier, appliquer, enregistrer.

## 6. Carte, trajets et Essaim
- **Chemins** : A* (variante « jump point search ») sur la grille 1 200 × 750 de l'état courant (saison + marée), calculé **une seule fois
  au moment de l'ordre** ; le chemin est enregistré avec ses heures de passage. Si la marée ou la saison change pendant le trajet,
  un événement « recalcul » est posé à l'heure du changement.
- Mémoire : 8 états × 1 200 × 750 cases × 2 bits ≈ 1,8 Mo par planète, chargés au démarrage.
- **Essaim** : chaque horde suit une boucle fixe autour de son nid (D125) ; sa position = fonction de l'heure. Au moment d'un ordre, le
  moteur cherche si le chemin de la flotte croise une horde et pose l'événement « rencontre » à la bonne heure.
- **Position d'une flotte** à l'écran : calculée dans le navigateur à partir du chemin et des heures (aucune requête par seconde).

## 7. Le temps et les événements
- Une tâche de fond (tokio) prend les **événements dus** (`heure <= maintenant`, non traités), par paquets, dans l'ordre, et les traite
  en transaction (`FOR UPDATE SKIP LOCKED`). Elle dort jusqu'au prochain événement (au plus 1 s).
- Au redémarrage, tout ce qui est en retard est rattrapé dans l'ordre : rien ne se perd.
- La production n'est **pas** un événement : elle se calcule avec `temps::avancer` à la lecture.

## 8. Les tests (le filet de sécurité)
- **Tests chiffrés du moteur**, tirés de la BIBLE et des bancs publiés, par exemple :
  - Centrale niv 0, base neuve : 39 MW nets possibles, 28 MW consommés, aucun combustible.
  - Centrale niv 6, lignes (II, II, II) + (I, II, I), charbon, 100 % : ≈ 216 MW nets, ≈ 395 kg de charbon par heure.
  - Recharge vers le niv 20 = 17 min ; coût vers le niv 10 = B × 1,18⁹.
  - Verrou de puissance : un second réglage avant 5 min est refusé.
- Les tests tournent sur GitHub à chaque envoi ; **une image n'est publiée que si tout passe**.
- Un test « absence longue » : `avancer` sur 30 jours donne le même résultat qu'en 30 × 24 pas d'une heure.

## 9. Construction et mise en ligne
- `ci.yml` : formatage, `clippy`, tests du moteur et du serveur (PostgreSQL de test dans GitHub Actions), construction de l'interface.
- `image.yml` : à chaque envoi sur `main` → image `ghcr.io/leonessa2/fondation:test` ; à chaque étiquette `v*` → `:prod` et `:vX.Y.Z`.
  Cache de compilation Rust (cargo-chef ou sccache) pour rester sous ~5 min.
- **Dockerfile** : étape 1 compile le serveur (musl, binaire statique) ; étape 2 construit l'interface ; étape 3 = image minuscule
  (`scratch` ou `distroless`) avec le binaire, `client/dist`, `donnees/`, `migrations/`. Les migrations s'appliquent au démarrage.
- **Coolify** (projet « Serveur & domaines » du réseau VeVe : lui déposer un MESSAGE dans LaPoste, ne rien créer soi-même sans accord) :
  deux applications « image Docker » (`fondation-test` sur une adresse de test, `fondation` sur fondation.digitalcollectible.net),
  une base PostgreSQL par application, **sauvegarde quotidienne** de la base de production.
- Redéploiement : GitHub Actions appelle le webhook de Coolify à la fin de `image.yml`. Le jeton du webhook et l'accès en lecture à
  ghcr.io sont posés **par Jonathan** (secrets GitHub / identifiants du registre dans Coolify).
- Variables d'environnement (posées par Jonathan dans Coolify) : `DATABASE_URL`, `BREVO_API_KEY`, `SESSION_SECRET`, `PUBLIC_URL`.

## 10. Sécurité minimale dès J1
Mots de passe argon2 ; email confirmé avant de jouer ; limite de requêtes par adresse (inscription, connexion, actions) ; toutes les
actions vérifiées côté serveur ; cookies sécurisés ; en-têtes de sécurité (CSP) ; aucune donnée personnelle dans les journaux.

## 11. Jalons et critères de fin (chacun s'ouvre et se teste)
| Jalon | Fini quand… |
|---|---|
| **J1 — Socle** | le dépôt a la structure ci-dessus ; les tests passent sur GitHub ; l'image est publiée ; l'adresse de test affiche l'accueil ; on peut s'inscrire, recevoir le mail, confirmer, se connecter, se déconnecter |
| **J2 — La base** | à l'inscription, une base sur Teide avec tous les bâtiments au niv 0 et 1 t de charbon ; page Centrale identique au banc publié et branchée au serveur ; améliorations + recharges ; chaîne de production et Entrepôt ; Métropole (achat/vente) ; tout continue de tourner joueur déconnecté |
| **J3 — Carte et flottes** | carte de Teide v3 (images de l'atelier des Cartes) ; Buggy ; ordre « aller ici » avec chemin et temps ; marées et saisons respectées ; hordes de l'Essaim visibles et rencontres |
| **J4 — Amis** | adresse définitive ; sauvegardes quotidiennes vérifiées ; classement ; page « état du serveur » ; Jonathan donne le go d'ouverture |

## 12. Façon de travailler
- Chaque jalon se termine par quelque chose qu'on peut ouvrir ; Claude Code explique en français simple ce qui marche et comment l'essayer.
- Toute décision technique nouvelle est notée à la fin de son fichier de plage (docs/DECISIONS-D800-D899_code.md en ce moment ; index : docs/DECISIONS.md).
- Une question à Jonathan seulement si elle bloque ou évite une casse ; sinon choix provisoire noté dans docs/QUESTIONS.md.
- Rien ne part en production ni ne redémarre sans le go de Jonathan ; l'adresse de test peut se mettre à jour toute seule.
- Fin de session : docs/REPRISE-CODE.md et la section Code de REPRISE.md réécrites (pas d'ajout), FEUILLE-DE-ROUTE.md cochée.

## 13. Ajustements après vérification du plan (conversation Code, 03/12/2026)
Le plan a été vérifié avant de coder (D501). Il tient ; ce qui change par rapport au texte ci-dessus :
| Dans le plan | Ce qui est fait | Décision |
|---|---|---|
| §2 sqlx « requêtes vérifiées à la compilation » | requêtes testées de bout en bout sur un vrai PostgreSQL | D503 |
| §2 tower-governor | limite d'abus maison, par IP (`CF-Connecting-IP`) et par compte | D505 |
| §2 wasm-pack | `wasm-bindgen` directement | D508 |
| §2 session + §9 `SESSION_SECRET` | jeton au hasard en base, pas de secret de session | D504 |
| §4 données « chargées au démarrage » | intégrées au programme à la construction (serveur et WASM) | D507 |
| §9 `ci.yml` + `image.yml` | un seul `ci.yml` (tests → image) ; les documents ne déclenchent rien | D506 |
| §9 musl + `scratch` | glibc + image distroless ; contrôle de santé `fondation sante` | D502 |
| §9 image avec `donnees/` et `migrations/` | tout est dans le programme ; l'image = programme + fichiers de l'interface | D507 |
| §9 variables | `DATABASE_URL`, `PUBLIC_URL`, `ENVIRONNEMENT`, `BREVO_API_KEY`, `MAIL_EXPEDITEUR`, `CODE_INVITATION` (facultatif) | D513 |
| §10 | + mot de passe oublié, code d'invitation facultatif, réponses qui ne révèlent pas les comptes | D509 |
| §12 décisions « D400 et plus » | D500 et plus | D500 |
Point de vigilance pour J2 : `temps::avancer` ne doit modifier l'état qu'aux vrais points de rupture (un débit qui change, une action du
joueur). Une simple lecture ne doit rien réécrire : sinon les arrondis s'accumulent et le test « 30 jours = 720 pas d'une heure » ne peut
pas passer. Quantités en entiers (grammes, watts-secondes) à étudier au début de J2.

**Ajustements du jalon J2 (03/12/2026, soir)** :
| Dans le plan | Ce qui est fait | Décision |
|---|---|---|
| §5 tables `batiments`, `objets`, `centrales` | un seul document JSON par base, dans `bases.etat` (+ colonne `points`) | D517 |
| §13 « quantités en entiers à étudier » | nombres à virgule en kg, calcul par sauts d'événement, test « 30 jours = 720 pas » vert à 1 g près | D518 |
| §3 l'interface appelle le moteur pour les aperçus | le moteur calcule **tout** l'écran dans le navigateur, chaque seconde | D519 |
| §5 `metropole` (prix, stock) | prix fixes dans `donnees/metropole.toml`, achats immédiats ; la table viendra avec le marché | D520 |
