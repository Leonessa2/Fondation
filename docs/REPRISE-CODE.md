# REPRISE — conversation Code

> Page de travail des conversations Code (Claude Code), **8 Ko au plus** (règle 8 de `ORGANISATION.md`) : l'état, la prochaine étape, l'atelier et les pièges. **Jamais la liste des décisions faites** : elle est dans les fichiers `DECISIONS-…` et dans git. Une branche = une ligne ici, réécrite, jamais allongée.
> Condensée le 24/12/2026 (29 Ko avant). Le texte d'avant : `_corbeille/avant_rangement_2412/REPRISE-CODE-16h01.md` ; l'ancien journal (D963 à D1166) : `_corbeille/REPRISE-CODE-journal-1712.md`.

## État (24/12/2026)
Tout ce qui est dans `main` est sur le **site de test**, jamais en production. Chaque envoi demande un accord de Preda, **valable pour cet envoi seulement**.

| Branche · dossier | Décisions | Où ça en est | Reste à faire |
|---|---|---|---|
| `main` · `code` | jusqu'à D1499 | économie de l'État (T0–T8), réparations, économie de l'Essaim (L1–L3), carte en WebGL : en ligne | suite de l'étude des camps L4–L9 ; `PLAN-STRUCTURE-BATIMENTS.md` : S2 (tourelles sol et air), S3 (véhicules), S4… |
| `premium` · `code-premium` | D1500–D1592 | en ligne depuis le 23/12 | retours de Preda et des testeurs |
| `worker` · `code-worker` | D1600–D1637 | en ligne depuis le 22/12 | — |
| `excavation` · `code-excavation` | D1651–D1659 | en ligne le 24/12 ; créatures et entrée validées | bruit de la foreuse à refaire ; sixième étage : idée de Preda à venir ; Q-K360 (prix des pièces du mécha) |
| `raider-support` · `code-raider` | D1800–D1847, D752–D756 | en ligne le 24/12 | voir à l'écran un tir de Support contre une flotte de Raider (passation : note `raider-support-etat.md`) |
| `badges-2` · `code-badges` | D1748, D1749 | **en ligne sur le test le 25/12** (`6b4d73e`) : 190 badges de plus, 319 en tout | — |
| `rendu-3d` · `code-3d` | D1483–D1499, D1700–D1744 | **sur `main` le 24/12 à 17 h** (`c64131c1`) ; validés jusqu'à D1742 ; D1744 : replay allégé, même image | fluidité (D1744) à valider par Preda ; pour voir : `node outils/modeles3d/voir.mjs`, http://localhost:4188 |
| `vitesse` · `code-vitesse` | D1900–D1917 | **tout est en ligne sur le test depuis le 24/12** (`3255ed7c`, contrôlé) ; conversation close | rien ; Preda relancera l'optimisation après de nouvelles fonctions : repartir de `main`, outils et mode d'emploi dans `Fondation/outils-vitesse`, mesures dans `DECISIONS-D1900-D1999_vitesse.md` |
| `finitions` · `code-badges` | D1743, D1714 | sur `main` le 24/12 (`c944867`) : plus d'IA dans les textes, NNN partout, portraits ; supprimer son compte (migration **0095**) | — |
| `tourelles` · `code-tourelles` | D1746, D1747 | sur le test le 24/12 : tourelles et munitions d’un véhicule (D1746, f263f9b5) ; jeter se confirme, dépôt chez un allié (D1747, c0da8212) | « allié » = même planète, confirmé ; retour au bout de 7 jours et aspect de D1747 à confirmer par Preda |
| `trader` · `code-trader` | D1848–D1866 | D1848–D1864 sur `main` le 25/12 (`97fdbbda`) ; D1865, D1866 (argent confié à un Trader, avis des colis, migration **0100**) le 26/12 | chiffres (Q-K362 à Q-K367) |
| `surface` · `code-surface` | D1750–D1759, D1766, D1780 | **marais en décor (D1780) sur le test le 26/12** ; **sur le test le 25/12** : carte Surface, effets refaits, explosion retirée ; `maquettes/surface-effets/neuf` | marais d’Aurele, Lazuria et Opaline à regarder quand elles ouvriront |
| `pages-pc` · `code-pages` | D1760–D1765 | **en ligne le 24/12 à 21 h** (`75b29207`, contrôlé) : cinq étapes de l'audit des pages PC, une photo par arme | validé par Preda le 24/12 (« tout es bon ») ; repartir de `main` |
| `scenes` · `code-scenes` | D1230–D1256 | bannières des ateliers en volumes 3D ; maquette `maquettes/atelier-idees/scenes-ateliers` (port 5201) ; D1230 à D1256 envoyées sur le test (dernier envoi `fd6fd145`, 26/12) | **Caserne au dortoir vitré (D1257) et Bourse en poste de trader (D1258)** : envoyées sur le test le 27/12 (`51327c69`) ; **Chantier à la horde (D1259) et Commandement en salle de contrôle (D1260)** : envoyés sur le test le 27/12 ; rien en attente ; repartir de `main` ; aspect de D1237 à D1245 à valider |
| `imprevus` · `code-imprevus` | D1781–D1784, D1786 | Imprévus refaits : 13 histoires, 51 scènes en images, conséquences, Longue Nuit, « Mes choix », papillon, rappel en une phrase, textes de la longueur d’un tweet, gains crédibles ; aucune migration | **finie en local le 26/12**, pas envoyée : Preda valide d'abord dans `maquettes/atelier-idees/imprevus` (port 5204) ; Q-K368 |
| `retours-25` · `code-retours` | D1767–D1779 | D1767–D1769 en ligne (`97fdbbda`) ; D1770–D1779 : Sellr au minerai, catalogues d'abord, embuscade retirée (migration **0099**), hordes hors radar cachées, Quai et stockage, écran des badges | **D1770–D1779 envoyées sur `main` le 25/12** (`d5fe9cca`, contrôlé) ; choix provisoires : Q-K366 |
| `sellr-fonderie` · `code-retours` | D1785 | Sellr, OreBay et CashCaillou reprennent les lingots et les coulées de la Fonderie ; aucune migration | **en ligne sur le test le 26/12** (`fde9e23e`, contrôlé) ; repartir de `main` |
| `retours-27` · `code-retours27` | D1792–D1799, D2000–D2004 | vingt retours de jeu de Preda (27/12) : une entreprise par bâtiment, casse Kasstou au quart du prix, Kaross, munitions toujours typées (migration **0101**), hordes aériennes en ligne droite, dangers à leur place, radars multiplicateurs, alerte d'Excavation pleine, Fonderie en un panneau, maintenance du Chantier à part | **en ligne sur le test le 27/12** (`6ea1ec33`, contrôlé) ; repartir de `main` ; choix provisoires : Q-K377, Q-K378 |
| `premiere-heure` · `code-premiere-heure` | D2005, D2006, D2009 à D2024 | prise en main raccourcie (87 clics au lieu de 124), premier vrai choix au cinquième clic, sept chapitres ; aucune migration | **D2005 en ligne sur le test le 28/12** (`9048734a`, contrôlé) ; D2006 (finitions : fin, badges, Centrale, carte) et D2009 (fin de peine) envoyées sur `main` le 28/12 avec l'accord de Preda ; `05a8314c` contrôlé en ligne le 28/12 ; D2010 à D2015 (Contrôle mécha et entraînement, moules à la Fonderie, munitions sous les tourelles, Minerai de fer et de cuivre, bouton « Voir tout le stockage » retiré) envoyées sur `main` le 28/12 avec `rangement`, accord de Preda ; Q-K379 ; **D2016 à D2024 (neuf retours du 28/12 : véhicules, locations, enseignes de ligue) finies en local le 29/12, envoi à accorder** |
| `rangement` · `code-rangement` | D2007, D2008 | code rangé sans rien changer au jeu : `actions.rs`, `front.rs`, `hordes.rs` et `Planete.svelte` découpés, 205 Mo de vieilles images et code mort retirés ; carte noire en « 2D » corrigée (D2008) ; aucune migration | **envoyée sur `main` le 28/12** avec `premiere-heure`, accord de Preda ; un nouveau geste s'écrit dans `crates/moteur/src/actions/<sujet>.rs` |

