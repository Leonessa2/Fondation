# Décisions D1200 à D1299 — Gameplay

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier. Plage donnée par Jonathan le 16/12/2026, après D300–D399 (pleine à D399).

**D1200 · 16/12/2026 · La Fonderie dans la maquette ; l'Assembleuse en vue à 35°** (Jonathan : « travaille sur la fonderie et
améliore l'assembleuse graphiquement ») — maquette v29 (version 1797425167-6428), choix provisoires :
- **La Fonderie est une page de bâtiment** et le premier maillon de la chaîne (Fonderie › Façonneuse › Assembleuse ›
  Constructeur).
  - **Onglets** : Fonctionnement, un onglet par poste, Moules.
  - **Le four** : il fond 100 kg de minerai par heure, +12 % par niveau, d'après `donnees/production.toml [fonderie]`. Il faut 2 kg de minerai pour 1 kg de métal,
    et il reste 0,1 kg de scories.
  - **Une coulée** : 16 cubes, soit 16 kg (1 cube = 1 kg, Q-ING68). Elle prend 32 kg de minerai et environ 19 minutes au
    niveau 1.
- **Un poste de coulée par ligne de la Façonneuse** (Q-ING69).
  - **Son moule** est celui de l'entrée de la ligne. On le change depuis le poste ou depuis l'entrée de la ligne : la
    fenêtre de l'entrée mène au poste d'un clic. Une ligne sauvegardée continue de produire avec sa sauvegarde.
  - **Son métal** est celui du produit de la ligne (ferrite → fer, cuprite → cuivre).
  - **« Couler »** prend le minerai à l'Entrepôt et rend les coulées et les scories.
- **L'onglet Moules** montre les cinq moules : ceux du Worker, les pièces qui en sortent sans perte (D394) et l'origine de
  chacun (Q-ING70).
  - Le lingot est de base.
  - Le disque s'achète à la Métropole.
  - Le carré, l'étoile et le moulin se trouvent dans les épaves.
  - Tous se fabriquent aussi à l'Assembleuse (D393).
- **L'Assembleuse passe dans la vue à 35° de la Façonneuse.**
  - **Tables de travail en volume**, chacune avec son outil, qui descend quand elle travaille :
    - foret qui tourne ;
    - torche à arc ;
    - visseuse ;
    - galets de la Tréfileuse ;
    - réservoirs à tuyau et buse : carburant pour la Remplisseuse, couleur choisie pour le Peintre.
  - **Bras-portique** : chariot sur le rail ou socle, colonne, flèche télescopique et pince qui tient la pièce en l'air. La
    lettre du bras est au-dessus de sa tête.
  - **Rails d'acier et tapis en relief.**
  - Le clic tient compte de la perspective, comme sur la Façonneuse.
- **Questions ouvertes** :
  - la Fonderie demande-t-elle son propre mini-jeu (Q-ING71) ?
  - bannière de la Fonderie : image libre à trouver en ligne (Q-ING72).

**D1201 · 16/12/2026 · La Fonderie reste une page de réglage ; sa scène est refaite** (Jonathan : « la page réglage suffit pour
l'instant », réponse à Q-ING71 ; « améliorer la qualité graphique, rendre ça plus immersif et cohérent ») :
- **Pas de mini-jeu propre à la Fonderie pour l'instant.**
- **La scène du poste de coulée** (maquette v30, version 1797426344-ab43) passe en pleine largeur, dans le langage des plateaux.
  - **Décor** : un mur de fond avec ses conduites, des flaques de lumière chaude au sol et une vignette.
  - **Minerai** : une trémie et un tapis d'alimentation.
  - **Four à arc** : creuset au bain animé, trois électrodes sous potence avec des arcs quand la Fonderie coule, la température
    du métal (fer 1 538 °C, cuivre 1 085 °C), une cheminée qui fume et un bac à scories.
  - **Poche sur portique** : elle se remplit au four, traverse, bascule et verse avec des étincelles.
  - **Moule** : la coulée se remplit puis refroidit, du blanc au métal, avec de la vapeur.
  - **Sortie** : la coulée est démoulée sur le tapis qui mène à la ligne de la Façonneuse.
  - **Étiquette d'étape** : elle suit le cycle et dit « aperçu » quand la Fonderie est à l'arrêt.

