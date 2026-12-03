# Base vivante — maquette indépendante (test « base vue de l'intérieur »)

> **Arrêtée le 29/11/2026 (D38)** : a servi de test de rendu 3D. Le jeu final sera en isométrique « fausse 2.5D » (D30) ;
> la vue Base est désormais suivie dans la maquette principale (brique `IsoBase`).

_Créée le 28/11/2026, refaite en vraie 3D le 29/11/2026. Décisions : D22, D26 (docs/DECISIONS.md)._

- Lien : https://claude.ai/artifact/Xr16rJm99DNsdA7hG7AN5i
- Artefact : canevas Design, slug `f9c9aaac-25d3-4b84-b007-3a11d37bed2d`. Deux tableaux : `project/Main.dc.html` (PC, page pleine)
  et `project/Mobile.dc.html` (390×844). Dernière version publiée : `1795934081-5429` (29/11, « v2 · base 3D, attaques, mobile »).
- **Indépendante** de la maquette principale (slug `8804bed8-…`) : ne jamais écrire de l'une dans l'autre (lecture seule autorisée pour copier le style).
- Copie locale : `maquettes/base-vivante/` (Main, Mobile, canvas.json, `moteur/moteur-base.js` + sources). L'ancienne version 2D : `Main-v1-2d.dc.html`.

## Ce qu'il y a dedans (v2)
- **Coque comme la maquette principale** : barre du haut (TX, minerai, Watt, CPU, horloge jour/nuit, avatar → Résumé),
  Canal Radio à gauche (filtres, saisie, réponses des bots), colonne des possessions, colonne des vues, barre noire du bas
  (fil NNN, météo, Discord, smartphone/journal, plein écran).
- **4 vues** : Espace · Planète · **Base (nouvelle, 3D)** · Composant. Espace et Planète sont simplifiées (les vraies sont dans la maquette principale).
- **Vue Base en 3D** (Three.js r158, tout modélisé par le code) : caméra plongeante en perspective, glisser = déplacer, molette/pincer = zoom,
  mini-carte cliquable. Terrain sur 3 niveaux (bas-pays, plateau de la base, plateau nord + montagnes), falaises, 2 rampes,
  rivière de lave animée, cristaux de téidite lumineux, flore violette, nids de l'Essaim, épave, lampadaires, ombres, reflets, brouillard.
- **Base décrépie au départ** : Citadelle endommagée (45 %), Centrale, Entrepôt et Exploitation en ruine, Spatioport abîmé,
  enceinte effondrée par endroits, porte sud tombée, 2 tourelles en service, 2 cassées, 4 emplacements libres.
- **Bâtiments qui se transforment** à chaque niveau (1 à 4) : nouvelles structures, lumières, machines (ex. Citadelle niv. 3 = tourelle lourde,
  niv. 4 = bouclier). Chantiers : échafaudage, hologramme du niveau suivant, étincelles, drones, colons qui viennent travailler.
- **Placement** : bouton CONSTRUIRE → fantôme vert/rouge sur une grille → clic (PC) ou « Construire ici » (mobile). Règles : plat, dans l'enceinte,
  hors routes et hors bâtiments, CPU suffisant.
- **Fenêtre de bâtiment façon usine** (clic sur un bâtiment) : onglets Production/Fonction, Amélioration/Restauration, Équipage, Infos ;
  recette, entrées → barre de progression → sorties, efficacité, goulot d'étranglement, cadence (50–250 %), Watts, marche/veille ;
  fenêtres spéciales (Entrepôt + vente Sellr, Centrale + réseau, Spatioport + véhicules, Citadelle + CPU, Périmètre + exercices).
  Petites fenêtres pour sections de mur, porte, tourelles.
- **Vue Composant** : toutes les fenêtres réunies en cartes (filtres Production / Défense / Services), la 3D reste floutée derrière.
- **Production (D21)** : Exploitation → Raffinerie → Fonderie → Façonneuse → Assembleur → Entrepôt, tapis 3D avec objets colorés,
  entrées prises sur le tapis puis dans l'Entrepôt, énergie partagée (tout ralentit si la Centrale ne suit pas).
