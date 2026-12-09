# REPRISE — conversation Code

> Page de travail de la conversation Code (Claude Code). **À réécrire en fin de session** (état et prochaine étape) ; les commandes et les règles ci-dessous ne changent que si l'atelier change.
> Le détail de chaque décision codée est dans `DECISIONS-D500-D599_code.md`, `DECISIONS-D600-D699_code.md`, `DECISIONS-D800-D899_code.md` (et dans l'historique git). Ancien journal complet : `docs/_corbeille/avant_nettoyage_…/REPRISE.md`.

## État (08/12/2026, soir)
- **D843 à D849** (08/12, soir) : noms de l'Essaim (Nuée, Gargouille, Outre), images libres (tourelles, exotiques, Essaim au wiki), puis décisions de Jonathan (voir « Prochaine étape »). Tout D830 à D843 est sur `main` (test en ligne) ; D844 à D849 ne sont que des décisions.
- **D842** : l'**Essaim** a dix unités en cinq classes (Kamikaze, Masse, Artilleur, Assaut, Tank), une au sol et une qui vole, armure et portée de Jonathan ; corps à corps = seulement à sa hauteur ; le kamikaze explose. Noms provisoires (ceux de Jonathan venaient d'un autre jeu) : Q-K104.
- **D841** : les **tourelles** suivent le système armes / armures de Warcraft 3 (demande de Jonathan) : tableau des dégâts de la page, deux catégories (contre Sol, contre Air), familles Mitrailleuse, Laser, Obus, UV en Gen I à V chez Defense Steel, vieux stock UV au départ, armures des véhicules par type, de l'Essaim par genre, bâtiments fortifiés ; les aériens armés se battent. Wiki : section « Armes et armures ». Choix provisoires : Q-K103.
- **D839** : les commandes du lundi passent par la **Capitale** (Bureau des commandes, 3 commandes par planète, Q-K101). **D840** : les **Bâtiments-Véhicule** suivent la description de Jonathan : une structure d'un type, terrestre avec un Moteur (M4), aérienne avec un Propulseur (ex-Turbine, A8) ; vitesse par type ; Camion / X38 ; radar avec son objet Radar ; composants vendus par AstroCasse ; Buggy toujours terrestre (bases mises à jour). Wiki réécrit selon sa structure (Bâtiments-Colonie, Bâtiments-Véhicule, composants). Restent à décrire par Jonathan : Bâtiments-Capitale, Métropole, Superviseur, Forts, Ligue ; à coder : modules sur les véhicules (Q-K102) ; les tourelles sont faites (D841).
- **D838** (demande de Jonathan) : changer l'entrée d'une ligne minière se valide, puis la ligne attend 2 h réelles avant d'en changer encore (compte à rebours affiché ; durée provisoire, Q-K100). Le **wiki du jeu** est illustré (une vignette par ligne, une bannière par section) et a deux sections nouvelles (exotiques, commandes du lundi) : **le tenir à jour à chaque lot**.
- D825 à D837 codés et testés (moteur 402 + 5 tests, serveur 74 + 26 parcours, clippy propre, svelte-check 0/0). D833 à D837 : **le lot gisements et exotique** (validé par Jonathan) : deux gisements par base (fin de D555), 40 % d'exotique dans chaque roche, l'argent, « déchets » à l'écran, stock d'exotique des Métropoles (5 %/h, prix kilo après kilo), trois zones des étrangers (choix au saut), commandes du lundi (onglet chez l'acheteur, Canal Radio), déchets vérifiés (le Recycleur suit).
- Sur GitHub jusqu'à D829. **D830 à D842 et le rangement des documents : commits locaux. Rien d'envoyé** (seulement si Jonathan le demande). Jeu local essayé le 08/12 (Centre minier avec les deux gisements, commandes à Cendrelune).
- Adresse de test en ligne : https://fondation-test.digitalcollectible.net (mise à jour par chaque construction de `main`). **Rien en production.**
- **D857 (09/12)** : la maquette V5 de la Métropole et de la Capitale est dans le jeu (barre du haut, smartphone, enseignes en cartes, institutions, commande du jour, Tiki Bar à heures réelles, Gen I seulement) ; sur le site de test, **rien en production** sans le go de Jonathan. Choix provisoires : Q-K109, Q-K110.
- **D858 (09/12)** : la suite de la V5 : commande du jour livrée en entier (le premier la remporte), Prime Support 150 TX par interception d'un pillard en série, Recyclage sans ferraille, Agency sans revente, arrondi au TX inférieur, images manquantes, retouches de textes. Reste à trancher : Q-K109.
- **D859 (09/12)** : réponses de Jonathan sur la V5 : bonus de l'Effort retiré, Repair selon le niveau de la base (prix et durée), Office en bandeau à la Capitale. **D860** : idée des réseaux payés à la consommation, **codée le 09/12 (D863)** (Q-K112). En cours : les bastions du front de l'Essaim (D848, maquette « Front de l'Essaim »), les cartes étant refaites.
- **D861 (09/12)** : les bastions du front de l'Essaim, lot 1 : bastions venus des cartes (`outils/bastions.mjs`, à relancer quand une carte est refaite), état tenu par le serveur, usure des couvées, livraison en deux voies (soi-même ou au Superviseur), prime du Trésor et civisme, couche Front, page du bastion, fenêtre Livrer. Chiffres : Q-K113. **D863 (09/12)** : D860 codé, réseaux payés à la consommation (création, renouvellement, avance quotidienne, trop-perçu, taxe) ; chiffres : Q-K112.
- **D862 (09/12)** : Jonathan corrige le front (couvée un peu plus forte qu'un bastion seul, Capitale qui fournit beaucoup, bastion infecté puis nettoyé, repli avant la chute, missions à moitié de la valeur, coût d'acheminement par Superviseur, munitions pour toutes les tourelles fabriquées par les Workers, vue Composant du bastion). **Codé le 09/12** (migration 0031) ; il reste l'anneau « P44 » et ses retours ; questions : Q-K114.
- Prochaine décision : **D864** (plage D800–D899 ; après D899, Code prend D900–D999) ; prochaine question : **Q-K115** (à la fin de `QUESTIONS-code.md`). Décisions **à la fin** de `DECISIONS-D800-D899_code.md` ; toujours vérifier par grep juste avant d'écrire.
- Ouvert : Q-K97 (« sur place », portée de l'eau, police) ; Q-K98 (zones des étrangers : alerte aux habitants, interception par les joueurs) ; Q-K99 (heure des commandes, livraison depuis une escale) ; Q-K100 (délai d'entrée d'une ligne) ; Q-K101 (commandes à la Capitale) ; Q-K102 (véhicules : vitesses, noms, prix, Buggy) ; Q-K103 (tourelles : familles, Essaim, équilibre) ; Q-K104 (Essaim : noms, attaques, apparition) ; attendent Jonathan : unités drones et Buggy redessiné (Sprites), Alliances (Q-K69), gain des grades (Q-K71). Images de l'argent et de 6 exotiques à trouver (`IMAGES-A-PRODUIRE.md`).

## Messages des Cartes encore dans LaPoste (vérifiés le 08/12)
- Lignes planétaires (04/12 19 h 25, D222) : rien de codé (ni `lignes.json`, ni voie ferrée à 60 %, ni filtre « Lignes »).
- Six autres planètes (05/12 04 h 10, D275) et Ysmar (06/12, D227) : cartes non branchées (seules Teide, Aliare, Celean sont dans le jeu).
- Gisements et exotique (05/12 11 h 45 et 12 h 30) : tout est fait **sauf** l'alerte aux habitants à l'arrivée d'un vendeur étranger, la zone révélée à l'atterrissage et l'interception par les joueurs (seuls les bots interceptent, D599) : Q-K98. Le message des commandes (13 h) est rangé.

## Prochaine étape (décisions de Jonathan du 08/12, D844 à D853)
- ~~D844~~ **codé le 08/12** : ligne de vue (D326), chance de repérage, sonar et interception des pillards, approche des vendeurs, page Saut (Q-K105).
- ~~D332, D333~~ **codé le 08/12 (D853)** : la cuve (Stockeur, Ravitailleur, Logistique), eau des Métropoles dès qu'un feu brûle, largage en vol / arrosage au sol, 2 km, forêt mouillée ; la structure porte son propre poids (le Stockeur et le Ravitailleur ne partaient jamais). Chiffres : Q-K106.
- **D850** (à coder) : chance de repérage par niveau des Superviseurs (15 % au niveau 1, projets de la Capitale ; 50 % en attendant).
- ~~D851, D852~~ **codés le 08/12** : chaque vaisseau voit les pillards qui passent dans son rayon (trajets croisés compris) et peut les intercepter ; arrivée d'hyperespace au hasard, repérable seulement en vol. Reste : piloter sa flotte sur l'autre planète ; intercepter les vendeurs (Q-K98).
- ~~D854~~ **codé le 08/12** : durées des améliorations selon la table de Jonathan, Chantier ÷ (1 + niveau × 1 %) (Q-K107).
- **D847** : plusieurs Essaims par planète ; colonisation totale = partie perdue pour les joueurs de la planète.
- **D848** : les fronts de l'Essaim et leur ravitaillement par la Capitale et les joueurs. Jonathan (08/12) : **se baser sur la maquette « Fondation — Front de l’Essaim (proposition) »** (`maquettes/front-essaim/`).
- En attente côté Cartes : lignes planétaires (en retravail), cartes des autres planètes (peut-être refaites) : ne pas coder (D845).

## Atelier local (Rust n'est pas installé sur le PC : tout passe par Docker Desktop, à lancer d'abord)
- Conteneurs `fondation-dev` (Rust, dossier `code\` monté sur `/code`, wasm-bindgen) et `fondation-pg` (PostgreSQL de test), réseau `fondation-net`. S'ils n'existent plus : `sh outils/atelier.sh` depuis `code\` (voir `code\LISEZMOI.md`).
- Avant chaque envoi : `docker exec fondation-dev sh -c "cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace"`, puis `sh outils/moteur-wasm.sh` dans le conteneur, puis dans `code\client` : `npm run verifier` et `npm run build`.
- Essai complet : `docker compose -f compose.essai.yml up --build` → http://localhost:8080 (PC et téléphone). Mail de confirmation en local : `docker logs fondation-essai-jeu-1` (ligne « confirmer »).
- Base locale du jeu : `docker exec fondation-essai-base-1 psql -U postgres -d fondation`.
- Panneau d'essai `/admin` (D830) : comptes de `COMPTES_TEMPS` seulement, jamais en production ; sert à déclencher les événements pour Jonathan.
- Lancer les commandes Docker depuis l'outil Bash (les guillemets passent mal par PowerShell). Constructions GitHub : navigateur intégré, déjà connecté (`gh` n'est pas installé).
- Documents : l'original est `Fondation\docs` ; `code\docs` est une copie refaite par `powershell -File outils\copier-docs.ps1` (avant un envoi quand les documents ont changé).

## Règles et pièges
- Un envoi sur `main` construit l'image `ghcr.io/leonessa2/fondation:test` et met à jour l'adresse de test seulement ; la **production** ne part que sur une étiquette `v*`, **jamais sans le go de Jonathan**.
- **`compose.essai.yml` ne s'envoie jamais** (il contient les comptes d'essai locaux) : `git add -A -- . ':!compose.essai.yml'`.
- Dépôt public : aucun secret, jamais. Rien dans Coolify, les DNS ou Brevo sans accord (c'est le projet « Serveur & domaines »).
- Ne **jamais** lancer prettier sur le client (pas de configuration : il remet tout en guillemets doubles).
- Avant d'écrire un nouveau fichier, vérifier qu'il n'existe pas déjà.
- Modifications par scripts node dans le dossier temporaire ; dans un `.mjs` ou `node -e`, écrire les chemins `C:/…`, pas `/c/…`.
