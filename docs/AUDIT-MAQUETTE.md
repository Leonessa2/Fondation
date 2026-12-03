# Audit de la maquette principale — v3.9

_29/11/2026 · maquette « Fondation — Maquette interface », 24 tableaux._

> **Méthode.** J'ai relu le code de chaque page et mesuré ce qui se mesure sans écran : poids, images, liens entre pages,
> contrastes, tailles de texte et de boutons, animations. **Je n'ai pas pu voir les pages à l'écran** : le navigateur intégré de
> l'appli Claude n'est pas connecté à ton compte claude.ai. Si tu t'y connectes une fois (voir « Ton action » en bas),
> je pourrai faire une passe visuelle et chronométrer les vrais temps de chargement.

---

## 0. Ce que j'ai déjà corrigé (décisions prises)

| # | Correction | Pourquoi |
|---|---|---|
| A1 | **Interception** sur la vue Planète : flotte de Tarik en approche (route rouge), point d'interception K40, fiche avec vitesses et heure d'arrivée, bouton Intercepter ; alerte du Superviseur dans le Canal Radio. | Demandé (D40, D43). |
| A2 | **Visa** dans la barre du haut (« VISA 7 J », explication au survol) + message d'Angie dans le Canal Radio. | Demandé (D44). |
| A3 | **Opération Ferraille** : bandeau sur la vue Planète, 3 bases abandonnées (visa expiré) à bombarder, annonce NNN. | Demandé (D44). |
| A4 | La 4e vue s'appelle **« Lieu »** au lieu de « Base ». | « Base » était à la fois une possession et une vue : cliquer « Base » puis « Base » ne voulait rien dire. Et cette vue montrera aussi la Métropole, la Capitale, un Superviseur. Ordre de zoom : **Espace → Planète → Lieu → Composant**. |
| A5 | La possession **Base** ouvre maintenant la vue Lieu (accueil), plus la liste des bâtiments. | Cohérent avec D33. |
| A6 | **Contrastes** : les deux gris les plus pâles (#5c7a9c, #4a6280) remplacés par #6f88ad dans toutes les pages. | Ils passaient sous le seuil de lisibilité (4,45:1 et 3,16:1 pour 4,5:1 requis). |
| A7 | **Boutons mobiles** de la Capitale mobile et de la vue Lieu passés à 44 px de haut. | Taille minimale confortable pour un doigt. |
| A8 | Canal Radio replié : **point rouge** quand une alerte attend, compteur à jour. | Replié par défaut, le joueur ne doit pas rater une attaque. |
| A9 | Le badge de ligue du Résumé mène à la page **Ligues**. | Elle n'était accessible que par la Métropole. |

---

## 1. Page par page

Priorités : **P1** = à régler avant de coder le jeu · **P2** = important · **P3** = confort.

| Page | Ce qui marche | Problèmes | Proposition |
|---|---|---|---|
| **Vue Lieu** (accueil) | Immersion, grille lisible, état par bâtiment, replay de vague, construction avec aperçu. | Images provisoires (photos de stations) ; sur mobile, un simple toucher pose un bâtiment (risque d'erreur) ; rien ne dit au joueur **quoi faire maintenant**. | P1 : bouton « Construire ici » à confirmer sur mobile. P1 : bandeau **objectif du chapitre** + liste « À faire » dans la vue Lieu (c'est l'écran d'accueil). P2 : chronos au-dessus des chantiers, bulles de récolte. |
| **Résumé** | Profil complet (chapitre, badges, équipage, hangar). | Avec l'accueil sur la vue Lieu, il fait doublon avec le menu de l'avatar (« Mon profil »). | P2 : le Résumé devient « **Ma progression** » (chapitre, objectifs, badges) ; le profil public d'un joueur devient une fiche à part. |
| **Composant · Base** (Station) | Fiche déroulante par bâtiment, coûts possédés/requis. | 10 bâtiments dans une seule liste, et ça va grandir (la vue Lieu en montre déjà 16 avec les tourelles) ; l'**état** et la **cadence** (D36) n'y figurent pas, alors qu'ils sont dans la vue Lieu. | P1 : filtres Production / Défense / Services + colonne État. |
| **Véhicule** | Modules, jauges, état. | Les boutons « Intercepter », « Bombarder », « Choisir une cible » mènent tous ici faute d'écran dédié. | **P1 : écran « Ordre de mission »** (voir §7). |
| **Planète** | Carte riche, marqueurs, zoom, Aliare. | Plusieurs actions sans effet (Espionner, Alerter ma fréquence) ; beaucoup de marqueurs : lisibilité à surveiller ; la carte est **calculée dans le navigateur** (lent sur téléphone). | P1 : carte pré-calculée par le serveur en images (voir §5). P2 : filtres de marqueurs mémorisés. |
| **Espace** | Bel effet, accès à la surface d'Aliare. | Peu d'actions concrètes (on regarde surtout). | P3 : y montrer les flottes en saut et les interceptions possibles entre planètes. |
| **Métropole** | Catalogue clair, cartes cohérentes. | La page la plus lourde en images (19 images, 1,3 Mo). | P2 : vignettes réduites (voir §5). |
| **Comptoir** | Achat, vente, taxe, livraison. | Boutons à 30–32 px. | P2 : 44 px sur mobile. |
| **Fabrication** | Chaîne lisible, débits par minute. | Très technique pour un débutant. | P2 : un mode « simple » (recette + quantité) et le mode « ligne » pour les experts. |
| **Historique** | Journal par jour, lien vers les rapports. | Seulement accessible par l'appli Journal du smartphone. | P1 : les messages du Canal Radio (attaque, livraison) **cliquables** vers l'Historique ou le rapport. |
| **Rapport de combat** | Raid coordonné clair (frise, salves), replay. | Tableau à 8 colonnes illisible sur mobile. | P2 : en mobile, une carte par salve. |
| **Capitale** | 5 onglets bien séparés, version mobile. | Onglet Parlement dense ; le vote est l'action principale mais n'est pas mis en avant. | P3 : bouton « Voter » en tête quand une loi attend votre vote. |
| **Ligues** | Comparaison claire. | Couleurs de ligue proches des couleurs d'alerte (voir §3). | P2 : emblèmes toujours affichés avec la couleur. |
| **Quai** | Charger/décharger, répartition auto/détail, jauges avant/après. | Petits boutons − / + (30 px). | P2 : 44 px sur mobile, glisser pour la quantité. |
| **Caserne** | Places, formation, infirmerie. | « Choisir une cible » mène à la carte sans suite. | P1 : relié à l'écran Ordre de mission (attaque au sol). |
| **Mobile (accueil)** | Vue Lieu en portrait, smartphone plein écran, Métropoles, Capitale. | 6 onglets en bas (65 px chacun, textes serrés). | P1 : voir §4. |

---

## 2. UX (comment on joue) — constats transversaux

1. **Il manque l'écran central du jeu : « Ordre de mission »** (P1). Envoyer une flotte (attaquer, intercepter, bombarder, espionner,
   livrer, couvrir un allié, rentrer) est l'action la plus fréquente d'un jeu de ce type, et aujourd'hui elle n'a pas d'écran.
   Contenu proposé : cible, type de mission, flotte, vitesse, heure d'arrivée, risque d'être repéré (radars, Superviseurs),
   fréquence d'annonce, bouton Envoyer.