- **Vie** : 16 colons (10 sur mobile) qui marchent, entrent/sortent, travaillent sur les chantiers, s'abritent pendant les alertes ;
  buggys et transporteur sur les routes (porte qui s'ouvre), drones, robots miniers, cargos (Sellr, ravitaillement Agency), fumées, vapeur.
- **Météo** : orage (pluie, éclairs, tirs −30 %, visible sur la carte K42), pluie acide (abîme les véhicules dehors → « Rentrer les véhicules »),
  tempête de sable (révèle un trésor). Cycle jour/nuit de 8 min (lampes, fenêtres, flaques de lumière).
- **Tower defense** : vagues de l'Essaim (Rampants, Brutes, Cracheurs) par le bas-pays → rampe → porte ; raids de joueur (chasseurs de VAREK) par le ciel.
  Tourelles, canon du Périmètre, tourelle de la Citadelle, missile SAM (0 %), surcharge, contrat Open Security. Rapport de combat à la fin.
  Exercices sans perte depuis le Périmètre ou la Citadelle.
- **Boucle « toujours quelque chose à faire »** : Chapitre 1 (9 objectifs avec récompenses à réclamer, badges), Chapitre 2 (6 objectifs),
  liste À FAIRE automatique, bulles à récolter, évènements au hasard toutes les 45–85 s (météore, orage, pluie acide, tempête, panne,
  colon blessé, marchande ILSA, filon riche, éclaireurs, raid, inspection du Cmdt Drass), vague scénarisée, niveaux et XP, transmissions d'Angie,
  cinématiques de chapitre.
- **Mobile** : même jeu, barre de vues en bas, Radio en tiroir, fenêtres en panneaux qui montent du bas, gestes tactiles.

## Noms provisoires ajoutés le 29/11
Citadelle (= Poste de Commandement fortifié), téidite (minerai exotique de Teide), Rampant / Brute / Cracheur (Essaim),
bots ILSA (Trader), VAREK (Raider), OKORO (Support), Cmdt Drass (sécurité), base « Riverdale » en K42 / C22.

## Repères techniques (pour Claude)
- **Modèles 3D (v3)** : packs fournis par Jonathan dans `Assets 3D/` (SciFiWorlds en priorité, SciFiSpace pour l'espace).
  Convertis FBX → GLB (FBX2glTF) puis regroupés avec gltf-transform en deux fichiers : `fondation-pack-mo.glb` (compressé meshopt, 10 Mo)
  et `fondation-pack-q.glb` (secours sans WebAssembly, 19 Mo, limite d'envoi 20 Mo) ; colons : `fondation-colons-*.glb` (7 personnages).
  Une seule texture-atlas par pack (`atlas-worlds.png`, `atlas-space.png`) + lumineux (`emissive-*.png`), appliquée par le moteur.
  Copies : `maquettes/base-vivante/assets-web/`. Scripts de conversion dans `moteur/sources-moteur.tgz` (dossier conv/).
  Pour ajouter un modèle : l'ajouter à la liste de `conv/pack.mjs` et `conv/packq.mjs`, régénérer, renvoyer les deux packs.
- Moteur = `moteur-base.js` (`/_blob/ec0fc513…`) + `three-pack.js` (Three.js r158 + GLTFLoader + SkeletonUtils + MeshoptDecoder, `/_blob/9b49fa7c…`),
  chargés dans le `<head>` des deux tableaux. Les adresses des packs sont dans `const A = {…}` au début de `boot()` (Main et Mobile).
  **Tout changement du moteur = nouvel envoi (upload_asset) puis remplacer l'adresse dans Main et Mobile.**
  Packs : pack-mo d4e9e9ab…, pack-q b88ec4fc…, colons-mo 2fe0b8e3…, colons-q 880fb7da…, atlas W e88374ee…, atlas S 4804c54d…, lum. W 22e2d365…, lum. S 7dc34526….
- Sources : `moteur/sources-moteur.tgz` (a_base données+terrain, b_scene textures/terrain/décor, c_models bâtiments faits par le code (secours),
  d_vie effets+unités, e_jeu logique, f_attaque attaques/évènements/météo, g_moteur boucle/caméra/entrées, h_ui données pour l'interface,
  c2_assets chargement des packs + table PARTS (quel modèle pour quel bâtiment et quel niveau) + décor + colons/véhicules,
  i_vues vues Planète et Espace en 3D, z_fin). Concaténer dans l'ordre : a b c d e f g h c2 i z → `moteur-base.js`.
- Les vues Planète et Espace sont maintenant dessinées par le moteur sur le même canevas 3D (plus de canevas 2D `fb-plan` / `fb-space`).
- Le tableau DC ne fait qu'afficher `G.ui()` (objet prêt à brancher, avec les fonctions de clic) ; `onChange` rafraîchit ~4 fois/s.
- Monde : terrain −60..60, plateau à y = 4 (centre 0,−6), plateau nord à y = 8, lave vers z ≈ 39. Porte sud (10 ; 10,8), rampe vers (12,5 ; 25).
  Apparition de l'Essaim (−47 ; 31). Bâtiments : Citadelle (0,−6), Centrale (−15,−13), Entrepôt (12,−4), Exploitation (15,−17), Spatioport (−12,3).
- Images du canevas : avatar 8a34bb46…, base 29385737…, buggy 1c07ba80…, métropole cc3b4f4b…, capitale 4dd772c5…, équipage Graham 6ad49788…,
  Charly 4baffa4e…, Okoro 47d74fc3…, bâtiments 2D (cmd, spa, cen, ate, esp, per, ent) en secours des vignettes 3D.
- Test hors navigateur : `maquettes/outils/test-base-3d.html` (lit `../base-vivante/moteur/` et `../base-vivante/assets-web/`) + `test-base-3d.py`
  (Chrome sans écran + Playwright, rendu logiciel lent : sert à vérifier qu'il n'y a pas d'erreur et à prendre des captures, pas à juger la fluidité).

## Journal
- 28/11 : première version publiée (2D isométrique, images).
- 29/11 : **v2 refaite en 3D** (Three.js) : 4e vue Base intégrée à la coque de la maquette principale, terrain à 3 niveaux, base décrépie à restaurer,
  bâtiments évolutifs (4 niveaux), placement libre, fenêtres façon usine, vue Composant, tapis de production, colons/véhicules/drones/cargos,
  météo (orage, pluie acide, sable), jour/nuit, tower defense (Essaim + raids), chapitres 1-2, évènements au hasard, version mobile.
  Vérifié hors ligne (captures, combats simulés, toutes les fenêtres) ; **pas encore vu dans le vrai canevas** (navigateur intégré non connecté à claude.ai).
  À faire ensuite : retours de Jonathan, puis appliquer la même logique à la Métropole, à la Capitale et aux cases de la carte.
- 29/11 (fin de matinée) : **v3 avec les vrais modèles 3D** fournis par Jonathan (SciFiWorlds, SciFiSpace pour l'espace) à la place des modèles faits par le code :
  bâtiments (4 niveaux d'apparence chacun), murs, porte, tourelles, décor (falaises, rochers, cristaux, flore, carcasses, épaves, lampadaires),
  colons animés (7 personnages), buggys, transporteur, drones, vaisseaux. **Vue Planète** refaite en 3D (relief, lave, Riverdale K42, Capitale,
  Métropoles, bases ennemies, trafic, orage) et **vue Espace** en 3D (soleil, Teide / Aliare / Celean, orbites, ceinture d'astéroïdes, station),
  pour que tout soit cohérent. Seules les créatures de l'Essaim restent faites par le code (aucune créature dans les packs).
  Chargement ≈ 12 Mo la première fois. Vérifié hors ligne (base, planète, espace, combats, fenêtres) ; toujours **pas vu dans le vrai canevas**
  (navigateur intégré non connecté à claude.ai). D27.
