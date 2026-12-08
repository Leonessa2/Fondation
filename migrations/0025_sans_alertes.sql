-- Plus d'alerte des Superviseurs au départ d'un raid (D826, reprend D808 et D809) : PNN annonce le raid
-- une fois qu'il a eu lieu (table `nouvelles`), et le sonar ne montre le pillard que dans le rayon d'un
-- Superviseur en service.
drop table if exists alertes_planete;
