# Décisions D1900 à D1999 — Branche « vitesse »

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier. Plage prise par Code le 24/12/2026 pour le temps de chargement et l'optimisation (branche `vitesse`, dossier `code-vitesse`).

**Demande de Preda (24/12)** : « il faut que tu optimise les textures, models 3d et tout ce que tu peux pour que ce soit très fluide et léger pour les petites configs », puis « je vais en redemarrer une qui va ce focaliser sur le temps de chargement et l'optimisation ». Rien ne change dans les règles, l'équilibrage, les aspects et les animations.

**Mesures avant et après** (24/12, sur ce PC, navigateur neuf à chaque fois, même serveur, avant et après en alternance, deux tours). « Petite configuration » : processeur ralenti quatre fois, 1024 × 768, liaison à 9 Mbit/s ; c’est une simulation, la carte graphique reste celle du PC.

| | Petite config., avant | après | PC, avant | après |
|---|---|---|---|---|
| Page d'accueil tranquille | 20,0 s | 1,0 s | 5,0 s | 6,1 s (bataille en 3D, sans figer) |
| Ouvrir sa base, première fois | 7,1 s | 4,0 s | 0,85 s | 0,55 s |
| Rouvrir sa base | 1,6 s | 1,0 s | 0,33 s | 0,17 s |
| Aller à la Métropole (tout affiché) | 1,6 s | 0,7 s | 0,06 s | 0,08 s |
| Aller à la Capitale (tout affiché) | 1,7 s | 1,0 s | 0,38 s | 0,08 s |
| Prendre les commandes du mécha | 8,0 s | 4,1 à 7,9 s | 2,3 s | 1,7 s |
| Mémoire de la page de jeu | 217 Mo | 161 Mo | 195 Mo | 146 Mo |

La plus longue pause de la page d'accueil : 5,1 s → 0,07 s sur la petite configuration.

**D1900 · 24/12/2026 · Le moteur du navigateur, deux fois plus léger.** Les fichiers `donnees/*.toml` ne partent plus chez le joueur avec de quoi les lire : la construction les lit et les range dans un format serré (`crates/moteur/src/compact.rs`, `crates/moteur-wasm/build.rs`). Le navigateur n'a plus de lecteur TOML. Profil de construction `web` (`Cargo.toml`), employé par `outils/moteur-wasm.sh` et le `Dockerfile`.
- À recevoir : 2 106 Ko → 1 119 Ko. Sur l'appareil : 13,0 Mo → 4,9 Mo.
- Mêmes résultats : l'empreinte des calculs du banc est identique avant et après, et un essai compare les chiffres emballés à ceux des fichiers (`les_paquets_du_navigateur_disent_la_meme_chose`).
- **À savoir** : un nouveau fichier de `donnees/` lu par le navigateur doit entrer dans `paquets()` (`donnees.rs`) ; si `compact.rs` ne sait pas ranger une nouvelle sorte de valeur, la construction et l'essai le disent.

**D1901 · 24/12/2026 · Les pages et les textes à la demande.** Chaque grande page du jeu est un fichier à part (`client/src/lib/pages.svelte.ts`) ; les autres se téléchargent ensuite, une par une, pendant que le joueur lit la première. Les textes du jeu ne se chargent plus avec la page d'accueil (`client/outils/textes-separes.mjs`). Sur une page pas encore arrivée, la page quittée reste à l'écran.
- Une page absente (nouvelle version mise en ligne pendant la partie) : le jeu se relit tout seul, au même endroit, au plus une fois par minute.
- **À savoir** : une nouvelle page du jeu s'ajoute à `CHARGEURS` et à `pageDe`, jamais par un import direct dans `Jeu.svelte`.

**D1902 · 24/12/2026 · Ce qui ne change jamais se calcule une fois.** Les places des mines, de l'Iris et des barrages (chercher la terre ferme) arrivent toutes faites ; les exemples de la Façonneuse se lisent une fois ; l’état de la base se calcule seulement quand une amélioration le demande.
- Premier calcul de la base : 134 → 57 ms. Calcul de chaque seconde : 5,3 → 3,2 ms.

**D1903 · 24/12/2026 · Départ en parallèle.** Un joueur déjà venu sur cet appareil (`fondation.connu`, dans la mémoire du navigateur, sans aucune donnée personnelle) voit partir en même temps le jeu, le moteur et sa base, au lieu de l'un après l'autre. Pendant la saisie du mot de passe, le jeu se prépare (`client/src/lib/depart.ts`).

**D1904 · 24/12/2026 · Le replay et l'Excavation se gardent un an.** Leurs dossiers portent l'empreinte de leur contenu : le navigateur ne les redemande plus (`range_par_empreinte`, `securite.rs`). Les pages `.html` restent revérifiées à chaque fois.

