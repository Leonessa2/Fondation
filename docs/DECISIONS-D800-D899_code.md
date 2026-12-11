# Décisions D800 à D899 — Code

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.

**D800 · 07/12/2026 · Les bonus de la planète qui gagne l'Effort de Guerre** (codé ; suite de D699 ; maquette « Capitale ·
Effort de Guerre » : « extraction +10 % et minerai exotique racheté +8 % jusqu'à jeudi ») :
- La planète qui gagne la semaine a, de la clôture (mardi 0 h) jusqu'au jeudi soir, **+10 % d'extraction** à la Foreuse et
  **+8 % sur le rachat du minerai exotique** (le sien comme celui des autres planètes). Chiffres et durée dans
  `donnees/capitale.toml` (`[effort]`).
- Le serveur écrit la victoire dans chaque base de la planète gagnante avant ses actions ; le calcul s'arrête au début et à la
  fin des bonus ; le Canal Radio l'annonce une fois (« Ta planète a gagné la semaine … »). Les prix affichés à la vente la
  comptent.
- **Angie publie le décret** « Bonus de la victoire » sur la page des Décrets, avec le temps qui reste ; la page Effort de
  Guerre dit les bonus sous les semaines précédentes.
- C'est la voie exigeante qui récompense (raider, garder ses drapeaux) ; ne rien faire ne coûte rien.
- PROVISOIRE (Q-K79) : les chiffres et la durée.

**D801 · 07/12/2026 · Les Classements de la Capitale** (codé ; suite de D23, D540 ; maquette « Capitale · Classements ») :
- Le bâtiment **Classements** de la Capitale a sa page (`/capitale/classements`) au lieu de renvoyer au dossier : les sept
  classements de la maquette en boutons (Colons, Raiders, Traders, Workers, Supports, Civisme, Drapeaux), la portée (Teide,
  Aliare, Celean ou Système, sa planète d'abord), puis le tableau : rang (à égalité, le même), portrait, colon, ligue,
  planète, valeur et sa barre. Les 50 premiers, et le joueur s'il est plus loin. Le classement du dossier (D540) reste.
- **Seulement ce que le jeu compte** : Colons = points de classement ; Raiders = raids réussis (pillage ou base abîmée) ;
  Traders = volume des ventes aux compagnies, **compté à partir de maintenant** (nouveau compteur de la base) ; Civisme =
  points des chantiers planétaires ; Drapeaux = Flag Points. Comme la maquette, Raiders, Traders, Workers et Supports ne
  classent que les colons de leur ligue.
- Pas encore (Q-K80) : Workers (pièces fabriquées) et Supports (heures de couverture) ne sont pas comptés, leur classement
  le dit ; la colonne « 7 J » (évolution du rang) attend un historique ; « Colons » classe aux points, la maquette dit « niveau ».

**D802 · 07/12/2026 · Les pièces fabriquées et les heures de couverture comptées** (codé ; suite de D801, Q-K80) :
- La base compte maintenant **les pièces et équipements sortis de la Façonneuse et du Chantier** (catégories « pièce » et
  « équipement » ; ce qui est consommé ne se retranche pas) et **les heures passées par ses flottes en couverture**, arrivées
  et en poste chez un voisin (D689 ; une heure par flotte en poste). Les deux comptent **à partir du 07/12/2026**.
- Les classements **Workers** (pièces fabriquées) et **Supports** (heures de couverture) de la Capitale se remplissent donc,
  comme les autres ; toujours limités aux colons de leur ligue. Une note sous le tableau dit ce qui est compté et depuis quand.
- Pourquoi ces deux mesures : ce sont les unités de la maquette (« Pièces fabriquées », « Heures de couverture ») ; elles
  récompensent le travail long (faire tourner ses ateliers, tenir un poste chez un voisin) plutôt qu'un clic.

**D803 · 07/12/2026 · La colonne « 7 J » des Classements** (codé ; suite de D801, Q-K80 ; maquette « Capitale · Classements ») :
- Chaque jour (temps universel), la boucle horaire du serveur **photographie** les valeurs de chaque base dans les sept
  classements (une fois par jour et par classement ; les photos de plus de huit jours partent).
- La colonne **« 7 J »** de la maquette compare le rang du moment au rang qu'avait le colon dans la photo d'il y a sept jours,
  sur la même portée et la même ligue : **▲ n** en vert (places gagnées), **▼ n** en rouge (perdues), **=** en gris ;
  **« — »** si le colon n'était pas sur cette photo (pas encore de photo, ou colon arrivé depuis).
- Le rang d'il y a sept jours se calcule entre les colons présents sur les deux (un colon parti ne compte plus).
- En passant : la page d'un bâtiment de la Capitale ne défile plus en largeur (sa bannière déborde sous le visiophone).

**D804 · 07/12/2026 · La prime Support, votée au Parlement** (codé ; suite de D649, D650, D689, D802 ; maquette « Capitale ·
Parlement », loi L-16 « Prime Support : 40 TX par heure de couverture ») :
- Une quatrième loi au Parlement de chaque planète, comme la maquette : **Prime Support**, « Pas de prime » (règle de départ)
  ou **40 TX par heure de couverture**, payée par le **Trésor public** aux colons qui laissent une flotte en couverture chez un
  colon de la planète (D689) ; **doublée** pour une flotte qui a combattu en renfort pendant cette couverture.
- Tant que la loi est en vigueur, la base compte ses heures de prime (une par heure en poste, deux après un combat) ; la prime
  est **versée à sa prochaine action**, au taux voté, dans la limite du Trésor ; caisse vide ou trop courte, ce qui manque
  est perdu (« caisse vide, aides arrêtées », §12.3). Le Canal Radio dit « Prime Support : n TX versés par le Trésor public ».
- Pourquoi : la Bible gardait les « primes Raider et Support » en piste ; la voie Support (tenir un poste long chez un
  voisin, risquer sa flotte en défense) gagne ainsi une récompense que les colons de la planète décident et paient ensemble.
- Pas encore (Q-K81) : la prime Raider ; d'autres montants que 40 TX ; verser la prime sans attendre une action.

**D805 · 07/12/2026 · Le chemin des drapeaux en transit** (codé ; suite de D699 ; maquette « Capitale · Effort de Guerre »,
« Drapeaux en transit ») :
- Chaque drapeau en transit montre où en est la flotte qui le porte : **en route** (saut de retour, puis trajet jusqu'à sa
  base) avec la **barre de progression** de l'étape et le **temps qui reste** (hh:mm:ss, comme la maquette) ; ou **en escale**
  dans une Métropole d'une autre planète, « attend l'ordre de rentrer » ; rien de plus si elle est arrêtée ailleurs.
- Le temps vaut pour l'étape en cours (le saut, puis la route), pas pour tout le voyage : le jeu ne connaît pas d'avance
  l'heure à laquelle le joueur donnera l'ordre de rentrer.
- Pas encore (Q-K79) : les boutons Intercepter / Escorter (pas d'interception au retour aujourd'hui).

**D806 · 07/12/2026 · Le tchat planétaire du Canal Radio** (sourdine retirée : D818 ; codé ; BIBLE §15 et §12.3, D17, suite de D610 ; maquette
« CanalRadio ») :
- Le Canal Radio a sa **fréquence de la planète** : les colons de la même planète s'y parlent, avec la zone de saisie en bas du
  panneau (« Parler »). On y voit les 50 derniers messages, gardés 7 jours ; son propre nom en cyan.
- Réservé aux **citoyens** (prise en main finie), comme le Parlement : un message de 200 caractères au plus, une pause de
  3 secondes entre deux messages (contre le flood). Le panneau relit la fréquence toutes les 10 secondes quand il est ouvert.
- **Modération locale** (BIBLE §12.3) : l'ambassadeur et son suppléant voient un bouton « Sourdine » sur les messages des
  autres et peuvent rendre un colon **muet** 1 h, 6 h ou 24 h, ou lever la sourdine. Le colon muet lit toujours mais ne peut
  plus parler ; le panneau lui dit jusqu'à quelle heure. Les bannissements restent à l'admin.
- **Filtres** de la maquette : Tous, Tchat (les colons), Base (le journal de la base), Planète (NNN, Effort de Guerre, Trésor).
- Pas encore (Q-K82) : les autres fréquences (la Capitale, saisie libre), le tchat d'Alliance, le temps réel sans relecture.

**D807 · 07/12/2026 · La taxe des Superviseurs, votée au Parlement** (règle de Jonathan du 07/12, PAS ENCORE CODÉE : la taxe va aux
caisses de la Capitale, sauf si le Superviseur est revendiqué par une Alliance, de la planète ou non ; elle va alors à cette Alliance.
À coder avec les Alliances, Q-K69 ; codé ; BIBLE §12.3, suite de D649 ; maquette
« Capitale », registre des lois, L-12 « Taxe des Superviseurs à 0,5 % — sur les transactions entre colons ») :
- Une cinquième loi au Parlement : **taxe des Superviseurs** sur les transactions entre colons, **0 %, 0,5 % ou 1 %**.
  Elle porte sur chaque vente au **Comptoir** de la planète ; le **vendeur** la paie, en plus de la taxe de l'Imperium, et
  elle va **au Trésor public** dès la vente (elle finance les aides de l'Ambassade et la prime Support).
- Arrondie à la baisse : une vente de moins de 200 TX ne paie rien à 0,5 %. Par défaut, pas de taxe, comme les autres lois.
- Le Comptoir l'annonce quand elle est en vigueur, et le « Tu toucheras » la retire.
- Pas encore (Q-K83) : la taxe sur les cadeaux du Tiki Bar (L-07, rejetée dans la maquette), la part d'une Alliance qui
  contrôle un Superviseur (BIBLE §12.2).

**D808 · 07/12/2026 · L'alerte du Superviseur à la colonie visée** (REMPLACÉ par D826 ; codé ; applique D605, décision de Jonathan du 06/12 ;
suite de D685, D688) :
- Quand un pillard d'une autre planète part raider une colonie, **le Superviseur qui le repère** donne l'alerte à la colonie
  visée, sur son Canal Radio : « Superviseur N · Alerte : un pillard de Teide, Avant-poste de Vera, roule vers ta base avec
  3 véhicules. Arrivée dans 13 min. », avec un lien vers la carte (où le pillard se suit déjà, D688).
- Le Superviseur qui repère : le plus proche de la Métropole d'où part le pillard (là où les radars le voient entrer sur la
  route). L'heure d'arrivée est donnée à l'heure de la colonie.
- C'est ce qui laisse le temps de réagir : rappeler une flotte, intercepter (D688), demander une couverture (D689).
- Pas encore (Q-K84) : l'alerte aux autres colons de la planète (ils voient le pillard sur la carte, sans message), une flotte
  étrangère qui arrive en escale sans raider.

**D809 · 07/12/2026 · L'alerte du Superviseur à toute la planète** (REMPLACÉ par D826 ; codé ; applique D605 et Q-EXO4 « tous les habitants de
la planète d'arrivée » ; suite de D806, D808) :
- Le même pillard est annoncé à **tous les colons de la planète**, sur la fréquence de la planète du Canal Radio (filtre
  « Planète », en violet comme la maquette) : « Superviseur N · Alerte : un pillard d'Aliare, Avant-poste de Vera, roule vers
  Avant-poste de Tom avec 3 véhicules. Arrivée dans 13 min. », avec le lien vers la carte.
- Le colon visé ne la voit pas deux fois : il a déjà la sienne dans son journal (D808).
- Les alertes du dernier jour sont montrées (20 au plus), gardées 7 jours. Comme le tchat, réservées aux citoyens.
- C'est ce qui permet aux voisins d'intercepter (D688) ou de couvrir (D689) la colonie visée : la voie difficile qui rapporte la
  prime.
- Pas encore (Q-K84) : la flotte étrangère qui arrive en escale sans raider ; l'exception du vaisseau Furtif (Q-EXO4 : seulement
  les radars).

**D810 · 07/12/2026 · La météo au combat : la tempête gêne les tirs** (codé ; applique BIBLE §11.2 « un orage réduit
l'efficacité des tirs (on peut attendre qu'il passe) » ; suite de D615) :
- Un combat joué **dans une tempête** de la carte (le danger « Tempête », D615) : les tirs **des deux camps** perdent **30 %** de
  précision (80 % de chances de toucher → 56 %). Vaut pour tous les combats au sol : ruche, vague contre la base, raid,
  interception, embuscade.
- Le lieu du combat compte : la flotte à la ruche, la base pour une vague ou un raid, le point de rencontre pour une interception.
- **Avant** : sur la page de la flotte arrêtée sur une ruche, « Tempête sur la ruche : les tirs des deux camps perdent 30 % de
  précision. Elle passe dans 1 h 12. » On peut attendre. **Après** : le rapport de combat a une carte « Tempête · −30 % ».
