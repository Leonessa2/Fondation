# Décisions D1 à D149 — conversation principale (terminée le 03/12) + Interface D140-D149

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.

### Plage D150 à D199 : réservée à la conversation « Cartes des planètes » (01/12/2026)

**D1 · 28/11/2026 · Technologie : Svelte + TypeScript (interface), Rust (serveur), PostgreSQL (base).**
C'est la pile décrite dans tes notes. Rust est très strict : il refuse beaucoup d'erreurs avant même que
le jeu tourne, ce qui protège l'économie (pas de TX dupliqués). Bonus : la version Steam se fera avec Tauri,
lui aussi en Rust.

**D2 · 28/11/2026 · OGameX sert de référence, pas de base de code.**
OGameX (licence MIT, donc réutilisable commercialement) est en PHP/Laravel et suit le modèle OGame
(métal/cristal/deutérium, galaxies, lunes). Fondation s'en éloigne trop (une planète en grille, modules,
équipage, compagnies, livraisons) : adapter coûterait plus cher que repartir proprement. On y puise les
formules (files de construction, temps de vol) et son moteur de combat Rust comme point de départ.

**D3 · 28/11/2026 · Monnaie unique : le TX.**
Tes notes le demandent ; le texte de Nyne parle d'une monnaie par planète — on ne le suit pas sur ce point.
Conséquence : pas de change entre planètes ; la « finance » du jeu = la bourse des compagnies.

**D4 · 28/11/2026 · Adresse : fondation.digitalcollectible.net**, plus un sous-domaine de test.
Hébergement sur le VPS existant via Coolify ; la construction se fait sur GitHub Actions
(le VPS, 2 cœurs / 8 Go, ne compile pas le Rust).

**D5 · 28/11/2026 · Un seul projet Claude jusqu'à la phase 3**, découpage ensuite (voir ORGANISATION).

**D6 · 28/11/2026 · Documents en local** dans le dossier Fondation (même logique que le réseau VeVe).

**D7 · 28/11/2026 · Avancer par tranches jouables** (maquette → socle → boucle solo → …), pas tout d'un coup.

**D8 · 28/11/2026 · Le serveur décide de tout.** L'interface n'affiche que ce que le serveur valide ;
chaque achat est une transaction tout-ou-rien.

**D9 · 28/11/2026 · Applications : web d'abord.** Mobile (Capacitor ou Tauri) et Steam (Tauri) emballent le
même jeu en phase 9 ; aucun code séparé à maintenir.

**D10 · 28/11/2026 · Les noms et images tirés d'autres jeux sont provisoires.**
«Zergs», «Protoss», «Ver de Nydus», images de Nyne/SpaceOrigin : remplacés avant toute ouverture publique.
Les 2 Assembleurs des notes : le second devient provisoirement «Fusionneur».

**D11 · 28/11/2026 · Nom : Fondation** (« Astronova » écarté pour l'instant).

**D12 · 28/11/2026 · La biomasse hostile s'appelle l'Essaim.**

**D13 · 28/11/2026 · Économie sans « payer pour construire ».** Tout en TX. Airtight Construction mise de côté ; Open Security gardée.

**D14 · 28/11/2026 · SAM = 0 %**, comme tout le reste : aucune destruction pour l'instant.

**D15 · 28/11/2026 · Lancement : 1 monde, 2 planètes, 50 joueurs réels max, complété par des bots** qui simulent des joueurs
(ils minent, commercent, attaquent, parlent un peu sur le Canal Radio). Conséquence : les bots deviennent une pièce
du serveur dès la phase 3.

**D16 · 28/11/2026 · Durée du contenu : ~1 mois jusqu'au dernier chapitre**, ensuite plus de nouveaux bâtiments/unités.
Les coûts et durées seront calibrés sur ce rythme.

**D17 · 28/11/2026 · Interface (retours maquette v1)** : Canal Radio = tchat planétaire + notifications de la base +
infos de la planète (Angie, compagnies), avec la saisie dans le panneau ; colonne « possessions » (Résumé, Base, flottes) ;
3 vues (Espace, Planète, Composant) ; menu déroulant par bâtiment ; coin bas-droite = Discord + smartphone (apps) ;
avatar dans la barre du haut pour le compte ; palette harmonisée.

**D18 · 28/11/2026 · Spatioport** : le joueur débute avec **2 emplacements de flotte**, puis +1 tous les 10 niveaux.

**D19 · 28/11/2026 · Les Purificateurs** (ex-«Protoss») ; planètes de départ **Teide et Aliare**.

**D20 · 28/11/2026 · Direction artistique v3** : interface « verre » transparente sur image de fond (esprit Nyne),
barre noire en bas (saisie du Canal Radio, fil NNN, Discord, smartphone), carte de surface texturée avec vrai zoom,
vue Espace en 3D animée. Images provisoires : libres de droits ou générées par le code, jamais celles d'autres jeux.

**D21 · 28/11/2026 · Chaîne de production façon Satisfactory** : Exploitation → Raffinerie (2 minerais + déchets)
→ Fonderie (lingots) → Façonneuse (pièces mécaniques) → Assembleur (pièces complexes). Recettes au choix, débits par minute,
tapis entre machines, goulots d'étranglement. Noms des minerais et pièces provisoires.

**D22 · 28/11/2026 · Piste « base vivante » à l'essai** : crainte qu'un jeu tout en fenêtres rebute une partie du public.
Maquette indépendante à la Space Origin : vue isométrique de l'intérieur de la base, on clique un bâtiment pour ouvrir
sa fenêtre ; tapis animés, robots, cargos, cycle jour/nuit, bulles à collecter, liste « À faire » pour toujours avoir
une action à mener. À trancher par Jonathan après essai : https://claude.ai/artifact/Xr16rJm99DNsdA7hG7AN5i

**D23 · 29/11/2026 · Capitale (pistes provisoires pour Q7)** : 5 onglets — **Parlement** (cycle de 7 jours : J1–J3 propositions
et débat sur la fréquence de la Capitale, J4–J6 vote modifiable, J7 promulgation ; quorum 30 % des citoyens actifs, sinon
la règle actuelle reste), **Décrets** (ordres de l'Impératrice et d'Angie, non votés, durée limitée, + registre des lois),
**Chantiers planétaires** (financés par le Trésor et les dons des colons en TX ou en pièces fabriquées ; rapportent des points
de **civisme** : badge et classement), **Effort de Guerre**, **Classements** (colons, chaque ligue, civisme, drapeaux).
L'ambassade (ambassadeur + suppléant), les aides publiques et le Trésor sont affichés dans l'onglet Parlement.

**D24 · 29/11/2026 · Ligues (avantages provisoires, à équilibrer)** : chaque ligue a 4 avantages, des objets offerts une seule
fois par compte (gardés si on part), des objets réservés, une compagnie réservée et un **contrat de la semaine**.
Changement de ligue : une fois tous les 7 jours ; en partant, les objets réservés deviennent inutilisables.
Worker reçoit à l'adhésion 2 ROBX v2 + un plan (les notes disaient « à définir »). Trader : compagnie réservée
**Leviathan Logistics** (proposition).

**D25 · 29/11/2026 · Vocabulaire du combat aligné sur « jamais détruit »** (§6.4) : rapport et historique parlent
d'appareils **neutralisés** (0 %) et de **réparations**, plus de « pertes » ni de « détruit ».

**D26 · 29/11/2026 · Base vivante = 4e vue « Base » en vraie 3D** (Three.js, modèles faits par le code en attendant de vrais modèles),
à côté d'Espace, Planète et Composant ; toutes les fenêtres restent réunies dans la vue Composant. Pourquoi : immersion demandée par Jonathan,
sans perdre l'ergonomie des fenêtres. Une qualité graphique « jeu du commerce » demandera plus tard des modèles 3D faits par un artiste.
À suivre : même logique pour la Métropole, la Capitale et les cases de la carte.

**D27 · 29/11/2026 · Modèles 3D = packs fournis par Jonathan** (`Assets 3D/`, SciFiWorlds en priorité, SciFiSpace pour l'espace)
pour la base vivante, la carte Planète et la vue Espace, afin que tout ait le même style. Remplace les modèles faits par le code (D26),
jugés trop laids. Seules les créatures de l'Essaim restent faites par le code faute de modèles. Les packs restent à usage interne (maquette privée).

**D28 · 29/11/2026 · Le Quai devient un bâtiment à part** (demande de Jonathan, découpage tranché par Claude) : le **Spatioport** gère
l'atterrissage et les emplacements de flotte ; le **Quai** charge et décharge entre l'Entrepôt / le Hangar de la base et la soute
d'un vaisseau ou d'une flotte. Niveau du Quai = débit (ex. 120 unités de volume / min) et nombre de postes (2, puis 3 au niveau 10).
Pour une flotte : **répartition automatique** (selon la place libre de chaque vaisseau) ou **au détail** (vaisseau par vaisseau).
Le vaisseau est immobilisé pendant le transfert. Sur le terrain, l'échange entre deux flottes passe par le module **Quai mobile**.

**D29 · 29/11/2026 · On peut voir la surface d'une autre planète** depuis la vue Espace (bouton « Vue surface ») : Métropoles,
Capitale, Superviseurs et colonies rivales visibles ; espionner permis, attaquer une colonie toujours réservé au grade Major.
Couleur d'Aliare = **orange #e0803a** partout (comme la vue Espace) ; biome d'Aliare = désert ferreux balayé par les tempêtes de sable.
Noms provisoires des Métropoles d'Aliare : Cendrelune, Ferrocq, Haute-Rouille ; gouvernement : Consortium Varn.

**D30 · 29/11/2026 · Vues immersives en isométrique « fausse 2.5D » partout** (Base, Métropole, Capitale, Superviseur ; réponse à Q14).
Grille carrée vue en biais (style Clash of Clans), couches de parallaxe seulement pour le ciel et le décor lointain.
La 3D temps réel (Three.js) n'est **pas** retenue pour le jeu final : plus lourde et plus risquée sur mobile.
Images des bâtiments : on **photographie les modèles 3D de Jonathan** sous un angle et une lumière fixes, puis il les **personnalise avec
une IA** ; chaque niveau de bâtiment = une image, regroupées en planches (sprites). Licence des packs à vérifier avant la sortie.
Conséquence : la maquette « base vivante » (3D, autre conversation) reste un banc d'essai du gameplay (placement, tower defense, vie de la base),
pas la technologie finale.

**D31 · 29/11/2026 · Le plan de la base compte seulement contre les attaques au sol** (réponse à Q15) : unités au sol et véhicules
terrestres doivent traverser la grille (murs, tours, pièges) ; les flottes aériennes l'ignorent et se battent par échanges simultanés
(défense sol-air, couverture Support, §11.2). L'Essaim attaque au sol.

**D32 · 29/11/2026 · Attaques au sol façon Clash of Clans** : une **nouvelle catégorie d'unités au sol** (fantassins, blindés, drones terrestres),
produite par un bâtiment dédié (nom provisoire : **Caserne**), en plus des véhicules à modules. L'attaquant **pose ses unités** où il veut au bord
de la base, elles avancent seules ; le serveur calcule tout (D8) et le défenseur voit le **replay** plus tard. Bâtiments jamais détruits :
« hors service » puis réparation (comme D25).

**D33 · 29/11/2026 · Écran d'accueil = vue Base isométrique** ; **mobile en portrait partout** (la vue Base se recadre en hauteur).

**D34 · 29/11/2026 · Rythme « rapide puis plus long »** : constructions en minutes au début, puis en heures ; il reste toujours une
petite action à faire (récolter, vendre, réparer, charger au Quai).

**D35 · 29/11/2026 · Raids coordonnés (« trains ») et sécurisation par la planète** (règle de Jonathan, mise en forme par Claude ;
chiffres provisoires) :
1. La base a un **état en %** ; sa puissance défensive suit cet état (base à 50 % = défenses à 50 %).
2. Dès la **première salve** d'une attaque (aérienne ou au sol), la planète dépêche ses **forces de sécurité** (message RP d'Angie) :
   elles arrivent au bout d'**1 minute**. Pendant cette **fenêtre d'1 minute**, d'autres colons peuvent enchaîner leurs salves (le « train »).
3. Chaque salve : l'attaquant inflige des dégâts à la base et subit la riposte des défenses, calculée sur l'état **actuel** de la base.
   Le 2ᵉ assaillant prend donc moins de coups que le 1er.
4. Un assaillant peut repasser dans la fenêtre tant que sa flotte n'est pas à 0 %.
5. **Pillage** : possible quand la base est très basse ; on vole du **minerai brut ou raffiné, jamais de TX** (précisé par Jonathan le 29/11) ;
   la quantité dépend de l'état de la flotte qui pille et de sa place en soute ; le total d'un raid reste plafonné par le décret impérial
   (**25 % du minerai stocké** par la base), partagé dans l'ordre des salves.
6. À l'arrivée des forces (fin de la minute) : si la base est tombée à **0 %**, elle est **sécurisée** et n'est **plus attaquable par les joueurs**
   pendant un moment (provisoire : **8 h**), le temps de se réparer. Si elle n'est pas tombée à 0 %, pas de protection,
   mais chaque assaillant garde son délai avant de revenir.
7. Rapport de combat commun à toute l'attaque (toutes les salves, dans l'ordre), visible par tous les participants.
L'Essaim n'est pas concerné par la sécurisation (il suit ses propres vagues), mais une base à 0 % ne peut pas descendre plus bas.

