# Architecture technique (expliquée simplement)

## Les 4 pièces
1. **L'interface** (ce que voit le joueur) — Svelte + TypeScript.
   Svelte assemble les écrans à partir de briques réutilisables ; TypeScript repère des erreurs avant
   que le joueur les voie.
2. **Le serveur** (l'arbitre) — Rust (confirmé le 03/12/2026, D324).
   Il applique les règles : « tu veux construire ? je vérifie tes droits et tes ressources ».
   Il continue de tourner quand le joueur est déconnecté (production, trajets, livraisons, combats).
3. **L'API** (le guichet) — le passage entre l'interface et le serveur.
   Les nouvelles arrivent en direct au navigateur (Canal Radio, fin de construction) sans recharger la page.
4. **La base de données** (la mémoire du monde) — PostgreSQL.
   Possessions, échanges, déplacements… Chaque achat y est enregistré « tout ou rien ».

## Les règles écrites une seule fois (D324)
Les règles du jeu (Centrale, production, améliorations, trajets, combats) sont un module Rust à part, « moteur », sans réseau ni base.
Le serveur l'utilise, et il est aussi compilé en WebAssembly pour l'interface : l'écran et le serveur donnent toujours les mêmes chiffres.

## Le temps dans le jeu
Le serveur ne recalcule pas tout chaque seconde : il note « ce trajet arrive à 14 h 32 »
et traite l'événement au bon moment. La production minière se calcule à la demande
(temps écoulé × débit, plafonné par la place dans l'Entrepôt). C'est léger : le VPS actuel suffit
pour des centaines de joueurs.

## Mise en ligne
GitHub (code) → GitHub Actions (construit, teste et publie l'image Docker sur ghcr.io) → Coolify sur le VPS (télécharge l'image et sert le jeu).
**Le VPS ne compile jamais** : il est petit (2 vCPU, 8 Go) et partagé avec les autres projets (D324).
Deux adresses : test et production. Sauvegarde automatique quotidienne de la base.

## Wiki admin
Généré automatiquement à partir des données du jeu (bâtiments, items, recettes, formules) :
il est toujours à jour sans effort.

## Applications
- Mobile : le jeu web emballé (Capacitor ou Tauri mobile).
- Steam : le jeu web emballé avec Tauri (application bureau légère).

## Réutilisé d'OGameX (licence MIT)
Formules de files de construction et de temps de vol, et le moteur de combat Rust comme point de départ,
avec la mention de licence conservée.
