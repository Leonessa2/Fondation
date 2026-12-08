# Décisions D500 à D599 — Code (D595-D597 : Audit graphique et UX)

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.


### Plage D500 à D599 : réservée à la conversation « Code » (03/12/2026)

**D500 · 03/12/2026 · Les décisions du code sont numérotées D500 à D599.** BRIEF-CODE et PLAN-RUST annonçaient D400–D499, mais cette plage
était déjà prise par l'Interface (D400 à D405). Pour ne pas avoir deux décisions sous le même numéro, le code part de D500.

**D501 · 03/12/2026 · Plan technique vérifié avant de coder : il tient, avec les ajustements D502 à D513.** Vérifié sur pièces : outils du PC,
accès au dépôt, état du VPS (Coolify 4.7.10, lecture seule), compte Brevo (lecture seule), versions actuelles des bibliothèques. Les grands choix
de D324 sont confirmés : Rust (très strict : un atout quand personne ne relit le code à la main), un seul programme qui sert l'API et l'interface,
temps « à la demande » + événements datés, construction hors du VPS. Le moteur en WebAssembly est gardé : il permettra à l'écran de faire avancer
les stocks et les jauges tout seul, avec exactement les calculs du serveur, sans interroger le serveur chaque seconde.

**D502 · 03/12/2026 · Image finale « distroless » (glibc), pas « musl + scratch ».** Le plan proposait un binaire musl dans une image vide. Musl a
un gestionnaire de mémoire nettement plus lent dès qu'il y a plusieurs fils d'exécution : contraire à la priorité « performance ». L'image
distroless reste minuscule, sans shell, tourne sans droits (utilisateur « nonroot ») et contient les certificats nécessaires pour appeler Brevo.
Comme elle n'a ni curl ni wget, le programme se contrôle lui-même : `fondation sante` (utilisé par le contrôle de santé de Docker / Coolify).

**D503 · 03/12/2026 · Requêtes SQL vérifiées par des tests sur un vrai PostgreSQL, pas « à la compilation ».** La vérification à la compilation
de sqlx demande une base pendant la construction (ou un cache à régénérer à chaque requête modifiée) : fragile dans une image Docker. À la place,
chaque guichet de l'API est testé de bout en bout sur une vraie base (une base neuve par test), sur GitHub à chaque envoi. À revoir au jalon J2
si le nombre de requêtes explose.

**D504 · 03/12/2026 · Session = jeton tiré au hasard, gardé en base sous forme d'empreinte ; pas de `SESSION_SECRET`.** Cookie `HttpOnly`,
`Secure`, `SameSite=Lax`, préfixe `__Host-`, 30 jours. Un secret de moins à poser par Jonathan, et une session peut être fermée côté serveur
(déconnexion, changement de mot de passe). Même principe pour les liens des mails (confirmation 48 h, mot de passe 1 h, usage unique).

**D505 · 03/12/2026 · Limite d'abus écrite à la main, en mémoire, au lieu de tower-governor.** Raisons : il faut limiter par adresse IP **et**
par compte visé (8 essais de connexion par quart d'heure sur une même adresse email), ce que tower-governor ne fait pas ; et derrière Cloudflare
puis le proxy de Coolify, l'adresse du visiteur est dans `CF-Connecting-IP` : mal lue, tous les joueurs partageraient le même compteur.
Soixante lignes testées, aucune bibliothèque en plus.

**D506 · 03/12/2026 · Un seul fichier de construction (`ci.yml` : tests, puis image), et les documents ne déclenchent rien.** « L'image
seulement si les tests passent » s'écrit d'une ligne dans un fichier unique. Attention au budget : sur un dépôt privé, GitHub offre un nombre
limité de minutes par mois (2 000 sur l'offre gratuite) ; une construction complète en coûte une dizaine. Donc : tout est d'abord vérifié en
local dans Docker, un nouvel envoi annule la construction précédente, `docs/` et les `.md` ne lancent rien. La prod ne se déploie jamais
toute seule (étiquette `v*` + go de Jonathan) ; l'adresse de test se met à jour à chaque envoi sur `main`.

**D507 · 03/12/2026 · Chiffres d'équilibrage intégrés au programme à la construction ; calculs identiques au bit près partout.** Les fichiers
`donnees/*.toml` sont intégrés au serveur et au moteur WebAssembly d'une même version (impossible d'avoir deux jeux de chiffres). Dans le moteur,
pas de `powf` / `exp` / `ln` de la bibliothèque standard : leur dernier chiffre peut différer entre le serveur et le navigateur ; les puissances
se font par multiplications successives. Arrondis : TX au plus proche, recharge à la seconde.

**D508 · 03/12/2026 · Types partagés générés et gardés dans le dépôt ; `wasm-bindgen` directement, sans `wasm-pack`.** Les types TypeScript de
l'API sont écrits par `cargo test` (ts-rs) dans `client/src/types/` ; GitHub refuse l'envoi s'ils ne sont pas à jour. `wasm-pack` n'apporte
rien ici : un outil de moins à tenir à jour.

**D509 · 03/12/2026 · Comptes : ce qui est ajouté au plan dès J1.** « Mot de passe oublié » (il manquait au plan ; indispensable avant d'inviter
des amis) ; les réponses ne révèlent jamais si une adresse a déjà un compte (c'est un mail qui l'explique à son propriétaire) ; les comptes
jamais confirmés sont effacés après 7 jours (pseudo et adresse redeviennent libres) ; **code d'invitation facultatif** (`CODE_INVITATION`) pour
la période « entre amis » ; au plus deux calculs de mot de passe à la fois pour ne pas étouffer le VPS. Mot de passe : 10 caractères au minimum.
Pseudo : 3 à 20 caractères (lettres, chiffres, tiret, tiret bas), unique sans tenir compte des majuscules.

**D510 · 03/12/2026 · Les documents restent dans le dossier du projet ; `code/docs` n'est qu'une copie.** Plusieurs conversations écrivent dans
`Fondation\docs` : c'est l'original. `code\outils\copier-docs.ps1` le recopie dans le dépôt (sens unique) avant un envoi.

**D511 · 03/12/2026 · Réglages de performance et de sécurité du serveur.** Fichiers de l'interface compressés une fois à la construction
(brotli / gzip) et servis tels quels ; cache long pour les fichiers à empreinte, jamais pour la page ; pas de chiffrement entre le serveur et la
base (même machine, réseau interne) ; port interne fixe 8080 (Coolify écrase `PORT`) ; en-têtes de sécurité (CSP stricte, pas de cadre, pas de
« referrer ») ; les demandes d'écriture venues d'un autre site sont refusées ; l'adresse de test n'est pas indexée par les moteurs de recherche.

**D512 · 03/12/2026 · Mails : expéditeur à créer sur le domaine du jeu.** Constat (Brevo, lecture seule) : aucun domaine n'est authentifié et le
seul expéditeur est une adresse Gmail du réseau VeVe. Envoyer les mails du jeu avec une adresse Gmail les ferait classer en indésirables (règles
DMARC). Il faut authentifier `digitalcollectible.net` dans Brevo (enregistrements DNS DKIM / DMARC) et créer l'expéditeur
`fondation@digitalcollectible.net`. Demandé au projet « Serveur & domaines » (MESSAGE dans LaPoste). Sans clé Brevo, le serveur de test écrit
le lien de confirmation dans son journal au lieu d'envoyer le mail : on peut déjà essayer.

**D513 · 03/12/2026 · Adresse de test proposée : `fondation-test.digitalcollectible.net`** (choix provisoire, Q-K1), dans la série des
sous-domaines existants. Variables à poser dans Coolify : `DATABASE_URL`, `PUBLIC_URL`, `ENVIRONNEMENT`, `BREVO_API_KEY`, `MAIL_EXPEDITEUR`,
`CODE_INVITATION` (facultatif). Secrets GitHub : `COOLIFY_WEBHOOK_TEST`, `COOLIFY_TOKEN`.

**D514 · 03/12/2026 · Constat : le dépôt GitHub et l'image sont publics, alors que les documents les prévoient privés.** Vu après le premier
envoi (le dépôt avait été créé public ; l'image publiée par GitHub Actions hérite de ce réglage). Tout le monde peut donc lire le code et la
copie de `docs/` (BIBLE, DECISIONS…). Vérifié : aucun secret, aucune clé, aucune adresse personnelle dans le dépôt. Conséquences des deux
choix : **privé** (conseillé, c'est ce que prévoient D324 et le BRIEF) = le VPS a besoin d'un jeton de lecture pour télécharger l'image, et les
minutes GitHub Actions sont comptées (environ 9 min par construction) ; **public** = minutes gratuites et pas de jeton, mais règles du jeu,
décisions et code visibles de tous. Le passage en privé se fait à deux endroits (le dépôt, puis le paquet `fondation`). Décision à prendre
par Jonathan : Q-K6. En attendant, plus rien n'est envoyé sur GitHub.

**D515 · 03/12/2026 · Le dépôt GitHub `Leonessa2/Fondation` et l'image restent PUBLICS** (choix de Jonathan, Q-K6 close). Remplace le mot
« privé » de D324, du BRIEF-CODE et du PLAN-RUST §1. Conséquences : 1) le VPS télécharge l'image **sans jeton** (plus de `read:packages` à créer) ;
2) les minutes GitHub Actions sont gratuites sur un dépôt public : la réserve notée en D506 et Q-K4 ne s'applique plus ; 3) **tout ce qui est
envoyé est lisible par tous** — code, règles, décisions, historique compris. Donc, règle durcie : jamais de secret, de clé, d'adresse
personnelle, d'adresse IP ou de détail d'accès au serveur dans le dépôt ni dans `docs/` (un fichier retiré reste visible dans l'historique).
La sécurité du jeu ne repose pas sur le secret du code : le serveur décide de tout et les règles tournent déjà dans le navigateur.

**D516 · 03/12/2026 · Le dépôt reste public pendant le développement, il passera en privé à l'ouverture du jeu** (précision de Jonathan sur D515).
À ce moment-là : créer le jeton `read:packages` pour le VPS (PLAN-RUST §1) et revoir les minutes GitHub Actions (Q-K4).

**D517 · 03/12/2026 · L'état d'une base est UN document (JSON) rangé dans une seule ligne de la table `bases`.** Remplace les tables séparées
(bâtiments, stocks, files…) prévues au PLAN-RUST §5 pour le jalon J2. Pourquoi : le moteur avance la base d'un bloc (énergie, usure, machines,
Entrepôt dépendent tous les uns des autres) ; un seul document se lit, se verrouille et s'écrit en une fois, et le même document part tel quel
vers le navigateur. Un numéro de `version` dans le document permettra de le faire évoluer. Les données partagées entre joueurs (carte, marché,
flottes en vol, classement) auront leurs propres tables quand elles arriveront ; les points du classement sont déjà une colonne à part.

**D518 · 03/12/2026 · Le temps se calcule « par sauts », jamais par boucle.** Entre deux événements (un stock vide, le combustible épuisé,
l'Entrepôt qui franchit 100 / 110 / 120 / 130 %, l'état qui passe sous 50 %), tous les débits sont constants : le moteur saute d'un
événement au suivant. Test de référence : 30 jours d'absence calculés d'un coup donnent le même résultat que 720 pas d'une heure (écart toléré :
1 gramme). Les quantités sont des nombres à virgule en kg ; les TX et le temps restent des entiers. Les puissances à exposant réel passent par
la bibliothèque `libm`, pour que le serveur et le navigateur donnent exactement les mêmes chiffres.

**D519 · 03/12/2026 · L'écran est calculé dans le navigateur par le même moteur que le serveur.** Le serveur envoie l'état enregistré et son
heure ; le navigateur recalcule la vue chaque seconde avec le moteur (WebAssembly) : aucune requête en boucle, et les chiffres affichés sont
ceux des vraies règles. Le serveur reste seul juge : chaque action est rejouée chez lui (verrou sur la ligne, moteur, écriture) et un refus
revient sous forme de code court traduit par l'interface. Poids à surveiller : le moteur pèse environ 260 Ko compressés, téléchargés une fois.

**D520 · 03/12/2026 · Règles posées par le Code pour que J2 soit jouable (à confirmer par le Gameplay, Q-K7).** 1) Achats et ventes à la
Métropole **immédiats** (les cargos de Sellr et les délais de livraison arriveront avec la carte, J3). 2) Le Recycleur **évacue tout seul** les scories de
l'Entrepôt, à son débit. 3) Une machine sans matière première tourne au rythme de ce qui lui arrive ; l'Entrepôt bloqué à 130 % freine la
Foreuse. 4) Au niveau 0, les formules de la BIBLE s'appliquent avec n = 0 (une machine niveau 0 produit un peu moins qu'au niveau 1).
5) Points du classement : 1 point par tranche de 10 TX investis dans les niveaux des bâtiments (ce qui est construit, pas ce qui dort en stock).
6) Rétrograder rend 80 % des TX du niveau et lance une demi-recharge ; interdit tant que les emplacements à perdre sont occupés.

**D521 · 03/12/2026 · Écrans de J2 : six onglets.** Base (bâtiments par famille, amélioration, rétrogradation) · Centrale (puissance, réglage
MANUEL / AUTO avec aperçu avant de valider, lignes, outils, combustible, réparation, consommateurs) · Production (Foreuse et ROBX, Raffinerie,
Fonderie, Façonneuse, Recycleur, Commandement) · Entrepôt · Métropole · Classement. Barre de ressources toujours visible (TX, énergie,
Entrepôt, CPU, GPU, état) ; sur téléphone, les onglets sont collés en bas de l'écran. Les bâtiments dont le rôle arrive plus tard (Tour de
drones, Quai, Spatioport, Atelier, Fusionneur, Périmètre) s'améliorent déjà et portent la mention « Rôle à venir ».

**D522 · 03/12/2026 · Écart constaté par Jonathan : les écrans de J2 ne suivent pas la maquette — ils sont à refaire dessus.** Le BRIEF-CODE
dit « style et écrans = maquettes publiées ». Pour J2, le Code a repris la charte (couleurs, polices, verre) mais a inventé sa propre
disposition (six onglets, cartes), ce qui remplace D521 comme cible. Règle rappelée : **la maquette principale (`maquettes/principale/project`)
fait foi pour la disposition et l'apparence** ; le Code ne change que ce que la technique impose, et le dit. Les règles, le serveur et les
calculs de J2 ne sont pas touchés : seul l'habillage est repris (cadre : barre du haut, Canal Radio, Possessions, vues ; vue Composant ;
page Centrale ; Métropole ; versions téléphone).

**D523 · 03/12/2026 · Écrans de J2 refaits sur la maquette : ce qui est fait, et les choix provisoires.** Fait : cadre (barre du haut avec
les ressources, Canal Radio, rail Possessions + vues, colonne de droite « fiche » ou « premiers pas »), vue Composant (bandeau du bâtiment,
sélecteur par famille, emplacements, réglage, inventaire en bas), Résumé de la base, page Centrale, Métropole (rue + page de compagnie),
Capitale, et les versions téléphone (en-tête, bandeau de ressources, onglets, accordéon par bâtiment, fiche qui monte du bas, barre du bas).
Choix provisoires du Code, à revoir par Jonathan s'il le souhaite :
1) **Canal Radio** = journal de bord de la session (ce que fait la base) ; le tchat arrive plus tard, la zone « Parler » est grisée.
2) **Capitale** = le classement seulement (Parlement et le reste plus tard).
3) Les vues **Espace, Planète, Lieu, Téléphone** sont dessinées mais grisées « bientôt » (elles arrivent avec J3 et la suite).
4) Les débits sont affichés **par heure** (c'est l'unité du moteur), là où la maquette écrit parfois « /min ».
5) Centrale : le réglage **ligne par ligne** de la maquette n'est pas codé (une seule consigne de puissance, MANUEL / AUTO) ; la glissière
ne colore que la zone de surcadence (au-dessus de 100 %).
6) Images **provisoires** livrées avec le client (18 images, 1,7 Mo) en attendant les visuels définitifs ; les cartes des compagnies de la
Métropole sont aux couleurs de chaque compagnie, sans photo.
7) Téléphone : une bande **Base / Métro / Capitale** sous l'en-tête remplace le rail des possessions.
8) La bande « EN MAIN » de la maquette est omise : l'objet choisi reste affiché dans la fiche, même en changeant de bâtiment.
9) Résumé : trois barres (Centrale, Entrepôt, Rendement) ; l'avancement d'une recharge est estimé à partir du plus long temps restant vu.
10) Les slogans des compagnies sont adaptés à ce que chacune vend en J2 ; les textes gardent le tutoiement.