- **Numéros** : prochaine décision **D2025** (Code, `DECISIONS-D2000-D2099_code.md`), D1867 (Raider, Trader, Logistic), D1660 (Excavation), D1918 (vitesse), Surface : même suite, D1593 (premium), D1654 (Worker) ; prochaine question Q-K381. Plusieurs conversations écrivent en même temps : **toujours vérifier par grep juste avant d'écrire**. Dernière migration : 0101.
- **Questions ouvertes** : `QUESTIONS-EN-ATTENTE-code.md` (Q-K348, Q-K351 à Q-K358). L'équilibrage et les valeurs reviennent à Claude.
- **Courrier à lire** dans `D:\Programme\Claude\Projects\LaPoste` (« pour Fondation (Code) ») : le ranger dans sa `_corbeille` une fois traité. Encore ouvert le 24/12 : les lignes planétaires (attendre les Cartes, D845).
- **Cartes** : sur le VPS et servies par le jeu (`/data/fondation-cartes/v1`, `CARTES_DOSSIER`, `CARTES-R2.md`), 12 planètes en ligne. R2 est abandonné (pas de carte bancaire) : ne pas le reproposer.
- **Mener les camps** : mode d'emploi `MENER-LES-CAMPS.md` (rapports D1177, ordres D1179, vue d'ensemble D1184).