2. **Le joueur doit toujours savoir quoi faire** (ta règle du jeu en continu) : un fil « À faire » unique (objectif du chapitre,
   chantier fini, cargo arrivé, vague dans 10 min) visible dans la vue Lieu et dans le Canal Radio (P1).
3. **Retour d'action** : toutes les actions importantes (envoyer, acheter, voter, réparer) doivent répondre par un message dans le
   Canal Radio. C'est déjà le cas sur la vue Lieu (bandeau), à généraliser (P2).
4. **Premiers pas** : il manque le **Prologue** (10 premières minutes). C'est lui qui décidera si un joueur reste (P1, à concevoir ensemble).
5. **Écrans manquants** : Ordre de mission, Liste des unités et flottes, Fiche d'un autre joueur, Messages privés,
   Rapport d'espionnage, Connexion / inscription / choix d'avatar, Prologue, Rétrograder un bâtiment, Offre d'échange,
   Androïdes (plus tard), Fin de serveur.

## 3. UI (ce qu'on voit) — constats transversaux

1. **Style cohérent** partout : verre, palette, polices, coins lumineux. C'est une vraie identité.
2. **Couleurs trop chargées de sens** (P2) : le rouge sert aux Raiders **et** au danger ; l'or sert à la Capitale, aux Workers **et** à certaines alertes ;
   l'orange sert à Aliare **et** aux avertissements. Proposition : rouge/orange/vert réservés aux **états** (danger, attention, OK) ;
   ligues et planètes toujours accompagnées de leur **emblème** pour ne pas dépendre de la couleur seule.