**D1905 · 24/12/2026 · Les images.** 166 photos passées de `.jpg` et `.png` à `.webp`, aux mêmes dimensions : 15,9 Mo → 9,1 Mo, ressemblance d'au moins 0,965 sur 1 pour chacune (mesure SSIM). 25 vignettes (`client/src/images/vignettes/`) pour les images montrées en petit : annuaire, Capitale, colonne de gauche. L'image entière reste partout où elle s'affiche en grand.
- **À savoir** : une image en grand et en petit = `vignette('nom', image)` (`client/src/lib/vignettes.ts`).

**D1906 · 24/12/2026 · Les polices d'abord.** Le navigateur dessinait la page avec les polices de Windows, puis tout une seconde fois avec celles du jeu. Les quatre polices de tous les écrans se demandent dès la première ligne de la page (`client/outils/polices-devant.mjs`).

**D1907 · 24/12/2026 · L'Excavation arrive d'un coup.** La page demande tous ses morceaux et ses photos ensemble (`client/outils/ranger-replay.mjs`), les bruits à côté. Quand le mécha est prêt à partir, ces fichiers se prennent pendant que le joueur lit la page de l'étage (`client/src/lib/scene-avance.ts`), sauf en économie de données. Rien ne change dans la descente. Essayé et abandonné : fabriquer les modèles pendant que la carte graphique prépare ses programmes (5 % de mieux seulement, et la page se fige plus longtemps).

**D1908 · 24/12/2026 · Page d'accueil : l'image fixe sur les petites machines.** La bataille en 3D part une fois la page posée, et seulement si l'appareil a de la réserve (au moins quatre cœurs, et un petit calcul mesuré : `client/src/lib/puissance.ts`). Sinon l'image fixe reste, comme déjà au téléphone. C'est le seul endroit où l'on voit une différence, et seulement sur une machine lente.

**D1909 · 24/12/2026 · Le replay ne fige plus la page.** Les images du sol et des explosions se déplient à côté du calcul (vérifié : les 30 images arrivent identiques, au point près, dans la carte graphique, trois à quatre fois plus vite). Les modèles se fabriquent un par un, avec une pause entre deux.

**D1910 · 24/12/2026 · La carte Planète ne se fige plus à l'ouverture.** Après chaque image envoyée, la page demandait à la carte graphique sa finesse maximale en biais, et attendait la réponse : 0,7 s d'arrêt à l'ouverture. La question se pose une seule fois, avant le premier envoi (`client/src/lib/terrain-gl.ts`). Même image.
- **À savoir** : jamais de question à la carte graphique (`getParameter`, `getError`, `readPixels`) juste après un envoi d'image.


## Second tour (24/12) : la charge du serveur, et ce qui pesait encore chez le joueur

**Demande de Preda (24/12)** : « relance une verification general pour essayer de trouver de nouveau de quoi optimiser afin de diminuer la charge server ainsi que le client ». Le premier lot (D1900 à D1910) est sur le site de test depuis le 24/12 (`8980cd87`).

**Mesures** (60 colonies d'essai sur la même planète, l'ancien serveur et le nouveau l'un après l'autre ; pour une lecture, travail du processeur en millièmes de seconde, jeu + base de données) :

| Lecture | Avant | Après |
|---|---|---|
| La base du joueur | 19 + 57 | 9 + 15 |
| L'effort de guerre | 20 + 42 | 1 + 3 |
| Les voisins | 5 + 16 | 1 + 1 |
| Les colonies de la planète | 8 + 23 | 4 + 6 |
| Les rapports | 7 + 14 | 2 + 3 |
| Les trains | 5 + 12 | 1 + 1 |

Ouvrir sa base : réponse en 79 → 26 ms, 303 demandes à la base de données → 96, 174 lignes réécrites → 1. Mémoire du serveur : la même (42 Mo).

Chez un Worker qui n'a encore rien fait de la journée, page ouverte sans toucher à rien : calcul de fond 24,5 → 4,2 ms par seconde sur ce PC. Sur une petite machine simulée (processeur ralenti quatre fois, 1024 × 768), les 67 pages du jeu occupent en moyenne 9,9 → 4,5 % du processeur. Restent la Fonderie, la Façonneuse, l'Assembleuse et le Constructeur (22 à 30 %) : c'est leur scène animée, validée, qui baisse déjà sa qualité toute seule et s'arrête hors de l'écran.

**D1911 · 24/12/2026 · Écrire ensemble, et seulement ce qui change.** Trains, stocks, hordes, couvées et bastions s'enregistraient ligne par ligne, même sans changement. Une seule écriture par sorte, limitée aux lignes qui ont changé.
- **À savoir** : dans le serveur, jamais une requête par ligne dans une boucle ; `unnest` pour écrire en une fois, `is distinct from` pour ne rien réécrire à l'identique.

**D1912 · 24/12/2026 · Les colonies déjà lues restent en mémoire.** La carte, les rapports, les hordes, les raids et les trains relisaient l'état entier de toutes les colonies à chaque fois. `crates/serveur/src/etats_lus.rs` les garde tant que leur ligne n'a pas changé dans la base de données (la version donnée par PostgreSQL fait foi) ; dix minutes sans demande, et elles s'en vont ; 800 au plus.
- **À savoir** : lire les colonies d'une planète = `etats_lus::colonies`, en lecture seule ; écrire passe toujours par la base de données.

