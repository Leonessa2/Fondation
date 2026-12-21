# Audit ergonomie et confort de jeu sur téléphone (21/12/2026)

**Méthode** : le jeu d'essai local (version du 21/12 au matin), ouvert en 375 × 812, puis 320 × 640, 812 × 375 et 932 × 430 (téléphone
couché). Deux colonies : EssaiLibre (débutante) et EssaiVue (avancée), la seconde sur une copie jetable de la base, effacée depuis.
Une cinquantaine d'écrans mesurés (taille des boutons, des textes, débordements), les gestes courants joués.
**Limites** : téléphone simulé dans un navigateur de PC. Pas vérifié sur un vrai appareil : batterie, chauffe, fluidité de la
carte, clavier à l'écran, Safari. La prise en main n'a pas été rejouée (voir `AUDIT-PRISE-EN-MAIN.md` § 9).
Rien n'a été changé dans le jeu.

## 1. Verdict

La coque mobile est bonne (barre du bas, accordéon des bâtiments, fiches qui montent du bas, comptes et connexion soignés).
Mais **on ne peut pas tout jouer au téléphone** : deux fonctions y sont inutilisables, on se perd en sortant de la Métropole, et
la base affichée peut être périmée. Ces points passent avant tout travail de finition.

## 2. Bloquant : le joueur ne peut pas faire l'action