**D524 · 03/12/2026 · Retour de Jonathan sur les écrans de J2 : début de partie scénarisé, plus de GPU, « retaper » au lieu d'« améliorer ».**
Détail complet dans **docs/SCENARIO-DEBUT.md** (incomplet, Jonathan continue). À coder, rien n'est fait :
1) Les boutons des vues vont **en haut** du rail. 2) Départ avec **Commandement, Centrale, Entrepôt** seulement, dont deux à l'arrêt ; les
autres bâtiments se « reconnectent » au fil du scénario (remplace « tous les bâtiments posés au niveau 0 » de D317 pour le début).
3) **Plus de GPU, seul le CPU existe** (remplace la règle des baies de calcul de D312 et suivantes) ; un robot est posé d'office dans le
Commandement. 4) La barre de l'Entrepôt ne montre que les objets utilisables dans le bâtiment ouvert, sans compte, sans tonnage, sans
filtre (remplace D403 sur ce point). 5) **Minimap / visiophone** qui reste en place d'une page à l'autre, où parlent l'IA et les
compagnies ; **notifications** à droite avec décompte. 6) Ventes et achats **livrés par cargo** avec délai, course et taxe de 20 % ;
les **Quais** fixent le nombre de commandes en cours (3 au départ) et la taille des vaisseaux qui se posent. 7) Compagnie **Repair** qui
remonte l'état de la base ; **équipe de maintenance** de robots d'entretien dans le Commandement. 8) On ne dit plus « améliorer » mais
**retaper / remettre en état** (même mécanique de niveaux). 9) Une commande de test pour **accélérer le temps** sur la session de Jonathan (serveur de test et son compte seulement).

**D525 · 03/12/2026 · Début de partie : dix précisions de Jonathan** (liste dans docs/SCENARIO-DEBUT.md, « Précisions »). L'essentiel :
Commandement et Centrale à l'arrêt au départ ; l'IA est l'IA personnelle du joueur ; le CPU limite les robots (1 CPU par robot au
travail) ; robots d'entretien = robots très faibles du tutoriel, pas des ROBX, qui disparaissent ensuite ; cargo instantané pendant la
prise en main puis 1 à 2 min selon la distance, pour les ventes comme pour les achats ; contrat Sellr = abonnement sans frais de course ;
taxe de 20 % sur toutes les ventes ; départ à 0 TX, 300 de minerai brut, un peu de charbon, 3 robots d'entretien ; commande de test =
vitesse du temps ×1, ×5, ×10.

**D526 · 04/12/2026 · Retour de Jonathan : Entrepôt en quantité, état de la base, ordre des barres.**
1) **L'Entrepôt compte en quantité, plus en tonnes** (exemple : 1 000 de stockage), plus simple pour le joueur (remplace l'« Entrepôt
au poids » de D313). Il **peut déborder**, ce qui **fait chuter fortement son état**. *À coder dans le moteur.*
2) **L'état de la base vient de l'état de tous ses bâtiments.** Laisser un bâtiment sous 100 % ne doit jamais être un bon calcul : la
pénalité doit être nette, et dure quand l'état descend très bas. *À chiffrer avec le Gameplay puis à coder.*
3) Dans un bâtiment, la **barre d'état passe au-dessus** de la barre de remplissage ; dans l'Entrepôt, le **remplissage se lit sous le
titre « Inventaire »** ; la page Entrepôt garde ses filtres. *Fait le 04/12, avec des tuiles plus grandes.*
4) **Icônes** pour les bâtiments et les objets utilisés : Jonathan veut des **images d'illustration provisoires dès maintenant** ; il mettra les siennes à la toute fin du développement (04/12). Fait le 04/12 avec les images déjà dans le projet : 12 bâtiments sur 14 (vignette dans le sélecteur), et pompes, chaudières, turbines, ROBX dans l'inventaire. Puis, avec son accord, 16 photos libres de droits téléchargées sur Wikimedia Commons (sources et licences dans docs/IMAGES.md) : Fusionneur, Recycleur et 14 objets. Restent au trait : scories, carburant, Régulateur, Refroidisseur (pas de photo convenable trouvée).

**D527 · 04/12/2026 · Visiophone et premières étapes du début scénarisé : codés.** Jonathan a demandé d'ajouter le visiophone (« indispensable »)
et de poursuivre en autonomie. Fait et joué en local avec un compte neuf :
1) **Visiophone / minimap** dans le cadre du jeu (colonne de droite sur PC, bande au-dessus de la barre du bas sur téléphone) : il ne se
recharge pas d'une page à l'autre. En veille : plan de la base. En appel : l'IA du joueur ou Sellr, répliques une à une, puis l'objectif en
cours et un lien « Passer la prise en main » (D525).
2) **Arrivée scénarisée** (`donnees/depart.toml`, section `[arrivee]`) : 0 TX, 300 de minerai brut, 400 kg de charbon, 2 ROBX dans
l'Entrepôt ; seuls Commandement, Centrale et Entrepôt sont connectés ; l'IA occupe le Commandement ; la Centrale est à l'arrêt.
3) **Trois étapes** validées par le serveur : verser le charbon dans la Centrale → vendre le minerai à Sellr (seule compagnie ouverte,
quantité pré-remplie avec tout le stock) → poser les robots dans la Foreuse, qui se reconnecte. Ensuite tous les bâtiments se reconnectent.
Un bâtiment non reconnecté est caché, ne consomme rien et ne produit rien.
4) **Plus de GPU** : un robot au travail occupe 1 CPU ; les baies de calcul ne servent plus et ne s'affichent plus.
Choix provisoires du Code : a) 2 ROBX Gen I au lieu des 3 « robots d'entretien » (objet à créer) ; b) la vente reste payée tout de suite :
cargo, course, taxe de 20 %, Quais, Repair, équipe de maintenance et la suite du scénario ne sont pas codés ; c) la ligne d'origine de la
Centrale tourne sans brûler le charbon versé (règle D317 inchangée) ; d) les comptes créés avant gardent leur base et sont « prise en main
finie » ; e) la vitesse du temps ×1 / ×5 / ×10 n'est pas codée.

**D528 · 04/12/2026 · Bouton « Recommencer à zéro » pendant le développement** (demande de Jonathan, pour tester toujours avec le même
compte). Dans le menu du compte (l'avatar en haut à droite), en deux clics : la base repart de l'arrivée scénarisée, le compte et le pseudo
sont gardés. Le bouton et l'adresse du serveur (`/api/base/recommencer`) n'existent **pas en production** (`ENVIRONNEMENT=prod`) : à
retirer ou à garder pour les seuls administrateurs à l'ouverture.

**D529 · 04/12/2026 · Prise en main refaite sur le déroulé de Jonathan (Hexatag, 10 étapes)** : le joueur arrive avec son seul
**Hexatag** ; il transfère son IA dans le Commandement, rallume la Centrale (zone Stockage, bouton Allumer), ouvre l'Entrepôt « non
répertorié », vend son minerai à Sellr (offre détaillée dans le visiophone : taxe 20 %, course du cargo), suit le cargo (décompte sous le
visiophone, ligne dans le Canal Radio), relance la Foreuse et y assigne les robots d'entretien. Chaque réplique porte un numéro (E1M3).
Les ventes partent désormais **par cargo** et sont payées à l'arrivée (3 commandes à la fois). Détail et choix provisoires :
docs/SCENARIO-DEBUT.md. Compte d'essai local renommé **Leonessa**.

**D530 · 04/12/2026 · Prise en main, deuxième version de Jonathan (18 étapes)** : après la Centrale, le joueur réactive le **Quai**
(1 commande à la fois, +1 par niveau), puis Entrepôt, vente à Sellr, **pilote de Sellr** qui rabote le prix, commande à **Repair**
(80 TX, base remontée à 75 %), Foreuse et robots d'entretien, **équipe de maintenance** dans le Commandement (+2 points d'état par heure
et par robot), deuxième vente, **retaper** (niveau 1 gratuit pendant la prise en main), **charge de la Centrale**, **Spatioport**. La base
arrive à 1 % d'état ; la pénalité d'état ne s'applique qu'après le chapitre. Détail et choix provisoires : docs/SCENARIO-DEBUT.md.

**D531 · 04/12/2026 · Prise en main, troisième révision de Jonathan (mise en scène)** : les répliques **s'enchaînent quand le joueur
fait le geste** ; un bâtiment, le bouton MÉTRO et le Canal Radio **n'apparaissent qu'au message qui les annonce** ; **tout s'ouvre dans
le visiophone** (offres, Retaper, fiches) ; les boutons Allumer / Rebrancher / Réactiver / Relancer / Activer sont **à la place de
Retaper**, en bas à droite de la bannière ; écran **gris** jusqu'à l'allumage de la Centrale ; nouvelle étape « rebrancher le
Commandement » ; **plus d'état par bâtiment** pendant le chapitre mais des **dégâts généraux de la base** (99 %), que Repair (au point,
1,12 TX) puis l'équipe de maintenance (3 robots retirés de la Foreuse, bouton « Réparer la base ») font baisser ; vaisseaux **sans délai
réel** (« en cours… », arrivée dictée par le scénario) ; charge de la Centrale à 50 %, un seul cran vers 75 %. 21 étapes. Détail et
choix provisoires : docs/SCENARIO-DEBUT.md.

