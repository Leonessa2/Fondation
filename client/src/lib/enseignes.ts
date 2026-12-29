// Les enseignes des compagnies (maquettes Metropole et Compagnie) : sigle et couleurs ; depuis la maquette
// V5 (D738 à D751), une identité par enseigne : signe dessiné, nom dans sa police, couleurs, forme, illustration.

import { BANNIERES, photoObjet } from './images';
import { jeu, nomObjet } from './base.svelte';
import { BATIMENTS } from './icones';
import { vignette } from './vignettes';
import type { IdBatiment } from '../types/IdBatiment';
import type { VueBase } from '../types/VueBase';
import hAgency from '../images/h_agency.webp';
import hAstrocasse from '../images/h_astrocasse.webp';
import hAvis from '../images/h_avis.webp';
import hMoole from '../images/ban_fonderie.webp';
import hPopotte from '../images/ban_cuisine.webp';
import hBricolr from '../images/ban_atelier.webp';
import hComptoir from '../images/h_comptoir.webp';
import hCoopMiniere from '../images/h_coop_miniere.webp';
// D1789 : WattElse fournit la Centrale ; son illustration remplace le drone d'espionnage.
import hCoyotech from '../images/ban_centrale.webp';
import hDefenseSteel from '../images/h_defense_steel.webp';
import hLatter from '../images/h_latter_electronics.webp';
import hOpenSecurity from '../images/h_open_security.webp';
import hPreums from '../images/h_preums.webp';
import hRecyclage from '../images/h_recyclage.webp';
import hRepair from '../images/h_repair.webp';
import hSellr from '../images/h_sellr.webp';
import hTikiBar from '../images/h_tiki_bar.webp';
import hTotal from '../images/h_total.webp';
// Illustrations sci-fi à la place des photos réelles sur les pages d'enseigne (D746 à D748, docs/IMAGES.md).
import sCharbon from '../images/s_charbon.webp';
// D747 : s_laser2 remplace s_laser (qui montrait un robot araignée).
import sLaser from '../images/s_laser2.webp';
import sMitrailleuse from '../images/s_mitrailleuse.webp';
import sObus from '../images/s_obus.webp';
import sRadar from '../images/s_radar.webp';
import sUv from '../images/s_uv.webp';

/** Les quartiers d'une Métropole (D73, maquette v4 D577) ; D1788 : une seule teinte, la couleur dit le bâtiment. */
export const QUARTIERS: { id: string; couleur: string; image: string | undefined }[] = [
  // D1790 (Preda, 27/12) : en tête, celles dont on se sert sans arrêt.
  { id: 'quotidien', couleur: '#c9dbef', image: BANNIERES.entrepot },
  { id: 'industrie', couleur: '#c9dbef', image: BANNIERES.fonderie },
  { id: 'marchand', couleur: '#c9dbef', image: BANNIERES.quai },
  { id: 'promenade', couleur: '#c9dbef', image: BANNIERES.spatioport },
];

/** Fond de l'enseigne, encre, couleur vive ; `batiment` : celui de la colonie qu'elle fournit (D1788). */
export type Enseigne = { id: string; sigle: string; fond: string; encre: string; vif: string; quartier: string; batiment: IdBatiment | null };

/** D1788 (Preda, 26/12 : « périmètre c'est rouge, donc j'ai besoin de l'entreprise qui est couleur rouge dans la
 * Métropole ») : chaque entreprise prend la couleur du bâtiment qu'elle fournit, lue dans `icones.ts`. Celles qui n'en
 * fournissent aucun restent sans couleur. D1789 : WattElse est l'ancienne CoyoTech (même
 * identifiant, gardé dans les parties et la Bourse). */
const FOURNIT: Record<string, IdBatiment> = {
  latter_electronics: 'commandement',
  coyotech: 'centrale',
  total: 'entrepot',
  astrocasse: 'spatioport',
  coop_miniere: 'foreuse',
  sellr: 'raffinerie',
  orebay: 'raffinerie',
  cashcaillou: 'raffinerie',
  moole: 'fonderie',
  bricolr: 'chantier',
  popotte: 'cuisine',
  recyclage: 'recycleur',
  // D1798 (Preda, 27/12 : « créer les entreprises pour chaque bâtiment ») : le Bazar est fermé, chacun a la sienne.
  uzine: 'faconneuse',
  vissay: 'assembleuse',
  kimonte: 'constructeur',
  fuzyon: 'fusionneur',
  debarq: 'quai',
  defense_steel: 'perimetre',
  open_security: 'caserne',
};
const FOND = '#0b1220';
const NEUTRE = '#dfe6ee';
const couleurDe = (id: string) => (FOURNIT[id] ? BATIMENTS[FOURNIT[id]].couleur : NEUTRE);
const enseigne = (id: string, sigle: string, quartier: string): Enseigne => ({
  id,
  sigle,
  fond: FOND,
  encre: couleurDe(id),
  vif: couleurDe(id),
  quartier,
  batiment: FOURNIT[id] ?? null,
});