| N° | Constat (vu à l'écran) | Cause | Correction proposée |
|---|---|---|---|
| **M1** | **Comptoir : impossible de mettre en vente.** On touche un objet, il s'encadre, et rien d'autre : ni quantité, ni prix, ni bouton | Le formulaire `AnnonceComptoir` n'est posé que dans la colonne de droite du PC (`Jeu.svelte:509`) ; la branche téléphone (`:521`) l'oublie | L'ouvrir dans la fiche du bas quand un objet est touché |
| **M2** | **Façonneuse, page : commandes hors de l'écran.** La page déborde de 178 px et ne défile pas en largeur : « + » et « Max » sont hors d'atteinte, « Produire » et « Configurer la ligne » sont coupés | `.avec-plan` garde plan et réglages côte à côte (`LigneFaconneuse.svelte:183`) | Les empiler sous 900 px |
| **M3** | **Façonneuse, configuration : illisible.** La planche de 1920 × 1080 est réduite à environ 20 % ; couché (812 × 375), l'écran est noir, la planche est centrée hors de la vue. La sortie est le bouton minuscule de la planche ou [Échap], absent d'un téléphone | `public/faconneuse/index.html` a une taille fixe ; la zone est calculée jusqu'à l'inventaire, plus bas que l'écran (`MontageFaconneuse.svelte`) | Tout de suite : un vrai bouton « Fermer » et les montages d'exemple en un toucher. Ensuite : une version tactile (Q-MOB1) |

## 3. Grave : le joueur se perd ou se trompe

| N° | Constat | Cause | Correction proposée |
|---|---|---|---|
| **M4** | **Pas de retour à la base depuis la Métropole.** Aucun lien « Base » ; « Composant » ramène à la Métropole, même après être passé par la Capitale. Il faut ouvrir son dossier ou toucher sa base sur la carte | Les onglets suivent la dernière possession choisie, et la rangée Base / Flotte / Métro / Capitale n'existe que sur la page de la base (`Mobile.svelte`) | La même rangée des lieux sur toutes les pages ; un second appui sur « Composant » ramène à la base |
| **M5** | **Base périmée entre deux appareils.** Trésor changé côté serveur : 45 s plus tard, et après un retour simulé sur la page, l'ancien montant est toujours là, sans une seule demande au serveur | La base n'est relue qu'à l'ouverture, après une action ou un raid (`base.svelte.ts`) | La relire au retour sur la page si elle a plus de 30 s |
| **M6** | **Les pages s'ouvrent au milieu.** Depuis l'Excavation défilée à 1 500 px, la Centrale s'ouvre à 1 500 px ; la Métropole s'est ouverte au milieu de ses enseignes | `aller()` remonte la fenêtre, alors que c'est `main` qui défile (`etat.svelte.ts:16`) | Remonter `main` ; au retour arrière, rendre la position quittée |
| **M7** | **Le bouton Retour ne ferme rien.** Radio ouverte ou fiche d'objet ouverte : Retour change la page derrière, le panneau reste devant. La fiche prend la moitié de l'écran (reste 243 px sur 658) | Panneaux hors de l'historique ; la fiche d'objet est gardée exprès « en main » d'une page à l'autre (`Jeu.svelte:315`) | Retour ferme d'abord le panneau ; l'objet en main devient une ligne fine |
| **M8** | **Conseils de l'Aide de camp absents.** Même colonie : le PC propose « 8 Fox est à sec : Remorquer · 300 TX » ; le téléphone ne montre rien, alors que le réglage y est coché | `lesConseils = compact ? []` (`Visio.svelte:161`) | Une ligne « 1 conseil » au-dessus de la barre du bas, qui se déplie |
| **M9** | **L'alerte cache la navigation.** L'annonce d'une vague couvre Base / Métro / Capitale pendant 6 s, ne se ferme pas et ne mène nulle part | `.etroit .avis` posé à 90 px du haut, sans bouton | La poser au-dessus de la barre du bas ; toucher ouvre la défense |

## 4. Confort au doigt et lisibilité

Repère : 44 px pour un bouton (`INTERFACE.md` le demande déjà, le style commun donne 40 et 36).

| N° | Constat | Mesure | Correction proposée |
|---|---|---|---|
| **M10** | Boutons trop petits et collés | Carte : zoom 30 × 30, espacés de 2 px ; menu du compte 24 × 24, posé sur l'avatar qui ouvre le dossier ; marche / arrêt de la Centrale 26 px ; bouclier 22 px ; case à cocher de Sellr 16 px ; liens des Superviseurs 15 px | 44 px partout, en agrandissant la zone touchée sans grossir le dessin |
| **M11** | Barre de la carte coupée | 437 px de contenu pour 359 : la marée sort de l'écran, et le pincement rend − et + inutiles | Retirer − et + sur téléphone |
| **M12** | Lieux illisibles | « BAS », « MÉT », « CAP » à 375 px ; une seule lettre à 320 px | Nom sous l'image, ou sans image |
| **M13** | Textes sous 12 px | 27 % du texte du Résumé, 32 % de la Centrale | 12 px au moins sur téléphone |
| **M14** | Autres débordements | Excavation et Labo 68 px (« Profondeur et recherches » coupé) ; location chez Sellr et OpenSecurity (« Louer » coupé) ; titre « Superviseurs » | Empiler les colonnes (`Recherches.svelte`, `Locations.svelte:208`), titre plus petit |
| **M15** | Pages très longues | Centrale 7 écrans, Parlement 9, Defense Steel et Astrocasse 11 à 12. Sur PC la Centrale a des onglets | Reprendre les onglets du PC ; filtres dans les longues boutiques |
| **M16** | Métropole : une carte par rangée, un tiers de l'écran vide | Colonnes de 196 px au moins (`Vitrine.svelte:268`) | Deux colonnes sur téléphone |
| **M17** | Le téléphone couché | 812 × 375 : un seul bâtiment visible. 932 × 430 : passage à la version PC, visiophone sur le contenu | Choisir la version sur la hauteur aussi ; en-tête et barre plus fins |

## 5. Petits manques

- **M18, chiffres du haut** : sur PC, les ressources mènent à leur page avec une explication ; sur téléphone, on ne peut pas les toucher.
- **M19, énergie** : l'en-tête écrit demandé / produit (« 17 / 20 MW »), le Résumé l'inverse (« 20 / 17 MW »). Vaut aussi sur PC.
- **M20, « Lieu »** : un quart de la barre du bas pour un onglet fermé. Sa place irait à « Base » (répond aussi à M4).
- **M21, session expirée** : sur l'adresse d'une page du jeu, on lit « Secteur inconnu » au lieu de la connexion.
- **M22, vocabulaire** : « Clique sur la carte » au lieu de « Touche ».
- **M23, champs de saisie** à 13 px (Sellr, Total, OpenSecurity) : sous 16 px, l'iPhone zoome la page quand on y touche.
- **M24, écran d'accueil et alertes** : ni icône d'application, ni notification. Le jeu a pourtant des attaques annoncées une heure à
  l'avance (« Arrivée sur la base dans 1 h 13 ») : le joueur mobile ne le sait que si le jeu est ouvert.
- **M25, données** : 2,5 Mo à la première ouverture, environ 7 Mo avec la carte ; les deux images de marée (1,3 Mo chacune) sont
  chargées ensemble. Ensuite, tout reste en mémoire.

## 6. Ce qui marche et qu'il faut garder

Accueil, inscription et connexion (boutons de 46 px, clavier adapté) ; carnet avec ses « Y aller » ; fiche d'objet avec quantité et
« Tout » ; fiche de Métropole sur la carte ; raison du refus écrite (« Pas assez de carburant… ») ; aucune tâche longue mesurée
sur la page de la base en une minute (sur PC).

## 7. Ordre proposé

1. **Lot 1, débloquer** : M1, M2, M4, M5, M6, M7, M14, et le bouton « Fermer » de M3.
2. **Lot 2, jouer d'une main** : M8 à M13, M18 à M23.
3. **Lot 3, revenir plus souvent** : M15, M16, M17, M24, M25, puis la Façonneuse tactile (M3).

Avant de clore le lot 1 : un essai sur un vrai Android et un vrai iPhone.

## 8. Questions pour Preda

| N° | Question | Proposition |
|---|---|---|
| Q-MOB1 | Façonneuse au téléphone : montage complet au doigt, ou montages tout faits à choisir (le montage libre restant sur PC) ? | Montages tout faits d'abord |
| Q-MOB2 | Remplacer l'onglet « Lieu », fermé, par « Base » en attendant ? | Oui |
| Q-MOB3 | Des notifications sur le téléphone (attaque, flotte rentrée, production finie) ? | Oui, au choix du joueur, les attaques seulement au départ |
