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

