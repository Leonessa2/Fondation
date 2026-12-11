# Décisions D900 à D999 — Code

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.

**D900 · 11/12/2026 · Hordes au sol qui reprennent leur chemin quand un barrage cède ; test de parcours des hordes** (« poursuis »).
- Un barrage endommagé après le dernier tracé d'une horde au sol (colonne `hordes.trace_le`, migration `0038_hordes_retracees_d900.sql`) la fait repartir, depuis le point atteint, sur le meilleur chemin de la carte du moment vers sa cible (`moteur::hordes::retracer`) ; son arrivée suit, à la même vitesse. Avant, seuls les barrages déjà endommagés à son départ comptaient (comme la question 5 de Q-K127 pour les flottes).
- Une horde déjà devenue la vague d'une base et retracée depuis : la vague de la base prend sa nouvelle heure d'arrivée au passage suivant du colon.
- Sans chemin au sol depuis le point atteint, la horde garde l'ancien chemin (choix provisoire, Q-K131).
- Nouveau test de parcours `les_hordes_de_l_essaim` (serveur et base de données) : les couvées pleines lancent leurs hordes vers des bastions proches du grand nid ou des bases, les hordes arrivées sur les bastions sont comptées une fois avec leurs dégâts et rendues par `/api/front`, une horde retracée après un barrage endommagé, une horde vers la base devient sa vague avec ses unités. Test moteur `une_horde_reprend_son_chemin_la_ou_elle_est`.
- Vérifié : fmt, clippy, tests du workspace (serveur 81 + 32 parcours), WASM, essai local (migration 0038 passée, 5 hordes sur la carte, aucune erreur).