/** Les annonces de missions (D541) ; D984 : Preum's est à la Capitale, ses couleurs restent ici. */
export const ANNONCES = 'preums';

export const ENSEIGNES: Enseigne[] = [
  // D1790 : celles de tous les jours. L'acheteur de minerai est celui de la Métropole.
  enseigne('total', 'LP', 'quotidien'),
  enseigne('sellr', 'SE', 'quotidien'),
  enseigne('orebay', 'OB', 'quotidien'),
  enseigne('cashcaillou', 'CC', 'quotidien'),
  // D1798 (Preda, 27/12) : la casse, la seule qui reprenne autre chose que le minerai ; elle enlève aussi les déchets.
  enseigne('recyclage', 'KA', 'quotidien'),
  enseigne('repair', 'RE', 'quotidien'),
  // Le Comptoir (D645) : objets à prix fixe entre colons. Pas de catalogue : il ouvre en jeu libre.
  enseigne('comptoir', 'CO', 'quotidien'),
  // Agency vend les bâtiments en kit, rien d'autre (D1790).
  enseigne('agency', 'AG', 'industrie'),
  // Celles des bâtiments, dans l'ordre de la colonie.
  enseigne('latter_electronics', 'LE', 'industrie'),
  enseigne('coyotech', 'WE', 'industrie'),
  enseigne('astrocasse', 'KR', 'industrie'),
  enseigne('debarq', 'DQ', 'industrie'),
  enseigne('coop_miniere', 'CM', 'industrie'),
  enseigne('moole', 'MO', 'industrie'),
  enseigne('uzine', 'UZ', 'industrie'),
  enseigne('vissay', 'VI', 'industrie'),
  enseigne('kimonte', 'KI', 'industrie'),
  enseigne('fuzyon', 'FU', 'industrie'),
  enseigne('bricolr', 'BR', 'industrie'),
  enseigne('defense_steel', 'DS', 'industrie'),
  enseigne('open_security', 'OS', 'industrie'),
  enseigne('popotte', 'PO', 'industrie'),
  // Hors catégorie.
  // D945 : les gares des Superviseurs (le cargo qui va chercher un envoi de la bourse de fret). Pas une boutique.
  { ...enseigne('gare', 'GA', 'marchand'), encre: BATIMENTS.gare.couleur, vif: BATIMENTS.gare.couleur },
  // La Chambre de Commerce : les ligues (D584). Elle n'est qu'à la Capitale (D626, D743).
  { ...enseigne('chambre', 'CH', 'marchand'), fond: '#0c1a33', encre: '#f0b429', vif: '#f0b429' },
  // Le Tiki Bar (D642) : cadeaux à un autre colon. Pas de catalogue : il ouvre en jeu libre.
  enseigne('tiki_bar', 'TB', 'promenade'),
];

/** L'illustration d'une enseigne (D739) : le décor de sa page et l'image de sa carte sur la Métropole. */
export const IMAGES_ENSEIGNES: Record<string, string | undefined> = {
  sellr: hSellr,
  // Les acheteurs des autres Métropoles reprennent l'illustration de Sellr (PROVISOIRE : pas d'image à eux).
  orebay: hSellr,
  cashcaillou: hSellr,
  repair: hRepair,
  comptoir: hComptoir,
  coop_miniere: hCoopMiniere,
  agency: hAgency,
  // D1798 : comme Moolé et Popotte, l'image de leur bâtiment.
  uzine: BANNIERES.faconneuse,
  vissay: BANNIERES.assembleuse,
  kimonte: BANNIERES.constructeur,
  fuzyon: BANNIERES.fusionneur,
  debarq: BANNIERES.quai,
  latter_electronics: hLatter,
  recyclage: hRecyclage,
  coyotech: hCoyotech,
  moole: hMoole,
  bricolr: hBricolr,
  popotte: hPopotte,
  open_security: hOpenSecurity,
  defense_steel: hDefenseSteel,
  astrocasse: hAstrocasse,
  total: hTotal,
  [ANNONCES]: hPreums,
  tiki_bar: hTikiBar,
  avis: hAvis,
};