- La fiche du danger le dit aussi (« Les tirs d'un combat dedans perdent 30 % de précision »).
- Pas encore (Q-K85) : d'autres dangers qui gênent les tirs (nuage magnétique, brouillard ?), les combats en vol.

**D811 · 07/12/2026 · Le Blackout de la Capitale** (les abonnés ne sont plus coupés : D818 ; codé ; applique BIBLE §14 « les structures énergétiques de la Capitale
sont touchées : info et radars indisponibles » ; suite de D697, D808, D809) :
- Un jour sur huit environ (12 %), à une heure tirée au sort, **pendant 4 h**, la Capitale de la planète tombe en panne. Le même
  Blackout pour tous les colons de la planète.
- **Électricité et gaz de ville coupés** : l'abonné de la Régie (D697) n'en reçoit plus, sa Centrale tourne seule. **L'eau, si** :
  elle coule par gravité. L'abonnement n'est pas prolongé (Q-K86).
- **Radars des Superviseurs aveugles** : pas d'alerte à la colonie visée (D808) ni à la planète (D809) pour un raid parti pendant
  le Blackout ; la carte ne suit plus que les pillards qui visent ta base et ceux que tes flottes poursuivent déjà.
- **Prévenu** : le Canal Radio l'annonce sous le filtre « Planète » (« Régie des réseaux », en alerte pour un abonné à
  l'électricité ou au gaz) ; bandeau orange à la Régie jusqu'à la fin ; la Centrale dit « Coupé par le Blackout jusqu'à 13:33 ».
- Confort contre marge : le réseau de la Capitale reste la voie confortable, mais il a son jour de panne ; produire soi-même ne
  tombe jamais. Les pillards ont leur fenêtre pour frapper sans être annoncés.
- Pas encore (Q-K86) : prévenir à l'avance, réparer plus vite par un chantier planétaire, un geste pour les abonnés.

**D812 · 07/12/2026 · Le Relais NNN blindé** (REMPLACÉ par D817 ; codé ; applique la maquette « Capitale · Chantiers » : « Le Canal Radio et
NNN restent en ligne pendant un Blackout », de « blackout total » à « radio maintenue » ; suite de D651, D806, D811) :
- Deuxième chantier planétaire, après les radars : les colons de la planète le financent ensemble (250 000 TX et 2 000 fils de
  cuivre, le prix que montre la maquette), il rapporte du civisme comme les autres. Un seul niveau.
- **Sans lui**, pendant un Blackout, la fréquence de la planète est coupée : on ne peut plus parler sur le tchat planétaire
  (« Blackout : la fréquence de la planète est coupée jusqu'à 13:33. Le Relais NNN blindé la garderait en ligne. »). Le journal
  de sa propre base, lui, continue.
- **Avec lui**, la fréquence tient. Les radars des Superviseurs restent aveugles (D811) : le relais garde l'information, pas
  la détection.
- Image de la carte : antennes cornets d'une tour relais (Wikimedia Commons, CC BY 4.0, créditée dans IMAGES.md).
- Pas encore (Q-K87) : NNN (les nouvelles de la planète) n'est pas encore un service à part ; le relais ne garde donc que le tchat.

**D813 · 07/12/2026 · La tempête déterre des trésors** (Jonathan, 07/12 : « à voir si ce n'est pas trop déséquilibré : pour tous les
joueurs, ou une seule fois ? » ; proposé : une seule fois par tempête pour la planète, le premier qui le cartographie, Q-K88 ; codé ; applique BIBLE §14 « Tempête de sable localisée : déblaye
la terre et révèle des trésors à cartographier et récupérer » ; suite de D611, D615, D631) :
- Une **tempête** de la carte (D615), une fois passée, laisse sa zone balayée **6 heures**. L'équipier qui cartographie
  (Charly, D631) et passe à portée (la zone dans son rayon de détection) y repère un **trésor déterré**, au cœur de la zone.
- Un trésor par tempête et par colon : on ne le repère pas deux fois. Il coûte de la forme à Charly comme les autres
  trouvailles, compte dans le maximum de points sur la carte, et suit les règles des points d'intérêt : privé 5 minutes,
  public ensuite, 1 heure en tout ; n'importe quelle flotte arrêtée dessus le récupère en soute.
- Contenu (grossi avec le niveau du Commandement, D631) : 30 plaques, 30 fils de cuivre, 30 kg de teidite — plus riche
  qu'une épave. Jamais tiré au hasard en route : il faut aller là où la tempête est passée.
- Voie facile, voie difficile : la tempête ralentit et gêne les tirs (D615, D810) ; la suivre de près pour cartographier
  sa zone dès qu'elle est passée rapporte.
- La fiche de la tempête le dit (« Après son passage, la terre balayée laisse voir un trésor pendant 6 h… »).
- Pas encore (Q-K88) : la zone balayée n'est pas dessinée sur la carte une fois la tempête partie.

**D814 · 07/12/2026 · Le Mortier Mucus et les Dômes anti-mucus** (REMPLACÉ par D819 ; codé ; applique BIBLE §14 « Mortier Mucus : un ver crache
du mucus sur le dôme des bases : fonctionnement réduit » et la maquette « Capitale · Chantiers », « Dômes anti-mucus : réduit
l'effet du Mortier Mucus sur les bases de la planète, −60 % de production → −35 % » ; suite de D615, D651) :
- Tant qu'un **ver** de la carte (le danger « Vers », D615) est à **moins de 10 km** d'une base, il lui crache du mucus sur le
  dôme : **toute la production** de la base (Foreuse, Raffinerie, Fonderie, Façonneuse, Chantier…) perd **60 %**.
- Les machines touchées le disent (« Ralentie par le Mortier Mucus ») ; le Canal Radio l'annonce quand il commence (« Un ver
  crache du mucus sur le dôme de la base : toute la production perd 60 % pendant 4 h. »), avec le lien vers les Chantiers.
- **Dômes anti-mucus** : troisième chantier planétaire, comme la maquette ; bâti, la perte tombe à **35 %** pour toutes les
  bases de la planète. 400 000 TX et 800 plaques (la maquette demande des « plaques renforcées », qui n'existent pas encore).
- Rien pendant la prise en main. La fiche du danger « Vers » le dit.
- Image de la carte : les dômes de l'Eden Project (Wikimedia Commons, CC BY 2.0, créditée dans IMAGES.md).
- Pas encore (Q-K89) : nettoyer le dôme soi-même (robots d'entretien, eau), un dessin du mucus sur la base.

**D815 · 07/12/2026 · La Tempête solaire, première partie : des feux partout, puis la pluie** (codé ; applique BIBLE §14
« Tempête solaire : des feux partout ; les joueurs vont chercher de l'eau aux Métropoles pour les éteindre ; fin sur une pluie » ;
suite de D615) :
- Certains jours (8 %, temps universel), à une heure tirée au sort, pendant **6 h**, une Tempête solaire frappe la planète : la
  même pour tous ses colons.
- **20 incendies** s'allument sur la carte, l'un après l'autre pendant la première moitié ; infranchissables comme les autres
  (D615), les routes les contournent. À la fin, ils s'éteignent tous sous une **pluie**, au même endroit.
- Le Canal Radio l'annonce sous le filtre Planète (« Tempête solaire sur Aliare pendant 6 h : des feux s'allument partout… »).
- Pas encore (Q-K90) : **éteindre les feux** avec de l'eau prise aux Métropoles (la seconde partie de la Bible), et le chantier
  « Stations de pompage » de la maquette qui en donne plus.

**D816 · 07/12/2026 · Les vues Espace et Galaxie cinématiques entrent dans le jeu** (codé ; demande de Jonathan : « intègre la
nouvelle vue Espace et la vue Galaxie qu'on a développées hier » ; applique D710, D717, D719, D725 à D729) :
- La vue **Espace** du jeu est maintenant le plan cinématique de la maquette v4 (D726–D729) : même moteur, même DOM que les planches,
  copiés tels quels par `maquettes/audit-ui/v4/sources/gen_client.js` dans `code/client/src/lib/espace/cinematique.js` (une seule
  source : on retouche les moteurs, puis on relance gen_espace.js, gen_galaxie.js et gen_client.js). L'ancien moteur (systeme.js) est retiré.
- La vue **Galaxie** (D710, validée) entre dans le jeu à l'adresse `/galaxie` : bouton GALAXIE de la vue Espace (ou la molette
  au-delà du dézoom maximal), la caméra recule depuis le système regardé ; « ↩ HÉLIA » y replonge et rouvre la vue Espace (D728).
  Dans la colonne des vues, Espace reste allumée pendant la Galaxie, comme sur la planche.
- Ce que le jeu y met, sans rien ajouter à la planche : la **planète du colon** (Teide, Aliare ou Celean, D684) est « MA PLANÈTE » :
  la caméra s'y pose à l'arrivée, RECADRER y revient, sa fiche dit « [sujet] est ici » et « Siège de votre Avant-poste » ; la
  planche donnait tout cela à Teide. **VUE SURFACE** plonge dans la planète puis ouvre la carte du sujet (sa planète) ou la visite
  d'une autre planète (D570), comme avant. Les **flottes en saut** (D600) gardent leur route animée et leur nom, dessinés par-dessus
  avec la caméra du nouveau moteur.
- La vue prend la taille de l'écran ; quand la fenêtre change de taille, elle se relance à la nouvelle taille sans rejouer son arrivée.
  Sous 700 px de large : la mise en page mobile des planches. La barre et les onglets commencent après la colonne des vues du jeu.
- Pour les planches rien ne change (Teide par défaut) ; deux réglages réservés au jeu sont ajoutés aux moteurs (la planète du colon,
  l'arrivée déjà jouée) et un rappel à chaque image pour dessiner par-dessus.
- Vérifié en jeu local (colon d'Aliare) : arrivée sur Aliare, aller-retour Espace → Galaxie → Espace avec les deux animations, plongée
  VUE SURFACE jusqu'à la carte d'Aliare. Pas vu en jeu : une flotte en saut (aucune sur le compte d'essai), le téléphone.
- Choix provisoires (Q-K91) : deux portes par système (la planche, D728) au lieu de trois (D402) ; les textes des fiches restent ceux
  du moteur ; D726 à D729 attendent toujours leur validation.

**D817 · 07/12/2026 · Saboter les Superviseurs d'une planète rivale ; PNN annonce les attaques** (codé ; demande de Jonathan
sur D812, « à faire en priorité » : « il faudrait une infrastructure sur la carte pour que la planète ennemie puisse s'en prendre.
Ce seront les Superviseurs ; quand son état tombe à 0 %, les personnes dans son rayon ne reçoivent plus les infos des Métropoles
ni ne parlent dans le tchat » ; et sur D808/D809 : « PNN (Preda Network News) informe qu'il y a eu une attaque » ; remplace D812) :
- Chaque Superviseur de la carte a un **état** (100 % neuf). Un colon d'une **autre planète**, au moins **Major** (comme les raids,
  D687), envoie une flotte en escale sur la planète visée vers un Superviseur (« Saboter avec F1 » dans sa fiche) : à l'arrivée,
  chaque arme de la flotte lui ôte **10 %**, **50 %** au plus par sabotage. Il se répare tout seul de **4 % par heure**.
- Tombé à **0 %**, il est **hors service 6 h** : les bases à moins de **600 u** de lui ne reçoivent plus les infos de la planète
  au Canal Radio (alertes et nouvelles, filtre Planète) et ne peuvent plus parler dans le tchat (« Superviseur 4 hors service :
  plus de tchat ni d'infos de la planète ici. Réparation à partir de 01:22 »). Sa fiche sur la carte montre son état.
- **PNN** annonce dans le Canal Radio de la planète visée, à l'heure d'arrivée, qu'un Superviseur a été attaqué, par qui et
  d'où, et son état. Le journal de l'attaquant note le sabotage. La flotte revient à son escale.
- Le **Relais NNN blindé** (D812) est retiré : le Blackout (D811) ne coupe plus le tchat.
- Pas encore (Q-K92) : défendre un Superviseur, le réparer plus vite, les annonces PNN des raids (D808/D809 à reprendre), le sonar.

**D818 · 07/12/2026 · Pas de sourdine de l'Ambassade ; le Blackout épargne les abonnés** (codé ; retours de Jonathan sur D806 :
« je ne suis pas certain de vouloir développer les ambassadeurs, je préfère que toute la politique se fasse par vote » ; et sur
Q-K86 : « l'abonnement est pour une période donnée et fournit une production stable ») :
- **Tchat** : l'Ambassade ne peut plus rendre un colon muet (bouton Sourdine, durées, message « muet » retirés ; la route
  `/api/tchat/sourdine` aussi). Les bannissements restent à l'admin. La table `tchat_muets` reste, vide, pour l'instant.
- **Blackout** (D811) : il ne coupe plus l'électricité ni le gaz des abonnés aux réseaux de la Capitale ; seuls les radars
  des Superviseurs restent aveugles. La page Réseaux et le Canal Radio le disent.
- L'Ambassade elle-même (D650) n'est pas retirée : ses aides publiques restent, en attendant que Jonathan dise ce qu'il en garde
  (Q-K94).

**D819 · 07/12/2026 · Le ver près de la base attire l'Essaim, jusqu'à ce qu'on l'élimine** (REMPLACÉ par D820 ; codé ; remplace D814 ; Jonathan sur
D814 : « non, il se fera juste attaquer plus souvent, par une flotte de zerglings par exemple, jusqu'à ce que le joueur élimine le
ver ») :
- Plus de Mortier Mucus : la production ne baisse plus, le chantier des **Dômes anti-mucus** est retiré (avec son image).
- Quand un **ver** de la carte (le danger « Vers », D615) arrive à moins de **900 u** (10 km) d'une base, il **s'installe** près
  d'elle : il y reste, même quand le danger de la carte s'en va. Le Canal Radio l'annonce.
- Tant qu'il est là, les **vagues de l'Essaim** (D607) viennent **toutes les 6 h** au lieu de tous les 3 jours ; la vague déjà
  prévue est avancée. Ce sont les vagues habituelles, parties de la ruche la plus proche (pas une horde à part de zerglings).
- Sur la carte, il se dessine comme le danger « Vers ». Sa fiche : « Éliminer le ver : F1 » pour une flotte armée. Elle s'y rend ;
  à l'arrivée, le ver est éliminé (sans combat pour l'instant) et le Canal Radio le dit. Les vagues reprennent leur rythme.
- Choix provisoires dans Q-K95.

**D820 · 07/12/2026 · Les vers des sables chassent les flottes au sol** (codé ; remplace D819 ; Jonathan, 07/12 : « correction
pour le ver, j'ai confondu : le ver a pour fonction de poursuivre les unités au sol et de les mettre à 0 % s'il les attrape ; il
avance discrètement, on ne le repère qu'avec des vibrations en vue K42 ; quand il sort il a une grosse zone et se dirige vers les
flottes terrestres. C'est inspiré de Dune. Grâce au ver on peut être alerté d'une présence. Un projet de Capitale pourra
permettre d'actionner les Superviseurs pour les repousser temporairement ») :
- Le ver ne s'installe plus près des bases et n'attire plus l'Essaim : tout D819 est retiré (fiche « Éliminer le ver », vagues
  toutes les 6 h).
- Les vers naissent du danger « Vers » de la carte (D615, mêmes saisons et durée). **Sous terre**, chacun erre lentement autour de
  sa place (**150 u**). On ne le voit pas : seulement des **vibrations** dans le sable (ondes, sillon qui file, bosse qui
  avance, grains qui sautent ; des ondes seulement depuis D823), et **seulement en K42**, le zoom le plus proche.
- Une **flotte au sol** qui roule à moins de **300 u** d'un ver le réveille : il **surgit** et la **poursuit**, **1,4 fois** plus
  vite qu'elle, sur **700 u** au plus. Sorti, il soulève une **grande zone** (rayon **90 u**, le dessin du danger « Vers »
  agrandi), visible à tous les zooms, qui file vers la flotte. Ce qui vole ne craint rien.
- S'il l'**attrape** (à **20 u**), la flotte tombe : **tous ses véhicules à 0 %**, la soute perdue (sauf ce qui ne se perd
  jamais), retour à la base, comme une flotte vaincue. Le journal le dit (« Un ver des sables a attrapé F1… »). Si elle le
  **sème**, le journal le dit aussi.
- Le trajet est calculé au départ : le moteur sait d'avance si un ver surgit et s'il rattrape la flotte.
- La fiche du danger « Vers » le raconte ; la fiche d'un ver sorti aussi.
- Pas encore (Q-K95) : être **alerté d'une présence** grâce au ver (un ver qui surgit pour la flotte d'un autre, d'un pillard) ;
  le **projet de Capitale** qui actionne les Superviseurs pour **repousser les vers** un temps ; voir le ver sur la route prévue.

**D821 · 07/12/2026 · La saison et la marée sans compte à rebours** (codé ; Jonathan, 07/12 : « dans la vue Surface pas besoin
de mettre le décompte avant la prochaine saison, ni la prochaine marée ») :
- En haut de la carte, on lit seulement la saison (« Hiver ») et l'état de la mer (« Marée haute » / « Marée basse »), sans
  « printemps dans 2 j » ni « monte dans 3 h ». Les bulles d'aide restent, sans durée.

**D822 · 07/12/2026 · Les Superviseurs, structures d'État très solides, et leur globe qui riposte** (codé ; Jonathan, 07/12 :
« les superviseurs sont de grandes tours avec à leur sommet un globe qui peut tirer des rayons pour se défendre ou être utilisé
pour projeter un tunnel hologramme pour faire transiter les ressources d'une Métropole ou Capitale vers les bases, le front ou
les joueurs ; les Superviseurs, comme les forts, les Métropoles, les Capitales, sont des structures d'État super costaudes dont on
ne peut venir à bout qu'avec l'enchaînement de plusieurs flottes de joueurs bien développées ; on les rend hors service, on les
sabote en les attaquant » ; corrige les chiffres de D817) :
- Un sabotage n'ôte plus que **1,5 %** d'état par véhicule armé, **12 %** au plus par flotte (au lieu de 10 % et 50 %) ; il se
  répare de **2 %** par heure (au lieu de 4 %). Il faut donc enchaîner **plusieurs flottes bien armées** pour le mettre à 0 %.
- Le **globe** riposte : chaque véhicule de la flotte qui sabote perd **20 %** d'état. Le journal de l'attaquant le dit ; la
  fiche « Saboter » aussi (« Une structure d'État très solide… Son globe riposte… »).
- Noté dans la Bible (§12.2) : la tour et son globe, le tunnel hologramme, les structures d'État.
- Pas encore (Q-K96) : saboter les forts, les Métropoles et la Capitale ; le tunnel hologramme pour faire transiter les
  ressources (à rapprocher des lignes planétaires, §12.2 bis) ; un dessin de la tour et des rayons.

**D823 · 07/12/2026 · Les vibrations du ver : des ondes seulement** (codé ; Jonathan, 07/12 : « pas de fissure ni de point
lumineux, et ne fais pas apparaître le ver quand il est sous terre » ; corrige D820) :
- Sous terre, le ver ne se dessine plus que par des **ondes** qui s'élargissent dans le sable, un sol un peu assombri qui
  pulse et une légère secousse. Plus de sillon ni de bosse (qui montraient le ver), plus de fissures, plus de grains clairs.

**D824 · 07/12/2026 · Réponses de Jonathan : le ver surgit pour tous, le tunnel hologramme est le train, pas d'Ambassade**
(noté ; Jonathan, 07/12 : « le ver ne surgit pas que pour un pillard, il surgit pour tous les joueurs » ; « le tunnel hologramme est
le train des lignes planétaires » ; « le design de la tour, du fort est en création, il n'a pas ma validation pour l'instant » ;
« non, pas d'Ambassade pour l'instant ») :
- **Vers** : un ver surgit pour la flotte au sol de **n'importe quel joueur** (c'est déjà le cas dans le moteur pour chaque
  flotte). L'**alerte de présence** (Q-K95) vaudra donc pour toutes les flottes : un ver qui surgit pour l'une d'elles prévient
  les bases proches. Pas encore codé.
- **Lignes planétaires** (§12.2 bis) : le « train » est le **tunnel hologramme** projeté par les globes des Superviseurs. Mêmes
  règles ; seul le nom et l'image changent.
- **Tour du Superviseur et fort** : leur dessin est **en création par Jonathan**, sans validation : rien à dessiner ni à
  intégrer de notre côté pour l'instant.
- **Ambassade** (Q-K94) : **pas d'Ambassade pour l'instant**. À retirer du jeu (élection, aides publiques, page et textes de
  D650, ce qu'il en reste dans D806 et D818). Pas encore fait : première tâche de la prochaine conversation.

**D825 · 07/12/2026 · L'Ambassade est retirée du jeu** (codé ; applique D824, Jonathan, 07/12 : « non, pas d'Ambassade pour
l'instant » ; « je préfère que toute la politique se fasse par vote » ; retire D650 et ce qu'il restait de D806 et D818) :
- Plus d'**élection** : ni candidature en binôme, ni programme, ni vote pour un ambassadeur, ni mandat. Les routes
  `/api/parlement/candidater`, `/api/parlement/elire` et `/api/parlement/aide` sont retirées.
- Plus d'**aides publiques** (aide à l'implantation, aide au transport local) : les bâtiments, les livraisons, l'enlèvement des
  déchets et les courses du Comptoir ne sont plus remboursés.
- La colonne de droite du **Parlement** ne garde que le **Trésor public** (solde, recettes et versements des 7 derniers jours) et
  les **citoyens actifs**. Le texte du Trésor dit qu'il paie la prime Support (« caisse vide, la prime est perdue »).
- Le **Trésor** reste : les taxes votées le remplissent, il paie la **prime Support** (D804), qui passe dans le moteur par le module
  `tresor` (au lieu de `ambassade`). Les anciennes lignes « aide versée » du journal se lisent toujours.
- Migration 0024 : les tables de l'élection, des aides et des sourdines du tchat (`tchat_muets`, vide depuis D818) sont supprimées.
- Bible §12.3 mise à jour : pas d'Ambassade, toute la politique passe par les votes.
- Vérifié : tests du moteur et du serveur, clippy, svelte-check.

**D826 · 08/12/2026 · Plus d'alerte à l'avance : PNN annonce le raid après coup, le sonar suit dans le rayon des Superviseurs**
(codé ; Jonathan, 07/12 : « PNN annonce les raids une fois qu'ils ont eu lieu ; on retire les alertes données à l'avance ; le
sonar ne montre les flottes sur la carte que dans le rayon du Superviseur qui les détecte » ; remplace D808 et D809, suite de
D688, D811, D817) :
- **Plus d'alerte au départ d'un raid** : ni la ligne « Superviseur N · Alerte » dans le journal de la colonie visée (D808), ni
  celle de la fréquence de la planète (D809). Les textes, la table `alertes_planete` (migration 0025) et leur lecture au Canal
  Radio sont retirés. Les anciennes alertes déjà au journal se lisent toujours.
- **PNN** annonce le raid à toute la planète visée **une fois qu'il a eu lieu** : « Un pillard d'Aliare, Avant-poste d'Ilsa, a
  attaqué Avant-poste de Tom. », sous le filtre Planète, datée de l'heure d'arrivée même si le raid est joué plus tard. Un raid
  intercepté, semé par un demi-tour ou arrêté par les forces de sécurité n'est pas annoncé. Comme les autres nouvelles de PNN, elle
  n'arrive pas aux bases sous un Superviseur hors service (D817).
- **Sonar** : sur la carte, un pillard n'est montré que tant qu'il est **dans le rayon (600 u) d'un Superviseur en service** ;
  dehors, il disparaît, puis réapparaît s'il entre dans le rayon d'un autre. Un Superviseur à 0 % ne voit rien ; pendant un
  Blackout (D811), aucun ne voit rien, même pour la base visée (avant, celle-ci voyait toujours son pillard). Celui que mes flottes
  poursuivent déjà reste suivi. Le serveur ne donne la route d'un pillard qu'à ces conditions (`GET /api/menaces`).
- Bible §11.2 quater complétée.
- Vérifié : tests du moteur et du serveur (le parcours du raid : pas d'alerte, nouvelle PNN après le combat ; le sonar, Blackout
  compris), clippy, svelte-check. Choix provisoires dans Q-K84.

**D827 · 08/12/2026 · La Tempête solaire, seconde partie : les brasiers et l'eau des Métropoles** (codé ; Jonathan, 07/12 :
« des feux naissent près des Superviseurs, avancent et les abîment ; on charge gratuitement de l'eau dans la soute à une
Métropole et on va l'y jeter sur le feu » ; suite de D815, BIBLE §14) :
- **Brasiers** : en plus des 20 feux de D815, chaque Tempête solaire allume **6 brasiers**, chacun près d'un Superviseur
  différent (à 320 u), pendant le premier tiers. Un brasier **avance** vers son Superviseur : un feu de plus tous les 60 u,
  toutes les 25 min (il saute l'eau). Arrivé à 40 u, il l'**abîme de 8 % par heure** jusqu'à la pluie ou jusqu'à ce qu'on
  l'éteigne ; à 0 %, le Superviseur tombe en panne comme après un sabotage (D817, D822 : plus d'infos ni de tchat dans son rayon).
  Les mêmes pour tous les colons de la planète, tirés au sort comme les autres dangers.
- **L'eau** : pendant la tempête, une flotte arrêtée dans une Métropole de sa planète **charge de l'eau gratuitement**
  (« Charger de l'eau · gratuit », autant que la soute en prend ; nouvel objet « Eau », 1 kg = 1 L). Hors tempête, refusé.
- **Éteindre** : sur la fiche d'un feu, « Aller au bord · F1 » arrête la flotte au bord ; arrivée, « Jeter l'eau · F1 »
  (aussi dans les ordres de la flotte) jette **300 L** et éteint le feu **pour toute la planète** — un brasier **tout entier**
  d'un coup, qui cesse alors d'abîmer son Superviseur. Sans assez d'eau, la fiche dit de passer par une Métropole.
  Le journal le note (eau chargée, feu ou brasier éteint).
- Le serveur garde les feux éteints de chaque planète (migration 0026 : `feux_eteints`, le premier qui l'éteint compte) et les
  écrit dans la base à chaque lecture et avant chaque action ; les routes ne contournent plus un feu éteint.
- Pas de récompense pour l'instant (Q-K90). Pas de dessin nouveau : les brasiers ont le dessin du danger « incendie ».
- Vérifié : tests du moteur (le brasier avance, l'eau gratuite seulement pendant la tempête, l'extinction du brasier entier, plus
  de dégâts au Superviseur ensuite), du serveur, clippy, svelte-check.

**D828 · 08/12/2026 · Vers des sables : l'alerte de présence et le projet de la Capitale qui les repousse** (codé ;
Jonathan, 07/12 : « un ver qui surgit pour la flotte de n'importe quel joueur prévient les bases proches » ; « projet de
Capitale qui actionne les Superviseurs pour repousser les vers un temps » ; suite de D820 et D824, BIBLE §14) :
- **Alerte de présence** : au départ d'une flotte au sol, le serveur garde l'heure et le point où chaque ver surgira
  pour elle (recalculés si elle change de route). Quand il surgit, toute base à moins de **900 u** le sent : une ligne
  « Vibrations » au Canal Radio (filtre Base), avec la distance en km et un lien vers la carte. Un ver surgi pour une de
  ses propres flottes se dit autrement. Les vibrations se sentent à la base même : un Superviseur hors service ne les
  coupe pas. Gardées un jour au Canal Radio, effacées après deux.
- **Projet de la Capitale** « Superviseurs contre les vers » (page Chantiers, étiquette « Projet ») : un chantier qui
  revient. Chaque fois qu'il est financé (30 000 TX et 150 plaques, au civisme comme les autres), les Superviseurs font
  trembler le sol de leur rayon (600 u, le même que D817) pendant **6 h** : aucun ver n'y surgit. Financé encore avant
  la fin, les 6 h s'ajoutent à ce qui reste. La carte dit « ACTIF · encore … » ou « AU REPOS ». Un ver déjà sorti hors
  du rayon peut encore y poursuivre sa flotte.
- Les chiffres sont PROVISOIRES (Q-K95).

**D829 · 08/12/2026 · Saboter aussi les Métropoles et la Capitale ; le tunnel hologramme est le train** (codé ; Jonathan,
07/12 : « saboter aussi les forts, les Métropoles et la Capitale » ; « le tunnel hologramme est le train des lignes
planétaires » ; « ne pas dessiner la tour ni le fort » ; suite de D822 et D824, BIBLE §12.2) :
- **Structures d'État** : en visite sur une autre planète, la fiche d'une **Métropole** ou de la **Capitale** propose
  « Saboter avec F1 » comme celle d'un Superviseur (Major, flotte armée en escale, PNN l'annonce, la riposte touche la
  flotte). Plus solides : un coup n'ôte que **50 %** des points à une Métropole, **25 %** à la Capitale. La fiche montre
  leur état s'il n'est pas à 100 %. Même réparation et même panne que les Superviseurs.
- **Ce qu'on perd à 0 %** : une Métropole ne rachète plus rien aux flottes en escale (D630) et ne donne plus d'eau
  pendant la Tempête solaire (D827) ; la Capitale ferme ses chantiers (D651, D828). Refus : « Sabotée par une autre
  planète, elle est hors service le temps d'être réparée. »
- **Les forts** ne sont pas encore sur la carte, et leur dessin est en création chez Jonathan : rien à saboter pour
  l'instant. **La tour du Superviseur** reste sans dessin elle aussi.
- **Tunnel hologramme = train** : les lignes planétaires (§12.2 bis) ne sont pas encore dans le jeu ; aucun texte du jeu
  ne parle de « train ». La Bible dit déjà que le train est le tunnel hologramme : ce sera son nom quand les lignes
  seront codées.
- Les chiffres et ce qu'on perd sont PROVISOIRES (Q-K96).

**D830 · 08/12/2026 · Le panneau d'essai pour déclencher les événements** (codé ; Jonathan, 08/12 : « créer un panneau admin
pour déclencher les events et autres afin qu'on puisse les tester à notre guise ») :
- **Où** : menu du compte → « Panneau d'essai » (adresse /admin). Réservé aux comptes d'essai qui règlent déjà la vitesse du
  temps (D556) ; il n'existe pas en production (l'adresse y répond « introuvable »).
- **Événements tirés au sort d'après l'heure** (Tempête solaire, Blackout, saison, marée, chaque danger de la carte : tempête,
  vers, cyclone…) : le panneau dit quand vient le prochain de chaque sorte (et à quelle distance de la base pour un danger),
  et « Y aller » avance l'horloge de la base jusqu'à lui (+1 min). Boutons « +1 h », « +6 h », « +1 j ». L'horloge ne recule
  jamais ; pour revenir au début, « Recommencer à zéro » (D528).
- **Écrits directement** pour toute la planète du joueur : saboter une structure d'État (−12 % ou hors service) et tout
  réparer (D817, D829) ; faire surgir un ver près de la base (alerte au Canal Radio, D828) ; lancer ou arrêter le projet
  contre les vers (D828) ; une nouvelle de PNN de raid ou de sabotage (D826) ; donner des TX et des objets.
- Pas encore dans le panneau : les vagues de l'Essaim, les raids de joueurs, le camp de marché noir, les événements publics
  (épaves, météorites, détresse, nids : ils dépendent de l'activité de la planète). À ajouter à la demande.

**D831 · 08/12/2026 · Des échelles réalistes : 1 u = 100 m, 7 jours réels = 90 jours de jeu** (codé ; Jonathan, 08/12 : « il faut
qu'on parle en mètres et km, pareil pour la vitesse, des échelles réalistes ; chaque semaine on change de saison, donc 7 jours
réels = 90 jours de jeu » ; proposition docs/PROPOSITION-ECHELLES.md validée : « oui ») :
- **Distances** : 1 unité de carte = **100 m** (`km_par_u = 0.1`, avant 90 u = 1 km). Une planète de 4 800 u fait 480 km.
- **Temps** : le temps du jeu va **90/7 ≈ 12,86 fois** plus vite que le temps réel (module `calendrier`) : un jour de jeu
  = 1 h 52 réelles, une saison = 90 jours = une semaine réelle (D632), une année = 4 semaines. Les durées des données
  restent en secondes réelles : **aucune durée réelle ne change** (trajets, cargos, tempêtes, pannes).
- **Vitesses** en km/h de jeu : Buggy **91,7 km/h** (au lieu de 131 km/h réels) ; il met toujours environ 2 min réelles
  pour la Métropole voisine, à 39 km. Carburant : 0,0556 kg par km de jeu (même consommation par trajet qu'avant).
- **Écran** : l'horloge du haut donne la date du jeu (« Aliare · Printemps, jour 34 · 14:20 ») ; la durée d'un trajet
  est dite en temps de jeu avec le temps réel (« 39 km · 26 min (2 min réelles) ») ; toutes les distances déjà en km
  (vers, exploration, cartographie, carburant) prennent la nouvelle échelle.
- **Marées** : rythme inchangé (voie A) : 12 h 25 réelles, soit six jours et demi de jeu (la lune est lente).
- Pas encore : les autres durées affichées (Tempête solaire, Blackout, pannes, panneau d'essai) restent en temps réel ;
  à passer en temps de jeu au fur et à mesure. « Sur place » (1,2 km), portée de l'eau (6 km), police (42 km/h) : à
  trancher (Q-K97).

**D832 · 08/12/2026 · Les événements du monde comptés en temps de jeu** (codé ; suite de D831, applique le §4 de
docs/PROPOSITION-ECHELLES.md validé par Jonathan : « durées en temps de jeu, avec le temps réel pour les attentes ») :
- Les durées des **événements du monde** s'affichent en temps de jeu, le temps réel entre parenthèses (aide `dureeJeuReel`
  du client) : « Tempête solaire sur Teide pendant 3 j 5 h (6 h réelles) ». Sont concernés : Tempête solaire et Blackout
  (Canal Radio, page Réseaux de la Capitale), retard causé par un danger de la carte, orage sur une ruche, ruche détruite
  qui repousse, base tombée protégée par les forces de sécurité, Superviseur ou structure d'État hors service, projet
  contre les vers, et le panneau d'essai (événements à venir, boutons « Avancer l'horloge »).
- Les heures réelles « jusqu'à 14:20 » de ces événements disparaissent (elles contredisaient l'horloge du haut, en date de
  jeu) : « Hors service encore 3 j 5 h (6 h réelles) », « Réparé dans … ».
