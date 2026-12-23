# Décisions D1800 à D1899 — Branche « raider-support »

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier. Plage prise par Code le 23/12/2026 pour les ligues Raider, Support et Logistic. Le plan : `PLAN-RAIDER-SUPPORT.md`. Tout est sur la branche locale `raider-support` (dossier `code-raider`), rien en ligne. Règles chiffrées : `donnees/metiers.toml`, toutes PROVISOIRES (Q-K350).

**D1800 · 23/12/2026 · Les rôles des ligues** (Preda, 23/12 : « le raider es un attaquant, le support es sont contraire un defenseur […] le logistic va transporter, ravitailler, réparer les flottes »).
- Le premier plan (Raider contre l'Essaim, Support mécanicien du front) est abandonné.
- Raider : piller la planète voisine, vivre du minerai exotique. Support : intercepter, protéger les colonies et les bastions de sa planète, vivre de la marchandise reprise et des primes. Logistic : transporter, ravitailler, réparer.

**D1801 · 23/12/2026 · Raider : des flottes un peu plus grosses.** 25 % de véhicules de plus que les places du Spatioport, arrondi au-dessus (2 → 3, 4 → 5, 12 → 15).

**D1802 · 23/12/2026 · Raider : l'exotique d'abord.** En raid, il charge l'exotique de la planète avant les autres minerais. Sa vente existait déjà : cours élevé loin de l'origine, qui baisse à mesure qu'on vend.

**D1803 · 23/12/2026 · Raider : la route discrète.**
- Avant de partir, l'écran compare deux routes, avec la durée et la chance d'être repéré de chacune : tout droit, ou la route discrète.
- La route discrète contourne les Superviseurs quand un détour aide (au plus 2,5 fois la ligne droite) et la flotte y roule en silence : chaque Superviseur ne garde que la moitié de sa chance de la repérer, et elle avance à 75 % de son allure. Mesuré : le détour seul ne ramenait le risque que de 48 à 39 %, trop peu pour un choix.
- Les plateformes du Support (D1812) ne sont jamais annoncées au Raider.

**D1804 · 23/12/2026 · Raider : la salve du Lance-missiles sur une colonie.**
- Une flotte à lui, en escale sur la planète, désigne la colonie. La salve part sur le bouclier ou sur les flottes en renfort. 4 missiles, un de plus tous les 10 niveaux, une heure de recharge ; les contre-mesures de la colonie en arrêtent.
- La fiche d'une colonie ennemie montre son bouclier et ses renforts au Raider.

**D1805 · 23/12/2026 · Raider : piller une mine ennemie.** 60 kg d'exotique par point d'état ôté, dans la limite de la soute et du stock de la mine, qui perd la roche. Banc `banc_pillage_d_une_mine`.

**D1810 · 23/12/2026 · Support : la prime de défense** (Preda : « il a des prime de sa league pour chaque % qu'il es arriver a enlever a la flotte assailant »).
- 2,5 TX par point d'état ôté aux véhicules du pillard d'une autre colonie, en interception ou en renfort. Rien pour sa propre base.
- Toujours moins que la réparation du pillard (3 TX le point) : deux joueurs d'accord y perdent. Essai `la_prime_reste_sous_la_reparation`.

**D1811 · 23/12/2026 · Support : la marchandise reprise.** Un pillard chargé qui s'échappe laisse la même part de son butin que l'état perdu. Le Support l'emporte.

**D1812 · 23/12/2026 · Support : les plateformes de surveillance.** Une flotte arrêtée laisse un Radar de sa soute. Il voit les pillards dans son rayon pour toute la planète. Trois à la fois, sept jours, puis le Radar est perdu ; jamais à moins d'un demi-rayon d'une autre. Aucun objet nouveau.

**D1813 · 23/12/2026 · Support : l'appel de la Capitale.**
- Quand une horde marche sur un bastion, l'Aide de camp du Support montre le plus abîmé.
- La Capitale paie ses réparations, 150 TX par point d'état épargné au bastion et 12 TX par bête de plus abattue. Le combat est rejoué sans lui pour savoir ce qu'il a changé.
- Mesuré (banc `soutien_d_un_bastion`, 380 bêtes) : de deux à huit véhicules y tombent presque toujours. Sans les réparations payées, le Support y perdait à chaque fois.

**D1814 · 23/12/2026 · Logistic : le dépannage.**
- Une flotte arrêtée loin de sa base, abîmée ou presque vide, appelle un Logistic en un clic ; le prix au plus est affiché avant. Il la voit sur la carte, la rejoint, et la répare et la ravitaille avec ce qu'il a en soute.
- 30 points par plaque. La flotte paie 5 TX le point (3 à la base), 0,6 TX le kg de carburant, 1,5 TX le kg de munitions. Les TX passent d'un joueur à l'autre : rien n'est créé.
- Une plaque vendue rapporte plus que la prime du Support pour les points qu'elle rend : Support et Logistic d'accord ne fabriquent pas de TX. Essai `un_depannage_ne_cree_pas_de_tx`.

**D1815 · 23/12/2026 · Les cadeaux d'adhésion suivent les rôles.** Support : un Chasseur, l'atelier du radar de bord, deux Radars. Logistic : le plan du train et le Ravitailleur, qui était au Support. Rien n'est repris à ceux qui sont déjà servis.