/** D1905 : les mêmes en petit, pour les cartes de la Métropole. */
const VIGNETTES: Record<string, string> = {
  sellr: 'h_sellr',
  orebay: 'h_sellr',
  cashcaillou: 'h_sellr',
  uzine: 'ban_faconneuse',
  vissay: 'ban_assembleuse',
  kimonte: 'ban_constructeur',
  fuzyon: 'ban_fusionneur',
  debarq: 'ban_quai',
  coyotech: 'ban_centrale',
  moole: 'ban_fonderie',
  bricolr: 'ban_atelier',
  popotte: 'ban_cuisine',
};
export function vignetteEnseigne(id: string): string | undefined {
  return IMAGES_ENSEIGNES[id] && vignette(VIGNETTES[id] ?? `h_${id}`, IMAGES_ENSEIGNES[id]);
}

/** L'enseigne d'une compagnie ; Sellr par défaut (une ancienne commande, par exemple). */
export function enseigneDe(compagnie: string): Enseigne {
  return ENSEIGNES.find((e) => e.id === compagnie) ?? ENSEIGNES.find((e) => e.id === 'sellr')!;
}

// --- Identité de chaque marque (maquette V5, D738 ; ville.css `[data-ens]`, ville.js `SIGNE`, `MOT`) --------

/** Couleurs, police et forme d'une marque. `mot` : son nom tel qu'il s'écrit sur son logo (\n : retour à la ligne). */
export type Identite = {
  fond: string;
  encre: string;
  vif: string;
  /** La couleur des titres, prix et traits sur fond sombre. */
  clair: string;
  police: string;
  poids: number;
  /** Taille du nom sur la plaque de sa page (px). */
  taille: number;
  espace: string;
  rayon: number;
  majuscules: boolean;
  italique: boolean;
  mot: string;
};

/** D1788 : la couleur du bâtiment fourni, sur un fond commun. */
const teintes = (id: string) => ({ fond: FOND, encre: couleurDe(id), vif: couleurDe(id), clair: couleurDe(id) });