3. **Textes trop petits** (P2) : 9–10 px à plusieurs endroits (Capitale, Ligues, Capitale mobile…). Règle pour le vrai jeu :
   **11 px minimum sur PC, 12 px sur mobile**.
4. **Trop d'animations en même temps** (P2) : 14 à 19 animations en boucle par page. Les clignotements doivent être réservés à ce qui
   demande une action (attaque, chantier fini), sinon l'œil ne sait plus où regarder. Le réglage « Animations » du smartphone
   doit tout calmer d'un coup.
5. **Barre du haut** (P2) : logo + 4 ressources + visa + horloge + avatar : ça déborde sous ~1200 px de large. Ressources à regrouper
   (un clic les déplie) sur les petits écrans.

## 4. Navigation mobile

**Le constat principal (P1)** : seules 3 pages existent en version mobile (accueil Lieu/Résumé, Capitale mobile). Depuis le mobile,
les onglets Espace, Planète, Composant et la plupart des liens ouvrent les **pages PC** (1440 px) : en vrai, sur un téléphone,
le joueur se retrouverait sans barre de navigation pour revenir.

Propositions :
- **Une coque mobile commune** (en-tête + barre du bas + Canal Radio en tiroir + smartphone), comme les briques PC, et chaque page
  qui s'y glisse. Ordre de réalisation : Planète, Composant (bâtiments), Véhicule + Ordre de mission, Métropole, Historique / rapports.
- **5 onglets au lieu de 6** : Espace · Planète · Lieu · Composant · Téléphone. Le **Canal Radio** passe en bouton dans l'en-tête
  (avec son compteur), puisqu'il s'ouvre en tiroir de toute façon.
- **Retour** : un bouton retour en haut à gauche sur toutes les pages secondaires (Quai, Caserne, rapports…), comme sur la Capitale mobile.

## 5. Temps de chargement

Mesuré sur la maquette (code + images, briques communes comprises) :

| Page | Code | Images |
|---|---|---|
| Métropole | 63 Ko | 19 images · **1,3 Mo** |
| Mobile (accueil) | 70 Ko | 19 images · 1,1 Mo |
| Station, Véhicule, Vue Lieu | 70–86 Ko | 15–16 images · ~1 Mo |
| Capitale | 93 Ko | 17 images · 1 Mo |
| Planète | 100 Ko | 10 images · 0,8 Mo + **calcul du terrain dans le navigateur** |
| Autres pages | 65–80 Ko | 0,65–0,75 Mo |

Ce qui pèse :
- **Les fonds d'écran** (120 à 190 Ko chacun) et surtout **la photo de la base (186 Ko) affichée en vignette de 52 px** dans la colonne
  des possessions et sur le Résumé : une vignette devrait peser 5 à 10 Ko.
- **Le flou des panneaux** (16 à 28 panneaux floutés par page) : très coûteux pour la carte graphique d'un téléphone.
- **La carte de surface** calculée à chaque ouverture : quelques secondes sur un téléphone moyen.

