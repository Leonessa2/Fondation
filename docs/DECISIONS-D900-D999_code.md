# Décisions D900 à D999 — Code

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.

**D900 · 11/12/2026 · Hordes au sol qui reprennent leur chemin quand un barrage cède ; test de parcours des hordes** (« poursuis »).
- Un barrage endommagé après le dernier tracé d'une horde au sol (colonne `hordes.trace_le`, migration `0038_hordes_retracees_d900.sql`) la fait repartir, depuis le point atteint, sur le meilleur chemin de la carte du moment vers sa cible (`moteur::hordes::retracer`) ; son arrivée suit, à la même vitesse. Avant, seuls les barrages déjà endommagés à son départ comptaient (comme la question 5 de Q-K127 pour les flottes).
- Une horde déjà devenue la vague d'une base et retracée depuis : la vague de la base prend sa nouvelle heure d'arrivée au passage suivant du colon.
- Sans chemin au sol depuis le point atteint, la horde garde l'ancien chemin (choix provisoire, Q-K131).
- Nouveau test de parcours `les_hordes_de_l_essaim` (serveur et base de données) : les couvées pleines lancent leurs hordes vers des bastions proches du grand nid ou des bases, les hordes arrivées sur les bastions sont comptées une fois avec leurs dégâts et rendues par `/api/front`, une horde retracée après un barrage endommagé, une horde vers la base devient sa vague avec ses unités. Test moteur `une_horde_reprend_son_chemin_la_ou_elle_est`.
- Vérifié : fmt, clippy, tests du workspace (serveur 81 + 32 parcours), WASM, essai local (migration 0038 passée, 5 hordes sur la carte, aucune erreur).