- Restent en temps réel, exprès : les comptes à rebours (1:02:09, on les regarde passer), la production et l'autonomie de
  la base, les contrats et les cargos, le calendrier réel du Parlement et de l'Effort de Guerre (clôtures le mardi), l'heure
  des messages du Canal Radio et des rapports. À revoir si Jonathan le souhaite (Q-K97).
- Aucune durée réelle ne change : seul l'affichage bouge.

**D833 · 08/12/2026 · Les gisements sont dans la base ; 40 % d'exotique dans chaque roche ; l'argent** (codé ; applique D276 à D286
validés par Jonathan le 05/12, docs/GISEMENTS.md, et ses précisions du 08/12 sur la mine) :
- **Deux gisements par base**, ceux de son emplacement (`cartes-jeu/<planète>/gisements.json`) : un de volume (RBxx) et un rare
  (RMxx), écrits dans `donnees/carte*.toml` (`volume`, `rare` de chaque `[[emplacement]]`, outils `emplacements.mjs` et
  `carte-planete.mjs`). On ne va nulle part : chaque ligne du Centre d'exploitation minière choisit le **sous-sol** (réglage de
  départ, pour tous) ou l'un des deux gisements, **après la prise en main**. Ce qui est extrait ne dépend que des robots de la
  ligne. Ceux des voisins restent secrets (on les apprend au tchat ou par ce qu'ils vendent).
- **Retirés** (D555) : les 12 gisements à ciel ouvert de la carte, la prospection par une flotte, la couche « Gisement » de la
  carte, la prospection de Charly (sa cartographie garde les points d'intérêt, D611), le rôle du drone d'exploration de CoyoTech
  (aucun pour l'instant : il n'est plus vendu, ceux en stock restent ; « Pas encore de mission pour ce drone »).
- **Chaque roche** donne 40 % d'exotique, puis les minerais de GISEMENTS §3, le reste en **déchets** (l'objet garde son nom
  `scories`, l'écran dit « Déchets ») ; pertes 5 %. Le minerai brut de la prise en main suit le mélange moyen du sous-sol
  (exotique 40 %, ferrite 4 %, cuprite 2,2 %, aluminium 1,2 %, charbon 1,4 %, titane 0,8 %, lithium 0,6 %, déchets 44,8 %).
  L'exotique se rachète **1,5 TX/kg chez soi** dès le premier jour ; les roches à 35 % de la valeur de ce qu'elles donnent.
- **L'argent**, 12e minerai (D286) : objet `argent`, Sellr 8 TX/kg ; RM06 en donne, sans platine. Image : à trouver.
- **Prise en main** (« nouvelle règle partout ») : les 150 kg raffinés donnent 60 kg de téidite et 67 kg de déchets ; les
  montants du scénario ne bougent pas (le minerai brut garde son prix) : elle reste jouable.

**D834 · 08/12/2026 · Le stock d'exotique des Métropoles** (codé ; applique D287) :
- Chaque Métropole a un stock de chaque exotique **étranger** (table `stocks_exotiques`, partagée par tous) : chaque vente
  l'augmente, il baisse de **5 % par heure** (`ecoulement_pct_h`). Cours = 7,5 × 10 t / (10 t + stock), jamais sous 1,5.
- Un lot est payé **kilo après kilo**, le stock montant à mesure : 100 kg sur un stock vide = 746 TX (et non 750), 10 t = 5,2 TX/kg.
  Deux ventes l'une après l'autre ou un seul lot : le même total.
- Concerne la vente par cargo à un acheteur d'une autre planète et la vente en escale ; la taxe du Parlement (D290) et le
  bonus de l'Effort de Guerre s'appliquent comme avant. L'exotique de sa propre planète ne compte pas (prix fixe).
- Le cours affiché (fiche des Métropoles, écran du saut) suit le stock.

**D835 · 08/12/2026 · Trois zones d'atterrissage pour les étrangers** (codé en partie ; applique D288) :
- Chaque Métropole a 3 zones des étrangers, à 120° l'une de l'autre, à **460 u (46 km)** d'elle : 30 min de jeu de vol au
  Buggy (D831). Le vendeur choisit la sienne au départ du saut (« Zone 1, 2, 3 » ou « Au hasard ») ; elle est gardée dans
  le saut et montrée au vendeur pendant le vol.
- **Pas encore** : les habitants ne voient ni l'alerte ni la zone (l'interception reste celle des bots, D599) ; l'approche dure
  toujours 30 min réelles (Q-K98).

**D836 · 08/12/2026 · Les commandes du lundi** (codé ; applique D289) :
- Chaque lundi à **11 h UTC** (midi à Paris en hiver, PROVISOIRE), chaque Métropole publie 3 commandes pour 7 jours, calculées par
  le moteur (toujours les mêmes pour une semaine, rien à tirer côté serveur) : 11 minerais (pas le charbon), au moins un rare,
  9 minerais différents par planète, jamais le même deux semaines de suite dans une Métropole.
- Quantité : 4 bases × 72 h × une ligne de 100 kg/h sur la roche la plus riche, arrondie à deux chiffres (argent 720 kg).
  Prix : 2 fois le rachat de Sellr, 3 fois pour un rare.
- **Livrer** : chez l'acheteur de la Métropole, nouvelle section « Commandes de la semaine » (barre d'avancement, « Livrer
  180 kg » en un clic avec ce qu'on a en stock) ; un cargo vient chercher, comme une vente (taxe, course, Quai) ; jamais plus que
  ce qui manque. Ce qui est livré est partagé (table `commandes_metropoles`) ; deux livraisons en même temps ne dépassent pas.
- **Canal Radio** : la publication du lundi, puis chaque commande de sa planète remplie à 80 % (une fois).
- **Pas encore** : livrer depuis une flotte en escale (les étrangers), Q-K99.

**D837 · 08/12/2026 · Les déchets : le Recycleur suit** (vérifié) : 3 lignes de 100 kg/h sur le sous-sol donnent ≈ 134 kg/h de
déchets ; le Recycleur en broie 500 kg/h dès le niveau 1 (+20 % par niveau), en automatique avec le bras chargeur depuis
l'Entrepôt. Sans lui, l'Entrepôt de 10 t serait plein en ≈ 3 jours. Rien à changer.

**D838 · 08/12/2026 · Changer l'entrée d'une ligne minière : valider, puis attendre** (codé ; demandé par Jonathan) :
- Dans le Centre minier, cliquer une autre source (sous-sol, gisement de volume, gisement rare) ne la change plus tout de
  suite : un cadre demande « Passer la ligne N sur … ? » et prévient du délai ; **Valider** ou **Annuler**.
- Après un changement, la ligne attend **2 h réelles (≈ 25 h 43 de jeu)** avant de pouvoir en changer encore (PROVISOIRE,
  Q-K100) : `delai_source_s` dans `donnees/production.toml`, l'heure de fin par ligne dans `foreuse.changements`. Les
  autres sources sont grisées et « Prochain changement dans … » s'affiche sous les boutons. Le moteur refuse un changement
  trop tôt (`source_trop_tot`). Reprendre la source déjà choisie ne lance pas d'attente ; chaque ligne a son propre délai.
- Le wiki du jeu porte désormais une illustration par ligne (bâtiments, objets, roches, robots, véhicules, équipements,
  exotiques, minerais des commandes), une bannière par grande section, et deux sections nouvelles : « Minerais exotiques »
  (D282, D287, D288) et « Commandes du lundi » (D289, D836). Consigne : le tenir à jour à chaque lot.

**D839 · 08/12/2026 · Les commandes du lundi passent par la Capitale** (codé ; Jonathan : « les commandes du lundi seront
plutôt dans la Capitale ») :
- Chaque lundi, la **Capitale** de chaque planète publie les commandes (et non plus chaque Métropole) : **3 commandes**,
  au moins un rare, jamais deux semaines de suite le même minerai. Pour garder le volume demandé à la planète, la quantité
  passe de 4 à **12 bases** × 72 h × 100 kg/h (argent : 2,2 t). Prix inchangés (2 × Sellr, 3 × pour un rare). PROVISOIRE (Q-K101).
- Nouveau bâtiment de la Capitale : **Bureau des commandes** (`/capitale/commandes`, famille Commerce) : barre commune,
  « Livrer » en un clic. La section a quitté la page de l'acheteur de la Métropole.
- Le cargo va à la Capitale (trajet et course de la Métropole la plus proche) ; une Capitale sabotée ne reçoit plus rien.
  Le Canal Radio renvoie vers le Bureau des commandes.

**D840 · 08/12/2026 · Bâtiments-Véhicule : la structure et ses composants** (codé ; description de Jonathan du 08/12) :
- Un véhicule est une **structure** d'un type défini (Maraudeur, Chasseur, Intercepteur, Bombardier, Porte-vaisseaux,
  Furtif, Stockeur, Ravitailleur, Logistique), avec les caractéristiques de sa classe. Ce n'est plus le type qui dit s'il
  roule ou vole : c'est le composant de propulsion installé. **Moteur** (objet Moteur M4) → terrestre ; **Propulseur**
  (l'ancienne Turbine, objet Moteur A8, l'ancien « Z8 ») → aérien. Un seul des deux par véhicule (refus
  `propulsion_montee`) ; sans l'un ou l'autre, le véhicule est incomplet.
- Noms : un Stockeur (Cargo) avec un Moteur est un **Camion**, avec un Propulseur un **X38**. Les autres types gardent
  leur nom + « terrestre » / « aérien » en attendant les noms de Jonathan.
- **La vitesse est celle du type** (une sur terre, une dans les airs), et non celle d'un composant. PROVISOIRE (Q-K102) :
  Buggy 92/92, Maraudeur 60/75, Chasseur 65/85, Furtif 60/80, Logistique 50/65, Cargo, Ravitailleur 45/60,
  Bombardier 45/60, Porte-vaisseaux 35/45 km/h.
- Composants **communs** : Navigation (objet CPU : IA de bord, Graham, Charly, Androïdes), Générateur (objet MW :
  Cellule d'énergie), Poste de combat (tourelle), **Radar** (il ne marche plus qu'avec son objet **Radar** dedans ;
  CoyoTech vend les deux, la ligue Support donne les deux).
- Le **Buggy** de la prise en main (un Intercepteur) **reste terrestre** : ses pièces deviennent Moteur + Moteur M4 ; les
  bases existantes sont mises à jour (Turbine → Moteur, Z8 → M4, niveau gardé). Textes de la prise en main revus.
