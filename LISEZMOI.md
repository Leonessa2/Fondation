# Fondation — le code

Jeu de gestion et de stratégie spatiale par navigateur. Ce dépôt contient **tout le code** ;
les règles du jeu et les décisions sont dans `docs/` (copie des documents du projet).

À lire d'abord : `docs/PLAN-RUST.md` (plan technique), `docs/BRIEF-CODE.md` (contenu et jalons),
`docs/DECISIONS.md` (index des décisions ; celles du code : `DECISIONS-D500-D599_code.md`,
`DECISIONS-D600-D699_code.md`, puis `DECISIONS-D800-D899_code.md` pour les nouvelles).

## Ce qu'il y a dedans

| Dossier | Rôle |
|---|---|
| `crates/moteur/` | **Les règles du jeu**, écrites une seule fois : Rust pur, sans réseau ni base. |
| `crates/moteur-wasm/` | Le même moteur, emballé pour tourner dans le navigateur (WebAssembly). |
| `crates/serveur/` | Le serveur : comptes, API, base PostgreSQL, et il sert aussi l'interface. |
| `donnees/` | Les chiffres d'équilibrage (fichiers TOML). Changer un chiffre = changer un fichier. |
| `migrations/` | Le schéma de la base (appliqué tout seul au démarrage du serveur). |
| `client/` | L'interface : Svelte 5 + TypeScript. Textes du jeu dans `client/src/textes/fr.json`. |
| `outils/` | Petits scripts (moteur en WebAssembly, copie des documents). |
| `docs/` | **Copie** des documents du projet. L'original est dans le dossier du projet, pas ici. |
| `.github/workflows/ci.yml` | Tests puis image Docker, sur GitHub Actions. |

## Comment ça se construit

Rien ne se compile sur le VPS. À chaque envoi sur `main`, GitHub Actions :
1. vérifie et teste tout (les tests du serveur tournent sur un vrai PostgreSQL) ;
2. si tout passe, publie l'image `ghcr.io/leonessa2/fondation:test` ;
3. demande à Coolify de mettre à jour l'adresse de test.

La production (`:prod`, étiquette `v*`) ne se déploie jamais toute seule.

## Réglages du serveur (variables d'environnement, posées dans Coolify)

| Variable | Obligatoire | Rôle |
|---|---|---|
| `DATABASE_URL` | oui | adresse de la base PostgreSQL |
| `PUBLIC_URL` | oui | adresse publique du site, ex. `https://fondation-test.exemple.net` |
| `ENVIRONNEMENT` | oui en ligne | `test` ou `prod` (`local` par défaut) |
| `BREVO_API_KEY` | en prod | clé de l'API Brevo ; sans elle les mails sont écrits dans le journal au lieu de partir |
| `MAIL_EXPEDITEUR` | avec Brevo | adresse d'expédition validée dans Brevo |
| `MAIL_EXPEDITEUR_NOM` | non | nom affiché (« Fondation » par défaut) |
| `CODE_INVITATION` | non | si posé, l'inscription demande ce code |
| `ADRESSE_ECOUTE` | non | `0.0.0.0:8080` par défaut (le port interne est 8080) |

Aucun secret dans ce dépôt, jamais.

## Essayer sur son PC (Docker Desktop lancé)

```powershell
docker compose -f compose.essai.yml up --build
```

Puis ouvrir http://localhost:8080. Les mails ne partent pas : le lien de confirmation s'affiche
dans le journal du conteneur `jeu`.

## Travailler sur le code

Rust n'a pas besoin d'être installé sur le PC : `sh outils/atelier.sh` (Git Bash, Docker Desktop lancé)
crée deux conteneurs, `fondation-dev` (Rust + outils, le dépôt monté sur `/code`) et `fondation-pg`
(PostgreSQL de test). Les commandes ci-dessous se lancent alors par `docker exec fondation-dev sh -c "…"`.

- Avant chaque envoi : `cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
- Tests : `cargo test --workspace` (il faut `DATABASE_URL` vers un PostgreSQL de test).
- Les types TypeScript de l'API (`client/src/types/`) sont **générés** par `cargo test` : ne pas les
  modifier à la main ; les envoyer avec le reste.
- Moteur en WebAssembly : `sh outils/moteur-wasm.sh` (outil `wasm-bindgen-cli`, même version que
  dans `crates/moteur-wasm/Cargo.toml`).
- Interface : dans `client/`, `npm ci`, `npm run verifier`, `npm run build`.
- Commentaires, messages et documents **en français**.

## Simuler l'équilibrage (D871)
`docker exec fondation-dev sh -c "cd /code && cargo run -q --release -p simulateur -- --sortie /code/target/simulation"` : les joueurs de `crates/simulateur/profils.toml` jouent 90 jours réels avec le vrai moteur ; ouvrir ensuite `target/simulation/simulation.html`. Options : `--jours N`, `--profils fichier.toml`, `--regle fichier.chemin=valeur` (change un chiffre des données pour l'essai, répétable), `--vagues` (banc des défenses), `SIM_TRACE=<joueur>` (chaque action).
