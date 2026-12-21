# Audit de la prise en main (tutoriel) — 20/12/2026

Demandé le 20/12 : « une prise en main plus digeste et libre, sans temps mort, comme un vrai jeu triple A ; il faut convaincre
et accrocher le joueur, or là ce n'est pas le cas ».

**Méthode** : un compte neuf créé sur le jeu d'essai local (AuditTuto, Teide), joué de l'accueil jusqu'à l'arrivée du pilote
de CashCaillou (chapitres 1 à 3) ; le reste est lu dans le scénario en vigueur (`client/src/textes/fr.json`,
`jeu.tutoriel.scenes`, étapes `TUTO_*` de `moteur/src/etat.rs`, `docs/SCENARIO-DEBUT.md`).
Rien n'a été changé dans le jeu.

---

## 1. Le verdict en une phrase

Aujourd'hui la prise en main est **une visite guidée de l'interface**, pas un début de partie : le joueur suit 84 consignes
« clique ici, ouvre ça » et 73 répliques d'explication, sans jamais rien décider, et la première vraie aventure (sortir avec
un véhicule, croiser l'Essaim) n'arrive qu'au **chapitre 6 sur 9**. Le fond est bon (l'IA, le visiophone, la mission des
caisses, la carte vivante) ; c'est l'ordre et la dose qui font décrocher.

## 2. Ce que le joueur traverse, en chiffres

