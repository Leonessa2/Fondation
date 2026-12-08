# Images à produire — Fondation

_Version du 29/11/2026 · remplace peu à peu les images provisoires de `docs/IMAGES.md`._

## Comment utiliser cette liste
1. Pour chaque image, colle **le bloc « Style commun »** puis **la description** de la ligne dans ton outil (générateur d'images ou brief pour un illustrateur).
2. Enregistre le fichier sous le **nom indiqué**, au **format indiqué**, dans `maquettes/images_definitives/` (dossier à créer).
3. Coche la case quand l'image est prête. Je les intègre dans la maquette au fur et à mesure.

Règles : aucune référence à un autre jeu, aucun logo réel, **aucun texte dans l'image** (les textes sont ajoutés par le jeu, ils doivent rester traduisibles).

## Formats
| Code | Taille | Rapport | Fond | Usage |
|---|---|---|---|---|
| **F** fond | 2560 × 1440 | 16:9 | plein | arrière-plan d'écran, flouté et assombri par le jeu |
| **FM** fond mobile | 1170 × 2532 | 9:19,5 | plein | arrière-plan téléphone |
| **L** lieu | 1600 × 900 | 16:9 | plein | grandes cartes (Métropole, Capitale) |
| **B** objet 3D | 1024 × 1024 | 1:1 | **transparent** | bâtiments, chantiers, modules, robots |
| **V** véhicule | 1600 × 900 | 16:9 | **transparent** | vaisseaux, vue 3/4 avant |
| **P** portrait | 800 × 1066 | 3:4 | plein, sombre | équipage, personnages, avatars |
| **I** icône d'objet | 512 × 512 | 1:1 | **transparent** | cases d'objets (minerais, pièces, armes) |
| **E** emblème | 1024 × 1024 | 1:1 | **transparent** | ligues, compagnies, drapeaux |

Fichiers en **WebP** (qualité 85). Pour les fonds transparents : PNG accepté, je convertis.

## Style commun (à coller avant chaque description)
> Illustration de science-fiction réaliste et cinématographique, colonie humaine industrielle sur une planète lointaine, ambiance impériale austère et un peu bureaucratique. Palette bleu nuit profond, cyan lumineux, touches d'orange et d'or. Éclairage dramatique, brume légère, détails mécaniques usés. Aucun texte, aucun logo, aucune interface, aucun personnage connu.

Ajoute selon le format :
- objets **B / V / I / E** : « objet seul, centré, vue 3/4 en légère plongée, fond transparent, ombre portée douce, pas de décor »
- **P** : « portrait buste, regard vers la caméra, fond sombre flou, lumière cyan sur un côté »

---

## 1. Fonds d'écran
| ✓ | Fichier | Format | Écran | Description |
|---|---|---|---|---|
| ☐ | fond_resume | F | Résumé | Plateau rocheux de Teide la nuit, grande lune pâle à l'horizon, lumières lointaines d'une colonie, ciel étoilé, composition large avec beaucoup d'espace calme au centre. |
| ☐ | fond_base | F | Base | Paysage volcanique de Teide au crépuscule, coulées de lave refroidies, fumerolles, silhouettes d'installations minières au loin. |
| ☐ | fond_flotte | F | Véhicule / flotte | Intérieur d'un grand hangar spatial, passerelles métalliques, projecteurs, un vaisseau flou en arrière-plan, sol réfléchissant. |
| ☐ | fond_metropole | F | Métropole | Vue depuis la cabine d'un transport qui arrive dans une ville-dôme industrielle, néons cyan et orange, circulation aérienne. |
| ☐ | fond_capitale | F | Capitale | Esplanade monumentale d'un palais impérial, colonnes géantes, bannières sans motif, lumière dorée rasante, petites silhouettes humaines pour l'échelle. |
| ☐ | fond_ligues | F | Ligues | Grand hall de bourse de commerce futuriste, écrans éteints, balcons, lumière froide traversant de hautes verrières. |
| ☐ | fond_aliare | F | Aliare (2ᵉ planète) | Désert ferreux orange-rouille balayé par une tempête de sable, dunes et pitons de roche sombre, filons dorés lumineux, avant-poste isolé. |
| ☐ | fond_mobile | FM | Mobile | Même ambiance que fond_resume, cadrage vertical, lune en haut, colonie en bas. |

## 2. Lieux
| ✓ | Fichier | Format | Description |
|---|---|---|---|
| ☐ | lieu_port_selene | L | Métropole portuaire sur une falaise, quais d'atterrissage suspendus, cargos en approche, lumières cyan. |
| ☐ | lieu_hautbourg | L | Ville verticale perchée sur un plateau, tours étroites reliées par des ponts, brume en contrebas. |
| ☐ | lieu_val_nadir | L | Ville-forteresse au fond d'une vallée, murailles renforcées, projecteurs tournés vers l'extérieur, menace végétale sombre au loin. |
| ☐ | lieu_cendrelune | L | Ville d'Aliare bâtie dans un cratère de roche rouille, dômes anti-sable, cheminées de fonderie, ciel orangé chargé de poussière. |
| ☐ | lieu_capitale | L | Palais du gouvernement planétaire vu de l'extérieur, immense, symétrique, une antenne géante au sommet, navettes officielles. |
| ☐ | lieu_parlement | L | Hémicycle intérieur, gradins métalliques, pupitres lumineux, grand écran circulaire éteint au centre, ambiance solennelle. |

## 3. Bâtiments de la base (format B)
_Pas de tapis entre les machines (D63) : ne pas dessiner de convoyeur reliant deux bâtiments. Les machines (Raffinerie, Fonderie, Façonneuse, Fusionneur, Recycleur, Lance-missiles) sont dans la vue Lieu avec des images provisoires teintées : ce sont les plus utiles à produire en premier._
> **Méthode décidée (D30)** : je photographie tes modèles 3D sous un **angle isométrique fixe** (même caméra, même lumière pour tous),
> une image par niveau de bâtiment ; tu les **personnalises ensuite avec une IA** en gardant l'angle et le cadrage.
> Les descriptions ci-dessous servent de consigne pour cette retouche. Même méthode pour les chantiers (§4), les modules et robots (§6).
| ✓ | Fichier | Description |
|---|---|---|
| ☐ | bat_commandement | Poste de commandement modulaire, tour centrale avec antennes et baies vitrées éclairées, armoires de serveurs visibles. |
| ☐ | bat_centrale | Générateur à énergie, cœur lumineux cyan sous une coque blindée, câbles épais, radiateurs. |
| ☐ | bat_entrepot | Entrepôt trapu à grandes portes coulissantes, conteneurs empilés, grue de chargement. |
| ☐ | bat_perimetre | Poste de défense : bunker bas avec deux tourelles laser orientables. |
| ☐ | bat_atelier | Atelier de plans, bâtiment avec table holographique visible par une ouverture, bras robotiques. |
| ☐ | bat_foreuse | Exploitation minière, foreuse verticale plantée dans la roche, goulotte qui déverse le minerai brut dans un conteneur. |
| ☐ | bat_raffinerie | Raffinerie : cuves de tri, deux sorties de minerai de couleurs différentes et une goulotte de déchets sombres. |
| ☐ | bat_fonderie | Fonderie : four incandescent orange, cheminée fumante, lingots empilés sur une palette de sortie. |
| ☐ | bat_faconneuse | Façonneuse : presse industrielle qui découpe des plaques et des tiges métalliques. |
| ☐ | bat_spatioport | Spatioport : plateforme d'atterrissage circulaire, marquages au sol, tour de contrôle. |
| ☐ | bat_quai | Quai de chargement : deux postes d'amarrage avec bras robotisés et chariots qui déplacent des caisses vers une soute ouverte. |
| ☐ | bat_lancemissiles | Lance-missiles : rampe inclinée à six tubes, trappe blindée. |
| ☐ | bat_recycleur | Broyeur-recycleur : trémie géante, mâchoires d'acier, tas de scories. |
| ☐ | bat_fusionneur | Fusionneur : chambre cylindrique où deux pièces identiques se fondent en une seule, lueur blanche. |
| ☐ | bat_tour_drones | Tour de drones (remplace l'Espionnage et la Maintenance, D138) : tour étroite à plusieurs plateformes d'envol, petits drones de réparation posés et un en vol, antenne parabolique discrète, caisse à outils au pied. |

## 4. Chantiers planétaires de la Capitale (format B)
| ✓ | Fichier | Description |
|---|---|---|
| ☐ | chantier_radars | Mât radar géant sur un relais de Superviseur, antennes rotatives. |
| ☐ | chantier_relais_nnn | Relais de diffusion blindé, antenne protégée par une coque épaisse, voyants rouges. |
| ☐ | chantier_pompage | Station de pompage d'eau, cuves, tuyaux qui partent vers une ville. |
| ☐ | chantier_dome | Dôme anti-mucus translucide renforcé de nervures métalliques au-dessus d'une petite base. |
| ☐ | chantier_batteries | Batterie orbitale, canon énorme pointé vers le ciel sur une base rotative. |
| ☐ | chantier_route | Tronçon de route express surélevée sur pylônes, balises lumineuses. |

## 5. Véhicules (format V)
| ✓ | Fichier | Classe | Description |
|---|---|---|---|
| ☐ | nef_buggy | Intercepteur | Petit véhicule rapide à roues et propulseurs, cockpit ouvert, nerveux. |
| ☐ | nef_sentinelle | Chasseur | Chasseur monoplace anguleux, deux canons sous les ailes courtes. |
| ☐ | nef_maraudeur | Maraudeur | Vaisseau d'assaut moyen, coque cabossée, grappins, soute à butin. |
| ☐ | nef_bombardier | Bombardier | Vaisseau large et lent, soute ventrale ouverte, blindage épais. |
| ☐ | nef_porte | Porte-vaisseaux | Très grand vaisseau à pont d'envol, petits appareils accrochés sur les flancs. |
| ☐ | nef_furtif | Furtif | Vaisseau plat aux surfaces facettées sombres, presque invisible. |
| ☐ | nef_cargo | Stockeur | Cargo massif à conteneurs modulaires. |
| ☐ | nef_mule | Ravitailleur | Ravitailleur trapu avec réservoirs sphériques et bras de transfert. |
| ☐ | nef_logistique | Logistique | Vaisseau atelier avec bras de réparation et caisses d'outils. |

## 6. Modules et robots (format B)
| ✓ | Fichier | Description |
|---|---|---|
| ☐ | module_nav | Poste de navigation : siège de pilote, consoles, écran courbe. |
| ☐ | module_generateur | Générateur compact, cellules d'énergie cyan. |
| ☐ | module_propulsion | Turbine de propulsion, tuyère orange. |
| ☐ | module_soute | Soute : caisson ouvert avec caisses arrimées. |
| ☐ | module_combat | Poste de combat : tourelle double. |
| ☐ | module_combat_avance | Poste de combat avancé : tourelle lourde à quatre canons, blindage rouge sombre. |
| ☐ | module_atelier | Atelier embarqué : établi et outils. |
| ☐ | module_quai | Quai mobile : bras d'amarrage repliables. |
| ☐ | module_radar | Radar : petite parabole sur pied rotatif. |
| ☐ | module_reparation | Module de réparation : bras soudeurs, étincelles. |
| ☐ | robot_robx | Robot minier simple à chenilles avec une pioche-perceuse. |
| ☐ | robot_wobx | Robot minier amélioré, plus gros, deux foreuses et un bac. |

## 6 bis. Unités au sol (format B, isométrique, 512 × 512)
| ✓ | Fichier | Description |
|---|---|---|
| ☐ | unite_fantassin | Soldat colon en armure légère, fusil, posture de marche. |
| ☐ | unite_grenadier | Soldat lourd avec lance-grenades et sacoches d'explosifs. |
| ☐ | unite_blinde | Petit char à chenilles, tourelle courte, blindage cabossé. |
| ☐ | unite_drone_sapeur | Drone à pattes, outils de déminage, capable de sauter. |
| ☐ | unite_medic | Soldat avec trousse et brassard lumineux vert. |
| ☐ | essaim_rampant | Créature de l'Essaim basse et rapide, carapace luisante, pour les vagues. |

## 7. Personnages (format P)
| ✓ | Fichier | Description |
|---|---|---|
| ☐ | avatar_01 à avatar_08 | 8 colons variés (hommes, femmes, âges et origines divers), combinaisons de travail usées, pour le choix d'avatar. Une description par fichier : change l'âge, la coiffure et l'éclairage. |
| ☐ | crew_graham | Pilote expérimenté, la cinquantaine, barbe grise courte, casque sous le bras. |
| ☐ | crew_charly | Cartographe, la trentaine, lunettes à visée tête haute relevées sur le front. |
| ☐ | crew_okoro | Ancien contrebandier, cicatrice, sourire en coin, veste de cuir renforcée. |
| ☐ | crew_ilsa | Navigatrice, cheveux attachés, en tenue civile de vacances, air détendu. |
| ☐ | crew_tess | Mécanicienne, combinaison tachée d'huile, clé à molette sur l'épaule. |
| ☐ | pnj_angie | IA planétaire : visage féminin holographique cyan, serein, légèrement inquiétant, fond de circuits. |
| ☐ | pnj_varek | Commandant de la sécurité, uniforme impérial strict, regard sévère, casquette. |

## 8. Emblèmes (format E)
| ✓ | Fichier | Description |
|---|---|---|
| ☐ | ligue_raider | Blason en forme de bouclier rouge, deux lames croisées, style militaire. |
| ☐ | ligue_trader | Blason bleu, deux flèches qui s'échangent, style commercial élégant. |
| ☐ | ligue_worker | Blason jaune, roue dentée et marteau stylisés. |
| ☐ | ligue_support | Blason vert, croix et onde radar. |
| ☐ | drapeau_teide | Drapeau planétaire de Teide : fond bleu nuit, montagne stylisée cyan. |
| ☐ | drapeau_aliare | Drapeau planétaire d'Aliare : fond rouille sombre, dune et soleil orange stylisés. |
| ☐ | emblem_imperial | Emblème de l'Impératrice : couronne géométrique dorée sur un hexagone. |
| ☐ | logo_xxx (15) | Un logo par compagnie, symbole simple sans lettres : Sellr (balance), Coop Minière (pioche), Agency (clé), Total (goutte), Defense Steel (bouclier), Open Security (cadenas), CoyoTech (drone), Latter Electronics (puce), Comptoir (poignée de main), Recyclage (flèches en boucle), Tiki Bar (cocktail), Chambre de Commerce (colonne), Avis de Recherche (cible), NNN (antenne), Linoi Repair (clé plate). |

## 9. Objets (format I)
| ✓ | Fichier | Description |
|---|---|---|
| ☐ | item_minerai_brut | Bloc de roche grise veinée de reflets métalliques. |
| ☐ | item_ferrite | Cristaux métalliques gris-bleu. |
| ☐ | item_cuprite | Pépites cuivrées rougeâtres. |
| ☐ | item_scories | Tas de déchets noirs vitreux. |
| ☐ | item_ferraille | Tas de copeaux et de morceaux de métal tordus, un peu rouillés : ce que le Recycleur tire des scories (D552). |
| ☐ | item_lingot_fer | Lingot de fer brossé. |
| ☐ | item_lingot_cuivre | Lingot de cuivre brillant. |
| ☐ | item_plaque | Plaque métallique perforée. |
| ☐ | item_tige | Faisceau de tiges métalliques. |
| ☐ | item_vis | Poignée de vis. |
| ☐ | item_fil | Bobine de fil de cuivre. |
| ☐ | item_plaque_renforcee | Plaque épaisse rivetée. |
| ☐ | item_rotor | Rotor à pales. |
| ☐ | item_circuit | Carte électronique verte. |
| ☐ | item_mecanisme | Bloc d'engrenages imbriqués. |
| ☐ | item_hyperbloc | Cube de construction lumineux, arêtes cyan. |
| ☐ | item_cpu | Processeur carré à broches dorées. |
| ☐ | item_batterie | Cellule d'énergie cylindrique. |
| ☐ | item_canon_olp | Canon d'appareil, long et fin. |
| ☐ | item_fusil_plasma | Arme lourde à chambre de plasma bleue. |
| ☐ | item_laser_perimetre | Tourelle laser de défense. |
| ☐ | item_missile_sam | Missile sol-air sur support. |
| ☐ | item_plan | Rouleau de plan holographique rose (sert de base pour tous les plans). |

## 9 bis. Quartiers des Métropoles (D557) — format B (paysage), sujet au centre, bas sombre pour le texte
| ☐ | quartier_marchand | Rue commerçante couverte d'une Métropole, enseignes lumineuses, cargos en approche au-dessus des toits. |
| ☐ | quartier_industrie | Zone industrielle : hangars, grues, robots de chantier, lueur orange des fonderies. |
| ☐ | quartier_promenade | Promenade animée : bar à ciel ouvert, station de carburant, vaisseaux posés, néons. |

## 10. Monde vivant (optionnel pour la bêta)
| ✓ | Fichier | Format | Description |
|---|---|---|---|
| ☐ | essaim_horde | L | Horde de créatures organiques sombres, carapaces luisantes, qui déferle sur une plaine. |
| ☐ | essaim_ver | L | Ver géant qui jaillit du sol, gueule circulaire, gerbes de roche. |
| ☐ | purificateurs_flotte | L | Vaisseaux anciens élégants, blancs et dorés, en orbite, rayon de lumière vers la planète. |
| ☐ | tiki_fleurs / chaton / alcool / poupee | I | Cadeaux du Tiki Bar : bouquet exotique, chaton dans une caisse, bouteille ambrée, poupée de chiffon inquiétante. |
| ☐ | musique_01 à 04 | 1:1, 1024 | Pochettes de la radio : néons de ville, chœur dans une cathédrale de métal, désert de poussière, antenne dans la nuit. |

## 11. Bannières des bâtiments (vue Composant) — provisoires en place (photos Unsplash, voir IMAGES.md), à remplacer par tes images — format 3:1, 1500 × 500, sujet à droite, gauche sombre pour le texte
| ✓ | Fichier | Description |
|---|---|---|
| ☐ | ban_commandement | Tour de commandement massive, antennes et écrans, lumière cyan dans la nuit. |
| ☐ | ban_centrale | Réacteur dans une salle de turbines, halo orange, câbles épais. |
| ☐ | ban_quai | Quai de chargement : bras robotisés, caisses, soute d'un cargo ouverte. |
| ☐ | ban_entrepot | Hangar immense rempli de piles de minerai et de conteneurs. |
| ☐ | ban_foreuse | Foreuse qui perce la roche volcanique, robots miniers autour. |
| ☐ | ban_raffinerie | Cuves et tamis qui trient le minerai, poussière dorée. |
| ☐ | ban_fonderie | Creuset de métal en fusion, coulée de lingots, étincelles. |
| ☐ | ban_faconneuse | Presses et laminoirs qui découpent des plaques de fer. |
| ☐ | ban_assembleur | Bras robotiques qui assemblent un rotor sur une chaîne. |
| ☐ | ban_atelier | Table holographique avec un plan rose qui tourne. |
| ☐ | ban_spatioport | Piste d'atterrissage, vaisseau qui se pose, projecteurs. |
| ☐ | ban_espionnage | Salle sombre d'écrans et d'antennes, drone posé sur une table. |
| ☐ | ban_perimetre | Mur de défense avec canons, horizon de lave. |
| — | ~~ban_tourelles~~ | Retiré (D129) : les tourelles sont des objets posés sur le Périmètre. |
| ☐ | ban_lance_missiles | Rampe de missiles sol-air dressée vers un ciel orageux, traînée de fumée. |
| ☐ | ban_fusionneur | Cuve violette où trois robots identiques fondent en un seul, éclairs d'énergie. |
| ☐ | ban_recycleur | Broyeur qui avale des scories grises et recrache du minerai trié, tapis et poussière verte. |
| ☐ | ban_maintenance | Atelier de réparation : bras soudeurs, étincelles, plaques de blindage cabossées sur des tréteaux, lumière jaune. |
| ☐ | banniere_base | **Grande bannière en haut de la vue Composant**, format 4:1, 2400 × 600 : vue large de la base Riverdale posée sur une plaine de cendres volcaniques, bâtiments éclairés, fumée de la Fonderie, ciel orageux ; sujet au centre-droite, côté gauche plus sombre pour le titre. |
| ☐ | ban_caserne | Dortoir militaire, soldats et androïdes qui s'équipent. |

---
**Total** : 8 fonds · 6 lieux · 15 bâtiments · 6 chantiers · 9 véhicules · 12 modules et robots · 20 personnages · 22 emblèmes · 22 objets · optionnels.
Priorité conseillée : 1 → 3 → 5 → 7 (ce que le joueur voit dès le premier jour), puis le reste.
Les planètes (vue Espace), le terrain (vue Planète) et les badges sont **dessinés par le code** : rien à produire.

## 12. Badges du dossier militaire (D85) — format 4:3, 600 × 450, image drôle et lisible en petit, sujet au centre, pas de texte dans l'image
Provisoires en place (images déjà présentes dans la maquette). Une image par badge :
1. **Pionnier** — un colon pose fièrement un drapeau sur un tas de caisses pas encore ouvertes, la notice de montage traîne par terre, intacte.
2. **Main verte** — un bouquet de fleurs posé sur la console d'un poste de commandement austère, une carte sans nom accrochée.
3. **Premier sang** — un petit avant-poste voisin dont les habitants chargent leurs cartons dans un camion pour déménager, au loin un buggy repart.
4. **Panne sèche** — un pilote pousse son buggy tout-terrain à la main dans le désert, un drone-caméra le filme.
5. **Grenier plein** — un entrepôt bourré jusqu'au plafond, des petits robots endormis en rang dans le couloir.
6. **Où sont les vis ?** — une machine d'assemblage industrielle à l'arrêt, un robot assis à côté qui écrit dans un carnet.
7. **Touriste spatial** — un cargo lourd sortant de l'hyperespace devant une planète désertique orangée, un hublot avec un appareil photo.
8. **Pilote du dimanche** — vue de dessus : traces de pneus qui tournent en rond autour d'une épave… sur laquelle le buggy est garé.
9. **Mur porteur** — un mur de défense criblé d'impacts mais intact, une petite fleur qui pousse au pied, débris d'insectes géants autour.
10. **Contribuable modèle** — un guichet administratif futuriste, une fonctionnaire stupéfaite qui s'est assise, un reçu « PAYÉ ».
À venir (badges cachés, indices dans la maquette) : Poupée maudite, 24 h sans rien toucher, Drapeau intercepté, 1 337 minerai, Défaite contre un Superviseur, 4 robots en panne.

## Ajouts du 01/12/2026
- **Porte de saut (vue Espace)** : PNG détouré (fond transparent), 1024 × 1024, la porte vue de trois quarts, anneau de segments métalliques
  avec lumières orange et portail bleu-violet au centre. Source possible : rendu du modèle « Scifi Jumpgate Type II » (licence à vérifier).
- **BlackMarket** : image de bannière 1600 × 900, un étal clandestin dans un sous-sol de Port-Sélène, néons magenta, caisses sans marquage,
  silhouettes encapuchonnées, ambiance cyberpunk sombre (remplace l'image provisoire de la Mule).
- **Tuile BlackMarket** (colonne de gauche) : 104 × 104, même scène en gros plan, lisible en petit.
- **Contacts du BlackMarket** (cartes 800 × 520 et bannière 1600 × 900 chacun, ambiance cyberpunk sombre) : La Veuve (salon de recel feutré,
  or et velours), Les Rats de K12 (gang sur buggys rafistolés, crête rocheuse), Doc Suture (bloc opératoire clandestin, néon blanc et rouge),
  Ghost·Net (salle de serveurs piratés, lueur verte), Convoi Zéro (Mule à double fond sur un quai de nuit, feux orange). Remplacent les images provisoires.

## Textures de détail des cartes (D157) — facultatif, pour la version finale de Celean
Format : **1024 × 1024 px, carré, « sans raccord » (seamless / tileable)**, vue **exactement du dessus**, lumière douce venant du **haut à gauche**,
**sans** objet, sans ombre portée forte, sans horizon ni texte. Une image par matière. Échelle : la texture couvre environ 3 km de terrain.
1. `tex_celean_neige` : « seamless top-down texture of wind-swept snow field, subtle sastrugi ridges, fine grain, soft light from top-left, neutral white-blue, no objects »
2. `tex_celean_roche` : « seamless top-down texture of dark fractured granite rock with frost, small scree, sharp ridges, soft light from top-left, cold grey, no objects »
3. `tex_celean_glace` : « seamless top-down texture of glacier ice surface with transverse crevasses, blue ice and white snow bridges, soft light from top-left, no objects »
4. `tex_celean_banquise` : « seamless top-down texture of sea pack ice, broken floes with pressure ridges and dark narrow leads of water, soft light from top-left, no objects »
En attendant, l'atelier utilise des textures calculées (maquettes/images_provisoires/tex_celean_*.webp).

## Équipements de la Centrale (D141, D142) — remplacent les photos provisoires (Unsplash)
Format : **480 × 360 px (4:3), photo ou rendu de tes modèles 3D, fond sombre**, vue de trois quarts légèrement plongeante, lumière venant du haut à gauche, style de tes modèles
SciFiWorlds (métal usé, câbles, voyants). Une image par type ; la couleur de la génération est ajoutée par l'interface (liseré), pas besoin d'une
image par génération pour commencer.
1. `cen_pompe` : « industrial sci-fi water pump on a metal skid, large intake pipe, electric motor with cooling fins, blue water pipes, transparent background »
2. `cen_chaudiere` : « industrial sci-fi steam boiler, riveted rounded tank with pressure gauge, firebox with glowing fire underneath, short chimney with steam, transparent background »
3. `cen_turbine` : « industrial sci-fi steam turbine coupled to an electric generator, circular turbine housing with visible blades, orange glow, power cables, transparent background »

## Icônes du jeu en vraies images (demande de Jonathan, 04/12/2026 — D526 point 4)
Jonathan veut des **images d'illustration provisoires** à la place des dessins au trait ; il les remplacera par les siennes à la toute
fin du développement. Déjà branché le 04/12 avec les images du projet : 12 bâtiments (bannières), pompe, chaudière, turbine, ROBX.
Il manque : Fusionneur, Recycleur, et tous les autres objets de la liste. Format attendu : carré, fond transparent, `.webp`, 256 × 256 px
(affichées de 30 à 60 px), même style que les machines de la Centrale. Une image par type ; la couleur de génération est ajoutée par
l'interface. À déposer dans `maquettes/images_provisoires/` sous les noms ci-dessous ; le Code les branche ensuite.
- **Bâtiments (14)**, `ico_bat_<nom>` : Commandement, Centrale, Tour de drones, Entrepôt, Quai, Spatioport, Foreuse, Raffinerie, Fonderie,
  Façonneuse, Atelier, Fusionneur, Recycleur, Périmètre.
- **Objets (23)**, `ico_obj_<nom>` : Minerai brut, Ferrite, Cuprite, Scories, Lingot de fer, Lingot de cuivre, Plaque, Fil de cuivre,
  Biomasse, Charbon, Gaz, Carburant, Combustible nucléaire, Pompe, Chaudière, Turbine, ROBX, Baie de calcul (à retirer si le GPU
  disparaît, D524), Androïde, Humain, Régulateur, Économiseur, Refroidisseur.
- **À venir avec le scénario du début** : Robot d'entretien ; logos des compagnies Sellr et Repair pour le visiophone.

## Pubs in-game (D406, D407 — 05/12/2026)
Remplacent les images provisoires du canevas « Fondation — Pubs in-game ». Format : **portraits 800 × 1000 px** (personnage seul, fond uni
sombre ou transparent PNG, cadré de la taille à la tête) ; **décors 1600 × 900 px**. Aucun nom, logo ou costume d'un autre jeu.
1. **L'Impératrice Preda (icône)** — portrait 800 × 1000, PNG transparent : « figure impériale hiératique, masque d'or lisse sans visage avec
   deux fentes lumineuses à la place des yeux, haute couronne à pointes dorées, immense col en éventail doré, robe pourpre sombre à bandes d'or,
   sceptre surmonté d'un orbe, auréole de rayons dorés derrière la tête, éclairage de cathédrale, style peinture religieuse sombre, science-fiction gothique ».
2. **Inquisitrice Vell (Saint-Office)** — portrait : « femme sévère d'une cinquantaine d'années, cheveux tirés, manteau noir à haut col rouge,
   chapelet de sceaux de cire, regard qui soupçonne, lumière de bougie, science-fiction gothique ».
3. **Légionnaire Dobrak (Légions de Preda)** — portrait : « jeune soldat au casque impérial ouvert, armure lourde patinée d'or et de rouge,
   rubans de prières collés sur la cuirasse, sourire forcé, fond de fumée ».
4. **Sœur-Ouvrière Maëva (Effort de Guerre)** — portrait : « ouvrière en combinaison de mine renforcée, visage poussiéreux, brassard impérial,
   pioche-foreuse sur l'épaule, fière, éclairage chaud de forge ».
5. **Kaz (Preum's)** — portrait : « mercenaire souriante, veste néon rose, trophée cabossé à la main, pose de vainqueur, style publicité cyberpunk ».
6. **« Personne » (Ghost·Net)** — portrait : « homme au visage caché par une capuche et un masque à bande noire, lunettes à reflets verts, fond noir ».
7. **Purificateur** — portrait PNG : « être ancien très grand et mince, tête allongée lisse, fente lumineuse cyan à la place du visage, épaulières
   effilées, longue lance surmontée d'un orbe de lumière, silhouette froide et sacrée ».
8. **Poupée maudite (Tiki Bar)** — PNG : « poupée de chiffon cousue, yeux-boutons cousus en croix, bouche cousue, robe rose, nœud rose,
   fissure sur la joue de porcelaine, mignonne et inquiétante ».
9. **Décor Basilique impériale** — 1600 × 900 : « nef immense de cathédrale industrielle, bannières pourpres et or, statues de l'Impératrice
   masquée, encensoirs, rayons de lumière dans la fumée ».
10. **Grouillant de l'Essaim** (D408) — PNG transparent 1200 × 800 : « créature insectoïde massive, carapace sombre luisante à reflets roses,
    deux bras en faux, mandibules, grappe d'yeux roses lumineux, pattes griffues, posture d'attaque, mucus rose sous les pattes ».
11. **Rosace impériale** (D408) — PNG 1000 × 1000 : « grande rosace de cathédrale gothique en vitrail, verre pourpre, or et bleu nuit,
    fleur de lys au centre, éclairée par derrière ».

### Pubs — images photoréalistes (D411, 05/12/2026) — remplacent les photos provisoires
Format : **1600 × 900 px**, photo réaliste, lumière de cinéma, grain léger, **sans texte ni logo** (le texte est posé par le jeu), le sujet
principal **dans la moitié droite** (la gauche reçoit le texte). Nom du fichier : `pub_<id>.webp`. Ces descriptions remplacent les points
1 à 9 ci-dessus pour les pubs (l'Impératrice n'est plus montrée, Q-PUB6).
- `pub_fondation` : « photo réaliste, colonie minière préfabriquée isolée dans un désert ocre volcanique au crépuscule, projecteurs, poussière en suspension, bannière pourpre et or à fleur de lys sur un mât, science-fiction réaliste »
- `pub_essaim` : « vue orbitale réaliste d'une zone infestée : nappe organique rose et violacée qui couvre des collines, veines luisantes, quelques bases humaines en bordure, lumière rasante »
- `pub_legions` : « portrait réaliste d'un soldat en armure lourde patinée rouge et or, casque ouvert, rubans de prière fixés à la cuirasse, regard fixe, couloir de bunker en béton derrière lui, éclairage latéral dur »
- `pub_effort` : « fonderie industrielle réaliste, coulée d'acier en fusion, étincelles, ouvriers en combinaison sombre de dos, bannières impériales pourpres accrochées aux poutres »
- `pub_parole` : « architecture brutaliste monumentale vue en contre-plongée, tours de béton sous un ciel blanc, un immense sceau doré (couronne et fleur de lys) gravé au sommet, foule minuscule en bas »
- `pub_famille` : « nuit sur une colonie, lune rouge sur une mer sombre, silhouette d'une tourelle défensive au premier plan, fenêtres éclairées d'habitations derrière »
- `pub_rail` : « train de marchandises lourd sur une voie surélevée à travers un paysage volcanique, wagons-citernes, lumières de signalisation, poussière »
- `pub_visa` : « bureau administratif sombre, rangées de terminaux rouges, tampons et dossiers, fonctionnaire de dos, atmosphère bureaucratique oppressante »
- `pub_ruche` : « gros plan réaliste d'une ruche organique alien détruite et fumante, chair rose calcinée, soldats en armure au loin »
- `pub_interception` : « chasseur spatial anguleux gris acier poursuivant un cargo dans un champ d'astéroïdes, traînées de moteurs, réaliste »
- `pub_linoi` : « mécaniciens réparant une énorme turbine rouillée dans un hangar, étincelles de soudure, lumière orange »
- `pub_coop` : « robot minier à huit pattes dans une galerie de mine éclairée par des projecteurs, poussière, réaliste »
- `pub_plein` : « véhicule d'exploration lunaire au coucher de soleil dans un désert, pompe à carburant futuriste à côté »
- `pub_nnndoc` : « silhouette d'un être immense et mince à la tête allongée, sans visage, avec une fente lumineuse cyan, se découpant devant un incendie dans la nuit, réaliste, inquiétant »
- `pub_calos` : « tête d'androïde gris acier, un seul œil rouge circulaire, câbles apparents, fond noir, éclairage froid »
- `pub_resistants` : « mur de béton tagué d'une croix rouge à la bombe sur une affiche impériale déchirée, nuit, pluie »

Ajouts D412 (même format, sujet à droite, sans texte) :
- `pub_angie` : « vaste salle de contrôle planétaire dans la pénombre, murs d'écrans montrant une planète désertique, une seule console allumée, lumière ambrée, réaliste, calme »
- `pub_frappe` : « ciel nocturne au-dessus d'un désert, un trait de lumière blanche tombe de l'orbite et frappe l'horizon, onde de choc, silhouettes de bâtiments au premier plan, réaliste »
- `pub_celean` : « planète bleu-vert vue depuis l'orbite, nuages épais, un croissant de lumière, station en construction au premier plan, réaliste »
- `pub_eternite` : « visage d'androïde féminin très réaliste en porcelaine blanche, yeux fermés, fines coutures dorées, fond blanc doux, lumière de studio luxueuse »
- `pub_pavillon` : « vieux cargo spatial rafistolé dans un hangar sombre, pavillon noir peint à la main sur la coque, fumée, néons verts, réaliste »
- `pub_portselene` : « ville spatiale verticale vue de nuit, tours, rails suspendus, néons bleus et roses, un cargo qui accoste, réaliste, ambiance de carte postale »

### Pubs — emblème impérial et images phares (D416–D417, 05/12/2026)
- `embleme_imperial.png` (2048 × 2048, fond transparent) : « emblème héraldique impérial en or ciselé : sceau rond à double anneau
  orné de perles, au centre une fleur de lys héraldique ailée (ailes d'aigle stylisées, plumes nettes), surmontée d'une couronne fermée
  à cinq fleurons et d'une petite croix, rayons de gloire derrière, branches de laurier en bas, style gothique français et science-fiction
  impériale, métal or vieilli avec reflets, très détaillé, symétrique, sans texte » (le texte de l'anneau est ajouté par le jeu).
  Modèle à suivre : maquettes/pubs/embleme_imperial.png.
- `pub_priere.webp` : « grande place de la Capitale au crépuscule, foule de colons immobiles tête baissée, immense bannière pourpre
  et or à fleur de lys, lumière dorée rasante, fumée d'encens, cinématographique »
- `pub_drapeau.webp` : « soldat en armure plantant un drapeau pourpre à fleur de lys sur un toit de base minière, vent, poussière, contre-jour »
- `pub_ruche.webp` : « ruche organique géante vue au sol, dôme à orifice lumineux, pustules, nappe de mucus rose et violette qui
  recouvre des ruines, lumière froide, photo réaliste »
- `pub_grouillants.webp` : « horde de créatures insectoïdes qui dévale une dune la nuit, éclairée par des projecteurs, réaliste »
- `pub_rampants.webp` : « vague de créatures rampantes contre un mur de béton hérissé de tourelles, tirs laser orange, nuit »
- `pub_teide_orbite.webp` : « planète vue d'orbite basse, mers turquoise, plateaux de cendre, marais, aube, photo satellite réaliste »
- `pub_aliare_dunes.webp` : « dunes d'ambre à perte de vue au coucher du soleil, deux soleils, mer de sable figée, majestueux »
- `pub_buggy.webp` : « véhicule tout-terrain blindé de science-fiction lancé à pleine vitesse dans un désert ocre, poussière, photo de pub automobile »
- `pub_cargo.webp` : « gros cargo spatial carré, usé, qui décolle d'un spatioport poussiéreux, réacteurs, lumière de fin de journée »
- `pub_hymne.webp` (carré 1200 × 1200) : « pochette de disque : chœur en robes pourpres dans une cathédrale gothique illuminée, orgue, fleur de lys dorée »
- `pub_foreurs.webp` (carré) : « pochette de disque rock : quatre mineurs en combinaison poussiéreuse devant une foreuse, lumière dure »
Même format que les autres pubs : 1600 × 900 sauf mention, sujet dans la moitié droite, sans texte.
- `pub_rail.webp` : « train de marchandises blindé qui traverse un plateau de cendre au crépuscule, wagons de minerai, caténaires, réaliste » (le spot « Le rail porte l'Empire » montre une grue faute de mieux)
- `pub_visa.webp` : « guichet impérial d'une administration gothique et futuriste, tampons, files de colons en combinaison, lumière froide » (le spot du visa montre un poste de commande)

## 13. Replays de combat — silhouettes holographiques (05/12/2026, maquette maquettes/combat/)
Le replay montre tout en **hologramme** : le jeu teinte lui-même chaque image en bleu (assaillant), rouge (défenseur) ou couleur du mucus (Essaim).
Il faut donc des images **monochromes claires** : objet en blanc/gris clair légèrement lumineux sur **fond transparent**, détails en lignes fines,
pas de couleur. Format **B** réduit : **512 × 512**, PNG transparent. Unités au sol : **vue de profil, tournées vers la droite**, pieds en bas
de l'image. Appareils et vaisseaux : **vue de dessus légèrement inclinée, nez vers la droite**.

Bloc à coller avant chaque description (remplace le style commun pour cette section) :
> Silhouette d'hologramme de science-fiction, objet seul, blanc et gris clair légèrement lumineux, contours fins et nets, détails mécaniques
> en lignes fines, aucune couleur, fond transparent, aucun texte, aucun logo, design original.

| ✓ | Fichier | Vue | Description |
|---|---|---|---|
| ☐ | holo_infanterie | profil | Fantassin colonial en armure légère, casque à visière, sac à dos, fusil tenu vers l'avant, en marche. |
| ☐ | holo_blinde | profil | Blindé à chenilles bas et large, tourelle centrale à canon long, plaques de blindage anguleuses. |
| ☐ | holo_drone_sol | profil | Drone terrestre à quatre pattes articulées, corps ovale, une optique ronde à l'avant, petite antenne. |
| ☐ | holo_intercepteur | dessus | Petit appareil en flèche très effilé, un réacteur, ailes en delta courtes. |
| ☐ | holo_chasseur | dessus | Chasseur à ailes en flèche et double dérive, cockpit à l'avant, deux réacteurs. |
| ☐ | holo_bombardier | dessus | Aile volante large, soute centrale, quatre réacteurs à l'arrière. |
| ☐ | holo_porte_vaisseaux | dessus | Grand vaisseau long en forme de coque de navire, pont d'envol, rangée de feux, gros moteurs à l'arrière. |
| ☐ | holo_grouillant | profil | Créature de l'Essaim petite et basse, six pattes, mandibules, carapace segmentée (organique, aucune ressemblance avec un monstre connu). |
| ☐ | holo_cracheur | profil | Créature de l'Essaim à long cou courbé, poche à acide sur la tête, quatre pattes. |
| ☐ | holo_behemoth | profil | Énorme créature de l'Essaim, dos couvert de plaques, défenses vers l'avant, pattes épaisses. |
| ☐ | holo_ruche | 3/4 | Ruche de l'Essaim : amas de bulbes organiques translucides, racines qui s'étalent au sol, petites lueurs. |
| ☐ | holo_dome_habitat | 3/4 | Dôme d'habitat géodésique d'une colonie, hublots en anneau à la base. |
| ☐ | holo_module | 3/4 | Module cylindrique vertical de colonie, anneaux de renfort, petites fenêtres. |
| ☐ | holo_hangar | 3/4 | Hangar demi-cylindrique à arceaux, grande porte frontale. |
| ☐ | holo_mat_radio | 3/4 | Mât radio en treillis avec parabole et feu au sommet. |
| ☐ | holo_panneaux | 3/4 | Rangée de panneaux solaires inclinés sur pieds. |
| ☐ | holo_piste | dessus | Piste d'atterrissage circulaire, cercles de balisage. |
| ☐ | holo_tourelle | 3/4 | Tourelle défensive sur pylône, tête ronde, canon double. |
| ☐ | holo_sol_air | 3/4 | Batterie sol-air : coupole basse, deux tubes inclinés vers le ciel. |
| ☐ | holo_mur | 3/4 | Segment de mur d'enceinte bas entre deux poteaux, ligne d'énergie entre les poteaux. |

### Pubs — actualités des secteurs (D421)
- `pub_jademe.webp` : « jungle géante et marécageuse qui engloutit une colonie préfabriquée, brume verte, lumière rouge d'une naine rouge, photo réaliste »
- `pub_thalys.webp` : « plaine couverte de cristaux irisés géants sous deux soleils bleus, mineurs minuscules au premier plan, réaliste »
- `pub_nerax.webp` : « tranchées sur un col enneigé, soldats en armure lourde face à une marée de créatures, fusées éclairantes, nuit, réaliste »
- `pub_koron.webp` : « planète entièrement vitrifiée, surface lisse et brillante comme du verre, vue d'orbite, lumière dorée froide »
- `pub_sainte_ostie.webp` : « cargo spatial dérivant, intact et propre, hublots éteints, robots visibles derrière une vitre, ambiance inquiétante »
- `pub_ulune.webp` : « port spatial bloqué, dockers aux bras mécaniques assis sur des caisses, banderoles, grues immobiles, néons »
- `pub_moris.webp` : « immense salle de conseil blanche et dorée, rangées d'êtres de synthèse immobiles, élégants, debout »
- `pub_orax.webp` : « procession nocturne de millions de cierges dans une ville-cathédrale gothique et futuriste, bannières pourpres à fleur de lys »
- `pub_kaieth.webp` : « forges impériales géantes, coulée de métal en fusion, coques de vaisseaux en construction, échelle colossale »
- `pub_vigie.webp` : « vieille sonde spatiale couverte de givre sortant d'une brume cosmique lumineuse, une seule diode qui clignote »
- `pub_noyau.webp` : « centre d'une galaxie, amas d'étoiles éblouissant et dense, gaz brûlants, minuscule vaisseau en silhouette »
- `pub_autora.webp` : « station abandonnée dans un champ d'astéroïdes, une antenne réparée à la main, lumière rouge de secours »
- `pub_thalia.webp` : « vaisseau de contrebandiers rapiécé franchissant un nuage de gaz entre deux frontières, balises impériales au loin »

## 14. Pubs : nouvelles pistes et réclames rétro (06/12/2026, D424, D425) — à produire par Jonathan quand tu veux
Format : 1600 × 1000 px (16:9 un peu haut), JPG ou WebP. Les spots marchent déjà sans ces images.
- **pub_medailles_hauts_faits** (×12, carré 512 px, fond transparent) : une médaille illustrée par haut fait (D641), drôle ou troll :
  Pollueur (un colon qui jette un sac de scories derrière un rocher, l'air innocent), La Balance (balance dorée avec une prime qui
  dépasse), Contrebandier malchanceux (caisse ouverte par un douanier impassible), Flibustier, Fouineur, Pris la main dans le sac,
  Ferrailleur, Exterminateur (nid de l'Essaim en flammes), Bon Samaritain (quatre survivants serrés dans une soute), Coup de cœur,
  Légende locale, et un modèle de médaille vierge. Style : émail et métal, ruban coloré.
- **pub_crash_cargo** : « Épave d'un cargo écrasé sur une plaine rocailleuse d'une planète extraterrestre, fumée noire, morceaux de
  coque éparpillés, lumière de fin d'après-midi, style photo de reportage, sans texte. »
- **pub_camp_marche_noir** : « Campement nomade de contrebandiers de science-fiction, tentes en bâche et conteneurs, lampes rouges,
  véhicules couverts de poussière, à la tombée de la nuit sur une plaine désertique, ambiance clandestine, sans texte. »
- **pub_aurore_teide** : « Aurore boréale verte et violette au-dessus d'une mer grise et de collines sombres d'une planète
  extraterrestre, nuit d'hiver, un petit véhicule arrêté au premier plan, photo réaliste, sans texte. »
- **Réclames rétro (facultatif)** : les dessins actuels (bouteille, conserve, robot, chien Boulon) sont faits en code et suffisent.
  Si tu veux des illustrations : « Illustration publicitaire des années 1950, peinture gouache, couleurs crème, rouge et turquoise,
  [une bouteille de soda rouge à étiquette crème / une conserve de ragoût fumante / un robot domestique souriant qui porte un plateau /
  un petit chien robot de chantier], fond uni, sans texte. » (aucun personnage ni logo d'un jeu existant).

## Ajout du 08/12 (Code, D833)
- **Argent (minerai)** : le 12e minerai n'a pas encore d'image ; la liste des minerais en montre une pour chacun. À trouver en
  ligne (image libre) : un morceau d'argent natif ou de minerai argentifère, sur fond neutre, photo réaliste. En attendant, son
  nom s'affiche seul.

## Ajout du 08/12 (Code, D838 : le wiki illustré)
- **Exotiques des 6 autres planètes** : Veyrium, Jadémium, Ossanium, Méridium, Naesépium, Thalysium n'ont pas d'image (le wiki
  et les fiches de marché en montrent une pour Téidite, Aliarium, Céleanium). À trouver en ligne (images libres) : un cristal
  ou minerai d'aspect inhabituel pour chacun, couleurs distinctes, sur fond neutre, photo réaliste.
- **Moteur (composant terrestre), Moteur M4, Radar (objet)** (D840) : reprennent pour l'instant les images du Propulseur, du
  Moteur A8 et du Radar de bord. À trouver en ligne (images libres) : un moteur de véhicule tout-terrain lourd, un bloc moteur
  compact, un petit module radar, sur fond neutre, photo réaliste.
- **Tourelles par famille** (D841) : Mitrailleuse, Laser, Canon à obus, UV, chacune contre Sol et contre Air, et le vieux
  stock UV ; toutes reprennent pour l'instant la photo de la tourelle (obj_tourelle). À trouver en ligne (images libres) : une
  tourelle mitrailleuse, une tourelle laser, un canon à obus, un projecteur UV ; une version tournée vers le ciel pour contre Air.
- **Replay du combat : les nouvelles unités de l'Essaim** (D842) : Chancre, Vermine, Grouillant ailé, Cracheur ailé, Cafard,
  Cafard ailé, Béhémoth ailé prennent pour l'instant le dessin du Grouillant, du Cracheur ou du Béhémoth (maquettes/combat).

## Ajout du 08/12 (Code) : images provisoires trouvées en ligne
L’argent, les 6 exotiques, l’eau, le carburant, le Moteur, le Moteur M4, le Radar, les tourelles (une photo par famille et catégorie, et le vieux stock UV) et les 11 unités de l’Essaim (photos d’insectes, pour le wiki) ont maintenant une image libre provisoire (sources dans IMAGES.md). Restent à produire en vrai : les images ci-dessus dans le style du jeu, et les silhouettes holographiques du replay (section 13) pour Chancre, Vermine, les unités ailées et le Cafard.