## Atelier local (Rust n'est pas installé : tout passe par Docker Desktop, à lancer d'abord)
- Conteneurs `fondation-dev` (Rust, `code\` monté sur `/code`, wasm-bindgen) et `fondation-pg` (PostgreSQL des tests), réseau `fondation-net`. **Après un redémarrage de Docker, relancer les deux** : `docker start fondation-dev fondation-pg` (sinon les tests `parcours` échouent sur « failed to lookup address »). S'ils n'existent plus : `sh outils/atelier.sh` depuis `code\`.
- Commandes (depuis l'outil Bash, `export MSYS_NO_PATHCONV=1`) : `docker exec fondation-dev sh -c "cd /code && cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace"` ; types TS : `cargo test -q -p moteur --lib export_bindings` (et `-p serveur`) ; WASM après tout changement de données : `sh outils/moteur-wasm.sh` ; simulateur : `cargo run -q --release -p simulateur -- --sortie /code/target/simulation` (repère depuis D1197 : Acharné 78 · 3 646 TX, Régulier 70 · 18 843, Occasionnel 5).
- Client (`code\client`) : `npm run verifier` puis `npm run build`.
- Essai complet : `docker compose -f compose.essai.yml up --build -d` → http://localhost:8080 ; comptes EssaiVue, TutoNeuf, EssaiLibre ; mail de confirmation dans `docker logs fondation-essai-jeu-1` ; base : `docker exec fondation-essai-base-1 psql -U postgres -d fondation` ; panneau `/admin` (D830) pour les comptes de `COMPTES_TEMPS`, jamais en production.
- Constructions GitHub : navigateur intégré (`gh` n'est pas installé) ou `curl -s "https://api.github.com/repos/leonessa2/fondation/actions/runs?per_page=3"`.
- Documents : l'original est `Fondation\docs` ; `code\docs` est une copie refaite par `powershell -NoProfile -File code/outils/copier-docs.ps1` (depuis `Fondation`).

## Règles et pièges
- Chaque lot : tests, WASM, client, Wiki (`Wiki.svelte`), simulateur (le joueur automatique apprend chaque nouveau geste), docs (décision, questions, `PLAN-ECONOMIE-TERRAN.md`, cette page), puis commit local.
- Un envoi sur `main` construit `ghcr.io/leonessa2/fondation:test` (adresse de test) ; la **production** ne part que sur une étiquette `v*`, **jamais sans le go de Preda**. **Ne pas pousser sans son accord.**
- **`compose.essai.yml` ne s'envoie jamais**, `simulation` non plus : ajouter ses propres fichiers un par un, jamais `git add -A` ni un dossier entier (d'autres sessions écrivent dans `code` et `docs/`).
- Dépôt public : aucun secret. Rien dans Coolify, les DNS ou Brevo sans accord.
- Ne **jamais** lancer prettier sur le client.
- Modifications par scripts node dans le dossier temporaire, chemins `D:/…` ; `s.replace(a, () => b)` (un `$` dans le texte casse sinon). Les longs heredocs Bash peuvent être bloqués : écrire le script avec Write.
- Un `i64` exporté en TS devient `bigint` : ajouter `#[ts(type = "number")]`.
- Avant d'écrire un nouveau fichier, vérifier qu'il n'existe pas déjà.
