// Images provisoires de la maquette (docs/IMAGES.md : toutes libres de droits, à remplacer par
// les images du jeu). Vite leur donne un nom à empreinte : le navigateur les garde en cache.

import banAtelier from '../images/ban_atelier.webp';
import banCentrale from '../images/ban_centrale.webp';
import banCommandement from '../images/ban_commandement.webp';
import banEntrepot from '../images/ban_entrepot.webp';
import banFaconneuse from '../images/ban_faconneuse.webp';
import banFonderie from '../images/ban_fonderie.webp';
import banForeuse from '../images/ban_foreuse.webp';
import banPerimetre from '../images/ban_perimetre.webp';
import banQuai from '../images/ban_quai.webp';
import banRaffinerie from '../images/ban_raffinerie.webp';
import banSpatioport from '../images/ban_spatioport.webp';
import base from '../images/base.webp';
import capitale from '../images/capitale.webp';
import chaudiere from '../images/cen_chaudiere.webp';
import pompe from '../images/cen_pompe.webp';
import turbine from '../images/cen_turbine.webp';
import fond from '../images/fond_volcan.webp';
import robx from '../images/obj_robx.webp';
import metropole from '../images/metropole.webp';
import type { IdBatiment } from '../types/IdBatiment';
import type { Piece } from '../types/Piece';

export const IMAGES = { fond, base, metropole, capitale };

/** Bannière d'un bâtiment (vue Composant). Sans bannière : son pictogramme en grand. */
export const BANNIERES: Partial<Record<IdBatiment, string>> = {
  commandement: banCommandement,
  centrale: banCentrale,
  tour_drones: banAtelier,
  entrepot: banEntrepot,
  quai: banQuai,
  spatioport: banSpatioport,
  foreuse: banForeuse,
  raffinerie: banRaffinerie,
  fonderie: banFonderie,
  faconneuse: banFaconneuse,
  atelier: banAtelier,
  perimetre: banPerimetre,
};

/** Photo d'un équipement de la Centrale (salle des machines). */
export const PHOTOS_PIECES: Record<Piece, string> = { pompe, chaudiere, turbine };

/** Image provisoire d'un objet (tuiles de l'inventaire), d'après le début de son identifiant.
 * Sans image : son dessin au trait. Jonathan remplacera ces images par les siennes (D526). */
const PHOTOS_OBJETS: Record<string, string> = { pompe, chaudiere, turbine, robx };
export function photoObjet(objet: string): string | undefined {
  return PHOTOS_OBJETS[objet.replace(/_\d$/, '')];
}