- AstroCasse vend désormais les composants et leurs objets (Navigation, Générateur, Moteur, Propulseur, Poste de combat,
  IA de bord, Cellule d'énergie, Moteur M4, Moteur A8) : sans eux, une structure achetée nue ne pouvait jamais partir.
  PROVISOIRE (Q-K102) : les prix.
- **Pas encore** : les trois tourelles (UV fort contre le Zerg, aérienne, terrestre), les modules sur les véhicules.
- Le **wiki** est rangé comme Jonathan décrit le jeu : Bâtiments-Colonie (avec ce que chacun accueille, et les modules),
  Bâtiments-Véhicule, Composants de véhicule et leurs objets, puis objets, roches, mine, raffinerie, planètes (9 planètes,
  3 Métropoles et 1 Capitale chacune, exotique et son cours), commandes à la Capitale. Ce qui n'est pas codé y est marqué
  « pas encore dans le jeu ». Bâtiments-Capitale, Métropole, Superviseur, Forts, Ligue : Jonathan les décrira.

**D841 · 08/12/2026 · Les tourelles : armes et armures, le système de Warcraft 3** (codé ; Jonathan : « il faut qu'il n'y
ait que 2 catégories de tourelle (contre Sol / contre Air) et différents types de tourelle, Laser, UV, etc., sur le même
principe que Warcraft 3 Frozen Throne […] je veux exactement le même système ») :
- Chaque arme a un **type d'attaque** (les noms de la page : Normale, Perçante, Siège, Magique, Chaos, Sorts, Héros),
  chaque unité un **type d'armure** (Légère, Moyenne, Lourde, Fortifiée, Héros, Sans armure). Le tableau de la page dit la
  part des dégâts qui passe (`[combat.degats]`, ex. Perçante × Légère 200 %, Magique × Fortifiée 35 %, Chaos 100 %
  partout). Il remplace l'ancien tableau des genres (`[combat.multiplicateurs]`). Le blindage reste la formule de la
  page (0,06 × a / (1 + 0,06 × a) = b / (b + 100), 1 point d'armure = 6 de blindage). Une unité choisit d'autant plus
  une cible que son attaque y fait mal.
- **Deux catégories de tourelle** : contre Sol, contre Air (ce qu'elles peuvent viser). Un véhicule aérien armé se bat
  désormais (ruches, raids, interceptions), mais ne vise le sol qu'avec des tourelles contre Sol (Jonathan : « selon le
  type d'armes ils peuvent ou non attaquer les unités au sol »).
- **Familles** (PROVISOIRE, Q-K103) : Mitrailleuse (Normale), Laser (Perçante), Canon à obus (Siège, contre Sol
  seulement), UV (Magique), chacune Gen I à V, vendues par Defense Steel (Jonathan : « tout ») : 800 à 12 800 TX, rachat
  40 % ; puissance 30 à 90 (la règle d'avant). Objets `tourelle_{famille}_{sol|air}_{génération}`, tirés de
  `[tourelles]` (flottes.toml) à la lecture des données. Elles se montent dans le Poste de combat (plusieurs familles à la
  fois) ou se posent au Périmètre (qui garde maintenant l'objet de chaque tourelle).
- **Départ** : les tourelles de l'arrivée sont des **tourelles UV d'un vieux stock** (Gen 0, puissance 15 ; Jonathan :
  « afin de faire face à la première attaque de zerg »). Les bases existantes sont mises à jour : `tourelle_0` → vieux
  stock UV, les lasers Gen I à V de Defense Steel → Laser contre Sol de même génération (Entrepôt, stockages, soutes,
  Postes de combat, commandes en route, Périmètre).
- **Armures** : véhicules selon leur type (Jonathan : « selon le type ») : Légère pour Intercepteur (Buggy), Chasseur,
  Furtif ; Moyenne pour Bombardier, Stockeur, Ravitailleur, Logistique ; Lourde pour Maraudeur, Porte-vaisseaux.
  Fortifiée : les bâtiments (la base, les tourelles du Périmètre, la ruche). Héros : personne pour l'instant. Sans
  armure : les gardes d'Open Security à pied (plus tard les drones et l'équipage).
- **Essaim** (Jonathan : « ça dépend du type d'unité zerg » ; PROVISOIRE, Q-K103) : grouillant Légère / Normale ;
  cracheur Lourde / Perçante (il touche aussi ce qui vole) ; béhémoth Lourde / Siège ; ruche Fortifiée. Les puissances
  sont recalées pour garder les mêmes dégâts qu'avant contre un Buggy. Il faut maintenant des **obus** contre une ruche
  et pour raider une base (l'UV n'y fait que 35 %) ; l'UV, lui, fait le double sur les Cracheurs et les Béhémoths.
- Équilibre gardé (tests d'équilibre comparés avant / après) : vagues (part de la horde 0,7 au lieu de 0,6, tourelles du
  Périmètre sans blindage en plus de leur armure fortifiée, base 0,7), ruches (blindage 0,63), raids (base 0,985).
- Wiki : nouvelle section « Armes et armures » (tableau, familles, armure de chaque unité) ; l'armure du type sur la fiche
  d'un véhicule ; une seule photo pour toutes les tourelles en attendant une par famille.

**D842 · 08/12/2026 · Les unités de l'Essaim par classe** (codé ; description de Jonathan du 08/12) :
- Cinq classes, chacune une unité au sol et une qui vole, avec l'armure et la portée données par Jonathan : **Kamikaze**
  (sans armure, corps à corps), **Masse** (légère, corps à corps), **Artilleur** (légère, distance), **Assaut** (moyenne ;
  corps à corps au sol, distance dans les airs), **Tank** (lourde, corps à corps). Plus la ruche (fortifiée).
- **Noms** : Jonathan a repris ceux d'un autre jeu ; le Code ne peut pas les mettre dans Fondation. Gardés : Chancre,
  Vermine, Cafard, Cafard ailé (les siens, des mots ordinaires) ; les autres prennent les noms déjà dans le jeu et
  « ailé » pour ceux qui volent, sur son modèle « Cafard ailé » : Grouillant / Grouillant ailé (Masse), Cracheur /
  Cracheur ailé (Artilleur), Béhémoth / Béhémoth ailé (Tank). PROVISOIRE (Q-K104).
- **Portée** : au corps à corps, une unité ne frappe que ce qui est à sa hauteur (au sol si elle rampe, dans les airs si
  elle vole) ; à distance, le sol et les airs. Un **Kamikaze** explose en touchant sa cible (il tombe aussitôt).
- **Attaques** (PROVISOIRE, Q-K104 ; Jonathan n'en a pas donné) : Kamikaze Chaos (dégâts pleins partout), Masse et Tank
  Normale, Artilleur Perçante, Assaut Siège (il casse les bâtiments). Le Cracheur passe d'armure lourde à légère.
- Une couvée gagne ses unités avec ses niveaux (`des_niveau`) : niveau 1 Grouillants, Cracheurs ; niveau 2 Chancres,
  Béhémoths ; niveau 3 Cafards, Grouillants ailés, Vermine ; niveau 4 Cracheurs et Cafards ailés ; niveau 5 Béhémoth ailé.
- Le combat s'arrête quand plus personne ne peut atteindre personne ; une vague est repoussée quand la base tient et que
  plus rien de la horde ne peut l'atteindre (ce qui vole au corps à corps passe au-dessus d'elle). Équilibre des vagues
  gardé à peu près (tests d'équilibre comparés).
- Wiki : la table de l'Essaim (classe, sol / air, portée, armure, attaque, ce qu'elle vise, niveau d'apparition). Le replay
  ne dessine encore que le Grouillant, le Cracheur et le Béhémoth : les nouvelles unités prennent le dessin le plus proche.

**D843 · 08/12/2026 · Les noms des unités de l'Essaim** (codé ; Jonathan : « Ta proposition ») :
- Kamikaze : Chancre (sol) / Vermine (air) ; Masse : Grouillant / **Nuée** ; Artilleur : Cracheur / **Gargouille** (la
  gargouille « crache ») ; Assaut : Cafard / Cafard ailé ; Tank : Béhémoth / **Outre** (un énorme sac de chair qui flotte).
  Remplace les « ailé » provisoires de D842 (sauf Cafard ailé, le mot de Jonathan) ; les identifiants ne changent pas
  (gru_aile, cra_aile, beh_aile). Ferme la partie « noms » de Q-K104.
- Images provisoires (même jour) : photos d'insectes et d'arachnides de Wikimedia Commons dans le tableau de l'Essaim du
  wiki (sources dans IMAGES.md) ; les silhouettes du replay restent à produire.

**D844 · 08/12/2026 · Détection des étrangers : une chance, et des angles morts** (codé le 08/12 ; Jonathan : « pas d'alerte pour vendeur
étrangers, les seules alertes sont quand une flotte d'un joueur d'une autre planète arrive sur la nôtre et passe dans le champ
de détection des Superviseurs : il a un % de chance de se faire détecter et donc signaler ; la prime sur sa tête, c'est quand il
commet un délit comme attaquer une base de nos joueurs ; le vendeur étranger peut essayer de passer par les montagnes et
autres angles morts pour ne pas se faire détecter ») :
- **Aucune alerte aux habitants** à l'arrivée d'un vendeur étranger, ni zone révélée : retire ces deux points de Q-K98 (D835).
- Une flotte d'un joueur d'une autre planète qui **entre dans le rayon d'un Superviseur** a une **chance** d'être détectée ;
  détectée, elle est **signalée** (le sonar la montre, D826). Remplace le sonar « toujours vu dans le rayon » de D826.
- Les **montagnes et autres angles morts** du relief font baisser cette chance : le vendeur peut y faire passer sa route.
- La **prime** sur sa tête ne vient que d'un **délit** (attaquer une base de nos colons, nos infrastructures, nos flottes) :
  c'est déjà D673.
- **Codé** (avec D326, « le relief masque le radar », validé par Jonathan) :
  - Les angles morts sont ceux du banc validé : **ligne de vue** depuis l'antenne de chaque Superviseur (80 m), seules les
    **montagnes** coupent les ondes, sur 15 km derrière elles au plus ; une flotte aérienne vole à 3 000 m (plus haut au-dessus
    des sommets) et se cache moins qu'une flotte au sol. Précalculé pour chaque case de 1 km par `outils/couverture-radar.mjs`
    depuis le relief des Cartes (`donnees/radar_<planète>.bin`, Teide, Aliare, Celean) : au sol, 74 à 82 % des cases sont
    vues ; dans les airs, 85 à 93 %. À refaire si les cartes changent (D845).
  - **Chance** : chaque Superviseur en service qui a la flotte en vue tire **une fois** par passage, **50 %** (PROVISOIRE,
    Q-K105) ; le tirage est fixé par le raid (ou le départ du saut), il ne change pas d'une lecture à l'autre.
  - **Pillards** (raids) : le sonar (D826) ne montre que le pillard **repéré** et **en vue** d'un Superviseur en service ;
    l'interception d'un pillard caché est refusée (`pillard_cache`) ; celui qu'une de mes flottes poursuit déjà reste suivi.
    L'embuscade (D691) n'a pas besoin du sonar.
  - **Vendeurs** (sauts) : la route d'approche, de la zone choisie à la Métropole, décide s'ils sont repérés ; seule une flotte
    repérée qui donne l'alerte (exotique d'ailleurs, pas tout en Furtif, D284) risque l'interception par les bots (D599). La
    page Saut montre, pour la zone choisie, combien de Superviseurs ont la route de chaque Métropole en vue. Les Superviseurs
    sabotés ne sont pas connus à ce moment : tous comptent comme en service.
  - Réglage d'essai `REPERAGE_PCT` (jamais en prod) : 100 = toujours repéré, 0 = jamais.
  - Pas encore : la forêt dense qui camoufle (D327, cartes à retoucher), la flotte radar de la ligue Support, tempêtes,
    nuages et feux (D328, D329), le bonus des radars des chantiers (D651) sur cette chance.

**D845 · 08/12/2026 · En attente côté Cartes** (Jonathan) : les **lignes planétaires** (D222) sont en cours de retravail ; les
**cartes** des six autres planètes (D275) et d'Ysmar (D227) seront peut-être refaites : on ne les branche pas pour l'instant.

**D846 · 08/12/2026 · Tous les bâtiments ont l'armure Fortifiée** (Jonathan : « oui, tous les bâtiments ont une armure
fortifiée ») : confirme D841 (base, ruches) et l'étend aux structures d'État (Superviseurs, forts, Métropoles, Capitale) le
jour où elles combattront.

**D847 · 08/12/2026 · Plusieurs Essaims par planète ; la colonisation, seule mauvaise fin** (Jonathan : « je valide pour
plusieurs essaims par planète, et colonisation seule bad end dans laquelle le joueur ne peut plus jouer et a perdu ») :
- Une planète peut porter **plusieurs Essaims**, qui peuvent être ennemis entre eux.
- Si l'Essaim **colonise toute la planète**, c'est la **seule mauvaise fin** : les joueurs de cette planète **ne peuvent plus
  jouer et ont perdu**.
- **À coder.**

**D848 · 08/12/2026 · Les fronts de l'Essaim, ravitaillés par la Capitale et les joueurs** (Jonathan : « oui il faut créer les
fronts et le ravitaillement par la Capitale et les joueurs » ; valide la proposition « Front de l'Essaim » du 07/12, maquette
en 4 planches) : des fronts tenus contre l'Essaim, que la Capitale et les colons ravitaillent. **À coder**, d'après la maquette.

**D849 · 08/12/2026 · Vues Galaxie et Espace validées** (Jonathan : « vue galaxie et espace validées ; vue lieu on y
travaille ») : D710 et D726 à D729 ne sont plus « à valider ». La vue Lieu est en cours de travail (pas de code de ce côté
pour l'instant).

**D850 · 08/12/2026 · La chance de repérage dépend du niveau des Superviseurs** (Jonathan : « la chance d'être repéré
dépend du niveau des superviseurs, et ce niveau se monte depuis les projets de la Capitale ; on peut lui attribuer 50 %
pour l'instant mais en pratique ce sera d'abord 15 % ») : la chance de D844 est celle d'un Superviseur de **niveau 1 :
15 %** ; des **projets de la Capitale** montent le niveau des Superviseurs de la planète, et la chance avec lui. Pour
l'instant le jeu garde **50 %** (réglage `reperage_pct`) tant que les niveaux n'existent pas. À coder : niveaux des
Superviseurs, projets de la Capitale qui les montent, chance par niveau (Q-K105). Rien n'est codé.

**D851 · 08/12/2026 · Chaque vaisseau détecte autour de lui ; flottes qui se croisent** (Jonathan : « chaque vaisseau a
un rayon de détection, même minime ; s'il croise une flotte ennemie et la détecte, donc que le joueur la voit, il doit
pouvoir tenter une action d'attaque, donc d'interception » ; « si un ennemi a une flotte qui avance plus vite que celle du
joueur, qu'il vient de droite à gauche et que le joueur vient de gauche à droite, ils se croiseront et le joueur pourra
l'attaquer / l'intercepter ») :
- En plus des Superviseurs, **chaque vaisseau a un petit rayon de détection**. Une flotte ennemie (pillard, vendeur
  étranger) qui y passe est **vue par le joueur**, même sans avoir été repérée par un Superviseur ;
- vue, elle peut être **interceptée** comme un raid repéré (D688) ;
- **les trajets qui se croisent comptent** : deux flottes qui avancent l'une vers l'autre se rencontrent même si l'ennemie
  va plus vite ; la rencontre se calcule sur leurs deux trajets, pas seulement aux positions d'arrêt.
- À chiffrer : le rayon par type de vaisseau (le radar de bord D692 l'agrandit-il ?), la chance de détection dans ce
  rayon (Q-K105).
- **Codé le 08/12** (« oui la détection ») : chaque type a son `detection_u` (Cargo, Ravitailleur 1,5 km ; Buggy,
  Bombardier, Logistique 2 km ; Maraudeur, Chasseur 2,5 km ; Porte-vaisseaux 3 km ; Furtif 3,5 km) ; la flotte voit au
  rayon de son meilleur vaisseau, × 2 avec un radar de bord qui marche. Le moteur (`raids::vu_par_mes_flottes`) suit le
  pillard et chacune de mes flottes depuis le départ du raid, assez finement pour que deux flottes qui se croisent se
  voient même si le pillard va bien plus vite ; dans le rayon, il est vu **sans tirage** ; vu une fois, il reste suivi.
  Le serveur le met alors dans les menaces (champ `vu_par` : la flotte qui l'a vu), même hors du sonar et pendant un
  Blackout, et accepte l'interception. La fiche du pillard dit « {Flotte} l'a vu passer ». Pas encore : les vendeurs
  étrangers ne sont toujours interceptables que par les bots (Q-K98). Chiffres : Q-K107.

**D852 · 08/12/2026 · Arrivée d'hyperespace au hasard ; repéré seulement en mouvement** (Jonathan : « quand une personne
part en hyperespace, donc dans la vue spatiale, puis rentre dans une planète alliée ou ennemie, en vue surface, son
positionnement sur la map d'arrivée est aléatoire ; un superviseur ennemi ne pourra le repérer que quand il sera en
mouvement, selon son % de chance ») :
- Après un saut, la flotte **arrive à un point tiré au hasard** sur la carte de la planète (sur la terre ferme) ; le
  joueur ne choisit plus sa zone d'arrivée (change D835, les trois zones des étrangers) ;
- à l'arrivée elle n'est pas vue ; un Superviseur ennemi ne peut la repérer **que pendant qu'elle se déplace**, avec la
  chance de D844 / D850 ; le joueur peut donc choisir sa route par les montagnes et les angles morts (D326).
- Ce que le jeu faisait (D844) : le vendeur choisissait une des trois zones et le repérage ne se jouait que sur la route
  de la zone à la Métropole.
- **Codé le 08/12** : plus de zones des étrangers ni de choix à la page Saut ; la flotte se pose à un point tiré au
  hasard sur la terre ferme de la planète (`flottes::point_d_arrivee`, toujours le même pour un même départ), puis vole
  jusqu'à la Métropole pendant l'approche (toujours 30 min) ; seul ce vol peut être repéré. Pas encore : la flotte ne se
  pilote pas elle-même sur l'autre planète (elle vole droit vers la Métropole) : pour choisir sa route par les angles
  morts, il faudra que la flotte vive sur la carte de l'autre planète.

**D853 · 08/12/2026 · La cuve : l'eau qui éteint les feux** (codé ; Jonathan : « il faudra coder les cuves aussi »,
« fais la cuve maintenant » ; Gameplay D332 à D334, change D827) :
- **Cuve** (`veh_cuve`, AstroCasse 800 TX) : un module de véhicule qui ne se pose que sur un **Stockeur (Cargo), un
  Ravitailleur ou un Logistique** (nouveau champ `sur` des équipements ; ailleurs, refus `module_incompatible`). Elle
  contient **800 L** d'eau, plus avec ses niveaux comme tout stockage.
- **Remplir** : une flotte arrêtée dans une Métropole de sa planète remplit **gratuitement** toutes ses cuves **dès qu'un
  feu brûle sur la planète** (plus seulement pendant une Tempête solaire) ; sans feu, refus `aucun_feu` ; sans cuve,
  `pas_de_cuve`. L'eau ne va plus dans la soute (fin de D827 sur ce point).
- **Éteindre** : une cuve pleine = **un largage** (D334). En vol, la flotte doit être **au-dessus du feu** (« Survoler le
  feu », puis « Larguer l'eau ») ; au sol, **arrêtée à son bord** (« Aller au bord », puis « Arroser depuis le bord »).
  Le largage éteint, pour toute la planète, les feux **à moins de 2 km** du feu visé (D333), et **mouille la forêt** : un
  feu qui devait s'y allumer dans les 5 h ne s'allume pas. Le reste du feu brûle et avance. Plusieurs véhicules à cuve =
  plusieurs largages, puis retour à une Métropole. Tous les feux (sorte « incendie ») s'éteignent ainsi, plus seulement
  ceux de la Tempête solaire.
- **Brasiers** : un largage n'éteint plus le brasier entier (D827) mais le feu visé ; le brasier cesse d'abîmer son
  Superviseur quand son **dernier feu**, celui qui le touche, est éteint. Les feux éteints sont gardés feu par feu (même
  table `feux_eteints` ; les brasiers éteints entiers avant D853 le restent).
- **Charge des véhicules** (correction trouvée en codant la cuve) : un Moteur M4 ou A8 soulève 3 000 kg ; un Stockeur
  (3 000 kg) ou un Ravitailleur (2 600 kg) complet dépassait déjà ce poids et **ne partait jamais**, même le Ravitailleur
  offert par la ligue. Désormais la **structure porte son propre poids** : la propulsion soulève le reste (composants, leur
  contenu, la soute). La page Flotte affiche la « Charge » au lieu de la « Masse ». PROVISOIRE (Q-K102).
- Wiki : la cuve (Bâtiments-Véhicule, Composants), la charge ; vignette libre (Commons, `IMAGES.md`).
- Chiffres provisoires (Q-K106) : contenance 800 L, prix 800 TX, 0,5 MW, forêt mouillée 5 h.
- Vérifié : tests du moteur (la cuve se pose sur les trois structures seulement et le véhicule part plein ; remplir sans
  feu, sans cuve, cuves pleines ; largage au sol depuis le bord, en vol au-dessus seulement ; 2 km et pas tout le
  brasier ; une cuve = un largage ; le Superviseur sauvé quand le dernier feu est éteint), serveur, clippy, svelte-check.

**D854 · 08/12/2026 · Durées des améliorations : la table de Jonathan ; le Chantier accélère** (codé ; Jonathan : « pour
le up je propose ça » ; « le chantier 1 % de vitesse par niveau, chantier niveau 10 = 10 % » ; formule
T_final = T_base / (1 + C × b)) :
- Après chaque amélioration d'un bâtiment, l'attente avant la suivante suit la table de Jonathan (temps réel) : niveau 1
  : 1 min 30 · 2 : 13 min 36 · 3 : 20 min 24 · 4 : 3 h 52 · 5 : 4 h 50 · 6 : 5 h 48 · 7 : 10 h 59 min 45 · 8 : 12 h 33 min
  59 · 9 : 14 h 08 min 14 · 10 : 15 h 42 min 29 · 11 : 1 j 10 h 39 · puis 3 h 09 de plus par niveau jusqu'au 31 (4 j 1 h 39).
  Remplace la courbe 1 min × 1,16^(n−1) de la BIBLE §5.4.1.
- **Le Chantier** : attente ÷ (1 + niveau × 0,01) ; niveau 10 = 10 % plus vite. Remplace −1 % par niveau plafonné à
  −50 %. La remise en TX du Chantier (D572) ne change pas.
- PROVISOIRE (Q-K107) : niveaux 32 à 50 (la table s'arrête au 31 ; le jeu continue de 3 h 09 par niveau, 6 j 13 h 30
  au 50) ; le multiplicateur de chaque bâtiment (colonne « Recharge » : 0,8 à 1,5) est gardé par-dessus la table.
- Wiki à jour ; tests : la table, le Chantier niveau 10 (90 s → 82 s), la prise en main (1 min 30 au lieu de 1 min).

**D855 · 08/12/2026 · Places de bâtiments ; Fonderie, Recycleur et bâtiments de ligue en kit** (codé ; Jonathan : « le
nombre d'emplacements de Bâtiments-Colonie est limité par le niveau du bâtiment Commandement (12 places) ; la plupart
des bâtiments sont préinstallés et comptent dans ce chiffre. Fonderie et Recycleur sont des bâtiments qu'on obtient à la
Capitale : un item qu'on achète ou fait livrer, il arrive dans l'Entrepôt, et de l'Entrepôt, quand on clique sur l'item,
on peut l'installer. On peut désinstaller des bâtiments, mais il faut les mettre au niveau 0 ; les préinstallés ne se
désinstallent pas » ; « 12 dès le départ, plus ensuite » ; « Façonneuse et Fusionneur s'installent aussi, ce sont des
bâtiments de ligue comme le lance-missile » ; tutoriel du Recycleur : « tu peux le retirer, il va falloir profondément
revoir le tuto ») :
- **Places** : 12 au départ, puis une de plus tous les 10 niveaux du Commandement (17 au niveau 50). Le Commandement ne
  rétrograde pas sous les places prises.
- **Préinstallés** (9, comptent dans les places, ne se désinstallent pas) : Commandement, Centrale, Entrepôt, Quai,
  Spatioport, Centre minier (Foreuse), Raffinerie, Chantier, Périmètre.
- **En kit** : Fonderie (4 000 TX) et Recycleur (2 500 TX) à l'**Office des bâtiments** de la Capitale ; Façonneuse
  (5 000 TX) et Fusionneur (6 000 TX), bâtiments de ligue, réservés aux **Workers** (catalogue de ligue, D666). Le kit
  arrive par cargo à l'Entrepôt (un Quai, comme tout achat, D553) ; sa fiche a « Installer » tant qu'il reste une place.
  Avec 12 places, on installe trois des quatre kits avant le niveau 10 du Commandement.
- **Désinstaller** : depuis la fiche de travaux du bâtiment, au niveau 0 et vide (stock, charge, modules) ; le kit
  revient à l'Entrepôt et la place se libère.
- **La Tour de drones** ne prend pas de place et reste comme avant, en attendant que Jonathan lui trouve un rôle.
- **Prise en main** : les étapes du Recycleur (44 à 46) sont retirées ; après le premier raffinage, le jeu libre
  commence. Le chapitre « Les déchets » quitte le guide. Le reste du tutoriel sera revu plus tard.
- **Bases existantes** (version d'état 10) : un bâtiment en kit reste installé s'il était déjà ouvert (Fonderie,
  Façonneuse, Fusionneur en fin de prise en main ; Recycleur dès l'ancienne étape 44) ou s'il avait un niveau ; une base
  arrêtée aux étapes 44 à 46 passe au jeu libre. Une base d'avant peut avoir 13 bâtiments pour 12 places : elle garde
  tout, mais n'installe plus rien avant d'avoir la place.
- PROVISOIRE (Q-K108) : le rythme des places, les prix et le poids des kits (500 kg), la ligue des deux bâtiments de
  ligue, l'achat seulement livré (pas encore d'achat sur place à la Capitale).
- Wiki : places, colonne « Mise en place ». Tests : installer, plus de place, préinstallé, niveau 0, place du
  Commandement niveau 10, kit réservé aux Workers, migration ; parcours de prise en main.

**D856 · 08/12/2026 · Améliorations : les niveaux 4 et 5 adoucis** (codé ; Jonathan : « oui, adoucis », après l'avis de
Code sur la table de D854) : le passage du niveau 3 au niveau 4 multipliait l'attente par 11 (20 min 24 → 3 h 52).
L'attente après l'amélioration vers le niveau 4 passe à **1 h 30**, celle vers le niveau 5 à **3 h** ; le reste de la
table ne change pas (5 h 48 au niveau 6). Chaque niveau suivant arrive 4 h 12 plus tôt. Wiki et test des repères à jour.

**D857 · 09/12/2026 · La maquette V5 de la Métropole et de la Capitale dans le jeu** (codé ; brief
`docs/BRIEF-V5-METROPOLE-CAPITALE.md`, D738 à D751, maquette `maquettes/audit-ui/v5-ville/`, 1366 × 768). Sur le site de
test seulement ; **rien en production** sans le go de Jonathan sur le résultat.
- **Barre du haut** : date « Automne, J32 · 08:04 » (sans nom de planète) ; « Minerai » = tout l'Entrepôt en kg, lien vers
  l'Entrepôt ; l'icône **smartphone** remplace les Extensions (téléphone 300 × 600 : accueil, Playlist ; Journal ouvre le
  Canal radio ; Tiki Bar ; Bloc-note, Messages, Calculs, AG, Réglages « à venir »). La barre du bas mobile ne change pas.
- **Métropole** : les enseignes en cartes par quartier (Annuaire, remplace Quartiers), une page par enseigne avec sa
  marque (polices @fontsource, logos), paniers par enseigne dans le visiophone, « Vendre ton Entrepôt chez Sellr », annonce
  au Comptoir, Tiki Bar, Avis de recherche, Centre de Recyclage (déchets seulement). Pendant la prise en main, l'ancienne
  rue reste.
- **Gen I seulement** (D741) : les lignes d'achat des robots, pompes, chaudières et turbines Gen II sont retirées
  (`metropole.toml`, la revente reste) ; les tourelles ne s'achètent qu'en Gen I (`armes.rs`).
- **Tiki Bar** (D741, D742) : ouvert de 20 h à 2 h du matin, heure réelle ; le serveur refuse d'offrir hors de ces heures
  (`tiki_ferme`). Badges 50 / 80 / 120 / 200 TX (D751 ; le Badge rose passe de son ancien prix à 50).
  `TIKI_TOUJOURS_OUVERT=1` ouvre le bar pour les essais, jamais en production.
- **Capitale** : neuf institutions en cartes (dont l'Office des bâtiments, 3e rangée), barre des institutions, encadré
  « Ton solde », comptes à rebours (vote, commande du jour).
- **Commande du jour** (D750) : les commandes de la Capitale durent un **jour réel** (`periode_s = 86400`) au lieu d'une
  semaine ; 3 minerais, quantité de 24 h de production (12 bases × 24 h × 100 kg/h). Textes du journal et de la compagnie
  sans « lundi ». Remplace en partie Q-K99 et Q-K101.
- Wiki : section « Commande du jour » réécrite, section « Métropole et Capitale (V5) » (barre, smartphone, Gen I,
  Recyclage, Tiki Bar et ses heures, rang).
- PROVISOIRE (Q-K109, Q-K110) : voir les questions. Tests : moteur 421, serveur 74 + 27 parcours, svelte-check 0/0.

**D858 · 09/12/2026 · Maquette V5 : ce qui restait** (codé ; suite de D857, audit complet de la maquette face au jeu).
- **Commande du jour livrée en entier** (D750, D751) : l'action `livrer_commande_du_jour` envoie tous les minerais de
  la commande dans un seul cargo ; il faut tout avoir. Le **premier colon** qui la livre la remporte : elle est fermée
  pour toute la planète jusqu'à la suivante (le serveur garde la barre commune ; une course entre deux colons est
  tranchée par la base de données). L'ancienne livraison par morceaux (`livrer_commande`) disparaît ; le Canal Radio
  annonce une fois la commande remportée (`annonce_pct` retiré).
- **Prime Support** (D750, D751) : la loi du Parlement paie désormais **150 TX par interception** (options 0 / 150) au
  colon qui intercepte un pillard **en série** : 3 vols ou plus sans être arrêté, soit 3 primes en attente sur sa
  tête ; payée par le Trésor de la planète de l'intercepteur, dans la limite de la caisse. L'ancienne prime à l'heure
  de couverture (D804) n'existe plus (le champ `prime_support_h` reste pour relire les bases d'avant).
- **Centre de Recyclage** (D750) : il n'enlève que les déchets (`recyclage.toml`, `enleve = ["scories"]`) ; la
  ferraille se vend chez Sellr. Le contrôleur de la Capitale compte toujours la ferraille gardée à la base.
- **Agency ne reprend rien** (D750) : plus de revente des pompes, chaudières et turbines ; l'occasion se cède au
  Centre de Recyclage.
- **Arrondi au TX inférieur** (D750) pour ce que le joueur paie : Repair et l'enlèvement des déchets (serveur et
  client). Le tutoriel laisse donc 1 TX après la réparation (82,88 TX).
- **Images** : s_laser2 (tourelles laser) et s_sup_vers (chantier contre les vers), retrouvées dans le dossier de
  téléchargement de la maquette ; s_laser retiré du jeu.
- **Retouches du client** d'après `ville.js` : lot de Sellr dans le visiophone (« Ton lot pour… », « Vider le lot »),
  « N articles » sous le panier, élisions (« d'Agency »), comptes à rebours en « 1 j 23 h » / « 3 jours » (Open
  Security, LePlein, contrat de Sellr), tutoiement partout dans la Chambre, « (proposition) » et « (version longue) »
  retirés, « embarque 1 véhicule », « à venir » sur la Capitale, « Il te manque N TX » au Comptoir, titres de la barre
  des enseignes (fermé, panier en cours), bandeau de Sellr à 3 décimales, cadeaux du Tiki Bar visibles sans voisin,
  smartphone sans mention « à venir » sous les icônes (elle reste en info-bulle).
- **Pas changé, à trancher par Jonathan** (Q-K109) : le bonus de victoire de l'Effort de guerre (extraction +10 %,
  exotique +8 %, D800) est toujours appliqué et affiché après une victoire, alors que D749 dit que la saison rapporte
  des crédits d'ordres de manœuvre et des allocations à la Capitale (rien n'est défini) ; le rang (Chambre « Rang 25 »,
  accès à la Capitale) ; Repair « selon le niveau de ta base » (Q-D750-3) ; 9 cartes à la Capitale avec l'Office des
  bâtiments ; « Contrebandiers recherchés » reste vide (la maquette montre aussi la liste vide : aucune règle ne rend un
  contrebandier recherché).
- **Téléphone** (moins de 900 px) : les pages V5 ne gardent plus la place du visiophone ni la marge de la colonne des vues (l'en-tête de la Métropole était écrasé à 0 px) ; logo de l'enseigne à moitié taille et panier dessous ; les minerais de la commande du jour sur deux rangées ; tableaux de rachat, registre des décrets et classements qui défilent dans leur cadre.
- Tests : moteur 421, serveur 74 + 27 parcours (commande remportée par le premier, refus du second ; Prime Support payée par le Trésor à l'interception d'un pillard en série), svelte-check 0/0.

**D859 · 09/12/2026 · Réponses de Jonathan sur la V5** (codé).
- **Effort de guerre** : le bonus de victoire (extraction +10 %, exotique +8 %, D800) est **retiré**, l'idée est gardée :
  `capitale.toml` met les deux à 0 ; le mécanisme reste. À 0, ni le registre des décrets ni la page Effort n'annoncent
  de bonus ; le journal dit seulement « Ta planète a gagné la semaine N ».
- **Le rang** (Chambre « Rang 25 ») monte en avançant dans l'histoire, qui n'est pas encore écrite : rien à coder.
- **Repair selon le niveau de la base** : plus la base est grosse (somme des niveaux de ses bâtiments), plus ça coûte
  et plus ça dure. Au-delà de 10 niveaux offerts, +1 % par niveau sur le prix du point (1,12 TX) et sur la durée des
  travaux (36 s par point : 100 points = 1 h pour une petite base ; 2 h et 2,24 TX le point au niveau 110). Les travaux
  s'ajoutent au trajet du cargo, jamais pendant la prise en main. Page de Repair : prix du point, durée et niveau de la
  base. PROVISOIRE (Q-K111), « c'est toi qui gères l'équilibrage ».
- **Cartes de la Capitale** (laissé au Code) : quatre par rangée comme la maquette ; une carte seule sur la dernière
  rangée (l'Office des bâtiments, 9e) la prend en bandeau, image à gauche.
- **Commande du jour** : jour réel (24 h), comme codé en D858.
- **Sprites du Superviseur et du Fort** : pas encore conformes, Jonathan explore d'autres pistes.

**D860 · 09/12/2026 · Idée de Jonathan : abonnements aux réseaux payés à la consommation** (à coder après les bastions).
La Régie des réseaux (électricité, eau, gaz de ville, D697) ne vend plus un forfait à la semaine :
- le colon paie la **création** de l'abonnement, son **renouvellement**, et sa **consommation quotidienne** ;
- pour ne pas flouer la Capitale, il **paie d'avance le maximum** qu'il peut consommer en un jour ; le lendemain, le
  **trop-perçu** est déduit de sa nouvelle facture ;
- des **taxes** s'appliquent sur la consommation ;
- deux voies (confort contre marge) : ne rien gérer et payer (beaucoup plus cher, tranquille), ou produire soi-même
  (régler sans cesse la Centrale à mesure que l'infrastructure monte, et la ravitailler).
Questions de détail : Q-K112.

**D861 · 09/12/2026 · Les bastions du front de l'Essaim, lot 1** (codé ; D848, maquette « Front de l'Essaim »).
- **Sur la carte** : les bastions viennent des cartes (`outils/bastions.mjs` lit `bastions.json` de l'outil de cartes et
  écrit un bloc `[[bastion]]` dans `carte*.toml`, à relancer quand une carte est refaite). Teide en a 31 (15 tiennent une
  couvée, 4 font face au grand nid, 12 de repli), Aliare 32, Celean 33. Noms provisoires (Halden, Ferro, Corne…).
- **Le serveur tient l'état des bastions** de chaque planète (table `bastions`, comme les couvées, D682) : dépôt de
  2 t de munitions, 1 t de carburant, 400 plaques ; il consomme 200 kg / h et 100 kg / h, l'Intendance de la Capitale en
  apporte la moitié d'elle-même (un bastion plein tient 20 h sans les colons). Ravitaillé (moyenne munitions et
  carburant) au-dessus de 25 %, un bastion actif **use sa couvée** de 2 points de force par heure (sur 100) ; à 0, la
  couvée meurt et repousse. **À sec**, il perd 3 % d'état par heure ; les plaques le réparent ; à 0 %, l'Essaim le
  **prend** (nouvelle de PNN) ; 400 plaques le relèvent à 50 %. Un **repli** reste en réserve tant que les actifs qu'il
  couvre tiennent. Au départ du serveur, chaque bastion est plein à 60 %.
- **Livrer, deux voies** (planche Livrer) : soi-même jusqu'au bastion (la marge : 90 TX par tonne, 0,5 TX par plaque,
  payés par le Trésor dans la limite de sa caisse, +6 de civisme par tonne), ou au Superviseur le plus proche (le
  confort : taxe de 15 % sur la prime, deux tiers du civisme, et le convoi de l'Intendance part toutes les 10 min à
  400 u / h). Seul ce qui tient dans le dépôt est livré ; le reste reste en soute. Le civisme compte avec celui des
  chantiers (classements). Les **munitions** sont un nouvel objet en vrac, vendu par Defense Steel (0,6 TX le kg).
- **Écrans** : couche « Front » sur la carte (anneau vert, orange, rouge, gris ; petite tour) ; fiche avec l'état, «
  Ouvrir le bastion » et « Livrer » ; page du bastion (Entrée → le bastion → Sortie, colons des dernières 24 h, convois
  en route) ; fenêtre Livrer (que livrer, pris dans l'Entrepôt si la flotte est à la base ; puis les deux voies) ; Canal
  Radio (livraison, prime) ; Wiki.
- **Pas encore** : le mucus qui avance et recule, les emplacements exposés, les offensives, les commandes et réserves
  d'Alliance, les tourelles du bastion, le budget de la Capitale, le sabotage, le front sur 3 jours. Tous les chiffres
  sont PROVISOIRES (Q-K113).

**D862 · 09/12/2026 · Jonathan corrige le front (après D861)** (codé le 09/12, voir plus bas).
- **Équilibre** : une couvée est **légèrement plus forte** qu'un bastion seul ; c'est avec l'aide des joueurs qu'il la
  vaut, voire l'emporte.
- Les bastions **consomment énormément** ; c'est la **Capitale** qui produit et fournit ces ressources.
- **Chute** : le sabotage des infrastructures (les Superviseurs, par des joueurs d'autres planètes : plus de
  ravitaillement) ou leurs attaques directes sur le bastion peuvent le faire tomber.
- Un bastion tombé n'est **pas retiré** de la carte : il est **infecté**. Il resert une fois **nettoyé** et la chaîne de
  ravitaillement remise en place.
- Un bastion de **repli** ne s'active que lorsqu'un bastion du front **s'apprête à tomber** (et non une fois tombé).
- **Missions à la Capitale** : « ravitailler tel bastion » ; la récompense vaut **la moitié de la valeur** des
  ressources livrées.
- **Depuis un Superviseur** : on peut envoyer, mais on paie un **coût d'acheminement**.
- **Munitions des tourelles** : désormais toutes les tourelles consomment des munitions selon leur type ; les munitions
  sont **fabriquées par les Workers**.
- **Vue Composant du bastion**, comme celle des véhicules : son stockage, son commandement, son générateur, etc.
- **Anneau d'état** sur la carte : oui, mais en vue « P44 » (à préciser : Q-K114).

Codé le 09/12 (Jonathan : « code tout ce que je t'ai dit, je te ferai des retours ensuite »). Choix PROVISOIRES (Q-K114),
chiffres dans `donnees/front.toml` :
- **Force** : la couvée ôte 2,5 % d'état par heure au bastion (× sa santé : une couvée blessée par les flottes presse
  moins) ; ravitaillé au-dessus de 25 %, il en regagne 2 en posant ses plaques. Seul, il perd 0,5 %/h. Rempli par les
  colons au-dessus de 75 %, il gagne 1 %/h de plus et use la couvée (0,02 de santé par heure), mais tire 50 % de plus,
  que la Capitale ne fournit pas.
- **Capitale** : dépôt 4 t de munitions, 2 t de carburant ; il consomme 400 kg/h et 200 kg/h ; la Capitale en fournit
  100 % tant que la chaîne tient. La chaîne = la Capitale et le Superviseur le plus proche du bastion, tous deux en service
  (un Superviseur ou la Capitale à 0 % la coupe). Coupée, il puise tout dans son dépôt : à sec en 6 h, tombé en un jour.
- **Attaque directe** : une flotte d'une autre planète en escale part attaquer un bastion comme un Superviseur
  (`POST /api/saboter` avec `cible = bastion:N`) ; un coup ne lui ôte que la moitié des points (`solidite`), PNN l'annonce.
- **Infecté** : à 0 % il reste sur la carte (couleur violette). Nettoyage : une flotte armée d'au moins 60 de puissance
  (actions `nettoyer_bastion` sur place, `aller_nettoyer` sinon) ; chaque véhicule y perd 20 points, le colon gagne +20 de
  civisme. Nettoyé, 400 plaques le rebâtissent ; il repart à 50 %, rempli comme au départ, dès que la chaîne est remise.
- **Repli** : en service dès qu'un actif qu'il couvre passe sous 20 % (ou est tombé).
- **Missions** : la page de la Capitale liste les bastions en service sous 75 % de ravitaillement, les plus abîmés
  d'abord, avec Livrer. La prime du Trésor = 50 % de la valeur des ressources (prix de la Métropole : munitions 0,6, carburant
  0,3, plaque 6 TX), pour toute livraison.
- **Acheminement** : déposer au Superviseur coûte 30 TX par tonne et par 1000 u de route jusqu'au bastion (au lieu de la
  taxe de 15 % sur la prime) ; le civisme n'est plus réduit.
- **Munitions des tourelles** : chaque famille a les siennes (balles de mitrailleuse, cellules laser, obus, cartouches UV) ;
  une tourelle en tire 10 kg par combat, de l'Entrepôt (Périmètre) ou de la soute de sa flotte (véhicule) ; sans, elle ne
  tire pas (à moitié, elle tire à moitié). Les Workers les fabriquent à la Façonneuse (recettes réservées à la ligue,
  munitions des bastions comprises) ; Defense Steel en vend aussi, plus cher (1,5 TX/kg). Le vieux stock arrive avec
  300 kg de cartouches UV. Ne sont pas encore décomptées : les munitions des flottes qui défendent une base raidée et des
  renforts.
- **Vue Composant** : la page du bastion montre ses composants (Stockage, Commandement, Générateur, Batterie de tourelles,
  Murs) ; leur état suit son dépôt, la chaîne et ses murs.
- **Anneau** : Jonathan précise le 09/12 que « P44 » veut dire le zoom K42. Comme sur la planche 1 de la maquette : autour de
  chaque couvée tenue par un bastion actif, un cercle en pointillés qui passe par le bastion, de la couleur de son état
  (vert, orange, rouge, violet infecté, gris nettoyé), au trait plus haché quand il flanche ; visible seulement en K42,
  avec la couche Front.

**D863 · 09/12/2026 · Les réseaux payés à la consommation (D860)** (codé ; Jonathan : « passe aux réseaux à la consommation »).
La Régie des réseaux ne vend plus un forfait à la semaine. Choix PROVISOIRES (Q-K112), chiffres dans
`donnees/capitale.toml` (`[regles_reseaux]`, `[[reseau]]`) :
- **Création** : un jour de consommation maximale, hors taxe. **Renouvellement** d'une semaine : la moitié de la création,
  à payer avant la fin (sinon le réseau se coupe et il faut le recréer).
- **Consommation** : chaque jour (à l'heure de l'abonnement), le colon avance le plus que sa base peut tirer en 24 h,
  taxe comprise : 20 MW d'électricité ; 20 m³/h d'eau par ligne de la Centrale ; le gaz de toutes ses chaudières à
  pleine charge. Le lendemain, ce qui a été réellement tiré se paie sur cette avance (le courant dont la base a besoin
  dans la limite des 20 MW, l'eau qui passe avant celle des pompes, le gaz brûlé) ; le **trop-perçu** est déduit de la
  nouvelle avance. Sans de quoi payer l'avance, le réseau est **coupé**. À la fin de l'abonnement, le trop-perçu est rendu.
- **Tarifs** : 0,4 TX le MWh (le produire au charbon coûte environ 0,22 TX), 0,04 TX le m³, 0,15 TX le kg de gaz ;
  **taxe** de 20 % sur la consommation, comme sur les ventes.
- La facture paraît dans le Canal Radio ; la page de la Régie montre le tarif, l'avance d'une journée, la consommation
  depuis la dernière facture, le trop-perçu attendu et l'heure de la prochaine facture.
- Les abonnements déjà payés au forfait courent jusqu'à leur fin sans facture de consommation.
- **Pas de résiliation** avant la fin de la semaine (Jonathan, 09/12 : « Non, pas besoin ») : on laisse l'abonnement finir.

**D864 · 09/12/2026 · Les usines de la Capitale et l'acheminement de Superviseur en Superviseur** (codé ; Jonathan, 09/12 :
« il faut que l'électricité, l'eau, le gaz soient produits par un bâtiment de la Capitale […] elle envoie son stock par
l'intermédiaire des Superviseurs »). Choix PROVISOIRES (Q-K115), chiffres dans `donnees/capitale.toml` (`[[usine]]`) et
`donnees/front.toml` (`[logistique]`) :
- **Cinq usines** à la Capitale, visibles sur la page « Usines de la Capitale » (nouvelle institution) : Centrale
  impériale (2 400 MW), Station des eaux (6 000 m³/h), Usine à gaz (20 t/h), Arsenal (12 t/h de munitions, 20 kW par
  kg/h), Raffinerie d'État (6 t/h de carburant, 10 kW et 0,5 kg de gaz par kg/h). Tout baisse avec l'état de la Capitale
  (les sabotages).
- **Priorité** : les bastions en service d'abord (l'Arsenal et la Raffinerie prennent leur électricité et leur gaz
  avant tout le monde), puis les abonnés de la Régie. S'il ne reste pas assez, la Capitale **déleste** : chaque abonné
  ne reçoit plus que la part qui reste (électricité et eau réduites, gaz pris au stock pour le manque), annoncée dans le
  Canal Radio et sur la page de la Régie ; il ne paie que ce qu'il consomme. La demande d'un abonné compte au plus fort
  (sa capacité de la facture D863), pas sa consommation du moment. 19 bastions prennent 190 MW : il reste de quoi servir
  une centaine d'abonnés à pleine charge.
- **Lots** : la Capitale n'apporte plus rien d'elle-même au dépôt (`capitale_pct = 0`) ; toutes les heures, elle envoie
  à chaque bastion en service un lot d'une heure de sa consommation (moins si l'Arsenal ou la Raffinerie manquent de
  quoi tourner). Route : Capitale → la Métropole la plus proche du bastion → le Superviseur le plus proche parmi ceux
  plus près du bastion → … → bastion. Un nœud à moins de 250 u du bastion le livre lui-même ; un Superviseur qui n'a plus
  de Superviseur plus près le livre aussi. **Relayer prend 1 min, livrer 2 min**, un lot à la fois par Superviseur (la Capitale et les Métropoles font partir
  tous les leurs ensemble) ; un
  Superviseur porte au plus **6 lots** (ceux qu'il a et ceux qui viennent à lui) : plein, on passe par le suivant.
- **Panne** : un Superviseur hors service garde les lots qu'il a (« coincés ») et n'en reçoit plus ; les autres passent
  par un autre Superviseur s'il y en a un, sinon attendent. Un bastion dont un lot est coincé est coupé (il puise dans
  son dépôt). Les lots repartent une fois le Superviseur réparé.