| Mesure | Valeur |
|---|---|
| Étapes validées par un geste | 47 (`TUTO_TRANSFERER_IA` à `TUTO_LIBRE`) |
| Chapitres | 9 (« Le réveil » … « À l'abri ») |
| Répliques | 157, environ 3 200 mots (une nouvelle courte) |
| Consignes « clique / ouvre / va / entre » | 84 |
| Répliques à faire défiler avec « Suite » | 73 environ (déjà 8 clics de « Suite » dans le seul chapitre 1) |
| Notions et noms propres introduits | plus de 35 (TX, MW, CPU, Dégâts, État, Quai, Régie, Floresance, Preum's, K/K4/K42, Superviseurs, forts, Navigation, soute, masse, marée…) |
| Premier choix laissé au joueur | aucun : un seul chemin, tout le reste est grisé |
| Première image du monde (hors photos de bâtiments) | la carte Planète, chapitre 6 |
| Première menace concrète | la horde, chapitre 8 |
| Durée estimée | 30 à 45 minutes pour un lecteur rapide (157 répliques à lire + 84 gestes + trajets du Fox) |

Les jeux qui accrochent visent plutôt : **un premier geste satisfaisant en moins de 30 secondes, un premier choix en moins de
2 minutes, la boucle principale jouée une fois en moins de 10 minutes, puis la main au joueur.**

## 3. Les problèmes, du plus grave au plus léger

### P1 — Aucune promesse dans les cinq premières minutes
- L'accueil n'a que du texte (« Bâtis ta base, exploite la planète, tiens la frontière ») : aucune image du jeu, aucune vidéo.
- Le jeu s'ouvre sur un **écran gris** et une page de menu (Commandement) avec une console en photo. On ne voit ni la base,
  ni la planète, ni l'Essaim. Le passage du gris à la couleur est une bonne idée, mais c'est une teinte, pas un spectacle.
- Le joueur ne sait pas **ce qu'il va devenir** : il n'y a ni but affiché (« fais de cette ruine un avant-poste qui tient la
  frontière »), ni aperçu de ce qui l'attend.
- Pourtant le projet a déjà de quoi faire une entrée de grand jeu : la vue Galaxie et la vue Espace cinématiques (WebGL2),
  la carte Planète avec ses ruches et ses forts, les scènes animées des bâtiments. Rien de tout ça n'est montré au début.

### P2 — On apprend l'interface, pas le jeu
- Les gestes demandés sont des gestes d'interface : ouvrir puis **refermer** le Canal Radio (étapes 8 et 9), mettre une
  Métropole en favorite (E14M3), cocher une ligne, cliquer sur « Suite ».
- Le joueur exécute ; il ne comprend pas **pourquoi** il fait les choses ni ce qui se passerait s'il faisait autrement.
- Tout ce qui n'est pas sur le chemin est grisé (D1189) : la curiosité est punie au lieu d'être récompensée.

### P3 — Trop de notions, trop tôt, d'un seul coup
- Dès la Centrale : « Programme d'aide aux nouveaux colons… Au palier de points voté par le Parlement… s'abonner à la Régie…
  0 / 1 500 points ». Le joueur n'a encore rien fait.
- Chapitre 5 : prêt (taux, 25 % de chaque vente, intérêts), puis trois abonnements de la Régie à renouveler chaque semaine,
  avant même la première mission.
- Chapitre 6 : **17 répliques d'affilée** sur la carte (bord qui boucle, trois zooms, coordonnées, légende, trois
  Métropoles, Capitale, Superviseurs, ruches, forts et leurs couleurs, anneaux, chute d'un fort…).
- Chapitre 7 : cinq répliques sur les chiffres du Fox (niveau, puissance, blindage, usage, masse, état).
- Chaque notion est expliquée **avant** d'être utile, donc oubliée quand elle le devient.

### P4 — Des allers-retours qui ressemblent à des corvées
- Les trois robots sont posés à l'Excavation, retirés vers l'Entrepôt, affectés à la maintenance, puis **retirés encore et
  remis** à l'Excavation (étapes 13, 15, 16, 38, 39) : cinq manipulations pour les mêmes trois objets.
- Navette BASE ↔ MÉTRO à chaque étape ; deux ventes de minerai presque identiques (CashCaillou puis Sellr).
- Vider le stockage de l'Excavation existe **seulement** dans la prise en main (SCENARIO-DEBUT le dit) : on apprend un geste
  qui ne sert plus ensuite.

### P5 — Des récompenses qui découragent
- La première vente annonce **102 TX** (fiche de vente et message « Lot vendu… 102 TX ») puis le pilote n'en verse que
  **83** : c'est voulu pour l'histoire, mais le joueur apprend surtout que les chiffres de l'interface mentent.
- Tout l'argent part aussitôt chez Repair ; la base reste en ruine (25 % de dégâts). Le sentiment dominant des
  20 premières minutes est la pauvreté, sans le plaisir de voir quelque chose grandir.
- La seule grosse récompense (prime de la mission, charbon) arrive au chapitre 8.

### P6 — Pas d'enjeu avant la fin
- L'Essaim est cité dès E1M3, mais ne fait rien avant la horde du chapitre 8. Aucune urgence, aucun compte à rebours, aucune
  raison de jouer **maintenant** plutôt que demain.
- L'histoire qui donnait des raisons (prison, ronde du commandant, secret des caisses) a été retirée (D545) ; il ne reste que
  « il faut tout retaper ».

### P7 — Aucune liberté, même pour ceux qui savent
- « Passer la prise en main » n'est proposé qu'à la toute première réplique, puis disparaît (D533) : on ne peut ni sauter un
  chapitre déjà compris, ni revenir à un chapitre plus tard.
- Pas d'objectifs ouverts : jusqu'à la fin, une seule chose est possible à la fois.
- À la sortie, l'IA dit « raffine, vends, accepte des missions » : aucun objectif suivant visible, aucune piste de progression.

### P8 — Détails qui cassent l'immersion (vus à l'écran)
- Les codes de réplique (**E1M1**, E5M2…) sont affichés au joueur : utiles à Preda pour les retouches, à cacher hors
  comptes d'administration.
- **État 1 %** et **Dégâts 99 %** côte à côte dans la barre du haut : le même chiffre deux fois, à l'envers.
- Le calendrier affiche « Hiver, J85 » pour un joueur qui arrive : on dirait qu'on prend une partie en cours.
- Page de Val-Nadir : Niveau 60, Puissance 1 000, PV 600 000, **État 0 %** en rouge (la ville paraît morte), Défense, Attaque :
  du bruit pour un débutant.
- Logo **CashCaillou coupé** (« CASHCAILL ») par l'encart « À vendre ».
- Canal Radio ouvert : la page de l'enseigne est écrasée, le texte passe à un mot par ligne.
- Le bouton de la Centrale apparaît en petite icône dans la barre d'onglets ; rien n'attire l'œil vers lui, hors la consigne.

### Ce qui marche et qu'il faut garder
- **L'IA compagnon** dans le visiophone : un ton, de l'humour (« Et après, c'est nous les voyous… »), une présence continue.
- **Les bâtiments qui apparaissent un à un** au moment où l'IA les annonce : la base se dévoile, c'est très bon.
- **Le gris qui devient couleur** à l'allumage.
- **La mission « Caisses perdues »** avec la horde à contourner : c'est le meilleur moment de la prise en main.
- **La carte vivante** (marées, ruches, forts colorés) : un vrai décor.
- **Les chapitres titrés avec une barre de progression** : on sait où on en est.

---

## 4. Ce que je propose

### Les règles d'une bonne prise en main (à appliquer partout)
1. **Montrer avant d'expliquer** : une image, une animation, un son d'abord ; le texte seulement s'il manque quelque chose.
2. **Deux répliques au plus avant un geste.** Plus de série de « Suite » : ce qui reste à dire passe dans une info-bulle
   (survol ou [?]) que le joueur ouvre s'il veut.
3. **Une notion au moment où elle sert**, jamais avant (la Régie quand la première facture arrive, la marée quand une
   route est coupée, le blindage au premier combat).
4. **Un objectif, pas un bouton** : « Rallume la base » plutôt que « clique sur Brancher ». La consigne précise ne s'affiche
   que si le joueur hésite (au bout de 10 à 15 secondes sans geste).
5. **Une victoire par chapitre** : un chiffre qui monte, un bâtiment qui s'anime, une récompense, un son.
6. **Rien de grisé hors du chemin** : le joueur peut regarder ailleurs ; l'IA réagit (« Curieux ? On verra ça plus tard,
   la Centrale d'abord ») au lieu de bloquer.
7. **Toujours une sortie** : « Je connais déjà » à chaque chapitre, et un chapitre déjà vu se rejoue depuis le Wiki.

### Une nouvelle trame en trois actes, 15 minutes au lieu de 30 à 45

| Acte | Durée | Ce qui se passe | Ce qu'on retire ou déplace |
|---|---|---|---|
| **0 · L'arrivée** | 30 s | Plan cinématique : la vue Espace descend sur Teide, la carte montre une ruche et un fort qui clignote orange, puis la base en ruine. Une phrase : « Cette base tenait la frontière. Rallume-la. » | — (réutilise la vue Espace et la carte existantes) |
| **1 · Rallumer** | 3 min | Un seul geste (Hexatag) déclenche la cascade : Centrale, Commandement, Quai, Entrepôt s'allument l'un après l'autre sous les yeux du joueur, l'IA commente en une phrase chacun. | Brancher, Rebrancher, Réactiver, ouvrir l'Entrepôt : 4 étapes deviennent 1. |
| **2 · Premier argent** | 4 min | Une vente (CashCaillou, avec l'arnaque du pilote mais **un prix annoncé honnête** : « environ 80 TX, ils négocient toujours »), les robots posés **une seule fois** à l'Excavation, Repair commandé. La base reprend des couleurs : premier bâtiment retapé, avec animation. | Canal Radio ouvrir/fermer, vider le stockage, retirer puis remettre les robots, deuxième vente, favori de Port-Sélène : en astuces au premier usage. |
| **3 · Première sortie** | 7 min | Annonce « Caisses perdues » → le Fox au Spatioport (déjà monté ou montage en deux gestes) → carte avec **trois repères seulement** (base, mission, Port-Sélène) → horde à contourner → prime et charbon → la horde rôde près de la base → tourelles au Périmètre. Fin sur une victoire. | Légende complète de la carte, chiffres du Fox, prêt et Régie : plus tard, au moment où ils servent. |
| **Puis · Objectifs ouverts** | libre | Un carnet de 4 ou 5 objectifs **dans l'ordre que le joueur veut**, chacun récompensé : raffiner (Téidite), retaper un bâtiment, s'abonner à la Régie avant la fin de l'aide, prendre le prêt de Floresance, signer un contrat chez Sellr. L'IA donne un conseil au premier passage dans chaque lieu. | — |

### Ce qui peut se faire tout de suite, sans changer la trame (lot rapide) — fait en D1345, sauf « Passer ce chapitre »
1. Cacher les codes E…M… sauf pour les comptes de `COMPTES_ADMIN` / `COMPTES_TEMPS`.
2. Garder « Passer la prise en main » accessible (menu du compte ou visiophone), et ajouter « Passer ce chapitre ».
3. N'afficher qu'**un** chiffre d'état de la base (Dégâts **ou** État).
4. Pendant la prise en main, cacher sur la page d'une Métropole les chiffres de combat (Niveau, Puissance, PV, Défense,
   Attaque, État).
5. Prix de la première vente : la fiche annonce déjà ce que le pilote retiendra (« estimation, le pilote peut renégocier »).
6. Fusionner les répliques qui ne demandent rien : viser deux au plus entre deux gestes (environ 40 répliques en moins).
7. Retirer l'aller-retour du Canal Radio (étapes 8 et 9) : l'IA le montre d'un cadre jaune, sans l'ouvrir.
8. Couper la légende de la carte à trois repères ; le reste s'allume quand le joueur survole un repère pour la première fois.
9. Corriger le logo coupé de CashCaillou et la page écrasée quand le Canal Radio est ouvert.
10. Calendrier : afficher « Jour 1 de ta colonie » à côté de la saison pour un nouveau joueur.

### Mesurer au lieu de deviner
Chaque étape se valide déjà par une action côté serveur : il suffit d'en noter l'heure (une table `tuto_etapes` :
joueur, étape, instant). On saura alors **où les joueurs abandonnent** et **combien de temps prend chaque chapitre**.
Objectifs proposés : 80 % des comptes vont au bout, prise en main finie en moins de 15 minutes, premier choix avant 2 minutes.
Le simulateur suit déjà la prise en main (règle D921) : il faudra le mettre à jour avec la nouvelle trame.

---

## 5. Ce qui touche des décisions de Preda (à trancher avant de recoder)

| N° | Question | Décision concernée |
|---|---|---|
| Q-PEM1 | Le prêt de Floresance doit-il rester **obligatoire** dans la prise en main, ou devenir un objectif ouvert juste après ? | D985 (« le joueur devra en contracter un au tuto ») ; **répondu (Preda, 21/12)** : il reste obligatoire → D1360 |
| Q-PEM2 | Les abonnements de la Régie : les apprendre dans la prise en main, ou quand l'aide de la Capitale approche de sa fin (l'IA prévient) ? | D877, D1189, D1192 |
| Q-PEM3 | Accepte-t-on une cinématique d'arrivée (vue Espace → Teide → base) de 30 secondes, passable ? | D726–D729, D816 (vues cinématiques) |
| Q-PEM4 | Peut-on fusionner les remises en route (Centrale, Commandement, Quai, Entrepôt) en une cascade d'un seul geste ? | D529–D531, D533 ; **répondu (Preda, 21/12)** : oui, tout d’un coup → D1360 |
| Q-PEM5 | Le Fox doit-il être **déjà monté** au Spatioport (une étape au lieu de cinq), ou garde-t-on le montage comme leçon des véhicules ? | D544, D545, D1195 |
| Q-PEM6 | Ne plus griser le reste de l'interface pendant la prise en main (l'IA réagit au lieu de bloquer) ? | D538, D1189 |
| Q-PEM7 | Faut-il une histoire qui donne un enjeu au début (comme l'ancienne ronde du commandant), même courte ? | D543 abandonnée en D545 |

## 6. Ordre de travail proposé
1. **Lot rapide** (section 4, points 1 à 10) : une à deux journées, sans toucher à la trame. **Fait (D1345).**
2. **Mesure** : la table des étapes et un petit tableau dans le panneau `/admin`. **Fait (D1346).**
3. **Maquette jouable de la nouvelle trame** (atelier d'idées), à valider par Preda avant tout code.
4. **Nouvelle trame** dans le jeu, simulateur et Wiki à jour, puis comparaison des mesures avant / après.

---

## 7. Second audit, après D1345 et D1346 (20/12, l'après-midi) — autocritique

**Méthode** : serveur d'essai reconstruit avec les corrections, compte neuf (AuditTuto2), partie jouée par l'interface
de l'inscription jusqu'à la carte (chapitre 6 sur 9, étape 23). Les chapitres 7 à 9 (Fox, horde, défense) et le
téléphone n'ont **pas** été rejoués.

### Ce que le lot rapide a vraiment changé
| Mesure | Avant | Après D1345 | Après D1350 |
|---|---|---|---|
| Répliques jouées | 157 | 117 | 115 |
| Mots | 3 183 | 2 385 (−25 %) | 2 310 (−27 %) |
| Clics « Suite » | environ 73 | environ 37 | environ 37 |
| Mots par bulle (moyenne) | 20 | 20 | 20 |
| Bulles de plus de 38 mots | 7 | 4 | 0 |
| Étapes à franchir | 47 | 46 (le Canal Radio n'en fait plus qu'une) | 45 (l'Entrepôt aussi) |

La mesure (D1346) fonctionne : chaque étape est notée à la seconde, et l'étape 9 (refermer le Canal Radio) est bien
sautée par le « Compris ».

### Autocritique : ce que mon travail n'a pas réglé
1. **La trame n'a pas bougé.** C'est toujours la même visite guidée de 45 étapes : premier véhicule au chapitre 6,
   première menace au chapitre 8, aucun choix. Le lot rapide a retiré du texte, pas l'ennui. Les problèmes P1
   (aucune promesse au départ), P5 (récompenses) et P6 (enjeu) sont **intacts**.
2. **Les bulles ne sont pas plus courtes** (20 mots en moyenne, avant comme après) : j'en ai fusionné, pas allégé.
   Restent des micro-consignes à la file (« Clique sur BASE » → « Ouvre l'Excavation » → « Clique sur Relancer »).
3. **J'ai abîmé la carte** en retirant la légende : tout s'affichait d'un coup sans explication (corrigé en D1350).
4. **« Passer les explications » est un pansement** : il aide ceux qui s'ennuient au lieu de supprimer l'ennui.
5. **La mesure n'existe qu'en essai** : en production, le panneau n'existe pas (lecture par `psql`), et une étape
   validée par le temps (arrivée d'une flotte) n'est notée qu'à l'action suivante.
6. **Vérification incomplète** : la première fois, je n'avais rejoué que jusqu'à la scène du pilote ; le second audit
   s'arrête à la carte. Rien n'a été vu sur téléphone.

### Défauts trouvés en rejouant (corrigés en D1350, revérifiés en jeu après reconstruction : robots, onglets de la Capitale, Floresance, carte)
- Depuis Floresance, « Entre à la Régie » : rien ne clignotait, et la Régie s'appelle « Réseaux » dans les onglets.
  Même chose pour Preum's.
- Floresance montrait les offres de prêt des autres colons et le remboursement à la main, en pleine prise en main.
- « Va voir dans l'Entrepôt » puis « Retourne à l'Excavation » : un aller-retour pour rien.
- Le bouton « Vendre le lot » ne clignotait pas quand l'IA demandait de le cliquer.
- Consignes qui envoyaient là où le joueur était déjà (« va à la Métropole », « ouvre l'Excavation », « clique sur MÉTRO »).

### Défauts trouvés, pas corrigés (décision de Preda ou chantier plus gros)
- **Les robots manipulés cinq fois** (poser, retirer, affecter, retirer, reposer) : c'est le cœur de D533 ; il faut l'accord
  de Preda pour simplifier (Q-PEM8 ci-dessous).
- **Le prêt est dépensé aussitôt** : 1 500 TX empruntés, 1 480 TX partent dans les trois abonnements de la Régie l'instant
  d'après ; il reste 101 TX. Le joueur emprunte pour rien de visible (Q-PEM1 et Q-PEM2).
- **Aucune célébration** quand le premier bâtiment est retapé : l'IA enchaîne aussitôt sur la Centrale.
- **Repair** : la seule cible qui clignote est une icône de 16 px à côté de « Val-Nadir » (D1350 l'annonce dans la
  réplique, mais l'icône reste petite).
- **Les chapitres 7 à 9 et le téléphone** restent à rejouer.

### Ce qu'il faudrait maintenant (par ordre d'effet)
1. **Les réponses de Preda à Q-PEM1 à Q-PEM8** : sans elles, on ne peut que polir la visite guidée.
2. **Une maquette jouable de la trame en trois actes** (section 4), avec la cinématique d'arrivée : c'est le seul
   chantier qui touche P1, P5 et P6.
3. **Rejouer les chapitres 7 à 9 et le téléphone**, en lisant la mesure de D1346.

| N° | Question ajoutée |
|---|---|
| Q-PEM8 | Peut-on ne poser les robots qu'une fois (à la maintenance directement, ou à l'Excavation seulement), au lieu de les poser, retirer, affecter, retirer et reposer ? **Répondu (Preda, 20/12)** : la réparation sert à l'apprendre ; on peut éviter de les remettre → D1357. |

---

## 8. Donner envie (D1351, 20/12, le soir)

Premier pas sur les trois problèmes que la section 7 donnait pour intacts.
| Problème | Ce qui a été fait | Ce qui reste |
|---|---|---|
| P1, aucune promesse au départ | Arrivée cinématique de 27 s (planète, Essaim, base en ruine, « Rallume-la. »), passable ; l'accueil montre le jeu en images | Faite des images existantes (pas de vidéo ni de musique) ; Q-PEM3 reste à trancher |
| P5, aucune récompense | Bandeau de fin de chapitre (ce qui est accompli, ce qui vient) ; carte finale « À moi de jouer » | Pas encore de récompense en jeu (TX, objet) : il faut l'accord de Preda sur l'économie |
| P6, aucun enjeu | Le plan « Essaim » de l'arrivée pose la menace dès la première minute | La menace reste lointaine jusqu'au chapitre 8 |

### L'arrivée imaginée par Preda (20/12) — réponse à Q-PEM3
Idée ancienne de Preda, notée telle quelle :
1. Une porte de saut s'active, un vaisseau prison en sort.
2. De dos, un personnage récupère ses affaires et signe sa fiche de sortie (dossier militaire) : le joueur y écrit son
   nom, choisit un âge (18 à 60 ans) et une zone biographique, puis valide.
3. Le personnage entre dans une capsule qui se referme ; on ne voit jamais son visage, seulement sa carrure.
4. Vue du vaisseau prison : en arrière-plan, on change la planète où l'on sera largué.
5. Tir de la capsule vers la surface ; elle s'écrase, ouverte, au pied d'un Superviseur.

Partage proposé : les plans 1, 3 et 5 (et le décor du 4) en **vidéo par Preda** ; la fiche (2) et le choix de la
planète (4) **interactifs, en code**, par-dessus la vidéo. L'arrivée de D1351 sert de lecteur provisoire : chaque plan
pourra recevoir une vidéo à la place de son image, sans toucher au reste. Questions ouvertes : où vivent l'âge et la
zone biographique (le compte ? ont-ils un effet en jeu ?), et le passé de prisonnier remplace-t-il ou précède-t-il le
réveil dans la base en ruine ?

**Codé en D1352 (20/12)**, avec des images provisoires à la place des vidéos. Questions qui restent :
| N° | Question |
|---|---|
| Q-PEM9 | ~~Effet de l'âge et de la biographie ?~~ **Réponse de Preda : aucun, juste RP.** |
| Q-PEM10 | ~~Après l'écrasement, garde-t-on la base en ruine ?~~ **Réponse de Preda : oui.** |
| Q-PEM11 | ~~Passer le prologue d'un clic ?~~ **Réponse de Preda : oui** (fait : « Passer le prologue » sur chaque plan). |

---

## 9. Relecture des chapitres 7 à 9 et du téléphone (D1353, 20/12)

Partie entière jouée par l'interface sur Aliare, du Spatioport à la carte finale ; téléphone vu aux étapes clés
(Métropole, robots, carte).

### Corrigé (D1353)
- **Bloquant** : à l'achat de carburant, MÉTRO ouvrait la Métropole favorite de la base, pas celle où le Fox venait de
  livrer : aucun bouton « Dans la soute ». Selon l’emplacement de la base, la partie pouvait s’arrêter là.
- « Former Flotte 1 » depuis la fiche du Fox laissait le joueur au Spatioport pendant que l'IA parlait de la flotte.
- La carte finale « À moi de jouer » surgissait pendant les adieux de l'IA.

### Constaté, pas corrigé (à décider avec Preda)
| Constat | Mesure | Piste |
|---|---|---|
| ~~Remonter le Fox est une corvée~~ | **Fait en D1356** : pièces cochées d’avance au Quai, « Tout installer », sans détour : 10 clics au lieu de 29 | — |
| ~~Silence pendant les trajets~~ | **Fait en D1355** : 3 répliques vers les caisses, 2 au détour de la horde, 1 en attendant le Fox à la base | — |
| ~~La horde ne vient jamais~~ | **Fait en D1354** : une petite vague attaque 12 s après la pose des tourelles, repoussée, avec son ralenti | — |
| ~~Les robots, encore~~ | **Fait en D1357** : la réparation reste à faire, puis l'IA renvoie les robots à l'Excavation | — |
| « Décharge-le : il doit être rentré » | Dit pendant que le Fox roule encore, sans bouton | Attendre l'arrivée pour donner la consigne |

### Téléphone
Les variantes téléphone des consignes fonctionnent (« touche MÉTRO, en haut de l'écran », barre rapide) ; le
visiophone, « Suite » et les deux liens tiennent en bas de l'écran. Rien de bloquant vu.

---

## 10. Troisième regard : est-ce digne d’un triple A ? (D1361, 21/12)

**Pas encore.** Le début accroche ; le milieu reste un guide ; la sortie donnait sur du vide (corrigé).
| Moment | Verdict | Suite |
|---|---|---|
| Arrivée, rallumage, alerte de l’Essaim, combat final | De vrais moments de jeu | Vidéos de Preda pour l’arrivée |
| Chapitres 2 à 6 | On suit des consignes : aucun choix avant la fin ; 1 500 TX empruntés, 1 480 dépensés aussitôt à la Régie | Q-PEM2 |
| Trajets du Fox | Quatre attentes de plus d’une minute | Raccourcis (D1361) |
| Sortie du tutoriel | Aucun but | Carnet de colonie (D1361) |
| Son | **Le jeu est muet** : ni musique, ni ambiance, ni bruit d’alerte ou de tir | Q-PEM10 : le plus gros écart avec un triple A |

| N° | Question |
|---|---|
| Q-PEM9 | Les buts du carnet doivent-ils rapporter quelque chose (TX, objet), ou rester pour l’honneur ? |
| Q-PEM10 | Du son : musique et bruitages libres trouvés en ligne, ou fournis par Preda ? |

### Réponses de Preda (21/12) et suite (D1362, D1363)
- **Q-PEM9** : oui, des TX et des objets, versés comme « aide au développement » de la Capitale. Fait.
- **Q-PEM10** : la musique vient de Suno, faite par Preda ; les effets se cherchent en ligne. Le jeu est prêt à les jouer, il manque les fichiers.
- **Crédit de développement** : 10 000 TX à 0 %. Fait.

| Ce qui arrêtait le joueur dans sa première heure | Mesure | Réponse |
|---|---|---|
| Plus de TX | dès 45 minutes, même avec le crédit | Aides du carnet, courses payées |
| Rien à faire pendant les recharges | dès 25 minutes | Cinq courses de plus |
| Aucune menace | première vague après 3 jours | Première horde à 30 minutes |

Reste ouvert : les chapitres 2 à 6 suivent toujours des consignes, sans choix du joueur.

### La carte (D1364)
| Constat | Mesure | Réponse |
|---|---|---|
| Première course trop loin | 11 min en médiane sur Teide, 17 au pire | Lieux choisis pour chaque base : 1 à 3 min le plus souvent |
| Rien de garanti à découvrir près de chez soi | trouvailles au hasard | Trois trouvailles posées autour de la base |
| Trajets du tutoriel | 85 s en médiane, 129 au pire | Vitesse 30 → 50 |

### De vrais choix (D1365)
| Chapitre | Avant | Maintenant |
|---|---|---|
| 2 à 6 | Des consignes, une seule réponse | Un choix par chapitre, avec un effet durable |
| 8 | Contourner la horde, obligatoire | Passer au large, ou la frôler pour 250 TX |
| Son | Muet | Dix effets ; la musique attend les morceaux de Preda |

| N° | Question |
|---|---|
| Q-PEM12 | Les gains de chaque choix sont-ils au bon niveau ? (valeurs de Claude) |

### La première horde se prépare (D1366)

Entre 10 et 30 minutes de jeu libre, le joueur attendait la première horde sans rien pour s’y préparer. Un décompte et trois préparatifs à un clic remplissent ce temps ; l’issue du combat en dépend.
- **Q-PEM13** : la taille de la horde (8 Grouillants, 2 Cracheurs), le délai (30 minutes) et la prime (250 TX par préparatif) te conviennent-ils ?
- **Q-PEM14** : une horde 14 à 22 h après la précédente, à 80 % de ce que ta défense repousse, 5 points de dégâts au plus (D1368) : ces chiffres te conviennent-ils ?

## 11. Quatrième regard : prologue et prise en main, comme un nouveau joueur (21/12, le soir)

Joué sur la version exacte de `main` (`f946f1b`), depuis la page d’accueil : inscription, mail, prologue, arrivée, neuf chapitres. Sur PC en 1024 × 768 (Aliare) et au téléphone (Teide), une image par étape. **Aucun blocage.**

**Verdict** : la prise en main est solide ; le prologue ne l’est pas encore. Il annonce un film et montre des images fixes légendées.

### Mesures
- De « Entrer » au premier geste : une trentaine de secondes sans rien toucher, plus la fiche et le choix de la planète.
- Prise en main : 77 clics et 33 « Suite » sur PC (30 % des gestes ne servent qu’à tourner la page), 82 et 34 au téléphone. 110 répliques, environ 2 400 mots.

### Prologue
- **A1 — Les images ne montrent pas ce que dit le texte.** « Une porte de saut s’active » : on voit un vaisseau de bande dessinée dans un hangar, sans porte, dans un style qui n’est pas celui du jeu. Attend les vidéos de Preda.
- **A2 — « Il récupère ses affaires »** : le joueur devient « il », alors que tout le jeu lui dit « tu ». L’écran est noir avec une bande grise.
- **A3 — Un écran de chargement** (« Ouverture de la base… ») coupe le film entre l’écrasement de la capsule et la base en ruine.
- **A4 — Aucun enjeu.** Pourquoi étais-je prisonnier, pourquoi on me libère, qu’est-ce que j’y gagne ? L’âge et la biographie ne servent jamais ensuite.
- **A5 — Un choix définitif à l’aveugle.** La planète ne se change plus, et rien ne dit ce qu’elle change : ni difficulté, ni ressource propre.
- **A6 — Aucun son** du prologue à l’arrivée.
- **A7 — La page d’accueil annonce « Planète Teide »** alors qu’on choisit parmi trois.

### Prise en main
- **B1 — La victoire est suivie d’une leçon.** La horde est repoussée, et l’IA enchaîne aussitôt sur la Raffinerie. Le meilleur moment retombe.
- **B2 — Le crédit écrase les primes.** 10 000 Tx arrivent juste avant la première mission, payée 60. Le premier contrat ne compte plus.
- **B3 — On regarde les combats, on n’y joue pas.** Face à la horde de la base, il n’y a rien à faire qu’attendre.
- **B4 — Aliare, 1024 × 768 : la base est cachée derrière le visiophone** la première fois que la carte montre la mission (étape 24).
- **B5 — Le bandeau « Chapitre terminé » cache le nom de la ville et le bouton favori** pendant que l’IA en parle (étape 18, PC).
- **B6 — « Les losanges violets… l’Essaim »** : ils sont roses sur Teide, orange sur Aliare et bleu pâle sur Celean.
- **B7 — « Clique sur ton Hexatag »** au téléphone, dès le premier écran (texte du bâtiment, pas de l’IA).
- **B8 — Trop d’informations trop tôt** : à la deuxième étape, la Centrale explique déjà le Parlement, les 1 500 points et la Régie ; à l’étape 20 elle montre pompes, chaudières, turbines et trois abonnements.

**Corrigés le jour même (D1369)** : A2, A3, A7, B1, B2, B4 à B7, et B8 pour la deuxième étape. Restent A1, A4, A5, A6, B3 et la page de la Centrale à l’étape 20.

### Fausses alertes écartées
La base hors de l’écran à l’étape 37 : la carte se recentre en moins de trois secondes. La case « Minerai brut » recouverte : toute la ligne se coche.

### Ordre proposé
1. **Lot court** : A2, A3, A7, B4, B5, B6, B7, et B8 pour la deuxième étape.
2. **Rythme** : B1 (la Raffinerie passe avant la horde, la victoire clôt la prise en main) et B2 (le crédit offert après la victoire, avec le carnet).
3. **Enjeu** : A4 et A5, à écrire avec Preda ; B3, un geste à faire pendant la horde.
4. A1 et A6 : vidéos et musique de Preda.
