# REPRISE — conversation Code

> Page de travail de la conversation Code (Claude Code), **8 Ko au plus** (règle 8 de `ORGANISATION.md`) : l'état, la prochaine étape, l'atelier et les pièges. Les décisions faites sont dans les fichiers `DECISIONS-…_code.md` et dans git ; l'ancien journal (D963 à D1166) est dans `_corbeille/REPRISE-CODE-journal-1712.md`.

## État (18/12/2026)
- **Économie de l'État (`PLAN-ECONOMIE-TERRAN.md`) : lots T0 à T8 codés** (D1154 à D1166). La Capitale a deux onglets, Services et Composants (ses bâtiments comme une colonie, en lecture seule) ; registre de l'État dans /admin et pour la ligue Logistic ; trains d'État vus dans le champ de détection ; infrastructures abîmées par les flottes, les hordes et les événements, réparées seules très lentement, par les plaques de la Capitale et par les dons des colons.
- Sur `main` (test) jusqu’à D1304 (poussé le 19/12, CI #225) : D1195 (Fox au réservoir plein à la sortie de la prise en main) D1196 (Quai : véhicule d’abord, Entrepôt et Cuve) et D1197 (Quai en dossiers, surcharge, renommer, état dans l’en-tête, colonne admin, Raffinerie lente sur les roches, kits sans poids). D1198 : bastions gérés par un compte admin ou les ordres du Gouvernement (G8), automatique sinon. D1199 : carte comme la maquette Planète (base à étoile et radar, flottes en flèche), poussé le 18/12 (CI #221). D1300 : portée de vue de la colonie, rayon et tête des hordes, règles en haut et à droite. D1301 : structures à Chantier gérées (Superviseurs, Métropoles, Capitale, infrastructures). D1302 : couvées gérées (retenir, viser, voie), ordres E4 de l’Esprit (poussés le 18/12, CI #223). D1303 : contenus des villes (tourelles de l’Enceinte, escouades de la Caserne, Dépôt ; poussé le 19/12, CI #224). D1304 : escouades des villes mortes au combat, stock et Cuve du Dépôt d’une ville (poussé le 19/12, CI #225). D1305 (local) : une morte est morte (remplacée par envoi), transferts par train et convoi, capacités du Dépôt et de la Cuve, escouades des bastions mortes aux sabotages. Reste : la même gestion pour les Superviseurs, Métropoles, Capitale, infrastructures, puis les couvées (Esprit zerg).
- Numéros : D1100–D1199 pleine ; Code a pris **D1300–D1399** (PROVISOIRE, à confirmer par Jonathan, `DECISIONS-D1300-D1399_code.md`) : prochaine décision **D1306**, prochaine question **Q-K307** (fin de `QUESTIONS-code.md`, plus une ligne dans `QUESTIONS-EN-ATTENTE-code.md` § 1). Toujours vérifier par grep juste avant d'écrire.
- Questions ouvertes : `QUESTIONS-EN-ATTENTE-code.md` (les dernières : Q-K258 nombre de colons pour tenir le front, Q-K259 portée de vue d'une base, Q-K260 réparation des infrastructures, Q-K261 à Q-K264 Chantiers et Réparateurs).

## Fait : la réparation des structures d'État (D1167 à D1170, demande de Jonathan du 17/12)
- **D1167 codé** : seule en 24 h, Chantier à robots ouvriers qui posent les plaques (2 robots chacune en attendant).
- **D1168 codé** : le Constructeur de la Capitale fabrique les robots ouvriers ; lots des bastions et installation directe ailleurs (au plus 6 par Chantier).
- **D1169 codé** : la Capitale compose des flottes de Réparateurs (plaques et carburant en soute) vers ses structures sous 80 %, qui travaillent comme des robots puis rentrent.
- **D1170 codé** : un colon met au Chantier une flotte de Réparateurs arrêtée sur place (plaques et carburant de sa soute, il garde celui du retour) ; il peut la rappeler. Le don de D1166 reste.

## 18/12 : camps, réponses de Jonathan (détail dans DECISIONS)
- **Mener les camps** : rapports D1177 (`GET /api/rapports/{planete}?camp=…&format=texte`, clé `RAPPORTS_CLE`, en-tête `x-cle-rapports`), ordres bornés D1179 (`outils/ordres.mjs`), vue d'ensemble et lois D1184 (`outils/rapports.mjs`) ; mode d'emploi `MENER-LES-CAMPS.md`.
- **Codé** : D1178 spots près des colons actifs ; D1180 colonies abandonnées ; D1181 désinfection par morceaux et prime partagée ; D1182 infrastructures placées par planète ; D1183 lignes de la Façonneuse en même temps ; D1185 1 CPU par machine ; D1186 bandits en vrai combat ; D1187 table des butins et moules (Workers au Constructeur) ; D1188 réinstallation à la place choisie, débris pillés ; D1189 radar du Périmètre ; D1190 bastions proches de la Capitale servis d'abord (Q-K252), Q-K266 et Q-K267 notées.
- **Réponses du 18/12** (voir QUESTIONS-code.md) : toutes codées (D1185 à D1190).
- **D1191, retours de Jonathan sur la version en ligne** (10 points) : codés et commités en local. `COMPTES_ADMIN` posé dans Coolify le 18/12 avec l'adresse de son compte (site de test seulement, ignoré en prod ; l'adresse n'est pas écrite dans le dépôt), application redémarrée.
- **Séance des camps du 18/12** (site de test, Teide, 1 colon) : Gouvernement priorités [1, 31, 0, 2, 5] + bulletin ; Esprit superviseurs ×0,5, sans front principal ; 24 h. Q-K293 répondue : horloge des planètes codée (D1194, toutes les 10 min, `HORLOGE_PLANETES_S`).
- Lot R (17/12) fini : R1–R6 = D1171–D1176. Rappel : ne pas coder les lignes planétaires ni les autres planètes sans les Cartes (D845).

## Atelier local (Rust n'est pas installé : tout passe par Docker Desktop, à lancer d'abord)
- Conteneurs `fondation-dev` (Rust, `code\` monté sur `/code`, wasm-bindgen) et `fondation-pg` (PostgreSQL des tests), réseau `fondation-net`. **Après un redémarrage de Docker, relancer les deux** : `docker start fondation-dev fondation-pg` (sinon les tests `parcours` échouent sur « failed to lookup address »). S'ils n'existent plus : `sh outils/atelier.sh` depuis `code\`.
- Commandes (depuis l'outil Bash, `export MSYS_NO_PATHCONV=1`) : `docker exec fondation-dev sh -c "cd /code && cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace"` ; types TS : `cargo test -q -p moteur --lib export_bindings` (et `-p serveur`) ; WASM après tout changement de données : `sh outils/moteur-wasm.sh` ; simulateur : `cargo run -q --release -p simulateur -- --sortie /code/target/simulation` (repère depuis D1197 : Acharné 78 · 3 646 TX, Régulier 70 · 18 843, Occasionnel 5).
- Client (`code\client`) : `npm run verifier` puis `npm run build`.
- Essai complet : `docker compose -f compose.essai.yml up --build -d` → http://localhost:8080 ; comptes EssaiVue, TutoNeuf, EssaiLibre ; mail de confirmation dans `docker logs fondation-essai-jeu-1` ; base : `docker exec fondation-essai-base-1 psql -U postgres -d fondation` ; panneau `/admin` (D830) pour les comptes de `COMPTES_TEMPS`, jamais en production.
- Constructions GitHub : navigateur intégré (`gh` n'est pas installé) ou `curl -s "https://api.github.com/repos/leonessa2/fondation/actions/runs?per_page=3"`.
- Documents : l'original est `Fondation\docs` ; `code\docs` est une copie refaite par `powershell -NoProfile -File code/outils/copier-docs.ps1` (depuis `Fondation`).

## Règles et pièges
- Chaque lot : tests, WASM, client, Wiki (`Wiki.svelte`), simulateur (le joueur automatique apprend chaque nouveau geste), docs (décision, questions, `PLAN-ECONOMIE-TERRAN.md`, cette page), puis commit local.
- Un envoi sur `main` construit `ghcr.io/leonessa2/fondation:test` (adresse de test) ; la **production** ne part que sur une étiquette `v*`, **jamais sans le go de Jonathan**. **Ne pas pousser sans son accord.**
- **`compose.essai.yml` ne s'envoie jamais** : `git add -A -- . ':!compose.essai.yml' ':!simulation'`, ou mieux, ne committer que ses propres fichiers (d'autres sessions écrivent dans `docs/`).
- Dépôt public : aucun secret. Rien dans Coolify, les DNS ou Brevo sans accord.
- Ne **jamais** lancer prettier sur le client.
- Modifications par scripts node dans le dossier temporaire, chemins `D:/…` ; `s.replace(a, () => b)` (un `$` dans le texte casse sinon). Les longs heredocs Bash peuvent être bloqués : écrire le script avec Write.
- Un `i64` exporté en TS devient `bigint` : ajouter `#[ts(type = "number")]`.
- Avant d'écrire un nouveau fichier, vérifier qu'il n'existe pas déjà.