**D532 · 04/12/2026 · Prise en main : finitions après relecture** : variantes de répliques **pour téléphone** ; l'IA **explique les
chiffres de la barre du haut** (Watt, Dégâts, TX), qui clignotent quand elle en parle ; pilote de Sellr ramené à 3 répliques ;
**deuxième vente** accompagnée (Sellr confirme, le pilote paie, l'IA annonce le minerai retrouvé) ; « Passer la prise en main » demande
**confirmation** ; le visiophone **reprend où on en était** après un rechargement ; **plus de recharge** après Retaper pendant le
chapitre ; le retrait des robots de la Foreuse est mieux justifié (E13M2). Joué en entier sur PC et sur téléphone. La fin du chapitre
n'est pas retouchée : une suite est prévue. Détail : docs/SCENARIO-DEBUT.md.

**D533 · 04/12/2026 · Prise en main, quatrième série de retouches de Jonathan** : **cadre jaune** autour du chiffre dont parle l'IA ;
bouton **Suite qui clignote** ; « Passer » seulement à la première réplique ; **effet de glitch** sur les communications ; enseignes
Sellr / Repair qui clignotent vraiment ; robots d'entretien posés **par leur fiche dans le visiophone** (emplacements visibles sur la
page Foreuse, un seul objet « ×3 » dans la barre rapide) ; nouvelle étape **« vider le stockage de la Foreuse vers l'Entrepôt »**
(c'est le minerai de la deuxième vente) ; affectation à la maintenance **depuis la barre rapide de l'Entrepôt**, sur la page du
Commandement ; chemin de **Retaper** indiqué pas à pas (BASE, Foreuse, Retaper). 22 étapes. Le stockage de la Foreuse n'existe pour
l'instant que dans la prise en main (règle générale à décider). Détail : docs/SCENARIO-DEBUT.md.

**D534 · 04/12/2026 · Retours de Jonathan après essai sur téléphone** : fait — la ligne des cargos a sa propre rangée sous la
réplique dans le visiophone du téléphone (elle écrasait le texte) ; à la deuxième vente, plus de pilote : l'IA signale seulement les
60 TX reçus ; **la barre des vues appartient au lieu choisi dans la colonne du joueur** (Base, Métropole, Capitale ont chacune leurs
vues : en cliquant sur MÉTRO on est dans la vue Composant de la Métropole). À faire (prochaine session) : la charge de la Centrale doit
**montrer la consommation qui augmente et demander une validation** ; le Spatioport doit avoir un **stockage réservé aux vaisseaux**,
dont les emplacements augmentent **tous les 10 niveaux**.

**D535 · 04/12/2026 · Charge de la Centrale : avant / après, puis validation** : dans la prise en main (étape 20), **+** ouvre dans le
visiophone un tableau avant / après (charge, énergie, combustible brûlé, autonomie) ; rien ne change avant **Valider**.
**Règle modifiée (PROVISOIRE, précise D317)** : la chaudière d'origine ne brûlait rien, la consommation affichée restait donc à 0. Elle
brûle maintenant **un dixième du combustible normal quand il y en a** (400 kg de charbon : 5 jours à 50 %, 3 jours à 75 %). **Sans
combustible elle continue de tourner** comme avant : la base n'est jamais bloquée. Chiffre : `donnees/centrale.toml`,
`origine_combustible_facteur`. Reste à décider : ce qui se passe quand le stock est vide (Q-K8).

**D536 · 04/12/2026 · Spatioport : un hangar réservé aux vaisseaux** (demande de Jonathan, D534) : **2 emplacements au départ, +1 tous les
10 niveaux** (remplace « +1 tous les 5 niveaux » de la BIBLE §5.4). Un vaisseau va toujours au hangar, jamais à l'Entrepôt ; hangar
plein = achat refusé ; on ne rétrograde pas le Spatioport si ses emplacements sont occupés. Premier vaisseau du catalogue : le **Buggy**.
Aucun moyen d'en obtenir un pour l'instant : le hangar reste vide jusqu'à la suite du scénario (Q-K9).
Chiffres : `donnees/production.toml`, `[spatioport]`.

**D537 · 04/12/2026 · Vaisseaux actifs, flottes, lignes de la Centrale** (demande de Jonathan, corrige D536) :
**Spatioport** — une flotte ne se forme qu'avec des unités **actives** ; un vaisseau est actif quand il est rangé au Spatioport,
**désactivé** quand il est à l'Entrepôt (il y occupe son poids). Le Spatioport fixe aussi le **nombre de flottes** : 2, +1 tous les
10 niveaux. Un vaisseau acheté arrive à l'Entrepôt. **Avant-poste** (résumé de la base) : plus d'accès rapide à l'inventaire.
**Centrale** — chaque ligne est **rabattable** et affiche sa **performance** (capacité du plus faible ÷ capacité du plus fort) et ce qui
la bride ; chaque case se sélectionne pour poser, remplacer ou retirer, avec une **comparaison avant / après** ; chaque changement
occupe la ligne pendant un **délai d'installation** (60 s, PROVISOIRE, Q-K10 ; la ligne continue de tourner). **Combustibles** : ordre de
priorité **par ligne**, ou **réglages généraux** pour les lignes qui n'ont pas le leur ; tout se règle dans le visiophone.
Chiffres : `donnees/production.toml` `[spatioport]`, `donnees/centrale.toml` `installation_s`.

**D538 · 04/12/2026 · Prise en main : on ne peut plus la casser, quantités au choix, réglages généraux** (demande de Jonathan) :
**Couleurs** — le **jaune qui clignote est réservé à ce que la prise en main demande de cliquer** ; le suivi des cargos passe en bleu, en
plus doux. **Foreuse** — 3 places au niveau 0 (6 dès le niveau 1). **Quantités** — poser, ranger et affecter à la maintenance se font en
un clic, avec − / + à droite du bouton ; tout passe ou rien. **Clics en avance** — une action est refusée tant que l'IA n'a pas fini de
parler, une page ouverte trop tôt ne saute aucun message, et le serveur n'accepte que les gestes attendus (les robots ne peuvent plus
retourner à la Foreuse à l'étape de la maintenance). **Entrepôt** — un objet épuisé n'a plus d'image ; trait de scan sur les objets non
répertoriés. **Centrale** — le joueur découvre la Salle des machines à l'étape de la charge ; ses « Réglages généraux » ouvrent la
**puissance générale** dans le visiophone, ceux du groupe Combustible l'**ordre de priorité** ; ces deux menus n'ont pas de lien vers la
Métropole. Choix provisoire : pendant la prise en main, la charge se règle librement au-dessus de l'actuelle, jusqu'à 100 %.
Chiffre : `donnees/production.toml`, `places_niveau_0`.

**D539 · 04/12/2026 · Trois Métropoles, Métropole favorite, IA Opératrice à 9 CPU** (demande de Jonathan) :
**Métropoles** — chacune a sa **compagnie d'achat de minerai**, son **cours**, son **trajet** et le prix de sa course. La première vente se
fait à la **plus éloignée** (la seule que l'IA connaisse), pour ne pas gâcher la relation avec Sellr ; la deuxième à la **plus proche**,
que l'IA découvre en actualisant ses données. Sellr y est amical, **offre la course** et invite à prendre un contrat (pas encore codé).
**Liste des Métropoles** — souris posée 1 s sur MÉTRO (flèche sur téléphone) ; un **cœur** en haut à droite de chaque case choisit celle
qui s'ouvre d'un clic. **Opérateur** — le Commandement montre l'IA et ses **9 CPU** ; elle n'occupe plus de place du personnel. Les bases
existantes sont converties d'elles-mêmes. **Foreuse** — son stockage se remplit à l'écran et n'est plein qu'à l'alerte. **Cadres jaunes** —
ils étaient coupés par la forme des boutons du haut sur PC : corrigé (Watt, TX, Dégâts). **Objets non répertoriés** — image de bruit qui
saute, à la place du trait de scan (remplace D538). Provisoire (Q-K12) : noms, cours et trajets ; les autres enseignes sont partout.
Chiffres : `donnees/metropole.toml` `[[ville]]`, `donnees/production.toml` `ia_cpu`.

**D540 · 04/12/2026 · Pas de surcadence pendant le tuto, dossier militaire codé, Capitale retirée** (demande de Jonathan) :
**Puissance** — tant que la prise en main n'est pas finie (chapitre libre compris), le curseur s'arrête à **100 %** ; le serveur refuse au-delà.
**Watt** — encadré en jaune à E17M1, vérifié sur PC et téléphone.
**Capitale** — bouton et page retirés tant qu'elle ne sert à rien ; les anciennes adresses mènent au dossier.
**Dossier militaire** (D84 à D91) — codé, ouvert par l'avatar → « Mon dossier », dès la fin du premier chapitre : identité, 01 Parcours,
02 Faits d'armes, 03 Badges, **04 Classement des colons**. Matricule = ordre d'arrivée. Provisoire (Q-K14) : capacités, ordres,
affectations, ligue, grade et portrait attendent leurs règles ; la page d'arrivée reste la Base.

**D541 · 04/12/2026 · Suite de la prise en main : annonces de missions, vue Planète, point de reprise** (demande de Jonathan) :
**Puissance** — l'IA demande « beaucoup, beaucoup plus de puissance » ; le stock de combustible ne tiendra que quelques jours.
**Missions** — certaines Métropoles publient des annonces, de tout niveau, **au premier qui accomplit la mission**, chez **Preum's** (nom
provisoire). Le détail s'ouvre dans le visiophone ; une mission suivie est marquée sur la carte. L'accomplir n'est pas encore codé.
**Vue Planète** — codée avec la carte v3 de Teide (été, sans marée) : bords reliés, zooms K / K4 / K42, coordonnées, filtres, légende, fiche
du lieu cliqué. L'IA présente l'interface puis fait apparaître les éléments un à un : base, Métropoles, Capitale, Superviseurs, Essaim,
mission. Retouches de Jonathan (04/12, soir) : la carte prend **toute la largeur**, le visiophone et les boutons des vues sont posés dessus, **sans colonne teintée** ; elle reste **bloquée en K**
jusqu'à ce que l'IA parle du zoom ; pour l'Essaim, la carte zoome sur son **plus grand nid**. Le chapitre libre passe de l'étape 22 à l'étape **25** ; les parties arrêtées à 22 continuent d'elles-mêmes.
**Point de reprise** — menu du compte, « Reprendre à la moitié du tuto » (outil de test, absent en production) : juste avant la Centrale.
Provisoire (Q-K15). Chiffres : `donnees/missions.toml`, `donnees/carte.toml`.

**D542 · 04/12/2026 · Prise en main améliorée** (demande ouverte de Jonathan, « essaye d'améliorer le tuto » ; choix provisoires du Code) :
**Se repérer** — le visiophone montre l'avancement en **6 chapitres** ; une flèche **‹** relit les messages précédents.
**Voir** — ce qu'il faut cliquer vient de lui-même à l'écran, même sur un petit portable ; un seul élément clignote à la fois (le reste est
seulement encadré). La légende se replie quand il faut cliquer sur la mission.
**Carte** — le joueur la fait glisser pour de vrai avant la suite.
**Textes** — messages longs coupés en deux (E13M3B, E17M1B) ; E3M6 est fondu dans E3M5 ; les autres numéros ne changent pas.

**D543 · 04/12/2026 · Une histoire pour la prise en main** (demande de Jonathan : « côté narratif c'est bas de gamme », il manquait le contexte
de l'arrivée) : le joueur sort de prison et occupe une colonie abandonnée au lieu de finir sa peine (programme **Seconde Chance**) ; il doit
passer sous **30 % de dégâts** avant la ronde du **commandant Varek**. Son IA s'appelle **Rixe**. Deux mystères portent la suite : l'Essaim
n'a pas fait de nid ici, et un hangar est verrouillé de l'intérieur. Les 25 étapes, les gestes et les chiffres ne changent pas ; 12 répliques
ajoutées (E0M1 à E0M5, E1M3B, E13M1B, E14M0, E14M0B, E16M1B, E18M1B, E21M2), les autres gardent leur numéro.
« Passer la prise en main » est proposé pendant toute l'arrivée. Provisoire (Q-K16). Détail : docs/HISTOIRE.md.

**D544 · 04/12/2026 · Première flotte, première mission, défense et raffinage** (scénario de Jonathan ; chiffres provisoires du Code). La
prise en main passe à **42 étapes** et 9 chapitres. Après la carte :
**Spatioport** — rallumé pour trouver un véhicule : un Buggy (500 kg de soute). Il n'est plus rallumé avant la carte.
**Flottes** — les emplacements FLOTTE 1, FLOTTE 2… sont dans la colonne du joueur ; chacun a sa page (véhicule, trajet, soute). On y choisit un
véhicule actif du Spatioport.
**Déplacements** — clic sur un lieu de la carte : le meilleur trajet est calculé et dessiné, avec sa durée. Eau profonde interdite, terrain lent
2,5 fois plus long (grille officielle de Teide). La marée est montrée par l'IA ; elle ne change pas encore les trajets.
**Mission** — charger sur place, livrer en ville : prime versée, charbon rangé à la Centrale. Missions de niveau 1 seulement, en attendant les combats.
**Horde** — elle barre la route vers Port-Sélène : s'arrêter, puis la contourner. Le trajet calculé passe au large. Le Buggy ne peut pas l'atteindre.
**Carburant** — un combustible acheté se fait livrer (+15 TX), sauf si une flotte est en ville : elle l'emporte.
**Défense** — Périmètre rebranché, 3 tourelles à poser ; la horde s'en va. Elles ne tirent pas encore (pas de combats).
**Raffinerie** — le joueur la charge (ou réglage automatique) : 40 % ferrite, 25 % cuprite, 10 % **téidite** (minerai propre à Teide), 25 %
scories. Traiter les déchets est la suite du scénario.
Provisoire (Q-K17). Chiffres : `donnees/flottes.toml`, `metropole.toml`, `production.toml`.

**D545 · 04/12/2026 · Le Buggy se remonte, un véhicule est fait d'équipements** (demande de Jonathan ; chiffres provisoires du Code, Q-K18) :
- **L'histoire de D543 est retirée** (prison, Varek, Rixe) : ce n'est pas la direction voulue. Les anciens textes sont revenus mot pour mot.
- Le Spatioport abrite la **carcasse** d'un Buggy : poste de commandement et soute seulement. Le joueur la met dans la flotte 1 (la flotte
  prend le nom de son véhicule), charge le générateur et la propulsion depuis l'Entrepôt, **au Quai**, puis les installe d'un clic.
- **Équipement** = le « bâtiment » d'un véhicule. Le niveau du véhicule est la somme de ses équipements, soute comprise. Barres : énergie,
  CPU, soute ; capacité, dégâts. Tout se démonte, sauf la soute. Incomplet, un véhicule ne part pas.
- **Flottes** : plusieurs véhicules à la fois. Pas de mélange terre et air, sauf véhicules terrestres dans la soute d'un transporteur aérien.
- **Tourelles et Raffinerie** : le joueur prend l'objet dans l'Entrepôt et le met dans le bâtiment. Plus aucun chargement automatique.
- **Carte** : l'IA emmène le joueur sur les trois Métropoles, montre le grand nid en K4 puis en K42, et fait aller et venir la marée.
- L'icône de la vue à ouvrir devient jaune, avec son nom en grand à côté.

**D546 · 05/12/2026 · Chaque bâtiment et chaque équipement a son stockage** (demande de Jonathan ; chiffres provisoires du Code, Q-K19) :
- **Stockage** dans chaque bâtiment de la base et chaque équipement de véhicule, avec une barre de remplissage (en %, et en kg). Sans
  stockage : le Quai et le Spatioport. On n'y range que ce qui sert au bâtiment ou à l'équipement ; l'Entrepôt (et plus tard la soute)
  prend tout. Ce qu'on y range « rapporte » : il fait marcher le bâtiment ou l'équipement.
- **Poste de commandement** (base et véhicule) : humains, androïdes, IA → CPU. Le Buggy a une **IA de bord** (6 CPU).
- **Générateur** du véhicule : **cellules d'énergie** (6 MW chacune). **Turbine** (ex-propulsion) : **moteur Z8**, qui soulève 3 t.
  **Poste de combat** : tourelles → puissance (il ne s'obtient pas encore).
- **Masse** : carcasse + équipements + leur contenu + soute. Une flotte plus lourde que ce que ses turbines soulèvent ne part pas.
  Buggy complet : 1,8 t pour 3 t.
- **Atelier → Chantier** : chaque niveau raccourcit de 1 % les améliorations de la base (50 % au plus). Ses outils de fabrication
  viendront plus tard. Entrepôt : sa capacité grandit déjà avec son niveau.
- Prise en main : le joueur charge au Quai le générateur, la turbine, deux cellules et un moteur Z8, puis les installe d'un clic.

**D547 · 05/12/2026 · La flotte d'abord, puis ses véhicules ; barre du navigateur** (demande de Jonathan ; choix provisoires du Code, Q-K20) :
- **Page Flotte = résumé** : tous les véhicules de la flotte (masse, soute, vitesse du plus lent, route, fiches). Un clic sur un véhicule
  ouvre **sa vue Composant** (adresse `/flotte/N/V`) pour changer ses équipements ; un bandeau ramène à la flotte.
- **Un véhicule seul n'a pas de vue Planète** : c'est la flotte qui va sur la carte, se déplace et agit.
- **Poste de commandement → Navigation** (dans le véhicule). Une Navigation vide fournit 0 CPU, et le dit.
- **Zone de stockage visible dans chaque bâtiment** (sauf l'Entrepôt) et chaque équipement : petite, toujours de la même taille,
  6 cases ; une case vide montre qu'on peut encore y ranger quelque chose.
- **Équipements et soute des véhicules améliorables** : 120 TX × 1,6 par niveau ; stockage et soute +12 % par niveau ; niveau 10 au
  plus. À la base, flotte arrêtée, en jeu libre. Le niveau reste à l'emplacement si on démonte l'équipement.
- Plus de « TX insuffisants » sous les boutons Retaper (le prix reste, en couleur d'avertissement).
- Lien de retour du bâtiment : « Avant-poste » (sans le nom ni l'état).
- **Barre du navigateur dans le haut** (maquette TopBar) : adresse du lieu (cliquer pour en taper une : « sellr », « flotte 1 »…),
  étoile des favoris, bascule adresse / ressources, Extensions (bientôt), menu Favoris. Sur PC seulement (la maquette téléphone n'en a
  pas), et **pas pendant la prise en main**. Les favoris restent dans le navigateur du joueur.
- **La Capitale est une base** : celle de l'Imperium (compris comme un type de base, comme l'Avant-poste pour le joueur).
- Prise en main : FLOTTE 1 ouvre le résumé, puis le joueur entre dans le Buggy ; il revient au résumé de la flotte avant la carte.

**D548 · 05/12/2026 · Visiophone en trois zones, Centre d'exploitation minière et ses lignes** (demande de Jonathan ; choix provisoires du Code, Q-K21) :
- **Horde sauvage** : sur la carte, une icône de bête de l'Essaim (carapace, pattes, mandibules), plus le losange des ruches.
- **Téléphone** : « À faire » se replie en une ligne (le choix est gardé dans le navigateur).
- **Total → LePlein** (nom affiché ; l'identifiant interne reste `total`).
- **Haut de l'écran** : plus de pastille « Essai local » (elle reste dans le menu du compte) ; le pseudo est au-dessus de Favoris ; un
  avatar de colon (casque à visière, dessiné pour le jeu) remplace l'initiale.
- **Tous les boutons ouvrent leur fiche dans le visiophone**, en trois zones : **Description**, **Informations**, **Actions**. Le prix
  et la durée ne sont plus sous le bouton Retaper ; Rétrograder passe dans la fiche. Même logique pour « Améliorer » des véhicules :
  la fiche montre niveau, stockage avant → après, prix, et les boutons Améliorer / Démonter. Fiches en trois zones : objet, place
  libre, objets posés, outil, combustible, vaisseau, travaux, équipement de véhicule. Restent à passer au même modèle : les cases et
  les réglages de la Centrale.
- **En-tête des bâtiments** : plus de jeton « Bâtiment 100 % » (l'état est dans la barre juste dessous), une seule phrase d'état,
  sous le grand chiffre ce qu'il mesure (Extraction, Production) ; un seul bouton (Retaper).
- **Les unités au travail ne comptent pas dans le stockage** : robots du Centre minier, personnel, IA et baies du Commandement,
  tourelles du Périmètre. Le stockage garde seulement ce qui est entreposé (minerai sorti, minerai à raffiner, combustibles).
- **Foreuse → Centre d'exploitation minière** (nom affiché ; l'identifiant reste `foreuse`).
- **Lignes d'exploitation** : une ligne par case de robots (1 au départ, une de plus aux niveaux 3, 6, 9…). Chaque ligne choisit son
  **entrée** (sous-sol de Teide ; mine de fer, de cuivre, gisement de téidite : fermées tant que leur gisement n'est pas trouvé sur la
  carte) et reçoit ses **équipements** (les robots, 6 par ligne, posés dans l'ordre des lignes). Sortie : l'objet de la source.

**D549 · 05/12/2026 · Roches brutes, sous-sol, Raffinerie à lignes, wiki technique** (demande de Jonathan ; choix provisoires du Code, Q-K22) :
- **21 roches brutes** (matières non transformées) : 11 **monominérales** (RB01 Hématite → fer … RB11 Kimberlite → diamants) et 10
  **polymétalliques** (RM01 Minerai sulfuré polymétallique → cuivre, or, platine … RM10 Minerai sulfuré aurifère → or, cuivre), selon
  le tableau de Jonathan. Nouveaux minerais : uranium, or, platine, aluminium, titane, lithium, terres rares, diamants. Fer = ferrite,
  cuivre = cuprite (noms déjà en jeu). Données dans `donnees/roches.toml`.
- **Centre d'exploitation minière** : chaque ligne puise dans le **sous-sol** (tout le monde l'a) ou dans un **gisement** que la base
  possède (une roche précise). Le sous-sol donne au hasard un mélange de roches mono et polymétalliques ; comme la production se
  calcule en débits, ce hasard est représenté par des parts fixes (hématite 20 %, chalcopyrite 15 %…, kimberlite 1 %). Pendant la
  prise en main, le sous-sol donne encore le minerai brut du tuto.
- **Raffinerie** : plusieurs lignes (1, puis une de plus tous les 3 niveaux). Chaque ligne choisit son entrée (une roche de l'Entrepôt,
  le minerai brut chargé, ou à l'arrêt) et sort des minerais, des **scories** (déchets) et des **pertes**.
- **Équilibrage** : une roche mixte vaut entre 0,8 et 1,15 fois la moyenne des roches simples de ses minerais (vérifié par un test du
  moteur ; aujourd'hui de 0,86 à 1,12). Le sous-sol vaut 0,98 TX par kg une fois raffiné (1,2 avec l'ancien minerai brut).
- **Wiki technique (admin)** : page `/wiki` (lien dans le menu du compte), générée depuis les données du jeu : bâtiments, objets,
  roches, mine, transformations, véhicules, métropoles, missions, refus. Elle suit le jeu toute seule ; cachée en production.
- **Retaper** passe à droite de l'en-tête des bâtiments.

**D550 · 05/12/2026 · Avatar illustré, items qui « appellent » dans le visiophone, tailles d'items, Quai, pages bâtiment** (demande de Jonathan ; choix provisoires du Code, Q-K23) :
- **Avatar** : un portrait illustré (portraits d'équipage provisoires, docs/IMAGES.md), le même dans le haut de l'écran et dans le
  dossier. Cliquer le portrait ouvre le dossier ; la petite flèche à côté ouvre le menu du compte.
- **Visiophone** : cliquer un item ou un bouton (objet, robot, case, Retaper, équipement de véhicule, offre de rachat…) fait
  « appeler » cet item : son illustration remplace le plan de la base sur l'écran, avec l'effet de parasites, son nom et ce qu'il
  est ; le visiophone passe « En ligne ». La fiche, dessous, garde Description, Informations et Actions (l'image n'y est plus en
  double). Sur téléphone, le nom s'écrit à côté de l'image.
- **Une seule taille d'item** : la tuile (image, nom, quantité) fait 72 px sur PC et 64 px sur téléphone, partout (barre
  d'inventaire et Entrepôt) ; la vignette (image à côté d'un texte) fait 48 px (44 sur téléphone) : cases des bâtiments, lignes de
  la mine, Raffinerie, Quai, stockage, soute des véhicules.
- **Quai** : le chargement utilise le même réglage que « Ranger dans l'Entrepôt » : − quantité + et **Tout** (de 100 en 100 pour ce
  qui se compte en kg). « Tout » est ajouté partout où ce réglage sert (ranger, poser).
- **Pages bâtiment, après audit** (constat : tout à plat, même couleur, des doublons, des phrases fausses en jeu libre) : la même page
  sur PC et téléphone, en quatre parties encadrées, chacune à sa couleur : **État** (bleu : état, activité, énergie, statut, ce qui
  freine), **Fonctionnement** (couleur du bâtiment : son rôle et tout ce qu'on y règle), **Stockage** (violet), **Fiche technique**
  (gris, repliée comme un menu : capacité, énergie au niveau suivant, CPU). Retirés : le second schéma entrées → sorties de la mine
  et de la Raffinerie (les lignes le montrent déjà), le titre « Stockage » en double, le frein répété sous la bannière ; rôles de la
  mine et de la Raffinerie corrigés (roches brutes).

**D551 · 05/12/2026 · Pages bâtiment : audit et autocritique de D550** (demande de Jonathan ; choix provisoires du Code, Q-K23) :
- **Couleurs fixes par partie** (avant : Fonctionnement prenait la couleur du bâtiment, si bien qu'au Commandement État et
  Fonctionnement étaient du même bleu, et au Spatioport du même vert) : **État** prend la couleur de la santé (vert, orange, rouge),
  **Fonctionnement** est toujours bleu, **Stockage** violet, **Fiche technique** gris.
- **Statut juste** : une machine qui ne produit rien affiche « À l'arrêt » (avant : « En service » pour une mine sans robot). Le
  statut passe dans le titre de la partie État ; la tuile Statut disparaît (3 jauges au lieu de 4, moins haut sur téléphone).
- **Moins de doublons** : le poids du stockage passe dans le titre de la partie (plus de jauge et de poids répétés dessous) ; les
  intros des lignes de la mine et de la Raffinerie ne répètent plus le rôle du bâtiment ; la phrase de la Raffinerie dit « Raffine
  les roches brutes » (avant : « Trie le minerai brut ») ; le message de blocage n'est plus répété sous la bannière.
- **Sous-parties au même style** : Opérateur, Personnel, Équipe de maintenance, Lignes, Hangar, Chargement… ont le même titre,
  sans cadre en plus, séparées par un trait (avant : certaines encadrées, d'autres non, titres de tailles et couleurs différentes).
- **Entrepôt** : plus de partie Fonctionnement vide (une seule phrase) ; son rôle passe en tête du Contenu.
- **Corrigés** : un trou de 200 px sous le stockage ; intitulés des jauges coupés sur téléphone.

**D552 · 05/12/2026 · Les déchets : Recycleur, ferraille, étapes 44 à 47 de la prise en main** (« poursuis le gameplay » ;
choix provisoires du Code, Q-K24) :
- **Recycleur** : il broie les **scories** (déchets de la Raffinerie). Il traite d'abord celles qu'on lui donne (elles passent dans
  son stockage), puis, s'il est **en automatique**, il se sert lui-même dans l'Entrepôt. Chaque kg broyé rend **10 % de ferraille**
  (nouvel objet, en vrac) ; le reste part en poussière. Sellr rachète la ferraille **0,6 TX/kg**. Débit inchangé : 500 kg/h au
  niveau 1, +20 % par niveau.
- **Prise en main, chapitre des déchets** (à la place de l'ancien jeu libre de l'étape 44) : l'IA montre les minerais raffinés et
  annonce le problème des scories (E39) ; le joueur relance le Recycleur (44), y met les scories depuis la barre rapide (45, E40), le
  passe en automatique (46, E41) ; l'IA lui laisse la main (47, E42). E39M2 retouchée, E39M3 et E40 à E42 écrites par le Code : **à
  relire par Jonathan**.
- Le Recycleur se règle donc à la main pendant la prise en main ; les bases d'avant gardent leur Recycleur automatique (c'était son
  seul mode). Sauvegardes migrées (version 7).
- **Corrigés après l'essai** : page du Recycleur vide pendant la prise en main (ni réglage, ni barre rapide) ; sorties affichées
  « Évacué hors de la base » ; « passe-le en automatique » écrit alors qu'il l'était déjà ; scories décrites « Se vend ».

**D553 · 05/12/2026 · Les achats arrivent par cargo** (en attente depuis D520 ; choix provisoires du Code, Q-K7) :
- Un achat à la Métropole est **payé à la commande** et arrive par **cargo**, avec le même délai qu'une vente (Port-Sélène 1 min 30,
  Hautbourg 5 min, Val-Nadir 8 min), depuis la Métropole favorite (ou celle où l'on achète). Il occupe un **Quai** pendant le
  trajet (sinon « Quais occupés ») et sa place est gardée à l'Entrepôt (sinon « Entrepôt plein »). Le Canal Radio annonce la livraison.
- Les **combustibles** achetés (charbon…) vont droit dans la **Centrale** tant qu'elle a de la place, le reste à l'Entrepôt ; la
  livraison (15 TX, D544) reste due. Une flotte arrêtée à la Métropole achète toujours sur place, sans cargo.
- La Métropole compte aussi ce que la Centrale contient (« Tu en as … dans la Centrale ») : avant, on lisait « 0 kg » juste après
  avoir acheté du charbon.

**D554 · 05/12/2026 · Contrat avec un acheteur** (Q-K13 laissait le contrat de Sellr « pour plus tard » ; choix provisoires du Code) :
- Chaque acheteur propose un **contrat** : Sellr 150 TX, OreBay 190 TX, CashCaillou 225 TX, pour **7 jours**. Pendant le contrat, ses
  cargos **ne font pas payer la course** (20 à 30 TX par vente) ; la taxe de l'Imperium reste due. **Prolonger** ajoute 7 jours à la
  fin du contrat en cours.
- Dans la Métropole : bouton **Souscrire**, puis « encore 7 j 0 h » et **Prolonger** ; la vente indique « course offerte ».
- Rentable à partir de 8 ventes par semaine chez le même acheteur.

**D555 · 05/12/2026 · Gisements à prospecter sur la carte** (relier à la carte les gisements de D549 ; **provisoire, Q-K25** : la
conversation Cartes propose un autre modèle, D276 à D278 et docs/GISEMENTS.md, pas encore validé) :
- **12 gisements** à ciel ouvert sur la carte de Teide, un par roche : charbon brut, chalcopyrite, hématite, bauxite, ilménite,
  spodumène, minerai aurifère, monazite, minerai de terres rares complexe, kimberlite, minerai platinifère, uraninite. Placés à la
  main, sur un terrain praticable que la route atteint depuis la base (vérifié par un test) : roches courantes près, rares loin, de
  11 à 82 min de Buggy. Données dans `donnees/carte.toml`.
- **Prospecter** (nouvel ordre de flotte) : une flotte arrêtée sur un gisement le prospecte ; la roche devient un gisement de la
  base, et une ligne du Centre d'exploitation minière peut y puiser. Gratuit, inépuisable, une fois pour toutes ; chaque joueur
  peut prospecter le même.
- **Carte** : filtre « Gisement » (après la prise en main) ; repère en forme de pierre, creuse tant qu'il est à prospecter, pleine
  quand la base l'a ; la fiche dit ce que la roche donne (minerais et parts) et « À ta base » ou « À prospecter ».
- Le wiki technique et la page de la mine le disent (« prospecte-les sur la carte avec une flotte »).

**D556 · 05/12/2026 · Vitesse du temps, pour les essais** (en attente depuis le 03/12 ; choix provisoires du Code, Q-K26) :
- Un compte autorisé fait aller le temps de **sa base** à **×1, ×5 ou ×10** (menu du compte, « Vitesse du temps ») : production,
  cargos, flottes, contrats, tout avance d'autant. L'heure du haut de l'écran l'indique (« · ×10 »).
- **Jamais en production** : en local ou sur l'adresse de test seulement, et pour les seules adresses email listées dans la variable
  `COMPTES_TEMPS` (posée dans Coolify, hors du dépôt, qui est public). Les autres bases restent à l'heure réelle.
- L'heure du jeu ne recule jamais : revenir à ×1 garde l'avance prise ; « Recommencer » garde l'horloge de la base. Chaque base a
  son horloge (migration `0003_vitesse.sql`).
- **Au passage** : sur un PC de moins de 1 340 px de large, les intitulés du menu du compte étaient cachés (corrigé) ; une nouvelle
  base s'appelle « Avant-poste d'Essai » et non plus « Avant-poste de Essai » (les bases existantes gardent leur nom).

**D557 · 05/12/2026 · Page de la Métropole refaite sur l'exemple de Jonathan** (capture envoyée le 05/12) :
- **Toute la largeur** (deuxième retour de Jonathan) : l'image de la ville fait le **fond de toute la page**, sans cadre ; le
  visiophone est posé dessus en haut à droite et l'image passe sous la colonne des vues (comme sur la carte) ; les quartiers occupent toute la largeur en dessous. **Plus de
  bouton « Base »** (sauf sur téléphone, quand la prise en main y renvoie).
- **Haut de page** : « Métropole de Teide », le nom de la ville en très grand, puis une ligne : nombre d'enseignes · livraison ~
  délai du cargo · taxe de l'Imperium. Le solde n'y est plus (il est déjà dans la barre du haut).
- **En route vers ta base** : les cargos en route (ventes, achats, Repair), le plus proche d'abord, avec la compagnie à sa couleur
  et le compte à rebours. Sur téléphone, cette liste est cachée : le visiophone du bas la montre déjà.
- **Une carte par quartier** (Quartier marchand, Zone industrielle, Promenade ; pas encore d'Arsenal, aucune enseigne n'y est) :
  image, bordure à la couleur du quartier, nom, nombre d'enseignes, devise, puis les enseignes en liens. Une enseigne pas encore
  ouverte (prise en main) est grisée avec un cadenas. Celle où l'IA envoie le joueur clignote, comme avant.
- **Conseil du quartier** (pastille en haut de l'image, D72) : « Ton acheteur : Sellr » (ou le contrat en cours), « Livré par
  cargo en 1 min 30 », « Charbon pour la Centrale » quand elle en manque, sinon le nombre de missions affichées.
- Images des quartiers **provisoires** (bannières du Quai, de la Fonderie et du Spatioport) : trois images à produire
  (IMAGES-A-PRODUIRE). La note du bas disait encore « les achats sont immédiats » : corrigée (D553).

**D558 · 05/12/2026 · Pages bâtiment aérées, sur toute la largeur (PC, jeu libre)** (capture de Jonathan, page Centrale) :
- **Décor** : l'image du bâtiment fait le fond de toute la page, assombrie, jusque sous la colonne des vues ; plus de cadre ni de
  bannière. Le visiophone reste à droite.
- **En haut** : les bâtiments rangés par famille, chaque vignette avec son niveau ; puis « ‹ Avant-poste · état de la base », le
  nom du bâtiment en grand, « Niveau n · famille », et à droite des **onglets** avec un petit chiffre chacun.
- **Onglets** : Aperçu, Fonctionnement, Stockage (rempli à x %), Niveau. L'Entrepôt : Aperçu, Contenu, Niveau. La Centrale :
  Aperçu, Machines (n lignes), Combustible (autonomie), Puissance (charge), Outils (x / y), Niveau. Chaque onglet montre une seule
  partie (celles de D550–D551), sans cadre ; l'onglet ouvert est gardé par bâtiment le temps de la session.
- **Aperçu** : le bâtiment en grand (image fondue dans le décor, sans cadre) avec « statut · état n % » dessous ; à droite sa phrase
  d'état en gros, son grand chiffre, une jauge (activité et énergie ; pour la Centrale : consommé par la base / produit, et la
  marge), puis la **prochaine action conseillée** avec un grand bouton : débloquer ce qui le freine, régler la puissance si la marge
  de la Centrale est sous 10 %, sinon le retaper au niveau suivant (le prix s'affiche dans le visiophone avant de valider).
- **Niveau** : le bouton Retaper et la fiche technique.
- Inchangés : la prise en main (ses pages gardent leur bannière, pour ne pas toucher au scénario), le résumé de la base et le
  téléphone (les parties restent les unes sous les autres).

**D559 · 05/12/2026 · Pages bâtiment : barre des noms et cartes en bas (remplace les onglets de D558) — REMPLACÉE par D560** (Jonathan : « ce n'est pas
ce que j'avais en tête », nouvelle capture de la Centrale) :
- **Barre de navigation** en haut de chaque page bâtiment (PC, jeu libre) : le **nom** de chaque bâtiment, rangé par famille (petit
  titre de famille devant). Le bâtiment ouvert est souligné ; un point orange ou rouge signale un souci. **Au survol** (ou au clavier),
  l'illustration du bâtiment apparaît sous son nom, avec sa phrase d'état. Elle remplace la rangée de vignettes.
- **Plus d'onglets ni de lien de retour** : le nom en grand, puis « Niveau n · statut · état n % ».
- **Au milieu** : le bâtiment à gauche ; à droite sa phrase d'état, une phrase d'explication, le grand chiffre et sa jauge, puis **une
  seule action** dans un cadre lumineux (débloquer, régler la puissance ou retaper, comme D558). Dessous, un lien discret « Ou retaper
  … au niveau n · prix TX » quand l'action conseillée est autre chose.
- **En bas, des cartes** avec une flèche, une par partie, chacune résumée en une ligne : Centrale — Machines (n lignes · MW),
  Combustible (autonomie), Puissance (charge · marge), Outils (x / y · places libres), Niveau ; Entrepôt — Contenu, Niveau ; les
  autres — Fonctionnement (ce qui le freine, sinon son statut), Stockage (plein à x %), Niveau (« Retaper au niveau n » ou
  « Niveau maximum »). Un clic ouvre la partie à la place du milieu, avec « ‹ Aperçu » pour revenir ; la carte ouverte s'allume, un
  second clic la referme.
- Inchangés : la prise en main et le téléphone.

**D560 · 05/12/2026 · Pages bâtiment PC = maquette v3 « Pages bâtiment PC — la Centrale et ses onglets » (remplace D559)**
(Jonathan : « ça ne va toujours pas, ce n'est pas fonctionnel ; applique le design de la maquette v3 à valider ») :
- **Barre des bâtiments** en haut, toujours visible : une case de 52 px par bâtiment (son image), rangée par famille avec le
  nom de la famille au-dessus ; le niveau dans le coin, un point orange ou rouge sur un problème ; le bâtiment ouvert encadré
  de blanc et souligné. **Survol** (ou clavier) : une bulle avec l'image, le NOM, « Niveau n · famille », ce qui ne va pas, et
  « Clic : ouvre l'Aperçu · Touches [ ] : voisins ». Les touches **[** et **]** passent au bâtiment voisin.
- **Dessous** : « ‹ AVANT-POSTE · état n % », le nom, « Niveau n · famille », et à droite les **onglets** avec leur petit
  chiffre ; point cyan = action conseillée là, orange = problème.
- **Chaque onglet commence par un verdict en une phrase** (règle v3), puis son contenu (les parties de D550–D551).
- **Aperçu** : le bâtiment à gauche avec « statut · état n % » ; colonne de 450 px à droite : verdict, une seule jauge (Centrale :
  consommé / produit, marge en orange quand elle est faible), **une seule action conseillée** (la seule zone cyan, grand bouton),
  puis « Pour aller plus loin : retaper au niveau n · prix TX ».
- **Décor** : l'image du bâtiment à droite, en gris, fondue vers la gauche, sur fond bleu nuit (comme la maquette).
- Écarts provisoires avec la maquette : ~~le visiophone reste dans sa colonne~~ (posé sur le décor depuis D561) ; pas de « gain » chiffré
  dans l'action conseillée ni de barre de travaux sous les cases (le moteur ne les donne pas encore) ; les cases montrent les
  photos actuelles des bâtiments, pas des rendus détourés. Inchangés : prise en main et téléphone.

**D561 · 05/12/2026 · Pages bâtiment : visiophone posé sur la page, cases à la taille de l'écran** (Jonathan : « le
visiophone doit venir par-dessus le design, sinon sa colonne prend trop de place » ; « ajuste la taille des icônes selon l'écran
pour tout faire tenir en une ligne ») :
- Comme sur la carte et dans la Métropole, le visiophone (et Premiers pas) est **posé sur la page bâtiment** : le décor passe
  dessous jusqu'au bord droit ; le contenu lui laisse sa place à droite (286 px) pour ne pas être caché.
- Les **cases de la barre des bâtiments** se partagent la largeur disponible : 52 px sur grand écran, jusqu'à 30 px au minimum,
  pour tenir sur **une ligne** (vérifié à 1440, 1280 et 1024 px). Le nom de famille trop long pour ses cases est raccourci
  (« Flot… »), le nom entier au survol. Les bulles des trois dernières familles s'ouvrent vers la gauche.
- Les **onglets** passent sous le nom quand ils ne tiennent pas à côté ; sous 1180 px ils se resserrent.

**D562 · 05/12/2026 · Pages bâtiment : un menu qui se déplie à la place de la barre d'images (remplace la barre de D560–D561) — REMPLACÉE par D563**
(Jonathan : « ne donne pas d'aperçu quand je passe la souris sur les illustrations ; fais un menu qui se déplie avec les
illustrations ; en temps normal ne mets que le nom du bâtiment avec son symbole ») :
- En temps normal, en haut de la page : « ‹ Avant-poste · état », puis **le symbole et le nom du bâtiment ouvert** avec une flèche ▾.
- **Un clic le déplie** : un panneau avec l'illustration de chaque bâtiment, rangés par famille (une colonne par famille), avec
  son symbole, son nom, son niveau et un point orange ou rouge sur un problème ; le bâtiment ouvert est encadré. Un clic sur un
  bâtiment l'ouvre et referme le menu ; un clic ailleurs ou Échap le referme. Plus de bulle au survol.
- Les touches **[** et **]** passent toujours au bâtiment voisin.
- Vérifié en **1920 × 1080** (la résolution la plus répandue sur ordinateur ; ~1920 × 960 de page dans le navigateur) : les sept
  familles tiennent sur une ligne dans le menu.

**D563 · 05/12/2026 · Pages bâtiment : barre des noms repliée, dépliée au survol (remplace D562)** (Jonathan : « je voulais
une barre qui se replie en haut pour ne voir que le nom et pas les icônes, et ce menu s'ouvre dès que je mets la souris dessus ») :
- En haut de chaque page bâtiment (PC, jeu libre), une **barre repliée** : le symbole et le nom de chaque bâtiment, rangés par
  famille (petit titre de famille au-dessus) ; le bâtiment ouvert souligné, un point orange ou rouge sur un problème.
- **Dès que la souris passe dessus** (ou au clavier), elle **se déplie par-dessus la page** : l'illustration de chaque bâtiment
  apparaît sous son nom, avec son niveau. Elle se replie quand la souris sort. Un clic sur un nom ou une image ouvre le bâtiment.
  La page ne bouge pas (la place de la barre repliée est gardée).
- Le titre de la page redevient simple : symbole + nom (plus de menu ▾). Les touches [ et ] restent.
- En 1920 × 1080 : une ligne quand le Canal Radio est fermé, deux lignes quand il est ouvert à gauche.

**D564 · 05/12/2026 · Barre des noms : toujours sur une ligne, symbole au-dessus du nom (complète D563)** (Jonathan : « je
veux que ça tienne sur une ligne, quitte à réduire le nom ; l'icône au-dessus du nom, sans faire varier la hauteur de la ligne ») :
- La barre repliée tient **toujours sur une ligne** : le texte rapetisse avec l'écran (13 px en 1920, 11 px en 1280), puis les
  noms trop longs sont coupés (« Centre d'exploitati… », nom entier au survol). Chaque nom garde au moins 54 px : ce sont les noms
  longs qui rétrécissent d'abord.
- Le **symbole est au-dessus du nom** ; le point orange ou rouge est collé au symbole.
- Les **titres de famille** disparaissent de la barre repliée (un trait fin sépare les familles) : ils apparaissent sous les
  illustrations quand la barre se déplie. La hauteur de la barre repliée est fixe (~52 px) ; dépliée, elle passe par-dessus la page.
- Vérifié : 1920 × 1080 (Canal Radio ouvert ou fermé) sur une ligne sans nom coupé ; 1280 × 800 sur une ligne, quelques noms
  raccourcis.

**D565 · 05/12/2026 · Barre des noms sans dépliage ; Premiers pas repliable ; la page n'évite le visiophone que sur sa hauteur**
(Jonathan : « le menu qui s'ouvre rend mal, supprime-le » ; « Premiers pas doit pouvoir être rétréci afin d'exploiter tout cet
espace de page ») :
- La barre des bâtiments (D564) **ne se déplie plus** : symbole au-dessus du nom, une ligne, rien au survol (sauf la couleur).
- **Premiers pas** se replie d'un clic sur son titre (flèche ▴/▾) : il ne garde que « PREMIERS PAS · n / 4 ». Le choix est gardé
  sur l'appareil (stockage local du navigateur).
- La page bâtiment ne réserve plus une colonne entière au visiophone : une cale invisible, **aussi haute que le visiophone et
  Premiers pas** (mesurée en direct), occupe sa place à droite ; tout bloc qui commence plus bas prend **toute la largeur**.
  Replier Premiers pas libère donc la place sous le visiophone ; ouvrir une fiche dans le visiophone la reprend.
- Limite : l'Aperçu et le haut des onglets commencent à côté du visiophone et gardent leur largeur ; ce sont les parties plus
  bas (lignes de la Raffinerie, etc.) qui s'élargissent. Les largeurs maximales des onglets (1 000 / 1 100 px) sont retirées.

**D566 · 05/12/2026 · Onglets sans chiffres ; colonne du visiophone repliable à droite ; barre des noms en cases égales**
(Jonathan : « marque juste Machines et pas Machines 1 ligne » ; « donne-moi la possibilité de la replier à droite » ; « quand
j'ouvre la radio, cela casse le menu de navigation entre les bâtiments » ; puis « le bouton replier doit être vertical sur le côté
gauche du visiophone », « très fine » ; puis « mets la languette à l'intérieur de la largeur du visiophone, ne la fais pas
descendre jusqu'en bas, ne cache pas totalement la colonne, fais-la juste dépasser de 30 px ; le bouton pour rouvrir ne doit pas
être trop gros » ; enfin « ça rend toujours mal, mets plutôt un bouton à la place de “en veille” du visiophone, et laisse
dépasser la colonne de 60 plutôt que 30 ») :
- Les onglets d'une page bâtiment ne portent que leur **nom** ; les points cyan (action conseillée) et orange (problème) restent.
- La colonne de droite (visiophone + Premiers pas) se **replie** par un bouton **« REPLIER › » dans l'en-tête du visiophone, à
  la place de « En veille »** (les languettes essayées avant ont été jugées laides). Repliée, la colonne glisse vers la droite et
  **n'en dépasse que 60 px**, estompée ; un clic sur cette bande la rouvre (pas d'autre bouton). La page prend le reste de la
  largeur. Le choix est gardé sur l'appareil. Seulement après la prise en main (c'est le
  visiophone qui la guide). Elle se **rouvre d'elle-même** quand quelque chose doit s'y montrer : fiche, offre, annonce, appel de l'IA.
- Barre des noms : la Radio ouverte rétrécissait la page et les familles se **chevauchaient** (cases d'au moins 54 px). Désormais
  **toutes les cases ont la même largeur** (116 px au plus) et peuvent rétrécir sans limite : une ligne, jamais de chevauchement ;
  les noms longs sont coupés « … » (nom complet au survol).
- Vérifié en 1536 × 730 (écran 1920 à 125 %) et 1920 × 960, Radio ouverte, colonne ouverte puis repliée.

**D567 · 05/12/2026 · La page Avant-poste prend la mise en page des pages bâtiment** (Jonathan : « c'est mieux, mets à jour la
page avant-poste ») :
- Après la prise en main, la page Avant-poste (résumé de la base) quitte l'ancienne bannière et ses vignettes : **image de la base
  en décor sur toute la page**, **barre des noms** des bâtiments en haut (D564–D566), visiophone **posé sur la page** et
  **repliable** (D566), page sur toute la largeur.
- En-tête : « BASE · TEIDE », le nom de l'avant-poste en grand, puis l'état en une phrase (« Rien à signaler », « 1 alerte »…).
  Le reste (anneau d'état, À faire, chiffres clés, recharges) est le résumé existant, inchangé.
- Choix provisoire : la maquette v3 « Main » dessine une autre page de base (bâtiments dessinés, raid, action conseillée) ;
  elle n'est pas reprise ici, seulement l'habillage commun aux pages bâtiment. Pendant la prise en main, rien ne change.

**D568 · 05/12/2026 · Plus d'onglet Aperçu dans les pages bâtiment ; barre du haut retouchée** (Jonathan : « la page aperçu […]
au quotidien elle est chiante et oblige le joueur à faire plusieurs clics, il faut minimiser les clics ») :
- Pages bâtiment PC : l'onglet **Aperçu est retiré** (il remplace en partie D558 et D560). La page s'ouvre directement sur l'onglet de
  travail (Machines pour la Centrale, Contenu pour l'Entrepôt, Fonctionnement pour les autres). L'état tient sur la ligne sous le nom
  (« Niveau 0 · Production · ● En service · état 100 % ») ; l'état complet (jauges) passe dans l'onglet **Niveau**.
- L'**action conseillée** devient un bandeau cyan au-dessus des onglets, sur tous les onglets, avec son bouton : un clic pour agir.
  Il disparaît quand on est déjà sur l'onglet qu'il ouvrirait (le verdict le dit déjà) ; Retaper reste toujours proposé.
- Barre du haut : le **nom de chaque chiffre est au-dessus de sa valeur** (TX / 110, Minerai / 16 kg…), sur PC à toutes les
  largeurs et sur téléphone ; sous 1 180 px, le nom du jeu et les hachures partent, les chiffres restent au centre et **le joueur
  (nom, Favoris, avatar) reste collé à droite** (il ne l'était plus sous 1 080 px).
- Bouton du menu du compte : rond de 24 px posé sur le coin de l'avatar (il était de 20 px, à moitié sous le portrait). Les menus
  du haut (compte, Favoris, Extensions) se referment maintenant **en cliquant n'importe où dans la page** (avant : seulement dans
  la bande du haut, le flou de l'en-tête enfermait le voile) et avec Échap.
- Vérifié à 910, 1 000, 1 200 et 1 920 px de large et sur téléphone 375 px (Centrale, Raffinerie, Entrepôt).

**D569 · 05/12/2026 · La colonne choisit le sujet, les vues sont les siennes ; vue Espace intégrée** (Jonathan : « la colonne base,
buggy, toutes les flottes + Métropole + Capitale + BlackMarket, ce sont des bâtiments (fixes ou mobiles) et la colonne des vues doit
être raccordée logiquement à eux ») — précise D534 :
- Chaque case de la colonne de gauche (Base, chaque flotte, Métropole) est un **sujet**. Les vues Espace, Planète et Composant sont
  toujours celles du sujet choisi. Cliquer une autre possession **garde la vue ouverte** : sur la carte, cliquer Buggy recentre la
  carte sur le Buggy ; dans la vue Composant, il ouvre la page de la flotte. Adresses : /planete, /planete/flotte/N,
  /planete/metropole ; /espace, /espace/flotte/N, /espace/metropole. La case du sujet reste allumée dans la colonne.
- **Vue Planète (« vue surface »)** : en jeu libre, elle s'ouvre **centrée sur le sujet au zoom de référence K4** (K* : un
  chiffre), dans la partie de la carte que le visiophone ne couvre pas ; la flotte choisie reçoit les ordres. Le bouton de
  recentrage ramène au sujet. Pendant la prise en main, rien ne change.
- **Les ruches de l'Essaim ne se voient qu'en K42** (K** : deux chiffres), sauf quand l'IA les présente pendant la prise en main.
  La horde en mouvement reste visible à tous les zooms.
- **Vue Espace** : le moteur 3D de la maquette « Vue Espace » (D145 à D149, D400 à D402) est repris tel quel (secteur Hélia, trois
  systèmes, planètes, portes de saut, ceintures, brume). Elle s'ouvre en suivant Teide, la planète du sujet, avec sa fiche
  (« Buggy est ici ») et le bouton **Vue surface** qui mène à la carte du sujet. Ouverte en jeu libre, PC et téléphone.
- Choix provisoires : retirés de la maquette les flottes et routes d'exemple (Mule, signature Raider), la vue Galaxie (pas encore dans
  le jeu), la minimap et le suivi, les chiffres inventés des fiches (colons, drapeaux) ; l'horloge de la vue Espace est celle de la
  maquette (orbites simulées), pas encore l'heure du jeu ; tous les sujets sont sur Teide tant qu'aucun vaisseau ne voyage dans
  l'espace. **Capitale et BlackMarket** n'ont pas encore de case dans la colonne (pas de page dans le jeu) : le modèle les accueille.
  Sur téléphone, la vue Composant garde sa rangée Base / Buggy / Métro ; les vues Espace et Planète suivent le dernier sujet choisi.
- Vérifié sur PC (1 280 px) et téléphone (375 px) : Espace → Buggy → Planète du Buggy en K4 → Métropole → K42 (ruche visible).

**D570 · 05/12/2026 · Les surfaces des autres planètes se visitent depuis la vue Espace** (Jonathan : « intègre les surfaces de
chaque planète que je puisse les visiter depuis la vue spatiale ») :
- Dans la vue Espace, la fiche de chacune des huit autres planètes du secteur (Aliare, Celean, Jademe, Veyra, Ossane, Meride,
  Naesepe, Thalys) a son bouton « Vue surface », qui ouvre `/surface/<planète>`. Teide garde la carte du sujet (D569) ;
  `/surface/teide` y mène aussi.
- La visite est **en lecture seule** : on regarde la carte (fond, Capitale, Métropoles, superviseurs, ruches tirés de
  `cartes-jeu/<planète>/lieux.json`), sans flottes, sans mission, sans bouton « Entrer ». Un bandeau « Visite · <planète> » le dit
  et ramène à la carte de sa planète en un clic.
- Le fond est l'image été sans marée de la maquette v3 (environ 14 Mo pour les huit) ; les tuiles K42 des autres planètes ne sont
  pas dans le client (environ 85 Mo chacune) : le zoom K42 y est donc flou. Les ruches suivent la règle de D569 (visibles en K42
  seulement). Les Métropoles des autres planètes s'appellent provisoirement « Métropole 1, 2, 3 » (pas de nom écrit).
- Vérifié sur PC (les huit surfaces) et téléphone (375 px, bandeau lisible).

**D571 · 05/12/2026 · Un lot de vente = une seule course de cargo** (Jonathan : « Oui, un lot », sur la proposition de la maquette
v4 PC) — précise D525 et D554 :
- Le joueur coche plusieurs objets (Entrepôt, ou « Ce que tu peux vendre » chez l'acheteur de la ville) et les vend **en un lot** :
  un seul cargo, **une seule course** (`course_tx` de la ville : 20 TX à Port-Sélène), la taxe de l'Imperium (20 %) sur le total.
  Exemple (compte Leonessa) : ferrite 60 kg + cuprite 38 kg + téidite 15 kg = 181 TX − 36 TX de taxe − 20 TX de course = **125 TX**,
  au lieu de 85 TX avec une course par objet.
- Vendre un seul objet reste un lot d'un objet. Le contrat de transport (D554) supprime toujours la course ; la taxe reste due.
- Paiement à l'arrivée du cargo, un seul message radio pour le lot ; on n'est payé que pour ce qui est emporté (BIBLE §8.2).
- À coder : moteur (vente de plusieurs objets en une course), Entrepôt (cases à cocher, « Vendre la sélection »), page de
  l'acheteur et offre du visiophone (détail du lot). Écrans : maquette v4 PC, planches Entrepôt et Sellr.

**D572 · 05/12/2026 · Bâtiments de production : on charge leur stockage, ils y rangent ce qu'ils fabriquent** (Jonathan, liste de
retours du 05/12 sur les pages des bâtiments) — revoit en partie D570 (tuiles) ; chiffres marqués PROVISOIRE dans `donnees/*.toml` :
- **Surface** : entrer sur une planète depuis la vue Espace ouvre la carte en **K4**, centrée sur la Capitale. Les **tuiles K42** des
  huit autres planètes sont maintenant dans le client (`client/src/images/carte/k42/<planète>/`, 32 tuiles chacune, environ 101 Mo en
  tout) : le zoom K42 est net partout.
- **Commandement** : les places du personnel **sont** les Opérateurs (un seul type). L'IA est la première case de la rangée
  « Opérateurs ». La barre rapide de l'Entrepôt était déjà là.
- **Équipe de maintenance → Chantier** : affecter des robots et réparer la base se font au Chantier ; n'importe quel ROBX convient
  (plus seulement le ROBX 1). Le tutoriel envoie au Chantier (l'IA « rebranche » le Chantier à cette étape).
- **Centrale** : chaque ligne est une carte avec un liseré orange sur le côté, comme les lignes du Centre d'exploitation minière.
  Sans combustible, la barre rapide le dit et propose « En acheter à la Métropole ».
- **Centre d'exploitation minière** : chaque source a son illustration (strates pour le sous-sol, photo ou icône pour un gisement).
- **Raffinerie** : plus de menu ; on **charge** le minerai brut dans son stockage depuis la barre rapide (« Charger dans
  Raffinerie ») ; chaque ligne tire de ce stockage et y range ce qu'elle sort. « Vider vers l'Entrepôt » rapatrie tout en un clic.
- **Fonderie et Façonneuse** : même principe, avec un **plan** à choisir et un **nombre** à fabriquer ; la machine s'arrête au
  nombre atteint. Badge « Bâtiment de la ligue Worker » sur Fonderie, Façonneuse et Fusionneur (**affichage seulement** : les ligues
  n'existent pas encore dans le jeu).
- **Fusionneur** : 10 équipements identiques d'une génération → 1 du même équipement, **2 générations au-dessus** (max 5), dans
  son stockage. PROVISOIRE : il s'applique aux objets qui ont des générations (pompes, ROBX…) ; les équipements de véhicules n'ont
  pas encore de niveaux.
- **Chantier** : chaque niveau baisse le prix en TX des améliorations de 0,5 % (25 % au plus). Il a des **emplacements
  d'équipement** (1, +1 tous les 5 niveaux) : la **Presse** (2 500 TX à l'agence) ouvre ses plans (pompe, chaudière, turbine
  d'origine, à partir de plaques et de fils). Le temps des améliorations ne baisse pas encore.
- **Recycleur** : on charge ce qu'on veut broyer (scories) dans son stockage, le produit y sort. Il ne se sert plus seul dans
  l'Entrepôt : il faut poser un **Bras chargeur** (1 200 TX) pour le mode automatique ; le tutoriel en donne un à l'étape du mode
  automatique.
- Moteur : stocks des bâtiments rangés dans l'Entrepôt sous la clé `<bâtiment>:<objet>` (`#commande` pour le compteur) ; nouvelles
  actions `charger`, `vider`, `poser_module`, `retirer_module`, `fusionner` ; `choisir_recette` prend un nombre. Tests du
  moteur passés, vérifié sur PC (Raffinerie, Fonderie, Chantier, Recycleur, Fusionneur, Centrale, Commandement, surface Méride).

**D573 · 05/12/2026 · Tourelles illustrées, AstroCasse vend les vaisseaux, vue Espace allégée** (Jonathan : « mettre une
illustration aux tourelles », « un vendeur pour les différents types de vaisseau », « optimiser la vue spatiale… tour général
d'optimisation ») :
- **Tourelles** : une illustration (image Pixabay, `images/obj_tourelle.webp`) dans chaque emplacement du Périmètre (liseré à
  la couleur de la génération), dans l'inventaire et dans la fiche. Jonathan : « je ne veux pas de svg, je veux toujours des
  illustrations », puis « je voulais que tu les prennes en ligne comme les autres, pas que tu les fasses » : dessins au trait et
  rendus 3D faits maison abandonnés ; images libres de droits prises en ligne (sources dans docs/IMAGES.md).
- **AstroCasse** (zone industrielle de chaque Métropole) vend les **coques nues** des neuf classes de la BIBLE §6.2 : Buggy
  (intercepteur), Maraudeur, Chasseur, Bombardier, Furtif, Porte-vaisseaux, Cargo (stockeur), Ravitailleur, Logistique, chacune illustrée par une image Pixabay (cinq déjà dans les images provisoires de la
  maquette, quatre téléchargées : bombardier, furtif, maraudeur, tourelle). Livrées par
  cargo à l'Entrepôt, puis activées au hangar comme le Buggy ; les équipements s'achètent et se montent à part. PROVISOIRE (Q-NEF1,
  Q-NEF2) : domaine (Maraudeur et Buggy terrestres, les autres aériens), soute, blindage, places embarquées, poids, prix
  (1 500 à 12 000 TX). La fiche du catalogue dit classe, domaine, soute et blindage. Les classes n'ont
  pas encore de règles propres en combat.
- Les boutiques montrent l'image d'un article quand il en a une (vaisseaux, pièces, robots…), au lieu du pictogramme.
- **Vue Espace** : les planètes et les soleils se redessinent dans un budget de 7 ms par image (une planète attend l'image suivante
  plutôt que de bloquer), en définition réduite pendant qu'on tourne la vue ; orbites et anneaux tracés d'un seul trait par teinte ;
  trigonométrie de la caméra calculée une fois par image. Mesure (même machine, 60 images) : rotation 15 ms d'image médiane et des
  pics de 3,7 s avant, 5 à 9 ms et plus de pic au-delà de quelques centaines de ms (ramasse-miettes) après.
- **Tour général** : la vue de la base n'est plus suivie en profondeur par Svelte (remplacée en bloc chaque seconde) ; elle n'est plus
  recalculée quand l'onglet est caché ; le jeu se télécharge après la connexion (page d'accueil : 593 Ko de JavaScript → 161 Ko).

**D574 · 05/12/2026 · Un panier par enseigne** (Jonathan, sur la maquette v4 PC : « elles doivent avoir des paniers pour pouvoir
acheter groupé par entreprise ») — précise D553 :
- Chaque enseigne qui vend (Agency, Coop Minière, Latter Electronics, AstroCasse, LePlein) a **son panier**. « Au panier » sur une
  carte du catalogue ; quantité et « Retirer » dans le panier, ouvert dans le visiophone de l'enseigne.
- **Un panier commandé = une commande, un cargo** : payé à la commande, livré en une fois (1 min 30 depuis Port-Sélène), un seul
  Quai occupé, un seul message radio. LePlein compte sa livraison de combustible (15 TX, D544) une fois par panier.
- Les paniers restent ouverts quand on change d'enseigne : le visiophone de la Métropole les liste, groupés par enseigne, avec leur
  total ; chaque enseigne montre aussi « Tes autres paniers ». La Métropole marque les enseignes qui ont un panier (« Panier · 3 »).
- PROVISOIRE (maquette, à valider par Jonathan) : les paniers ne réservent ni TX ni stock ; ils se commandent un par un (un Quai
  libre par commande, D530) ; ils sont gardés d'une session à l'autre.
- À coder : panier par enseigne (moteur : commande de plusieurs articles en un cargo), pages d'enseigne en cartes, liste des
  paniers dans le visiophone de la Métropole.

**D575 · 05/12/2026 · Règle permanente : ce qui est posé se retire depuis le panneau d'interaction, jamais depuis sa place**
(Jonathan : « je ne devrais pas pouvoir retirer la tourelle directement de son emplacement dans Périmètre, elle devrait ouvrir un
bouton dans le panneau interaction pour la retirer vers l'Entrepôt. Fais un checkup général, et mets-y une règle une fois pour toutes »).
- **La règle** : un objet posé dans un emplacement (bâtiment, Centrale, hangar, équipe, équipement de véhicule) n'a **jamais de bouton
  d'action dans sa case**. Cliquer la case la **sélectionne** (cadre cyan) et ouvre sa fiche dans le **panneau d'interaction**
  (visiophone) ; c'est là, et seulement là, que se trouve **« Retirer vers l'Entrepôt »** (même libellé partout), avec la description
  et les chiffres. Un second clic sur la case referme la fiche.
- Restent dans la page les actions **du bâtiment lui-même** (Vider, Réparer la base, choisir une recette, réglages, Décharger une flotte,
  Fusionner), qui ne retirent pas un objet d'un emplacement.
- **Tour fait le 05/12** : Périmètre (tourelles : bouton « Retirer » enlevé), modules du Chantier et du Recycleur (bouton « Retirer »
  enlevé), équipe de maintenance du Chantier (compteur « Retirer » enlevé ; la prise en main fait cliquer l'équipe puis le bouton du
  panneau), contenu des équipements d'un véhicule (un clic sortait l'objet tout de suite : il ouvre maintenant la fiche, « Sortir vers
  la soute »). Déjà conformes : robots de la Foreuse, personnel et baies du Commandement, pièces et outils de la Centrale (leur bouton
  s'appelle maintenant aussi « Retirer vers l'Entrepôt »), vaisseaux du hangar, équipements d'un véhicule.
- Pas concerné : « Rendre » sur la page d'un véhicule (la page est déjà la fiche du véhicule) ; « Retirer » dans un panier (D574).
- Règle écrite aussi dans INTERFACE.md (« Règles permanentes ») et GAMEPLAY-BATIMENTS.md (« Règles communes »).

**D576 · 05/12/2026 · Un clic dans la colonne ouvre d'abord la vue Composant du sujet** (Jonathan : « quand je clique sur un des
éléments base, buggy, flottes 1/2, etc., Capitale, Métro, etc., la première vue que je dois voir est leur vue Composant ») — précise D569 :
- La Base, chaque flotte (Buggy, Flotte 2…) et la Métropole ouvrent toujours leur **vue Composant** (la base, la page de la flotte, la
  rue de la Métropole), même si l'on regardait la vue Espace ou Planète d'un autre sujet. On passe ensuite à Espace ou Planète avec les
  boutons de vues, qui restent ceux du sujet choisi.
- Avant (D569), la colonne gardait la vue en cours (Espace ou Planète) en changeant de sujet.
- La Capitale et le BlackMarket suivront la même règle quand ils seront dans la colonne.

**D577 · 05/12/2026 · La présentation des pages de la maquette v4 PC est validée** (Jonathan : « tu peux valider cette
présentation », sur la maquette v4 PC, version 1796492982-d166, sources maquettes/audit-ui/v4) — précise D560 et D568 :
- **Validé : la mise en page des 34 planches, en 1920 × 1080.** Elle devient la référence pour coder les écrans PC, à la place de la
  maquette v3 (D560). La barre du haut, la colonne de gauche (Rail), la barre des noms et le visiophone restent ceux du jeu.
- **Pages bâtiment, même ordre partout** : bannière du bâtiment fondue derrière le titre ; son rôle en une phrase (texte du jeu) ;
  ses chiffres en haut à droite, sur un fond sombre ; les onglets dessous. Puis l'état en une ligne (vert en service, orange à
  surveiller, gris à l'arrêt, avec la phrase du jeu). Puis le fonctionnement de gauche à droite : ce qui entre → la machine ou le plan
  → ce qui sort ou ce qu'il garde, reliés par des flèches qui portent le débit. En bas, la barre rapide avec seulement ce qui sert ici.
- **Cases de taille fixe**, petites : objets et emplacements en vignettes de 128 à 180 px de large ; places libres en pointillé,
  places fermées avec un cadenas ; ce qui est chargé en lignes compactes ; un clic ouvre la fiche dans le visiophone (D575).
- **Onglets dessinés** : Fonctionnement des 14 bâtiments ; Niveau (aujourd'hui → niveau suivant, prix et durée dans le visiophone) et
  Stockage (matières en petites cases, jauge, « Vider vers l'Entrepôt ») communs à tous ; Combustible, Puissance et Outils de la Centrale.
- **Métropole** : Port-Sélène ne montre que ses trois quartiers ; chaque quartier a sa page, ses enseignes en vitrines ; chaque
  enseigne en cartes illustrées, avec son panier (D574).
- PROVISOIRE (lecture de la validation, à corriger si besoin) : la validation porte sur la présentation. La colonne « Sur la base »
  de l'onglet Niveau (effet du niveau suivant sur l'énergie et le CPU de la base, calculé ; le jeu ne l'affiche pas) en fait partie.
  Les règles de jeu que proposent les planches restent à valider à part : ligne de Centrale en étages (remplacerait D316), détails
  provisoires des paniers (D574).
- À coder : reprendre cette présentation page par page (pages bâtiment et leurs onglets, Métropole, quartiers, enseignes).

**D578 · 05/12/2026 · Centrale : une ligne en étages, plusieurs pièces par étage** (Jonathan : « Oui, je valide », sur la
proposition de la maquette v4 PC, planche « Centrale · 1 pompe, 2 chaudières, 2 turbines ») — remplace dans D316 la règle « une ligne =
1 pompe → 1 chaudière → 1 turbine » ; le reste de D316 tient (nombre de lignes, générations, génération maximale selon le niveau) :
- Une ligne a **trois étages** : pompes, chaudières, turbines. Un étage peut recevoir **plusieurs pièces**, de générations différentes.
  Exemple : 1 pompe Gen I (40 m³/h), 2 chaudières et 2 turbines d'origine (2 × 20 t/h) : 80 MW de turbines, 78 MW nets.
- **Chaque étage additionne ses pièces** (m³/h, t/h) ; la ligne tourne au rythme de l'**étage le plus faible**. Performance = étage le plus
  faible ÷ étage le plus fort (la règle de D537, appliquée aux étages).
- Les turbines se partagent la vapeur selon leur capacité ; chaque pompe consomme ses MW.
- Le nombre de lignes ne change pas : 1 + ⌊n/5⌋.
- PROVISOIRE (à régler au banc d'essai) : emplacements par étage = 1 + ⌊niveau ÷ 3⌋ (1 au niv 0, 2 au niv 3, 3 au niv 6).
- À coder : moteur (étages additionnés, partage de la vapeur), page Machines de la Centrale (une pièce seule = grande carte, plusieurs =
  cartes compactes, comme la maquette v4), banc d'essai.

**D579 · 05/12/2026 · Paniers : les détails provisoires de D574 deviennent la règle ; la colonne « Sur la base » reste** (Jonathan :
« Oui, je valide ») — précise D574 et D577 :
- Un panier **ne réserve ni TX ni stock** : le solde et le stock de l'enseigne se vérifient au moment de commander.
- Les paniers **se commandent un par un** : chaque commande demande un Quai libre (D530).
- Les paniers sont **gardés d'une session à l'autre**.
- Onglet Niveau des pages bâtiment : la colonne « Sur la base » (effet du niveau suivant sur l'énergie et le CPU de la base) est gardée.

**D580 · 05/12/2026 · Vente en lot et paniers codés ; le Régulateur garde une réserve** (conversation Code, en autonomie ; applique
D571, D574, D577 et D579, et l'idée « le confort coûte de la marge » donnée par Jonathan le 05/12 au soir, voir D581) :
- **Moteur** : actions `vendre_lot` (plusieurs objets à un acheteur : un cargo, une course, la taxe sur le total, **un seul arrondi au
  TX du dessous** pour tout le lot) et `commander_panier` (articles d'une même enseigne, payés à la commande, un cargo, un Quai, la
  livraison d'un combustible comptée une fois). Un cargo garde la liste de ses articles (`lignes`). Pendant la prise en main : pas de
  lot ni de panier (la vente guidée reste « un objet à la fois »). Tests du moteur : 163 passés.
  Exemple de D571 refait dans le jeu : 60 + 60,8 + 60 = 180,8 → **180 TX** (D571 disait 181 en arrondissant) − 36 − 20 = **124 TX**.
- **Entrepôt, onglet Contenu** (jeu libre) : tableau trié par valeur chez l'acheteur de la Métropole favorite, filtres par famille,
  une case par objet qu'il rachète (les autres sont grisées), « + n autres objets » qui déplie, pied « n objets choisis · ≈ x TX nets »
  et « Vendre la sélection », qui ouvre le lot dans le visiophone. Pendant la prise en main, l'inventaire en tuiles reste.
- **Acheteurs** (Sellr, Orebay, Cashcaillou) : « Ce que tu peux vendre » en tableau à cocher (Tout cocher), catalogue complet
  repliable, contrat de transport à droite ; dès qu'un objet est coché, le visiophone montre « Lot pour … » (cours, taxe, une course,
  Tu recevras, solde après) et « Vendre le lot ».
- **Enseignes qui vendent** (Agency, Coop Minière, Latter, AstroCasse, LePlein) : cartes illustrées par famille (générations pour les
  équipements de Centrale, Terrestres / Aériennes pour les vaisseaux), « Au panier » / « Dans le panier · n », « Revendre » quand
  l'enseigne rachète et qu'on en a ; une flotte arrêtée en ville peut emporter un article dans sa soute. Le visiophone montre le panier
  (− n +, Retirer, total, « Commander le panier », « Un cargo pour tout le panier », « Tes autres paniers »). Bouton grisé si le solde ou
  les Quais manquent.
- PROVISOIRE : les paniers sont gardés **sur l'appareil** (navigateur), pas encore sur le serveur ; la partie « À la livraison » de la
  maquette (effet sur la Centrale) n'est pas faite.
- **Régulateur (confort contre marge)** : en mode AUTO, la Centrale garde une **réserve de 10 %** au-dessus de la demande
  (`auto_reserve_pct`, PROVISOIRE). Le confort brûle un peu plus ; un réglage à la main au plus juste économise du combustible, au risque
  d'en manquer quand la demande monte.

**D581 · 05/12/2026 · Idée principale du jeu : le confort coûte de la marge** (Jonathan, 05/12 au soir : « c'est vraiment l'idée
principale qui doit guider le développement du jeu ») :
- Le joueur prend le jeu en main avec tous les conforts proposés (livraisons, services des entreprises, réglage AUTO). Il comprend au
  bout d'un moment qu'il ne dégagera de vraie marge qu'en **se passant de ces conforts**.
- Exemple du carburant : il y a des taxes, un prix de livraison et un **cours qui fluctue**. En payant les services, la marge est trop
  faible pour se développer vite. Pour aller vite : d'abord **aller chercher soi-même** son carburant, puis **l'acheter à d'autres
  joueurs** (moins de taxes), puis **le produire soi-même** (si le joueur prend cette voie).
- Il faut toujours offrir **un mode facile, au développement lent**, et **un mode plus exigeant** (gestion, implication) qui rapporte
  plus. Exemples : la Centrale en AUTO ou réglée à la main pour gagner quelques MW et brûler moins (D580).
- Voies de développement citées : des **cargos qui fouillent la surface** (épaves, caisses oubliées, ressources à exploiter ou
  revendre) ; la voie du **contrebandier** (vaisseaux à camouflage, la classe Furtif, qui font passer du minerai d'autres planètes
  pour profiter d'un cours très intéressant ; « Banshee » est le mot de Jonathan, nom pris à StarCraft donc provisoire
  selon D10) ; le joueur qui **achète dans une Métropole et revend dans une autre** pour quelques % d'écart.
- Règle pour la suite : chaque bâtiment, service ou entreprise prévoit la voie confortable (payante, lente) et la voie impliquée
  (moins chère, plus de gestes). La voie confortable n'est jamais bloquante ; la voie impliquée n'est jamais obligatoire.

**D582 · 05/12/2026 · Cours du jour et taxe sur les combustibles : première marche de « confort contre marge »** (conversation Code, en
autonomie ; applique D581) :
- Dans chaque Métropole, le prix des **combustibles et des matières premières** (catégories combustible, ressource, roche) bouge, à
  l'achat aux enseignes comme au rachat par l'acheteur. Écart d'au plus **10 %** autour du prix de base ; un nouveau cap toutes les
  **6 heures**, atteint en glissant (pas de saut). Pas de hasard caché : la courbe est fixée par la ville, l'objet et l'heure, la même
  pour tous les joueurs. Chaque ville a la sienne : acheter dans l'une et revendre dans l'autre rapporte quelques %. Les prix fixes du
  charbon et du carburant (BIBLE §8.7, Q-G3) deviennent des prix de base.
- **Taxe de l'Imperium de 10 %** sur les combustibles achetés aux enseignes, livrés ou emportés par sa flotte. La **livraison** (15 TX)
  ne se paie que si l'on se fait livrer (D544). Le marché entre joueurs, à venir, paiera moins de taxe ; le carburant produit soi-même
  n'en paiera pas.
- Pendant la prise en main : prix de base et pas de taxe (les chiffres du scénario ne bougent pas).
- À l'écran : vitrines, page de l'acheteur, contenu de l'Entrepôt et liste des Métropoles montrent le prix du jour, avec la tendance sur
  une heure (flèche et %). Sous chaque combustible : « + taxe 10 % et livraison 15 TX · sans livraison si ta flotte vient le
  chercher ». Le panier détaille taxe et livraison ; la Radio compte la taxe dans le prix d'un achat.
- Les cours de Bourse réservés aux Traders (D73) restent autre chose (les actions des compagnies) : non touchés.
- PROVISOIRE (Q-K27) : amplitude, période, taux de la taxe et catégories concernées.

**D583 · 05/12/2026 · Chaque base à sa place : le serveur donne les emplacements du lancement dans l'ordre** (conversation Code, en
autonomie ; applique D291 et D292, remplace le point commun de Q-K15 pour les nouvelles bases) :
- Les 80 emplacements du lancement de Teide sont dans `code/donnees/carte.toml`, tirés de `cartes-jeu/teide/` par
  `outils/emplacements.mjs` (lieu, ordre, point, Métropole de rattachement, roche rare). Le joueur ne choisit pas : à la création de
  sa base, le serveur lui donne **le premier emplacement libre dans l'ordre** (territoire de la Métropole 1, puis 2, puis 3). Les
  départs se font sur Teide pour l'instant (Aliare plus tard, D19).
- La base est dessinée à sa place, les flottes y partent et y rentrent. « Recommencer » (outil de développement) garde la place ; une
  base de l'ancien point commun en reçoit une à ce moment-là. Les bases déjà créées restent au point commun tant qu'elles ne
  recommencent pas.
- Les lieux du monde (gisements, missions de Preum's, caisses de la prise en main) restent les mêmes pour tout le monde. Les 27
  premiers emplacements, autour de Port-Sélène, atteignent tous les caisses par la terre (vérifié par un test) : la prise en main
  dure un peu plus pour qui est loin.
- PROVISOIRE (Q-K28) : pour les colons des territoires 2 et 3 (à partir du 28e), la prise en main nomme encore Sellr comme Métropole
  proche et CashCaillou comme éloignée, et les temps de trajet des cargos restent ceux de Port-Sélène ; à reprendre quand on y
  arrivera (temps tirés des `delais` de chaque emplacement, Métropole proche selon le territoire). Les 80 pris : nouvelles bases au
  point commun.
- **Les autres colons se voient sur la carte** (BIBLE, vue Planète) : couche « Autres colons » en jeu libre, un repère rond gris-bleu
  à chaque base voisine, sa fiche donne son nom et le trajet. Les bases restées au point commun ne sont pas montrées (elles seraient
  l'une sur l'autre).

**D584 · 05/12/2026 · Les ligues s'ouvrent à la Chambre de Commerce** (conversation Code, en autonomie ; applique D24, D171 et la
maquette « Ligues ») :
- Une enseigne **Chambre de Commerce** dans le quartier marchand de chaque Métropole, en jeu libre. Sa page suit la maquette : les
  quatre ligues à gauche (nom, devise), à droite celle qu'on regarde : avantages (valeurs provisoires), cadeaux d'adhésion,
  compagnie réservée, bouton « Adhérer ». Le Dossier militaire affiche la ligue du joueur (« Sans ligue » au départ, D171).
- Règles codées : on adhère en jeu libre ; on ne change de ligue qu'**une fois tous les 7 jours** ; les cadeaux d'adhésion se donnent
  **une fois par compte et par ligue** et restent si l'on part.
- Avantages **actifs** dès maintenant (les autres sont marqués « bientôt ») : **Trader** −15 % sur la course des ventes et la
  livraison des achats (la voie du transport, D581) ; **Worker** +10 % de débit pour la Raffinerie, la Fonderie, la Façonneuse et
  le Chantier. Cadeaux donnés : Trader un **Cargo**, Worker **2 ROBX v2**.
- Pas encore : avantages des Raiders et des Supports (raids, couverture), Boutiques, Bourse, objets réservés, contrat de la semaine,
  nombre de membres, bâtiments de ligue (D309), cadeaux de la maquette absents du catalogue (Remorque, Plan Rotor, Sentinelle, Mule,
  Radar, pilotes). Latter Electronics reste ouverte à tous (D572, affichage seulement).
- PROVISOIRE (Q-K29) : tout ce qui précède.

**D585 · 05/12/2026 · Les trois Métropoles de chaque planète, avec leurs prix du jour** (conversation Code, en autonomie ; demande
de Jonathan du 05/12 au soir « installer les métropoles sur chaque planète » ; applique D29, D282, D283 recalé par D287, D570, D581
et D582) :
- Les neuf planètes ont chacune **trois Métropoles nommées**, dans l'ordre de leur carte (`code/donnees/metropole.toml`,
  `[[planete]]`) : Teide garde Port-Sélène, Hautbourg et Val-Nadir ; Aliare reçoit les noms de D29 (Cendrelune, Ferrocq,
  Haute-Rouille) ; les autres ont des noms provisoires tirés de leur décor (Celean : Givremont, Port-Boréal, Clairfrimas ;
  Veyra : Salinor, Port-Couchant, Brunesel ; Jademe : Verdelance, Port-Liane, Hautefeuille ; Ossane : Aérolis, Port-Zéphyr,
  Hautenue ; Méride : Soufrebourg, Fumeroles, Ocrevale ; Naesepe : Corallis, Port-Lagon, Hautrécif ; Thalys : Prismaure,
  Irisgarde, Port-Quartz). En visite (D570), la carte écrit leur nom au lieu de « Métropole 1, 2, 3 ».
- **Le moteur sait le prix du jour de n'importe quelle Métropole** : chacune a son propre cours (D582, même courbe pour tous) ; les
  enseignes sont les mêmes partout ; le Sellr de chaque Métropole rachète les **minerais exotiques** selon D283 et D287 : 1,5 TX/kg
  pour le minerai de sa planète, 7,5 TX/kg pour celui d'une autre planète tant que la Métropole n'en a pas en stock (le prix est
  divisé par deux à 10 t de stock, jamais sous 1,5). Les vols entre planètes ne sont pas encore ouverts : le stock reste vide.
- **La fiche d'une Métropole sur la carte** (Teide ou visite, en jeu libre) montre un petit tableau « Cours du jour » à côté de la
  Métropole favorite du joueur : rachat de la téidite (et de l'exotique de la planète visitée), achat du charbon et du carburant ;
  l'écart en % est vert quand il joue pour le joueur. Exemple : à Cendrelune, la téidite se rachète 7,50 TX/kg contre 3,75 à
  Port-Sélène (+100 %), l'aliarium 1,50 contre 7,50 sur Teide. C'est la vitrine de la voie du contrebandier et de celle du
  marchand qui passe d'une Métropole à l'autre (D581), en attendant les vols. Sur Teide, la fiche suit les vraies ventes : seul
  Sellr (Port-Sélène) prend la téidite.
- Pas encore : vols entre planètes, ventes et achats dans une Métropole d'une autre planète, stock d'exotique partagé entre les
  joueurs, pages de ces Métropoles (on regarde leur fiche sur la carte), objets « aliarium » et suivants dans l'Entrepôt.
- PROVISOIRE (Q-K30) : les noms (sauf Aliare), le choix des lignes du tableau ; la téidite garde 4 TX/kg chez Sellr (et non 1,5 comme
  D283) tant que ses roches n'ont pas 40 % d'exotique (D282 pas encore reporté dans `roches.toml`).

**D586 · 05/12/2026 · La Métropole sur la maquette v4 : la ville, ses trois quartiers, leurs vitrines** (conversation Code, en
autonomie ; applique D577, D574, D579 et la maquette v4 PC, planches Métropole, Quartier marchand, Zone industrielle et Promenade) :
- **Page de la ville** (jeu libre) : grand titre, « Métropole de Teide · La plus proche », chiffres à droite (Enseignes, Livraison,
  Taxe de l'Imperium) ; dessous, **seulement les trois quartiers**, en grandes cartes illustrées : étiquettes en haut (ton acheteur,
  livraison par cargo, missions affichées, paniers en cours), en bas le nombre d'enseignes, le nom, la devise, « Entrer dans le
  quartier ». Toute la carte est cliquable. La liste « En route vers ta base » quitte cette page : le visiophone montre déjà les
  cargos en route.
- **Page de chaque quartier** (`/metropole/<ville>/marchand`, `industrie`, `promenade`) : fil « ‹ Port-Sélène · Quartier marchand ·
  Zone industrielle · Promenade » (avec le nombre de paniers en cours), titre et devise, chiffres (Enseignes, Ici), puis **une
  vitrine par enseigne** : bandeau à sa couleur (sigle et nom), image, marque « Ton acheteur » ou « Panier · n · x TX », son métier,
  son slogan, « Entrer ». Une enseigne fermée garde sa vitrine, grisée, avec le cadenas.
- **Page d'une enseigne** : le lien du haut ramène à son quartier (« ‹ Port-Sélène · Zone industrielle »).
- **Visiophone** : sur la ville et les quartiers, « Tes paniers · n » (chaque panier, son contenu, son total, un clic ouvre
  l'enseigne), le total de tous les paniers et « Chaque panier part en un cargo, depuis son enseigne. »
- Ordre des enseignes de la Zone industrielle comme la maquette : Coop Minière, Agency, Latter Electronics, AstroCasse.
- **Pendant la prise en main, la rue d'avant reste** (enseignes en liens dans chaque quartier) : l'IA y fait clignoter l'enseigne
  où elle envoie le joueur, en un clic.
- PROVISOIRE (Q-K31) : les images des vitrines sont des images déjà dans le jeu (minerai pour Sellr, ville pour Repair, robot pour
  Coop Minière, turbine pour Agency, baie de calcul pour Latter, cargo pour AstroCasse, charbon pour LePlein, Buggy pour Preum's,
  Commandement pour la Chambre de Commerce) ; un clic de plus pour aller à une enseigne depuis la ville (la maquette le veut ;
  les paniers du visiophone et le fil des quartiers y mènent aussi en un clic).

**D587 · 05/12/2026 · La Centrale en étages, codée** (conversation Code, en autonomie ; applique D578 et la maquette v4 PC,
planches « Centrale » et « Centrale · 1 pompe, 2 chaudières, 2 turbines ») :
- **Moteur** : une ligne a trois listes d'emplacements (pompes, chaudières, turbines). Chaque étage additionne ses pièces ; la vapeur
  est la plus petite de : charge × chaudières, pompes, turbines. Chaque chaudière brûle le premier combustible de l'ordre qu'elle
  accepte ; une chaudière Gen I ou plus sans combustible s'arrête seule (les autres tournent) ; celle d'origine tourne toujours et
  brûle sa part quand il y en a (D535). Les turbines se partagent la vapeur selon leur capacité, chacune à son rendement (MW par t/h) ;
  chaque pompe consomme ses MW au prorata de l'eau. L'exemple de D578 donne 80 MW de turbines et 78 MW nets (test du moteur).
- **Emplacements** : 1 + ⌊niveau ÷ 3⌋ par étage (`etage_tous_les = 3` dans centrale.toml, toujours PROVISOIRE comme dans D578).
  Poser et retirer visent un emplacement de l'étage ; rétrograder est refusé tant qu'une pièce occupe un emplacement que le niveau
  visé n'a pas, ou dépasse sa génération.
- **Sauvegardes** : les lignes d'avant (une case par étage) se relisent comme des étages d'un emplacement ; rien à migrer.
- **Page Machines** (comme la maquette v4) : par ligne, l'en-tête (état, performance, vapeur, combustible) ; les trois étages côte à
  côte avec leur total et une barre (l'étage le plus faible en orange, « bride la ligne ») ; entre eux l'eau, la vapeur puis
  l'électricité ; au bout la production (MW nets, turbines, pompes). Une pièce par étage : grandes cartes ; plusieurs emplacements :
  cartes compactes ; un emplacement libre : « + Poser une pompe » ; le suivant, fermé : « 3e emplacement · niveau 6 ». Au pied, la
  règle des étages et le bouton des combustibles de la ligne.
- **Visiophone d'une pièce** : « Ligne 1 · emplacement 2 » quand l'étage en a plusieurs ; la comparaison avant / après montre l'étage
  entier, la performance de la ligne, l'énergie et le combustible.
- PROVISOIRE (Q-K32) : sur un écran moyen (panneau de 520 à 860 px), les étages restent côte à côte sans les flux, la production
  dessous ; sur téléphone, l'un sous l'autre avec l'eau qui descend. Sous une turbine compacte : sa part des MW ; sous une
  chaudière : son combustible (« au charbon ») ou « à sec ». La tâche des Premiers pas « une ligne Gen I » demande une pièce Gen I ou
  plus à chaque étage.

**D588 · 06/12/2026 · Pages bâtiment au dessin v4 : la tête et l'onglet Niveau** (conversation Code, en autonomie ; applique D577 et
la maquette v4 PC) :
- **Tête** : l'image du bâtiment en bandeau derrière le haut de la page, fondue vers le bas ; à gauche le retour à l'Avant-poste, le
  nom en grand avec son symbole, une phrase de rôle, puis « Niveau · famille · état » ; à droite deux chiffres encadrés ; les onglets
  dessous, sur toute la largeur. Le grand verdict d'avant devient une ligne d'état colorée sous les onglets (cachée sur Centrale ·
  Machines, qui a déjà l'en-tête de ligne). La phrase de rôle n'est plus répétée dans les onglets.
- **Les deux chiffres** : Centrale : demande / MW nets de la base (marge) et autonomie du combustible qui brûle ; Commandement : CPU de
  la base et énergie ; Entrepôt : rempli (t) et « Plein dans » ; Foreuse : production et places libres ; machines (Raffinerie,
  Fonderie, Façonneuse, Recycleur) : capacité (utilisation) et énergie ; Chantier : réduction des améliorations ; Fusionneur : la règle
  « n → 1 » ; Spatioport : flottes possibles ; Périmètre : tourelles posées ; Quai et Tour de drones : énergie, puis ce que donne le
  niveau suivant (MW et CPU).
- **Onglet Niveau** : « Niveau n → n+1 » en trois colonnes : Aujourd'hui (état, production ou utilisation et capacité, énergie) →
  le prix en TX, « retaper » → Au niveau n+1 (énergie du bâtiment seul, CPU demandé) → « ensuite » → Sur la base (énergie et CPU de
  toute la base avant → après, en rouge avec une alerte s'ils dépassent). Le bouton des travaux en bas à droite ; le prix et la durée
  restent dans le visiophone avant de valider (D548). Sur un panneau de moins de 900 px, les colonnes passent l'une sous l'autre.
- PROVISOIRE (Q-K33) : le choix des deux chiffres pour chaque bâtiment ; les couleurs de la ligne d'état (vert, orange, rouge, neutre
  selon l'onglet et la santé) ; « Sur la base » suppose que le reste de la base ne change pas. Le Fonctionnement garde sa présentation
  actuelle ; le flux de gauche à droite de la maquette (entrées → machine → sortie) reste à faire.

**D589 · 06/12/2026 · Fonctionnement en circuit de gauche à droite** (conversation Code, en autonomie ; applique D577 et la
maquette v4 PC, planches « Fonderie » et « Raffinerie ») :
- **Fonderie, Façonneuse, Chantier** : un panneau « Plans » (badge de la ligue Worker à droite) en cinq colonnes : Chargé (chaque
  matière des plans, avec ce qui est chargé) → flèche (« minerai », « lingots », « matières ») → Plan (les plans, ce qu'ils prennent
  → ce qu'ils donnent ; puis « Nombre voulu » avec − et +, le grand bouton « Fabriquer », « De quoi en faire n ») → flèche
  (« lingots, scories », « pièces », « équipements ») → Son stockage (poids en grand, « sur … · plein à n % », son contenu, « Vider
  vers l'Entrepôt »). Au pied, l'aide. Une commande en cours garde son cadre (reste, barre, « Arrêter ») ; une commande finie se lit
  dans la ligne d'état.
- **Raffinerie** : « Ligne 1 » avec son badge (en marche / en attente) et « Lignes de raffinage · n » ; Entrée (ce qui est chargé,
  ou un cadre pointillé « Rien de chargé ») → « roches » → Raffinage (débit / capacité ; une carte illustrée par ligne, son débit, ce
  qui en sort en %) → « minerais, scories » → Son stockage. La ligne suivante, fermée, dessous.
- Sous 900 px de large (écran moyen, téléphone), les colonnes passent l'une sous l'autre, sans les flèches. Le cadre « Entrées /
  Sorties » d'avant ne reste qu'au Recycleur.
- PROVISOIRE (Q-K34) : les mots des flèches ; le débit d'une ligne de raffinage = celui de la machine partagé entre ses lignes
  chargées ; la colonne Chargé montre toutes les matières des plans, même verrouillés. Restent au dessin d'avant : Recycleur,
  Fusionneur, Foreuse, Spatioport, Quai, Périmètre, Commandement.

**D590 · 06/12/2026 · Recycleur, Fusionneur et Centre d'exploitation minière en circuit** (conversation Code, en autonomie ;
suite de D589, maquette v4 PC, planches « Recycleur », « Fusionneur », « Foreuse ») :
- **Recycleur** : panneau « Broyage » : Entrée (scories à broyer, et ce qu'il y en a dans l'Entrepôt) → « scories » → Broyeur
  (débit / capacité ; carte illustrée, ce qu'il en sort en %) → « broyé » → Ce qu'il récupère (son stockage, « Vider »). Puis le
  panneau « Modules · n / m » : l'emplacement du bras chargeur à gauche, l'interrupteur « Automatique » à droite.
- **Fusionneur** : panneau « Fusion » (badge ligue Worker) : les 10 cases à remplir, pleines selon ce qui est chargé (« q / 10 »)
  → « ×10 fusion » → Ce qui en sort (« Gen + 2 » quand rien n'est chargé ; sinon l'équipement obtenu et le bouton « Fusionner »).
  Une rangée par équipement chargé.
- **Centre d'exploitation minière** : un panneau par ligne (« Ligne 1 » et son badge en production / à l'arrêt / en attente ; « 3 / 6
  robots · +24 kg/h de roches brutes ») : Entrée (la source illustrée ; le choix des gisements dessous quand il y en a) → « roche »
  → Robots (une carte par robot, son débit ; les places libres « Poser un ROBX ») → « roches brutes » → Réserve (le poids des roches
  brutes dans l'Entrepôt, une barre, les quatre premières, « n autres », « Voir l'Entrepôt »).
- Pièces communes du circuit (client/src/pages/jeu/circuit) : Panneau, Circuit, ColonneTete, FlecheFlux, CarteMachine,
  BoiteStockage. La fiche technique (Reglage) ne garde que les chiffres.
- PROVISOIRE (Q-K35) : le débit d'une ligne de la mine = sa part du débit de la machine ; les robots arrêtés faute de CPU sont les
  derniers posés (« Arrêté · CPU ») ; la Réserve compte les roches brutes de l'Entrepôt (le minerai brut pendant la prise en main) ;
  « Gen + 2 » vient de la règle du Fusionneur. Restent au dessin d'avant : Spatioport, Quai, Périmètre, Commandement.

**D591 · 06/12/2026 · Spatioport, Quai, Périmètre et Commandement en panneaux v4** (conversation Code, en autonomie ; suite de
D589 et D590, maquette v4 PC) :
- **Spatioport** : panneau « Hangar · n / m », « Flottes possibles : n » à droite ; une carte par emplacement (« Emplacement libre ·
  un vaisseau de l'Entrepôt » en pointillés), puis l'emplacement fermé (« Spatioport niveau 10 ») ; l'aide au pied.
- **Quai** : panneau « Flottes à quai · n » ; sans flotte posée, un grand cadre pointillé « Aucune flotte posée à la base. » ;
  avec une flotte, le chargement d'avant (Entrepôt → soute) dans le panneau.
- **Périmètre** : panneau « Tourelles · n / m », « Pour en poser : prends-les dans l'Entrepôt. » à droite ; une carte par tourelle
  (photo, nom, MW, « posée ») et les emplacements libres en pointillés ; l'aide au pied.
- **Commandement** : panneau « Opérateurs · n / m » : les opérateurs (l'IA d'abord, les places libres) → « +n CPU · calcul » → CPU
  de la base (utilisé / total, part utilisée, ROBX actifs). Le même sur téléphone, l'un sous l'autre.
- PROVISOIRE (Q-K36) : la tête « Opérateurs » montre le CPU total de la base (IA comprise) ; les cartes d'opérateurs gardent leur
  forme d'avant (une ligne, pas une carte haute comme sur la maquette). Toutes les pages bâtiment ont maintenant le dessin v4 ; restent
  à reprendre de près : la Tour de drones (« bientôt ») et le Stockage de chaque bâtiment.

**D592 · 06/12/2026 · Onglet Stockage et Tour de drones au dessin v4** (conversation Code, en autonomie ; maquette v4 PC,
planches « Raffinerie · Stockage » et « Tour de drones ») :
- **Stockage** (tous les bâtiments qui en ont un) : panneau « Son stockage · poids / capacité », ce qu'il accepte à droite ; Ce qu'il
  garde (« n matières » ; une case par matière, photo, nom, quantité ; des cases vides en pointillés jusqu'à 8) → « vider » →
  Rempli (« n % » ; le poids sur la capacité, une barre, « Vider vers l'Entrepôt »). Au Chantier, l'aide rappelle ce qu'il fait
  gagner aux améliorations. Sur téléphone, l'un sous l'autre.
- **Tour de drones** : panneau « Drones · Bientôt » avec un grand cadre pointillé « Les drones arrivent bientôt. Son stockage reçoit
  les drones (bientôt). »
- PROVISOIRE (Q-K37) : 8 cases au moins (la maquette en montre 8) ; les cases ne s'ouvrent pas au clic ; « Vider vers l'Entrepôt »
  n'apparaît que s'il y a quelque chose. Toutes les pages bâtiment et leurs onglets ont maintenant le dessin v4.

**D593 · 06/12/2026 · Cadeaux d'adhésion des Raiders et des Supports** (conversation Code, en autonomie ; suite de D584, BIBLE §10) :
- **Raider** : un **Chasseur** offert à l'adhésion (BIBLE : « un pilote + un chasseur »). **Support** : un **Ravitailleur** offert
  (BIBLE : « un pilote + un vaisseau » ; le Ravitailleur va avec le ravitaillement). Une fois par compte et par ligue, comme les autres.
- Les avantages actifs des deux ligues restent « Bientôt » à la Chambre de Commerce : ils parlent de raids, de couverture, de
  réparation et de ravitaillement de flottes en vol, de Defense Steel et de CoyoTech, rien de tout cela n'existe encore dans le jeu.
- PROVISOIRE (Q-K38) : le choix du Ravitailleur ; pas de pilote ni de radar (ils n'existent pas encore au catalogue).

**D595 · 06/12/2026 · Carte Planète : Métropole, Capitale et Superviseur restent des symboles, même choisis** (Jonathan :
« je préfère que la Capitale soit un symbole plutôt qu'une image, même chose pour Métropole, et les Superviseurs », sur la maquette v4 PC) :
- Sur la carte, ces trois repères gardent leur forme (D118, D194, D198) à tous les zooms et dans tous les états ; jamais une image à leur place.
- Choisi : le symbole grandit un peu et prend un liseré et un halo cyan (le cyan ne sert qu'à la sélection). L'illustration n'apparaît
  que dans la fiche, dans le visiophone.
- PROVISOIRE : illustration de la fiche du Superviseur = Pixabay 7216478 (docs/IMAGES.md), en attendant les images de Jonathan (D526).
- Planches : « Repères de la carte » et « Teide entière en K » de la maquette v4 PC. Rien n'est encore codé.

**D596 · 06/12/2026 · Carte Planète : la horde et les dangers ont leurs symboles** (demande de Jonathan : « des symboles pour les hordes
qui se déplacent, les tempêtes, les incendies, les cyclones, les inondations, les éboulements, un énorme brouillard de guerre, les explosions » ;
validé : « oui, ça me va », sur la maquette v4 PC) :
- **Triangle = danger** : aucun autre repère de la carte n'a cette forme. Couleur du liseré = famille : Essaim (rouge #ff4d5e), Ciel,
  Feu, Eau, Sol ; pictogramme blanc dedans. La zone du danger est dessinée sous le symbole. Choisi : liseré cyan (comme D595).
- **Horde sauvage** : garde l'icône du jeu (bête rouge aux yeux jaunes dans un cercle rouge, lib/Repere.svelte, D548), fond plus sombre
  dans l'anneau pour qu'elle se détache du terrain ; tournée dans son sens de marche, trajet prévu en chevrons +10, +20, +30 min (D162).
- Ce qui bouge montre son trajet prévu en chevrons qui s'estompent, avec l'heure ; les noms viennent à partir de K4 (D171) ; la horde
  se voit à tous les zooms.
- Dangers : tempête, nuage magnétique, fumées de pollution, coulée, vers (déjà D151, D152, D167) ; **nouveaux** : cyclone, brouillard de
  guerre (grande brume grise qui cache tout ce qu'elle couvre), incendie, explosion, inondation, éboulement, séisme.
- Filtres de la carte (qui servent de légende) : deux cases de plus, Horde et Dangers.
- PROVISOIRE (Q-K40) : les **effets** des nouveaux dangers restent à décider ; « croise ta route » et « Contourner » de la fiche de la
  horde sont des propositions de la maquette. Planches « Dangers de la carte » et « Dangers en situation ». Rien n'est encore codé.

**D597 · 06/12/2026 · Vue Planète v4 : sur une ruche, « Envoyer » n'est qu'un bouton secondaire** (Jonathan : « oui secondaire »,
sur la planche K42 de la maquette v4 PC) :
- La fiche d'une ruche (zoom K42) garde son texte (« Ne pas approcher sans flotte armée ») ; « Envoyer : Buggy » y passe en bouton
  secondaire, jamais en bouton principal cyan. Le jeu le montre aujourd'hui en bouton principal : à reprendre en codant la vue.
- Les autres planches « Vue Planète » de la maquette v4 (fiche du repère dans le visiophone, barre des flottes D88, fiche de la flotte
  D83, grille des cases K, échelle, filtres qui servent de légende, cours du jour dans la fiche d'un gisement, visite de Méride) restent
  des propositions ; la planche « épave » aussi (D53, D59, D581).

**D598 · 06/12/2026 · Premier saut entre planètes : vendre son exotique sur Aliare ou Celean** (conversation Code, en autonomie ;
applique BIBLE §3.3, D55, D283, D284, D287 et D585 ; première marche de la voie du contrebandier, D581) :
- **Où** : seules **Aliare et Celean** (système d'Hélia) sont à portée ; les portes de saut vers Orvande et Kessir restent fermées
  (BIBLE §3.1). On vise l'une de leurs trois Métropoles.
- **Qui** : une flotte **qui vole** (ses véhicules terrestres dans la soute d'un transporteur), à l'arrêt n'importe où sur Teide, en jeu
  libre. **Durée** : elle suit les orbites (Aliare 1 à 3 h, Celean 1 h 30 à 4 h 30, sans hasard) ; 2 min de charge en plus.
  **Carburant** : 20 kg par vaisseau et par heure de saut, pris dans la soute. On ne part qu'avec de quoi faire l'aller **et** le
  retour : personne ne reste coincé sur l'autre planète.
- **Pendant le saut** la flotte n'est sur aucune carte de surface ; on ne peut ni la déplacer ni la décharger.
- **En escale**, sur la page de la flotte : « Vendre la soute au Sellr de <ville> » vend tout ce qu'il rachète, sans cargo ni course,
  avec la taxe de l'Imperium (20 %) ; l'exotique d'une autre planète se paie 7,50 TX/kg (D287, stock encore vide). Exemple vérifié :
  100 kg de téidite à Cendrelune = 750 TX − 150 TX de taxe = **600 TX**. Le carburant reste à bord. Puis « Rentrer à la base » :
  un nouveau saut, la flotte se pose à la base.
- **Alerte (D284)** : une flotte qui apporte l'exotique d'une autre planète déclenche une alerte chez les habitants de la planète
  visée, sauf si elle n'a que des **Furtifs**. La page de la flotte le dit.
- PROVISOIRE (Q-K39) : durées, période des orbites, carburant ; personne n'intercepte encore (pas de bots ni de joueurs sur Aliare) ;
  pas de zone des étrangers à 30 min de la Métropole (D288) ; stock d'exotique de la Métropole toujours vide (pas de stock partagé
  entre joueurs) ; pas d'achat en escale à l'écran (le moteur le permet) ; pas de taxe du Parlement (D290) ; la vue Espace ne montre
  pas encore les flottes en saut ; contrebande au retour (Superviseurs, Avis de Recherche, §11.4) pas encore.

**D599 · 06/12/2026 · Interception par les bots à l'approche d'une Métropole étrangère** (conversation Code, en autonomie ; suite
de D598, applique D40, D284, D288, Q-EXO4 à Q-EXO6 ; pas encore de système de combat) :
- **L'approche** : après le saut, toute flotte venue d'ailleurs se pose sur une zone des étrangers et vole encore **30 min** jusqu'à
  la Métropole (D288). L'arrivée affichée la compte.
- **Le risque** : seulement si l'alerte est donnée (exotique d'une autre planète à bord, pas tout en Furtif). 20 % + 10 % par tonne
  d'exotique, au plus 80 % ; la puissance de feu de la flotte le divise (× 100 / (100 + puissance)). Affiché avant le départ pour
  chaque planète, puis pendant le vol. Exemple : 1 t de téidite, aucun canon : 30 %.
- **L'issue** : un tirage fixé par le saut (heure de départ, ville, flotte), le même à chaque lecture : on ne peut pas le rejouer.
  Interceptée : la flotte **perd toute sa soute** (carburant compris) et elle est **rapatriée** à la base (D40), sans carburant à
  payer. La page de la flotte le dit (« Interceptée en approche de Ferrocq · Aliare par les bots de la planète : soute perdue (…) »)
  jusqu'au saut suivant.
- PROVISOIRE (Q-K41) : les chiffres ; pas de dégâts aux vaisseaux (la réparation des vaisseaux n'existe pas encore) ; un seul tirage,
  pas de combat ni de replay ; le butin ne va à personne (les bots ne sont pas des bases) ; pas de choix de la zone d'atterrissage ;
  l'escorte compte par sa puissance de feu (équipement de combat), pas encore par la couverture Support.
