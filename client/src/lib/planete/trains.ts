// Les trains et vaisseaux vus sur la carte Planète (D952) : où ils sont, leur nom, leur phrase.
import textes from '../../textes/fr.json';
import type { TrainVu } from '../../types/TrainVu';
import { nomObjet } from '../base.svelte';
import type { Point } from '../carte';
import { dureeJeuReel, poids, remplir } from '../format';
import { nomStructure } from '../villes';

const tp = textes.jeu.pillage;

/** Où est un train à cet instant, sur sa ligne (en gare avant son départ). */
export function placeTrain(tv: TrainVu, quand: number): Point {
  const part = Math.min(1, Math.max(0, (quand - tv.depart) / Math.max(1, tv.arrivee - tv.depart)));
  return [tv.point_de[0] + (tv.point_vers[0] - tv.point_de[0]) * part, tv.point_de[1] + (tv.point_vers[1] - tv.point_de[1]) * part];
}

/** D1311 : le nom d'un vaisseau vu sur la carte, selon sa sorte. */
export function nomTrain(tv: TrainVu): string {
  if (tv.course.startsWith('capitale:')) return tp.nom_capitale;
  if (tv.course.startsWith('convoi:')) return remplir(tp.nom_convoi, { colon: tv.logistic });
  if (tv.course.startsWith('ville:')) return remplir(tp.nom_ville, { ville: nomStructure(tv.logistic) });
  if (tv.course.startsWith('reparateurs:')) return tp.nom_reparateurs;
  if (tv.course.startsWith('flotte:')) return remplir(tp.nom_flotte, { colon: tv.logistic });
  if (tv.course.startsWith('cargo:')) return remplir(tp.nom_cargo, { colon: tv.logistic });
  return remplir(tp.nom, { logistic: tv.logistic });
}

export function texteTrain(tv: TrainVu, visite: boolean, lent: number): string {
  const temps = dureeJeuReel(Math.max(0, tv.arrivee - lent));
  // D1311 : les autres vaisseaux de sa planète, dans son champ de détection.
  if (!visite && tv.course.startsWith('ville:')) {
    const objets = tv.objets.length ? tv.objets.map((o) => nomObjet(o)).join(', ') : tp.a_vide;
    return `${remplir(tp.texte_ville, { de: nomStructure(tv.de), vers: nomStructure(tv.vers), objets, temps })}`;
  }
  if (!visite && tv.course.startsWith('reparateurs:')) {
    return `${remplir(tp.texte_reparateurs, { vers: nomStructure(tv.vers), temps })}`;
  }
  if (!visite && tv.course.startsWith('flotte:')) {
    return `${remplir(tp.texte_flotte, { colon: tv.logistic, n: tv.tourelles, temps })}`;
  }
  if (!visite && tv.course.startsWith('cargo:')) {
    return `${remplir(tp.texte_cargo, { colon: tv.logistic, temps })}`;
  }
  // D1165 : un train d'État de sa planète : sa ligne et ce qu'il porte.
  if (!visite && tv.course.startsWith('capitale:')) {
    return remplir(tp.texte_etat, {
      de: nomStructure(tv.de),
      vers: nomStructure(tv.vers),
      objets: tv.objets.length ? tv.objets.map((o) => nomObjet(o)).join(', ') : tp.a_vide,
      temps: dureeJeuReel(Math.max(0, tv.arrivee - lent)),
    });
  }
  // D960 : un convoi de colis (une flotte) : ses véhicules armés, sa gare.
  if (tv.course.startsWith('convoi:')) {
    return remplir(tp.texte_convoi, {
      vers: nomStructure(tv.vers),
      poids: poids(tv.poids_kg),
      n: tv.tourelles,
      temps: dureeJeuReel(Math.max(0, tv.arrivee - lent)),
    });
  }
  return remplir(tp.texte, {
    de: nomStructure(tv.de),
    vers: nomStructure(tv.vers),
    poids: poids(tv.poids_kg),
    n: tv.tourelles,
    temps: dureeJeuReel(Math.max(0, tv.arrivee - lent)),
  }) + (tv.escorte ? remplir(textes.jeu.escorte.vue, { n: tv.escorte }) : '');
}