**D36 · 29/11/2026 · L'état de la base = moyenne des états de ses bâtiments** _(précisé par D130 : × structure, rendement au carré)_ (règle de Jonathan) : chaque bâtiment a son propre état en %.
Faire tourner un bâtiment **en surcadence ou en surcharge** l'use : son état descend (cadence 150 % → bâtiment à **90 %**), ce qui baisse
aussi un peu l'état de la base. Moyenne **pondérée** (choix de Claude) : Poste de Commandement ×3, défenses ×2, autres ×1.
Un bâtiment touché par une attaque perd de l'état ; on le répare (jamais détruit, D25).

**D37 · 29/11/2026 · Unités au sol jamais tuées** (choix de Claude, cohérent avec « jamais détruit ») : mises hors de combat, elles reviennent
**blessées** et passent par l'**infirmerie** de la Caserne avant d'être de nouveau disponibles. Premières unités (noms provisoires) :
Fantassin, Grenadier (brise-murs), Blindé, Drone sapeur (saute les murs, désamorce les pièges), Médic (Caserne niv. 2).
La Caserne a un nombre de **places** (chaque unité en occupe 1 à 5).

**D38 · 29/11/2026 · La maquette « base vivante » (3D, autre conversation) est arrêtée** : elle a servi de test de rendu 3D.
La vue Base est maintenant suivie ici, dans la maquette principale (brique **IsoBase**, isométrique, D30).

**D39 · 29/11/2026 · Équipage scénarisé** : on n'achète pas son équipage, on le gagne par les **chapitres** (ex. le premier membre est
récupéré dans un **camp de pilleurs**, un autre au **Tiki Bar** lors d'un événement scénarisé). Plus tard, le joueur pourra **former des
androïdes** à placer dans ses vaisseaux pour optimiser ses flottes.

**D40 · 29/11/2026 · Les fréquences servent de canaux, et les flottes y laissent une trace** : pas de canal d'escouade à part ;
pour s'organiser (raids coordonnés), les joueurs se donnent une **fréquence** (réglage du Canal Radio). Les **déplacements de flotte
émettent sur les fréquences** : les **radars de la planète** et la **ligue Support** peuvent les repérer.
**Interception** : envoyer sa flotte attaquer une flotte **en vol** (vers un point, une base, une Métropole ou la Capitale) pour baisser
son état et faire échouer son attaque. Un vaisseau mis à **0 % par une interception perd le contenu de sa soute**
(le reste de la règle « jamais détruit » s'applique : rapatriement, réparation).

**D41 · 29/11/2026 · Bots indiscernables** des joueurs (choix de Jonathan). Note de Claude : prévoir une phrase générale dans les CGU
(« le monde comprend des colons simulés ») pour rester honnête sans casser l'immersion.

**D42 · 29/11/2026 · Écoute des fréquences** : n'importe qui peut se caler sur une fréquence s'il la trouve. Le **Centre d'espionnage**
brouille ou protège la sienne et permet d'en scanner d'autres.

**D43 · 29/11/2026 · Alerte d'interception** (règle de Jonathan, complétée logiquement par Claude) :
- Le joueur pris en chasse **voit l'intercepteur et reçoit l'alerte** seulement s'il a un **composant de détection** dans son vaisseau
  (radar, module dédié), ou si un **Superviseur de sa planète** repère l'ennemi (cas d'un ennemi venu d'une autre planète).
- Il **ne peut pas échapper** à un poursuivant **plus rapide**, sauf s'il **rentre à sa base avant le point d'interception**
  (le serveur compare les deux temps d'arrivée). Changer de cap ne sert à rien face à plus rapide.
- Sans détection, il découvre l'interception au rapport de combat.

**D44 · 29/11/2026 · Visa d'une semaine et inactifs** (règle de Jonathan) :
- Chaque joueur a un **visa de 7 jours**, renouvelé à chaque connexion.
- Visa expiré : la base **tombe à 0 %** et la **réparation automatique ne se lance plus** ; elle ne bénéficie plus de la sécurisation (D35).
- Quand les inactifs sont nombreux, un **événement planétaire** se déclenche : les colons **larguent des bombes** sur ces bases pour
  récupérer **des matériaux à recycler et des objets**.
- Les **comptes de bots** deviennent eux aussi inactifs au bout d'un moment et de **nouveaux bots** prennent leur place : cycle sans fin.
- Retour d'un joueur inactif (choix de Claude) : il renouvelle son visa et doit réparer sa base lui-même ; ce qui a été récupéré par les autres est perdu.

**D45 · 29/11/2026 · Serveurs à durée limitée** : une **trame narrative** concernant tout le système solaire **conclut le serveur**
au bout de **3 à 6 mois**, puis le monde est **remis à zéro**. Le parcours personnel (chapitres, ~1 mois, D16) se joue à l'intérieur.
Proposition de Claude : badges et hauts faits conservés d'un serveur à l'autre ; classement final de fin de serveur.

**D46 · 29/11/2026 · La 4e vue s'appelle « Lieu »** (choix de Claude après l'audit) : « Base » était à la fois une possession et une vue.
Ordre de zoom : **Espace → Planète → Lieu → Composant**. La vue Lieu montre la base, et plus tard la Métropole, la Capitale, un Superviseur.
La possession « Base » ouvre la vue Lieu. Gris les plus pâles remplacés pour la lisibilité (contraste ≥ 4,5:1). Détail : `docs/AUDIT-MAQUETTE.md`.

**D47 · 29/11/2026 · Progression libre, technologies débloquées par l'histoire** (règle de Jonathan) : le joueur développe sa base
et avance dans l'histoire **quand il veut**. Il est seulement **bridé par les technologies** : c'est l'histoire (les chapitres) qui
débloque l'accès à **de nouveaux magasins, des plans, et l'autorisation de construire un nouveau bâtiment**.

**D48 · 29/11/2026 · Fenêtre de transmission** (demande de Jonathan, style « communication entrante ») : petite fenêtre **en haut à droite**
de chaque vue, qui apparaît quand une télécommunication arrive : portrait animé (Angie, Cmdt Varek, NNN, décret de l'Impératrice),
texte qui s'écrit, boutons Suivant / action, et **reportage vidéo NNN** (ex. invasion de l'Essaim). Sert surtout au tutoriel et aux événements.
Une fois fermée, un petit bouton « Transmissions » permet de la revoir. Brique commune `Transmission` (PC et mobile).

**D49 · 29/11/2026 · Contenu du Résumé** : avancement dans l'histoire (chapitres et ce qu'ils débloquent), **mission en cours** à faire,
**Effort de Guerre**, et les **demandes de l'Empire** (Impératrice, Capitale, Parlement, Angie). Les badges, l'équipage et le hangar restent dessous.

