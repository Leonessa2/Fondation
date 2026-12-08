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
// Minerais, ressources, pièces, drones et le camp de marché noir (07/12/2026) : Wikimedia Commons, libres
// de droits, provisoires (sources dans docs/IMAGES.md).
import obj_hematite from '../images/obj_hematite.jpg';
import obj_chalcopyrite from '../images/obj_chalcopyrite.jpg';
import obj_charbon_brut from '../images/obj_charbon_brut.jpg';
import obj_uraninite from '../images/obj_uraninite.jpg';
import obj_minerai_aurifere from '../images/obj_minerai_aurifere.jpg';
import obj_minerai_platinifere from '../images/obj_minerai_platinifere.jpg';
import obj_bauxite from '../images/obj_bauxite.jpg';
import obj_ilmenite from '../images/obj_ilmenite.jpg';
import obj_spodumene from '../images/obj_spodumene.jpg';
import obj_monazite from '../images/obj_monazite.jpg';
import obj_kimberlite from '../images/obj_kimberlite.jpg';
import obj_sulfure_polymetallique from '../images/obj_sulfure_polymetallique.jpg';
import obj_quartz_aurifere from '../images/obj_quartz_aurifere.jpg';
import obj_pegmatite_complexe from '../images/obj_pegmatite_complexe.jpg';
import obj_roche_titanifere from '../images/obj_roche_titanifere.jpg';
import obj_roche_uranifere from '../images/obj_roche_uranifere.jpg';
import obj_polymetallique_argentifere from '../images/obj_polymetallique_argentifere.jpg';
import obj_terres_rares_complexe from '../images/obj_terres_rares_complexe.jpg';
import obj_roche_carbonee from '../images/obj_roche_carbonee.jpg';
import obj_sulfure_aurifere from '../images/obj_sulfure_aurifere.jpg';
import obj_scories from '../images/obj_scories.jpg';
import obj_recu_dechets from '../images/obj_recu_dechets.jpg';
import obj_ferraille from '../images/obj_ferraille.jpg';
import obj_teidite from '../images/obj_teidite.png';
import obj_aliarium from '../images/obj_aliarium.jpg';
import obj_celeanium from '../images/obj_celeanium.jpg';
import obj_uranium from '../images/obj_uranium.jpg';
import obj_or from '../images/obj_or.jpg';
import obj_platine from '../images/obj_platine.jpg';
import obj_aluminium from '../images/obj_aluminium.jpg';
import obj_titane from '../images/obj_titane.jpg';
import obj_lithium from '../images/obj_lithium.jpg';
import obj_terres_rares from '../images/obj_terres_rares.jpg';
import obj_diamants from '../images/obj_diamants.jpg';
import obj_hexatag from '../images/obj_hexatag.jpg';
import obj_regulateur from '../images/obj_regulateur.png';
import obj_refroidisseur from '../images/obj_refroidisseur.jpg';
import obj_veh_combat from '../images/obj_veh_combat.jpg';
import obj_veh_radar from '../images/obj_veh_radar.jpg';
import obj_ia_bord from '../images/obj_ia_bord.jpg';
import obj_cellule_energie from '../images/obj_cellule_energie.png';
import obj_moteur_z8 from '../images/obj_moteur_z8.jpg';
import obj_bras_chargeur from '../images/obj_bras_chargeur.jpg';
import obj_drone_espion from '../images/obj_drone_espion.jpg';
import obj_minerai_diamantifere from '../images/obj_minerai_diamantifere.png';
import obj_presse from '../images/obj_presse.jpg';
import obj_drone_explo from '../images/obj_drone_explo.jpg';
import obj_survivant from '../images/obj_survivant.jpg';
import obj_camp_noir from '../images/obj_camp_noir.jpg';

export const IMAGES = { fond, base, metropole, capitale, soute: vehSoute, hordeTete, station, f1Vol, cristaux, campNoir: obj_camp_noir };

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
  // PROVISOIRE (D840) : le Moteur et le Moteur M4 reprennent les images du Propulseur et du Moteur A8.
  veh_moteur: vehPropulsion,
  tourelle: dessinTourelle,
  maraudeur: dessinMaraudeur,
  chasseur: dessinChasseur,
  bombardier: dessinBombardier,
  furtif: dessinFurtif,
  porte_vaisseaux: dessinPorte,
  cargo: dessinCargo,
  ravitailleur: dessinRavitailleur,
  logistique: dessinLogistique,
  hematite: obj_hematite,
  chalcopyrite: obj_chalcopyrite,
  charbon_brut: obj_charbon_brut,
  uraninite: obj_uraninite,
  minerai_aurifere: obj_minerai_aurifere,
  minerai_platinifere: obj_minerai_platinifere,
  bauxite: obj_bauxite,
  ilmenite: obj_ilmenite,
  spodumene: obj_spodumene,
  monazite: obj_monazite,
  kimberlite: obj_kimberlite,
  sulfure_polymetallique: obj_sulfure_polymetallique,
  quartz_aurifere: obj_quartz_aurifere,
  pegmatite_complexe: obj_pegmatite_complexe,
  roche_titanifere: obj_roche_titanifere,
  roche_uranifere: obj_roche_uranifere,
  polymetallique_argentifere: obj_polymetallique_argentifere,
  terres_rares_complexe: obj_terres_rares_complexe,
  roche_carbonee: obj_roche_carbonee,
  sulfure_aurifere: obj_sulfure_aurifere,
  scories: obj_scories,
  recu_dechets_100: obj_recu_dechets,
  recu_dechets_500: obj_recu_dechets,
  recu_dechets_1000: obj_recu_dechets,
  ferraille: obj_ferraille,
  teidite: obj_teidite,
  aliarium: obj_aliarium,
  celeanium: obj_celeanium,
  uranium: obj_uranium,
  or: obj_or,
  platine: obj_platine,
  aluminium: obj_aluminium,
  titane: obj_titane,
  lithium: obj_lithium,
  terres_rares: obj_terres_rares,
  diamants: obj_diamants,
  hexatag: obj_hexatag,
  regulateur: obj_regulateur,
  refroidisseur: obj_refroidisseur,
  veh_combat: obj_veh_combat,
  veh_radar: obj_veh_radar,
  ia_bord: obj_ia_bord,
  cellule_energie: obj_cellule_energie,
  moteur_z8: obj_moteur_z8,
  moteur_m4: obj_moteur_z8,
  radar: obj_veh_radar,
  bras_chargeur: obj_bras_chargeur,
  drone_espion: obj_drone_espion,
  minerai_diamantifere: obj_minerai_diamantifere,
  presse: obj_presse,
  drone_explo: obj_drone_explo,
  survivant: obj_survivant,
};
export function photoObjet(objet: string): string | undefined {
  // PROVISOIRE (D841) : toutes les tourelles ont la même photo, en attendant une par famille.
  if (objet.startsWith('tourelle_')) return PHOTOS_OBJETS.tourelle;
  return PHOTOS_OBJETS[objet.replace(/_\d$/, '')];
}