**D901 · 11/12/2026 · Couvées actives et inactives ; page « Couvées » comme celle des Bastions** (Jonathan : « la couvée doit avoir une page semblable à bastion, elle regroupe toutes les couvées, il faudra des couvées actives et d'autres inactives »).
- Une couvée est **active** quand elle a de quoi attaquer : un bastion en service qui l'attire (D896), ou la base d'un colon (hors prise en main) à sa portée et pas protégée par un bastion (`moteur::hordes::active`). Sinon elle est **inactive** : elle dort, sa Couveuse est en pause (colonne `couvees.pause_le`, migration `0039_couvees_inactives_d901.sql`) ; réveillée, elle reprend où elle en était (sa sortie est décalée du temps passé en pause). Choix provisoire, Q-K132.
- Nouvelle page `/couvees` (Distribution.svelte, sorte `couvees`) sur le modèle des Bastions : en-tête avec les compteurs actives / inactives / détruites, les 4 plus proches de la base, puis toutes par distance avec filtres (Toutes, Actives, Inactives, Détruites). Chaque carte : distance, niveau (ou « Née d'un nid »), état, horde en marche, jauge de Couveuse, santé ; un clic ouvre la couvée. Les inactives sont grisées.
- Pour l'instant page d'essai (comptes `COMPTES_TEMPS`) : la vignette « Couvée » du rail ouvre maintenant cette page au lieu d'une seule couvée, et un onglet « Couvées » s'ajoute à Superviseurs / Bastions. Les données viennent du panneau d'essai.
- Wiki (Hordes de l'Essaim) et tests : moteur `une_couvee_sans_cible_est_inactive`, parcours (les couvées en pause ne lancent rien). Vérifié à 1366 sur l'essai local : 26 actives, 18 inactives, aucune erreur.

**D902 · 11/12/2026 · Les bâtiments d'une couvée : Couveuse et ses reines, Essaimoir, Frontière** (Jonathan : « un bâtiment comme l'Excavation = Couveuse ; à la place des robots mineurs ce sont des reines fourmis, et selon le type de reine (reine de Teide, d'Aliare…) cela produit des larves de zerg de Teide, d'Aliare… ; un système de génération sur les reines : plus elles sont âgées, plus elles produisent. Le Spatioport c'est ??? : il détermine le nombre de flottes = hordes qu'elle peut avoir en même temps et la quantité d'unités dans ces flottes. Un bâtiment comme les enceintes = Frontière équipée de tourelles : Aiguillons pour les unités au sol, Sporuleurs pour les aériennes »).
- Nouveau module `moteur::couvees` et bloc `[couvee]` de `donnees/front.toml`. Les bâtiments sont au niveau de la couvée (elle grandit d'elle-même, D654).
- **Couveuse** (comme l'Excavation) : une place de reine au niveau 1, une de plus à chaque niveau (5 au niveau 5). Une reine naît quand sa place s'ouvre, elle est de l'Essaim de sa couvée (`reine` ajouté à chaque Essaim : Reine de Teide, d'Aliare, de Celean ; une couvée d'invasion a les reines de son Essaim) et prend une génération tous les 2 jours réels, de I à V ; elle pond 0,139 · 0,2 · 0,28 · 0,38 · 0,5 larve par heure selon sa génération. Le temps d'une horde = ses unités ÷ les larves de toutes les reines. Cela remplace `remplissage_s` et `couveuse_par_niveau` de D896.
- **Essaimoir** (nom provisoire de l'équivalent du Spatioport, Q-K133) : hordes en marche en même temps, 1 aux niveaux 1–2, 2 aux niveaux 3–4, 3 au niveau 5 ; unités par horde, 10 au niveau 1 puis 5 de plus à chaque niveau (30 au niveau 5). Le mélange des genres reste celui de la couvée à son niveau, porté à ce nombre. Une couvée de niveau 1 pond sa horde de 10 en 3 jours réels (comme avant) ; au niveau 5, une horde de 30 en 20 h environ. La référence des dégâts sur un bastion devient la horde complète du plus haut niveau.
- **Frontière** (comme le Périmètre) : Aiguillons (perçants, contre le sol), un au niveau 1 puis un de plus à chaque niveau ; Sporuleurs (normaux, contre les airs), un de plus à chaque niveau à partir du niveau 2. Puissance 15 (une tourelle du vieux stock), armure moyenne : ils se battent dans le combat d'une flotte contre la couvée. Trois véhicules armés battent toujours une couvée de niveau 1 (test gardé).
- Page d'une couvée : « Bâtiments et organes » = Couveuse (une case par reine avec sa génération, les places à venir grisées, le nom de la reine), Essaimoir (hordes en marche / maximum, genres mêlés), Frontière (Aiguillons ×n, Sporuleurs ×n), puis les organes Cœur, Gardes, Mucus. La Fosse des vagues (D607) disparaît, remplacée par l'Essaimoir. Panneau d'essai : une couvée peut avoir plusieurs hordes en marche (`Couveuse.hordes`).
- Images provisoires (photos d'unités de l'Essaim existantes) pour les reines, l'Essaimoir, les Aiguillons et les Sporuleurs, à remplacer par des illustrations trouvées en ligne.
- Wiki (Hordes de l'Essaim) à jour. Tests : moteur `les_reines_vieillissent_et_pondent_plus` (488), serveur 81 + 32 parcours. Vérifié à 1366 sur l'essai local, couvée de niveau 5 : 5 reines (générations V à I), 1,9 larve par heure, 3 hordes de 30, 5 Aiguillons et 4 Sporuleurs.

**D903 · 11/12/2026 · Couvée faite de ses bâtiments (Extracteur, Bassin génétique, sans Cœur) ; reines Gén. II au plus ; un même schéma de bâtiments par race** (Jonathan : « un Bassin génétique qui consomme des larves et de la biomasse ; un Extracteur qui produit de la biomasse ; pas de Cœur, la couvée fonctionne sur le même principe que la base ou le bastion : elle est constituée de bâtiments-zerg qui ont chacun une barre d'état de fonctionnement et une barre de dégâts, et la couvée a une barre qui est la somme de sa barre de fonctionnement et une barre somme de dégâts » ; « Bâtiments-Véhicule = Châssis-Véhicule, Composants de véhicule = Bâtiments-Véhicule » ; huit familles : Véhicule, Colonie, Capitale, Métropole, Bastion, Superviseur, Couvée, Marché noir ; « les objets s'utilisent dans les composants d'un bâtiment-véhicule : sauf rare exception, un androïde ne pourra être activé que dans un poste de commande / navigation » ; « Modules = items qui ajoutent une fonction à un bâtiment » ; « pour le bien du développement, contente-toi de Gen. 2 max » ; « tous les bâtiments d'une même race sont sur le même schéma : dépôt d'une colonie = entrepôt de bastion = soute d'un véhicule = réserve d'une métropole = stockage d'une capitale ; une tourelle peut aller dans le périmètre d'une colonie, l'enceinte d'un bastion… ; les autres races comme les zergs et les protoss peuvent avoir un fonctionnement différent »).
- **Bâtiments-Couvée** (`moteur::couvees`) : Extracteur, Couveuse, Bassin génétique, Essaimoir, Frontière. L'**Extracteur** produit la biomasse (0,4 par heure au niveau 1, + 0,3 par niveau). Le **Bassin génétique** fait une unité d'une larve et de 2 de biomasse, au plus 0,2 par heure au niveau 1 (+ 0,2 par niveau) : la couvée produit au rythme du plus lent des trois (larves, biomasse ÷ 2, Bassin). Une horde de l'Essaimoir part quand le Bassin l'a faite (`remplissage_s` tient compte des trois). Niveau 1 : 10 unités en 3 jours réels (les reines décident) ; niveau 5 : 30 unités en 37 h 30 (la biomasse décide).
- **Reines : génération II au plus** pendant le développement (`larves_h = [0.139, 0.2]`). Choix provisoire : la consigne « Gen. 2 max » est appliquée à ce que Code construit maintenant ; les Gen. III à V déjà dans le jeu (robots, androïdes, tourelles) ne sont pas retirées sans l'accord de Jonathan (Q-K134).
- **Pas de Cœur** : les dégâts de la couvée (sa santé partagée, D682) se répartissent sur ses bâtiments selon `poids_degats` (la Frontière, devant, ×2 ; aucun au-delà de 100 %, le surplus aux autres), leur moyenne étant celle de la couvée. Chaque bâtiment a sa **barre de fonctionnement** (100 − dégâts ; pour le Bassin, ce qu'il fait de ce qu'il ferait intact) et sa **barre de dégâts** ; la couvée a les deux barres, moyennes de ses bâtiments. Un bâtiment abîmé produit d'autant moins ; les Aiguillons et Sporuleurs encore debout suivent les dégâts de la Frontière, dans le combat aussi. Les organes Cœur, Gardes, Mucus et la Fosse quittent la page (les gardes restent au combat, nommés dans la Frontière ; la rivalité entre Essaims reste une règle, D847).
- Pages : couvée (« État de la couvée » : Fonctionnement et Dégâts ; « Bâtiments de la couvée » avec les deux barres chacun, les reines, les tourelles debout), page Couvées (Fonctionnement et Dégâts au lieu de Santé).
- **Wiki** : nouvelle section « Un même schéma par race » (les huit familles, les objets dans le bâtiment qui les accepte, les modules, et un tableau rôle par rôle : Commandement, Énergie, Stockage, Défense, Extraction, Fabrication, Départ, Personnel, Détection, Réparation, Commerce, de la Colonie à la Couvée) ; « Bâtiments-Véhicule » (types) devient **Châssis-Véhicule**, « Composants de véhicule » devient **Bâtiments-Véhicule** ; hordes et couvées à jour. Les noms d'interface du jeu ne changent pas (charte D872–D874) : Réserve (Métropole) et Stockage (Capitale) sont notés « à venir ».
- Tests : moteur `les_degats_de_la_couvee_vont_a_ses_batiments` et génération II au plus (491) ; serveur 81 + 32 parcours. Vérifié à 1366 sur l'essai local : une couvée de niveau 2 abîmée à 30 % (base d'essai) a Frontière 50 %, les autres 25 %, fonctionnement 68 %, 1 Aiguillon debout ; Wiki sans erreur.

**D904 · 11/12/2026 · Génération II au plus, partout** (Jonathan, en réponse à Q-K134 4) : « Oui, Gen. 2 partout »).
- Données : les Gen III à V quittent le jeu. Centrale (`[[generation]]` : d'origine, Gen I, Gen II), ROBX (Gen I et II), baies (`baie_gpu = [4, 8]`), androïdes (`androide_cpu = [2, 4]`, apports et Navigation sans les Gen III à V), tourelles (puissance 15 / 30 / 45, prix Gen I et II), objets `pompe|chaudiere|turbine|robx|baie|androide_3..5` retirés, garnison des bastions en Gen II. Les valeurs d'avant sont gardées en commentaire dans les données.
- Fusionneur : `generation_max = 2` ; dix objets d'origine donnent une Gen II (saut 2 gardé), un Gen I ne se fusionne plus. Nucléaire : une chaudière Gen II suffit (avant Gen IV), PROVISOIRE (Q-K135).
- Bases existantes : `VERSION_ETAT` 11, `EtatBase::ramener_a_la_gen_2` ramène à la Gen II tout ce qui était au-dessus (Entrepôt et stocks des bâtiments, commandes livrées, tourelles du Périmètre, modules, plan du Fusionneur, recettes, véhicules du hangar et des flottes, soutes, équipements de la Centrale, robots, baies, androïdes, maintenance), les quantités s'additionnant. Migration 0040 : annonces du Comptoir, stock du Centre de recyclage et lots de la logistique.
- Wiki (note « Génération II au plus » dans « Un même schéma par race », tourelles Gen I et II), textes ; les noms « Gen III » à « Gen V » restent dans `jeu.generations` (affichage seulement).
- Tests : moteur 492 (`les_gen_3_a_5_deviennent_des_gen_2`, Fusionneur, tourelles, nucléaire Gen II), serveur 81 + 32. Essai local à 1366 : Wiki et Centrale sans erreur.

**D905 · 11/12/2026 · La Centrale : pompe → chaudière → turbine, et les abonnements ligne par ligne** (Jonathan : « il faut signifier par l'intermédiaire d'un bouton que le joueur utilise l'abonnement sur cette ligne » ; sans abonnement, la pompe produit de l'eau, la chaudière en chauffe au plus sa capacité (« si 11 arrivaient, elle ne pourrait pas utiliser le m³ supplémentaire ») en consommant du carburant selon le combustible, et fait de la vapeur (10 m³ → 22) ; la turbine en consomme au plus 20 (« 2 ne sont pas utilisés ») ; « deux turbines : l'entrée est répartie également, 22 → 11 chacune » ; l'abonnement à l'eau donne de l'eau (exemple 50), les pompes produisent en plus ou peuvent être désactivées, et elle se répartit entre les lignes pour compléter ; l'abonnement au gaz alimente les chaudières, sans changer leur production ; l'abonnement électrique donne des MW en plus de la production des lignes).
- Moteur (`energie::calculer_avec`) : la chaudière chauffe au plus `chaudiere_m3h` d'eau (l'eau en trop ne sert à rien), brûle son combustible pour chaque m³ (`kg_par_t` se lit désormais par m³ d'eau ; mêmes quantités qu'avant) et fait `vapeur_par_m3` t de vapeur ; les turbines se partagent la vapeur **à parts égales**, chacune en prend au plus `turbine_th`, le reste est perdu (`vapeur_utilisee_th`). Avant, la ligne tournait au rythme de l'étage le plus faible, sans perte. Données PROVISOIRES (Q-K136) : 2,2 t de vapeur par m³ ; turbines d'origine 40 t/h, Gen I 80, Gen II 128 ; MW par tonne 1 / 1 / 1,1 : une ligne d'une génération donne les mêmes MW qu'avant (40, 80, 140,8).
- **Eau de l'abonnement** : 50 m³/h en tout (avant, 20 par ligne, qui remplaçaient les pompes), partagés entre les lignes qui l'utilisent pour compléter l'eau de leurs pompes (`energie::repartir` : la ligne à qui il manque le moins est servie en entier, le reste se partage). Les pompes d'une ligne peuvent être arrêtées (`Ligne::pompes_arretees`, action `ArreterPompes`) : la ligne ne prend que l'eau de l'abonnement, sans courant pour les pompes.
- **Gaz de l'abonnement** : 300 kg/h (de quoi chauffer 100 m³/h) pour les chaudières des lignes qui l'utilisent ; au-delà, ou quand la Capitale déleste, le gaz chargé dans la Centrale. Les chaudières ne chauffent pas plus d'eau pour autant. **Électricité** : ses MW s'ajoutent à ceux des lignes (déjà le cas).
- Salle des machines : en tête de chaque ligne, trois boutons à voyant, « Abonnement eau » (avec ce que la ligne en reçoit), « Abonnement gaz » et « Pompes en marche / arrêtées », allumés quand la ligne utilise l'abonnement ; un clic l'en retire ou l'y branche (« … : aucun abonnement » et grisé sans abonnement). Au-dessus des lignes : « Abonnement électricité : +20 MW, en plus de la production des lignes ». Chaque étage donne son chiffre (eau, vapeur, MW), sa charge (eau des pompes et de l'abonnement, eau chauffée, vapeur prise par les turbines) et ce qu'il reçoit (avec l'eau de l'abonnement, la vapeur perdue). Le Réglages de l'étage des pompes a aussi la marche des pompes. Régie des réseaux, fiches et Wiki à jour.
- Tests : moteur 494 (`l_eau_de_l_abonnement_complete_les_lignes`, `deux_turbines_se_partagent_la_vapeur`, lignes en étages, gaz au-delà de l'abonnement), serveur 81 + 32. Essai local à 1366 : pompes arrêtées, l'abonnement donne les 16 m³/h de la ligne ; aucune erreur.

**D906 · 11/12/2026 · Salle des machines : la part de chaque abonnement réglée ligne par ligne, une ligne qui les résume, les pièces dans leur carte** (Jonathan : « il me faut une ligne qui résume les abonnements actifs par colonne avec ce qu'on reçoit et ce qu'on consomme ; pour chaque ligne, dans chaque colonne concernée, par exemple la colonne pompes, un encart dédié à l'abonnement eau avec le réglage de combien je veux allouer par rapport à la capacité que me permet mon abonnement ; les items que je mets doivent aller dans l'encart pompes, actuellement ils sont en dehors, et le bouton marche/arrêt doit être présent ; retire le bouton "d'origine" »).
- Moteur : `Ligne::abo_eau_m3h` et `Ligne::abo_gaz_kg_h` (la part réservée à la ligne) remplacent `source_eau` et `source_chaudieres` ; action `AllouerAbonnement { ligne, reseau, quantite }` (`reseaux::allouer`) : refusée sans abonnement en cours (au-dessus de 0), ramenée à ce que les autres lignes laissent de l'abonnement. `ChoisirEau` et `ChoisirChaudieres` disparaissent. L'eau de l'abonnement complète celle des pompes, au plus la part de la ligne (si la Capitale déleste, chaque part baisse d'autant ; `energie::repartir` retiré). Le gaz : la ligne prend l'abonnement au plus sa part, le reste au gaz chargé dans la Centrale. `CalculLigne::gaz_reseau_kg_h` (le gaz de l'abonnement que brûle la ligne).
- Salle des machines : en haut, une ligne « Abonnements » alignée sur les colonnes : Abonnement eau sous les pompes, gaz sous les chaudières, électricité sous les turbines, chacun avec un voyant et ce qu'on reçoit, ce qui est réservé aux lignes, ce qu'on consomme (« Aucun abonnement » sinon). Dans chaque ligne, un encart sous la carte des pompes (eau) et sous celle des chaudières (gaz) : un curseur règle la part de la ligne (0 à ce que laissent les autres lignes, envoyé au lâcher), puis ce que la ligne en reçoit et la capacité de l'abonnement. Les cases des pièces sont dans la carte de leur étage ; la carte des pompes a « En marche / Arrêtées ». L'étiquette de génération sur la photo de l'étage (« D'origine ») est retirée ; la génération reste sur chaque case. Les trois boutons en tête de ligne (D905) sont retirés ; le Réglages de l'étage renvoie aux encarts.
- Wiki (Centrale, Réseaux), textes, fiche d'une pièce à jour.
- Tests : moteur 491 (`la_centrale_se_partage_les_abonnements` : refus sans abonnement, part plafonnée, pompes arrêtées, gaz puis charbon ; `l_eau_de_l_abonnement_complete_les_lignes` : deux lignes à 25, une ligne sans part, délestage), serveur 81 + 32. Essai local à 1366 : part de 20 m³/h sur la ligne 1 (pompes arrêtées) → elle reçoit 16 m³/h, le résumé affiche « Reçoit 50 · Réservé aux lignes 20 · Consomme 16 » ; aucune erreur.

**D907 · 11/12/2026 · Couper le combustible des chaudières ; les encarts d'abonnement seulement avec un abonnement** (Jonathan : « pour la chaudière je dois pouvoir couper l'alimentation en carburant ; le réglage de l'abonnement dans la colonne dépend de si j'ai un abonnement actif ou pas »).
- Moteur : `Ligne::combustible_coupe`, action `CouperCombustible { ligne, coupe }`. Coupé, les chaudières de la ligne ne prennent plus le combustible chargé dans la Centrale, seulement le gaz de l'abonnement, au plus la part de la ligne (moins si la Capitale déleste) : la ligne chauffe l'eau que ce gaz permet (l'exposant du combustible pris en compte), et s'arrête sans part. Les chaudières d'origine, qui se passent de combustible, tournent toujours.
- Salle des machines : la carte des chaudières a « Combustible ouvert / Combustible coupé » (orange quand coupé), comme la marche des pompes ; « Reçoit » dit « combustible coupé ». Les encarts « Abonnement eau » et « Abonnement gaz » n'apparaissent qu'avec un abonnement en cours (ou le programme d'aide pour l'eau). Wiki à jour.
- Tests : moteur 492 (`la_ligne_coupe_son_combustible` : ouvert, le charbon ; coupé sans part, à l'arrêt ; coupé avec 6 kg/h de gaz, la ligne tourne au rythme de ce gaz sans rien prendre au stock), serveur 81 + 32.

**D908 · 11/12/2026 · La Centrale en sous-pages : Machines (résumé), Pompes, Chaudières, Turbines** (Jonathan : « l'affichage est trop complexe à comprendre, on va faire des sous-pages : Machines sera un résumé des lignes, et on ajoute Pompes, Chaudières et Turbines ; dans Pompes, toutes les lignes mais seulement la colonne pompes, même principe pour Chaudières et Turbines ; je ne dois pas voir "En acheter à la Métropole" dans l'inventaire ; la sous-page Outils disparaît, on intègre une ligne Modules à chaque sous-page ; la sous-page Combustible est supprimée, ce qu'il y a dedans va dans Chaudières »).
- Onglets de la Centrale : Machines, Pompes, Chaudières, Turbines, Puissance, Niveau (Combustible et Outils retirés ; le point orange « moins d'une heure de combustible » passe sur Chaudières).
- **Machines** : les trois abonnements côte à côte (reçoit, réservé aux lignes, consomme), puis une carte par ligne : nom, état, performance et ce qui la bride, puis Pompes › Chaudières › Turbines (ce que donne l'étage et sa charge ; un clic ouvre sa sous-page) et les MW nets.
- **Pompes / Chaudières / Turbines** : l'abonnement de la colonne (eau, gaz, électricité), puis toutes les lignes côte à côte avec la seule carte de l'étage (emplacements, Réglages, marche des pompes ou combustible ouvert/coupé, encart de l'abonnement). Chaudières a aussi le panneau Combustible (stock, ordre de priorité) et le bouton des réglages de la ligne. La prise en main garde la salle entière (elle n'a pas d'onglets).
- **Modules** : le panneau des outils de la Centrale, renommé « Modules », sur Machines et sur chaque sous-page d'étage.
- Inventaire : plus de lien « En acheter à la Métropole » quand la Centrale n'a plus de combustible (la note reste).
- Wiki à jour. Vérifié sur l'essai local à 1366 : les six onglets, Machines, Pompes (abonnement eau, carte des pompes), Chaudières (abonnement gaz, combustible ouvert/coupé, Combustible puis Modules), Turbines ; aucune erreur.

**D909 · 11/12/2026 · Chaudières et Turbines : ce qui est envoyé à l'étage, ligne par ligne** (Jonathan : « pour la sous-page Chaudières, que chaque ligne ait à l'intérieur une colonne qui montre combien d'eau et de combustible, ainsi que lequel, lui est envoyé ; même principe pour Turbines »).
- Sur les sous-pages Chaudières et Turbines, chaque ligne a une colonne « Envoyé à l'étage » à gauche de la carte de l'étage (les lignes passent à 520 px de large au moins).
- Chaudières : l'eau (m³/h, dont pompes et abonnement), le combustible brûlé (kg/h, son nom, et d'où il vient : abonnement au gaz et Centrale, ou « chargé dans la Centrale ») ; « Coupé » ou « Aucun » sinon, avec « Sans combustible » si des chaudières sont à sec.
- Turbines : la vapeur reçue (t/h) et la part de chaque turbine (« 19,8 t/h par turbine (1) »), ce que les turbines prennent, et la vapeur perdue.
- Wiki à jour. Vérifié sur l'essai local à 1366 : Chaudières « Eau 9,0 m³/h (pompes 0,0 · abonnement 9,0), Combustible 2,8 kg/h Charbon, chargé dans la Centrale » ; Turbines « Vapeur 19,8 t/h, 19,8 par turbine (1), prise 19,8 » ; aucune erreur.

**D910 · 11/12/2026 · Fiche d'une pièce posée : seulement « Retirer » ; mise en page des sous-pages d'étage** (Jonathan : « quand je clique l'emplacement 1, le panneau doit me proposer de la retirer (pas de la remplacer par…, ni d'acheter à Agency, aller à la Métropole…) ; améliore la mise en page des sous-pages Chaudières, Pompes, Turbines »).
- Fiche d'une pièce posée dans une ligne de la Centrale : génération, capacité et « Retirer vers l'Entrepôt » (et le délai d'installation s'il court). Plus de liste « Remplacer par », de comparaison, de boutique Agency ni de lien « Aller à la Métropole ». Un emplacement vide garde la pose depuis l'inventaire (D885).
- Sous-pages Pompes, Chaudières, Turbines : une ligne par rangée. À gauche ce qui alimente l'étage (« Envoyé à l'étage », D909, puis l'encart de l'abonnement) ; à droite la carte de l'étage couchée : la photo et les chiffres (ce qu'il donne, sa charge, ce qu'il reçoit), puis ses emplacements et sa marche (pompes) ou son combustible (chaudières).
- Question ouverte (Q-K138) : « l'emplacement 1 devrait contenir une chaudière Gen I et pas d'origine » — la ligne de départ est d'origine (D317, 39 MW, la chaudière d'origine se passe presque de combustible) ; passer à une ligne Gen I change l'équilibre du départ : en attente de la réponse de Jonathan.
- Wiki à jour. Vérifié sur l'essai local à 1366 : Chaudières, Pompes, Turbines ; fiche d'une turbine posée = Génération, Capacité, Retirer ; aucune erreur.

**D911 · 11/12/2026 · Départ en Gen I, plus de pièces de Centrale d'origine** (Jonathan, réponse à Q-K138 : « départ en Gen I, supprime d'origine »).
- Données : `pompe_0`, `chaudiere_0`, `turbine_0` quittent le jeu (`objets.toml`) ; la génération 0 de la Centrale reste dans `centrale.toml` pour garder les numéros, sans pièce. Gen I dès le niveau 0 de la Centrale (avant, niveau 1). Le robot d'entretien `robx_0` (prise en main) n'est pas une pièce de Centrale : il reste.
- Base neuve : ligne Gen I (pompe 40 m³/h, chaudière 40 m³/h, turbine 80 t/h : 78 MW nets à pleine charge, 160 kg de charbon par heure ; à mi-charge, 43 MW pour environ 65 kg/h). Arrivée d'un joueur : la Centrale arrive pleine, 1 t de charbon (avant 400 kg), à mi-charge comme avant. PROVISOIRE (Q-K139).
- Bases existantes : `VERSION_ETAT` 12, `EtatBase::relever_l_origine` : pièces d'origine posées → Gen I, rangées (Entrepôt, bâtiments, flottes, commandes livrées…) → Gen I ; `ramener_a_la_gen_2` (D904) et elle partagent `changer_objets`. Migration 0041 : Comptoir, Centre de recyclage, logistique.
- Fusionneur : plus d'objets d'origine ; 10 Gen I → 1 Gen II (`saut` = 1). PROVISOIRE (Q-K139).
- La règle de la chaudière d'origine (D535 : un dixième du combustible, tourne sans) reste dans le moteur, éprouvée par un test sur une ligne construite.
- Wiki (générations, Fusionneur). Tests : moteur 493 (`la_ligne_de_depart_est_gen_1`, `les_pieces_d_origine_deviennent_des_gen_1`, ligne de départ 78 MW et 160 kg/h, lignes en étages Gen I 86 MW, Fusionneur Gen I → Gen II), serveur 81 + 32. Essai local : la base d'essai a ses pompe et turbine en Gen I, la chaudière qu'elle avait retirée est une Chaudière Gen I dans l'inventaire.

**D912 · 11/12/2026 · Chaudières : une boîte par envoyeur, et le réglage de l'ordre des combustibles** (Jonathan : « pour la chaudière, dans la colonne "Envoyé à l'étage", fais plutôt une boîte avec ce qu'envoient les pompes et une autre avec le combustible, au moins c'est bien dissocié et on sait qui envoie quoi ; dans la boîte combustible, un bouton Réglages pour ouvrir un panneau qui permet de régler l'ordre de priorité de consommation »).
- Sous-page Chaudières, à gauche de chaque ligne : « Envoyé par les pompes » (m³/h d'eau, dont pompes et abonnement) et « Combustible » (lequel, combien, d'où ; « Coupé » ou « Aucun » sinon ; l'ordre suivi : celui de la Centrale ou celui de la ligne) avec un bouton « Réglages » qui ouvre l'ordre de priorité des combustibles de la ligne (le panneau existant). Le bouton des réglages de la ligne en bas de la carte quitte la sous-page (il reste dans la salle entière de la prise en main).
- Sous-page Turbines : « Envoyé par les chaudières » (t/h de vapeur, la part de chaque turbine, ce qu'elles prennent, la vapeur perdue).
- Wiki à jour. Vérifié sur l'essai local à 1366 : les deux boîtes, « Réglages » ouvre le panneau Combustibles de la ligne 1 ; aucune erreur.

**D913 · 11/12/2026 · Centrale : réglages généraux sur Machines seulement, pose depuis l'inventaire de la bonne sous-page ; Tour de drones retirée** (Jonathan : « réglages généraux ne doit être présent que sur la page Machines » ; « je ne dois pas pouvoir cliquer sur emplacement libre et celui-ci ne doit pas m'ouvrir de panneau poser ; la bonne façon de faire est d'avoir l'item dispo dans l'inventaire, je clique sur l'item, celle-ci ouvre le panneau et je l'active dans la chaudière » ; « l'inventaire ne doit me proposer des items que quand je suis sur la bonne page […] Inventaire doit me proposer l'item chaudière Gen I quand je suis sur la page Chaudières car c'est là où elle va » ; « tu peux supprimer tour de drones pour l'instant »).
- « Réglages généraux » : le bouton de la salle des machines n'est plus que sur Machines (et dans la salle entière de la prise en main) ; le lien du panneau Combustible et le bouton du panneau d'étage des turbines sont retirés des sous-pages.
- Emplacement libre : toujours une case inerte ; la fiche d'une case vide ne propose plus de poser, de comparer ni d'acheter (la comparaison avant/après de D537 quitte la fiche). Retirer une pièce ferme sa fiche.
- Inventaire de la Centrale (`ui.onglet`, tenu par Batiment.svelte) : pompes sur Pompes, chaudières et combustibles sur Chaudières, turbines sur Turbines, outils et modules sur Machines et les trois étages ; rien sur Puissance et Niveau. Message vide : « Rien dans l'Entrepôt ne se pose sur cette page. » Pendant la prise en main (sans onglets), rien ne change.
- Tour de drones retirée de l'interface pour l'instant : ni dans la barre des bâtiments, ni à son adresse, ni dans la recherche. Le moteur la garde (elle reviendra sans migration).
- Wiki à jour. Vérifié sur l'essai local à 1366 : « Réglages généraux » seulement sur Machines ; inventaire vide sur Machines, Pompes et Turbines, « Chaudière Gen I » sur Chaudières ; activée dans la ligne 1 depuis sa fiche, puis retirée (fiche fermée, case libre inerte, la chaudière revient dans l'inventaire de Chaudières) ; plus de Tour de drones ; aucune erreur.

**D914 · 11/12/2026 · Chaudières : Activé / Désactivé dans la boîte Combustible, stockage de combustible ravitaillé à la main ; plus aucun renvoi vers la Métropole dans le panneau** (Jonathan : « dans la sous-page Chaudières, dans la partie Combustible de la ligne 1, je dois avoir le bouton activer ou désactiver » ; « dans la catégorie Combustible sous la salle des machines, cet emplacement doit être un stockage que les lignes de chaudières consomment et qu'il faut ravitailler manuellement » ; « je ne dois jamais avoir de bouton, quel qu'il soit, qui m'oriente vers les infrastructures de la Métropole dans le panneau : pas de "en acheter chez LePlein" etc. ni de "aller à la Métropole" ; recherche et corrige »).
- Boîte « Combustible » de chaque ligne (sous-page Chaudières) : boutons « Activé » / « Désactivé » (la coupure de D907, qui quitte la carte des chaudières ; elle reste sous la carte dans la salle entière de la prise en main).
- Panneau « Stockage de combustible » (sous-page Chaudières) : une case par combustible avec son stock, ce que les lignes en brûlent et combien de temps il tient, ce qui attend à l'Entrepôt, et un bouton « Ravitailler » (tout ce que l'Entrepôt en a, dans la limite de la place) ; un clic sur la case ouvre sa fiche (charger, renvoyer à l'Entrepôt). Le moteur ne remplissait déjà rien tout seul (seule l'action `AjouterCombustible` remplit le stock) : rien n'y change. L'ordre de priorité quitte ce panneau : par ligne avec « Réglages » de la boîte Combustible, en général par Machines › Réglages généraux › « Ordre des combustibles ».
- Panneau (Fiche.svelte) : retirés « En acheter chez … » (robots, baies, personnel, pièces, combustibles), « Vendre à … » (fiche d'un objet) et le pied « Aller à la Métropole ». Restent les liens du visiophone quand on est déjà à la Métropole (paniers des enseignes), qui ne sont pas dans le panneau de la base.
- Wiki à jour. Vérifié sur l'essai local à 1366 : Désactivé puis Activé sur la ligne 1 ; charbon renvoyé à l'Entrepôt puis « Ravitailler » (98 kg revenus) ; « Ordre des combustibles » depuis Machines ; aucun texte « acheter chez », « Vendre à » ni « Aller à la Métropole » ; aucune erreur.

**D915 · 11/12/2026 · Fenêtre Abonnement sur Machines, nappe phréatique sur Pompes, visiophone replié sans bouts de texte** (Jonathan : « dans Machines, la partie abonnement de la salle des machines doit aller dans une fenêtre dédiée qu'on appellera Abonnement » ; « dans Pompes, là où il y a l'abonnement eau, mets-moi aussi la nappe phréatique, c'est de là-dedans que la pompe aspire » ; « quand j'ouvre et je ferme le visiophone, ça me déforme la page »).
- Machines : le résumé des trois abonnements (eau, gaz, électricité) quitte la salle des machines pour son panneau « Abonnement », juste dessous. Sur les sous-pages d'étage, l'abonnement de la colonne reste en tête de la salle.
- Pompes : une case « Nappe phréatique » à gauche de l'abonnement eau : ce que les pompes de toutes les lignes y aspirent (l'eau des lignes moins celle de l'abonnement) ; débit sans limite. Affichage seulement : le moteur ne connaît pas encore de nappe (PROVISOIRE, Q-K140).
- Visiophone replié (D566) : la bande de 60 px laissait voir des bouts de texte coupés et à moitié transparents par-dessus la page ; son contenu est maintenant caché et un onglet vertical « Visiophone ‹ » le rouvre.
- Wiki à jour. Vérifié sur l'essai local à 1366 : fenêtre Abonnement sous la salle sur Machines (plus de résumé dans la salle) ; Pompes : Nappe phréatique + Abonnement eau ; replier puis rouvrir sur la Centrale et le résumé de la base : rien ne bouge d'autre que la place du visiophone ; aucune erreur.

**D916 · 11/12/2026 · Nappe phréatique choisie par ligne ; Abonnement au-dessus de la salle ; stockage sans bouton Ravitailler ; Quai sans ligne d'état** (Jonathan : « pas de bouton Ravitailler, l'inventaire doit me proposer les items que je peux mettre dans le stockage à combustible » ; « la catégorie Abonnement doit être au-dessus de Salle des machines dans la page Machines » ; « dans Quai je ne veux pas voir de ligne "Niveau 0 · consomme 1,5 MW" » ; « tu n'as pas compris pour nappe phréatique : dans ligne 1, dans la colonne où il y a actuellement l'abonnement eau, mets en dessous une catégorie nappe phréatique avec un choix, par exemple nappe de surface 50 m³ ; plus tard, quand le joueur aura fait la recherche, il pourra sélectionner nappe à 50 m, 500 m etc. ; même logique que la chaudière »).
- Moteur : `[[nappe]]` dans `centrale.toml` (surface 50 m³/h ; à 50 m 150 et à 500 m 400, `recherche = true` : fermées tant que la recherche n'existe pas ; débits PROVISOIRES, Q-K141). `Ligne.nappe` (0 = surface, par défaut pour toutes les bases) ; action `ChoisirNappe { ligne, nappe }`, refus `RechercheRequise`. Les pompes d'une ligne ne tirent pas plus que le débit de sa nappe ; leur consommation suit l'eau tirée sur leur capacité. Les exemples de la Bible (lignes à plusieurs pompes ou Gen II) sont éprouvés sur la nappe à 500 m.
- Pompes : dans chaque ligne, sous l'abonnement eau, la case « Nappe phréatique » : les trois nappes (nom, débit, « Après la recherche ») et ce que les pompes de la ligne y aspirent. La case de résumé de D915 (au-dessus des lignes) est retirée.
- Machines : la fenêtre Abonnement passe au-dessus de la salle des machines.
- Stockage de combustible : plus de bouton « Ravitailler » ; on charge depuis l'inventaire de Chaudières (qui ne propose que les combustibles et les chaudières), un clic sur un combustible, « Charger dans la Centrale ».
- Quai : la ligne d'état (« Niveau 0 · consomme … MW ») ne s'affiche plus quand tout va bien.
- Wiki à jour. Tests : moteur 496 (`la_nappe_borne_les_pompes`, `choisir_la_nappe`), serveur 81 + 32, WASM. Vérifié sur l'essai local à 1366 : Quai sans la ligne ; Machines : Abonnement, Salle des machines, Modules ; Chaudières sans Ravitailler ; Pompes : nappe de surface choisie, les deux autres fermées ; aucune erreur.

**D917 · 11/12/2026 · Bâtiments à lignes rangés comme la Centrale ; nappe et abonnement eau réglés dans le panneau, avec délai ; bilan des chaudières ; alerte de stockage à 90 %** (Jonathan : « l'Excavation et les autres bâtiments doivent s'organiser comme la Centrale, une sous-page Fonctionnement qui résume tout et des sous-pages pour leurs lignes ; le niveau de stockage sur la page de fonctionnement de l'Excavation, et une notification quand le stockage d'un bâtiment arrive à 90 % de ses capacités » ; « le choix de la nappe phréatique doit être fait depuis un bouton Réglages qui s'ouvre dans un panneau, et un délai avant de pouvoir en changer » ; « un bouton pour activer ou désactiver l'abonnement eau pour la ligne, et un réglage pour choisir la quantité voulue qui simule le résultat, avec, comme pour la nappe, un bouton qui s'ouvre dans le panneau pour confirmer ; un délai de changement » ; « pas de bouton Réglages sur l'illustration de la chaudière, ça fait doublon ; sa boîte doit marquer combien de combustible son équipement consomme par rapport à ce qui est disponible, même chose pour l'eau, combien elle produit et son efficacité par rapport à ce qu'elle pourrait produire au maximum » ; « pas besoin de renseigner combien consomme un bâtiment dans sa page » ; « le fond de la salle des machines doit être sombre » ; « mets ma session à 99 999 TX »).
- Excavation, Raffinerie, Chantier : onglets « Fonctionnement », « Ligne 1 », « Ligne 2 »…, puis Stockage et Niveau. Fonctionnement : une rangée par ligne (ce qu'elle traite, robots ou équipement, kg/h, état ; un clic ouvre sa sous-page) et le stockage du bâtiment (poids, remplissage, contenu, « Vider vers l'Entrepôt », lien vers l'onglet Stockage). Chaque sous-page de ligne montre le circuit de cette ligne seule. Pendant la prise en main (sans onglets), le Fonctionnement montre encore toutes les lignes. Les autres bâtiments (une seule partie de travail) gardent leur Fonctionnement.
- Alerte : quand le stockage d'un bâtiment atteint 90 % de sa capacité, un message d'alerte au Canal Radio (« Le stockage de … est plein à … % ») qui mène à la page du bâtiment ; une seule fois, de nouveau après être redescendu sous 85 %. Pas pour la Centrale (son stock de combustible, on le remplit soi-même) ni pendant la prise en main. Moteur : `Evenement::StockagePresquePlein`, `EtatBase.stockages_alertes`.
- Nappe : la case de chaque ligne (sous-page Pompes) dit la nappe choisie, son débit et ce que les pompes y aspirent ; « Réglages » ouvre le panneau : les nappes, puis, sur celle visée, l'eau des pompes et les MW nets de la ligne avant → après, et « Confirmer ». Ensuite, la nappe ne change plus pendant 2 h réelles (`delai_nappe_s`, PROVISOIRE, Q-K142) ; refus `ReglageVerrouille`.
- Abonnement eau par ligne : « Activé » / « Désactivé » (`CouperAbonnementEau` ; désactivé, la part reste réservée et la ligne n'en reçoit rien) ; « Réglages » ouvre le panneau : un curseur qui simule l'eau reçue et les MW nets, puis « Confirmer ». Ensuite, la part ne change plus pendant 30 min réelles (`delai_abonnement_s`, PROVISOIRE, Q-K142). Le gaz garde son curseur dans la case.
- Chaudières : la carte n'ouvre plus de panneau et perd son étiquette « Réglages » (ceux de la boîte Combustible suffisent) ; elle donne l'eau prise / l'eau que ses chaudières peuvent prendre, le combustible brûlé (kg/h) et ce qui en reste au stockage, la vapeur produite / la vapeur maximale (somme de ses chaudières nourries à plein), et l'efficacité (orange sous 50 %).
- Pages de bâtiment : plus de ligne « Niveau N · consomme X MW » (seulement s'il y a un souci). Salle des machines et fenêtre Abonnement : fond presque opaque (la règle de fond avait été coupée en D916).
- Essai local : la base EssaiVue a 99 999 TX (pas la base du site de test).
- Wiki à jour. Tests : moteur 498 (`choisir_la_nappe` avec le délai, `l_abonnement_eau_se_desactive`, `la_centrale_se_partage_les_abonnements` avec le délai, `le_stockage_presque_plein_s_annonce`), serveur, WASM.

**D918 · 11/12/2026 · Couvée sans la liste de toutes les couvées ; un clic ouvre le Superviseur ; un camp de marché noir à chaque marée** (Jonathan : « pas besoin de me mettre dans chaque couvée la boîte Production avec Toutes les couvées de la planète, je passe d'une à l'autre » ; « quand je clique sur un Superviseur, je devrais pouvoir ouvrir directement sa fiche, sans avoir besoin de cliquer sur Ouvrir le Superviseur » ; « le marché noir n'est présent qu'à chaque marée, à un emplacement différent de la carte »).
- Couvée : la liste « Toutes les couvées de la planète » quitte la boîte Production (essai) de chaque couvée ; la Couveuse de la couvée et ses hordes restent.
- Superviseur : sur la carte de sa planète, un clic sur un Superviseur ouvre sa page (plus de fiche avec « Ouvrir le Superviseur ») ; sur la carte d'une autre planète, la fiche reste (le sabotage depuis une escale). Page Superviseurs : un clic n'importe où sur la carte d'un Superviseur ouvre sa page, comme les bastions et les couvées ; le lien « Ouvrir le Superviseur › » est retiré (les liens de région et « Voir sur la carte » restent).
- Marché noir : un camp à chaque temps de marée (haute A, équilibre, haute B, équilibre), installé au début de ce temps, parti au changement suivant, à un autre endroit à chaque fois (tiré sur une terre où l'on va depuis les Métropoles pendant cette marée, loin des villes, loin des Superviseurs si possible). `periode_s` et `duree_s` retirés ; `chance_pct` = 100 (PROVISOIRE, Q-K143). Les camps déjà connus ou dénoncés de l'ancien tirage disparaissent (nouveaux identifiants `camp-m…`). Moteur : `marees::numero`, `marees::bornes`.
- Wiki à jour. Tests : moteur 498 (`le_camp_est_le_meme_pour_tous_et_temporaire` : il dure sa marée ; `le_camp_est_loin_des_villes…` : un camp presque à chaque marée, chacun ailleurs que le précédent), serveur 81 + 32, WASM.

**D919 · 11/12/2026 · Audit en autonomie : pages, accessibilité, robustesse ; textes morts retirés** (Jonathan : « je dois m'absenter 30 minutes, fonctionne en autonomie avec pour objectif l'amélioration du jeu ; profite de ce temps pour faire des audits afin d'apporter des améliorations »).
- Pages parcourues sur l'essai local à 1366 puis 1280 (résumé de la base, dossier, marché noir, Superviseurs, Bastions, Couvées, Capitale, Métropole, carte, flottes, un Superviseur, une couvée, un bastion, chaque bâtiment ouvert et chacun de ses onglets). Cherché : textes à trous (« {n} »), « undefined », « NaN », débordement horizontal, boutons ou liens cachés sous le visiophone, boutons sans nom, images cassées, erreurs de console. Résultat : rien de cassé. Seule remarque : à 1366, la cinquième enseigne d'une rangée de la Métropole (CoyoTech) passe sous le visiophone quand on fait défiler la page jusqu'en haut ; elle redevient visible plus bas (conforme à la maquette V5, laissé tel quel).
- Résumé des lignes (D917) : table limitée à 760 px, pour que « Ouvrir › » ne passe pas sous le visiophone à 1280.
- Panneau de la base : aucun renvoi vers la Métropole (règle D914), vérifié dans tous les composants du panneau.
- Serveur et moteur : aucun `unwrap` / `expect` hors tests sur une donnée du joueur (les quatre restants portent sur la configuration ou un cookie fabriqué par le serveur) ; les indexations directes du moteur sont gardées.
- `fr.json` : 30 textes que plus rien n'utilisait retirés (anciennes cases de la Centrale, comparaison et liens d'achat de la fiche, D913–D917 ; « en vol / en marche » de la liste des couvées, D918). Les textes appelés par code (refus, erreurs du serveur, objets, butins) sont gardés.

**D920 · 11/12/2026 · D850 codé : la chance de repérage suit le projet « Radars des Superviseurs »** (D850, Jonathan, 08/12 : « la chance d'être repéré dépend du niveau des Superviseurs, et ce niveau se monte depuis les projets de la Capitale ; on peut lui attribuer 50 % pour l'instant mais en pratique ce sera d'abord 15 % » ; Jonathan, 11/12 : « poursuis sans t'arrêter »).
- Les niveaux existent maintenant : c'est le projet « Radars des Superviseurs » de la Capitale (D224, D891). Un Superviseur de niveau 1 (projet pas encore monté) repère une flotte d'une autre planète qu'il a en vue avec 15 % de chance ; chaque niveau du projet ajoute 7 points (5 niveaux : 50 %), jamais plus de 100 %. PROVISOIRE (Q-K144). Règles : `reperage_pct` = 15, `reperage_par_niveau_pct` = 7 (`flottes.toml`).
- Serveur : le sonar (`/api/menaces`) et l'interception lisent le niveau du projet de la planète (`superviseurs::niveau_radar`) ; la chance forcée des essais (`REPERAGE_PCT`) passe toujours avant. Moteur : une flotte qui approche d'une Métropole d'une autre planète après un saut compte ses radars au niveau 1 (le moteur ne connaît pas les projets d'une autre planète).
- Page du Superviseur (Radar), projet de la Capitale et Wiki disent la chance du moment. Test `la_chance_de_reperage_suit_les_radars` ; moteur 499, serveur 81 + 32.

**D921 · 11/12/2026 · Simulateur : le joueur automatique vide l'Excavation** (audit, Jonathan, 11/12 : « poursuis sans t'arrêter »).
- Relancé après D920, le simulateur d'équilibrage (D871) donnait des niveaux de base effondrés au jour 90 : Acharné 8, Régulier 6, Week-end 3 (contre 51, 46, 56 au premier passage). Cause : depuis D887, ce que fore l'Excavation reste dans son stockage tant qu'on ne le vide pas vers l'Entrepôt, et le joueur automatique n'avait jamais appris ce geste : Excavation pleine dès le jour 1,5, aucune roche, aucune ferrite, Fonderie à l'arrêt, plus aucun lingot de fer.
- Le joueur automatique vide maintenant l'Excavation au début de sa logistique (`crates/simulateur/src/joueur.rs`). Résultat au jour 90 : Week-end 51, Régulier 47, Acharné 46, Régulier confort 46, Du soir 40, Régulier sans Buggy 40, Occasionnel 3.
- Les freins qui restent sont les constats déjà envoyés (Q-K118 à Q-K121) : fil pour le CPU du Commandement, plaques, Inspection plus exigeante que la Raffinerie (0,87 kg de scories pour 1 attendu), TX sans emploi des joueurs assidus. Le jeu lui-même n'a pas changé : le joueur reçoit déjà l'alerte de stockage à 90 % (D917).

**D922 · 11/12/2026 · Audit en autonomie (suite) : téléphone, code mort, questions dépassées** (Jonathan, 11/12 : « poursuis sans t'arrêter, je ne reviens que dans 1 h »).
- **Téléphone (375 px)** : Excavation (stockage et « Vider vers l'Entrepôt » présents), Centrale (salle des machines, abonnement eau, panneau de réglage en bas d'écran), Raffinerie, Chantier, Entrepôt, Superviseurs, Superviseur, Couvées, Couvée, Marché noir, Bastions, Capitale, Métropole, Wiki : aucun débordement, aucun texte cassé (undefined, NaN, {clé}). L'encart de la nappe n'apparaît que quand les pompes tournent (voulu, D916).
- **Journaux du serveur d'essai** : aucune erreur, seul l'avertissement attendu (pas de clé Brevo en local).
- **Code mort** : `avecPiece` (lib/batiments.ts) n'était plus employée, retirée ; aucune fonction publique morte dans le moteur.
- **Simulateur** : la Raffinerie tourne bien chez tous les joueurs (le relevé quotidien tombe à une heure où le lot est fini) ; rien d'autre de cassé.
- **Questions** : Q-K121 (2) sans objet depuis D911, Q-K138 tranchée par D911, Q-K140 remplacée par Q-K141 ; Q-K118 et Q-K119 complétées des chiffres du passage du 11/12. REPRISE : les images de l'argent et des exotiques sont provisoires, plus « à trouver ».

**D923 · 11/12/2026 · Point orange sur l'onglet d'une ligne à l'arrêt** (audit en autonomie, suite de D917).
- Sur l'Excavation, la Raffinerie et le Chantier, l'onglet **Ligne N** porte le point orange (« Un problème ici ») quand sa ligne est à l'arrêt (elle a des robots, une matière ou un équipement, mais ne produit rien) ; rien quand elle est vide ou en attente. Même état que le badge de la rangée dans « Fonctionnement ».
- Code : le calcul des rangées passe de `ResumeLignes.svelte` à `lib/lignes.ts` (`rangeesLignes`), partagé par le résumé et les onglets de `Batiment.svelte`. Wiki (onglets des bâtiments) à jour.
- Vérifié à 1366 sur l'essai : Excavation pleine → Ligne 1 et Stockage en orange ; Raffinerie vide et Chantier sans équipement → pas de point ; console propre ; `npm run verifier` 0/0, build.

**D924 · 11/12/2026 · Panneau d'essai : lever les délais de réglage ; texte du refus « commande fermée »** (audit en autonomie, Jonathan, 11/12 : « poursuis »).
- Panneau `/admin` (serveurs d'essai seulement, D830), section **Délais de réglage** : « Lever les délais » remet à zéro l'attente de la nappe et de la part d'eau de chaque ligne de la Centrale (D917), de la source des lignes de l'Excavation (D838) et du réglage de charge de la Centrale, pour essayer les réglages sans attendre. Moteur : `essai::lever_delais` (test `le_panneau_leve_les_delais`) ; serveur : `DemandeAdmin::LeverDelais`. Essayé sur la base EssaiVue : les quatre délais à 0.
- Le refus `commande_fermee` (commande du jour déjà remplie ou close) n'avait pas de texte : le joueur voyait « Une erreur est survenue ». Contrôle fait : les 82 refus du moteur, les codes de règle du serveur et les 69 événements du Canal Radio ont tous leur texte maintenant.
- REPRISE : l'état couvre D906 à D923.

**D925 · 11/12/2026 · Salle des machines : pas de « performance bridée » sur une ligne sans combustible** (audit en autonomie).
- Une ligne à court de combustible affichait « Sans combustible » et, à côté, « Performance 91 %, bridée par : turbines » (la performance prévue de ses pièces), ce qui se contredit. Elle n'affiche plus que « Sans combustible · La chaudière attend du combustible », dans le résumé Machines comme dans la carte de la ligne (`Salle.svelte`).
- Relevé sur la base d'essai EssaiVue, dont la Centrale a brûlé tout son charbon (rien n'est cassé : l'horloge de la base a avancé).

**D926 · 11/12/2026 · Accords au singulier** (audit en autonomie).
- Page d'une couvée : « 1 reine », « 0,3 larve par heure », « 0,3 unité par heure », « 1 Aiguillon · 1 Sporuleur debout » (avant : « 1 reines », « 1 Sporuleurs »…) ; singulier sous 2, comme le veut le français (`accorder` dans `Couvee.svelte`, formes dans `jeu.couvee.pouvoirs`).
- Résumé des lignes (D917) : « 1 ligne · … kg/h » au lieu de « 1 lignes ».
- Balayage des pages à 1366 (base, tous les bâtiments, couvées, Superviseurs, Bastions, marché noir, flottes, Métropole, Capitale, Usines, Planète, Dossier, Espace, Wiki, panneau d'essai) : plus aucun « 1 … s » ni « 0,x … s » mal accordé.

**D927 · 11/12/2026 · Test de parcours du niveau des radars (D920)** (audit en autonomie).
- `le_niveau_des_radars_vient_du_chantier` (serveur, avec la base de données) : sans chantier le niveau est 0 ; le projet « radar » de Teide au niveau 3 donne 3 à Teide et 0 à Aliare ; la chance de repérage monte avec. Serveur : 81 + 33 tests.

**D928 · 11/12/2026 · Apostrophes typographiques partout** (audit en autonomie).
- `fr.json` employait l'apostrophe typographique (’) dans 776 textes et l'apostrophe droite (') dans 37 (accueil, inscription, connexion, quelques textes du jeu) : les 42 apostrophes droites entre deux lettres deviennent ’. Remplacement ciblé, sans reformater le fichier ; mêmes clés avant et après.
- Contrôlé aussi : aucune double espace, aucune espace avant une virgule, aucun « ... » ; les espaces en tête de 13 textes sont voulues (morceaux collés à un autre texte).

**D929 · 11/12/2026 · Simulateur : l'Excavation pleine à l'arrivée du joueur** (audit en autonomie ; Q-K145).
- À chaque connexion, avant de jouer, le simulateur note si l'Excavation est déjà arrêtée, stockage plein (D887) ; le rapport le dit pour chaque joueur qui la trouve pleine au moins une fois sur quatre (`Suivi::excavation_pleine`, `rapport.rs`).
- Passage du 11/12 : Régulier 54 %, Régulier confort 62 %, Week-end 41 %, Du soir 91 %, Occasionnel 97 % des connexions. Question à Jonathan : Q-K145 (stockage plus grand, vidage automatique en confort, ou voulu). Rien n'est changé dans le jeu.

**D930 · 11/12/2026 · Simulateur : la Centrale à court de combustible à l'arrivée du joueur** (audit en autonomie ; Q-K139).
- Comme D929 pour l'Excavation : à chaque connexion, le simulateur note si une ligne de la Centrale est à sec (chaudière sans combustible, pas de vapeur) ; le rapport le dit pour chaque joueur concerné au moins une fois sur dix (`Suivi::centrale_a_sec`).
- Passage du 11/12 : Du soir 23 %, Occasionnel 40 % des connexions ; les autres moins d'une sur dix. Chiffres ajoutés à Q-K139. Rien n'est changé dans le jeu.

**D931 · 11/12/2026 · Réponses de Jonathan aux questions ouvertes** (« pose moi toutes tes questions » ; le détail est noté sur chaque question, « Réponse de Jonathan (11/12, D931) ») :
- **Simple, codé dans la foulée** : Q-K142 (5 min de blocage après chaque réglage de la Centrale, Activé/Désactivé compris, avec alerte) ; Q-K143 (camp de marché noir seulement à la marée d'équilibre) ; Q-K118 (le contrôleur attend 0,8 kg de déchets par kg, avec une marge) ; Q-K116 (la case « Minerai » devient « Entrepôt ») ; Q-K132 (numéros courts des couvées) ; Q-K121 (Agency reprend les pompes).
- **Plus gros, à faire ensuite** : Q-K144 (Superviseurs par régions, bâtiment Radar 10 à 100, projets de la Capitale +10 niveaux par région ; même principe pour les autres bâtiments d'État et les bastions) ; Q-K130 (priorités des hordes : bastions, joueurs, très rarement Superviseurs ; déclin lent des bastions sur plusieurs jours) ; Q-K129 (seules les unités aériennes partent sans chemin, les terrestres attendent) ; Q-K131 (une horde coupée change de cible) ; Q-K127 (trajets recalculés quand un barrage cède ; une image par temps de marée) ; Q-K120 (la génération compte plus au combat) ; Q-K132 (couvée inactive qui se développe très lentement).
- **Attendent un système à décrire** : les modules achetés aux Workers (vidage automatique de l'Excavation dans l'Entrepôt Q-K145, ravitaillement de la Centrale depuis l'Entrepôt Q-K139), le fil des Workers (Q-K119), la Gen II par plan dans la Façonneuse (Q-K135), les nappes profondes par travaux (Q-K141), les unités propres à chaque Essaim (Q-K133), la fin d'une planète par les Purificateurs (Q-K117).
- Gardés tels quels : Q-K136 (perte de vapeur), Q-K137 (part d'eau à 0), le coût du charbon (Q-K121).

**D932 · 11/12/2026 · Réglages de la Centrale : 5 min de blocage partout, Activé/Désactivé compris, avec un avertissement** (Jonathan, Q-K142 : « changer sa nappe est extrêmement rare, met 5 min, et 5 min pour tout le reste y compris activé/désactivé, avec une alerte pour prévenir » ; « blocage après ») :
- `delai_nappe_s` et `delai_abonnement_s` passent à 300 s (avant 2 h et 30 min). Le changement est immédiat ; le blocage vient après.
- Activé / Désactivé de l'abonnement eau d'une ligne bloque maintenant l'abonnement eau de la ligne comme un changement de part (même attente `abo_eau_fin`) ; refus `ReglageVerrouille` pendant l'attente, boutons grisés.
- Avertissement : sous les boutons, « Attention : chaque changement (part, Activé, Désactivé) bloque l'abonnement eau de la ligne pendant 5 min » ; dans les panneaux de la nappe et de la part, la note « ensuite, … ne se change plus pendant 5 min » devient un avertissement (cadenas, orange).
- Choix provisoire : l'arrivée de combustible (Activé / Désactivé des chaudières, D907) reste libre, ce n'est pas un réglage de réseau. Q-K142 close.
- Wiki à jour ; test `choisir_la_nappe` étendu.

**D933 · 11/12/2026 · Le camp de marché noir seulement à la marée d'équilibre** (Jonathan, Q-K143 : « non, seulement à marée équilibrée » ; change D918) :
- Un camp s'installe au début de chacun des deux temps d'équilibre du cycle (3 h chacun), toujours ailleurs, et part quand la marée remonte ; plus de camp pendant les marées hautes A et B (`marche_noir::entre`). `chance_pct` reste 100 %.
- Wiki et texte du rôle à jour ; tests du moteur (`le_camp_est_loin_des_villes…` : tous les camps à l'équilibre) et du serveur. Q-K143 close.

**D934 · 11/12/2026 · Inspection à 0,8 kg par kg raffiné ; case « Entrepôt » ; numéros courts des couvées** (Jonathan, 11/12, D931) :
- **Inspection** (Q-K118 : « le contrôleur attend 0,8 kg par kg, mais avec une marge d'erreur ») : `taux_raffine` passe de 1,0 à 0,8 kg de déchets par kg de minerai raffiné vendu ; la marge reste `tolerance_pct` = 10 % (il ne compte un manque qu'au-delà). La Raffinerie en laisse environ 0,87 : un joueur honnête n'est plus à l'amende. Le Wiki donne les deux taux et la marge.
- **Barre du haut** (Q-K116 : « renommer Entrepôt ») : la case « Minerai » s'appelle « Entrepôt » (même chiffre : tout ce que garde l'Entrepôt, en kg ; même lien).
- **Couvées** (Q-K132 : « Couvée N° court ») : les couvées de la carte gardent leur numéro (rang + 1) ; celles nées d'un nid ou d'une invasion (rangs tirés au-delà du nombre de ruches, jusqu'au million) prennent les numéros suivants, dans l'ordre de leur naissance (`numeroCouvee`, client). L'adresse de la page (`/couvee/…`) ne change pas. Titre de la page, barre du haut, bastion (lien et hordes en approche), liste des couvées.
- Q-K116, Q-K118 closes ; Q-K132 (4) close.

**D935 · 11/12/2026 · Agency reprend les pompes Gen I** (Jonathan, Q-K121 : « Agency les reprend, et on peut les utiliser comme composant nécessaire pour crafter des Gen II par les Workers ») :
- La pompe Gen I d'Agency a un prix de reprise : 120 TX pièce (40 % de ses 300 TX, comme les androïdes chez Latter ; PROVISOIRE, Q-K146), au cours du jour comme toute revente. Les conteneurs du Buggy en donnent beaucoup : elles ne s'entassent plus sans issue. Agency ne reprend toujours rien d'autre (D750).
- La vitrine montre « rachat … TX » et « Revendre » sur les articles d'Agency qui ont un prix de reprise (avant, jamais chez Agency). Wiki à jour ; test du moteur.
- Pas encore : la pompe Gen I comme composant d'une recette Gen II des Workers (attend le système de plans, D931).

**D936 · 11/12/2026 · Les régions et le bâtiment Radar des Superviseurs (10 à 100)** (Jonathan, Q-K144 : « on va faire plus simple : les Superviseurs sont divisés en régions, ils contiennent un bâtiment Radar d'un certain niveau au départ, et les projets de la Capitale peuvent permettre de monter de 10 niveaux le bâtiment Radar de tous les Superviseurs de la région » ; « départ niveau 10, et au niveau 100 on est dans les 85 % » ; « le niveau max du bâtiment est 100, mais il faut toujours qu'un mince échec de repérage subsiste » ; change D850, D920) :
- **Régions** (`moteur/src/regions.rs`, `client/src/lib/regions.ts`) : une par ville, la Capitale et chaque Métropole (4 sur Teide) ; un lieu (Superviseur, base) est de la région de la ville la plus proche. Choix PROVISOIRE (Q-K147).
- **Radar** : chaque Superviseur a son bâtiment Radar au niveau de sa région : 10 au départ, +10 par projet de la Capitale dans la région, 100 au plus (9 projets). Chance de repérer une flotte étrangère qu'il a en vue : 15 % au niveau 10, 85 % au niveau 100, en ligne droite (`radar_depart`, `radar_par_projet`, `radar_max`, `reperage_max_pct` dans `flottes.toml` ; `reperage_par_niveau_pct` retiré). Le sonar et l'interception tirent la chance de chaque Superviseur avec le Radar de sa région (`ReglesSuperviseurs::par_region`, `chance_de`) ; la chance forcée des essais (`REPERAGE_PCT`) vaut toujours pour tous.
- **Projets de la Capitale** : le chantier « Radars des Superviseurs » devient un chantier par région (`par_region` dans `chantiers.toml`, avancement sous la clé `radar@{région}`) ; la page Chantiers montre une carte par région (« Radars des Superviseurs · Région de Port-Sélène », « Radar NIV 10 → 20 / 100 », repérage et détection avant → après). Un don sans région, ou à une région inconnue, est refusé (`demande_invalide`). 9 niveaux, de 10 000 TX + 50 fil à 260 000 TX + 800 fil (PROVISOIRE, Q-K147).
- **Détection de l'exotique au retour** (D601) : elle suit le Radar de la région de la base : 40 % au départ, +4 points par projet (76 % au bout).
- **Page Superviseur** : la carte Radar dit sa région, son niveau (« NIV 10 / 100 »), le repérage des étrangers et la détection ; sa jauge montre le repérage.
- **Pas encore** (« même principe pour le reste et bastion ») : les autres bâtiments d'État (Gare, Douane, Globe, bâtiments des bastions, usines, Port, Remparts) gardent leur chantier planétaire à 5 niveaux ; ils passeront par régions au lot suivant.
- L'ancien avancement planétaire du chantier `radar` (s'il y en a un, en essai ou en production) n'est pas repris : chaque région repart de 0 projet.
- Tests : moteur 501 (`regions`, `la_chance_de_reperage_suit_le_radar_de_la_region`, dons par région), serveur (`le_radar_vient_du_chantier_de_la_region`, liste des chantiers) ; Wiki à jour. Q-K144 close.

**D937 · 11/12/2026 · Les bâtiments d'État par région : bastions, Superviseurs, Port et Remparts** (Jonathan, Q-K144 : « même principe pour le reste et bastion », « oui, tout par région » ; suite de D936, change D891, D892) :
- **Par région** : comme le Radar, les bâtiments des bastions (Dépôt, Enceinte, Générateur, Commandement, Caserne), ceux des Superviseurs (Gare de transit, Douane, Globe), le Port des cargos et les Remparts se montent région par région : chaque projet de la Capitale dans une région monte de 10 niveaux le même bâtiment de tous les bastions ou de tous les Superviseurs de la région (10 au départ, 100 au plus : 9 projets ; `par_region` dans `chantiers.toml`, clé `{chantier}@{région}`). L'effet gagne `effet_par_niveau` par projet, comme avant par niveau. Un bastion est de la région de la ville la plus proche (`regions::de_point`).
- **Le Port des cargos** n'existe que dans les trois régions des Métropoles (`sans_capitale`). Choix PROVISOIRE (Q-K148) : les frais de port suivent le Port de la Métropole la plus proche de la base (`regions::metropole_proche`). Les **Remparts** : ceux de la Capitale dans sa région, ceux de chaque Métropole dans la sienne.
- **Les usines de la Capitale** (Centrale, Station des eaux, Usine à gaz, Arsenal, Raffinerie) restent un seul chantier pour la planète, à 5 niveaux : elles servent toute la planète.
- **Moteur** : `ReglesFront` porte les règles de chaque bastion (`par_bastion`, `bastion(rang)`) et la Douane de chaque Superviseur (`acheminement_au`) ; la logistique, la Gare de chaque Superviseur (`lots_par_superviseur`, `capacite_de`) ; le Globe et les Remparts, `regles_structure` par la région de la structure. Le serveur avance chaque bastion, ses livraisons et les coups des hordes avec ses propres règles.
- **Pages** : la page Chantiers montre une carte par bâtiment et par région (« Dépôt · Région de Hautbourg », « NIV 10 → 20 / 100 ») : 49 cartes sur Teide. Un bastion montre ses bâtiments au niveau de sa région (« Composants du bastion · Région de Hautbourg », « NIV 10 / 100 ») ; un Superviseur aussi (Gare, Douane, Globe, Radar) ; l'Annuaire d'une Métropole son Port et ses Remparts ; les Usines les Remparts de la Capitale.
- **Prix PROVISOIRES** (Q-K148) : 10 000 à 260 000 TX par projet (comme le Radar), et des pièces du quart à quatre fois l'ancienne première quantité de chaque chantier.
- L'ancien avancement planétaire de ces chantiers n'est pas repris : chaque région repart de 0 projet.
- Tests : moteur 501 (`les_niveaux_des_batiments_d_etat_changent_les_regles` : un projet améliore sa région seulement), serveur 81 + 33 (liste des chantiers) ; Wiki à jour. Q-K144 close.

**D938 · 11/12/2026 · Priorités des hordes et pression forte sur les bastions** (Jonathan, Q-K130 : « priorité aux bastions, puis aux joueurs, et très rarement aux Superviseurs. La pression contre les bastions doit être forte et intense : ils doivent être en difficulté et décliner lentement, petit à petit, sur plusieurs jours, pour mobiliser les joueurs » ; change D861, D896) :
- **Pression** : `pression_pct_h` passe de 2,5 à 2,75. Ravitaillé par la Capitale seule, un bastion perd 0,75 %/h (de 100 % à la chute, 20 %, en 4 jours et demi environ, avant 7) ; rempli par les colons au-dessus du renfort, il regagne 0,25 %/h et use la couvée.
- **Hordes contre les bastions** : une couvée attirée par un bastion pond ses hordes deux fois plus vite (`cadence_bastion`) ; une horde du plus haut niveau ôte 10 points d'état au bastion (`degats_bastion_pct`, avant 6 ; toujours la moitié s'il tient, le quart avec le renfort). Le panneau d'essai (Couveuses) montre ce temps raccourci.
- **Priorités** : le bastion qui attire la couvée d'abord, sinon la base la plus proche à sa portée ; très rarement (une horde sur 20, `superviseur_pct`), à la place de la base, le Superviseur le plus proche à portée de la couvée (`portee_u`, un seul à la fois). Une horde arrivée sur un Superviseur lui ôte jusqu'à 15 points d'état (`degats_superviseur_pct`, horde du plus haut niveau, au prorata de sa force), qu'il répare comme après un sabotage (son Globe) ; à 0 %, il tombe en panne comme saboté.
- **Pages** : la carte et la page d'une couvée disent « en marche vers le Superviseur 4 » ; la fiche d'une horde sur la carte a « Voir le Superviseur ». Wiki à jour.
- Tous PROVISOIRES (Q-K149). Les autres points de Q-K130 restent : la pression continue des bastions est gardée en plus des hordes (7), une horde vers un colon absent 2 jours se perd (8). Q-K130 close.
- Tests : moteur 502 (`les_superviseurs_sont_rarement_vises`, déclin du bastion seul et rempli aux nouveaux chiffres), serveur 81 + 33.

**D939 · 11/12/2026 · Une couvée inactive se développe au ralenti** (Jonathan, Q-K132 : « une couvée inactive se développe très lentement, pour être prête si une de ses sœurs tombe » ; change D901) :
- Inactive (aucun bastion en service ne l'attire, aucune base de colon à sa portée), sa Couveuse ne s'arrête plus : elle pond au dixième de son rythme (`rythme_inactive` = 0,1 dans le bloc `[couvee]` de `front.toml`, PROVISOIRE, Q-K150). Réveillée, elle repart avec ce qu'elle a pondu pendant son sommeil : sa horde peut être prête tout de suite. Elle ne part toujours pas tant qu'elle n'a rien à attaquer.
- Son niveau (son âge) continue de monter comme avant ; seule sa production est ralentie.
- Moteur `couvees::avancement_horde` (et son miroir `avancementHorde` côté client) ; serveur : la reprise après la pause avance la prochaine sortie de 10 % du temps d'inactivité.
- Pages : la page d'une couvée inactive dit « Inactive : sa Couveuse pond au ralenti (10 % de son rythme). Horde prête dans … » ; le statut « Inactive : au ralenti » dans la liste des couvées ; Wiki et texte du rôle à jour. Q-K132 (1) close.
- Tests : moteur 503 (`inactive_elle_avance_au_ralenti`), serveur 81 + 33.

**D940 · 11/12/2026 · Les hordes sans chemin au sol** (Jonathan, Q-K129 : « une ruche produit des unités aériennes et terrestres : elle n'envoie que les aériennes ; les terrestres restent en stock jusqu'à ce qu'un chemin existe » ; Q-K131 : « la horde change de cible » ; change D896, D900) :
- **Au départ** : sans chemin au sol vers sa cible, la couvée n'envoie que les unités volantes de sa horde complète (le mélange de ses deux sortes, à la capacité de l'Essaimoir ; `hordes::sans_chemin`) ; ses unités au sol restent dans sa Couveuse : sa prochaine sortie part déjà remplie de cette part (sa horde suivante est prête d'autant plus tôt). Avant, toute la horde partait par les airs, faite seulement d'unités volantes. Sans unité volante, elle attend toujours un chemin.
- **En route** : une horde au sol qu'un barrage rompu coupe de sa cible change de cible : la plus proche qu'elle peut atteindre d'où elle est (`hordes::point_atteint`, les 4 plus proches essayées) : un autre bastion en service si elle allait sur un bastion ; sinon une autre base à sa portée (`portee_u`), hors prise en main, pas protégée par un bastion, sans autre horde en route, et la horde est remise à la mesure de cette base. La base qu'elle visait perd sa vague. Aucune cible atteignable : elle passe par son ancien chemin (comme avant).
- Choix PROVISOIRES (Q-K151). Wiki à jour. Q-K129 et Q-K131 closes.
- Tests : moteur 504 (`sans_chemin_seules_les_volantes_partent`), serveur 81 + 33.

**D941 · 11/12/2026 · La génération des tourelles compte par la cadence** (Jonathan, Q-K120 : « la génération doit compter plus au combat » ; change D841, D904) :
- **Le constat** : au Périmètre, un tir de tourelle Gen I tue déjà une unité de l'Essaim (sa puissance dépasse la santé d'une unité) ; la puissance en plus d'une Gen II se perdait. Même portée à 75 (au lieu de 45), la Gen II ne faisait presque pas mieux (banc `simuler --vagues`).
- **La règle** : une tourelle posée au Périmètre tire, à chaque salve, autant de fois que le dit `tirs` (`[tourelles]` de `flottes.toml`) : 1 pour la Gen 0 et la Gen I, 2 pour la Gen II (PROVISOIRE, Q-K152). Les munitions par combat ne changent pas. Les tourelles montées sur un véhicule ne changent pas (leur puissance s'additionne déjà en un seul tir).
- **Banc** (`simuler --vagues`, tourelles UV contre le sol, ruche de niveau 2 / 3 / 4) : 4 Gen II repoussent 40/40, 22/40 et 0/40 (14,9 % de dégâts), comme 6 Gen I (40, 22, 0 à 15 %) ; 6 Gen II : 40, 22 (1,6 % de dégâts au lieu de 6,8) et 0 (8,4 % au lieu de 15). Le banc ne montre plus que les générations qui existent (Gen 0 à II). Au-delà du niveau 3, il faut toujours nettoyer les couvées.
- La fiche d'une tourelle Gen II dit « 2 tirs par salve au Périmètre » ; Wiki à jour. Q-K120 close.
- Tests : moteur 505 (`la_generation_tire_plus_souvent`), serveur 81 + 33 ; le simulateur ne joue pas les hordes (lancées par le serveur), ses constats ne changent pas pour ça.

**D942 · 11/12/2026 · Un barrage qui cède refait les trajets déjà en route** (Jonathan, Q-K127 (5) : « recalculer les trajets en route quand un barrage cède » ; change D893, D299) :
- Avant, un trajet au sol ne connaissait que les barrages endommagés à son départ ; un barrage qui cédait ensuite ne le changeait pas (les hordes, elles, se retracent depuis D900).
- Maintenant, quand le serveur relit les barrages de la planète (à chaque action et à chaque lecture de la base) et qu'ils ont changé depuis l'état enregistré, chaque flotte au sol encore en route repart (`moteur::flottes::barrages_en_route`) : depuis le point atteint quand le barrage a cédé (au plus tôt au dernier calcul de la base), sur le meilleur chemin de la nouvelle carte, vers le même but et avec la même mission (attaque, bastion, poursuite, couverture, embuscade). Le carburant non brûlé revient dans la soute, le nouveau trajet reprend le sien. Sans chemin, la route est coupée comme par la marée (D695). Les flottes qui volent et la prise en main ne changent pas.
- Choix PROVISOIRES (Q-K153) : les dangers déjà traversés avant le changement ne comptent plus (le nouveau trajet compte les siens) ; un barrage réparé plus tôt refait aussi les trajets.
- **Q-K127 (4)** (une image par temps de marée et par côté) n'est pas codée ici : elle attend les images finales K421 (`BRIEF-CARTES-K421.md`, D1026), qui prévoient l'eau de chaque état (marée A, équilibre, marée B). Aujourd'hui, les marées A et B montrent la même image « marée ».
- Wiki à jour. Tests : moteur 506 (`un_barrage_qui_cede_refait_les_trajets_en_route`), serveur 81 + 33.

**D943 · 11/12/2026 · Modules de ligne et plans de Gen II des Workers** (Jonathan, 11/12 : « Joueurs Worker + Comptoir » ; vidage : « il doit être posé dans une ligne de l'excavation, il utilise des CPU genre 2, il vide quand le stockage de l'excavation atteint 85 % » ; ravitaillement : « le module de ravitaillement est par ligne, on peut lui donner un seuil ou une quantité définie, il utilise 2 CPU » ; plans : « le plan est un consommable, on ne peut en produire qu'un par plan, et chaque plan nécessite des items possiblement créés par la Fonderie (plaques + fil + 3 Gen I) » ; « il faudra ajouter la ligue Logistic », une 5e ligue en plus ; répond à Q-K145, Q-K139, Q-K135, Q-K119) :
- **Fabrication** : les deux modules sont des recettes de la Façonneuse réservées à la ligue Worker (module de vidage : 4 plaques + 2 fils ; module de ravitaillement : 4 plaques + 3 fils) ; les autres colons les achètent au Comptoir (D645). Aucune compagnie ne les vend.
- **Module de vidage** (Q-K145) : il se pose dans une ligne de l'Excavation (bouton « Vidage auto » sous « Réglages », fiche dans le visiophone) et occupe 2 CPU. Dès que le stockage de l'Excavation atteint 85 % de sa capacité, il le vide dans l'Entrepôt, autant que l'Entrepôt en tient (jusqu'à sa surcharge de blocage). Le temps du moteur s'arrête pile à ce seuil (`modules_ligne::prochain`), comme pour un stockage plein. Un module par ligne au plus ; plusieurs lignes équipées ne vident pas plus (le stockage est commun).
- **Module de ravitaillement** (Q-K139) : il se pose dans une ligne de la Centrale (encart « Ravitaillement » de l'étage des chaudières) et occupe 2 CPU. Le combustible qu'il surveille : le premier de l'ordre de la ligne (ou de l'ordre général) que l'Entrepôt a. Sous son seuil (en % de la capacité de la Centrale, 20 % au départ, réglable de 0 à 95 %), il remplit le stock de la Centrale depuis l'Entrepôt : jusqu'à pleine capacité, ou d'une quantité fixe si le colon l'a réglée.
- **CPU** : les modules posés comptent dans le CPU occupé, avec les bâtiments (`bilan::cpu_utilise`) ; les robots prennent ce qui reste. Poser un module demande 2 CPU libres.
- **Plans de Gen II** (Q-K135) : chaque équipement qui a une Gen I et une Gen II a son plan (« plan_robx », « plan_pompe », « plan_tourelle_uv_sol »…, ajoutés au chargement des données, `modules_ligne::deployer`). Il est vendu en Métropole aux seuls Workers par la compagnie de sa Gen I, à 50 % du prix de la Gen I. À la Façonneuse (ligue Worker), 1 plan + 3 Gen I + 2 plaques + 2 fils donnent une Gen II ; le plan est consommé. Le Fusionneur reste (dix Gen I → une Gen II).
- **Le fil** (Q-K119) : les Workers le fabriquent déjà à la Façonneuse et peuvent le vendre au Comptoir : rien à coder.
- **Interface** : fiche « Module de la ligne » (poser depuis l'Entrepôt, régler le seuil et la quantité, ranger dans l'Entrepôt, D575) ; noms « Module de vidage », « Module de ravitaillement », « Plan · ROBX Gen II ». Wiki à jour.
- **Ligue Logistic** : notée, une 5e ligue à côté des quatre ; ses avantages sont à décrire par Jonathan (Q-K155). Rien n'est codé.
- **Simulateur** : ses joueurs sont seuls sur la planète (pas de Worker pour fabriquer les modules) ; il ne les pose donc pas, et le constat de D929 (Excavation pleine à l'arrivée) ne change pas.
- Choix PROVISOIRES (Q-K154). Tests : moteur 512 (`les_plans_de_gen_2`, `le_module_de_vidage_vide_l_excavation`, `le_module_de_ravitaillement_remplit_la_centrale`), serveur 81 + 33.

**D944 · 12/12/2026 · La ligue Logistic : la cinquième ligue, le lien des Superviseurs, la locomotive et les wagons** (Jonathan, 11/12 : « la ligue Logistic peut faire fabriquer un genre de train et emprunter les lignes des Superviseurs qui les relient, elle joue un rôle logistique, peut faire transiter de grandes quantités de ressources d'une base de joueur à une autre qui serait opposée à une vitesse défiant n'importe quel véhicule ; ce véhicule peut prendre d'autres wagons ; le joueur Logistic voit les bastions et Superviseurs, il connaît leur état, il est en charge de faire le relais entre les différentes ligues et faciliter le ravitaillement. Trader finance/prête, Worker crée, Logistique amène, Support protège, Raider attaque » ; « en temps normal seule sa ligue verra le lien dans la barre qui mène à toute la page des Superviseurs » ; « pour le bien du test mon compte le voit » ; répond à Q-K155) :
- **Cinquième ligue** : `Ligue::Logistic`, carte « Logistic » à la Chambre de Commerce entre Worker et Support (couleur turquoise), devise « Logistique amène », quatre avantages (réseau des Superviseurs, train des gares, bourse de fret, ravitaillement du front). Pas de cadeau d'adhésion pour l'instant.
- **Le lien « Superviseurs »** de la colonne de gauche et l'onglet « Superviseurs » de la page des bastions ne se voient plus que pour un membre de la ligue Logistic, et pour les comptes d'essai (`COMPTES_TEMPS`, jamais en production). La page des bastions reste à tous.
- **Locomotive et wagon** : deux objets (800 et 400 kg), fabriqués par les **Workers** à la presse du Chantier (locomotive : 40 plaques + 20 fils ; wagon : 20 plaques + 5 fils) et revendus au Comptoir. Seul un Logistic les met en service (D945).
- **Règles de Jonathan pour la suite** (D945) : les Superviseurs sont des gares ; le train file de gare en gare (Métropole → Superviseur → bastion), jamais jusqu'à la base : la marchandise est déposée au Superviseur le plus proche de la base de destination, et le colon va l'y retirer. Le Logistic transporte ses propres marchandises et les envois de la **bourse de fret** ; une course de la bourse que personne n'a faite dans le délai est finie par les Superviseurs.
- Choix PROVISOIRES (Q-K156). Tests : moteur 512, serveur 81 + 33. Wiki à jour.

**D945 · 12/12/2026 · Le train de la ligue Logistic et la bourse de fret** (Jonathan, 11/12 : « les deux : dans le cas où la bourse de fret ne serait pas accomplie dans le délai, les Superviseurs prendraient le relais en terminant la course ; les Superviseurs agissent comme des gares, et le véhicule des Logistic comme un train » ; « les Superviseurs sont des genres de gares, qui peuvent livrer de Métropole à Superviseur à bastion, mais pas jusqu'à la base du joueur : la marchandise sera déposée dans le Superviseur le plus proche et le joueur devra la retirer » ; « Workers, achat au Comptoir » ; suite de D944) :
- **Gares** : les Superviseurs, les Métropoles et la Capitale. La gare d'une base est le Superviseur le plus proche (`fret::gare_proche`).
- **Train** (moteur, `fret.rs`, `EtatBase.train`) : un Logistic met en service une locomotive et 1 à 8 wagons de son Entrepôt (action `mettre_train_en_service`), à sa gare. À l'arrêt, il attelle ou dételle des wagons (`atteler_wagons`) ou le range à l'Entrepôt (`ranger_train`). Un wagon porte 20 t. Vitesse 300 km/h de jeu (le véhicule le plus rapide fait 91,7), sur la distance à vol d'oiseau × 1,2. Ses courses se suivent : pour un envoi, il rejoint la gare de départ, puis file à celle d'arrivée.
- **Bourse de fret** (serveur, `fret.rs`, table `fret_envois`, migration 0042) : un colon dépose un envoi pour un autre colon de la planète (objet, quantité, prix offert, délai de 2, 12 ou 48 heures réelles). La marchandise quitte l'Entrepôt (déposée à sa gare), le prix est payé d'avance ; il peut reprendre l'envoi tant qu'aucun train ne l'a pris. Un Logistic dont le train est en service prend l'envoi (s'il tient dans ses wagons) et touche le prix aussitôt. Ni humains, ni équipage, ni contrebande (comme le Comptoir). 10 envois par colon.
- **Relais des Superviseurs** : passé le délai, un envoi que personne n'a pris est fini par les Superviseurs, 3 fois plus lentement que le train ; le prix va au Trésor public de la planète.
- **Retrait** : arrivé, l'envoi attend à la gare du destinataire ; il le fait chercher : un cargo (un Quai occupé, gratuit) le ramène à l'Entrepôt, au pas d'un Buggy.
- **Ses propres marchandises** : un Logistic charge un envoi dans son train sans passer par la bourse (sans prix).
- **Interface** : partie « Fret · gares des Superviseurs » dans le Fonctionnement du **Quai** (jeu libre) : ta gare, ton train (mise en service, wagons, rangement), la bourse (Logistic), ce qui est pour toi (« Faire chercher »), tes envois (« Reprendre »), le nouvel envoi. À la Chambre de Commerce, les avantages Logistic « Train des gares » et « Bourse de fret » sont actifs ; « Ravitaillement du front » (livrer les bastions depuis les gares) reste à venir. Wiki à jour.
- **Pas encore** : livrer les bastions avec le train ; regrouper plusieurs envois dans une même course ; un Superviseur hors service ne ralentit pas encore le train ; prévenir le destinataire au Canal Radio. Le simulateur (joueurs seuls) n'utilise pas le fret.
- Choix PROVISOIRES (Q-K157). Tests : moteur 518 (`le_train_file_de_gare_en_gare`, `seul_un_logistic_met_le_train_en_service`, `un_envoi_part_et_se_retire_en_gare`), serveur 85 + 34 (`la_bourse_de_fret_et_le_train_logistic`).

**D946 · 12/12/2026 · Le train de la ligue Logistic ravitaille les bastions** (Jonathan, 12/12 : « oui, les bastions », après D945 ; « livrer de Métropole à Superviseur à bastion » ; quatrième avantage de la ligue, « Ravitaillement du front ») :
- **Livrer par le train** (`fret::livrer_bastion`, action `ravitailler_bastion_train`) : un Logistic dont le train est en service charge des munitions, du carburant et des plaques de son Entrepôt à la gare de sa base. Le train file (à la suite de ses courses) jusqu'à la gare du Superviseur le plus proche du bastion, et le Superviseur le livre (`livraison_s` du réseau, 2 min). Seul ce qui tient dans le dépôt et dans les wagons part.
- **Troisième voie** `Voie::Train` à côté de « moi » (la marge) et « superviseur » (le confort, D861–D862). Le Logistic touche la **prime entière** et tout le civisme, sans acheminement à payer : c'est son métier. Le serveur compte la livraison à son arrivée comme les autres (table `bastion_livraisons`, voie « train »).
- **Interface** : au Quai, dans « Ton train », la partie « Ravitailler un bastion » : le bastion, les quantités (bouton « Tout ce qui tient » : stock, place au dépôt, place dans les wagons), la place au dépôt, la prime. Canal Radio : « Chargé dans ton train pour le bastion … ». À la Chambre de Commerce, les quatre avantages Logistic sont actifs. Wiki à jour.
- Choix PROVISOIRES (Q-K158). Tests : moteur 519 (`le_train_ravitaille_un_bastion`), serveur 85 + 34 (`la_bourse_de_fret_et_le_train_logistic` livre aussi un bastion).

**D947 · 12/12/2026 · Le front par la bourse de fret** (Jonathan, 12/12 : « oui, par la bourse », à Q-K158 : les autres colons peuvent confier leurs munitions au train pour le front) :
- **Un envoi pour un bastion** : à la bourse de fret (D945), « Pour » propose aussi les bastions du front, avec la place libre de leur dépôt (grisés quand ils sont pleins), dès que l'objet est des munitions, du carburant ou des plaques. On n'envoie pas plus que la place du dépôt (refus « dépôt plein »). Sa gare d'arrivée est celle du Superviseur le plus proche du bastion (`fret::gare_bastion`). Colonne `fret_envois.bastion`, destinataire vide (migration 0043).
- **Qui le porte** : le train Logistic qui le prend touche le prix offert, comme pour un colon ; passé le délai, les Superviseurs finissent la course et le prix va au Trésor (D945). Dans les deux cas, la livraison au bastion est inscrite d'office (voie « train » ou « superviseur ») : le Superviseur de la gare la livre `livraison_s` après l'arrivée en gare. Un Logistic qui coche « avec mon train » passe par D946 (rien à la bourse).
- **La prime à l'expéditeur** : prime entière et civisme du bastion, sans acheminement. Elle est due (`bastion_livraisons.a_payer`) et versée à la prochaine action de l'expéditeur, dans la même transaction que l'enregistrement de sa base ; jamais à la simple lecture de la base, qui n'est pas enregistrée (sinon le Trésor paierait sans que la base garde l'argent). L'envoi livré quitte la liste.
- Wiki à jour. Tests : serveur 85 + 34 (`la_bourse_de_fret_et_le_train_logistic` : envoi d'Helia pour le bastion 0, refus de la bauxite, prise par le train de Toren, voie « train » due, rien à la lecture, prime enregistrée à l'action suivante). Essai : 30 kg de munitions pour Brisant, échu, livré par les Superviseurs, prime de 9 TX versée à l'action suivante. Choix PROVISOIRES (Q-K159).

**D948 · 12/12/2026 · Refonte du train et des courses (cadre de Jonathan, à coder par lots)** (Jonathan, 12/12, après D947). Remplace peu à peu le train et la bourse de D945–D947 :
- **Couleur** : la ligue Logistic est violette (codé).
- **La Capitale a ses trains** : elle les charge et les envoie ravitailler ses bastions. Elle a des **lignes réservées** : « Superviseur Niv 10 peut faire passer 10 trajets d'un superviseur à un autre, 2 sont réservés à la Capitale ; si la Capitale n'en a pas besoin, les joueurs peuvent les utiliser ». Elle peut monopoliser des axes.
- **Le train est un vaisseau** : il prend un emplacement de flotte, comme les autres vaisseaux, mais ne circule que sur les lignes des Superviseurs de sa planète. Sa vitesse dépend de son chargement. Il est visible sur la carte, donc attaquable par une autre planète, mais très rapide, donc difficile à intercepter. On peut l'équiper de tourelles. Il est fait d'un **châssis train** et d'un **moteur rail**.
- **La course** : un colon dépose une course payée d'avance vers un autre colon, la planète, une ligue précise, ou lui-même. Il choisit le Superviseur d'arrivée et qui peut retirer la marchandise ; il peut changer qui peut la retirer jusqu'au dernier moment. Il ne peut plus annuler une fois la course prise en charge (par un joueur ou le service public).
- **Les colis** : le train ne prend que des colis. On achète un paquet, on y met les objets qu'on veut, puis on l'envoie à la course. Le paquet pèse la somme de ce qu'il contient ; seul son propriétaire connaît sa composition.
- **Délais** : après un délai sans preneur, le service public s'en charge. Le logisticien touche l'argent de l'envoyeur selon le délai qu'il met à prendre la commande ; la course doit être faite en moins de 24 h. Si elle a commencé mais ne va pas jusqu'au bout (déposée dans une autre gare), le service public achemine le colis et le logisticien ne touche rien. Un colis arrivé que personne ne retire part à une entreprise de seconde main de la Métropole.
- **Le Logistic pour lui-même** : il peut envoyer ses marchandises à bord de ses trains, mais paie à chaque gare le trajet jusqu'au point suivant, avec une réduction. Ni la Capitale ni le service public ne paient ces trajets.
- **Réponses du 12/12 (remplacent la ligne « Délais » ci-dessus)** :
  - **Trois urgences** choisies et payées par l'expéditeur : **prioritaire** (2 h pour qu'un joueur la prenne), **normale** (9 h), **non urgente** (24 h). Passé ce délai, le service public s'en charge.
  - Le livreur ne peut prendre la course que si son vaisseau peut charger le paquet. Dès qu'il le charge, il a **1 h** pour livrer un prioritaire, **3 h** pour un normal ou non urgent ; sinon le service public finit et le livreur n'est pas payé. Il n'est payé que s'il remplit toutes les conditions.
  - Le livreur **paie chaque Superviseur emprunté**, ou dispose d'un **abonnement**.
  - **Capacité** : un Superviseur de niveau N laisse N trains sur la voie en même temps (2 réservés à la Capitale, libres quand elle n'en a pas besoin). Chacun va à sa vitesse selon son chargement. Un train de plus attend en gare que la voie se libère.
  - **Pillage** : l'expéditeur perd le colis, sans remboursement (perte sèche) ; le livreur n'est pas payé ; le pilleur gagne le contenu.
  - **Non retiré** : après **24 h réelles** en gare, le colis est donné à l'entreprise de seconde main de la Métropole ; l'expéditeur n'est pas remboursé.
- **Fiabilité** : « il faut vraiment blinder le système pour qu'il n'y ait pas d'erreur ou de bug possible de colis perdu ». Un **historique du colis** doit toujours être consultable. Le train peut être pillé par une faction adverse : le colis est alors perdu (et l'historique le dit).

**D949 · 12/12/2026 · Lot 1 de la refonte du train : les colis et leur historique** (Jonathan, 12/12 : « oui, lot 1 », cadre D948 : « le train ne peut prendre que des items empaquetés », « seul son propriétaire connaît sa composition », « il faut vraiment blinder le système », « un historique du colis doit toujours être possible ») :
- **Emballer** (`fret::emballer`, `POST /api/colis/emballer`) : au Quai, « Tes colis », le colon compose un paquet (jusqu'à 12 objets différents, 20 t), le paie 25 TX et y met ce qu'il prend à l'Entrepôt. Tout est vérifié avant de rien prendre : soit le paquet est fait en entier, soit rien ne bouge. Mêmes objets interdits qu'au Comptoir. Le colis pèse la somme de son contenu. 20 colis en cours par colon au plus.
- **Défaire** (`fret::deballer`, `POST /api/colis/deballer`) : un colis encore à la base se défait ; tout revient à l'Entrepôt s'il a la place, le paquet est perdu.
- **Seul le propriétaire voit le contenu** (`GET /api/colis` ne rend que ses colis).
- **Blindage** (migration 0044) : table `colis` (états `pret`, `en_course`, `en_gare`, `livre`, `deballe`, `perdu`, `seconde_main`, contrôlés par la base). Un déclencheur écrit **lui-même** chaque changement dans `colis_historique` : aucun chemin du code ne peut déplacer un colis sans trace. Un colis ne s'efface jamais, une ligne d'historique ne s'efface ni ne se réécrit (déclencheurs qui refusent). Côté serveur, tout changement passe par `colis::transition`, qui ne déplace le colis que depuis l'état attendu (une seule ligne, sinon refus), dans la transaction qui enregistre la base.
- Interface : le bloc des colis au Quai (liste, contenu, « Défaire », « Historique » avec l'acteur et « il y a … »). Wiki à jour. Les courses (lot 2), le train vaisseau (lot 3), les voies (lot 4) et les trains de la Capitale (lot 5) restent à faire ; la bourse de D945–D947 marche toujours en attendant.
- Tests : moteur 521 (`un_colis_s_emballe_en_entier_ou_pas_du_tout`), serveur 90 + 35 (`les_colis_et_leur_historique` : tout ou rien, Varek ne voit ni ne défait le colis d'Helia, défait une seule fois, historique « emballe » puis « deballe », effacement et réécriture refusés). Essai : colis de bauxite et de cartouches UV emballé, défait, historique complet. Choix PROVISOIRES (Q-K161).

**D950 · 12/12/2026 · Réponses de Jonathan et lot 2 de la refonte du train : les courses** (Jonathan, 12/12 : « oui lot 2 », et ses réponses aux questions ouvertes) :
- **D947 revu** (« ce n'est pas le rôle des Traders, de la bourse ») : la bourse de fret refuse désormais un envoi pour un bastion. Le Logistic ravitaille toujours un bastion avec son propre train (D946). Les primes déjà dues (`a_payer`) sont encore versées.
- **Réponses notées, à coder plus tard** :
  - Q-K154 : les plans se trouvent dans les **camps de bandits** qui apparaissent, ou sur les **épaves** que Charly peut faire apparaître.
  - Q-K156 : le cadeau d'adhésion Logistic est **un plan** (PROVISOIRE : celui du châssis train, au lot 3).
  - Lignes et Superviseurs : la capacité dépend de l'état du Superviseur. À **75 % de dégâts**, aucune de ses lignes ne passe ; à 0 %, toutes (10 pour un niveau 10). Les autres planètes sabotent la logistique en attaquant les Superviseurs, qui ne peuvent pas être détruits (lot 4).
- **Les courses (codé)** :
  - L'expéditeur **se déplace** : « Porter à la gare et expédier » envoie un cargo de son Quai déposer un colis prêt à la gare la plus proche (aller et retour, Quai occupé). La course est payée d'avance selon l'urgence : **prioritaire** 300 TX (2 h pour la prendre, 1 h pour la livrer), **normale** 150 TX (9 h, 3 h), **non urgente** 60 TX (24 h, 3 h).
  - Il choisit la gare d'arrivée et **qui peut retirer** : lui, un colon, toute la planète ou une ligue, modifiable jusqu'au bout. Il choisit aussi **à qui la confier** : tout Logistic, **un Logistic précis**, ou **directement le service public**.
  - En gare, un Logistic la prend si son train peut la charger et la livrer dans le délai, sinon refus « course trop longue ». Il peut en prendre **plusieurs**, qui se suivent. Personne ne la prend à temps : le **service public** la porte (3 fois le temps du train) et le prix va au Trésor. Le Logistic qui la livre dans le délai est **payé à sa prochaine action** ; s'il était en retard, le service public finirait et il ne serait pas payé.
  - Une course **ne s'annule plus** une fois prise par un joueur ou le service public. Avant, l'expéditeur l'annule : le prix lui revient et il fait chercher son colis à la gare de départ.
  - Arrivé, le colis attend **24 h réelles** en gare : un ayant droit le fait chercher (un cargo rapporte le contenu à son Entrepôt). Jamais retiré, il part à la **seconde main** de la Métropole, sans remboursement.
- **Blindage** : table `courses` (migration 0045), jamais effacée. Chaque passage d'état est une mise à jour conditionnée à l'état attendu, et chaque changement de colis passe par `colis::transition`. Le temps avance au début de chaque route (`courses::avancer`, lignes verrouillées). Le déclencheur d'historique inscrit désormais toute écriture qui change quoi que ce soit (deux changements de retrait dans la même seconde en laissaient un seul). Le contenu n'est jamais montré aux autres colons.
- **Interface** : au Quai, la partie « Courses » (expédier, tes courses avec annuler / faire chercher / qui peut retirer, à faire chercher, courses à prendre, tes livraisons). Le formulaire « Nouvel envoi » de la bourse est retiré ; les envois déjà faits finissent leur route. Canal Radio : « Le cargo a déposé ton colis à la gare ». Wiki à jour.
- **Pas encore** : le train vaisseau (lot 3 : châssis train, moteur rail, emplacement de flotte, vitesse selon le chargement, tourelles, pillage), les voies, péages et abonnement (lot 4), les trains de la Capitale (lot 5). Un train qui prend plusieurs courses les fait **à la suite**, sans les regrouper dans un même trajet.
- Tests : moteur 524 (`un_colis_va_a_la_gare_en_train_puis_a_la_base`), serveur 95 + 36. Le parcours `les_courses_de_gare_en_gare` couvre l'expédition, le refus de la même gare, le changement de retrait, la prise, le refus d'une seconde prise et d'une annulation, le retrait refusé à l'expéditeur, le paiement à l'action suivante et l'historique complet. Il couvre aussi le service public, la seconde main et le prix au Trésor, l'annulation et le prix rendu, et l'effacement refusé. Essai : colis de bauxite expédié à Hautbourg, pris par le train d'EssaiVue, retiré ; transporteur payé 150 TX ; un retrait avec le Quai occupé est refusé sans rien changer. Choix PROVISOIRES (Q-K162).

**D951 · 12/12/2026 · Lot 3a de la refonte du train : le train est un vaisseau** (Jonathan, 12/12 : « oui lot 3 ») :
- **Lot 3 coupé en deux.**
  - 3a (ici) : construction, emplacement de flotte, vitesse selon la charge, tourelles, plan offert.
  - 3b (à suivre) : le pillage par les autres planètes. Il faut voir le train sur la carte, le rattraper en route et livrer combat, avec ses suites : l'expéditeur perd son colis sans remboursement, le Logistic n'est pas payé, le voleur gagne le contenu.
- **Construction.** Le train est fait d'un **châssis train** et d'un **moteur rail**, plus ses wagons.
  - Le châssis se fabrique à la presse du Chantier, par tout colon, avec son **plan** (consommé), 30 plaques et 10 fils.
  - Le moteur rail est fabriqué par les Workers (10 plaques, 15 fils).
  - La locomotive ne se fabrique plus. Une ancienne locomotive vaut encore les deux, et un train mis en service avec elle la rend quand on le range.
- **Cadeau d'adhésion Logistic** (Q-K156) : le plan du châssis train, une fois par compte. Ceux qui ont adhéré avant ne le reçoivent pas.
- **Emplacement de flotte.** En service, le train prend le **dernier emplacement de flotte** du Spatioport, qui doit être vide (refus « emplacement_train_pris »).
  - La barre de gauche montre une flotte de moins, et on ne forme plus de flotte à cet emplacement.
  - Le Spatioport ne descend pas sous ce qu'il faut.
  - Un train d'avant D951 à côté d'une flotte déjà formée là ne la cache pas.
- **Vitesse selon la charge.** À vide, 300 km/h ; plein, il perd `charge_pct` = 40 % de sa vitesse.
  - La charge, c'est le colis ou la cargaison, plus ses tourelles.
  - Il rejoint la gare de départ à vide, puis file chargé.
  - Le délai d'une course se juge sur le trajet chargé.
- **Tourelles.** Jusqu'à 4, montées et démontées en gare, à l'arrêt, depuis l'Entrepôt (Quai, « Ton train »). Elles reviennent à l'Entrepôt quand on range le train.
  - Elles ne tirent pas encore : le combat vient au lot 3b, avec leurs munitions.
- **Pas encore** : le pillage (3b) ; les lignes, les dégâts des Superviseurs, les péages et l'abonnement (lot 4) ; les trains de la Capitale (lot 5). Les plans dans les camps de bandits et les épaves (Q-K154) viendront avec eux.
- **Tests.**
  - Moteur 526 : `le_train_est_un_vaisseau` couvre les pièces, l'emplacement pris ou libre, la vitesse vide et pleine, les tourelles (max, refus, en route), le rangement et l'ancien train. `le_plan_du_chassis_train` couvre les recettes et le cadeau.
  - Serveur 95 + 36.
  - Essai : tourelle laser montée sur le train d'EssaiVue ; 299 km/h à vide, 180 plein ; une seule flotte dans la barre.
- Choix PROVISOIRES : Q-K163.

**D952 · 14/12/2026 · Lot 3b de la refonte du train : le pillage des trains par les autres planètes** (Jonathan, 12/12 : « oui lot 3b » ; cadre D948 : « visible et attaquable par les autres planètes, mais rapide » ; « pillé : l'expéditeur perd son colis sans remboursement, le Logistic n'est pas payé, le voleur gagne »).

**Voir un train**
- Depuis la carte d'une autre planète, un colon voit les trains chargés d'une course : leur ligne, l'heure où ils arrivent, leur poids et leurs tourelles. Jamais leur contenu (`GET /api/trains/{planete}`).
- Un colon ne voit pas les trains de sa propre planète par ce moyen.

**L'attaquer**
- Il faut être Major, comme pour un raid, et avoir une flotte armée en escale sur cette planète (« Piller avec … », `POST /api/piller-train`).
- La flotte doit atteindre un point de la ligne avant que le train y passe. Sinon, refus « train trop rapide ».
- Partie piller, la flotte n'est plus en escale : elle ne peut ni raider, ni rentrer, ni repartir piller (refus « flotte occupée »).

**Le combat**
- Il se joue au départ, à l'identique, car le train ne change plus en route ; ses suites ne tombent qu'à l'heure de la rencontre.
- Le train combat avec sa motrice et ses tourelles.
  - La motrice n'a pas d'arme. Son blindage est de 120 et son armure lourde.
  - Chaque tourelle tire avec les munitions à bord et garde la motrice : tant qu'une tourelle tient, la motrice est moins touchée.
- Le train est pillé si sa motrice tombe pendant le combat ; sinon, il passe.

**Les suites, à l'heure de la rencontre**
- Pour la flotte : blessures, munitions brûlées, message au Canal Radio. Si le train est pillé, sa soute prend ce qui y tient du colis. À 0 %, elle est rapatriée, soute perdue.
- Pour la course et le colis : la course passe « pillée » et le colis « pillé », inscrit dans son historique avec le voleur.
  - L'expéditeur n'est pas remboursé et le Logistic n'est pas payé.
  - Les munitions tirées par les tourelles sont ôtées du train dès l'attaque.
- Chaque attaque, pillée ou repoussée, est gardée dans la table `pillages` (migration 0046). On ne peut ni l'effacer, ni la changer.

**Les munitions à bord**
- Le Logistic règle en gare, à l'arrêt, les munitions à bord, jusqu'à 400 kg (Quai, « Ton train »).
- Elles sont prises à l'Entrepôt ou y reviennent, comptent dans la charge, et reviennent toutes à l'Entrepôt quand on range le train.

**Pas encore**
- Le Logistic n'a pas de message au Canal Radio quand son train est attaqué ; il voit la course pillée et l'historique du colis.
- Pas de replay du combat.
- Les lignes, les dégâts des Superviseurs, les péages et l'abonnement (lot 4) ; les trains de la Capitale (lot 5).

**Tests**
- Moteur 532 : rencontre, pillage, train trop rapide, flotte hors escale, tourelles qui défendent, butin limité à la soute, munitions du train.
- Serveur 98 + 37 : le parcours `un_train_pille_par_une_autre_planete` couvre :
  - la liste des trains vue d'une autre planète, et vide chez soi ;
  - le pillage et le refus d'un second ;
  - la course et le colis pillés, l'historique, personne payé ni remboursé ;
  - le butin dans la soute à la rencontre, le message du Canal Radio, l'effacement refusé.
- Essai : munitions laser réglées à bord du train d'EssaiVue (200 kg).
- Le parcours d'attaque n'a pas été joué au navigateur : il faut un compte sur une autre planète en escale.
- Choix PROVISOIRES : Q-K164.

**D953 · 14/12/2026 · Lot 4 de la refonte du train : les lignes des Superviseurs** (Jonathan, 14/12 : « oui lot 4 »). Ses mots :
- 12/12 : « le bon fonctionnement des lignes dépend de l'état des Superviseurs : si 75 % de dégâts, aucune ligne de ce Superviseur ne peut être utilisée ; à 0 % de dégâts, fonctionnement normal, donc 10 lignes pour lvl 10. Les autres planètes peuvent saboter la logistique en s'en prenant aux Superviseurs, en les attaquant ou en les abîmant. Un Superviseur ne peut pas être détruit. »
- Cadre D948 : N trains à la fois, dont 2 réservés à la Capitale ; un train de plus attend ; le livreur paie chaque Superviseur utilisé, ou a un abonnement ; réduction pour ses propres marchandises ; la Capitale et le service public ne paient pas.

**Lignes**
- Le niveau d'un Superviseur est celui de la Gare de sa région (chantier `superviseur_gare`, D937).
- Ses lignes : 4, plus 2 par niveau.
- Ses dégâts les ferment en proportion : toutes à 0 % de dégâts, aucune à 75 % ou plus, ni en panne. Les sabotages des autres planètes (D817), comme les structures prises par l'Essaim, coupent donc la logistique.
- Un Superviseur ne se détruit pas : à 0 %, il tombe en panne puis se répare (D817).
- La réserve de 2 lignes de la Capitale est aux joueurs tant qu'elle n'a pas ses trains (lot 5).

**Route**
- Le train va de gare en gare par les Superviseurs qui ont une ligne ouverte, au plus court, par tronçons de 90 km au plus (`moteur::lignes::route`, Dijkstra).
- Sans route, la course ne se prend pas : refus « ligne coupée ». Un Logistic voit alors « ligne coupée » au lieu du bouton Prendre.

**Capacité**
- Un train occupe une ligne de chaque Superviseur de sa route, de son chargement à son arrivée.
- Si l'un d'eux est plein, le train attend en gare qu'une ligne se libère. Le délai de livraison court depuis le chargement.
- Une prise à la fois par planète (verrou), pour que la dernière ligne n'aille pas à deux trains.

**Péage**
- 15 TX par Superviseur traversé, au Trésor de la planète, payé en prenant la course. Moitié pour son propre colis ; rien pour un abonné. Le service public ne paie pas.
- Le péage estimé s'affiche sur chaque course à prendre, et le péage payé sur les livraisons.
- Route et péage gardés sur la course (migration 0047).

**Abonnement** : 2 000 TX au Trésor pour 7 jours réels, prolongeable (Quai, « Ton train »). La partie « Lignes des Superviseurs » dit aussi combien de Superviseurs font passer des trains, combien sont coupés ou abîmés.

**Pas encore**
- Le ravitaillement des bastions par le train (D946) ne passe ni par les lignes ni par le péage.
- Un train déjà en route n'est pas arrêté si un Superviseur de sa route est abîmé après son départ.
- Les trains de la Capitale (lot 5).

**Tests**
- Moteur 537 : lignes selon les dégâts et réserve de la Capitale ; route qui évite un Superviseur coupé, gare de départ coupée, toutes les gares reliées ; un train de trop attend ; péage.
- Serveur 100 + 38 : le parcours `les_lignes_des_superviseurs` couvre :
  - le péage estimé, puis le Superviseur de départ saboté à 80 % : ligne coupée, prise refusée, `/api/lignes` à 0 ligne ouverte ;
  - réparé : prise, péage payé au Trésor, route gardée ;
  - l'abonnement refusé à un non-Logistic, puis payé, et la course suivante sans péage.
- `un_train_pille_par_une_autre_planete` compte maintenant le péage.
- Essai : la partie « Lignes » d'EssaiVue (16 Superviseurs sur 23 ouverts) et l'abonnement payé.
- Choix PROVISOIRES : Q-K165.
- **Réparé le 14/12** : le parcours `les_hordes_de_l_essaim` dépendait de la date, par deux causes ; le jeu n'avait pas de défaut.
  - Le barrage rompu plus haut dans le test retraçait aussi la horde vers la base de Tom, dont l'arrivée suivait alors le chemin du jour : il est refermé avant cette partie.
  - Une horde peut viser un Superviseur (D938, tirage selon l'heure) : le test l'accepte.

**D954 · 14/12/2026 · Lot 5 de la refonte du train : les trains de la Capitale** (Jonathan, 14/12 : « oui lot 5 » ; cadre D948 : « la Capitale a ses propres trains pour ravitailler ses bastions, et des lignes réservées : 2 réservées à la Capitale, utilisables par les joueurs quand la Capitale n'en a pas besoin » ; « la Capitale et le service public ne paient pas ») :
- **Ses trains** : ce sont les lots de l'acheminement (D864) en route de nœud en nœud, de la Capitale aux bastions.
- **Ses lignes** : chacun prend une ligne de sa réserve de 2 au Superviseur qu'il quitte et à celui qu'il rejoint (`moteur::lignes::trains_capitale`). Ces lignes manquent alors aux joueurs ; libres, elles leur reviennent.
- **Pas de péage** pour la Capitale.
- **La règle des 75 % vaut aussi pour elle** : un Superviseur sans ligne ouverte bloque ses lots, comme un Superviseur hors service bloquait avant, et les bastions concernés sont « coupés ». Saboter les Superviseurs coupe donc le ravitaillement. Une Métropole ou la Capitale ne bloque toujours qu'hors service.
- **Interface** : la partie « Lignes des Superviseurs » du train dit combien de lignes les trains de la Capitale prennent ; `/api/lignes` donne, par Superviseur, les lignes prises et celles de la Capitale.
- **Pas encore** :
  - les trains de la Capitale ne se pillent pas et ne se voient pas sur la carte ;
  - la place qu'ils prennent est celle du moment : un train de joueur qui part plus tard ne prévoit pas leurs passages futurs ;
  - le ravitaillement des bastions par le train d'un Logistic (D946) reste hors des lignes.
- **Tests** :
  - Moteur 538 (`les_trains_de_la_capitale`).
  - Serveur 100 + 38 : `les_lignes_des_superviseurs` vérifie qu'un lot en route prend une ligne de la réserve. Au Superviseur saboté à 80 %, aucune ligne n'est ouverte, donc rien à prendre. Réparé, sa ligne est prise.
  - Essai : `/api/lignes` répond (aucun lot en route ce jour-là).
- Choix PROVISOIRES : Q-K166.

**La refonte du train (D948) est codée en entier** : colis (D949), courses (D950), train vaisseau (D951), pillage (D952), lignes (D953), trains de la Capitale (D954).

**D955 · 14/12/2026 · Réponses de Jonathan sur la refonte du train (à coder)** (Jonathan, 14/12, au questionnaire) :
- **Aller en gare** (Q-K162) : l'expéditeur porte son colis à la gare avec **une flotte**, visible et attaquable en route, au lieu du cargo invisible de D950.
- **Défense du train** (Q-K164) : la planète du train peut **intercepter le pilleur**. Ses colons voient la flotte du pilleur en route vers le train et peuvent lui couper la route, comme pour un raid (D688). Pas d'escorte ni de prime pour l'instant.
- **Péages** (Q-K165) : ils vont **à la région** du Superviseur traversé, pas au Trésor de la planète.
- **Trains de la Capitale** (Q-K166) : ils sont **visibles et pillables** par les autres planètes, comme ceux des Logistic.

**D956 · 14/12/2026 · Le péage va à la région (D955 codé, 1/4)** :
- Le péage d'une course est partagé entre les Superviseurs de sa route.
- Chaque part va au chantier de la Gare de la région du Superviseur (`superviseur_gare@région`, D937), comme des TX donnés au projet. Il passe le niveau si ses plaques sont déjà réunies : les péages font ainsi monter les lignes de la région.
- Ce qui dépasse le besoin en TX du niveau, ou un chantier au maximum, va au Trésor.
- Aucun don n'est inscrit au nom du Logistic (ce n'est pas un don).
- L'abonnement va toujours au Trésor. PROVISOIRE (Q-K167).
- Test : `les_lignes_des_superviseurs` vérifie que le péage entier arrive (Gares plus Trésor) et que les Gares en reçoivent.

**D957 · 14/12/2026 · La planète du train intercepte le pilleur (D955 codé, 2/4)** :
- **Voir** : les colons de la planète du train voient sur leur carte les flottes d'autres planètes parties piller un de ses trains (`GET /api/pilleurs-trains`), de leur Métropole d'escale au point de rencontre.
- **Intercepter** : une flotte armée de la planète peut couper la route du pilleur (« Intercepter avec … », `POST /api/intercepter-pilleur`). Il faut qu'elle atteigne un point de sa route avant qu'il n'arrive au train, sinon refus « pilleur hors d'atteinte ». C'est le même calcul que pour l'interception d'un raid (D688).
- **Le combat** : joué au départ, gardé des deux côtés. Les suites tombent à l'heure de la rencontre, avec les messages du Canal Radio de D688.
- **Si le pilleur tombe** : il est rapatrié, soute perdue, et il ne pille pas. La course redevient normale (`pille_le` effacé) et le colis continue.
- **S'il tient** : il pille comme prévu, et garde le pire de ses deux blessures.
- **Une seule interception par pillage**, gardée dans `pillages_interceptions` (migration 0048), qu'on ne peut ni effacer, ni changer.
- **Pas encore** : pas de prime sur la tête du pilleur, et pas de sonar. Toute la planète le voit, où qu'il soit. PROVISOIRE (Q-K168).
- **Tests** :
  - Moteur 540 : `la_planete_du_train_intercepte_le_pilleur`.
  - Serveur 103 + 39 : le parcours `la_planete_du_train_intercepte_le_pilleur` couvre la liste vue de Teide et vide pour l'autre planète, l'interception, le pilleur tombé, la course redevenue normale, le refus d'une seconde interception, et la flotte du pilleur rapatriée sans butin.

**D958 · 14/12/2026 · Les trains de la Capitale se pillent (D955 codé, 3/4)** :
- **Voir** : depuis la carte d'une autre planète, on voit aussi les trains de la Capitale, c'est-à-dire ses lots de l'acheminement en route d'un nœud à l'autre : leur ligne, leur heure, leur poids et leurs tourelles.
- **Défense** : chaque train de la Capitale porte 2 tourelles de mitrailleuse Gen I, avec 50 kg de munitions chacune.
- **Piller** : comme un train de Logistic (D952). Pillé, le lot est marqué à l'heure de la rencontre et disparaît alors de l'acheminement : le bastion ne le reçoit pas. Le pilleur emporte les munitions, le carburant et les plaques qui tiennent dans sa soute.
- **Défendre** : la planète du train voit ces pilleurs et peut les intercepter (D957). Un pilleur tombé ne prend rien et le lot continue.
- **Base de données** : un pillage vise une course ou un lot (`pillages.lot`, `pillages.planete`, migration 0049).
- **Limite** : les étapes de la Capitale durent 1 à 2 minutes (`relais_s` 60, `livraison_s` 120). En pratique, on ne rattrape que les trains qui quittent la Métropole où l'on fait escale. Je n'ai pas changé ce rythme, qui règle l'équilibre du front. PROVISOIRE (Q-K169).
- **Tests** :
  - Moteur 541 : `un_lot_pille_n_arrive_pas`.
  - Serveur 103 + 40 : le parcours `un_train_de_la_capitale_se_pille` couvre le train vu d'Aliare, le pillage, le lot marqué, le refus d'un second pillage et le pilleur vu de Teide.

**D959 · 14/12/2026 · Une flotte porte le colis à la gare (D955 codé, 4a/4)** :
- **Expédier** : on choisit une flotte posée à la base, libre, qui a la place dans sa soute. Elle charge le colis (son poids compte dans la soute) et part pour la gare la plus proche, par un vrai trajet sur la carte, visible. Le cargo invisible de D950 n'est plus utilisé.
- **En route** :
  - la flotte ne va nulle part ailleurs que sa gare (refus « flotte occupée » ou lieu inaccessible) ;
  - elle ne saute pas vers une autre planète et ne se défait pas ;
  - arrêtée en chemin (un ver, la marée), elle garde le colis et peut repartir pour sa gare.
- **Dépôt** :
  - Arrivée, elle dépose le colis (Canal Radio) : la course s'ouvre à l'heure du dépôt. Le serveur lit les dépôts dans la base de l'expéditeur, avancée jusqu'à maintenant sans l'enregistrer.
  - Tombée en route, elle perd le colis : course « perdue », colis « perdu », et le prix de la course revient à l'expéditeur à sa prochaine action.
- **Pas encore (D960)** : le pillage de ces convois par les autres planètes. Aujourd'hui, ils sont exposés aux dangers, aux vers et aux combats du chemin.
- **Base de données** : courses `flotte` et état `perdue` (migration 0050).
- **Tests** :
  - Moteur 544 : `une_flotte_porte_le_colis_a_la_gare` (soute pleine, pas sur place, garde de la destination, dépôt à l'heure, perte).
  - Serveur 103 + 41 : le parcours `une_flotte_porte_le_colis_a_la_gare` (dépôt puis course ouverte à son heure ; perte, colis perdu, prix rendu). Les autres parcours de courses fournissent une flotte.
  - Essai : le formulaire propose les flottes posées à la base ; sans flotte, il est fermé.

**D960 · 14/12/2026 · Les convois de colis se pillent (D955 codé, 4b/4)** :
- **Voir** : depuis la carte d'une autre planète, on voit aussi les convois, c'est-à-dire les flottes qui portent un colis à leur gare (« Convoi de … ») : leur gare, leur poids, leurs véhicules armés et l'heure de leur arrivée.
- **Piller** : une flotte armée en escale (il faut être Major) les rattrape comme un train. La route est approchée en ligne droite, du début à la fin du trajet. Le combat est celui d'une interception, flotte contre flotte (D688), joué au départ et gardé chez l'un et l'autre ; ses suites tombent à la rencontre.
- **Si le convoi tombe** : le colis est pillé. La course passe « pillée », le colis « pillé » (avec le voleur dans l'historique), et l'expéditeur n'est pas remboursé, à la différence d'une perte (D959).
- **S'il tient** : il continue, blessé.
- **Défendre** : la planète du convoi peut intercepter le pilleur (D957). Tombé, il ne pille pas, et le convoi n'est plus attaqué.
- **Tous les objectifs de D955 sont codés** (D956 à D960).
- **Tests** : serveur 103 + 42, avec le parcours `un_convoi_de_colis_se_pille` : le convoi vu d'Aliare, le pillage, le convoi qui ne se pille plus, sa chute à l'heure dite, la course et le colis pillés, et pas de remboursement.
- Choix PROVISOIRES : Q-K170.

**D961 · 14/12/2026 · Réponses de Jonathan sur les pillages et les convois (à coder pour les deux premières)** (Jonathan, 14/12, au questionnaire) :
- **Pilleurs vus** (Q-K168) : **au sonar seulement**. On ne voit un pilleur de train ou de convoi que dans le rayon d'un Superviseur en service, ou si une de nos flottes l'a vu, comme les raids (D826).
- **Trains de la Capitale** (Q-K169) : **à la vitesse d'un train**. Chaque étape dure le temps d'un train entre les deux gares, et non plus 1 à 2 minutes : plus exposés, au prix d'un ravitaillement du front un peu plus lent.
- **Convoi après le dépôt** (Q-K170) : la flotte **reste en gare**, comme aujourd'hui ; le joueur la renvoie où il veut.
- **Production** : pas encore. La refonte du train (D948 à D960) reste sur le site de test, pour qu'il l'essaie.

**D962 · 14/12/2026 · Le sonar et la vitesse des trains de la Capitale (D961 codé)** :
- **Pilleurs au sonar** : la liste des pilleurs de trains et de convois (`/api/pilleurs-trains`) ne montre que ceux qu'un Superviseur en service repère (Radar de sa région, rien pendant un Blackout), ou qu'une de mes flottes a eus dans son rayon. C'est le même calcul que pour les pillards de raids (D826, D844, D851).
- **Interception** : on ne coupe la route que d'un pilleur vu (refus « pillard_cache », comme pour un raid).
- **Trains de la Capitale à la vitesse d'un train** : chaque étape d'un lot dure le temps du train à vide entre les deux nœuds (ou jusqu'au bastion pour livrer), au moins `relais_s` (`livraison_s`) (`logistique::duree_etape`). La prévision `duree_route` (le ravitaillement attendu des bastions) suit.
- **Tests** : moteur 544 (les tests de l'acheminement comptent avec ces durées), serveur 103 + 42.
- **Pas fait** : un parcours où le pilleur reste caché, car le banc d'essai force le repérage.

**D963 · 14/12/2026 · La liste du 14/12 (« Problem et idée 14-12-26 ») : tri, réponses de Jonathan, lots 1 à 7 lancés** (Jonathan, 14/12) :
- **Tri** : 3 bugs (Comptoir et Sellr, LePlein sans validation, AstroCasse qui livre d'office), retouches d'interface (I1 à I20), changements de règles (R1 à R13), nouvelles idées (N1 à N12). Ordre en 20 lots, un commit par lot sur `main`. **Lots 1 à 7 lancés** (bugs, retouches, navigation, Canal Radio, flotte et quai, équipement des véhicules, catalogue des objets) ; les autres attendent.
- **Générations** : 5 à terme, peut-être plus ; **2 seulement pendant le développement** (D903 tient).
- **Types d'attaque** : UV devient **Magique** le temps du développement. Les familles Mitrailleuse, Laser, Obus, UV (D841) **disparaissent** au lot « armes et armures ». Six types : Normal, Perçante, Siège, Magique, Chaos, Héros.
- **Tableau des classes** : les chiffres sont les points d'attaque et de défense par défaut, à équilibrer (au simulateur). Le **Chasseur** prend facilement l'ascendant sur Stockeur, Ravitailleur, Réparateur… ; l'**Intercepteur** est son contre. Équilibrage et contres laissés à Code.
- **Noms** : la classe « Cargo » devient **Stockeur** ; **Cargo** est le nom du vaisseau volant (Stockeur aérien) ; le Ravitailleur aérien prend un autre nom (à trouver).
- **Eau** : toutes les planètes sont rendues sans eau ; l'eau s'ajoute par un **calque**.
- **Essaim jouable** par un humain et par un bot, construit avec la même logique que le joueur (Châssis-Véhicule-Essaim, « Ver de l'Essaim » ; pas de noms venus de StarCraft).
- **Fluides** : l'Entrepôt de la colonie et des bastions a un **stockage Cuve** pour les liquides ; les flottes ont un bâtiment **Réservoir** (eau, carburant). Consommation **au km**.
- **Centrale** : la puissance thermique n'est pas prête ; à imaginer ensemble (une **température** qui limite le fonctionnement et le surcadençage).
- **Dôme** : les générateurs donnent les PV du bouclier, la vitesse de recharge et la consommation.
- **Monnaies** : chaque planète a sa monnaie qui fluctue légèrement ; seul le **Px** est fixe. **Bureau de change** dans chaque Capitale, avec des frais ; les Traders offrent le change moins cher dans leur Bourse.
- **Workers et grande quantité** : pas une pénalité visible ; quelque chose d'insidieux (un **temps de chauffe**, par exemple) qui rend la production de masse rentable et pas l'unité.
- **Prêts** : Floresance (institution de la Capitale) prête à tout le monde ; un Trader peut refuser ou ne pas pouvoir servir tout le monde : concurrence saine. Le prêt du tuto se prend chez Floresance.
- **Stations (Trader, Support)** : bâtiment qui se déplace très lentement sur la vue Surface, actif seulement **déployé**, **replié** pour bouger ; plusieurs par joueur possible, chacune monopolise une flotte, qui ne contient rien d'autre.
- **Location** : une **durée**, pas une fin au changement de saison.
- **Raids en train** : la minute démarre au **premier passage**.
- **Sous-sol** : la carte du sous-sol reste en essai ; le système par profondeur est pour la **pompe et la foreuse**, comme décrit.
- **Descriptions d'objets** : les deux de la liste sont des exemples du ton ; Code en écrit dans cet esprit.
- **Badges** : automatiques ou donnés par l'équipe animation, au bon sens de Code.

**D964 · 14/12/2026 · Lot 1 de la liste du 14/12 : trois bugs** (D963) :
- **Comptoir** : on ne met plus en vente que des unités entières (le vrac en kg entiers), comme une vente aux compagnies (`comptoir::mettre_en_vente`, refus « QuantiteInvalide » sous 1 ou avec une fraction ; test `le_vrac_se_vend_en_kg_entiers`). Le Comptoir ne propose plus les miettes (moins d'1 kg) qu'une vente à Sellr laisse à l'Entrepôt. Le moteur retirait déjà la marchandise à la vente ; si Jonathan revoit le cas avec plus d'1 kg, il faudra l'objet et la quantité pour le refaire.
- **LePlein** : choisir le combustible ne déclenche plus rien. Abonnement en cours : un cadre dit ce qui va changer, « Valider : plein au … » (ou « arrêter le plein »), « Garder le réglage actuel ». Sans abonnement : « Souscrire » envoie le choix et l'abonnement ensemble (un lot).
- **AstroCasse et tous les paniers** : une flotte arrêtée dans la ville du panier l'emporte : « Charger dans … » (sans livraison, achat sur place pour chaque article, D544), avec le poids du panier et la place libre de la soute si elle ne suffit pas ; « Livrer à la base » reste dessous. Le panier n'est plus livré d'office.

**D965 · 14/12/2026 · Lot 2 de la liste du 14/12 : petites retouches d'interface** (D963) :
- **Départ impossible** : sur la carte, le refus (« Il manque un équipement à un véhicule : il ne peut pas partir », énergie, CPU, trop lourd…) est sur **fond rouge**.
- **Quai** : plus de titre « Fret · gares des Superviseurs » ni de son texte d'introduction ; le train des Logistic, les envois en cours, les colis et les courses restent au Quai.
- **Vue Surface** : la saison n'est plus écrite sur la carte (le bandeau du haut la donne) ; la marée reste.
- **Chez Sellr** (et les autres acheteurs) : plus de liste « Tout ce que … rachète ».
- **Capitale** : plus de boîte « Missions du front » ; les bastions se ravitaillent depuis leur page et la couche Front.
- **Superviseurs, bastions, couvées** : plus d'onglets de l'un à l'autre en haut de ces pages résumés (on y va par la colonne de gauche).
- **Commandement** : les opérateurs d'abord, les **modules dessous**.
- **Entrepôt** : la quantité est écrite **sur l'illustration** de chaque objet (pastille en bas à droite) ; sous l'image, la valeur chez l'acheteur.
- **Charly devient Savanah** à l'écran (son identifiant reste `charly`, les parties en cours ne changent pas). La clé à molette s'appelle **le Debugger**.
- Les descriptions d'objets dans le ton demandé viennent avec le lot 7 (catalogue des objets).

**D966 · 14/12/2026 · Lot 3 de la liste du 14/12 : navigation, notifications, Superviseur, épave, terre** (D963) :
- **Positions cliquables** : une ligne du journal qui cite une position (annonce NNN, éclosion, camp découvert, point d'intérêt de Savanah) porte ce point. Dans le Canal Radio, les **coordonnées sont cliquables**, et son lien « Carte » y mène : la carte s'y centre et ouvre ce qui s'y trouve (le lieu à moins d'1 u), sinon la fiche du point, d'où l'on y envoie une flotte (`ui.ouvrirPoint`, `suivreLien`).
- **Avis en bas à droite** : l'avis éphémère d'un message du journal garde son lien ; un clic y mène (la position comprise).
- **Livraisons en cours** : un encart discret en bas à droite (`Livraisons.svelte`) : « n livraisons en cours » et le temps de la prochaine ; un clic déplie la liste (compagnie, contenu, compte à rebours). Le visiophone ne les montre plus que pendant la prise en main et sur téléphone.
- **Superviseur** : un clic sur la carte ouvre sa **fiche**, avec « Voir l'intérieur du Superviseur » (remplace D918).
- **Épave et autres lieux** : une flotte envoyée vers un lieu y arrive pendant qu'on regarde la carte, toujours menée : la fiche du lieu se rouvre d'elle-même, avec « Récupérer ». Une autre fiche ouverte ou une autre flotte choisie l'annulent.
- **Véhicules au sol** : le **Buggy ne survole plus** (`survol = false`) : il roule par la terre (D637 et Q-K51 ne valent plus), comme Jonathan le veut pour tout terrestre. Pendant « Se déplacer » d'une flotte au sol, ce qu'elle ne peut pas atteindre par la terre (eau, roche, autres terres) est **grisé** (`trajets::cases_atteignables`, `flottes::cases_atteignables`, wasm `cases_atteignables`) et l'aide le dit. Test `les_cases_atteignables_suivent_les_morceaux` ; le test du camp de marché noir passe par un chemin tout en terre.
- Conséquence à surveiller : le Buggy peut maintenant être pris par la marée comme les autres véhicules qui roulent (D695).

**D967 · 14/12/2026 · Lot 4 de la liste du 14/12 : le Canal Radio en trois fréquences, l'historique au Dossier militaire** (D963) :
- **Trois onglets** en jeu libre : **Planète** (le tchat de la planète), **Ligue** (le tchat de sa ligue), **Infos NNN** (NNN, PNN, l'Effort de Guerre, le Trésor public, la Régie des réseaux, les vibrations des vers). On écrit dans l'onglet ouvert (pas dans Infos).
- **Fréquence de ligue** : **commune à toutes les planètes** (PROVISOIRE : Jonathan peut la vouloir par planète) ; coupée comme le reste par un Superviseur à 0 % (D817). Sans ligue : « adhère à une ligue à la Capitale ». Serveur : colonne `tchat.ligue` (migration 0051), `messages_ligue` et `ligue` dans `TchatPlanete`, `ligue` dans `DemandeMessage` (refus « sans_ligue ») ; parcours `le_tchat_de_la_ligue`.
- **Historique des actions** : sous-page du Dossier militaire (`/dossier/historique`, lien en haut du Dossier et dans la Radio) : le journal de bord de la base (cargos, flottes, combats, chantiers) et celui de la session, filtre Tout / Alertes, positions cliquables (D966).
- Pendant la **prise en main**, rien ne change : le canal reste le journal de bord, avec les commandes (l'IA s'en sert).
- **Défaut corrigé** : les nouvelles de la planète (Effort de Guerre, Trésor public, Régie des réseaux) étaient rangées avec la base, faute de comparer les sources en majuscules.

**D968 · 14/12/2026 · Lot 5 de la liste du 14/12 : la soute véhicule par véhicule, l'échange entre véhicules** (D963) :
- **Résumé de la flotte** : sous la soute commune, « Véhicule par véhicule » : chaque véhicule (lien vers sa vue Composant), sa part de la soute commune en kg, et ce que portent ses stockages (cellules, Moteur M4, équipage, eau, munitions…).
- **Échange entre véhicules** : nouvelle action `TransfererContenu { flotte, position, equipement, objet, vers }` : un objet passe du stockage d'un véhicule à celui d'un autre véhicule de la **même flotte, arrêtée** (au Quai comme ailleurs), sans passer par la soute ; il se range dans le premier équipement du véhicule d'arrivée qui l'accepte et a la place ; sinon refus, rien ne bouge. Dans la fiche d'un contenu, un bouton « Passer au véhicule … » par véhicule qui peut le recevoir. Test `un_contenu_passe_d_un_vehicule_a_l_autre`.

**D969 · 14/12/2026 · Lot 6 de la liste du 14/12 : l'équipement des véhicules** (D963) :
- **Installer, activer** : dans la vue d'un véhicule, un clic sur une pièce de la soute ouvre toujours un panneau (sélection `installer`) : « Installer dans le … » pour un Bâtiment-Véhicule, « Activer : ranger dans … » pour ce qui se range dans l'un d'eux (Moteur M4, cellules, équipiers). Il dit où la pièce va et son poids ; rien ne s'installe d'un clic. Le bouton « Installer… » d'un équipement manquant ouvre le même panneau. Vaut aussi pendant la prise en main (consigne de l'IA mise à jour, le bouton du panneau clignote).
- **Bouton « Équipement »** : à la place d'« Améliorer » et « Démonter », un seul bouton ouvre le panneau qui améliore ou démonte ; ce panneau n'a plus de bouton Annuler.
- **Délai d'amélioration** : comme les bâtiments de la colonie, l'emplacement amélioré (équipement ou soute) se recharge avant la suivante : `amelioration_recharge_s × croissance_recharge^(niveau atteint − 2)`, divisé par la vitesse du Chantier, rien pendant la prise en main. **PROVISOIRE (Q-K171)** : 60 s et × 1,5 (1 min vers le niveau 2, environ 26 min vers le 10). Le niveau monte tout de suite (comme la colonie). `Vaisseau.recharges`, refus `RechargeEnCours` ; le panneau dit la recharge à venir et celle en cours.
- **Fiche du véhicule** : ses types d'attaque (ce que portent ses Bâtiments-Véhicule : la famille d'une tourelle, Normale sinon ; « Aucune arme ») et son armure (celle de son type, D841). Les **passifs** des équipiers allumés à bord, en forme (Navigation de Graham, Cartographie de Savanah), sont dits sous les chiffres, avec leur effet.
- Le simulateur n'améliore pas d'équipement ni n'échange entre véhicules : rien à lui apprendre.
- **Q-K171** : la durée des recharges d'amélioration des véhicules (60 s × 1,5 par niveau) convient-elle ?

**D970 · 14/12/2026 · Lot 7 de la liste du 14/12 : le catalogue des objets** (D963) :
- **Où il s'utilise** : chaque fiche d'objet a une ligne « S'utilise » (Raffinerie, Fonderie, Façonneuse, Chantier, Recycleur, Centrale, Excavation, Commandement, Périmètre, Spatioport, Véhicule : tel Bâtiment-Véhicule, CoyoTech, Fret…), **lue dans les données** (recettes, Bâtiments-Véhicule, catégories : `lib/usages.ts`), pour rester juste quand elles changent ; « Nulle part pour l'instant : il se vend » sinon.
- **Descriptions** : une quarantaine d'objets ont une description dans le ton des deux exemples de Jonathan (« Il paraît que c'est un bon débouche-évier » va au carburant), en italique en tête de la fiche (objet, pièce à installer) et dans le Wiki. Elles ne disent rien des règles : l'effet et l'usage restent dessous.
- **Wiki** : les objets sont **rangés par catégorie** (un groupe par catégorie, dans l'ordre des catégories du jeu), avec la description et la colonne « S'utilise ». Catégories nommées en plus : Charges des machines, Trains, Plans.
- Le Wiki ne présentait nulle part le Buggy comme un drone (vérifié) ; sa section Bâtiments-Véhicule dit le nouveau fonctionnement (D968, D969).
- La consigne de l'IA à l'étape « monter les pièces » parle du panneau (oubliée dans le commit de D969).

**D971 · 14/12/2026 · Réponses de Jonathan après les lots 1 à 7 : Entrepôt, Q19, Q-K171** (Jonathan, 14/12) :
- **Entrepôt** : plus de valeur en TX sur les cartes d'objet (ni la ligne « Valeur chez … ») ; les cartes sont rangées **par catégorie** (ordre des catégories du jeu, puis par nom) et chaque catégorie a une **teinte discrète** (`lib/couleurs-categories.ts`) : un liseré en haut de la carte, une pastille dans le filtre ; les mêmes pastilles dans le Wiki. Vaut aussi pendant la prise en main (même composant).
- **Q19** : **EDG** regroupe les compétitions hebdomadaires (la guerre des drapeaux…) et leur suivi ; **Preum's** regroupe les missions et commandes lancées par la Capitale. À coder avec le lot « Capitale et Métropole » (lot 14).
- **Q-K171** : pendant la prise en main, seul le passage du niveau 0 au niveau 1 est immédiat (déjà la règle de la colonie, D530) ; ensuite la recharge d'amélioration des véhicules s'applique toujours. Le véhicule roule et agit pendant la recharge (déjà le cas). Les durées (1 min vers le niveau 2, × 1,5 par niveau) restent provisoires.

**D972 · 14/12/2026 · Lot 8 (a) : six familles de tourelles, une par type d'attaque** (D963, Q2) :
- Les familles **Mitrailleuse, Laser, Obus, UV** (D841) deviennent **Normale, Perçante, Siège, Magique** (ex-UV, le vieux stock) ; **Chaos** et **Héros** s'ajoutent. Noms : T-Normal, T-Perçante, T-Siège, T-Magique, T-Chaos, T-Héros ; munitions M-Normal… (`munitions_{famille}`). T-Siège ne vise que le sol. Même puissance, poids et prix pour toutes (D841).
- Les objets changent d'identifiant (`tourelle_uv_sol_0` → `tourelle_magique_sol_0`, `munitions_laser` → `munitions_percante`…) : la migration `0052` les renomme dans toute la base de données (bases, Comptoir, recyclage, logistique, colis…), essayée sur la base locale (3 bases, plus rien d'ancien). Les photos gardent leur fichier ; T-Chaos et T-Héros ont le dessin générique en attendant les leurs.
- Les Workers fabriquent M-Chaos et M-Héros à la Façonneuse (provisoire, **Q-K172**).

**D973 · 14/12/2026 · Lot 8 (b) : le châssis décide (tourelles, plaques de blindage, PV, cadence) ; Châssis-Véhicule-Terran** (D963, R6, R7) :
- Chaque châssis (`[[vaisseau]]`) dit les **familles de tourelles** qu'il porte (`tourelles`), les **plaques de blindage** qu'il accepte (`protections`, par armure), ses **PV** et sa **cadence**. Une tourelle ou une plaque refusée par le châssis : refus `chassis_incompatible` (le panneau Installer le dit). Choix provisoires par classe : Buggy Perçante et Normale, plaque légère ; Maraudeur Magique et Normale, moyenne ou lourde ; Chasseur Normale, Perçante, Magique, légère ou moyenne ; Bombardier Siège et Normale, moyenne ou lourde ; Furtif Normale et Perçante, aucune plaque (sans armure, D963) ; Porte-vaisseaux Normale et Perçante, moyenne ou lourde ; Stockeur et Ravitailleur Normale, légère ; Logistique Normale, légère ou moyenne. T-Chaos et T-Héros ne vont encore sur aucun châssis.
- **Structure** : nouveau Bâtiment-Véhicule (AstroCasse, 600 TX), où se posent les **plaques de blindage** (Defense Steel : légère 15 points / 40 kg / 300 TX, moyenne 30 / 80 / 600, lourde 50 / 140 / 1 000, fortifiée 80 / 220 / 1 600). La plaque la plus lourde donne au véhicule son **armure** ; toutes ajoutent leurs points au **blindage** (les plaques de défense font varier la défense, les tourelles l'attaque).
- Au combat : dégâts reçus ÷ (PV ÷ `pv_reference` 100) ; puissance des tourelles × cadence. **PV 100 et cadence 1 partout** pour l'instant (l'équilibre d'avant reste), les valeurs par classe viendront avec le tableau des classes (lot 9) et le simulateur.
- Wiki : « Châssis-Véhicule-Terran » (ex-Châssis-Véhicule), le Châssis-Véhicule-Essaim annoncé (lot 19), colonnes PV, cadence, tourelles, plaques ; la fiche du véhicule les montre aussi. Test `le_chassis_decide_des_tourelles_et_des_plaques`.
- **Q-K173** : les choix par classe, la Structure et les plaques.

**D974 · 14/12/2026 · Lot 8 (c) : le Dôme et ses générateurs de bouclier** (D963, R5, Q9) :
- Le Dôme (ligne 2 du Périmètre) a **3 places de générateurs de bouclier** (vendus par Defense Steel). Chaque générateur donne des **PV** au bouclier, une **recharge** par heure et une **consommation** : Gen I 30 PV, +6 PV/h, 10 MW, 1 200 TX ; Gen II 60 PV, +12 PV/h, 15 MW, 2 400 TX (provisoire, **Q-K174**).
- Allumé, le bouclier **prend les dégâts avant la base** (1 PV = 1 point de dégâts de la base), d'une vague comme d'un raid, tant qu'il a des PV ; il se recharge tant qu'il est allumé (et le Périmètre pas corrompu). Remplace D627 (« la base ne prend plus que 25 % ») et sa consommation fixe de 30 MW. Le replay garde ce que le bouclier a arrêté (`bouclier_pct` de la défense et du raid).
- Pose depuis la fiche de l'objet (« Mettre dans : Dôme »), retrait depuis la fiche du générateur (D575). Une base neuve arrive avec un générateur Gen I dans le Dôme ; les bases existantes le reçoivent (`VERSION_ETAT` 13).
- Module `moteur::dome` ; test `le_bouclier_amortit_la_vague` réécrit ; Wiki (section Bâtiments-Colonie).