Dans le vrai jeu, ça ira mieux tout seul sur un point : ce sera **une seule application** qui ne recharge que le contenu
(la coque, les polices et les images déjà vues restent en mémoire). Pour le reste, ma proposition (P1 pour le vrai jeu) :
- chaque image en **3 tailles** (vignette 128 px, mobile 1280 px, PC 2560 px) ; le jeu choisit la bonne ;
- bâtiments et objets regroupés en **planches (sprites)** (D30) ;
- **terrain des planètes pré-calculé** par le serveur en tuiles d'images ;
- flou limité aux grands panneaux, et **coupé** quand le réglage Animations est désactivé ou sur les téléphones modestes ;
- polices hébergées par nous (pas d'appel à Google) ;
- objectif : **premier chargement < 2 Mo sur mobile**, changement d'écran < 0,3 s.

## 6. Cohérence des menus

Aujourd'hui, on navigue par **six systèmes** : colonne des possessions, colonne des vues, menu de l'avatar, barre du bas (smartphone),
Canal Radio, et les liens dans les pages (Station → Quai, Métropole → Ligues…).

| Problème | Proposition |
|---|---|
| « Base » possession + « Base » vue | **Réglé** : la vue s'appelle « Lieu » (A4). |
| AG dans le menu avatar **et** dans le smartphone | AG **dans le smartphone seulement**. |
| « Paramètres du compte » (avatar) / « Réglages » (smartphone) / « Notifications » (avatar) | Avatar = **compte** (profil, e-mail, mot de passe, déconnexion). Smartphone > Réglages = **jeu** (sons, notifications, animations, langue). |
| Historique uniquement par l'appli Journal | Aussi accessible depuis les messages du Canal Radio et depuis chaque rapport. |
| Ligues uniquement par la Métropole | **Réglé** en partie (badge du Résumé, A9). |
| Actions qui partent vers des écrans sans rapport (Intercepter → fiche véhicule) | Écran **Ordre de mission** unique. |
| Le mot « Composant » | Je te conseille **« Gestion »**, plus parlant pour un joueur (c'est là qu'on gère bâtiments et modules). À toi de voir : c'est le nom de tes notes. |

**Carte cible proposée** (simple à retenir) :
- **Possessions** (à gauche) = *quoi* : Résumé, Base, Flottes, Métropoles, Capitale.
- **Vues** = *à quelle distance* : Espace → Planète → Lieu → Gestion (Composant).
- **Canal Radio** = *ce qui se passe* (et chaque message mène à l'écran concerné).
- **Smartphone** = *outils personnels* : Bloc-note, Messages, Journal, Calculs, Radio, AG, Tiki Bar, Réglages.
- **Avatar** = *mon compte*.

## 7. Propositions classées et mon avis

**À faire maintenant dans la maquette (P1)**
1. Écran **Ordre de mission** (PC + mobile), relié à Intercepter, Bombarder, Espionner, Choisir une cible, Couvrir.
2. **Coque mobile** commune + 5 onglets + Canal Radio dans l'en-tête ; puis versions mobiles de Planète, Gestion, Véhicule.
3. **Fil « À faire »** + objectif du chapitre dans la vue Lieu.
4. Messages du Canal Radio **cliquables**.
5. Gestion (Station) : filtres + colonne **État** et cadence.
6. Confirmation « Construire ici » sur mobile.

**À décider ensemble**
- Le **Prologue** (premières minutes) : c'est la prochaine grosse question de cadrage.
- « Composant » → « Gestion » ?
- Couleurs réservées aux états, emblèmes pour ligues et planètes.

**Pour le vrai jeu (phase 2 et après)** : budget de poids, images en 3 tailles, planches, terrain pré-calculé, polices locales,
textes 11/12 px minimum, animations réglables.

**Mon avis.** La direction artistique est forte et cohérente, et les règles de jeu ont maintenant une vraie profondeur (raids coordonnés,
interception, visa, chantiers planétaires). Le risque principal n'est plus le look : c'est **la quantité d'écrans et de règles** pour un
nouveau joueur, et **le mobile**, qui n'existe encore qu'à moitié. Je te conseille de figer l'ajout de nouvelles mécaniques quelques
sessions, de terminer le **parcours complet d'un débutant** (Prologue → première base → première vente → première mission) sur PC **et**
sur mobile, puis de passer à la phase 2 (le socle technique). Une maquette qui couvre parfaitement la première heure de jeu vaut mieux
qu'une maquette qui couvre tout à moitié.
