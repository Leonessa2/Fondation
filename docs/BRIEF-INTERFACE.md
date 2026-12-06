# BRIEF — Nouvelle conversation « Interface » (03/12/2026)

_Écrit par la conversation Gameplay. La conversation principale d'origine n'existe plus : cette nouvelle conversation reprend
l'interface (maquette principale : canevas « Fondation — Maquette interface », lien dans REPRISE.md, copie dans maquettes/principale/project/)._

## Partage du travail
- **Interface** (cette conversation) : la maquette principale, toutes les pages PC et mobile, sauf les cartes.
- **Cartes** : les cartes de surface (Planete / MobilePlanete : ne toucher qu'à sa propre partie, relire la copie du dossier avant).
- **Gameplay** : règles chiffrées (BIBLE §5.4, §8.7), décisions D300–D399, bancs d'essai sur le canevas « Fondation — Bancs d'essai Gameplay »
  (https://claude.ai/artifact/8nLBpTbAjG1DoYEbggNqFK). Décisions Interface : D140–D149, puis D500 et plus (D400–D499 = conversation Code).

## À reporter dans la vue Composant (Station.dc.html, Reglage.dc.html, MobileGestion.dc.html)
1. **D308** : la Façonneuse absorbe l'Assembleur (supprimer la tuile Assembleur) ; Fonderie et Façonneuse passent dans une famille **« Industrie »**
   (plus « Ligue Worker »).
2. **D309** : un seul bâtiment de ligue par joueur : Bourse (Trader), Radar (Support), Lance-missiles (Raider), Usine (Worker, nom provisoire).
   Le Lance-missiles n'est plus une défense commune ; la défense commune = Périmètre.
3. **D301** : plus de chantiers qui durent : l'amélioration est immédiate, puis un **temps de recharge** sur le bâtiment (bouton « RECHARGE 1 min 10 s »).
4. **D303** : énergie affichée en **MW** (l'en-tête garde l'icône « Watt ») ; en déficit, délestage (Commandement et défense d'abord).
5. **D306** : Entrepôt compté **au poids** (t / kg), surcharge au poids (D305).
6. **D317 + D321** : à l'arrivée, tous les bâtiments sont posés au **niveau 0** ; la Centrale a son stock plein de charbon (1 t).
7. **D320 à D323** : la page de la **Centrale** suit le modèle publié sur le canevas des bancs (planches « La Centrale en jeu » PC et mobile) :
   Énergie de la base, Salle des machines (lignes en étages pompes → chaudières → turbines, D578, D587), emplacements d'outils, Combustible (cases + priorités ▲▼),
   Puissance (MANUEL à valider + verrou 5 min ; AUTO avec l'outil Régulateur), écran de bord à droite, Entrepôt en bas.
   Sources réutilisables : maquettes/centrale-en-jeu/source/ (centrale.css, body.html, logic.js).

## Règles de travail (rappel)
Lire REPRISE.md puis docs/ORGANISATION.md. Rien n'est publié sans le go de Jonathan. Questions seulement si ça bloque.
