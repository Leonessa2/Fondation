# REPRISE — conversation Code

> Page de travail de la conversation Code (Claude Code), **8 Ko au plus** (règle 8 de `ORGANISATION.md`) : l'état, la prochaine étape, l'atelier et les pièges. Les décisions faites sont dans les fichiers `DECISIONS-…_code.md` et dans git ; l'ancien journal (D963 à D1166) est dans `_corbeille/REPRISE-CODE-journal-1712.md`.

## État (18/12/2026)
- **Économie de l'État (`PLAN-ECONOMIE-TERRAN.md`) : lots T0 à T8 codés** (D1154 à D1166). La Capitale a deux onglets, Services et Composants (ses bâtiments comme une colonie, en lecture seule) ; registre de l'État dans /admin et pour la ligue Logistic ; trains d'État vus dans le champ de détection ; infrastructures abîmées par les flottes, les hordes et les événements, réparées seules très lentement, par les plaques de la Capitale et par les dons des colons.
- Sur `main` (test) jusqu’à D1166 (poussé le 17/12) ; D1167 et la suite commités en local, **pas poussés** (Jonathan : « Continuer sans pousser »).
- Numéros : prochaine décision **D1186** (fin de `DECISIONS-D1100-D1199_code.md`, plage D1100–D1199 donnée à Code), prochaine question **Q-K283** (fin de `QUESTIONS-code.md`, plus une ligne dans `QUESTIONS-EN-ATTENTE-code.md` § 1). Toujours vérifier par grep juste avant d'écrire.
- Questions ouvertes : `QUESTIONS-EN-ATTENTE-code.md` (les dernières : Q-K258 nombre de colons pour tenir le front, Q-K259 portée de vue d'une base, Q-K260 réparation des infrastructures, Q-K261 à Q-K264 Chantiers et Réparateurs).

## Fait : la réparation des structures d'État (D1167 à D1170, demande de Jonathan du 17/12)
- **D1167 codé** : seule en 24 h, Chantier à robots ouvriers qui posent les plaques (2 robots chacune en attendant).
- **D1168 codé** : le Constructeur de la Capitale fabrique les robots ouvriers ; lots des bastions et installation directe ailleurs (au plus 6 par Chantier).
- **D1169 codé** : la Capitale compose des flottes de Réparateurs (plaques et carburant en soute) vers ses structures sous 80 %, qui travaillent comme des robots puis rentrent.
- **D1170 codé** : un colon met au Chantier une flotte de Réparateurs arrêtée sur place (plaques et carburant de sa soute, il garde celui du retour) ; il peut la rappeler. Le don de D1166 reste.

## Nuit du 18/12 (Jonathan absent quelques heures : avancer seul, commits locaux)
- **D1177 codé** : rapports de chaque camp par planète, `GET /api/rapports/{planete}?camp=esprit|gouvernement&format=texte`, clé `RAPPORTS_CLE` (en-tête `x-cle-rapports`) ; outil `node outils/rapports.mjs`.
- **D1178 codé** : spots d'activité d'abord dans les secteurs des colons actifs ; camps de bandits ; survivants à la Capitale.
- **D1179 codé** : ordres bornés des camps (E1–E3, G1, G7), `POST /api/ordres/{planete}`, outil `node outils/ordres.mjs`.
- **D1180 codé** : colonies abandonnées (7 jours sans action, attaquables par sa planète, détruites à 0 %, réinstallées au retour ; Q-K280).
- **D1181 codé** : désinfection par morceaux, prime du Trésor partagée selon l'infection enlevée (Q-K275).
- **D1182 codé** : infrastructures placées sur chaque planète, loin des ruches (Q-K277).
- **D1185 codé** : 1 CPU par machine qui travaille, toutes les lignes (Q-K281, Q-K282).
- **D1184 codé** : vue d'ensemble `GET /api/rapports?camp=…` et lois dans le rapport ; mode d'emploi `MENER-LES-CAMPS.md`.
- **D1183 codé** : plusieurs lignes de la Façonneuse en même temps, CPU et MW selon leur configuration (Q-K276, Q-K281).

## En cours : le lot R (réponses de Jonathan du 17/12, détail à la fin de `QUESTIONS-reglees.md`)
R1 codé (D1171 : Q-K239, Q-K240, Q-K237), R2 codé (D1172 : Q-K238 réservoir du train, Q-K231 déjà fait), R3 codé (D1173 : Q-K215, Q-K216, Q-K213 ; Q-K221, Q-K153 déjà faits) ; R4 codé (D1174 : Q-K84, Q-K209 ; Q-K106 déjà fait, Q-K105 reposée) ; R5 codé (D1175 : Q-K87 TNN ; Q-K178 déjà fait, Q-K159 reposée) ; R6 codé (D1176 : Q-K225 Bazar, Q-K226 moules) ; questions préparées pour la suite : Q-K272 à Q-K278 ; le reste à suivre ; l'équilibrage est à Code (Q-K208, Q-K223, Q-K224, Q-K232, Q-K233).
- **Planètes** : 80 places puis un nouveau système ; colonie inactive rasée (Q-K222, voir D1141).
- **Réputation** : bonus et fonctions comme le crédit (Q-K219). **Projets des régions** très chers, à plusieurs (Q-K218).
- **Infestation** d'une infrastructure : mission de désinfection, prime partagée (Q-K212). **Façonneuse** : plusieurs lignes à la fois (Q-K211).
- **Roches** par planète (Q-K198) ; **mines industrielles** qui fournissent les Métropoles (Q-K187).
- Ancienne : Q-K64. **Cartes sur R2** : Code fait tout (Q-K241, `CARTES-R2.md`).
- Rappel : ne pas coder les lignes planétaires ni les autres planètes sans les Cartes (D845).

## Atelier local (Rust n'est pas installé : tout passe par Docker Desktop, à lancer d'abord)
- Conteneurs `fondation-dev` (Rust, `code\` monté sur `/code`, wasm-bindgen) et `fondation-pg` (PostgreSQL des tests), réseau `fondation-net`. **Après un redémarrage de Docker, relancer les deux** : `docker start fondation-dev fondation-pg` (sinon les tests `parcours` échouent sur « failed to lookup address »). S'ils n'existent plus : `sh outils/atelier.sh` depuis `code\`.
- Commandes (depuis l'outil Bash, `export MSYS_NO_PATHCONV=1`) : `docker exec fondation-dev sh -c "cd /code && cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace"` ; types TS : `cargo test -q -p moteur --lib export_bindings` (et `-p serveur`) ; WASM après tout changement de données : `sh outils/moteur-wasm.sh` ; simulateur : `cargo run -q --release -p simulateur -- --sortie /code/target/simulation` (repère depuis D1176 : Acharné 90 · 49 380 TX, Régulier 78 · 8 227).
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
