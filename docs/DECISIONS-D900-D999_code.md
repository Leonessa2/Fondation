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
