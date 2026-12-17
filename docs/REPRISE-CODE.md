# REPRISE — conversation Code

> Page de travail de la conversation Code (Claude Code), **8 Ko au plus** (règle 8 de `ORGANISATION.md`) : l'état, la prochaine étape, l'atelier et les pièges. Les décisions faites sont dans les fichiers `DECISIONS-…_code.md` et dans git ; l'ancien journal (D963 à D1166) est dans `_corbeille/REPRISE-CODE-journal-1712.md`.

## État (17/12/2026)
- **Économie de l'État (`PLAN-ECONOMIE-TERRAN.md`) : lots T0 à T8 codés** (D1154 à D1166). La Capitale a deux onglets, Services et Composants (ses bâtiments comme une colonie, en lecture seule) ; registre de l'État dans /admin et pour la ligue Logistic ; trains d'État vus dans le champ de détection ; infrastructures abîmées par les flottes, les hordes et les événements, réparées seules très lentement, par les plaques de la Capitale et par les dons des colons.
- Tout est sur `main` (test) jusqu’à D1166 (poussé le 17/12).
- Numéros : prochaine décision **D1170** (fin de `DECISIONS-D1100-D1199_code.md`, plage D1100–D1199 donnée à Code), prochaine question **Q-K264** (fin de `QUESTIONS-code.md`, plus une ligne dans `QUESTIONS-EN-ATTENTE-code.md` § 1). Toujours vérifier par grep juste avant d'écrire.
- Questions ouvertes : `QUESTIONS-EN-ATTENTE-code.md` (les dernières : Q-K258 nombre de colons pour tenir le front, Q-K259 portée de vue d'une base, Q-K260 réparation des infrastructures).

## En cours : la réparation des structures d'État (D1167 à D1170, demande de Jonathan du 17/12)
- **D1167 codé** : seule en 24 h, Chantier à robots ouvriers qui posent les plaques (2 robots chacune en attendant).
- **D1168 codé** : le Constructeur de la Capitale fabrique les robots ouvriers ; lots des bastions et installation directe ailleurs (au plus 6 par Chantier).
- **D1169 codé** : la Capitale compose des flottes de Réparateurs (plaques et carburant en soute) vers ses structures sous 80 %, qui travaillent comme des robots puis rentrent.
- **D1170** : les flottes de Réparateurs des joueurs (plaques en soute consommées, carburant aussi) ; remplace le don de plaques de D1166.
  - Plan prévu (rien de codé) : `Flotte.chantier: Option<String>` (bloque `depart_possible`, Refus::FlotteOccupee) ; actions `ReparerStructure { flotte, cible }` et `QuitterChantier { flotte }` ; le serveur écrit `base.chantiers_pct` avant l'action (comme `infras_pct`, D1166) ; la flotte doit être arrêtée sur la structure (`reparateurs_etat::point_cible`), avoir des Réparateurs, des plaques et du carburant ; ses plaques et son carburant (moins celui du retour à `etat.position(d)`) passent dans une `FlotteReparatrice` avec `joueur` (clé `compte_id`, lieu `flotte_colon:<id>`), arrivée tout de suite, sans retour ; `rentrer`/`composer` ignorent les flottes des joueurs ; à la fin, `front::synchroniser` rend le reste à la soute du joueur et débloque la flotte. Nouveau refus `ReparateurRequis`. Interface : un bloc « Réparer avec ma flotte » dans le Chantier de chaque page de structure. Le simulateur ne joue pas les gestes du front : rien à lui apprendre.

## Ensuite : le lot R (réponses de Jonathan du 17/12, détail à la fin de `QUESTIONS-reglees.md`)
Rien n'est encore codé ; l'équilibrage est à Code (Q-K208, Q-K223, Q-K224, Q-K232, Q-K233).
- **Carburant** : aller-retour d'un saut avec une marge pour les vaisseaux de combat (Q-K239) ; réservoir du train rempli aux Métropoles (Q-K238) ; « Répartir le chargement » désactivé d'office (Q-K240).
- **Aide de camp** : conseil du stock plein, bouton « OK, compris », d'autres idées à proposer (Q-K237).
- **Ligues** : en changeant de ligue, les bâtiments de l'ancienne rendent leur place, niveau gardé (Q-K231, voir D1146).
- **Moules** au Constructeur, sur les épaves et chez les pillards (Q-K226) ; **Bazar** outil de développement (Q-K225).
- **Planètes** : 80 places puis un nouveau système ; colonie inactive rasée (Q-K222, voir D1141).
- **Réputation** : bonus et fonctions comme le crédit (Q-K219), gagnée au ravitaillement ou en soutien d'un bastion (Q-K209). **Projets des régions** très chers, à plusieurs (Q-K218).
- **Pillards** : minerai repris à l'intercepteur (Q-K216) ; envois au front « subventionnés » (Q-K215) ; ver = tremblements (Q-K213).
- **Infestation** d'une infrastructure : mission de désinfection, prime partagée (Q-K212). **Façonneuse** : plusieurs lignes à la fois (Q-K211).
- **Roches** par planète (Q-K198) ; **mines industrielles** qui fournissent les Métropoles (Q-K187) ; **Packageur** (Q-K178) ; prime du fret partagée (Q-K159).
- Anciennes : Q-K64, Q-K84, Q-K87 (TNN), Q-K105, Q-K106. **Cartes sur R2** : Code fait tout (Q-K241, `CARTES-R2.md`).
- Rappel : ne pas coder les lignes planétaires ni les autres planètes sans les Cartes (D845).

## Atelier local (Rust n'est pas installé : tout passe par Docker Desktop, à lancer d'abord)
- Conteneurs `fondation-dev` (Rust, `code\` monté sur `/code`, wasm-bindgen) et `fondation-pg` (PostgreSQL des tests), réseau `fondation-net`. **Après un redémarrage de Docker, relancer les deux** : `docker start fondation-dev fondation-pg` (sinon les tests `parcours` échouent sur « failed to lookup address »). S'ils n'existent plus : `sh outils/atelier.sh` depuis `code\`.
- Commandes (depuis l'outil Bash, `export MSYS_NO_PATHCONV=1`) : `docker exec fondation-dev sh -c "cd /code && cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace"` ; types TS : `cargo test -q -p moteur --lib export_bindings` (et `-p serveur`) ; WASM après tout changement de données : `sh outils/moteur-wasm.sh` ; simulateur : `cargo run -q --release -p simulateur -- --sortie /code/target/simulation` (repère : Acharné 90 · 57 526 TX, Régulier 89 · 3 268).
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
