-- Les embuscades (D691, D52, BIBLE §11.2 quater) : une flotte attend en posture d'attaque sur un point de
-- sa planète et engage le premier pillard dont la route passe à portée. La ligne dit où chercher les
-- flottes en embuscade quand un raid part ; l'état de la flotte fait foi.
create table embuscades (
    base   uuid not null references bases (id) on delete cascade,
    flotte integer not null,
    primary key (base, flotte)
);
