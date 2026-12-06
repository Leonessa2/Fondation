# BRIEF — Test « base entière en hologramme » (demande de Jonathan du 05/12/2026, 14 h)

## Le but
Vérifier si l'on peut rendre **une base entière, très détaillée**, dans le **style holographique** des replays de combat
(validés le 05/12, voir REPRISE.md). C'est un **test** : une maquette à part, rien n'est branché au jeu.

## La référence de style (à lire en premier)
- Canevas des replays : https://claude.ai/artifact/UVDPtMTbuRQ6vbsX5yagxG — regarder surtout « Sol contre base » sur Thalys et Jademe.
- Code source : `maquettes/combat/outils/combat_replay_source.html` (HTML + canvas 2D, sans bibliothèque). Fonctions utiles :
  `renderBG` (table holographique en lignes de points + halo), `proj` (caméra), `hemi` / `cyl` / `poly` (dôme, cylindre, faces),
  `drawBat` (dôme d'habitat, module, hangar, mât, panneaux, piste), `drawWall`, `drawTurret`, `drawSA`, `drawShield` (dôme en maillage),
  `drawTubes`, lumières (balises, projecteurs, hublots), `drawAmb` (neige, braises, pollen…), brume, caméra qui dérive.
- Terrain réel : `maquettes/combat/outils/lieux_combat.json` (6 lieux découpés dans les cartes v3) et `decoupe_lieux.py`
  (pour découper un autre endroit ; relief dans `maquettes/outils/carte/v3/etat_calcul/`, à décompresser dans l'espace en ligne).
- Code couleur : la base du joueur peut rester en **rouge/orange holographique** comme dans les replays, ou passer en **cyan/or** (à essayer).

## Ce qu'il faut montrer
- **Tous les bâtiments de la base** (BIBLE §5.1) chacun avec une forme reconnaissable : Poste de commandement, Centrale, Entrepôt,
  Périmètre, Atelier/Chantier, Centre d'exploitation minière (foreuse), Raffinerie, Fonderie, Façonneuse, Spatioport, Quai, Recycleur
  (+ Caserne, Lance-missiles, Radar, Bourse, Usine en option). Le plan de la base est une **grille carrée** (D : vues isométriques type grille).
- Beaucoup de détails : tuyaux et tapis entre les bâtiments de la chaîne (mine → raffinerie → fonderie → façonneuse), robots qui circulent,
  véhicules au Spatioport et au Quai, fumées, lumières qui clignotent, dôme de protection activable, nuit/jour possible.
- Le **vrai terrain** autour (un emplacement de base d'une des cartes), avec ses gisements si possible (docs/GISEMENTS.md).
- Survol ou clic sur un bâtiment = son nom (pas plus pour un test).
- PC et téléphone (portrait) ; fluide (viser ~50 images/s).

## Règles
- Aucun nom, image ou texte repris d'un autre jeu. Rien en ligne sans le go de Jonathan (le canevas, lui, peut être publié directement).
- Ne jamais écrire dans la maquette principale ni dans `maquettes/combat/` (référence figée) : travailler dans `maquettes/base-holo/`.
- Décisions qui changent le jeu → DECISIONS.md ; fin de session → REPRISE.md (ligne « BASE HOLO ») et FEUILLE-DE-ROUTE.md.
- Disque du PC plein : calculs lourds dans l'espace en ligne, n'écrire sur le PC que les résultats.

## Performances (question de Jonathan : « est-ce pire que des photos ? »)
- Mesurer et noter les images/s sur PC et sur téléphone (portrait), et le poids du fichier.
- Dessiner une seule fois tout ce qui est fixe (terrain, bâtiments) dans une image cachée, n'animer que ce qui bouge.
- Si le téléphone rame : moins d'images/s sur mobile, moins d'animations ; en dernier recours WebGL.
- Conclure dans REPRISE.md : hologramme vs photos (fluidité, poids, rendu).
