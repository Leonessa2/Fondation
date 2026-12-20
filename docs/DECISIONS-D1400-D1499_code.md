# Décisions D1400 à D1499 — Code

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier. Plage prise par Code le 20/12/2026 à la demande de Preda (« prends un numéro différent, 1400 par exemple »), D1300–D1399 étant partagée avec d'autres sessions.

**D1400 · 20/12/2026 · Bâtiments-Capital : Réacteur Elec, Station des eaux, Usine à gaz** (Preda, 20/12 : « OK pour mettre comme Bâtiments-Capital : Station des eaux, Usine à gaz et Réacteur Elec »).
- La Centrale de la Capitale s'appelle le **Réacteur Elec** (composant, fiche des usines, chantier « Réacteur Elec de la Capitale ») ; l'identifiant `centrale` ne change pas.
- La **Station des eaux** et l'**Usine à gaz** deviennent des composants de la Capitale à part entière, à côté du Réacteur (même famille) : une ligne chacun dans Composants (capacité, demande des abonnés, part servie) et leur page (mêmes chiffres, lien vers les Usines). Le moteur les avait déjà (usines `eaux` et `usine_gaz`, D892) : rien n'y change.
- La page du Réacteur ne liste plus que les usines d'électricité.
- Images et icônes : celles de la Centrale, en attendant les leurs (PROVISOIRE).

**D1401 · 20/12/2026 · La Douane des Superviseurs est supprimée** (Preda, 20/12 : « tu peux supprimer Douane »).
- Le chantier `superviseur_douane` (D937) est retiré des données ; le Superviseur compte trois bâtiments (niveaux de sa fiche 30 à 300 au lieu de 40 à 400 : défense et PV inchangés aux deux bouts), du moteur (`batiments_etat`, `ReglesFront`) et de la page du Superviseur (module du Chantier, compteur des frais des dernières 24 h).
- Les frais d'acheminement des dépôts restent, au tarif de base (`acheminement_tx_par_t_ku`), le même à tous les Superviseurs. Les niveaux déjà payés de la Douane sont sans effet (lignes gardées en base, inoffensives).

**D1402 · 20/12/2026 · Arsenal et Résidence : des infrastructures d'État sur la carte** (Preda, 20/12 : « tu peux ajouter sur la carte comme infrastructure gouv : Arsenal et Résidence »).
- **Résidence** : les deux « habitations » de la carte (D1157) s'appellent désormais la Résidence de la Capitale et la Résidence de Port-Sélène ; même sorte (`habitation`), même effet (leur état règle les naissances de la Capitale). La Résidence n'est plus un composant de la Capitale : sa ligne et sa page sont retirées ; la population (habitants, naissances) reste dans le moteur et se voit à la Caserne.
- **Arsenal** : une infrastructure de plus, `arsenal_capitale` (sorte `arsenal`), posée en dernier (les autres infrastructures ne bougent pas) au Superviseur libre le plus près de la Capitale, loin des ruches ; fortifiée et attaquable comme elles ; ne vend rien ; à 0 % elle ôte 20 % à la Fonderie, la Façonneuse et l'Assembleuse de la Capitale (comme l'usine de munitions, cumulable). Le chantier `capitale_arsenal` (niveaux de production, D892) reste.
- PROVISOIRE (Q-K329) : place de l'Arsenal, sa part, son image (celle des munitions).
- Tests : `les_infrastructures_reglent_la_productivite` (Arsenal à 0 %), parcours (la sorte `arsenal` est dans la liste).

**D1403 · 20/12/2026 · La Gare de la colonie : le train du Logisticien et ses commandes** (Preda, 20/12 : « elle permet de gérer ses propres trains et les commandes en cours ou à prendre » ; réponse à Q-K327).
- Moteur : toutes les actions du train et de la bourse (mise en service, attelage, tourelles, munitions, prendre une course, livrer un bastion…) demandent la Gare installée : refus `GareRequise`. Le train en service continue de rouler sans elle.
- Client : le train et la bourse à prendre passent du Quai à la page de la Gare ; le Quai garde les envois de chacun (les siens, ceux à retirer).
- Reprise des sauvegardes (`VERSION_ETAT` 21) : un Logisticien sans Gare reçoit son kit dans l'Entrepôt, pour l'installer.
- Tests : `sans_gare_pas_de_train`, `le_logisticien_recoit_le_kit_de_la_gare` ; les parcours du train installent la Gare.

**D1404 · 20/12/2026 · Trois Résidences, et l'Arsenal vend des munitions** (Preda, 20/12, réponse à Q-K329 : « mets 3 Résidences, l'Arsenal doit vendre des munitions »).
- Une troisième Résidence, `habitations_faubourgs` (« Résidence des Faubourgs », nom PROVISOIRE) ; avec l'Arsenal, elle est marquée `en_dernier` (nouveau champ des fiches) : posée après toutes les autres infrastructures, au Superviseur libre le plus près de la Capitale et loin des ruches, pour que les infrastructures déjà sur la carte ne bougent pas.
- L'Arsenal vend des munitions aux flottes arrêtées devant, sur son propre stock, comme l'usine de munitions (1 TX le kg, 10 t, 400 kg/h). PROVISOIRE (Q-K330).
- Test `les_infrastructures_reglent_la_productivite` (trois Résidences, munitions de l'Arsenal) ; Wiki.