const ID: Record<string, Identite> = {
  sellr: { ...teintes('sellr'), police: "'Big Shoulders Display', sans-serif", poids: 900, taille: 84, espace: '-0.01em', rayon: 0, majuscules: false, italique: false, mot: 'SELLR' },
  repair: { ...teintes('repair'), police: "'Saira Stencil One', sans-serif", poids: 400, taille: 70, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'Repair' },
  comptoir: { ...teintes('comptoir'), police: "'Fraunces', serif", poids: 700, taille: 60, espace: '-0.02em', rayon: 0, majuscules: false, italique: true, mot: 'Le Comptoir' },
  coop_miniere: { ...teintes('coop_miniere'), police: "'Rubik Mono One', sans-serif", poids: 400, taille: 36, espace: '-0.02em', rayon: 0, majuscules: false, italique: false, mot: 'Coop\nMinière' },
  agency: { ...teintes('agency'), police: "'Syne', sans-serif", poids: 800, taille: 78, espace: '-0.04em', rayon: 14, majuscules: false, italique: false, mot: 'agency.' },
  uzine: { ...teintes('uzine'), police: "'Saira Stencil One', sans-serif", poids: 400, taille: 70, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'Uziné' },
  vissay: { ...teintes('vissay'), police: "'Oxanium', sans-serif", poids: 700, taille: 66, espace: '-0.02em', rayon: 6, majuscules: false, italique: false, mot: 'Vissay' },
  kimonte: { ...teintes('kimonte'), police: "'Syne', sans-serif", poids: 800, taille: 60, espace: '-0.03em', rayon: 4, majuscules: false, italique: false, mot: 'Kimonte' },
  fuzyon: { ...teintes('fuzyon'), police: "'Bungee', sans-serif", poids: 400, taille: 58, espace: '0', rayon: 10, majuscules: false, italique: false, mot: 'Fuzyon' },
  debarq: { ...teintes('debarq'), police: "'Anton', sans-serif", poids: 400, taille: 78, espace: '0.01em', rayon: 0, majuscules: false, italique: false, mot: 'Débarq' },
  latter_electronics: { ...teintes('latter_electronics'), police: "'Space Grotesk', sans-serif", poids: 700, taille: 46, espace: '-0.03em', rayon: 0, majuscules: false, italique: false, mot: 'Latter\nElectronics' },
  recyclage: { ...teintes('recyclage'), police: "'Bricolage Grotesque', sans-serif", poids: 800, taille: 70, espace: '-0.04em', rayon: 10, majuscules: false, italique: false, mot: 'Kasstou' },
  coyotech: { ...teintes('coyotech'), police: "'Bungee', sans-serif", poids: 400, taille: 60, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'WattElse' },
  moole: { ...teintes('moole'), police: "'Rubik Mono One', sans-serif", poids: 400, taille: 56, espace: '-0.02em', rayon: 14, majuscules: false, italique: false, mot: 'Moolé' },
  bricolr: { ...teintes('bricolr'), police: "'Bricolage Grotesque', sans-serif", poids: 800, taille: 76, espace: '-0.04em', rayon: 4, majuscules: false, italique: false, mot: 'Bricolr' },
  popotte: { ...teintes('popotte'), police: "'Fraunces', serif", poids: 700, taille: 74, espace: '-0.02em', rayon: 18, majuscules: false, italique: false, mot: 'Popotte' },
  open_security: { ...teintes('open_security'), police: "'Oxanium', sans-serif", poids: 700, taille: 46, espace: '0', rayon: 6, majuscules: true, italique: false, mot: 'Open\nSecurity' },
  defense_steel: { ...teintes('defense_steel'), police: "'Black Ops One', sans-serif", poids: 400, taille: 48, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'DEFENSE\nSTEEL' },
  astrocasse: { ...teintes('astrocasse'), police: "'Bungee', sans-serif", poids: 400, taille: 64, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'Kaross' },
  total: { ...teintes('total'), police: "'Anton', sans-serif", poids: 400, taille: 88, espace: '0.01em', rayon: 0, majuscules: false, italique: false, mot: 'LEPLEIN' },
  [ANNONCES]: { fond: '#6a2cff', encre: '#f6f1ff', vif: '#b48cff', clair: '#b48cff', police: "'Barlow Condensed', sans-serif", poids: 800, taille: 88, espace: '-0.01em', rayon: 0, majuscules: false, italique: true, mot: 'PREUM’S' },
  tiki_bar: { ...teintes('tiki_bar'), police: "'Pacifico', cursive", poids: 400, taille: 62, espace: '0', rayon: 18, majuscules: false, italique: false, mot: 'Tiki Bar' },
  avis: { fond: '#e9e2d0', encre: '#1a1210', vif: '#c4161c', clair: '#e9e2d0', police: "'Rye', serif", poids: 400, taille: 38, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'AVIS DE\nRECHERCHE' },
  // Les acheteurs des autres Métropoles (PROVISOIRE : pas d'identité dans la maquette, on reprend la forme de Sellr).
  orebay: { ...teintes('orebay'), police: "'Big Shoulders Display', sans-serif", poids: 900, taille: 84, espace: '-0.01em', rayon: 0, majuscules: false, italique: false, mot: 'OREBAY' },
  cashcaillou: { ...teintes('cashcaillou'), police: "'Big Shoulders Display', sans-serif", poids: 900, taille: 70, espace: '-0.01em', rayon: 0, majuscules: false, italique: false, mot: 'CASHCAILLOU' },
};

export function identite(id: string): Identite {
  return ID[id] ?? ID.sellr;
}

/** D1790 : une entreprise s'allume quand la colonie a son bâtiment ; en gris sinon, mais ouverte. Celles de tous les jours
 * et celles qui ne suivent aucun bâtiment sont toujours allumées. */
export function allumee(vue: VueBase, e: Enseigne): boolean {
  return e.batiment === null || e.quartier === 'quotidien' || vue.batiments.some((b) => b.id === e.batiment && b.connecte);
}
/** La marque d'une enseigne éteinte. */
export const ETEINTE = `--b-encre: #8c98a8; --b-vif: #8c98a8; --b-clair: #8c98a8`;

let parObjet: Map<string, IdBatiment> | null = null;
/** D1790 : le bâtiment qui se sert d'un objet, d'après l'entreprise qui le vend ; un kit, le bâtiment qu'il pose. Les
 * générations suivantes, que la ligue Worker fabrique, gardent la marque de la première. */
export function batimentDeObjet(objet: string): IdBatiment | null {
  if (parObjet === null) {
    if (!jeu.catalogue) return null;
    parObjet = new Map();
    for (const a of jeu.catalogue.metropole.article) if (a.achat != null && FOURNIT[a.compagnie] && !parObjet.has(a.objet)) parObjet.set(a.objet, FOURNIT[a.compagnie]);
    for (const b of jeu.catalogue.batiments.batiment) if (b.objet) parObjet.set(b.objet, b.id as IdBatiment);
  }
  return parObjet.get(objet) ?? parObjet.get(objet.replace(/_\d+$/, '_1')) ?? null;
}

