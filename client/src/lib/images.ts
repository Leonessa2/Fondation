// Images provisoires de la maquette (docs/IMAGES.md : toutes libres de droits, à remplacer par
// les images du jeu). Vite leur donne un nom à empreinte : le navigateur les garde en cache.

import avatarCharly from '../images/avatar_charly.webp';
import avatarGraham from '../images/avatar_graham.webp';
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
import chaudiere from '../images/cen_chaudiere.webp';
import pompe from '../images/cen_pompe.webp';
import turbine from '../images/cen_turbine.webp';
import fond from '../images/fond_volcan.webp';
// Photos libres de droits (Wikimedia Commons), provisoires : sources dans docs/IMAGES.md.
import obj_minerai_brut from '../images/obj_minerai_brut.jpg';
import obj_ferrite from '../images/obj_ferrite.jpg';
import obj_cuprite from '../images/obj_cuprite.jpg';
import obj_lingot_fer from '../images/obj_lingot_fer.jpg';
import obj_lingot_cuivre from '../images/obj_lingot_cuivre.jpg';
import obj_plaque from '../images/obj_plaque.jpg';
import obj_fil from '../images/obj_fil.jpg';
import obj_biomasse from '../images/obj_biomasse.jpg';
import obj_charbon from '../images/obj_charbon.jpg';
import obj_gaz from '../images/obj_gaz.jpg';
import obj_nucleaire from '../images/obj_nucleaire.jpg';
import obj_baie from '../images/obj_baie.jpg';
import obj_androide from '../images/obj_androide.jpg';
import obj_economiseur from '../images/obj_economiseur.jpg';
import banFusionneur from '../images/bat_fusionneur.jpg';
import banRecycleur from '../images/bat_recycleur.jpg';
import robx from '../images/obj_robx.webp';
import vehBuggy from '../images/veh_buggy.webp';
import vehGenerateur from '../images/veh_generateur.webp';
import vehPoste from '../images/veh_poste.webp';
import vehPropulsion from '../images/veh_propulsion.webp';
import vehSoute from '../images/veh_soute.webp';
import metropole from '../images/metropole.webp';
import capitale from '../images/capitale.webp';
// Tourelle et classes de vaisseaux (D573) : images Pixabay, provisoires (sources dans docs/IMAGES.md).
import dessinTourelle from '../images/obj_tourelle.webp';
import dessinMaraudeur from '../images/nef_maraudeur.webp';
import dessinChasseur from '../images/nef_chasseur.webp';
import dessinBombardier from '../images/nef_bombardier.webp';
import dessinFurtif from '../images/nef_furtif.webp';
import dessinPorte from '../images/nef_porte_vaisseaux.webp';
import dessinCargo from '../images/nef_cargo.webp';
import dessinRavitailleur from '../images/nef_ravitailleur.webp';
import dessinLogistique from '../images/nef_logistique.webp';
// La tête de la horde sauvage, fournie par Jonathan (D720).
import hordeTete from '../images/horde_tete.webp';
// Fournies par Jonathan (D635) : la station de sa base, la planche de vol de la flotte F1 (16 directions,
// la ligne du bas est l'ombre) et les cristaux des ressources (6 sortes × 3 tailles).
import station from '../images/carte/base_station.png';
import f1Vol from '../images/carte/f1_vol.png';
import cristaux from '../images/carte/cristaux.webp';
import type { IdBatiment } from '../types/IdBatiment';
import type { Piece } from '../types/Piece';

export const IMAGES = { fond, base, metropole, capitale, soute: vehSoute, hordeTete, station, f1Vol, cristaux };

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
  chantier: banAtelier,
  perimetre: banPerimetre,
  fusionneur: banFusionneur,
  recycleur: banRecycleur,
};

/** Photo d'un équipement de la Centrale (salle des machines). */
export const PHOTOS_PIECES: Record<Piece, string> = { pompe, chaudiere, turbine };

/** Image provisoire d'un objet (tuiles de l'inventaire), d'après le début de son identifiant.
 * Sans image : son dessin au trait. Jonathan remplacera ces images par les siennes (D526). */
const PHOTOS_OBJETS: Record<string, string> = {
  // L'équipage (D609) : ses portraits.
  graham: avatarGraham,
  charly: avatarCharly,
  pompe,
  chaudiere,
  turbine,
  robx,
  minerai_brut: obj_minerai_brut,
  ferrite: obj_ferrite,
  cuprite: obj_cuprite,
  lingot_fer: obj_lingot_fer,
  lingot_cuivre: obj_lingot_cuivre,
  plaque: obj_plaque,
  fil: obj_fil,
  biomasse: obj_biomasse,
  charbon: obj_charbon,
  gaz: obj_gaz,
  nucleaire: obj_nucleaire,
  baie: obj_baie,
  androide: obj_androide,
  economiseur: obj_economiseur,
  buggy: vehBuggy,
  veh_poste: vehPoste,
  veh_generateur: vehGenerateur,
  veh_turbine: vehPropulsion,
  tourelle: dessinTourelle,
  maraudeur: dessinMaraudeur,
  chasseur: dessinChasseur,
  bombardier: dessinBombardier,
  furtif: dessinFurtif,
  porte_vaisseaux: dessinPorte,
  cargo: dessinCargo,
  ravitailleur: dessinRavitailleur,
  logistique: dessinLogistique,
};
export function photoObjet(objet: string): string | undefined {
  return PHOTOS_OBJETS[objet.replace(/_\d$/, '')];
}