**D50 · 29/11/2026 · Coque mobile commune** (choix de Claude, issu de l'audit) : en-tête avec **bouton Canal Radio** (compteur de non-lus)
et visa ; barre du bas à **5 onglets** (Espace · Planète · Lieu · Composant · Téléphone). Briques `MobileHaut` et `MobileBas`.

**D51 · 29/11/2026 · Barre d'ordres de flotte dans la vue Planète** (demande de Jonathan) : en bas au centre de la carte sur PC,
bouton **ORDRES** au centre en bas sur mobile (feuille qui monte). On y choisit la flotte présente sur cette planète, puis une **cible** :
clic sur la carte (toucher après « Viser » sur mobile), **coordonnées tapées** (K421 / C222) ou le repère sélectionné.
Ordres : **Déplacer · Attaquer · Immobiliser · Rentrer · Récupérer en soute · Hyperespace**, plus les **compétences de l'équipage**.
Les flottes absentes de la planète sont listées « Ailleurs » avec un lien vers la vue Espace. Remplace l'« écran Ordre de mission »
de l'audit (restent à faire : espionner, couvrir un allié).

**D52 · 29/11/2026 · « Attaquer à ces coordonnées »** (choix de Claude) : on attaque **ce qui s'y trouve**. Une colonie → raid ;
une base abandonnée → bombardement (Opération Ferraille) ; un point sur la route d'une flotte → **interception**, refusée si on
n'y arrive pas avant elle ; rien → **embuscade** (la flotte attend en posture d'attaque et engage la première flotte hostile qui passe).
Toujours un **résumé à confirmer** : défense connue ou non (espionner d'abord), butin limité par la soute, fenêtre d'1 minute (D35).

**D53 · 29/11/2026 · Récupérer en soute, immobiliser** : « Récupérer » s'allume quand la flotte est **arrêtée sur une ressource**
(épave, point d'intérêt repéré) ; n'importe quel équipage peut le faire, dans la limite de la place en soute ; on décharge ensuite au Quai.
« Immobiliser » arrête la flotte sur place : immobile, elle peut échanger sa cargaison avec une autre de ses flottes (Quai mobile)
ou être réparée sur place.

**D54 · 29/11/2026 · Compétences d'équipage = interrupteurs avec jauge de fatigue** (choix de Claude) : Navigation (Graham,
131 → 145 km/h) et Cartographie (Charly, repère des points d'intérêt le long du trajet). La jauge baisse pendant l'usage ; à 0 %
la compétence s'éteint jusqu'au **repos à la base**. Le joueur peut couper une compétence pour économiser son équipage.

**D55 · 29/11/2026 · Saut hyperspatial (règles provisoires, choix de Claude)** : on choisit la planète (Celean verrouillée), puis
l'**heure de départ** avec un simulateur sur 48 h (courbe de durée, meilleur moment) : départ, durée, arrivée, carburant.
Conditions affichées une par une : **moteur de saut** (tous les vaisseaux n'en ont pas : la Sentinelle ne saute qu'embarquée dans un
porte-vaisseaux) · **état ≥ 50 %** · **carburant** suffisant (il dépend de la durée, donc de l'heure) · **hors combat et non poursuivie** ·
destination ouverte. Le moteur **se charge 2 min sur place** (la flotte est interceptable). Départ immédiat ou **programmé**.
Pendant le saut, la flotte **quitte la vue Planète** et n'apparaît que dans la **vue Espace** ; sur la planète d'arrivée on ne voit que
son **point de sortie prévu**.

**D56 · 29/11/2026 · Échelle provisoire de la carte** (choix de Claude, pour que les durées se tiennent) : la carte d'une planète
fait **320 × 200 km** (1 unité de coordonnée = 200 m). Le Buggy à 145 km/h traverse la carte en ~2 h ; un raid à 180 km/h
parcourt 20 km en ~7 min. Toutes les durées de la maquette sont calculées ainsi (la démo est accélérée).

**D57 · 29/11/2026 · Réflexes de jeu de stratégie sur PC** (réponse de Jonathan) : en plus du clic gauche qui place la cible,
**clic droit sur la carte = y aller tout de suite**, et touches **D** (déplacer), **A** (attaquer), **R** (rentrer), **I** (immobiliser),
**Échap** (fermer le résumé ou le panneau de saut). Le saut part **de n'importe où** sur la carte (Q16 confirmée, D55).

**D58 · 29/11/2026 · La Mule est la Flotte 2** (choix de Claude, validé par « fais tes améliorations ») : elle occupe le 2e emplacement
de flotte, en hyperespace vers Aliare. Les 2 emplacements sont donc pris ; le 3e vient au Spatioport niveau 10. Le Quai montre le Cargo
et la Sentinelle à quai (hangar). Possessions, mobile, Flottes, Espace et Planète alignés.

**D59 · 29/11/2026 · File d'ordres** (choix de Claude) : bouton « ⛓ Enchaîner » dans la barre d'ordres (PC et mobile). Activé, chaque
Déplacer / Récupérer / Rentrer / Couvrir s'ajoute à la suite (ex. épave → récupérer → rentrer) et s'exécute seul, même joueur absent.
Un ordre direct vide la file. Une attaque ne s'enchaîne pas (elle se confirme).

**D60 · 29/11/2026 · Couvrir un allié** : tout colon peut envoyer une flotte en couverture chez un colon de sa planète ; elle défend
sa base en cas d'attaque. Seules les flottes de la ligue **Support** touchent la prime de la planète (cohérent avec 11.3).

**D61 · 29/11/2026 · Espionner** : bouton sur la base d'un colon ; un drone part du Centre d'espionnage, le rapport arrive dans le
Canal Radio / Journal, et le résumé d'attaque affiche alors la défense connue au lieu de « défense inconnue ».

**D62 · 29/11/2026 · Rendu de la vue Lieu** (choix de Claude) : le décor est dessiné par le jeu (texture de roche volcanique, falaises
à strates, rivière de lave à croûte avec halo et cascade, plaques métalliques, routes et pont, rochers et cristaux en relief, cratères,
nids de l'Essaim, ombres des bâtiments, câbles d'énergie) et une couche animée (courant de lave, braises, fumées des cheminées et des
bâtiments abîmés, lampadaires, balises, impulsions dans les câbles, cendres). Les bâtiments restent des images (à remplacer par les
rendus de tes modèles, D30). Règle technique : pas d'animation d'entrée sur un bloc d'une page qui se met à jour en continu.

**D63 · 29/11/2026 · Pas de ligne de production** (règle de Jonathan, corrige D21) : il n'y a **pas de tapis** entre les machines.
Chaque machine **puise ses entrées dans l'Entrepôt** et **y dépose sa production**. Le goulot d'étranglement vient du stock disponible
et de ce que la base produit par minute : si une entrée manque, la machine ralentit puis s'arrête. La page « Ligne de production »
de la maquette est périmée (gardée, marquée PÉRIMÉ).

**D64 · 29/11/2026 · Fenêtre de réglage d'un bâtiment, façon Satisfactory** (demande de Jonathan) : un clic sur un bâtiment de la vue
Lieu ouvre sa fenêtre. Pour une machine (Raffinerie, Fonderie, Façonneuse, Assembleur, Atelier) : état de marche et productivité,
**recette** au choix (liste ; les recettes verrouillées indiquent le chapitre qui les débloque, D47), **entrées et sorties avec débit par
minute** et stock de l'Entrepôt (avec l'autonomie), cycle animé, **cadence de 10 à 250 %** avec **modules de cadence** (3 emplacements,
chaque module +50 % au-delà de 100 %), énergie consommée, **veille**, amélioration / rétrogradation (80 %), état du bâtiment
(la surcadence l'use, D36). Centrale, Foreuse, Entrepôt, Commandement, Spatioport, Quai, Caserne, Espionnage et défenses ont leurs
propres réglages (production d'énergie et autonomie, robots, capacités, cible prioritaire, brouillage…). Une seule brique `Reglage`
sert partout. Façonneuse et Assembleur ajoutés à la base de démo.

**D65 · 29/11/2026 · La vue Composant regroupe tous les réglages** (règle de Jonathan) : PC = liste des bâtiments par famille à gauche,
fenêtre de réglage à droite ; mobile = liste, on touche un bâtiment pour déplier ses réglages. Inventaire Entrepôt / Hangar en bas.

**D66 · 29/11/2026 · Vue Planète plus légère** (demande de Jonathan) : le panneau d'information n'apparaît **qu'au clic** sur un repère
(fermeture par ✕ ou clic dans le vide) ; la **carte globale se replie** ; sur une base, bouton **« Vue Lieu »** : la sienne ouvre la vue Lieu,
celle d'un autre colon ouvre une **visite en lecture seule** (plan d'après le dernier rapport d'espionnage, pas de réglages).

**D67 · 29/11/2026 · Barre d'ordres allégée, une flotte par onglet** (choix de Claude après la remarque de Jonathan) : onglets
Flotte 1 / Flotte 2 (vignette, état, point de couleur) ; une ligne « cible » compacte (saisie de coordonnées à la demande) ; 7 ordres en
icônes ; équipage et « enchaîner » en petits boutons ; messages masquables. Une flotte absente de la carte (saut, autre planète) affiche
seulement où elle est et le lien vers la vue Espace.

**D68 · 29/11/2026 · Barre du haut et raccourcis** (règles de Jonathan) : le **visa n'est plus dans la barre du haut**, seulement dans le
Résumé. Bouton **Métropole : clic = la plus proche** de la base (Port-Sélène), **survol = liste complète** (sur mobile : petit bouton ▾).
Sur la carte, Port-Sélène et Hautbourg échangent leur place pour que la plus proche soit bien Port-Sélène. **Transmissions retirées des
pages pour l'instant** (D48 en pause, la brique reste prête).

**D69 · 29/11/2026 · Liste « À faire » dans la vue Lieu** (proposition P1 de l'audit) : encart orange sous l'état de la base (replié
par défaut sur mobile). Il liste ce qui demande une action (bâtiment abîmé, machine ralentie et sa cause, entrepôt plein, défense
entamée, machine en veille) ; un clic ouvre directement la fenêtre de réglage du bon bâtiment. Absente pendant une visite.

**D70 · 29/11/2026 · Messages du Canal Radio cliquables** (proposition P1 de l'audit) : un message lié à une action ouvre l'écran
concerné (raid → carte, entrepôt plein → réglages, Sellr → Métropole, Mule → Espace…), avec un petit libellé « CARTE › », « RÉGLER › »
qui s'éclaire au survol. Les messages de tchat entre joueurs restent du texte.

**D71 · 29/11/2026 · Construire au doigt, en deux temps (mobile)** : sur téléphone, toucher le terrain ne pose plus le bâtiment
tout de suite. Le premier toucher place un fantôme vert (libre) ou rouge (occupé) ; une barre « ANNULER / CONSTRUIRE ICI » confirme.
Toucher une autre case déplace le fantôme. Raison : sur un écran tactile, un glissement pour se déplacer se confond facilement avec un toucher,
et un chantier lancé par erreur coûte des Hyperblocs. Sur PC, le clic pose directement (la souris montre déjà le fantôme).

**D72 · 30/11/2026 · Page Métropole réorganisée (PC)** : en-tête plus court (nom, trajet depuis la base, 4 chiffres) ; à droite une colonne
« **Vos affaires ici** » (livraisons en cours avec barre d'avancement, abonnement, ligue), la **Bourse** séparée et légendée (cours de l'action,
variation du jour) et « **Pas ici · ailleurs sur Teide** » (compagnies absentes et où les trouver) ; au centre, l'annuaire des compagnies en cartes
**opaques** (image à gauche, une ligne de chiffre utile au service, bouton) ; un **conseil** jaune quand une compagnie répond à la situation du joueur
(entrepôt plein → Sellr, raid en approche → Open Security) ; compagnies verrouillées grisées avec leur raison (ligue, chapitre).
Raison : l'ancienne page alignait 12 cartes identiques et transparentes (texte peu lisible), les cours de bourse sans légende passaient pour des prix,
et rien ne disait au joueur ce qu'il avait en cours dans la ville. Catalogue aligné sur le mobile : Latter Electronics s'ouvre au chapitre 3, CoyoTech
réservée Support, Defense Steel = « votre ligue » (Vasco est Raider).

**D73 · 30/11/2026 · La Métropole est une vitrine ; chaque compagnie a sa page** (demande de Jonathan, remplace en partie D72).
La page Métropole ne vend rien : c'est un catalogue d'enseignes rangées par **quartiers** (Quartier marchand, Zone industrielle, Arsenal,
Promenade), une enseigne phare plus grande par quartier. Cliquer une enseigne ouvre **sa page dédiée** (brique « Compagnie ») : bandeau,
slogan, chiffres, puis ses **services** (quantité, prix, bouton d'action, confirmation). Comptoir et Chambre de Commerce gardent leurs pages
existantes. Une enseigne verrouillée (ligue, chapitre) se visite mais n'achète pas.
**Le cours des compagnies n'est visible que par la ligue Trader** (sur les enseignes et dans la page de la compagnie) ; Vasco est Raider,
il ne le voit pas (réglage « ligue » de la maquette pour montrer la vue Trader). « Vos affaires ici » et « Pas ici » sont retirés.

**D74 · 30/11/2026 · Vue Lieu sans « État de la base » ni « À faire »** (PC et mobile, demande de Jonathan ; remplace D69 et l'affichage de D36).
La vue Lieu montre la base, la construction et le replay ; le compte à rebours de l'Essaim reste sur PC. Les signaux passent par la vue
Composant (pastilles de couleur) et le Canal Radio. Raison : la vue Lieu doit rester une scène, pas un tableau de bord.

**D75 · 30/11/2026 · Vue Composant allégée** (PC) : plus de bandeau ni de liste dense ; une page aérée qui se lit d'un coup d'œil :
la **chaîne de production** en ligne (Foreuse → Raffinerie → Fonderie → Façonneuse → Assembleur → Entrepôt, avec les débits sur les flèches),
puis trois groupes courts (Énergie et savoir, Base et flottes, Défense). Chaque bâtiment = image, nom, niveau, **une ligne d'état** et une
**pastille** (vert en marche, orange à surveiller, rouge abîmé, bleu chantier). Un clic ouvre la **fenêtre de réglage dans un tiroir à droite**
(contenu inchangé, D64-D65) ; l'inventaire est replié. Raison : page incontournable, elle doit permettre de se repérer, voir la situation
et agir sur un bâtiment précis sans être écrasé d'informations.

**D76 · 30/11/2026 · Vue Composant : liste qui se déplie, détail d'objet à droite** (remplace la chaîne de production et le tiroir de D75).
Les bâtiments sont rangés en quatre groupes (Production, Énergie et stockage, Base et flottes, Défense), une ligne chacun avec une pastille fixe.
Un clic **déplie le fonctionnement sous le bâtiment** (fenêtre de réglage D64). Un clic sur un **objet** (entrée ou sortie) ouvre son **détail
dans un panneau à droite** : stock, bilan par minute, description, « fabriqué par » et « utilisé par » (cliquables, ils ouvrent le bâtiment).

**D77 · 30/11/2026 · Capitale en catalogue d'institutions** : même bandeau que la Métropole (or au lieu de cyan), puis 5 services en vitrines
(Parlement, Décrets et registre, Chantiers planétaires, Effort de guerre, Classements). Un clic ouvre la page du service (contenu existant)
avec un bouton retour « ‹ CAPITALE ».

**D78 · 30/11/2026 · Vue Planète allégée** : plus de bloc « Teide · vue territoriale · voir Aliare » (la planète est déjà dans la barre du haut,
Aliare se visite depuis l'Espace) ; une seule barre fine en haut à gauche (curseur, zoom, ma base, **Filtres** repliés par défaut) ;
la **carte globale passe en haut à droite** avec, dessous, une **bande de messages** (NNN, événements, astuces de tutoriel) qu'on fait défiler ;
la fiche d'un point s'ouvre sous la carte ; coins décoratifs retirés.

**D79 · 30/11/2026 · Interface calme** (règle générale) : aucun point qui clignote, aucun reflet qui balaie, aucune ligne de balayage.
Seul un **danger réel en cours** (raid qui arrive sur la carte) peut attirer l'œil. Les couleurs d'état restent, mais fixes.
Les animations utiles restent (panneau qui s'ouvre, trajet d'une flotte, chargement, défilement des nouvelles NNN).
Raison : ne pas noyer le joueur sous les fenêtres, menus et signaux.

**D80 · 30/11/2026 · Le style allégé de la vue Planète s'applique à toutes les pages** (demande de Jonathan) : coins décoratifs retirés,
bordures fines et pâles, fonds de panneaux plus transparents, ombres lourdes retirées, lignes de balayage retirées ; pas de sous-titre qui répète
la vue (« vue territoriale », « vue composant ») ni de raccourci vers une autre planète dans les vues (on passe par l'Espace).
Vue Espace : une seule barre fine en haut à gauche (système, heure, lecture, recadrer), colonne de droite plus étroite, panneau « Préparer
un saut » retiré (les sauts se donnent dans la barre d'ordres de la vue Planète).
Complément D80 (v3.20.1) : les objets ne sont plus des pavés de couleur vive ; la couleur de leur catégorie devient un simple trait
à gauche (inventaires) ou en haut (cartes du Comptoir). Les filtres du Comptoir se replient comme ceux de la Planète.

**D81 · 30/11/2026 · Vue Planète : fiche ancrée sur la carte, flottes en icônes, légende dans les filtres, centrage sur la flotte choisie.**
La fiche d'un point (superviseur, métropole…) s'ouvre **à côté du point, dans la carte** : on déplace la carte pour la lire si un menu la cache ;
un clic ailleurs la ferme. Les onglets de flotte de la barre d'ordres deviennent des **icônes** ; à côté, une ligne résume la flotte active
(nom, type, état, soute). La **légende** s'ouvre depuis les filtres (bouton en bas à gauche retiré). Choisir une flotte dans les possessions
puis la vue Planète **centre la carte sur cette flotte** ; si elle est en hyperespace, on reste centré sur la base.

**D82 · 30/11/2026 · Vue Composant : bannières, emplacements, nouveaux groupes.** Chaque bâtiment est une **bannière illustrée**
(image à droite, nom et niveau dessous à gauche, état, **emplacements** : équipage du Commandement, modules de la Centrale, postes du Quai,
robots de la Foreuse, armes du Périmètre…). Ordre des groupes : **Essentiel** (Commandement, Centrale), **Logistique** (Quai, Entrepôt),
Production, Base et flottes, Défense. Les 15 bannières définitives sont à produire (IMAGES-A-PRODUIRE §11).

**D83 · 30/11/2026 · Vue Planète : on choisit d'abord qui agit, puis on agit sur la carte** (logique de Jonathan).
La barre du bas ne sert **qu'à choisir sa flotte** (icônes ; un second clic la désélectionne) : plus de cible, plus de boutons d'ordres.
- **Aucune flotte choisie** (on arrive de la vue Base) : la fiche d'une ville, d'un superviseur, d'un trésor… n'offre que l'information et
  les liens (catalogue, vue lieu) ; un bouton grisé **« NÉCESSITE UNE FLOTTE »** explique que la base ne se déplace pas.
  Espionner un colon reste possible (les drones partent du Centre d'espionnage de la base).
- **Une flotte choisie** : la fiche propose les actions qui ont du sens pour cette cible, avec la distance et le temps de trajet
  (aller ici, attaquer, couvrir, récupérer, intercepter, bombarder, rentrer). Un clic dans le vide ouvre un point « aller ici ».
- **Choisir la flotte elle-même** centre la carte sur elle et ouvre sa fiche (rentrer, immobiliser, hyperespace, ouvrir la flotte).
  Flotte en hyperespace : sa fiche s'affiche au-dessus de la barre, et les cibles indiquent qu'elle n'est pas sur Teide.

**D84 · 30/11/2026 · Le Résumé devient le « dossier militaire » du colon** (demande de Jonathan).
En-tête de fiche : portrait, nom, matricule, ligue, grade, ancienneté, base, planète, fréquence, visa, XP vers le grade suivant, tampon « ACTIF ».
Sections numérotées : **01 Parcours** (frise datée J1, J2…), **02 Faits d'armes** (compteurs + combats marquants avec leur issue),
**03 Badges**, **04 Capacités** (combat, commerce, industrie, exploration, logistique + spécialités), puis pour soi seulement
**05 Ordres en cours** (mission, demandes de l'Empire, effort de guerre) et **06 Affectations** (équipage et où il se trouve).
Raison : une page d'identité qui raconte l'histoire du joueur, lisible d'un coup d'œil, au lieu d'un tableau de bord de plus.

**D85 · 30/11/2026 · Badges = images drôles rangées dans un conteneur** : chaque badge est une **image** avec un **titre** et une
**phrase d'humour** qui raconte ce qui s'est passé (ex. « Panne sèche : est rentré en poussant le Buggy. Total l'a filmé. »).
Ils sont nombreux (une centaine prévue) : grille dans un **conteneur à défilement**, onglets **Obtenus / À découvrir**
(les badges cachés montrent une image floutée et un indice). Images à produire : IMAGES-A-PRODUIRE §12.

**D86 · 30/11/2026 · Le dossier n'est accessible que par l'avatar en haut à droite, et c'est la page d'arrivée** à la connexion.
Il sort de la colonne des unités (qui garde Base, Flotte 1, Flotte 2) ; le menu de l'avatar commence par « Mon dossier ».
Remplace D33 pour l'écran d'accueil (la vue Base reste à un clic, première icône de la colonne). Raison : un seul chemin, pas deux.

**D87 · 30/11/2026 · Dossier public d'un autre colon** : sur la vue Planète, la fiche d'une base de colon (Teide ou Aliare) a un bouton
**DOSSIER** qui ouvre une version allégée : identité, parcours, faits d'armes, capacités et une sélection de badges.
Restent cachés : ordres, missions, stocks, équipage, coordonnées exactes et fréquence radio. Tampon « CONSULTÉ ».

**D88 · 30/11/2026 · Barre de flotte de la vue Planète : seulement les flottes présentes sur cette planète**, chacune en icône avec son
**nom dessous et sa touche entre crochets** (ex. « BUGGY [1] ») ; touches 1 à 9 pour la choisir. Plus de bloc d'informations, plus de
bouton à déplier. Une flotte en **hyperespace** ou sur **une autre planète** n'y figure pas : elle se voit dans la **vue Espace**.
S'il n'y a aucune flotte sur la planète, la barre propose « Voir l'espace ».

**D89 · 30/11/2026 · Vue Espace allégée + barre de flottes** : à droite, une seule petite fiche de planète (infos en une ligne, Suivre,
Vue surface) et le **trafic hyperspatial** replié par défaut ; l'encadré Effort de guerre quitte cette vue (il est à la Capitale et dans le dossier).
En bas, la **barre de toutes les flottes** (même format que sur la Planète, touches 1 à 9) ; en choisir une centre la caméra sur sa planète
et ouvre une petite fiche : où elle est, progression du saut et heure de sortie, bouton Vue Planète ou Ouvrir la flotte.

**D90 · 01/12/2026 · Planète mobile : même logique que le PC (D83, D88)** (demande de Jonathan).
En bas de la carte, une **barre de flottes** : seulement les flottes présentes sur la planète, icône + nom (« BUGGY »), **sans touche
entre crochets** (pas de clavier sur téléphone). Toucher une flotte la choisit, centre la carte sur elle et ouvre sa fiche (Rentrer,
Immobiliser, Hyperespace, Ouvrir la flotte, équipage repliable) ; la toucher à nouveau la désélectionne. Plus de bouton « ORDRES »,
plus de champ de cible ni de grille de 6 ordres. La **fiche d'un lieu** s'ouvre au-dessus de la barre : sans flotte, informations, liens
et « NÉCESSITE UNE FLOTTE » ; avec une flotte, les actions utiles, la distance et le temps de trajet (un trait relie la flotte à la cible).
Attaquer / intercepter / bombarder passent par une **confirmation** dans la fiche. **Toucher le vide** avec une flotte choisie pose un
point « Aller ici ». Les colons de Teide apparaissent aussi sur mobile, avec **DOSSIER**, Vue lieu, Espionner (sans flotte), Attaquer et Couvrir (avec flotte).
Aucune flotte sur la planète : « AUCUNE FLOTTE SUR TEIDE · VOIR L’ESPACE ». La file d'ordres « Enchaîner » n'existe plus sur mobile.

**D91 · 01/12/2026 · Dossier militaire sur mobile** : même contenu que D84–D87, en une colonne (identité, 01 Parcours, 02 Faits d'armes,
03 Badges en conteneur défilant sur 2 colonnes avec Obtenus / À découvrir, 04 Capacités, puis pour soi 05 Ordres et 06 Affectations).
On y entre **par l'avatar** en haut à droite de chaque écran mobile ; la case « RÉSUMÉ » quitte les possessions de l'accueil mobile.
Le bouton DOSSIER d'un colon ouvre la **version publique** (tampon « CONSULTÉ », ordres et affectations cachés, bouton retour à la carte).

**D92 · 01/12/2026 · Plus de barre noire en bas de l'écran (PC)** (demande de Jonathan). Le bandeau « NNN en direct », les infos qui
défilent et la météo quittent le bas de l'écran pour la **minimap** (D93). Les boutons **Discord, smartphone et plein écran** restent en bas
à droite, posés seuls sur la vue (fond transparent flouté), sans barre. Toutes les pages gagnent 56 px de hauteur. Raison : vues plus dégagées.

**D93 · 01/12/2026 · Une minimap commune dans les vues Lieu, Planète, Espace et Composant, qui sert aussi de VISIOPHONE.**
En haut à droite, repliable : la carte de la vue (plan de la base pour Lieu et Composant, carte réelle de la planète, système Hélia vu de dessus),
puis le **fil NNN** (actualités, événements, bourse, alertes, astuces, une à la fois avec ‹ ›) et la météo du secteur.
**À RETENIR POUR LA SUITE : toutes les télécommunications entrantes scénarisées — événements, chapitres, tutoriel / Prologue — arrivent
par ce visiophone.** Un appel fait clignoter la minimap (« APPEL ENTRANT », Décrocher / Plus tard) ; décroché, l'écran de la minimap devient
le visage (ou le reportage vidéo de NNN) et le texte s'écrit dessous, avec Suivant et un bouton d'action. Ignoré : « appel manqué · rappeler ».
Remplace la fenêtre de transmission D48 (la brique Transmission est périmée ; ses personnages et scénarios sont repris : Angie, Kara Voss,
Cmdt Varek, décrets de l'Impératrice). Maquette : Lieu = Angie (mission), Planète = flash NNN, Espace = Varek, Composant = Angie (tutoriel).

**D94 · 01/12/2026 · Notifications de suivi sur le bord droit** (essai demandé par Jonathan) : sous la minimap, des cartes **transparentes**
alignées à droite affichent les **comptes à rebours** : livraisons (Sellr, Agency…), déplacements et sauts de mes flottes, raid entrant ;
dans la vue Espace aussi le trafic hyperspatial. Chaque carte : type, trajet, temps restant, fine barre de progression ; un clic ouvre la vue
concernée ; on peut masquer une carte ou replier tout le suivi. Les comptes à rebours continuent d'une page à l'autre. À juger à l'usage.

**D95 · 01/12/2026 · Vue Espace embellie** : grille du plan orbital, traînées lumineuses derrière les planètes, couronne et reflets du soleil,
lune autour de Teide, anneaux de Celean, réticule animé sur la planète choisie, étiquettes en cartouches, étincelles sur les routes de saut,
assombrissement des bords. La **fiche de planète suit la planète choisie** (reliée par un trait) au lieu d'être collée à droite ;
le bloc « Trafic hyperspatial » passe dans le suivi (D94).

**D96 · 01/12/2026 · Vue Espace, retours de Jonathan** : aucune fiche ouverte au départ, les informations d'une planète n'apparaissent
**qu'au clic** (clic dans le vide ou Échap = fermer) ; plus de rayons autour du soleil (halo doux à la place), plus de lune autour de Teide ;
**anneaux de Celean refaits** (vrais anneaux autour de la planète, qui passent devant et derrière elle) ; la minimap n'affiche plus les trajets.
**Porte de saut** ajoutée au bout de l'axe Hélia-Nord, loin du système (~470 unités, Celean est à 345) : décor pour l'instant, inactive.
Dessinée par le code en attendant une image tirée du modèle 3D proposé (Scifi Jumpgate Type II, MSGDI, licence à vérifier — voir QUESTIONS).

**D97 · 01/12/2026 · Minimap du Composant en veille** : repliée et « signal brouillé » ; elle ne s'ouvre que lorsqu'un appel arrive
(tutoriel, événement), puis se replie à la fin. Un appel ignoré laisse « Appel manqué · rappeler ».

**D98 · 01/12/2026 · Notifications de suivi à moitié hors écran** : la colonne déborde de moitié sur le bord droit et s'affiche entière
au survol de la souris ; plus de barre colorée sous les messages ; une notification terminée affiche son état (« ARRIVÉ ✓ ») quelques
secondes (6 s) puis disparaît.

**D99 · 01/12/2026 · Pages des compagnies = vraies landing pages d'entreprise**, identité forte et esthétique cyberpunk futuriste
(références de Jonathan : affiches jaune/noir, police mono futuriste vert acide, rose/noir techno, poster « hazard », rouge cyberpunk —
références seulement, rien n'est repris). Chaque marque a sa palette, sa police, son logo, ses motifs, son slogan, une barre défilante,
des chiffres clés, un avertissement « à la Hazard », puis le catalogue habillé à ses couleurs et le pied de page avec ses petites lignes.
Sellr jaune/noir, Coop Minière vert acide sur noir, Agency rose/anthracite, Total rouge/noir, Defense Steel orange militaire,
Open Security cyan sur marine, CoyoTech violet « classifié », Latter Electronics affiche de labo vert acide, Tiki Bar néon rose/turquoise,
Avis de Recherche affiche papier rouge tamponnée.

**D100 · 01/12/2026 · BlackMarket** : nouvel accès dans la colonne de gauche, **au-dessus de MÉTRO** (tuile œil barré, rouge magenta),
vers une page BlackMarket (même style landing page, noir et magenta, « glitch »). Marchandise de démonstration : minerai d'Aliare
« blanchi », brouilleur de Superviseur, faux visa, pièces « tombées du cargo ». Règles provisoires dans QUESTIONS (Q-BM).

**D101 · 01/12/2026 · L'en-tête prend l'identité d'un navigateur web** (idée de Jonathan, à tester). Logo et titre inchangés.
Au centre, une **barre d'adresse fictive** avec ‹ › ⟳ et l'adresse du « site » visité : `fondation://teide.k42/riverdale/lieu` pour le jeu,
`https://sellr.port-selene.tei/` pour une entreprise, `https://capitale.teide.gov/`, `blk://██.marche.noir/` (en rouge) pour le BlackMarket.
On peut cliquer et taper une adresse ou un mot (« sellr », « capitale », « journal »…) pour s'y rendre. À droite : bouton **PLAYLIST**
(lecture / pause, choix du morceau) puis l'avatar. Dessous, à la place de la barre de favoris : **TX, minerai, watts, CPU** et l'heure du jeu ;
sous l'avatar, le dossier **Mes favoris** (raccourcis vers les entreprises ; l'étoile ☆ de la barre d'adresse ajoute ou retire l'entreprise
ouverte ; les favoris sont gardés dans le navigateur du joueur). L'en-tête passe de 64 à 92 px de haut.

**D102 · 01/12/2026 · Le fond de page s'harmonise avec l'entreprise ouverte** : à la Métropole, dès qu'on entre chez une compagnie,
l'image de la ville passe en gris flou très atténué et le fond prend la couleur de la marque (avec un léger halo et des rayures de son accent).
Retour à la ville en revenant au catalogue.

**D103 · 01/12/2026 · Notifications de suivi minimalistes** (remplace D98) : seul un petit onglet dépasse du bord droit — la catégorie
(RAID, LIVRAISON, FLOTTE 2…) et le décompte — discret (semi-transparent, plus net au survol). Un clic fait glisser la notification vers la
gauche pour révéler son détail (trajet, ouvre la vue concernée) et un bouton **SUPPRIMER** ; un second clic la referme. Au-delà de 4,
la liste défile. Une notification terminée reste 6 s (« LIVRÉ ✓ ») puis disparaît ; une notification supprimée ne revient pas de la session.

**D104 · 01/12/2026 · BlackMarket = un site caché, carnet d'adresses de malfaiteurs** (remplace D100). Comme la Métropole mais sans
entreprises : des **contacts** (individus ou groupes), chacun avec sa landing page à son identité : **La Veuve** (receleuse, or sur noir),
**Les Rats de K12** (gang de pilleurs à louer, jaune toxique), **Doc Suture** (clinique sans dossier, blanc clinique et rouge),
**Ghost·Net** (hackers : faux visa, effacement d'avis, brouilleur, vert terminal), **Convoi Zéro** (passeurs Aliare ⇄ Teide hors radar,
orange sur nuit). Le fond de page prend la couleur du contact ouvert. **Plus de tuile au-dessus de MÉTRO** : le BlackMarket se range dans
les **Favoris** du navigateur ; son **adresse est obtenue au cours du scénario** (dans la maquette, déjà obtenue pour la démo).
Les contacts ouverts peuvent aussi être mis en favoris (étoile). Adresses : `blk://la-veuve.marche.noir`, etc.

**D105 · 01/12/2026 · En-tête navigateur ajusté** (remplace en partie D101) : **TX / Minerai / Watt / CPU de retour au centre**, comme avant
(élément important) ; la **barre d'adresse** passe sur la ligne du dessous, fine et discrète, **sans précédent / suivant / recharger** ;
plus de bouton playlist (la musique est dans le smartphone) : à la place, une **icône discrète « Extensions »** (vide pour l'instant,
pistes : calculateur de saut, traducteur aliarien, bloqueur de pubs NNN) ; « Mes favoris » devient **« Favoris »**, sans nombre.

**D106 · 01/12/2026 · Porte de saut discrète** (remplace en partie D96) : la porte est **bien plus petite qu'une planète** (environ 4 fois
plus petite que Teide à l'écran), sombre, anneau segmenté avec trois petits feux ; **aucune étiquette ni information visible** dessus.
Ses infos (Porte de saut, hors système, inactive) n'apparaissent **qu'au clic**. Sur la minimap : un simple petit cercle. Raison : un objet
lointain et mystérieux doit se découvrir, pas s'imposer à l'écran.

**D107 · 01/12/2026 · En-tête sur une ligne avec bascule** (remplace en partie D105) : l'en-tête revient à **une seule ligne** ; au centre,
un petit bouton **⇄ bascule entre les ressources (TX / Minerai / Watt / CPU, affichées par défaut) et la barre d'adresse**. Taper une adresse
est rare : on ne perd pas de place pour ça. **Jour et heure du jeu sous le titre FONDATION** (à la place de « Teide · Secteur K4 »).
Raison : gagner de la hauteur sur toutes les vues sans perdre ni les ressources ni l'identité « navigateur ».

**D108 · 01/12/2026 · Cycle d'alignements de 24 h** : les trois planètes font chacune un tour par jour, sur leur propre orbite inclinée,
en accélérant et ralentissant (de 0,4× à 1,6× la vitesse moyenne). Le ballet se répète chaque jour à l'identique :
01 h 12 Teide face à Aliare · 04 h 03 Aliare dans l'axe de la porte · 07 h 38 Aliare face à Celean · 11 h 41 Celean dans l'axe de la porte ·
16 h 25 Teide face à Celean · 20 h 24 Teide dans l'axe de la porte. « Face à face » = de part et d'autre du soleil, sur un même diamètre :
le trajet passe alors par le **couloir solaire** (élan du soleil) et dure environ **60 % de moins** (≈ 1 h 10 au lieu de ≈ 3 h pour Teide → Aliare).
Dans l'axe de la porte = trajet le plus court vers la porte. Dans la vue Espace : trait pointillé doré discret pendant un couloir, bleu pendant un
alignement sur la porte ; la fiche de chaque planète (et de la porte) indique « dans X h » pour ses prochains alignements.
Raison : offrir chaque jour à chaque planète des fenêtres de déplacement raccourci, prévisibles, autour desquelles les joueurs s'organisent
(départs groupés, embuscades près du soleil). Point technique : des rencontres « du même côté » une fois par jour obligeraient les planètes à
s'arrêter net ; « de part et d'autre » marche avec un mouvement fluide (voir Q-ALIGN).

**D109 · 01/12/2026 · En-tête : bascule après CPU, nom du joueur et Favoris sous le nom** (complète D107) : le bouton de bascule devient une
case de même style que TX / Minerai / Watt / CPU, placée **après CPU** (« WEB » / « RES. ») ; la barre d'adresse occupe **exactement la largeur du
groupe de ressources**, pour que rien ne bouge en basculant. À droite : icône Extensions, puis le **nom du joueur** (VASCO) avec **« FAVORIS ▾ » en
dessous** (même présentation que FONDATION / J41), puis l'avatar tout à droite.

**D110 · 01/12/2026 · Chassé-croisé des orbites** (remplace D108) : trois cercles fixes autour du soleil ; les planètes **changent de cercle**
au cours de la journée. Journée de 24 h = 3 tours de 8 h : 6 h sur un cercle, puis 2 h pour glisser vers le suivant. Teide 1 → 3 → 2,
Aliare 2 → 1 → 3, Celean 3 → 2 → 1 ; plus le cercle est proche du soleil, plus la planète va vite. Rencontres côte à côte prévues :
**03 h Teide–Aliare, 11 h Celean–Teide, 19 h Aliare–Celean** ; le chassé-croisé en ajoute une seconde par paire (≈ 05 h 36 Teide–Celean,
≈ 09 h 06 Aliare–Celean, ≈ 09 h 40 Teide–Aliare). Chaque planète passe aussi une fois par jour dans l'axe de la porte. Pendant une rencontre,
le trajet entre les deux planètes est le plus court de la journée. Vue Espace : trait doré entre deux planètes qui se rencontrent, bleu vers la
porte ; la fiche indique « Rencontre Aliare : dans X h ». Raison : demande de Jonathan (planètes à allures différentes qui se croisent et changent d'axe).

**D111 · 01/12/2026 · Communications rapides des équipiers dans la minimap** : quand Charly (cartographie) repère un gisement, une épave
ou un conteneur, ou qu'un équipier est épuisé, le message n'apparaît plus dans la barre de la flotte : c'est une **com rapide** dans la minimap
(portrait, nom · flotte, une phrase), qui s'efface seule après 8 s ou par ✕. Raison : la minimap est le canal des communications entrantes.

**D112 · 01/12/2026 · Face-à-face à tour de rôle sur 3 jours** (remplace D108 et D110) : chaque planète **garde son cercle** et tourne à
vitesse régulière (Teide la plus rapide, Celean la plus lente). Cycle de 3 jours : **lundi 12 h Aliare–Celean, mardi 12 h Celean–Teide,
mercredi 12 h Teide–Aliare**, puis jeudi = lundi, etc. Autour de ce moment, le saut entre les deux planètes face à face est **extrêmement
court** (« saut express »). Teide croise aussi Celean à minuit entre mercredi et jeudi (impossible d'avoir une seule rencontre pour les trois paires
avec des vitesses régulières). Vue Espace : horloge « LUN · 12 h 00 », plus de traînée derrière les planètes, plus de pointillé vers la porte ;
un trait doré discret relie deux planètes face à face ; la fiche affiche « Face à Celean : lun. 12 h · dans 6 h 00 ».

**D113 · 01/12/2026 · Favoris et en-tête** (complète D109) : bascule ressources ⇄ adresse = icône seule ; l'étoile de la barre d'adresse
ajoute **n'importe quelle page** aux Favoris ; chaque favori a son icône ; les **favoris du jeu** (BlackMarket) portent un cadenas et ne se
suppriment pas, seuls ceux ajoutés par le joueur ont ✕ ; « FAVORIS » sans icône ; les menus Favoris, Extensions et compte se ferment
quand on clique ailleurs ; l'avatar est collé au bord droit de l'écran.

**D114 · 01/12/2026 · Vue Galaxie (lore, figée)** : dans la vue Espace, la molette au-delà du dézoom maximal (ou le bouton GALAXIE
à côté de RECADRER ; bouton GALAXIE sur mobile) fait reculer jusqu'à une **carte de la galaxie** en anneaux de secteurs.
**Un système solaire = un secteur.** Hélia n'est **pas au centre** : c'est le secteur situé au point exact où se touchent
les trois territoires — **l'Essaim** (violet hachuré, un coin qui passe par le noyau), **les Purificateurs** (doré) et
**l'Empire de l'Impératrice** (bleu) ; quelques secteurs sans maître, un noyau classé inaccessible. Le **dernier anneau est
entièrement noyé dans une brume animée** (« LIMITES INCONNUES ») : on ne sait pas jusqu'où s'étend la galaxie.
La carte **n'évolue jamais** (carte d'archive) : survol = nom du secteur + une ligne d'humour administratif ; clic sur Hélia
ou molette vers l'avant = retour au système. Brique `Galaxie.dc.html`.
Raison : demande de Jonathan — montrer l'étendue de l'univers et justifier l'implantation (frontière à tenir, carrefour à exploiter).

**D115 · 01/12/2026 · Galaxie : connaissance inégale, sans textes d'explication** (complète D114) : 7 anneaux de secteurs au lieu de 5.
Les secteurs connus vont **loin côté Empire** et restent **près du centre côté Essaim et Purificateurs** ; la limite varie d'un secteur à l'autre.
Tout secteur non cartographié est sous la **brume**, dont le bord suit exactement cette limite ; on devine ses rayons à travers.
Retirés pour l'instant : « carte d'archive, elle ne change pas », le panneau « Pourquoi Hélia ? », la légende, la phrase d'aide et les phrases
d'humour des infobulles (restent : nom du secteur + territoire). Raison : demande de Jonathan.

**D116 · 01/12/2026 · Brouillard de guerre au-delà de la porte de saut** : dans la vue Espace, un anneau de nuages entoure le système à partir de
la porte de saut (≈ 500 à 840 UA), plus dense en arrière-plan, plus léger devant. Raison : on ne voit pas ce qu'il y a hors du système.

**D117 · 01/12/2026 · Terre, hauts-fonds, mer profonde ; véhicules terrestres** : chaque planète distingue trois terrains, visibles sur la carte
(côtes soulignées) et dans le relevé du curseur : **terre**, **haut-fond** (Teide) / **sable ferme** (Aliare), **mer profonde** (Teide) /
**mer de sable mouvant** (Aliare). Règles : une **base ne se pose que sur la terre** ; un **véhicule terrestre** (le Buggy) ne roule que sur la terre
et les hauts-fonds (un peu plus lent dans l'eau) : son trajet contourne les mers, la durée et les km affichés sont ceux de la route ; une cible en
mer profonde est ramenée sur la côte la plus proche ; une cible sur un autre continent est refusée (« aucun trajet terrestre »). Les appareils
aériens (raid de Tarik) passent tout droit. Pour la maquette : carte de Teide et d'Aliare décalée (même relief, glissé) pour que la base, les
Métropoles et la Capitale soient sur le même continent ; quelques colons, superviseurs, l'épave et le point d'interception (K40 → **J9**) déplacés
sur la terre ferme. Mobile : même image de terrain et mêmes trajets. Raison : demande de Jonathan.

**D118 · 01/12/2026 · Une forme par catégorie sur la carte Planète** (PC et mobile) : **rond** = base de colon (anneau à la couleur de sa ligue,
cœur sombre ; pointillé gris = base abandonnée ; rond bleu plein avec ★ = ma base) · **carré blanc « M »** = Métropole · **losange doré ✦** = Capitale ·
**hexagone violet** = Superviseur · **triangle ambre** = point d'intérêt / découverte · **flèche** = flotte (bleue = la mienne, rouge = hostile,
violette = sortie d'hyperespace). Légende mise à jour (formes + terrains). Raison : ne plus confondre joueurs, Métropole, Capitale, flottes et points d'intérêt.

**D119 · 01/12/2026 · Carte Planète en haute définition** : la carte de base (960 × 600) reste pour la vue d'ensemble ; dès le premier zoom,
la zone affichée est recalculée finement (relief + 2 niveaux de détail en plus, côtes nettes, courbes de niveau) quand la carte s'arrête,
puis apparaît en fondu (≈ 1,5 s, plafonné à ~1,1 million de points pour les écrans haute densité). Mobile : image de terrain en 1920 × 1200.
Raison : demande de Jonathan (carte floue et côtes en escalier au zoom).

**D120 · 01/12/2026 · Cartes de surface pré-calculées en 3200 × 2000** (remplace le calcul en direct de D119) : chaque planète a une image
produite une fois pour toutes (outil maquettes/outils/carte/) avec un vrai éclairage du relief (soleil au nord-ouest, crêtes, vallées ombrées),
une eau dont la couleur suit la profondeur et l'écume sur les côtes, de la végétation, des coulées de lave, et une biomasse de l'Essaim
charnue parcourue de veines lumineuses ; Aliare : roches, sable ferme et mers de sable ridées. La carte s'affiche dès son téléchargement
(~0,5 Mo), sans calcul. Même image sur PC et mobile. Les côtes sont celles de la grille de déplacement (D117).
Raison : chargement trop lent et qualité insuffisante (retour de Jonathan).

**D121 · 01/12/2026 · Cartes de surface 4800 × 3000, ombres portées, lumière teintée** (complète D120) : PC en 4800 × 3000 (~1 Mo),
mobile en 3200 × 2000 ; le relief projette ses ombres (soleil bas au nord-ouest), lumière chaude sur les versants éclairés et ombres
bleutées, couleurs un peu plus vives. Essai de rivières abandonné (tracés peu crédibles). Raison : « c'est de mieux en mieux, encore » (Jonathan).

**D122 · 01/12/2026 · Cartes : détails de surface et micro-relief au zoom** (complète D120–D121) : forêts visibles arbre par arbre (avec leur ombre),
vagues le long des côtes de Teide, Essaim à lisière irrégulière couvert de pustules rondes en grappes, vraies dunes sur les mers de sable d'Aliare
(face au vent claire, face abrupte sombre) et strates sur ses pentes. Aux zooms K4 à K421, une texture de micro-relief (1024 px, éclairée comme
la carte, accrochée au terrain) se superpose de plus en plus nettement : la carte reste détaillée au zoom maximal. Raison : « continue à l'améliorer » (Jonathan).

**D123 · 01/12/2026 · Une flotte est soit terrestre, soit aérienne** : on ne mélange pas véhicules terrestres et appareils aériens dans une
même flotte. Seule exception : des véhicules terrestres **embarqués dans la soute d'un vaisseau de transport** (porte-vaisseaux, §6.3) ;
ils voyagent alors avec la flotte aérienne (en ligne droite, sans la ralentir), ne combattent pas pendant le trajet et redeviennent une flotte
terrestre une fois débarqués (sur la terre ferme). Raison : demande de Jonathan ; garde tout leur sens aux trajets terrestres (D117).

**D124 · 01/12/2026 · Des vers sur chaque planète** (remplace la partie « où » de Q-VERS) : chaque planète a son espèce de vers, liée à son
terrain meuble — **Aliare** : bords des mers de sable mouvant (3 cases autour) ; **Teide** : une plaine de cendres (« vers des cendres »,
maquette : cercle de 75 unités en F-G / C-D) ; **Celean** (plus tard) : sous la glace. Pour les véhicules terrestres : zone praticable mais
**très dangereuse** (l'itinéraire l'évite si un détour existe, coût ×6) ; y entrer = attaque : **−40 % d'état et 30 % de la soute engloutie**
(chiffres de démo). Signes visibles : voile coloré et sol qui ondule ; nom de la zone dans le relevé du curseur. Aériens : aucun effet.

**D125 · 01/12/2026 · Hordes sauvages de l'Essaim (« Grouillants », nom provisoire)** : des meutes errantes parcourent un circuit sur la carte.
Leur zone (≈ 42 unités) est **infranchissable pour les véhicules terrestres** : les itinéraires la contournent et se recalculent quand elle
bouge ; une destination dans la horde est refusée ; être rattrapé = −15 % d'état. Les appareils aériens passent au-dessus. Visible sur la carte
(nuée, cercle, circuit en pointillé) et dans la légende. Maquette : une horde sur Teide, entre ma base et Port-Sélène.

**D126 · 01/12/2026 · Seules les flottes aériennes sautent en hyperespace** (conséquence de D123) : un véhicule terrestre change de planète
dans la soute d'un transport. Dans la maquette, le Buggy (terrestre) ne peut plus sauter : la condition « Flotte aérienne » est rouge.
Le « moteur de saut léger » du Buggy est retiré de MONDE-DEMO.

**D127 · 01/12/2026 · Un seul écran de bord : minimap = visiophone = publicités** : la minimap et le visiophone ne font plus qu'un même écran
(en haut à droite). Il affiche la carte en temps normal, l'appel quand quelqu'un appelle, et de temps en temps une **publicité piratée** :
un glitch (image qui se déchire, couleurs magenta/cyan, « SIGNAL PIRATÉ ») puis une pub de 9 s d'une compagnie de la Métropole,
dans un style néon criard et cynique, avec une ligne de « petits caractères » qui défile. Puis glitch « RETOUR CARTE ».
Rythme de démo : 1re pub après 16 s, puis toutes les 55 s ; jamais pendant un appel, une com rapide ou écran réduit ; un appel coupe la pub.
De petits glitchs isolés (« SIGNAL INSTABLE ») passent parfois sur la carte. Cliquer sur la pub ouvre la Métropole sur la compagnie.
Pubs de démo : Sellr, Tiki Bar, Defense Steel, Open Security, CoyoTech (noms et slogans à nous ; l'ambiance s'inspire de Cyberpunk 2077,
rien n'en est repris). Raison : un seul objet à comprendre pour le joueur, et l'univers corporatiste se fait sentir sans écran de plus.
Réglage `pub` (oui/non) sur la brique pour couper les pubs sur un écran. Sur la vue Planète (sans minimap), seul l'appel apparaît.


---

**D128 · 02/12/2026 · Vue Composant en cartes visuelles** (sur le modèle envoyé par Jonathan) : chaque bâtiment devient une **carte**
dans une grille, au lieu d'une ligne de liste. Chaque carte a sa **couleur propre** (Commandement bleu, Centrale ambre, Entrepôt rose,
Foreuse orange, Fonderie rouge-orangé, Spatioport vert, Périmètre rouge…), son **pictogramme**, son nom en grand avec le niveau,
son **chiffre clé** en couleur (310 W, 60 /min, 92 %, 14/16 CPU…), une **jauge colorée** (charge, remplissage, extraction…),
une **grande image** avec l'état du bâtiment, ses **emplacements** en cases (icône du type d'objet) et une ligne du bas (chantier,
compte à rebours, alerte). Clic : la carte s'élargit sur toute la ligne et affiche ses réglages. Raison : reconnaître un bâtiment
d'un coup d'œil (couleur + image + icône) plutôt qu'en lisant son nom. Chiffres de démo.

**D129 · 02/12/2026 · Emplacements dans presque tous les bâtiments, inventaire dans l'Entrepôt** (demande de Jonathan ; complète D128) :
chaque bâtiment a des **emplacements d'objets** selon son rôle — Commandement : équipage (androïdes) ; Centrale : modules ; Maintenance : outils ;
Quai, Raffinerie, Fonderie, Façonneuse, Assembleur : outils ou androïdes ; Foreuse : robots (6 par case) ; Atelier : plans ; Spatioport : modules ;
Espionnage : drones ; **Périmètre : tourelles** ; Caserne : armes. **Il n'y a plus de bâtiment « Tourelles »** : les tourelles sont des objets
posés dans les emplacements du Périmètre. L'**inventaire** (ressources et objets) est la grille de l'**Entrepôt** (24 cases au niveau 7).
Cliquer un objet ouvre sa **fiche à droite** (image, quantité, où il est, où il peut aller, description, ressources : fabriqué/utilisé par)
avec les actions **Déplacer**, **Ranger à l'Entrepôt**, **Vendre au Comptoir**. **Déplacer** met l'objet « en main » : une barre reste
collée en haut pendant le défilement, les cases compatibles brillent, les autres bâtiments s'estompent, des boutons sautent directement au
bâtiment visé (même tout en bas) ; un clic pose l'objet (empile, ou échange s'il y a déjà un objet). Marche aussi au doigt sur mobile.
Nouveau bâtiment **Maintenance** (réparation de la structure). Une **bannière** illustre la base en haut de la vue ; les chantiers en cours
n'y sont plus affichés (ils restent sur la carte de chaque bâtiment et dans le Suivi).

**D130 · 02/12/2026 · État de la base = bâtiments × structure ; rendement = état²** (règle de Jonathan, chiffres de Claude ; précise D36) :
- **État d'un bâtiment** : baisse avec l'usure (surcadence : 150 % → 90 %) et la **surcharge** : chaque case en trop dans l'Entrepôt
  = **−10 %** d'état ; un bâtiment en surcharge **compte 6 fois** dans la moyenne, et l'Entrepôt plein **bloque les dépôts** des machines
  (la Foreuse s'arrête).
- **État des bâtiments** = moyenne pondérée (Commandement ×3, défenses ×2, autres ×1, surcharge ×6).
- **Structure** = l'état de dégâts (attaques, Essaim), de 0 à 100 %.
- **État de la base = état des bâtiments × structure** (ex. 90 % × 74 % = 67 %).
- **Rendement = état de la base au carré** (67 % → 45 %) : production, force des défenses et vitesse des chantiers. Sous **50 %** d'état,
  chantiers et améliorations sont bloqués. 0 % : règles de D35 (sécurisation).
- Réparer la structure : bâtiment **Maintenance** (+1 %/h par niveau, +1 %/h par Boîte à outils posée) ou service **Linoi Repair** à la
  Métropole (immédiat, **100 cr par %** en démo). Raison : rendre la surcharge et les dégâts coûteux pour pousser à ranger, vendre et réparer.

**D131 · 02/12/2026 · Vue Composant de la base sur le modèle de la vue Composant d'une flotte** (demande de Jonathan ; remplace la grille de D128) :
en haut, comme pour la Flotte 1 : l'image de la base à gauche, à droite RIVERDALE NIV 19 et des barres à segments (Bâtiments, Structure,
Base, Rendement) puis trois cases (État de la base, Entrepôt, Énergie) ; dessous, une barre d'alertes avec Linoi Repair et Maintenance.
Puis **un bâtiment par ligne** : image 150 × 84 (ou pictogramme dans sa couleur), nom, état du moment, NIVEAU, ses emplacements en
pastilles (image + nom + quantité ; cases vides en pointillé), chiffre clé à droite, flèche pour ouvrir les réglages. La couleur propre
du bâtiment reste en liseré à gauche. Plus de bouton « Vendre au Comptoir » dans la fiche d'un objet.
**Bâtiments ajoutés** (déjà dans la BIBLE §5.1) : **Lance-missiles** (missiles SAM contre les raids aériens, compte comme défense ×2),
**Fusionneur** (3 objets identiques → 1 objet de niveau supérieur), **Recycleur** (scories → ferrite). 18 bâtiments au total.

**D132 · 02/12/2026 · Vue Composant en « tableau de bord » : liste de tuiles + fiche du bâtiment + inventaire en bas** (audit demandé par
Jonathan, « ça fait vieux jeu » ; remplace la présentation de D131). Problèmes relevés : 18 lignes de même poids à faire défiler (rien ne ressort),
chiffres répétés trois fois en haut, chaque ligne coupée en 7 zones de petit texte, réglages en accordéon qui allongent encore la page,
inventaire au milieu de la liste, déplacements d'objets qui obligent à faire défiler. Nouvelle structure, tout tient sur un écran :
1. **Bandeau** : image de la base, RIVERDALE, anneau d'état de la base (avec Bâtiments, Structure, Rendement) et alertes **avec leur bouton
   d'action** (Linoi Repair, Maintenance, Ranger, Régler).
2. **À gauche, les bâtiments en tuiles** (pictogramme dans leur couleur, niveau, état en barre, pastille d'alerte), filtres par famille et
   « ⚠ À surveiller ». Toute la base se voit d'un coup d'œil, sans défiler.
3. **Au centre, la fiche du bâtiment choisi** : grande image, nom, chiffre clé, jauge, emplacements en grand, puis ses réglages directement.
4. **En bas, l'inventaire de l'Entrepôt** toujours visible (sauf quand l'Entrepôt est ouvert au centre).
Déplacer un objet : clic sur l'objet → DÉPLACER → les tuiles des bâtiments qui l'acceptent brillent avec un « + » → clic sur la tuile → clic sur
la case. Plus aucun défilement nécessaire.

**D133 · 02/12/2026 · Vue Composant utilisable en résolution moyenne** (retour de Jonathan : « inutilisable sur résolution moyenne ») :
sous 1560 px de large, les tuiles des bâtiments passent **en bandeau horizontal** au-dessus de la fiche (au lieu d'une colonne de 330 px),
le bandeau du haut tient sur **une ligne** (anneau plus petit, alertes sur une ligne, résumé et note masqués), et sous 1300 px les petites
barres d'état sont masquées. Sous 860 px de haut, l'image de la fiche passe de 190 à 120 px. L'inventaire du bas peut être **masqué**
(il réapparaît pendant un déplacement d'objet). Raison : la fiche du bâtiment doit garder l'essentiel de la place.

**D134 · 02/12/2026 · Vue Composant : palette réduite à trois rôles** (retour de Jonathan : « trop de couleurs, ça se mélange » ; remplace
les couleurs propres par bâtiment de D128) : **neutre** (gris-bleu et blanc) pour tout ce qui va bien — pictogrammes, objets, cadres ;
**cyan** pour la sélection et les actions (tuile choisie, objet en main, bouton principal) ; **ambre / rouge** seulement pour ce qui demande
d'agir (alerte, état bas, surcharge). L'anneau d'état suit la même règle (cyan ≥ 90 %, ambre ≥ 60 %, rouge en dessous). Les bâtiments se
reconnaissent par leur pictogramme, leur image et leur famille : en mode « Tout », les tuiles sont rangées sous les titres Essentiel,
Logistique, Production, Flottes, Défense.

**D135 · 02/12/2026 · Page « Résumé de l'avant-poste » ; la vue Composant devient la page des bâtiments** (demande de Jonathan) :
l'état de la base, les alertes et les chiffres clés quittent la vue Composant pour une **page à part** (AvantPoste.dc.html) : grand titre
RIVERDALE, anneau d'état (bâtiments × structure, rendement), liste « À faire » avec boutons (Linoi Repair, Maintenance, Ranger, Régler…),
chiffres clés (énergie, CPU, Entrepôt, minerai, flottes), état des bâtiments par famille et chantiers en cours ; chaque ligne ouvre le
bâtiment dans la vue Composant. Dans la vue Composant : **plus de bandeau ni de filtres** ; la bannière du bâtiment porte un lien retour
« ‹ RIVERDALE · ÉTAT x % » vers le résumé et, en bas, la **barre pour passer d'un bâtiment à l'autre** (‹ › et pictogrammes rangés par famille,
pastille d'alerte, « + » quand un objet en main y va). L'inventaire n'a plus de contour rouge (seules les cases en trop restent marquées) ; il est collé tout en bas de l'écran, sur toute la largeur, sans bordure ni bouton masquer/ouvrir.

**D136 · 02/12/2026 · Le résumé de l'avant-poste devient la première « page » de la vue Composant ; fiche des objets dans l'écran de bord**
(demande de Jonathan ; précise D135) :
- Le **résumé** se présente comme la page d'un bâtiment : même bannière (image de la base, RIVERDALE NIV 19, rendement en chiffre clé),
  puis l'anneau d'état, « À faire » avec boutons, chiffres clés et chantiers. C'est la page d'arrivée de la vue Composant.
  AvantPoste.dc.html ouvre simplement la vue Composant sur le résumé.
- **Barre des bâtiments** dans la bannière : plus de flèches ; **toute la liste**, rangée par catégorie (Avant-poste, Essentiel, Logistique,
  Production, Flottes, Défense) avec leur titre, sur deux lignes si besoin.
- **Fiche d'un objet** (aperçu + actions) : elle s'ouvre **dans l'écran de bord** (minimap / visiophone, D127) au lieu d'un panneau à part :
  l'écran montre l'objet (« OBJET · TOURELLE »), dessous la description, où il se pose, et les boutons DÉPLACER, RANGER, ✕. Un appel reste
  prioritaire ; pendant qu'un objet est affiché, pas de publicité.
- **Inventaire** : collé en bas, il s'arrête avant les boutons Discord / smartphone / plein écran.

**D137 · 02/12/2026 · Pas de surcadence pour l'instant ; poser un objet depuis sa fiche** (demande de Jonathan) :
- La **surcadence** (cadence au-delà de 100 %, modules de cadence, usure qui en découle) est **retirée pour l'instant** : les bâtiments tournent
  à 100 %, la Centrale n'est plus en alerte, la fenêtre de réglage n'affiche plus la cadence. La surcharge de l'Entrepôt (D130) reste.
  (Met en pause la partie cadence de D64 et l'usure par surcadence de D36/D130.)
- Sur la page d'un bâtiment, l'**inventaire grise** les objets qui ne peuvent pas y aller et entoure de cyan ceux qui le peuvent ; tous restent
  cliquables.
- On pose un objet **par sa fiche** (dans l'écran de bord) : le premier bouton propose « METTRE DANS <bâtiment affiché> » quand l'objet y va
  (il remplit la première case libre ou complète une pile) ; s'il n'y a plus de place, la fiche le dit. DÉPLACER reste pour l'envoyer ailleurs.

**D138 · 02/12/2026 · Bâtiments de la base réorganisés ; Tour de drones ; plus de Caserne ; plus de cadence nulle part** (demande de Jonathan) :
- Familles : **Essentiel** (Commandement, Centrale, Tour de drones) · **Logistique** (Entrepôt, Quai) · **Production** (Foreuse, Raffinerie) ·
  **Ligue Worker** (Fonderie, Façonneuse, Assembleur — bâtiments de la ligue Worker) · **Craft** (Atelier, Fusionneur, Recycleur) ·
  **Flottes** (Spatioport) · **Défense** (Périmètre, Lance-missiles).
- **Tour de drones** (nom provisoire) remplace la Maintenance **et** l'Espionnage : ses drones **réparent** la structure, **explorent** les
  environs et **protègent la fréquence** contre les espions. Emplacements : drones et outils (Boîte à outils +1 %/h de réparation).
- **Caserne supprimée** de la base (et de la vue Composant ; sa page est marquée périmée sur le canevas). Les unités au sol de D30–D37
  sont donc à repenser (Q-SOL dans QUESTIONS.md).
- **Cadence retirée de toutes les pages bâtiments** (Réglages, vue Lieu, Caserne, mobile) ; complète D137.
- Plus de signal « en marche » : seuls les problèmes et le travail en cours sont signalés.
- La barre des bâtiments n'a plus d'icône « Avant-poste » : on revient au résumé par le bouton « ‹ RIVERDALE » de la bannière, et la vue
  Composant s'ouvre directement sur le résumé.
- **Case libre** : un clic sur un emplacement vide ouvre dans l'écran de bord la liste des objets compatibles de l'inventaire, à poser en un clic.

**D139 · 02/12/2026 · Améliorer / rétrograder dans l'écran de bord ; réglages épurés ; en-tête fixe des compagnies** (demande de Jonathan) :
- Les boutons **AMÉLIORER · NIV. x** et **RÉTROGRADER · NIV. y** de la fenêtre de réglage ouvrent leur fiche **dans l'écran de bord**
  (minimap / visiophone) : nouveau niveau, durée, gain ou ressources rendues (80 %), coût, puis **LANCER L'AMÉLIORATION** ou **RÉTROGRADER**.
- Plus de boutons secondaires dans les réglages : ni « Mettre en veille », ni liens « Acheter des ROBX », « Vendre à Sellr », « Quai »,
  « Flottes »… (ces actions se font ailleurs : Métropole, Quai, barre de navigation).
- Les pages des **compagnies de la Métropole et du BlackMarket** gardent leur **en-tête fixe** en haut pendant le défilement, avec le
  bouton retour toujours visible.
- En **vue Composant**, l'écran de bord reste **ouvert** (il n'est plus réduit en veille) : sans appel ni objet, il affiche un **signal
  brouillé** (neige, bande qui défile, « SIGNAL BROUILLÉ · aucune transmission ») et des **publicités piratées** passent par intermittence
  (1re après ~9 s, puis toutes les ~30 s). Ailleurs, l'écran montre la minimap comme avant (D127).

**D140 · 03/12/2026 · Vue Composant mise à jour selon les règles Gameplay D301 à D323** (brief de la conversation Gameplay, docs/BRIEF-INTERFACE.md) :
- **Familles** : ESSENTIEL (Commandement, Centrale, Tour de drones) · LOGISTIQUE (Entrepôt, Quai) · PRODUCTION (Foreuse, Raffinerie) ·
  **INDUSTRIE** (Fonderie, Façonneuse) · CRAFT (Atelier, Fusionneur, Recycleur) · FLOTTES (Spatioport) · DÉFENSE (Périmètre) ·
  **LIGUE RAIDER** (Lance-missiles, seul bâtiment de ligue de Vasco). L'Assembleur disparaît : ses recettes (Rotor, Plaque renforcée, Circuit)
  passent dans la Façonneuse (D308, D309).
- **Améliorer = immédiat, puis recharge** (D301) : le bouton est dans l'en-tête du bâtiment (D320), avec le coût (B × 1,18^(n−1) TX + matériaux
  du palier) ; la confirmation se fait dans l'écran de bord (D139). Ensuite le bouton devient « RECHARGE 1 min 49 s » et le compte à rebours
  tourne ; rétrograder rend 80 % et recharge moitié. Le résumé de l'avant-poste liste les recharges en cours (« Recharges et travaux »).
  Les boutons d'amélioration sont retirés de la fenêtre de réglage.
- **Énergie en MW** (D303) : chaque bâtiment affiche sa consommation c0 × (1 + 0,15 × (n−1)) MW (le quart au niveau 0) ; la page de la Centrale
  détaille « qui consomme ». En déficit, alerte « délestage » dans À faire et Foreuse ralentie. L'en-tête garde « WATT » (valeurs en MW).
- **Entrepôt au poids** (D305, D306) : capacité 10 t × 1,12^(n−1) (19,7 t au niv 7), chaque objet a un poids ; l'inventaire garde l'affichage
  en cases mais compte « 17,7 t / 19,7 t » ; −10 % d'état par tranche de 10 % en trop ; au-delà de 30 % en trop, plus rien n'y entre.
- **Page de la Centrale** (D320 à D323) : nouvelle brique `Centrale.dc.html`, reprise du banc « La Centrale en jeu » : Énergie de la base,
  Salle des machines, outils, Combustible (cases + priorités), Puissance (MANUEL à valider + verrou 5 min, AUTO avec le Régulateur), journal.
  Sur PC l'écran de bord est la minimap (fiche de l'équipement, liste « POSER / REMPLACER » depuis l'Entrepôt, RETIRER) ; sur mobile, une
  fiche collée en bas de l'écran. Pompes, chaudières, turbines, outils et combustibles sont de vrais objets de l'Entrepôt de la base
  (un clic dessus dans l'inventaire, sur la page de la Centrale, ouvre leur fiche de pose).
- **Base neuve** (D317, D321) : deux nouvelles planches « Base neuve » (PC et mobile) montrent la base à l'arrivée : tout au niveau 0,
  28 MW consommés, ligne d'origine 39 MW nets, 1 t de charbon, pas encore de bâtiment de ligue.
- **Démo Riverdale recalée** : Centrale niveau 10 (3 lignes : Gen II, Gen I, d'origine ; Économiseur posé ; MANUEL 90 %) = 220 MW pour
  214 MW consommés ; Foreuse niveau 5 = 2 cases, 12 ROBX Gen I, 300 kg/h (BIBLE §5.4). Avec l'ancienne Centrale niveau 6, la base aurait été
  en déficit permanent.

**D141 · 03/12/2026 · Centrale : aperçu avant de valider, réglage par ligne, illustrations des machines** (demande de Jonathan) :
- Tant qu'un nouveau réglage n'est pas validé, un encadré **« SI VOUS VALIDEZ »** compare maintenant / après / écart : production, part de la
  base alimentée, combustible brûlé (par heure et par jour), coût du combustible par jour, autonomie du stock, usure ; puis une phrase
  (« vous économisez 227 kg par heure, soit 28 % (5,5 t par jour), mais la base tournera à 80 % »).
- Chaque ligne a un **menu déroulant** : suit la charge générale · limitée à 75 / 50 / 25 % · **arrêtée** (ni eau, ni combustible, ni MW).
  Ce choix fait partie du réglage : il passe par VALIDER et le verrou de 5 min (D323), et l'aperçu en tient compte.
- **Illustrations** dessinées (provisoires) de la pompe, de la chaudière et de la turbine dans chaque emplacement : la couleur suit la
  génération, la flamme prend la couleur du combustible brûlé, les pièces tournent plus ou moins vite selon le débit, tout s'éteint quand la
  ligne est arrêtée. Images définitives à produire par Jonathan (IMAGES-A-PRODUIRE.md).

**D142 · 03/12/2026 · Centrale : réglages dépliables par ligne, combustible et quantité allouée par ligne, outils à part, blocs repliables, photos** (demande de Jonathan ; remplace le menu déroulant et les dessins animés de D141) :
- Chaque ligne a un bouton **RÉGLAGES ▾** qui déplie un panneau **sous la ligne** : **Réglage général** (suit la charge de la Centrale et l'ordre
  des combustibles) ou **Réglage propre à la ligne** : charge de la ligne (0 = arrêtée, jusqu'à 150 %), **combustible de la ligne** (ou l'ordre
  général) et **quantité allouée** (sans limite, ou une quantité réservée avec l'estimation des heures de marche). Quand la quantité allouée est
  épuisée, la ligne revient à l'ordre général (choix provisoire Q-I5). Tout passe par VALIDER et le verrou de 5 min ; l'aperçu « SI VOUS VALIDEZ »
  est rappelé dans le panneau de la ligne.
- **Lignes repliables** : fermées par défaut, une ligne n'affiche qu'un résumé (générations, état, MW, réglage) ; on l'ouvre pour voir ses équipements.
  Les blocs Énergie, Salle des machines, Outils, Combustible, Puissance et Journal se replient aussi (Journal fermé par défaut).
- **Outils** : bloc à part, indépendant de la salle des machines.
- **Plus d'animation** : chaque équipement montre une **photo** (provisoire, Unsplash), bordée de la couleur de sa génération, grisée quand la
  ligne ne tourne pas.

**D143 · 03/12/2026 · Lignes de la Centrale simplifiées ; objet prioritaire dans l'écran de bord ; pas de pub pendant une sélection ; Tour de drones dans Flottes** (demande de Jonathan) :
- Une ligne fermée tient sur une rangée : LIGNE n · trois pastilles (POMPE II · CHAUD. II · TURB. II, en orange celle qui freine) · MW · RÉGLAGES ;
  dessous, l'état et le réglage. Ouverte : trois cartes d'équipement côte à côte (photo en haut, génération, capacité, ce qu'il fait), plus de
  flèches eau/vapeur. La page s'adapte à la largeur réelle de sa colonne (écrans moyens : pastilles sous le titre ; colonne étroite : cartes
  empilées, photo à gauche).
- Un clic sur un objet ou un équipement l'ouvre **toujours** dans l'écran de bord (minimap / visiophone) : s'il sonnait un appel, l'appel passe en
  « manqué » (bouton Rappeler) au lieu de cacher l'objet.
- Les publicités piratées ne passent **que si rien n'est sélectionné** (ni objet, ni appel, ni com rapide).
- La **Tour de drones** passe dans la famille **FLOTTES** (avec le Spatioport), PC et mobile.

**D144 · 03/12/2026 · Vue Lieu (IsoBase) alignée sur la vue Composant** (demande de Jonathan ; suit D138, D140 à D143) :
- Base de Vasco : **plus de Caserne, plus de tourelles posées à part, plus d'Assembleur ni d'Espionnage**. La **Tour de drones** prend la place de
  l'Espionnage ; le **Lance-missiles** (ligue Raider) prend celle de la Caserne ; **Fusionneur** et **Recycleur** apparaissent. Mêmes 15 bâtiments et
  mêmes niveaux que la vue Composant (Commandement 9, Centrale 10, Tour de drones 2, Entrepôt 7, Quai 4, Foreuse 5, Raffinerie 3, Fonderie 2,
  Façonneuse 2, Atelier 2, Fusionneur 1, Recycleur 1, Spatioport 8, Périmètre 4, Lance-missiles 2). Un clic sur la Centrale ouvre la page de la Centrale.
- **Les tourelles sont dans le Périmètre** (D129) : pendant le replay d'une vague, c'est le Périmètre qui tire, une fois par tourelle posée (3 chez Vasco).
  Le Lance-missiles ne tire pas sur les Rampants (il vise les raids aériens).
- Base visitée (Korvin) : même règle (Tour de drones à la place de la Caserne, Périmètre à 4 tourelles, plus de tourelles isolées).
- Palette « CONSTRUIRE » : Caserne et Tourelle retirées ; restent le Piège à mines et un 2ᵉ Entrepôt (choix provisoire Q-I6).

**D145 · 03/12/2026 · Secteur Hélia : trois systèmes solaires** (demande de Jonathan ; corrige D114 « un système = un secteur ») :
- Le **secteur Hélia** contient désormais **trois systèmes**, chacun avec 3 planètes et sa **porte de saut** impériale (inactive), tous différents :
  - **Hélia** (le nôtre) : étoile jaune, ceinture d'astéroïdes, brume au-delà de la porte — Teide, Aliare, Celean.
  - **Orvande** : **naine rouge**, orbites serrées, disque de poussière rouge — **Jademe** (jungle et marais), **Veyra** (verrouillée face à
    son étoile : désert de sel d'un côté, nuit de glace de l'autre, vie sur la bande du crépuscule), **Ossane** (géante gazeuse violette à tempête rouge).
  - **Kessir** : **étoile double bleue**, orbites larges, une comète — **Naesepe** (océan, archipels de corail, cyclones), **Thalys** (cristaux
    irisés), **Méride** (brume de soufre, lacs d'acide).
  Aucun biome ne reprend volcans/mers (Teide), désert ferreux (Aliare) ou glace (Celean). Dasihaul (lave) reste en réserve.
- Vue Espace PC : onglets **HÉLIA · ORVANDE · KESSIR** sous « SECTEUR HÉLIA » ; en dézoomant on voit les trois systèmes reliés par les voies
  des portes (Hélia ↔ Orvande, Hélia ↔ Kessir) ; clic sur le nom d'un système lointain = on y va ; la Galaxie s'ouvre au-delà. Les 6 planètes
  sont « hors de portée » (portes inactives) : fiche avec système, biome et statut, pas de vue surface.
- Mobile : onglets des trois systèmes, schéma et fiches des planètes de chacun. Galaxie : infobulle « Systèmes Hélia, Orvande et Kessir ».

**D146 · 03/12/2026 · Capitale mobile en catalogue** (comme D77 sur PC) : bandeau doré (Capitale, gouvernement, trésor, citoyens), puis les
5 institutions en vitrines (Parlement en grand avec sa photo, les 4 autres en bandes avec icône) ; un toucher ouvre le service, « ‹ CAPITALE »
revient. Les anciens onglets du haut sont retirés.

**D147 · 03/12/2026 · Écran de bord sur mobile** (suite de D93 / D127) : sur mobile, l'écran de bord est en mode **fil NNN + visiophone, sans
minimap** (la vue elle-même est déjà la carte). Lieu et Planète : petit cadre flottant en haut à droite (250 px) ; Espace et Composant : bande
pleine largeur en tête de page. Un appel ouvre l'écran **vers le bas, dans le cadre** (nouveau réglage « ecran = dedans » de la brique
MiniCarte ; sur PC rien ne change). Réductible comme sur PC. Choix provisoire Q-I7.

**D148 · 03/12/2026 · Vue Espace : astres refaits, brume et nuages d'astéroïdes autour de chaque système** (demande de Jonathan) :
- **Planètes** : textures fines (512 × 256, calculées en arrière-plan après une première version rapide), rendu à la résolution réelle de l'écran,
  transition jour / nuit douce avec lueur du crépuscule, lumière d'appoint côté caméra (la face de nuit reste lisible), atmosphère en croissant
  tournée vers l'étoile, reflets du soleil sur l'eau, l'acide et les cristaux, ombre des nuages ; planètes un peu plus grandes (+18 %).
- **Étoiles** : surface granuleuse qui tourne, bord assombri, couronne de jets lumineux (jaune pour Hélia, rouge pour Orvande, bleue pour Kessir).
- **Autour de chaque système** : un nuage d'astéroïdes (poussière + gros rochers éclairés par l'étoile) juste avant la porte de saut, puis le
  **brouillard de guerre** (D116) étendu à Orvande (teinte rouille) et Kessir (teinte bleutée).

**D149 · 03/12/2026 · Soleils refaits ; vue Espace plus légère** (demande de Jonathan) :
- **Chaque étoile est dessinée pour de vrai** : surface en plasma qui bouillonne (granulation, rotation plus rapide à l'équateur), taches solaires,
  bord assombri et liseré de chromosphère, couronne en jets qui tournent lentement, protubérances en filaments qui montent et retombent, léger
  trait d'objectif. **Hélia** : jaune orangé, taches et protubérances. **Orvande** (naine rouge) : grosses cellules, taches nombreuses,
  protubérances fréquentes et une éruption toutes les ~20 s. **Kessir** : deux étoiles bleues à aigrettes ; la grande arrache un courant de
  plasma à la petite et l'enroule en disque autour d'elle.
- **Chargement** : textures de départ plus petites, textures fines calculées par petits morceaux (d'abord le système affiché), ciel 4 fois moins
  coûteux ; planètes et soleils redessinés au plus 11 à 14 fois par seconde au lieu de chaque image, petites planètes en simple disque.

La conversation principale continue à D128, D129… ; la conversation Cartes numérote à partir de D150. Ainsi les deux conversations
ne prennent jamais le même numéro.