/** Les variables CSS d'une marque, à poser sur l'élément qui porte `data-ens`. */
export function varsMarque(id: string): string {
  const m = identite(id);
  return [
    `--b-fond: ${m.fond}`,
    `--b-encre: ${m.encre}`,
    `--b-vif: ${m.vif}`,
    `--b-clair: ${m.clair}`,
    `--b-police: ${m.police}`,
    `--b-poids: ${m.poids}`,
    `--b-h: ${m.taille}px`,
    `--b-espace: ${m.espace}`,
    `--b-rayon: ${m.rayon}px`,
    `--b-casse: ${m.majuscules ? 'uppercase' : 'none'}`,
    `--b-style: ${m.italique ? 'italic' : 'normal'}`,
    // Les prix des cartes : plus petits dans les polices larges (ville.css, 22).
    `--b-prix: ${['coyotech', 'coop_miniere', 'moole', 'avis'].includes(id) ? 18 : 24}px`,
  ].join('; ');
}

/** Sellr, OreBay et CashCaillou : l'entonnoir de la Raffinerie et une pièce. */
const ACHETEUR = `${BATIMENTS.raffinerie.trace} M16.4 17.5a2.6 2.6 0 1 0 5.2 0a2.6 2.6 0 1 0-5.2 0`;

/** Le signe de chaque marque (tracés 24 × 24, un trait commun ; ville.js `SIGNE`). D1788 : une entreprise liée à un
 * bâtiment reprend le symbole de ce bâtiment, avec un détail à elle. */
export const SIGNES_ENSEIGNES: Record<string, string> = {
  sellr: ACHETEUR,
  orebay: ACHETEUR,
  cashcaillou: ACHETEUR,
  repair: 'M12 2.5l8.2 4.75v9.5L12 21.5l-8.2-4.75v-9.5z M8.4 12a3.6 3.6 0 1 0 7.2 0a3.6 3.6 0 1 0-7.2 0',
  comptoir: 'M5 3h14a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z M8 8h8 M8 12h8 M8 16h5',
  coop_miniere: `${BATIMENTS.foreuse.trace} M2 17h5 M17 17h5`,
  agency: 'M4 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0 M12 12h9 M18 12v3 M21 12v2',
  uzine: `${BATIMENTS.faconneuse.trace} M2 22h20`,
  vissay: `${BATIMENTS.assembleuse.trace} M2 22h20`,
  kimonte: `${BATIMENTS.constructeur.trace} M2 22h20`,
  fuzyon: `${BATIMENTS.fusionneur.trace} M2 22h20`,
  debarq: `${BATIMENTS.quai.trace} M2 22h20`,
  latter_electronics: `${BATIMENTS.commandement.trace} M5 3a7 7 0 0 0 0 6 M19 3a7 7 0 0 1 0 6`,
  recyclage: `${BATIMENTS.recycleur.trace} M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0`,
  coyotech: 'M12 1.8a10.2 10.2 0 1 0 0 20.4a10.2 10.2 0 1 0 0-20.4 M13 5.5l-5.4 7.6h4.2l-.6 5.4 5.2-7.4h-4z',
  moole: `${BATIMENTS.fonderie.trace} M3 22h18`,
  bricolr: `${BATIMENTS.chantier.trace} M14 18l2 2 4-5`,
  popotte: `${BATIMENTS.cuisine.trace} M9 23h6`,
  open_security: `${BATIMENTS.caserne.trace} M8 13h8`,
  defense_steel: `${BATIMENTS.perimetre.trace} M8 11l4-3 4 3 M8 15l4-3 4 3`,
  astrocasse: `${BATIMENTS.spatioport.trace} M10.4 9a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0-3.2 0`,
  total: 'M3 9l9-5 9 5v11H3z M12 9.5s3.4 3.6 3.4 5.9a3.4 3.4 0 0 1-6.8 0c0-2.3 3.4-5.9 3.4-5.9z',
  [ANNONCES]: 'M13 2.5L4.5 14h7l-1 7.5L19.5 10h-7z',
  tiki_bar: 'M4 4h16l-8 9z M12 13v7 M8 20.5h8',
  avis: 'M4 12a8 8 0 1 0 16 0a8 8 0 1 0-16 0 M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M12 1.5v4 M12 18.5v4 M1.5 12h4 M18.5 12h4',
  chambre: 'M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M6 12a6 6 0 1 0 12 0a6 6 0 1 0-12 0',
};