- **Dépôts des colons** au Superviseur (D862) : ils font le même chemin, depuis le Superviseur où ils sont déposés ;
  l'arrivée affichée est une estimation sans panne. L'ancien convoi (toutes les 10 min, 400 u/h) disparaît ; les
  livraisons déjà en route par convoi arrivent comme prévu.
- La page du bastion montre les lots en route (de la Capitale ou d'un colon), où ils sont, et en rouge ceux coincés.
- Le serveur garde l'acheminement de chaque planète (table `logistique`, migration 0032) et le fait avancer au
  passage de chaque colon ; un retard de plus de 7 jours n'est pas rattrapé.
- **Métropole** : sous le titre, un menu rapide vers les deux autres Métropoles, avec leur distance en km depuis la base.
- **Page du bastion** (Jonathan, 09/12 : « le bastion doit avoir la même présentation qu'une page composant véhicule ») :
  elle reprend la vue Composant d'un véhicule : jetons de retour (Vue Planète, n° du bastion, son état), la fiche en
  trois colonnes (photo ; nom, rôle et chiffres ; dépôt et état en jauges), puis les composants en lignes comme des
  équipements (image, nom et état, ce qu'ils font et prennent, le Stockage avec ses cases), et dessous l'effet sur le
  front, les colons et les lots en route.

**D865 · 09/12/2026 · Revue de la prise en main, partie jouée en entier** (codé ; Jonathan, 09/12 : « revois le tuto en
profondeur » ; déjà en D855 : « il va falloir profondément revoir le tuto »). Partie complète d'un compte neuf, en
local, de l'étape 0 à la fin ; ce qui clochait est corrigé côté client (le moteur ne change pas) :
- **Fin de la prise en main** : depuis D855, le premier lot de la Raffinerie mène tout droit au jeu libre ; les répliques
  du bilan (E39 à E41) ne s'affichaient donc jamais. La scène finale reprend le bilan : ce qui sort (téidite, un peu de
  ferrite, cuprite, aluminium), les déchets (près de la moitié du lot), puis le Recycleur, à acheter en kit à l'Office
  des bâtiments de la Capitale (D855) et à installer depuis l'Entrepôt. Les scènes 44 à 46 sont retirées. E38M3 ne
  promet plus « trois minerais ».
- **Textes** : le Centre d'exploitation minière au masculin (E9M4, E13M2) ; E10M1 sans répétition ; « faute de mieux »
  (E11M1) ; légende de la carte fidèle aux repères (la station = la base, la mission = rond orange en pointillés avec sa
  caisse ; E20M6, E20M11, E23M6) ; « la base » et non « la colonie » (E33M2) ; « Ouvre la vue Planète » (E23M2).
- **Prix** : le vrac se lit « TX le kg » (offre du visiophone, journal du Canal Radio : « 300 kg de minerai brut à
  0,55 TX le kg ») ; les objets à l'unité gardent « TX l'unité ».
- **Pluriels** : « 1 enseigne », « 1 robot dans l'équipe », « 1 robot au travail ». Les lignes d'état disent « robots »
  (ROBX reste le nom de la gamme vendue par la Coop Minière). Le Commandement affiche « ton IA + 0 / 2 opérateurs ».
- **Écrans de la prise en main** : la colonne « Son stockage » n'est plus écrasée ; le Centre minier ne montre que sa
  jauge scriptée (plus de second stockage « 200 / 800 kg » quand l'IA dit « plein ») ; la Centrale ne montre plus son
  combustible deux fois ; pas de bouton « Vider » sur les stockages tant que la prise en main dure (le moteur le refuse) ;
  la base et la mission cadrées ensemble sur la carte ; l'icône Composant qui clignote mène à la base ; pas de « Trajet :
  en cours… » chez Repair ni de délai « en cours » dans l'offre de vente ; chez LePlein, le carburant reste en vitrine
  après le plein (bouton grisé) au lieu d'une page vide ; le nom d'une enseigne tient sur une ligne même Canal Radio
  ouvert (CASHCAILLOU) ; la fiche d'un objet prend son nom en titre quand l'IA occupe l'écran du visiophone, et les
  valeurs longues du robot passent en pleine largeur ; le Chantier au niveau 0 n'annonce plus « 0 % plus rapides ».
- **Métropoles** : le menu rapide de D864 ne propose que les Métropoles déjà connues (une seule avant l'étape
  REVENDRE) ; la liste des Métropoles affiche le délai de livraison de la prise en main tant qu'elle dure.
- **Ouvert** : Q-K116 (la barre du haut « Minerai » compte tout l'Entrepôt, robots et munitions compris, D750).

**D866 · 09/12/2026 · Plusieurs Essaims par planète, la colonisation comme seule mauvaise fin** (codé ; Jonathan, 08/12,
D847 : « je valide pour plusieurs essaims par planète, et colonisation seule bad end dans laquelle le joueur ne peut plus
jouer et a perdu »). Le serveur tient tout pour la planète entière, comme les bastions ; le calcul est dans
`moteur::essaims`, les chiffres dans le bloc `[essaims]` de `donnees/front.toml` (PROVISOIRES, Q-K117).
- **Un Essaim par planète** (Essaim de Teide, d'Aliare, de Celean), aux couleurs de ses couvées sur la carte (D614).
  Chaque couvée appartient à un Essaim (colonne `couvees.essaim` ; vide = celui de la planète).
- **Prise des structures d'État** : jamais détruites, elles sont **prises**. Chacune est gardée par le bastion le plus
  proche ; ce bastion infecté, elle est menacée, et prise après 6 h réelles (environ 3 jours de jeu). Une structure prise
  menace celles à moins de 400 u (40 km), de proche en proche, tant que la chaîne remonte à un bastion infecté. Bastion
  nettoyé : la menace s'éteint, les structures sont **reprises**. Une structure prise compte comme hors service partout
  (tchat, sonar, relais des lots, chaîne des bastions, chantiers). Table `structures_essaim` ; PNN annonce chaque prise et
  reprise. Mesure sur Teide : 27 structures, 31 bastions, 21 gardiens distincts ; voisine la plus proche entre 268 et
  733 u (médiane 504) : avec 400 u, la contagion gagne une bonne part de la planète sans la couvrir d'un coup.
- **Colonisation totale** : tous les bastions infectés et toutes les structures prises. La planète est **perdue** (table
  `planetes_perdues`) : toute action de ses colons est refusée (`planete_perdue`), le jeu affiche un écran de fin (les
  purificateurs de l'Impératrice arrivent). Une planète sans bastions n'est jamais perdue.
- **Invasion** : la planète perdue, son Essaim pose 3 couvées sur chacune des autres planètes encore debout, à 60 u
  (6 km) d'une ruche locale, réparties sur la carte. PNN l'annonce partout.
- **Rivalité** : deux couvées d'Essaims différents à moins de 150 u (15 km) se combattent ; chacune ôte 5 % de santé par
  heure à l'autre (table `essaims_planete` pour l'heure du dernier passage). À 0, la couvée est détruite et repousse
  comme les autres.
- **Carte** : un anneau pointillé aux couleurs de l'Essaim entoure les structures prises ; une couvée venue d'ailleurs
  porte les couleurs de son Essaim et le dit dans sa fiche. `GET /api/superviseurs/{planete}` ajoute `prises`.
- **Panneau d'essai** (D830, jamais en production) : faire tomber un bastion, prendre tout de suite les structures
  menacées, faire perdre la planète, la rendre (bastions neufs, structures reprises, couvées d'invasion retirées).
- **Pas encore** : les purificateurs eux-mêmes (destruction de la planète), le grand nid éradicable, la propagation aux
  planètes d'un autre secteur, un Essaim qui grignote les bases des colons.
- **Ouvert** : Q-K117.

**D867 · 09/12/2026 · Remise à zéro de la base de données** — Il n'y a pas de vrai joueur (demande de l'utilisateur, 09/12). La migration 0034 vide toutes les tables, comptes compris, sur le site de test puis en production à la prochaine étiquette. Le moteur ne relit plus les sauvegardes d'avant (versions 1 à 9, D545, D578, D841, D804, D673). Pour les essais : « Remise à zéro » au panneau d'essai (jamais en production) et `outils/remise-a-zero.sh` en local.

**D868 · 10/12/2026 · Tutoriel : présentation de la carte retravaillée, les forts avant les caisses** — Demande de l'utilisateur (10/12) : garder le principe (la légende s'allume élément par élément, la carte zoome dessus et l'IA explique), mais l'approfondir, et présenter les forts du Front avant la mission des caisses perdues. Étape 23 (E20M) : la base, les Métropoles (villes marchandes), la Capitale (base de l'Impératrice, usines de réseaux, ravitaille les forts) et les Superviseurs (surveillance, tchat, relais des convois, région dans le noir en cas de panne) ont chacun une explication de leur rôle ; la Capitale et le Superviseur le plus proche sont cadrés en K4 au lieu de la vue d'ensemble. Trois répliques nouvelles après le grand nid : E20M10C (les forts, leurs couleurs vert / orange / rouge, fort le plus proche qui tient une ruche, en K4), E20M10D (en K42, l'anneau en pointillés autour de la ruche, le ravitaillement par la Capitale et par les colons), E20M10E (chute : infection, Superviseurs et villes perdus, planète perdue). La couche « Front » n'apparaît plus dans la légende avant d'être présentée. Puis E20M11, la mission.

**D869 · 10/12/2026 · Prise en main : les pages bâtiment prennent la présentation du jeu libre** — Demande de l'utilisateur (10/12 : « le tuto n'a pas la même présentation de bâtiment que la version modernisée sans tuto, il faut arranger ça, et corriger le tuto aussi »). Pendant la prise en main, la vue Composant gardait l'ancienne mise en page (grande bannière, tuiles photo par famille, visiophone dans sa colonne). Désormais la même qu'en jeu libre : décor du bâtiment sur toute la page, visiophone posé dessus, barre des noms en haut (le bâtiment que l'IA désigne y clignote), en-tête v4 (nom en 48 px, rôle, niveau et famille). Ce qui reste propre à la prise en main : ni chiffres ni onglets ; l'état donné par l'IA (« Éteint », « Centrale à l'arrêt »…, et désormais aussi la mine, les Quais et le Spatioport avant leur remise en route, au lieu d'un « En service » faux) ; le bouton de remise en route (Allumer, Rebrancher, Relancer, Activer, et Retaper pour la mine) toujours sous le nom ; le contenu de `Debut.svelte`, avant le stockage du bâtiment (l'Hexatag n'est plus sous le pli). Réplique E15M6 : « Clique sur Retaper, sous son nom ». Corrigés au passage, en jeu libre aussi : la bannière d'un bâtiment débordait de 300 px à droite (défilement de côté), et la pastille d'état de la page de la base prenait la forme des anciennes tuiles. Code retiré : bannière et tuiles de l'ancienne vue Composant (`Composant.svelte`).

**D870 · 10/12/2026 · Maquette V5 des pages bâtiments mise en place ; la Métropole de la prise en main comme en jeu libre** — Demande de l'utilisateur (10/12 : « le fond de la salle des machines devait être plus sombre non ? vérifie la maquette et suis-la. Oui, tout doit avoir la même présentation que le jeu libre »). Les changements de la fiche `BRIEF-V5-PAGES-BATIMENTS.md` (validés en D736, retouchés en D737) n'avaient jamais été codés ; ils le sont, sauf le n° 2 (retiré en D737) et le halo de la vignette « Base » (gardé, D737).
- **Pages bâtiments (V5)** : (1) l'avis en bas de la colonne de droite, sur sa largeur, au-dessus de la barre d'inventaire (en haut au centre sur téléphone) ; (3) la phrase passe-partout sous le verdict disparaît (textes `verdicts.fonction_texte`, `fonction_frein`, `stockage_texte` retirés), « presque plein » reste ; (4) écran du visiophone à 96 px sous 860 px de haut ; (5) salle des machines : flèches de 40 px, cartes plus larges, têtes d'étage sur une ligne ; (6) barre d'inventaire limitée à 56 px ; (7) plus aucun texte sous 11 px (rail, barre du haut, visiophone, inventaire, étiquettes) ; (8) gris `#6f88ad` éclairci en `#93abcc` ; (9) noms entiers sur deux lignes (Entrepôt, Périmètre) ; (10) onglet Niveau : flèches de 32 px, cartes en 13 px ; (11) Centrale : « demande / production » ; (12) Atelier : bouton « Max · N » (ce qu'on peut faire avec ce qui est chargé) ; (13) anneaux nets au lieu des halos (avatar, survol des boutons), point des onglets et repère de jauge sans halo ; (14) trait simple au lieu des hachures, plus de lignes de balayage sur l'écran du visiophone, surcadence en aplat ; (15) **fond sombre** (rgba(4, 10, 22, 0.8), flou 12 px) pour la salle des machines et les panneaux de la Centrale, aussi pendant la prise en main ; (16) « Commande terminée » n'est plus un problème : « À l'arrêt », point vert, pas de point orange.
- **Métropole pendant la prise en main** : l'annuaire par quartier et les pages d'enseigne du jeu libre remplacent l'ancienne « rue » et les anciennes pages de compagnie. L'enseigne où l'IA envoie le joueur clignote sur l'annuaire et dans la barre des enseignes ; le menu des autres Métropoles ne montre que celles que le joueur connaît. Les deux ventes de minerai brut passent par le lot du jeu libre (cocher la ligne, détail dans le visiophone, « Vendre le lot » ; seul le minerai brut est proposé, et le client envoie une vente simple, la seule que le serveur accepte pendant la prise en main). Repair : la page du jeu libre, curseur réglé d'avance sur tout ce que le joueur peut payer, bouton « Réparer » qui clignote. LePlein : le carburant seul, sans panier ni onglet Services ; « Dans la soute » clignote. Le délai du cargo affiché dans le lot est celui de la prise en main. Répliques E5M2, E5M3, E8M6 (n'attend plus un geste), E8M7, E14M5 et E31M6 réécrites en conséquence. Pages bâtiment : la colonne des vues passe sous le décor aussi pendant la prise en main.
- **Code retiré** : l'ancienne rue et les anciennes pages de compagnie (`Metropole.svelte` réduit à l'annuaire et aux pages d'enseigne), l'ancienne offre Repair du visiophone, 34 textes de `jeu.metropole` et `jeu.tutoriel.repair` devenus orphelins.
- Corrigé au passage : dans le visiophone, les boutons du lot passent à la ligne au lieu d'être coupés.
- **Seconde passe (10/12)** : pendant la prise en main, le curseur de Repair est bloqué sur tout ce que le joueur peut payer (comme l'ancienne offre ; le serveur aurait accepté moins). Sur téléphone, le lien « Base » en haut de l'annuaire et le lien vers la Métropole dans la barre des enseignes clignotent quand l'IA renvoie le joueur à la base (le chemin passait par l'ancienne rue). L'Entrepôt de la prise en main prend les cartes du jeu libre (`ContenuEntrepot.svelte`) : seulement ce que l'IA a répertorié, le reste en cartes brouillées, seul ce qui se pose s'examine (règles mises en commun dans `lib/visio.svelte.ts` : `repertorie`, `examinable`) ; l'inventaire n'a plus de mode « grand » (code et 4 textes retirés). Vérifié dans le navigateur, d'un état joué par le moteur jusqu'à l'étape du carburant : vente par le lot, Repair avec le quai libre, carburant dans la soute du Buggy, Entrepôt à l'étape des robots (ordinateur et téléphone), retour à la base sur téléphone.

**D871 · 10/12/2026 · Simulateur d'équilibrage : plusieurs joueurs sur 90 jours réels** — Demande de l'utilisateur (10/12 : « créer un système pour simuler le développement de plusieurs joueurs sur 3 mois réels, pour voir l'équilibrage »). Nouvelle caisse `crates/simulateur` (programme `simuler`), qui joue avec le vrai moteur, les vraies données et la vraie horloge.
- **Les joueurs** : 7 profils dans `crates/simulateur/profils.toml` (heures de connexion à Paris, un jour sur N, week-end, options de confort, sorties en Buggy ou non, défense) : Acharné (toutes les 2 h), Régulier (matin, midi, soir), Régulier confort, Du soir, Week-end, Occasionnel (un soir sur 3), Régulier sans Buggy. Chacun joue d'abord toute la prise en main (`actions::prise_en_main_jouee`, le geste attendu dès qu'il est possible), puis se connecte à son rythme. À chaque connexion, le joueur automatique entretient (Repair, Purger, munitions), défend (tourelle Gen I après une vague perdue), explore en Buggy (ramasse les points d'intérêt, laisse les conteneurs une fois une pompe de rechange en stock), fait sa logistique (Raffinerie, Fonderie, ventes par lot chez Sellr, enlèvement des scories), puis investit (robots, androïdes, Fonderie, Centrale Gen I ligne par ligne, charbon pour trois jours, améliorations utiles d'abord ; il ne monte pas un bâtiment qui arrêterait un robot faute de CPU).
- **Le rapport** : `simulation.html` (page autonome aux couleurs du jeu : constats, 12 courbes, tableaux de fin, jalons, niveaux des bâtiments, freins) et `simulation.json`. Les constats sont tirés de la simulation (écart entre joueurs, paliers, premier frein, vagues perdues, TX sans emploi) et des chiffres des données (scories laissées par la Raffinerie face à l'inspection, source de chaque matériau des niveaux).
- **Options** : `--jours`, `--planete`, `--profils`, `--sortie` ; `--regle fichier.chemin=valeur` (répétable) change un chiffre des données pour un essai sans toucher aux fichiers (ex. `--regle capitale.inspection.taux_raffine=0.7`) ; `--vagues` joue un banc des défenses (tourelles × génération × niveau de ruche) ; `SIM_TRACE="<joueur>"` écrit chaque action et son résultat.
- **Hors simulation** : tout ce que tient le serveur entre les joueurs (raids, commande du jour, événements publics, Comptoir, Parlement, chantiers, front, sabotages, santé partagée des ruches), les ligues (Commandement 25), la Façonneuse, le Fusionneur, le Recycleur, les vaisseaux.
- **Premier passage (règles du 10/12)**, niveau de base au jour 90 : Week-end 56, Acharné 51, Régulier 46, Régulier confort 46, Du soir 26, Occasionnel 5, Régulier sans Buggy 2. Constats, à trancher par Jonathan (Q-K118 à Q-K121) :
  1. **Mur du fil au niveau 10** : le fil n'a qu'une source hors ligue, les trésors des tempêtes. Le Commandement ne passe pas 10, donc le CPU plafonne (19) ; les trois joueurs les plus assidus sont au palier dès les jours 22 à 28 et finissent avec 115 000 à 187 000 TX qu'ils ne peuvent plus dépenser.
  2. **Inspection plus exigeante que la Raffinerie** : 1 kg de minerai raffiné vendu laisse en moyenne 0,87 kg de scories, le contrôleur en attend 1,0 (au moins 0,9 avec la tolérance). Un joueur honnête est à l'amende (495 TX au jour 3 pour 570 kg manquants) ; sans le butin des épaves, l'amende suivie d'une vague qui corrompt la Foreuse le laisse sans TX pour purger : il ne se relève jamais (« Régulier sans Buggy », « Occasionnel »). Avec `--regle capitale.inspection.taux_raffine=0.7`, le Régulier sans Buggy finit au niveau 32 au lieu de 2 ; l'Occasionnel, lui, reste au niveau 4.
  3. **Vagues de l'Essaim** : 203 perdues sur 203. Banc `--vagues` : la génération des tourelles ne change presque rien (6 × Gen V ≈ 6 × Gen I), seul leur nombre compte ; dès la ruche niveau 3 (6 jours après sa naissance), aucune défense ne tient (0/40). Chaque vague coûte un bâtiment corrompu et jusqu'à 15 % de dégâts, tous les 3 jours.
  4. **Le Buggy sauve le début** : les joueurs qui explorent encaissent l'amende et les premières vagues grâce au butin des épaves (ferraille, plaques), et les plaques du niveau 5 ne viennent que d'elles. Les conteneurs (une pompe Gen I que personne ne rachète, 60 kg) encombrent l'Entrepôt.
- Code : `crates/simulateur/src/{main, profils, joueur, mesure, rapport, regles, vagues}.rs`, `rapport.html` ; dans le moteur, `actions::prise_en_main_jouee` et son test. Lancer : `docker exec fondation-dev sh -c "cd /code && cargo run -q --release -p simulateur -- --sortie /code/target/simulation"`, puis ouvrir `code/target/simulation/simulation.html`.
- **Ouvert** : Q-K118 à Q-K121.

**D872 · 10/12/2026 · Langue prédacienne : charte d'écriture de l'univers (v2)** — Demande de Jonathan (10/12 : une identité linguistique proche de Warhammer, avec une Impératrice, Préda, mettant en avant le français et les mots en -trice ; « il faut que tu prennes en main cette mission »). Charte : `docs/LANGUE-PREDACIENNE.md`. Tranché par Jonathan sur la v1 :
- le **-trice** sert à faire parler **l'Ordre des Bénédictrices** (prêtresses des machines), à la manière du Mechanicus de Warhammer — la manière seulement, aucun de ses mots : machines au féminin (« la Buggy »), vrai nom en -trice (Foreuse = l'Excavatrice), rites d'entretien, chiffres récités, chant en code (« le Chappe »), « Qu'elle tourne » ;
- **pas de « Ave Imperatrix »** (trop cliché), aucun latin : salut proposé « Elle veille. » / « Nous tenons. » (Q-LANG2) ;
- **aucun renommage de ce que le joueur manipule** (ligues Raider/Trader/Worker/Support, bâtiments, vaisseaux, drapeaux, TX) : l'univers passe par les descriptions et les dialogues.
Rien n'est changé dans le jeu ; questions ouvertes Q-LANG1 à Q-LANG8 (`docs/QUESTIONS.md`).

**D873 · 10/12/2026 · La voix de l'Ordre des Bénédictrices entre dans le jeu** — Demande de Jonathan (10/12 : « oui, commence », après la charte D872). Première application de `docs/LANGUE-PREDACIENNE.md` §2, sans aucun nom d'interface changé :
- **Pages bâtiment** : sous le rôle, une ligne dorée en italique, signée « Ordre des Bénédictrices », où la prêtresse appelle la machine par son vrai nom (Commandement = la Calculatrice, Centrale = la Génératrice, Tour de drones = la Colombière, Entrepôt = la Peseuse, Quai = la Transbordeuse, Spatioport = la Grande Nef, Foreuse = l'Excavatrice, Raffinerie = la Séparatrice, Fonderie = la Fondeuse, Façonneuse, Chantier = la Bâtisseuse, Fusionneur = l'Unificatrice, Recycleur = la Rédemptrice, Périmètre = la Gardienne). Même ligne pendant la prise en main (même page).
- **Journal** : une réplique de l'Ordre quand une flotte tombe à 0 % (trois messages) et quand l'Essaim prend des bâtiments.
- **Wiki** : la réplique sous le rôle de chaque bâtiment, et un paragraphe « Voix de l'Ordre ».
- Code : `fr.json` (`jeu.batiments.*.ordre`, `page_batiment.ordre_signature`, quatre messages de `journal`), `Batiment.svelte`, `Wiki.svelte`. Pur décor, aucune règle touchée. Vérifié : `npm run verifier`, `npm run build`, page du Commandement en local.
- Pas encore : un personnage de l'Ordre au visiophone (Sœur-Ouvrière Maëva), les corrections « Imperium » (attendent Q-LANG5).

**D874 · 10/12/2026 · Langue prédacienne : réponses de Jonathan (Q-LANG1 à Q-LANG8)** — Questions posées le 10/12, réponses de Jonathan :
- **Preda** sans accent (Prédacien garde le sien) ; **salut « Gloire à l'Impératrice »** à la place de « Ave Imperatrix » ; **cri de guerre « Pour l'Impératrice ! »** ; la Capitale de Teide s'appelle **Fort-Couronne** ; **« Imperium » reste** (retiré de la liste des mots interdits) ; **pas de saintes** pour les régions des Superviseurs ; **bestiaire de l'Essaim** en légendes françaises validé (Vouivre, Gargouille, Tarasque, la Bête, le Drac) ; tics de l'Ordre : **tous sauf « la Buggy »**.
- Appliqué dans le jeu (`fr.json`) : surtitre de la Capitale « Fort-Couronne · Capitale impériale · siège du gouvernement », légende de la carte « Fort-Couronne, la base de l'Imperium sur Teide », réplique de fin perdue « Les Purificateurs arrivent pour purifier la planète par le feu : l'Empire ne peut plus la tenir » (les Purificateurs n'obéissent pas à l'Impératrice).
- Appliqué dans la maquette des pubs (copie locale `maquettes/pubs/` : Spot, Main, Radio, `embleme_imperial.svg`) : « Ave Imperatrix » → « Gloire à l'Impératrice ». **Pas encore** : `embleme_imperial.png` à refaire depuis le SVG, canevas publié des pubs (conversation Interface) à republier.
- BIBLE §14 : « Ver de Nydus » → **Vouivre**, « Mortier Mucus » → **Gargouille** ; §12.1 : Fort-Couronne. Charte `docs/LANGUE-PREDACIENNE.md` passée en v3 (validée).
- Vérifié : `npm run verifier`. Non vu à l'écran : la page Capitale (le compte d'essai local est au début de la prise en main).

**D875 · 10/12/2026 · L'IA devient l'Aide de camp ; la Capitale offre ses réseaux pendant la prise en main ; enseignes en « Accès restreint »** — Demande de Jonathan (10/12 : « l'IA ne doit pas être un opérateur finalement mais un module ajouté au Commandement, appelé Aide de camp ; le tuto doit brancher la Centrale sur l'énergie/eau de la Capitale, qui lui est offert pendant un petit temps, le temps qu'il se développe ou finisse le tuto ; les autres compagnies de la Métropole doivent être marquées accès restreint et inaccessibles pour ne pas perdre le joueur durant le tuto »).
- **Aide de camp** : l'IA n'occupe plus de place d'opérateur (elle n'en prenait déjà pas dans le moteur) ; c'est un module du Commandement, montré à part au-dessus des opérateurs (carte « Module du Commandement · Aide de camp », `Operateur.svelte`), dans le tuto comme en jeu libre. Ses `ia_cpu` = 9 CPU ne changent pas. Les compteurs d'opérateurs ne comptent plus l'IA. Textes : rôle du Commandement, aide du CPU, dossier (« L'IA devient l'Aide de camp »), réplique E3M1, voix du visiophone (« Ton IA · Aide de camp »). Le nom du champ `ia_cpu` reste.
- **Réseaux offerts** : à l'étape de la Centrale, le joueur ne rallume plus la chaudière au charbon, il **branche la Centrale sur la Capitale** (bouton « Brancher », répliques E2M2-E2M3) : électricité (20 MW) et eau (20 m³/h par ligne) offertes, sans abonnement, sans facture et sans délestage, jusqu'à la fin de la prise en main, puis encore `offerts_apres_s` = 2 jours réels (PROVISOIRE, Q-K122 ; réplique E42M0 à la fin). Le gaz n'est pas offert. La chaudière d'origine tourne toujours à côté. Moteur : `reseaux::offert` / `alimente`, `EtatBase::reseau_offert_jusqu_a` posé au passage au jeu libre (ou en passant la prise en main), `[regles_reseaux] offerts` dans `capitale.toml` ; le temps s'arrête à la fin du cadeau ; le Blackout épargne la base tant qu'elle est servie.
- **Accès restreint** : pendant la prise en main, l'annuaire de la Métropole montre **toutes** les enseignes ; celles que le tuto n'utilise pas portent la pastille « Accès restreint » (cadenas) et ne s'ouvrent pas, avec une ligne en tête : elles ouvriront à la fin de la prise en main. La barre des enseignes le dit au survol. Nouvelle réplique E5M0 à la première visite. Le moteur refusait déjà leurs actions (`permise`).
- Vérifié : `cargo test` (test `la_capitale_offre_ses_reseaux_pendant_la_prise_en_main`), `npm run verifier`, `npm run build`, essai local.

**D876 · 10/12/2026 · Programme d'aide aux nouveaux colons, « Aide de camp » partout, robot figé pendant E11M1** — Réponses de Jonathan (10/12) à D875 / Q-K122 : « selon un certain grade, on prévient que désormais il sort du programme d'aide aux nouveaux de la Capitale et qu'il faudra désormais payer sa consommation ou se débrouiller seul ; le niveau de grade peut être voté au Parlement à chaque début de saison » ; « faudra renommer ton IA en Aide de camp » ; questions tranchées (paliers de points, sortie définitive, 24 h de préavis, « Aide de camp » sans s).
- **Programme d'aide** : l'électricité et l'eau offertes (D875) ne s'arrêtent plus 2 jours après la prise en main, mais quand le colon atteint le **palier voté au Parlement** : nouvelle loi `aide_nouveaux` (`parlement.toml`), options 500 / 1 000 / **1 500 (grade Major, par défaut)** / 3 000 points de classement, en attendant les vrais grades (Q-K71). Une session par semaine = une saison : le palier se vote à chaque saison. Le colon qui l'atteint (jeu libre) reçoit un message au Canal radio (`FinAideNouveaux`) : il sort du programme, le cadeau dure encore `preavis_aide_s` = 24 h réelles, puis il paie sa consommation (abonnement) ou se débrouille avec sa Centrale. **Sortie définitive**, même si le Parlement relève ensuite le palier. Moteur : `EtatBase::sortie_aide` (absent = dans le programme ; une base créée hors scénario n'y est pas), `reseaux::verifier_aide` à chaque avance du temps. Réplique E42M0 et note de la Centrale réécrites ; Wiki.
- **« Aide de camp »** : l'IA s'appelle ainsi partout, visiophone compris (« Aide de camp · ton assistante de bord »), dossier, Hexatag, note du Commandement, outil d'essai. Seuls des commentaires du code disent encore « IA » ; Angie (l'IA de Teide) et l'IA de bord des véhicules ne changent pas.
- **Tuto, étape « poser les robots » (E11M1)** : le robot d'entretien se montrait cliquable dès l'explication et ouvrait sa fenêtre d'action, ce qui déboussolait le joueur. Il reste encadré mais ne s'ouvre qu'à la consigne E11M3 (`examinable`, `visio.svelte.ts`).
- Q-K122 répondue. Vérifié : `cargo test` (`le_programme_d_aide_aux_nouveaux`), `npm run verifier`, `npm run build`.

**D877 · 10/12/2026 · Prise en main rejouée en nouveau joueur : onglets nommés, courant expliqué, jauge du programme d'aide** — Demande de Jonathan (10/12) : « tu as champ libre pour bonifier le jeu […] améliore le tuto et la prise en main ». Prise en main rejouée avec un compte neuf en 1366 × 768, jusqu'à la Salle des machines (E18M3) ; ce qui gênait a été corrigé, rien de nouveau n'a été inventé dans le scénario.
- **Onglets des bâtiments nommés** : sous 1300 px de large, la barre du haut ne montrait que des symboles (D621), alors que l'Aide de camp dit « ouvre le Chantier », « ouvre le Centre d'exploitation minière ». Tant que la base compte **10 bâtiments ou moins**, chaque case écrit son nom (coupé par « … » s'il manque de place, nom entier en info-bulle) ; les symboles seuls reviennent au-delà de 10 bâtiments, ou sous 700 px de large (`Composant.svelte`, classe `peu`).
- **D'où vient le courant** : la Centrale affichait « 40 MW disponibles » pour 20 MW produits. Quand la Capitale offre son électricité, la ligne dit « 60 MW disponibles : 40 MW de la Centrale, 20 MW offerts par la Capitale ».
- **Jauge du programme d'aide (D876)** : à la Centrale, pendant la prise en main comme en jeu libre, un encadré explique le programme et montre les points du colon face au palier voté (« 20 / 1 500 points ») ; pendant le préavis, le temps qui reste avant la coupure. Le moteur envoie désormais les points de classement dans la vue (`VueBase::points`). Il remplace la simple note de la Centrale.
- **Bug corrigé** : en jeu libre, pendant le programme d'aide, la page Centrale disait « Pas branchée au réseau de la Capitale » alors que l'électricité et l'eau étaient offertes ; elle dit maintenant « Électricité et eau offertes par la Capitale ».
- **Petites retouches** : chez Repair, « 1 point × 1,12 TX » (et non « 1 points ») ; pendant la prise en main, le bouton « Retaper » sous le nom du bâtiment a la taille des autres boutons de remise en route au lieu de toute la largeur.
- Vérifié sans retouche : le robot d'entretien ne s'ouvre plus pendant E11M1 (D876), la case à cocher de Sellr clignote bien (REVENDRE), le bâtiment désigné clignote dans la barre. Les codes des répliques (E1M1…) restent affichés : ils servent à signaler un souci (D529).
- Relevé, non tranché : **Q-K123** (le grade Major n'est atteignable qu'en passant la prise en main).
- Vérifié : `cargo test` (460 moteur, 78 + 31 serveur), clippy, `npm run verifier`, `npm run build`, essai local (compte neuf).


**D878 · 10/12/2026 · Major dès la fin de la prise en main ; prise en main rejouée jusqu'au bout (repères de la carte, dossier)** — Réponse de Jonathan (10/12) à Q-K123 : « oui dès la fin, on améliorera par la suite, continue ». Suite de D877 : prise en main rejouée avec le compte neuf, des chapitres 6 à 9 (Preum's, carte, Spatioport, Buggy, caisses, horde, LePlein, Périmètre, Raffinerie) jusqu'à l'étape « libre ».
- **Grade Major** : il s'obtient dès l'étape « libre » (fin de la prise en main), plus besoin du bouton « Passer », toujours avec `points_major` = 1 500 points de classement (`vue::grade`, test `le_grade_major_demande_l_histoire_et_la_base`). Le serveur comptait déjà l'étape « libre » comme finie pour le tchat, le Parlement et la protection contre les raids. Wiki (Rang) mis à jour.
- **Bug corrigé, carte** : la flotte F1 est dessinée en vol (sprite 2,2 fois plus large qu'un repère de flotte) ; arrêtée sur un lieu (caisses perdues, Port-Sélène), elle recouvrait le bas du repère, qui ne se cliquait plus alors que l'Aide de camp dit « clique sur le lieu ». Le lieu s'écarte maintenant de la largeur réelle du sprite (`Planete.svelte`, `reperes`) ; vérifié à Port-Sélène, le repère se clique en entier.
- **Dossier, Parcours** : il s'arrêtait au Spatioport et annonçait toujours « le prochain chapitre arrive ». Il suit maintenant l'histoire : Première flotte, Caisses livrées à Port-Sélène, Périmètre rallumé, Une base qui tourne seule ; à l'étape « libre », la dernière ligne reprend la consigne du visiophone (raffiner, vendre, missions, carte). Ces jalons ne s'affichent pas une fois l'étape « fini » atteinte, puisque « Passer » y mène aussi sans les avoir joués.
- **Texte** : l'arrivée de Graham et Charly tutoyait mal (« placez-les » → « place-les »).
- Relevé, non corrigé (petit) : « Flottes possibles » du Spatioport et « Lignes de raffinage » en partie sous le visiophone en 1366 ; codes E23M1D/E23M1E dans le désordre ; « Bientôt : atelier, quai mobile » sur la page du véhicule ; le visiophone rejoue le début du chapitre après une reconnexion. Juste après la prise en main, la Raffinerie est vide (le tuto a raffiné tout le minerai brut) et le frein dit « remplis-le depuis la barre rapide » alors qu'elle est vide le temps que la mine en produise.
- Q-K123 répondue. Vérifié : `cargo test` (460 moteur), clippy, `npm run verifier`, `npm run build`, essai local (compte neuf jusqu'à l'étape « libre »).

**D879 · 10/12/2026 · Symbole des bâtiments dans les répliques, réparation lente de la base, petits défauts de la prise en main** — Demandes de Jonathan (10/12) : « "ouvre le Chantier" : tu n'as qu'à rajouter le symbole comme marque de repère » ; « il faut que la colonie se répare toute seule mais très lentement, c'est pour ça que mettre des robots à la réparation augmente drastiquement les réparations, ou faire venir Repair » ; « corrige les problèmes repérés » (ceux relevés en D878).
- **Symbole des bâtiments** : dans le visiophone, quand une réplique ou la consigne « À faire » nomme un bâtiment (« ouvre le Chantier », « la Raffinerie »), son symbole est posé devant le nom, le même que dans la barre des bâtiments (`morceauxAvecBatiments`, `batiments.ts` ; `Visio.svelte`). Les noms sont ceux du jeu (`fr.json`, `batiments.*.nom`).
- **Réparation lente** : une fois la prise en main finie (étape « libre » et après), la base se répare toute seule de `reparation_seule_pct_h` = **0,1 point de dégâts par heure** (PROVISOIRE, Q-K124), sans robot ni Repair ; chaque robot de maintenance en ajoute 2 par heure (20 fois plus), Repair répare tout d'un coup. Elle ne touche que les dégâts généraux (pas la purge des bâtiments pris par l'Essaim). Pas pendant la prise en main, dont les répliques comptent les dégâts (99 %, puis 25 % après Repair). Moteur : `production.toml` [commandement], `temps::reparation_seule` (test `la_base_se_repare_toute_seule_tres_lentement`). Le panneau de l'équipe de maintenance (Chantier) dit combien de temps prendrait la réparation lente et que robots ou Repair vont bien plus vite. Wiki (Repair).
- **Petits défauts de D878 corrigés** :
  - codes E23M1D / E23M1E remis dans l'ordre d'affichage (la masse avant l'état) ;
  - la note « Bientôt : atelier, quai mobile » ne s'affiche plus sur la page du véhicule (annonce de développement, pas de jeu) ;
  - **reconnexion** : le visiophone reprend la scène à la réplique où le joueur en était, au lieu de rejouer le début du chapitre ; la lecture est gardée dans le navigateur, par compte (`localStorage`, et non plus le temps d'un onglet) ;
  - **Raffinerie vide** : quand l'Entrepôt n'a rien à lui donner, le frein ne renvoie plus à une barre rapide vide : « Rien de chargé : le minerai brut arrive du Centre d'exploitation minière, charge-le dès qu'il est dans l'Entrepôt » (les autres bâtiments : « rien dans l'Entrepôt pour lui pour l'instant ») (`texteFrein`) ;
  - pages bâtiments : 14 px d'air entre le visiophone et ce qui le longe (« Flottes possibles » du Spatioport touchait son ombre). « Lignes de raffinage » ne passait pas dessous (13 px d'écart mesurés) : il paraissait caché sur l'image chargée.
- Vérifié : `cargo test` (461 moteur, 78 + 31 serveur), clippy, `npm run verifier`, `npm run build`, essai local en 1366 × 768.

**D880 · 10/12/2026 · La base se répare seule en 5 h ; robots de maintenance plus rapides ; « ton assistante de bord » retiré** — Réponse de Jonathan (10/12) à D879 / Q-K124 : « non c'est trop lent, il faut qu'en 5 h la base soit complètement réparée seule » ; « tu peux enlever "ton assistante de bord" ».
- **Réparation seule** : `reparation_seule_pct_h` = **20 points de dégâts par heure** (au lieu de 0,1) : une base à 100 % de dégâts est réparée en 5 h, sans robot ni Repair. Toujours seulement après la prise en main (étape « libre »).
- **Robots de maintenance** : pour rester « drastiquement » plus rapides (D879), chaque robot répare **20 points par heure** (au lieu de 2) : un robot double la vitesse, trois la quadruplent (100 % en 1 h 15). Repair répare toujours tout d'un coup. PROVISOIRE.
- **Purge inchangée** : la purge d'un bâtiment pris par l'Essaim (D696) garde l'ancienne vitesse, nouveau réglage `purge_pct_h` = 2 points par heure et par robot ; seuls les robots purgent. L'équilibre face à l'Essaim ne bouge pas.
- Dans la prise en main, les trois robots réparent les 25 % de dégâts en 25 minutes au lieu d'environ 4 h ; aucune réplique ne dépend de cette durée (E33M2 dit seulement qu'ils ont fini).
- Panneau de l'équipe de maintenance : le temps estimé compte la purge à sa vitesse, puis les dégâts avec les robots et la réparation seule ; la phrase « très lentement » est retirée. Wiki (Repair) mis à jour.
- **Visiophone** : sous « Aide de camp », la mention « ton assistante de bord » est retirée (les autres voix gardent leur rôle).
- Q-K124 répondue. Vérifié : `cargo test` (461 moteur, dont `la_base_se_repare_toute_seule_en_cinq_heures` ; 78 + 31 serveur), clippy, `npm run verifier`, `npm run build`.

**D881 · 10/12/2026 · Commandement sans stockage, sources de la Centrale, « Excavation », citations de l'Ordre retirées, bataille au dépôt des robots** — Demandes de Jonathan (10/12) : « le Commandement n'a pas de stockage, il a un emplacement pour les opérateurs et un emplacement pour les modules » ; « dans la Centrale, il faut pouvoir régler les pompes sur la ressource Capitale (si on paye l'abonnement) ou sur forage ; pareil pour la chaudière : soit sur Capitale (si abonnement gaz), soit sur Entrepôt » ; « tu peux enlever les « La Peseuse sait tout ce que vous possédez… » — Ordre des Bénédictrices » ; « quand je mets des robots dans le Centre d'exploitation minière, ça me déclenche une bataille » ; « renomme Centre d'exploitation minière en Excavation » ; « les opérateurs et les modules doivent être séparés dans le Commandement ».
- **Commandement** : plus de stockage (`stockage_kg` = 0, `batiments.toml` ; il ne gardait rien, les opérateurs et l'Aide de camp occupent leurs places sans compter dans les kg, D548). Sa page montre deux emplacements séparés : **Modules** (l'Aide de camp, 1 / 1) et **Opérateurs** (humains, androïdes → CPU de la base) (`Operateurs.svelte`), aussi pendant la prise en main (`Debut.svelte`).
- **Sources de la Centrale** : deux réglages dans la page Centrale (`Sources.svelte`), actions `choisir_eau` et `choisir_chaudieres`, champs `EtatCentrale::eau` / `chaudieres` :
  - **Pompes** : *Capitale* (le réseau d'eau, avec l'abonnement ou pendant le programme d'aide) : chaque ligne prend l'eau du réseau seule (`m3h_par_ligne`), les pompes ne forent pas et ne consomment rien ; *Forage* : les pompes forent, le réseau n'est ni tiré ni facturé. Avant, l'eau du réseau s'ajoutait à celle des pompes.
  - **Chaudières** : *Capitale* (abonnement au gaz) : le gaz de ville avant tout autre combustible (avant, seulement à son rang dans les priorités) ; *Entrepôt* : le combustible chargé dans la Centrale, dans l'ordre des priorités, sans gaz de ville.
  - La Capitale ne se choisit qu'avec le réseau qui alimente la base (refus sinon) ; si l'abonnement s'arrête, la Centrale revient d'elle-même au forage et au combustible chargé. Réglage par défaut : Capitale (les bases déjà abonnées gardent leur réseau). Réglable seulement après la prise en main. Test `la_centrale_choisit_ses_sources`. Textes de la Régie, Wiki (Réseaux), commentaires de `capitale.toml` mis à jour.
- **Citations de l'Ordre** : la réplique dorée des Bénédictrices sous le rôle de chaque bâtiment (D873) n'est plus affichée (choix provisoire : toutes, pas seulement celle de la Peseuse) ; les textes restent dans `fr.json` (`batiments.*.ordre`), et l'Ordre parle toujours dans le journal. Wiki mis à jour.
- **Bataille au dépôt des robots** : ce n'était pas les robots. Une vague de l'Essaim avait frappé la base en l'absence du joueur ; le serveur ne compte le combat qu'à l'action suivante, et le replay s'ouvrait tout seul pour tout nouveau combat. Il ne s'ouvre plus que pour un combat de moins de deux minutes (qui vient d'avoir lieu sous les yeux du joueur) ; les autres restent au journal et aux rapports (`Replay.svelte`).
- **« Excavation »** : le Centre d'exploitation minière s'appelle désormais **Excavation** (nom du bâtiment, répliques de la prise en main, freins, fiches, Wiki, commentaires), articles accordés au féminin (« l'Excavation », « ouvre-la », « Excavation retapée »). L'identifiant interne reste `foreuse`.
- Détails : la colonne Opérateurs ne compte plus que le CPU des opérateurs (celui de l'Aide de camp est dans Modules) ; une pompe qui ne consomme rien s'affiche « 0 MW » et non « −0 MW ».
- Vérifié : `cargo test` (464 moteur, 78 + 31 serveur), clippy, `npm run verifier`, `npm run build`, essai local.

**D882 · 10/12/2026 · Salle des machines : une colonne par étage, ses « Réglages », ses emplacements numérotés ; sources par ligne** — Demande de Jonathan (10/12), capture de la Centrale à l'appui : « la ligne des centrales est mal faite ; tu devrais avoir dans la ligne 1 une colonne Pompes et en dessous le 1er emplacement pour y mettre une pompe, tout en pouvant régler les paramètres de toutes les pompes de la ligne ».
- Chaque étage d'une ligne (Pompes, Chaudières, Turbines) est une colonne : en tête son nom, le nombre de pièces, sa capacité, sa barre et un bouton **Réglages** qui vaut pour toutes les pièces de l'étage de cette ligne ; dessous ses emplacements, chacun avec son numéro (« Emplacement 1 », « Emplacement 2 »…), puis l'emplacement fermé et son niveau (`Salle.svelte`).
- Les **Réglages** s'ouvrent dans le visiophone (sélection `etage`, `ReglagesEtage.svelte`) : pièces posées / emplacements, capacité ; **Pompes** : eau de la Capitale ou forage ; **Chaudières** : gaz de la Capitale ou combustible de l'Entrepôt, et l'ordre des combustibles de la ligne ; **Turbines** : elles suivent la puissance de la Centrale (mode et charge), bouton vers les réglages généraux.
- Les sources de D881 passent de la Centrale entière à **chaque ligne** (`Ligne::source_eau`, `Ligne::source_chaudieres` ; actions `choisir_eau` / `choisir_chaudieres` avec `ligne`). Le bloc « Sources » de l'onglet Puissance est retiré. Mêmes règles qu'en D881 : la Capitale seulement avec le réseau qui alimente la base, retour au forage / au combustible chargé sinon, réglable après la prise en main. Pendant la prise en main, les boutons Réglages sont grisés comme les pièces.
- Wiki (Réseaux), textes de la Régie, commentaires de `capitale.toml` mis à jour.
- Note : la capture de Jonathan montrait un bouton « Réglages » sur chaque carte et des cases « Emplacement libre » sous les pièces, qui ne sont pas dans le code de main (version d'un autre site ou d'une autre conversation) ; la disposition ci-dessus suit sa demande écrite.
- Vérifié : `cargo test` (464 moteur, 78 + 31 serveur), clippy, `npm run verifier`, `npm run build`, essai local à 1366.

**D883 · 10/12/2026 · Salle des machines selon la maquette de Jonathan** — Après D882, Jonathan : « non, ce n'est pas comme ça que je veux » ; sa capture était sa propre maquette (« c'est moi qui l'ai faite »), et il a choisi la disposition « grande carte Pompes ».
- Plus d'en-tête au-dessus des étages : chaque étage d'une ligne est une **grande carte** (photo, génération si toutes ses pièces sont de la même, « Pompes » / « Chaudières » / « Turbines », capacité totale, une ligne d'état : eau de la Capitale ou consommation des pompes, combustible des chaudières, MW des turbines ; « bride la ligne » en orange si l'étage freine) avec son bouton **Réglages**, qui ouvre les réglages de l'étage de D882 pour toutes ses pièces de la ligne.
- Dessous, dans un cadre, les **emplacements en petites cases carrées** : une pièce posée montre sa génération et sa capacité ; un emplacement vide « + Emplacement libre ». Un clic ouvre la pièce ou l'emplacement dans le visiophone, comme avant. Puis l'emplacement fermé et son niveau.
- Les flèches relient les grandes cartes ; la production reste au bout de la ligne, sous son titre. Mêmes cartes pendant la prise en main (boutons grisés). Wiki (Réseaux) mis à jour.
- Vérifié : `npm run verifier`, `npm run build`, essai local à 1366.

**D884 · 10/12/2026 · Salle des machines : la chaîne eau → vapeur → MW à l'écran, pose d'une pièce depuis l'Entrepôt, cases plus belles** — Jonathan (10/12) : « la pompe produit de l'eau, la chaudière utilise cette eau et un combustible pour produire de la vapeur et la turbine utilise cette vapeur pour faire des MW, mais j'ai pas l'impression que tu respectes ça » ; « les emplacements libres, j'arrive pas à mettre d'item pompe Gen I, puis la présentation est pas belle, améliore ».
- Le moteur respectait déjà la chaîne (vapeur = min(chaudières × charge, eau, turbines), 1 m³ d'eau → 1 t de vapeur, MW = vapeur × rendement des turbines) ; c'est l'écran qui ne la montrait pas. Chaque grande carte d'étage dit maintenant ce qu'elle **reçoit** et ce qu'elle **donne** : pompes ← le réseau de la Capitale ou du courant pour forer, → l'eau ; chaudières ← l'eau + le combustible (kg/h), → la vapeur ; turbines ← la vapeur, → les MW. Les flèches entre les cartes portent le débit et sa nature (eau en bleu, vapeur en blanc, électricité en jaune). La capacité « max » est celle du calcul (l'eau du réseau compte pour des pompes réglées sur la Capitale).
- **Pompe Gen I** : la fiche d'un emplacement ne proposait que les générations en stock ; elle les liste toutes, avec le stock et le niveau de Centrale requis (Gen I : Centrale niveau 1 ; la base d'essai est au niveau 0, d'où le blocage), et le lien d'achat. Une pompe, chaudière ou turbine de l'Entrepôt se pose aussi depuis sa fiche dans la barre rapide (« Poser dans la Centrale · ligne n, emplacement k », premier emplacement libre ; sinon on remplace depuis la salle des machines). Un emplacement de pompe vide sur une ligne réglée sur la Capitale ne dit plus « la ligne ne tourne pas sans elle ».
- **Présentation** : les emplacements sont des cases carrées sur trois colonnes, numérotées, illustrées par la photo de la pièce (génération, capacité) ; l'emplacement suivant, fermé, est une case avec son cadenas et son niveau.
- Wiki : nouvelle section **Centrale** (la chaîne, les cartes, la pose, les niveaux par génération).
- Vérifié : `npm run verifier`, `npm run build`, essai local à 1366 (fiche d'un emplacement de pompe vide).

**D885 · 10/12/2026 · Centrale : les emplacements libres n'ouvrent rien, on pose depuis l'inventaire en choisissant la ligne ; trait de ligne vert ou rouge** — Jonathan (10/12) : « les emplacements libres ne doivent pas pouvoir ouvrir de panneau et avoir de fonction. Normalement, je regarde mon inventaire, je clique sur l'item, ce qui m'ouvre son panneau, et là j'ai le choix d'où je l'active, ligne 1 ou autre selon les places dispo » ; « pas besoin de marquer « aucune pièce posée » » ; « le trait de la ligne 1 doit être vert si optimal, rouge si ne marche pas ».
- Un emplacement libre de la salle des machines n'est plus un bouton (case « + Emplacement libre », sans action) ; une pièce posée s'ouvre toujours d'un clic (la remplacer, la ranger).
- La fiche d'une pompe, chaudière ou turbine de l'inventaire propose **Activer dans la Centrale** : un bouton par ligne qui a une place libre à cet étage (« Ligne 1 · emplacement 1 »), grisé avec le compte à rebours si la ligne est en installation ; sinon « aucun emplacement libre ». Génération trop haute : le niveau de Centrale requis.
- « Aucune pièce posée » n'est plus écrit sur la carte d'un étage vide.
- Le trait à gauche de chaque ligne : **vert** si elle tourne au mieux (ses trois étages à égalité), **rouge** si elle ne tourne pas, orange entre les deux. L'équilibre se calcule maintenant d'après le calcul du moteur (l'eau du réseau compte pour des pompes réglées sur la Capitale), ce qui rend aussi « Performance 100 % » à une ligne sans pompe sur l'eau de la Capitale.
- Les cases passent à la ligne quand la colonne est étroite (fiche ouverte).
- Vérifié : `npm run verifier`, `npm run build`, essai local à 1366 (fiche de la pompe d'origine, trait vert).

**D886 · 10/12/2026 · Salle des machines : présentation des cartes d'étage** — Jonathan (10/12) : « travaille sur la présentation de ces informations ».
- Chaque carte d'étage se lit de haut en bas : le **bouton Réglages** passe sur la photo (en haut à droite) ; le nom de l'étage ; **ce qu'il donne en grand**, à la couleur de son flux (16,0 m³/h d'eau en bleu, 16,0 t/h de vapeur en blanc, 32,0 MW en jaune ; gris à l'arrêt) ; une **barre de charge** sur sa capacité (« 80 % de 20 m³/h », orange avec « bride la ligne » si l'étage freine) ; puis, sous un filet, **ce qu'il reçoit**.
- Les flèches entre les cartes ne portent plus que la nature du flux (eau, vapeur, électricité) à sa couleur : les chiffres sont sur les cartes.
- Vérifié : `npm run verifier`, `npm run build`, essai local à 1366.

**D887 · 10/12/2026 · Excavation : réglages de ligne et stockage à vider** — Jonathan (10/12) : « dans l excavation je devrai aussi avoir un bouton pour regler ce que la ligne excave, ce bouton doit ouvrir le panneau avec le choix sous-sol ou les minerai celons ou ce situe ma base et tout ce qui es produit par mon excavation doit aller dans son stockage a elle, et le joueur doit regulierement vider dans son entrepot ».
- Chaque ligne a un bouton **Réglages** sous sa carte d'entrée ; il ouvre dans le visiophone « Réglages de la ligne » : le sous-sol (roches brutes au hasard) puis les gisements de l'emplacement de la base (une roche chacun). La source en cours est marquée ; un autre choix demande validation, puis la ligne attend le délai de D838 (compte à rebours sous le bouton). Les boutons de source dans la ligne disparaissent. Le bouton est grisé pendant la prise en main.
- **Moteur** : en jeu libre, ce que fore l'Excavation va dans **son stockage** (clés « foreuse:roche », 800 kg au niveau 0, croissance du stockage des bâtiments), plus dans l'Entrepôt. Plein, elle s'arrête (frein « stockage plein ») et le temps s'arrête pile à ce moment. L'Entrepôt plein ne la freine plus. « Vider vers l'Entrepôt » (`vider` sur la foreuse, ou `vider_foreuse` de la prise en main) rend les roches et le minerai brut.
- La colonne de droite de la ligne devient **Stockage** : poids / capacité, barre de remplissage, les quatre roches principales, le bouton « Vider vers l'Entrepôt » et une alerte quand il est plein.
- Tests : quatre tests revus (les roches arrivent dans le stockage de l'Excavation), `trente_jours_jusqu_au_stockage_de_l_excavation_plein` (s'arrête plein, se vide). Wiki (Excavation) mis à jour.
- Vérifié : cargo fmt / clippy / test (464 + 5 + 78 + 31), wasm, `npm run verifier`, `npm run build`, essai local à 1366 (panneau des sources, vidage 18 kg → Entrepôt).

**D888 · 10/12/2026 · Superviseurs et Bastions dans le rail, pages de distribution** — Jonathan (10/12) : « j'aimerai que tu m'ajoute aussi Superviseur et Bastion au dessus de Métropole / capital. comme il y a beaucoup de superviseur et Bastion Actif/Reserve il faudra faire une page de distribution avec une partie qui met les proches de sa base. trouve des illustration graphique (image) en liens avec le theme pour illustrer tout ça ».
- **Rail** : deux vignettes au-dessus de Métro et Capitale, « Superv. » et « Bastion », après la prise en main. Elles ouvrent `/superviseurs` et `/bastions` (nouveau lieu `reseau`) ; la vignette Bastion reste allumée sur la page d'un bastion.
- **Page de distribution** (Distribution.svelte), une pour chaque sorte, avec deux onglets pour passer de l'une à l'autre : en-tête illustré (titre, rôle, compteurs) ; **Près de ta base** : les 4 plus proches, en grandes cartes ; puis **Tous**, du plus proche au plus loin, avec des filtres.
  - Superviseur : distance en km, coordonnées, état (relu au serveur chaque minute), panne ou prise par l'Essaim, « Ta base dans son rayon », bastions de sa région (ceux dont il est le plus proche), « Voir sur la carte ». Filtres : en service, endommagés, hors service.
  - Bastion : image selon son rôle (actif, grand nid, réserve ; grisée s'il est tombé), distance, statut à sa couleur du front, ravitaillement et état ; un clic ouvre sa page (D862). Filtres : actifs, réserve, grand nid, tombés.
- **Illustrations** : cinq images Pixabay (docs/IMAGES.md) : une tour et une station relais pour les Superviseurs ; une forteresse sur son piton, une citadelle et une forteresse au loin pour les Bastions. Choix provisoire : un Superviseur n'a pas de page à lui, sa carte montre tout.
- Wiki : section « Superviseurs et Bastions ».
- Vérifié : `npm run verifier`, `npm run build`, essai local à 1366 (les deux pages, clic vers le Bastion Écueil, aucune erreur en console).

**D889 · 10/12/2026 · Roches dans l'inventaire de la Raffinerie ; plus de livraison depuis la page d'un bastion** — Jonathan (10/12) : « la raffinerie a un probleme, l'inventaire devrai me proposer toute les roches a charger dedans. une fois qu'elle seront traiter sa deviendra des minerai qui iront dans son stockage et qu'il faudra vider vers l'entrepot » ; « je ne doit pas avoir d'option "livrer ou deposer au superviseur" dans la vue composant des bastion ».
- **Cause** : l'inventaire (barre du bas) ne listait pas la catégorie « roche » : les roches brutes vidées de l'Excavation (D887) ne s'y voyaient nulle part, pas même dans l'Entrepôt. Elles sont maintenant rangées juste après les ressources. Dans la Raffinerie, la barre propose donc toutes les roches de l'Entrepôt ; un clic ouvre leur fiche (« Charger dans Raffinerie », déjà en place depuis D572).
- Le moteur ne change pas : chaque ligne traite une roche chargée ; minerais et déchets restent dans le stockage de la Raffinerie, qu'on vide vers l'Entrepôt (D572). Le traitement n'alourdit pas le stockage (le reste se perd) : c'est au chargement que la place compte.
- **Page d'un bastion** : les boutons « Livrer » et « Déposer au Superviseur n » sont retirés ; seul « Nettoyer » reste pour un bastion infecté. La livraison part toujours de la vue Planète et des missions de la Capitale.
- Wiki (Raffinerie, Front) mis à jour.
- Vérifié : `npm run verifier`, `npm run build`, essai local à 1366 (14 roches dans la barre de la Raffinerie, 7 kg d'hématite chargés : la ligne tourne, Téidite et déchets dans son stockage ; page du Bastion Écueil sans bouton de livraison).

**D890 · 10/12/2026 · Les composants d'un bastion : Dépôt, Enceinte, Caserne ; plus de Murs** (demande de Jonathan).
- « Appelle le stockage du bastion : le Dépôt. » Il garde le carburant et les plaques (les plaques continuent de réparer le bastion, jusqu'à `plaques_h` par heure).
- « La batterie de tourelles sera l'Enceinte (même fonctionnement que Périmètre, des emplacements pour tourelles et un stockage pour munitions). » Sur la page, l'Enceinte montre ses emplacements (cases de tourelles avec leur génération) puis le stockage des munitions (`munitions_kg` du front). Les chiffres du moteur ne changent pas : les munitions restent dans l'état du bastion, elles sont seulement montrées dans l'Enceinte plutôt que dans le Dépôt.
- « Le Commandement : 50 opérateurs. » « Un bâtiment Caserne et à l'intérieur 100 Prédaciens (space marine). »
- « Les murs, ça ne doit pas exister » : le composant Murs est retiré ; la jauge de l'en-tête devient « État du bastion » (c'est `etat_pct`, inchangé), et « murs {v} % / h » devient « état {v} % / h ».
- Données : nouveau bloc `[garnison]` dans `donnees/front.toml` (`ReglesFront.garnison`, type `GarnisonBastion`) : `emplacements`, `tourelles` (liste d'objets tourelle), `operateurs`, `predaciens`. Test `la_garnison_d_un_bastion_tient_debout`.
- **Choix provisoires de Claude** : 12 emplacements, dont 10 posés (4 mitrailleuses Sol, 2 obus Sol, 2 lasers Sol, 2 mitrailleuses Air, toutes Gen II) ; la garnison ne joue pas encore dans le combat (la force d'un bastion reste celle de D862). Illustration de la Caserne : Pixabay 8655554 (docs/IMAGES.md) ; les opérateurs reprennent l'image du Commandement.
- Wiki (section Front) mis à jour.

**D891 · 10/12/2026 · Bâtiments d'État à niveau ; page d'un Superviseur** (demande de Jonathan).
- « Les Superviseurs doivent tous avoir une vue composant : on y voit les marchandises en transit, les taxes prélevées… tout cela via un bâtiment dédié à chaque fois, que la Capitale upgradera via ses projets planétaires. » « Les bâtiments des Superviseurs, de la Capitale, de la Métropole, des bastions, des zergs sont comme ceux du joueur : ils ont un niveau qui détermine combien on peut charger d'items, leurs pouvoirs. » « Caserne, Générateur, Commandement fonctionnent sur le même principe que des bâtiments classiques, comme l'Enceinte. »
- **Modèle** : chaque bâtiment d'État a un chantier de la Capitale (`chantiers.toml`) ; le niveau du chantier est celui du bâtiment, le même pour toute la planète, et son effet (`effet_base + effet_par_niveau × niveau`) est ce qu'il gagne. Moteur : `batiments_etat.rs` (`regles_front`, `regles_superviseurs`, `emplacements`), miroir client `lib/batimentsEtat.ts`.
- **Bastions** : Dépôt (capacité carburant et plaques, % ), Enceinte (capacité munitions % ; `emplacements_par_niveau` = 2 de plus par niveau), Générateur (`tenue_pct_h` en %), Commandement (opérateurs, 50 au niveau 0 ; `renfort_pct_h` suit leur nombre), Caserne (Prédaciens, 100 au niveau 0 ; chaque quart de garnison en plus retient 5 % de `pression_pct_h`, au plus 75 %). Les opérateurs et Prédaciens ne sont plus dans `[garnison]` : c'est l'effet de leurs chantiers. Chaque composant de la page montre « NIV n » et son pouvoir.
- **Superviseurs** : nouvelle page `/superviseur/N` (vue Composant, ouverte depuis la page de distribution) avec ses bâtiments : **Gare de transit** (les lots chez lui, vers quel bastion, coincés ou non ; `capacite_lots` = effet), **Douane** (les frais d'acheminement prélevés sur les dépôts des colons passés par lui en 24 h, nouveau champ `taxes_24h` de `/api/superviseurs` ; l'effet baisse `acheminement_tx_par_t_ku`), **Radar** (le chantier « radar » D224/D601), **Globe** (`reparation_pct_h` en %, appliqué par le serveur dans `superviseurs::etats`), **Émetteur** (le projet contre les vers, D828).
- Le serveur lit les niveaux des chantiers de la planète (`front::niveaux_chantiers`) pour faire avancer bastions et lots ; `logistique::avancer` reçoit ses règles.
- **Pas encore fait** : les bâtiments à niveau de la Capitale, des Métropoles et de l'Essaim (prochaine étape).
- Chiffres provisoires (Q-K125). Images : docs/IMAGES.md (D891). Wiki : « Bâtiments d'État ».

**D892 · 10/12/2026 · Bâtiments à niveau de la Capitale, des Métropoles et de l'Essaim** (suite de D891, « oui, continue »).
- **Capitale** : chaque usine de `capitale.toml` a son chantier `capitale_{id}` (Centrale, Station des eaux, Usine à gaz, Arsenal, Raffinerie) : sa production × effet % (100 + 20 par niveau). `logistique::repartir` reçoit les niveaux (moins de délestage des abonnés, plus de munitions et de carburant pour les lots des bastions). La page des Usines montre « NIV n » et les Remparts de la Capitale.
- **Métropoles** : le **Port des cargos** (`metropole_port`, −5 % par niveau) baisse les frais de port de tous les cargos dans `actions::frais_port` (ventes, achats, livraisons ; en plus de la ligue ; miroir client `fraisPort`). Les **Remparts** (`rempart`, +20 % par niveau) accélèrent la réparation des Métropoles et de la Capitale sabotées (`batiments_etat::regles_structure`, appliqué par le serveur dans `superviseurs::etats` et pour l'état de la Capitale dans la synchronisation du front). L'annuaire de la Métropole montre les deux, avec la taxe de l'Imperium.
- **Essaim** : nouvelle page `/couvee/N` (vue Composant d'une couvée, ouverte depuis la carte et la page d'un bastion) : ses organes au niveau de la couvée, qui grandit seule (D654) : **Cœur** (santé, repousse), **Couveuse** (sa horde, en cases), **Fosse des vagues** (la prochaine vague, D607), **Gardes**, **Mucus** (la rivalité entre Essaims, D847). Personne ne les améliore : l'Essaim n'est pas aidé par la Capitale.
- Non retenus pour l'instant : la taxe de l'Imperium et le stock d'exotique des Métropoles (trop d'endroits du jeu à reprendre) ; les bâtiments à niveau d'une Métropole sont communs à toute la planète, comme les autres chantiers.
- Chiffres provisoires (Q-K126). Wiki : « Bâtiments d'État ».

**D893 · 10/12/2026 · Cartes à 12 états dans le jeu : marée en 3 temps, barrages, forêt dense** (brief `docs/BRIEF-CARTES-12-ETATS.md` de la conversation Cartes, décisions D1000 à D1013).
- **Données** : les outils relisent `cartes-jeu/<planète>/` pour les 12 planètes (les lieux `retire` sont ignorés). `outils/grille-carte.mjs` écrit un paquet par planète, `donnees/grilles_<planète>.bin` (12 grilles saison × marée, la grille de rupture de chaque barrage pour chacun des 12 états, les 4 forêts denses), et `donnees/essais_cartes.json` (les 100 trajets de référence de chaque planète). `carte-planete.mjs`, `bastions.mjs` et `couverture-radar.mjs` refont cartes, bastions et radars : Teide change (base de départ, ruches, 23 Superviseurs, 33 bastions). Les anciennes grilles `grille_<planète>_<saison>[_maree].bin` sont retirées.
- Seules **Teide, Aliare et Celean** (les planètes ouvertes) sont dans le moteur et le WASM ; les 9 autres ne servent qu'aux tests, en attendant leur ouverture (Q-K128).
- **Marée en 3 temps** (D299, côtés A et B) : cycle de 24 h en miroir, 9 h de marée A, 3 h de mi-marée, 9 h de marée B, 3 h de mi-marée ; le changement de saison (lundi 0 h) tombe sur un début de marée A. Calculé par le serveur et le moteur (`marees.rs`, `Terrain { planete, saison, maree, barrages }`). La vue Planète affiche « Marée A », « Mi-marée » ou « Marée B » ; la radio et le journal disent lequel.
- **Trajets recalculés** à chaque changement de marée, de saison ou de barrage : un trajet au sol repart depuis le point atteint sur le meilleur chemin de la nouvelle carte (`flottes::suivre_la_maree`) ; sans chemin, la coupure de D695 (arrêt au bord, ou flotte prise dans l'eau jusqu'au changement qui libère sa case).
- **Barrages** (D1000, D1004) : un barrage endommagé l'est jusqu'à la fin de la saison ; les trajets au sol roulent alors sur sa grille de rupture au temps de marée du moment. Table `barrages_rompus` (migration 0035), lue dans `EtatBase.ruptures` avant chaque action et à la lecture de la base ; la vue Planète montre « Barrage n endommagé ». Panneau d'essai `/admin` : « Endommager le barrage n » et « Réparer les barrages ».
- **Forêt dense** de la saison (D1002, D1003, D1010) : une flotte au sol qui y est est cachée aux radars des Superviseurs (repérage et détection) ; elle y va 0,8 fois moins vite (poids des cases ×1,25), les trajets en tiennent compte.
- **Tests** : les 1 200 trajets de référence (100 par planète, aux états `_A` et `_mi`) retrouvent le coût des Cartes à 0,5 u près ; les emplacements du lancement et les lieux des 12 planètes restent joignables dans les 12 états avec ou sans barrage rompu ; recalcul en route ; barrage rompu ; forêt qui ralentit et cache.
- Vérifié : fmt, clippy et tests du workspace, WASM, `npm run verifier` (0 erreur, 0 avertissement), `npm run build`, essai local à 1366 (étiquette « Marée côté B », barrage 1 endommagé puis réparé depuis `/admin`, aucune erreur en console ni dans le journal du serveur).
- Choix provisoires (Q-K127, Q-K128). Wiki : « Carte au sol : saisons, marées, barrages, forêt dense ».
- **Pas encore fait** : l'attaque d'un barrage par les colons d'une autre planète (objet du marché noir, D1000) ; l'ouverture des 9 autres planètes ; une image de fond par temps de marée (A et B prennent l'image « marée », la mi-marée l'image sans marée).

**D894 · 10/12/2026 · Réponses de Jonathan sur les cartes à 12 états (Q-K127, Q-K128)** — Jonathan (10/12) : « oui pourquoi pas vitesse x0.8 pour commencer, on reglera apres. les vagues de l'essaim n'attendent pas la mi marée, au contraitre, les marai peuvent leur donnée de nouvelle cible. oui les barrages reste endommager jusqu'a la fin de la saison. ok pr la denomination. »
- **Forêt dense** : vitesse ×0,8 gardée pour commencer, à régler plus tard.
- **Vagues de l'Essaim** : elles **n'attendent plus la marée** (fin de D633 et du choix provisoire de D893). Au contraire, la marée peut leur **ouvrir de nouvelles cibles** : à chaque changement de marée, les bases qu'une couvée peut atteindre au sol changent. **À coder** (prochaine session) : retirer `combat::apres_maree`, faire partir la vague à l'heure, et revoir ses cibles possibles à chaque changement de marée.
- **Barrages** : endommagés jusqu'à la fin de la saison (comme codé en D893).
- **Dénomination** acceptée (compris : les noms provisoires des Métropoles d'Aurèle, Lazuria et Opaline, `<planète>_1` à `_3`, Q-K128 ; à confirmer).
- Restent ouverts : une image par temps de marée (Q-K127, point 4), le recalcul des trajets déjà lancés quand un barrage cède (point 5), l'ouverture des 9 autres planètes (Q-K128).

**D895 · 11/12/2026 · Les vagues de l'Essaim n'attendent plus la marée ; la marée leur donne leurs cibles** (code de D894, « poursuivons »).
- Une vague arrive `periode_s` après la précédente (ou `eclosion_delai_s` après l'éclosion d'un nid proche, D639), **sans attendre la marée** : `combat::apres_maree` est retiré (fin de la règle de D633 pour les vagues).
- **Sa ruche** (`combat::ruche_de_la_vague`) : parmi les ruches debout que la carte de l'instant d'arrivée (saison, marée, barrages endommagés, D893) relie à la base par le sol, celle dont la horde a le moins de chemin à faire. Seules les 3 plus proches à vol d'oiseau sont mesurées par le chemin (`CANDIDATES`, pour que le calcul reste léger dans le navigateur). Comme la marée ouvre et ferme des passages, la ruche qui attaque une base n'est pas la même à marée A et à marée B (test `la_maree_change_la_ruche_de_la_vague` sur les emplacements du lancement).
- Si un barrage cède avant l'arrivée et coupe la ruche prévue, la vague vient d'une ruche que le sol relie encore. Une ruche détruite avant l'arrivée arrête toujours la vague (D607).
- Nouvel outil `trajets::atteignable` (comme `relies`, en partant de la terre la plus proche pour une couvée née dans l'eau).
- Textes de la vue Planète et de la radio (« L'Essaim n'attend pas : la marée lui ouvre d'autres chemins ») et Wiki (« Carte au sol ») mis à jour.
- Choix provisoire (Q-K129) : sans ruche reliée à la base, la vague vient de la plus proche à vol d'oiseau.
- Vérifié : fmt, clippy et tests du workspace (476 tests du moteur), WASM, `npm run verifier` (0/0), `npm run build`, essai local à 1366 (nouveau texte de la marée, prochaine vague prévue par le serveur, aucune erreur).

**D896 · 11/12/2026 · Hordes de l'Essaim : produites par les couvées, visibles en marche, bastions actifs près du grand nid** (demande de Jonathan : « il faudrait que les unités soient produites par les bâtiments zerg, puis à partir d'un certain seuil que celles-ci attaquent, on les verrait sur la carte se déplacer vers leur cible, les attaques peuvent être aériennes avec que de la flotte aérienne ou des flottes terrestres. Les bastions actifs ne doivent être que ceux à proximité du nid principal, ils captent/attirent les attaques dans leur rayon. Les couvées isolées attaquent les joueurs dans leurs environs, mais en veillant à ce que leur vague soit à puissance plus ou moins gérable par le joueur »).
- **Production** (`moteur::hordes`, `[hordes]` de `front.toml`) : chaque couvée remplit sa Couveuse (D892) ; une horde est prête en `remplissage_s` (3 jours réels au niveau 1, 10 % plus vite par niveau). Le serveur (`serveur::hordes::avancer`, appelé à chaque lecture d'une base) lance la horde quand la couvée est pleine et qu'elle n'a pas déjà une horde en route ; les premières sorties sont étalées.
- **Aérienne ou terrestre** : une horde sur trois environ (tirage par ruche et par heure) est aérienne : seulement les unités volantes de la couvée, tout droit (`trajets::voler`), 250 u/h. Les autres sont terrestres : les unités au sol, sur le chemin de la carte du moment (saison, marée, barrages, D893), 150 u/h. Sans chemin au sol vers la cible, la horde part par les airs.
- **Bastions actifs** : un bastion `actif` ou `nid` n'est en service que s'il est à moins de `rayon_nid_u` (1300 u, 130 km) du grand nid (`hordes::proche_du_nid`, dans `front::en_service` et son miroir `front.ts`) ; les autres sont « en réserve ». Les replis gardent leur règle (D862).
- **Attraction** : un bastion en service attire les hordes des couvées à moins de `rayon_attraction_u` (600 u). Une horde arrivée lui ôte jusqu'à 6 % d'état (pour une horde de la force d'une vague du plus haut niveau ; ×0,5 s'il tient, ×0,25 avec le renfort des colons) : `front::synchroniser` applique les arrivées (`hordes::arrivees_bastions`). La pression continue des bastions (D861) est gardée.
- **Couvées isolées** : une couvée qu'aucun bastion n'attire attaque la base de colon la plus proche à moins de `portee_u` (800 u), hors prise en main, une horde à la fois par base ; une base dans le rayon d'un bastion actif est protégée. **À sa mesure** : le combat est rejoué contre la base telle qu'elle est (tourelles, gardes, bouclier) ; la horde est la plus grande (les nombres de la couvée mis à l'échelle) qui n'ôte pas plus de `degats_geres_pct` (5) points à la base, × `ratio_defense` (1), au moins `force_min` (1,5) de puissance. Elle devient la vague de la base (`EtatBase.vague` avec ses `unites` et `aerienne`) ; le moteur la joue à l'arrivée, détruire sa couvée avant l'arrêt l'arrête (D607).
- **Le moteur ne prévoit plus les vagues** : `combat::prevoir_vague`, `ruche_de_la_vague` et `CANDIDATES` (D895) sont retirés ; un nid qui éclôt devient une couvée qui produit des hordes au lieu de lancer une vague (`eclosion_delai_s` n'est plus utilisé).
- **Sur la carte** : `EtatBase.hordes` donne les hordes en marche sur la planète (deux jours au plus) ; la vue Planète les montre sur la couche Essaim (rond vert, pointillé pour une aérienne, rose quand elle vient sur ta base), avec leur chemin restant ; un clic ouvre leur fiche (unités, cible, arrivée, voie). Migration `0036_hordes_d896.sql` (table `hordes`, `couvees.sortie_le`).
- Textes de la marée et de la radio, Wiki (« Hordes de l'Essaim », « Carte au sol ») mis à jour.
- Chiffres PROVISOIRES (Q-K130).
- Vérifié : fmt, clippy et tests du workspace (482 tests du moteur, 8 des hordes), WASM, `npm run verifier` (0/0), `npm run build`, essai local à 1366 (6 hordes en marche sur la carte avec leur chemin, fiche d'une horde aérienne de 10 unités vers une base, bastions loin du grand nid en réserve, aucune erreur).

**D897 · 11/12/2026 · Essai : vignettes « Marché noir » et « Couvée » pour suivre leur production** (demande de Jonathan : « ajoute pour les besoins du développement un bâtiment marché noir et couvée au-dessus de Superviseur, pour que je voie la production se faire dans les couvées et que je te dise la liste des bâtiments qui la constituent »).
- **Serveur d'essai seulement** (comptes qui règlent le temps, D556) : deux vignettes au bord en pointillé orange, au-dessus de « Superv. » dans la colonne des lieux.
- **Couvée** : ouvre la page (D892) de la couvée de la carte, debout, la plus proche de la base. Un bloc « Production » y montre la Couveuse qui se remplit (jauge, temps restant, unités produites genre par genre « 3/8 »), la horde en marche (aérienne ou terrestre, cible, arrivée, unités) et toutes les couvées de la planète avec leur remplissage (lien vers chacune). Les données viennent du panneau d'essai (`/api/admin` : `couveuses`, lu toutes les 10 s).
- **Marché noir** : nouvelle page `/marche-noir` : le camp (photo, rôle), une place « Bâtiments du camp » en attente de la liste de Jonathan, les camps installés et à venir sur 30 jours (position, distance de la base, durée, découvert ou non, dénoncé), ce qu'il vend (prix, prohibé). `/api/admin` donne aussi `camps`.
- Attente : la liste des bâtiments de la couvée et du camp de marché noir (Jonathan).
- Vérifié : fmt, clippy, tests du serveur, `npm run verifier` (0/0), `npm run build`, essai local à 1366 (couvée 20 : Couveuse à 0 % après le départ de sa horde aérienne de 10 unités, liste des couvées ; 11 camps prévus, aucune erreur).

**D898 · 11/12/2026 · La page du bastion montre les hordes de l'Essaim qui marchent sur lui et les coups reçus** (suite de D896, « poursuis »).
- Nouveau bloc « Hordes de l'Essaim » sur la page du bastion : s'il attire les hordes (en service, rayon d'attraction) ou non (en réserve, loin du grand nid) ; les hordes en marche vers lui (aérienne ou terrestre, nombre d'unités, couvée, arrivée, lien vers la couvée) ; les hordes arrivées (2 jours, 10 au plus) avec les points d'état ôtés, ou « arrêtée » si sa couvée a été détruite avant.
- Serveur : la table `hordes` garde les dégâts de chaque horde sur son bastion (`degats`, migration `0037_coups_hordes_d898.sql`, qui oublie les hordes arrivées avant) ; `GET /api/front` donne `coups` pour chaque bastion.
- Constat sur l'essai local : une horde ôte peu à un bastion (−0,3 à −0,8 % pour 3 à 8 unités), face à une pression continue de −2,5 % / h : voir Q-K130 (6) et (7).
- Wiki (« Hordes de l'Essaim ») mis à jour.
- Vérifié : fmt, clippy, tests du serveur, `npm run verifier` (0/0), `npm run build`, essai local à 1366 (Bastion Contrefort : 5 hordes en approche, un coup reçu « −0,5 % d'état », aucune erreur).

**D899 · 11/12/2026 · Hordes plus faciles à suivre : fiche de la horde, fiche de la couvée, liste des Bastions** (« poursuis et améliore »).
- Vue Planète, fiche d'une horde : « Voir sa couvée » et « Voir le bastion » (s'il est sa cible) à la place de « Nécessite une flotte », qui ne voulait rien dire ici.
- Vue Planète, fiche d'une couvée : sa horde, si elle marche encore (aérienne ou terrestre, cible, arrivée).
- Liste des Bastions : « n hordes de l'Essaim en approche » sur la carte de chaque bastion visé.
- Durées des hordes en temps du jeu et temps réel, comme le reste de la vue Planète. L'adresse d'une couvée accepte les numéros des couvées nées d'un nid (jusqu'à 7 chiffres).
- Vérifié : `npm run verifier` (0/0), `npm run build`, essai local à 1366 (fiche d'une horde terrestre vers le Bastion Contrefort avec ses deux liens, « 5 hordes de l'Essaim en approche », aucune erreur).
- Site de test en ligne : la variable `COMPTES_TEMPS` n'y est pas posée, donc ni le panneau d'essai ni les vignettes de D897 n'y apparaissent ; à poser dans Coolify avec l'adresse du compte de Jonathan, sur son accord.