**D1913 · 24/12/2026 · Une page cachée ne demande rien.** Les écrans qui se relisent régulièrement s'arrêtent quand l'onglet est caché et se remettent à jour au retour (`enRonde`, `client/src/lib/ronde.ts`). Le Tchat garde son rythme (D1434).

**D1914 · 24/12/2026 · Les commandes du jour, tirées une seule fois.** Chez un Worker, dès que le jour changeait, tout le tirage se refaisait à chaque lecture, et à chaque seconde dans la page du joueur, jusqu'à sa prochaine action : sur une petite machine, c'était presque tout le travail de fond du jeu. Le serveur les tire maintenant à la première lecture du jour et les garde (une écriture par Worker et par jour, qui ne compte pas pour une action) ; une page laissée affichée au changement de jour relit sa base une fois, dans la minute. Le tirage lui-même va deux fois plus vite.
- Mêmes commandes : 900 tirages comparés avant et après, 1 800 commandes identiques ; deux essais gardent la règle (`gardees_d_avance`, `les_commandes_du_jour_se_tirent_une_fois`).
- Cette écriture se fait une fois les couvées relâchées : une action verrouille la base du joueur, puis les couvées ; l'ordre inverse bloquerait les deux (trouvé à la relecture, avant tout envoi ; essai `la_premiere_lecture_du_jour_laisse_passer_une_action`).
- **À savoir** : `GET /api/base` rend la base telle qu'à la dernière action, et la page la fait avancer elle-même chaque seconde. Un calcul cher placé dans `temps::avancer` se paie donc à chaque seconde, chez tout le monde.

**D1915 · 24/12/2026 · Les scènes des ateliers laissent dormir la page entre deux images.** Le moteur des scènes dessine trente images par seconde, mais la page se réveillait à chaque rafraîchissement de l'écran, pour ne rien dessiner. Elle attend maintenant l'image suivante (`client/src/pages/jeu/SceneFonctionnement.svelte`).
- Temps de processeur, page ouverte sans toucher à rien, processeur ralenti quatre fois, 1024 × 768, moyenne de deux passages alternés : Fonderie 24 → 15 %, Façonneuse 30 → 17 %, Assembleuse 26 → 15 %, Constructeur 39 → 24 %.
- Même rendu : cadence inchangée (34,8 ms entre deux images sur un écran à 144 Hz), et image identique au pixel près à la même heure sur la Fonderie, l'Assembleuse et le Constructeur.
- Sans WebGL2, le dessin simple qui remplace la Fonderie passe lui aussi à trente images par seconde.

**D1916 · 24/12/2026 · La base du joueur, elle aussi gardée en mémoire.** Tant qu'une page est ouverte, le jeu demande les menaces toutes les 15 secondes et le Tchat toutes les 45 : le serveur relisait la base entière du joueur deux fois pour l'un, trois fois pour l'autre. Elle se lit maintenant dans la mémoire de D1912 (`etats_lus::du_joueur`, `etats_lus::de_la_base`), relue dès que sa ligne a changé.
- Processeur du serveur, 60 colonies, trois passages alternés sur un PC chargé (médiane) : menaces 9 → 4,2 ms, Tchat 9,9 → 4,5 ms, dépannages 2,2 → 1 ms. Mêmes réponses.
- **À savoir** : lecture seule, comme D1912. Une action verrouille et relit sa base elle-même.

**D1917 · 24/12/2026 · Une action n'écrit que ce qui a changé.** Chaque action d'un joueur fait avancer deux fois sa planète (avant et après l'action), et le serveur renvoyait à chaque fois à la base de données tous les stocks de l'État, tous les bastions et toutes les couvées, même identiques. Il compare maintenant avec ce qu'il vient de lire et n'envoie que les différences (`trains_etat::lire_pour_ecrire` et `ecrire_changes`, `front::garde_pareil`, `hordes::ecrire_stocks` et `ecrire_avancees`).
- Une action, 60 colonies, 24 séries alternées sur un PC chargé (médiane) : réponse 80 → 58 ms, processeur de la base de données 64 → 45 ms, temps passé à écrire 17 → 5 ms, demandes 198 → 186.
- Mêmes règles, mêmes résultats : sur une copie de contrôle, 2 386 écritures ont été comparées à ce que l'ancienne version aurait gardé, pendant les 103 parcours du serveur ; aucun écart.
- **À savoir** : seules les lignes verrouillées depuis leur lecture (`for update`) peuvent se comparer ainsi en mémoire.
- Essayé et non gardé : plus de demandes préparées par connexion (100 → 600 : 7 % au plus, contre de la mémoire) ; les records des épreuves lus en mémoire (une seule page, et plus cher au-delà de 800 colonies). Rien à faire pour la compression des réponses : Cloudflare s'en charge.