/** Pictogrammes de la Métropole V5 (tracés 24 × 24). */
export const PICTOS = {
  horloge: 'M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M12 7v5l3 2',
  camion:
    'M3 13h11V6H3z M14 9h4l3 3v1h-7 M5.2 16.5a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0 M15.2 16.5a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0',
};

/** Signe ou nom ? Une forme ronde (signe) pour ces marques. */
export function signeRond(id: string): boolean {
  return id === 'avis' || id === 'astrocasse' || id === 'tiki_bar';
}

// --- Horaires (D740 à D744) : seul le Tiki Bar a des horaires, de 20 h à 2 h du matin, heure de Paris -------

const HORAIRES: Record<string, { ouvre: number; ferme: number }> = { tiki_bar: { ouvre: 20, ferme: 2 } };

export function horaires(id: string): { ouvre: number; ferme: number } | null {
  return HORAIRES[id] ?? null;
}

// D1128 : l'heure de Paris, été comme hiver (le serveur décide à la même heure).
const PARIS = new Intl.DateTimeFormat('fr-FR', { timeZone: 'Europe/Paris', hour: 'numeric', minute: 'numeric', hourCycle: 'h23' });

/** Minutes avant l'ouverture (heure de Paris, D1128) ; 0 : l'enseigne est ouverte. */
export function ouvreDans(id: string, quand: Date): number {
  const h = HORAIRES[id];
  if (!h) return 0;
  const parties = PARIS.formatToParts(quand);
  const valeur = (type: string) => Number(parties.find((p) => p.type === type)?.value ?? 0);
  const minutes = valeur('hour') * 60 + valeur('minute');
  const ouvre = h.ouvre * 60;
  const ferme = h.ferme * 60;
  const ouverte = ouvre > ferme ? minutes >= ouvre || minutes < ferme : minutes >= ouvre && minutes < ferme;
  if (ouverte) return 0;
  return (ouvre - minutes + 24 * 60) % (24 * 60);
}

/** Une échéance en heure réelle, en compte à rebours (D746, règle 49) : « 52 min », « 1 h 08 », « 1 j 4 h », « 3 jours ». */
export function compteARebours(secondes: number): string {
  const minutes = Math.max(1, Math.ceil(secondes / 60));
  if (minutes < 60) return `${minutes} min`;
  const heures = Math.floor(minutes / 60);
  if (heures < 24) return `${heures} h ${String(minutes % 60).padStart(2, '0')}`;
  const jours = Math.floor(heures / 24);
  const reste = heures % 24;
  if (reste === 0) return `${jours} jour${jours > 1 ? 's' : ''}`;
  return `${jours} j ${reste} h`;
}

// --- Catalogues (D741) ------------------------------------------------------------------------------------

/** Les Métropoles vendent la Gen I ; les Gen II et suivantes sont fabriquées par les Workers (règle de
 * Preda). Filtre PROVISOIRE côté client tant que les données du serveur les gardent. */
export function venduEnMetropole(objet: string, compagnie: string): boolean {
  if (!/\bGen\s(II|III|IV|V|VI)\b/.test(nomObjet(objet))) return true;
  // D2045 : une Gen II que personne ne propose au Comptoir de la planète.
  const secours = jeu.catalogue?.metropole.article.some((a) => a.secours && a.objet === objet && a.compagnie === compagnie) ?? false;
  return secours && !(jeu.vue?.etat.au_comptoir ?? []).includes(objet);
}

/** L'image d'un objet sur une page d'enseigne : les illustrations sci-fi d'abord (D746). */
export function illustrationVitrine(objet: string): string | undefined {
  if (objet === 'charbon') return sCharbon;
  if (objet.startsWith('radar_perimetre_')) return sRadar;
  const tourelle = /^tourelle_([a-z]+)_/.exec(objet);
  if (tourelle) {
    const famille: Record<string, string> = { normale: sMitrailleuse, percante: sLaser, siege: sObus, magique: sUv };
    if (famille[tourelle[1]]) return famille[tourelle[1]];
  }
  return photoObjet(objet);
}

/** « d'Agency », « de Sellr » (élision devant une voyelle, D738). */
export function deMarque(nom: string): string {
  return /^[aeiouyhâàéèêîôû]/i.test(nom) ? `d’${nom}` : `de ${nom}`;
}
