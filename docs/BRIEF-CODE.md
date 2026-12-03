# BRIEF — Conversation « Code » (phase 2 : construire le jeu et le mettre en ligne)

_Écrit par la conversation Gameplay le 03/12/2026. À lire après REPRISE.md et docs/ORGANISATION.md. **Le plan technique détaillé est docs/PLAN-RUST.md.** Décisions de la conversation Code : **D500 à D599** (D400–D499 était déjà pris par l'Interface, voir D500)._

## Choix déjà faits (03/12/2026)
- **Serveur en Rust — confirmé par Jonathan le 03/12/2026 (D324)** : sa priorité est la performance, le VPS est petit et partagé.
  - `moteur` : les règles du jeu pures (Centrale, production, améliorations, déplacements, combats), sans réseau ni base. Compilé aussi en
    **WebAssembly** pour l'interface : une seule écriture des règles, mêmes chiffres à l'écran et sur le serveur.
  - `serveur` : Rust (axum + sqlx), PostgreSQL ; le temps est géré par événements datés (TECHNIQUE.md), la production se calcule à la demande.
  - `client` : Svelte + TypeScript ; style et écrans = maquettes publiées (canevas principal, bancs d'essai Gameplay).
- **Tout se construit sur GitHub Actions** (image Docker publiée sur ghcr.io) ; **le VPS ne compile jamais**, il ne fait que tourner
  (mesure du 03/12 : 2 vCPU, 8 Go, ≈ 2,7 Go et ≈ 18 % de CPU déjà pris ; un build sur le VPS est monté à 80 % de CPU).
- **Connexion** : email + mot de passe, mail de confirmation par Brevo.
- **Première version (entre amis)** : la base **+ la carte + les flottes** (choix de Jonathan).

## Première version : contenu
1. Inscription / connexion, une base sur Teide.
2. Bâtiments au niveau 0 (D317), améliorations immédiates + recharge (D301), MW et délestage (D303), CPU.
3. Centrale v2.1 (BIBLE §8.7, D316–D323), chaîne de production Foreuse → Raffinerie → Fonderie → Façonneuse, Entrepôt au poids.
4. Métropole : achat / vente (charbon, minerais, lingots).
5. Carte de Teide v3 (atelier des Cartes) avec la grille de passage ; Buggy (flotte terrestre), déplacements, ordres de base ; l'Essaim (hordes) en version simple.
6. Classement.

## Jalons (chacun s'ouvre et se teste)
- **J1** : dépôt + chaîne de construction + squelette en ligne à l'adresse de test (page d'accueil, inscription, connexion).
- **J2** : la base jouable (bâtiments, Centrale, production, Entrepôt, Métropole).
- **J3** : la carte, le Buggy et les déplacements ; l'Essaim.
- **J4** : ouverture aux amis (adresse définitive, sauvegardes quotidiennes, page de suivi).

## Dépendances
- Dépôt **public** **Leonessa2/Fondation** (D515 : tout ce qui y est envoyé est lisible par tous ; aucun jeton, secret ou détail d'accès dans les fichiers ou le chat).
- Adresses : **fondation.digitalcollectible.net** (définitive) et une adresse de test : DNS et Coolify appartiennent au projet
  « Serveur & domaines » du réseau VeVe → lui déposer un MESSAGE dans D:\Programme\Claude\Projects\LaPoste.
- Le MCP Coolify est disponible pour lire l'état du VPS ; rien ne redémarre ni ne se déploie sans le go de Jonathan.
