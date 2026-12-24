// Les enseignes des compagnies (maquettes Metropole et Compagnie) : sigle et couleurs ; depuis la maquette
// V5 (D738 à D751), une identité par enseigne : signe dessiné, nom dans sa police, couleurs, forme, illustration.

import { BANNIERES, photoObjet } from './images';
import { nomObjet } from './base.svelte';
import { vignette } from './vignettes';
import hAgency from '../images/h_agency.webp';
// D1176 (Q-K225 : « carte blanche pour son apparence ») : le vieux hangar, déjà dans le jeu (bannière de l'Entrepôt).
import hBazar from '../images/ban_entrepot.webp';
import hAstrocasse from '../images/h_astrocasse.webp';
import hAvis from '../images/h_avis.webp';
import hComptoir from '../images/h_comptoir.webp';
import hCoopMiniere from '../images/h_coop_miniere.webp';
import hCoyotech from '../images/h_coyotech.webp';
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

/** Les quartiers d'une Métropole (D73, maquette v4 D577), chacun avec sa couleur et son image provisoire. */
export const QUARTIERS: { id: string; couleur: string; image: string | undefined }[] = [
  { id: 'marchand', couleur: '#43d1ff', image: BANNIERES.quai },
  { id: 'industrie', couleur: '#f0b429', image: BANNIERES.fonderie },
  { id: 'promenade', couleur: '#b48cff', image: BANNIERES.spatioport },
];

/** Fond de l'enseigne, encre, couleur vive. */
export type Enseigne = { id: string; sigle: string; fond: string; encre: string; vif: string; quartier: string };

/** Les annonces de missions (D541) ; D984 : Preum's est à la Capitale, ses couleurs restent ici. */
export const ANNONCES = 'preums';

export const ENSEIGNES: Enseigne[] = [
  { id: 'repair', sigle: 'RE', fond: '#ff7a2f', encre: '#0b0b0b', vif: '#ff7a2f', quartier: 'marchand' },
  { id: 'sellr', sigle: 'SE', fond: '#ffc414', encre: '#0b0b0b', vif: '#ffc414', quartier: 'marchand' },
  { id: 'orebay', sigle: 'OB', fond: '#2f6bff', encre: '#f4f8ff', vif: '#6f9dff', quartier: 'marchand' },
  { id: 'cashcaillou', sigle: 'CC', fond: '#1f8f4d', encre: '#f1ffe0', vif: '#4fd68a', quartier: 'marchand' },
  { id: 'coop_miniere', sigle: 'CM', fond: '#0a0d07', encre: '#c8ff00', vif: '#c8ff00', quartier: 'industrie' },
  { id: 'agency', sigle: 'AG', fond: '#1d1b22', encre: '#ff4f8b', vif: '#ff4f8b', quartier: 'industrie' },
  // D1145 : le Bazar, fourre-tout provisoire (équipements de la Centrale, outils, modules, partis d'Agency). D1176
  // (Preda, 17/12, Q-K225 : « le Bazar ne sert qu'au développement… il ne restera pas dans la version finale »).
  { id: 'bazar', sigle: 'BZ', fond: '#2a2216', encre: '#ffd27a', vif: '#ffb547', quartier: 'industrie' },
  { id: 'latter_electronics', sigle: 'LE', fond: '#d4ff2a', encre: '#0b0d05', vif: '#d4ff2a', quartier: 'industrie' },
  // Le Centre de recyclage (D646) : rachat d'occasion et revente. Pas de catalogue : il ouvre en jeu libre.
  { id: 'recyclage', sigle: 'RC', fond: '#13201a', encre: '#b8f5c8', vif: '#5fe08a', quartier: 'industrie' },
  // CoyoTech (D648 ; D1418 : plus de drones) : équipements de véhicule. Violet « classifié » (D72).
  { id: 'coyotech', sigle: 'CT', fond: '#170d2b', encre: '#c9a6ff', vif: '#a66bff', quartier: 'industrie' },
  // Open Security (D647) : contrats de défense temporaire. Cyan sur marine (D72). Pas de catalogue.
  { id: 'open_security', sigle: 'OS', fond: '#0a1a33', encre: '#5fe6ff', vif: '#5fe6ff', quartier: 'industrie' },
  // Defense Steel (D643) : les lasers du Périmètre. Orange militaire (D72).
  { id: 'defense_steel', sigle: 'DS', fond: '#1c1d16', encre: '#ff8a1f', vif: '#ff8a1f', quartier: 'industrie' },
  { id: 'astrocasse', sigle: 'AC', fond: '#0e2a3d', encre: '#9ef0ff', vif: '#5fd8ff', quartier: 'industrie' },
  { id: 'total', sigle: 'LP', fond: '#e3221b', encre: '#0a0a0a', vif: '#ff5a52', quartier: 'marchand' },
  // Le Comptoir (D645) : objets à prix fixe entre colons. Pas de catalogue : il ouvre en jeu libre.
  { id: 'comptoir', sigle: 'CO', fond: '#0b1a2b', encre: '#e8f3ff', vif: '#43d1ff', quartier: 'marchand' },
  // D945 : les gares des Superviseurs (le cargo qui va chercher un envoi de la bourse de fret). Pas une boutique.
  { id: 'gare', sigle: 'GA', fond: '#0a2422', encre: '#7fe8dc', vif: '#3fd6c6', quartier: 'marchand' },
  // La Chambre de Commerce : les ligues (D584). Elle n'est qu'à la Capitale (D626, D743).
  { id: 'chambre', sigle: 'CH', fond: '#0c1a33', encre: '#f0b429', vif: '#f0b429', quartier: 'marchand' },
  // Le Tiki Bar (D642) : cadeaux à un autre colon. Pas de catalogue : il ouvre en jeu libre.
  { id: 'tiki_bar', sigle: 'TB', fond: '#2b0f1e', encre: '#ffb03d', vif: '#ff7a59', quartier: 'promenade' },
];

/** L'illustration d'une enseigne (D739) : le décor de sa page et l'image de sa carte sur la Métropole. */
/** D1176 : les enseignes provisoires, outils de développement : leur page le dit. */
export const ENSEIGNES_PROVISOIRES = ['bazar'];

export const IMAGES_ENSEIGNES: Record<string, string | undefined> = {
  sellr: hSellr,
  // Les acheteurs des autres Métropoles reprennent l'illustration de Sellr (PROVISOIRE : pas d'image à eux).
  orebay: hSellr,
  cashcaillou: hSellr,
  repair: hRepair,
  comptoir: hComptoir,
  coop_miniere: hCoopMiniere,
  agency: hAgency,
  // D1145, D1176 : le Bazar a son décor à lui (il ne restera pas dans la version finale).
  bazar: hBazar,
  latter_electronics: hLatter,
  recyclage: hRecyclage,
  coyotech: hCoyotech,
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
  bazar: 'ban_entrepot',
};
export function vignetteEnseigne(id: string): string | undefined {
  return IMAGES_ENSEIGNES[id] && vignette(VIGNETTES[id] ?? `h_${id}`, IMAGES_ENSEIGNES[id]);
}

/** L'enseigne d'une compagnie ; Sellr par défaut (une ancienne commande, par exemple). */
export function enseigneDe(compagnie: string): Enseigne {
  return ENSEIGNES.find((e) => e.id === compagnie) ?? ENSEIGNES[1];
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

const ID: Record<string, Identite> = {
  sellr: { fond: '#ffc414', encre: '#0b0b0b', vif: '#ffc414', clair: '#ffc414', police: "'Big Shoulders Display', sans-serif", poids: 900, taille: 84, espace: '-0.01em', rayon: 0, majuscules: false, italique: false, mot: 'SELLR' },
  repair: { fond: '#121110', encre: '#ff7a2f', vif: '#ff7a2f', clair: '#ff7a2f', police: "'Saira Stencil One', sans-serif", poids: 400, taille: 70, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'Repair' },
  comptoir: { fond: '#f2efe6', encre: '#0b1a2b', vif: '#43d1ff', clair: '#43d1ff', police: "'Fraunces', serif", poids: 700, taille: 60, espace: '-0.02em', rayon: 0, majuscules: false, italique: true, mot: 'Le Comptoir' },
  coop_miniere: { fond: '#0a0d07', encre: '#c8ff00', vif: '#c8ff00', clair: '#c8ff00', police: "'Rubik Mono One', sans-serif", poids: 400, taille: 36, espace: '-0.02em', rayon: 0, majuscules: false, italique: false, mot: 'Coop\nMinière' },
  agency: { fond: '#1d1b22', encre: '#ff4f8b', vif: '#ff4f8b', clair: '#ff4f8b', police: "'Syne', sans-serif", poids: 800, taille: 78, espace: '-0.04em', rayon: 14, majuscules: false, italique: false, mot: 'agency.' },
  bazar: { fond: '#2a2216', encre: '#ffd27a', vif: '#ffb547', clair: '#ffb547', police: "'Bricolage Grotesque', sans-serif", poids: 800, taille: 64, espace: '-0.02em', rayon: 4, majuscules: false, italique: false, mot: 'Le Bazar' },
  latter_electronics: { fond: '#d4ff2a', encre: '#0b0d05', vif: '#d4ff2a', clair: '#d4ff2a', police: "'Space Grotesk', sans-serif", poids: 700, taille: 46, espace: '-0.03em', rayon: 0, majuscules: false, italique: false, mot: 'Latter\nElectronics' },
  recyclage: { fond: '#13201a', encre: '#b8f5c8', vif: '#5fe08a', clair: '#5fe08a', police: "'Bricolage Grotesque', sans-serif", poids: 800, taille: 46, espace: '-0.03em', rayon: 10, majuscules: false, italique: false, mot: 'Centre de\nRecyclage' },
  coyotech: { fond: '#170d2b', encre: '#c9a6ff', vif: '#a66bff', clair: '#c9a6ff', police: "'Special Elite', monospace", poids: 400, taille: 62, espace: '0.04em', rayon: 0, majuscules: false, italique: false, mot: 'COYOTECH' },
  open_security: { fond: '#0a1a33', encre: '#5fe6ff', vif: '#5fe6ff', clair: '#5fe6ff', police: "'Oxanium', sans-serif", poids: 700, taille: 46, espace: '0', rayon: 6, majuscules: true, italique: false, mot: 'Open\nSecurity' },
  defense_steel: { fond: '#1c1d16', encre: '#ff8a1f', vif: '#ff8a1f', clair: '#ff8a1f', police: "'Black Ops One', sans-serif", poids: 400, taille: 48, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'DEFENSE\nSTEEL' },
  astrocasse: { fond: '#0e2a3d', encre: '#9ef0ff', vif: '#5fd8ff', clair: '#5fd8ff', police: "'Bungee', sans-serif", poids: 400, taille: 52, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'AstroCasse' },
  total: { fond: '#e3221b', encre: '#0a0a0a', vif: '#ff5a52', clair: '#ff5a52', police: "'Anton', sans-serif", poids: 400, taille: 88, espace: '0.01em', rayon: 0, majuscules: false, italique: false, mot: 'LEPLEIN' },
  [ANNONCES]: { fond: '#6a2cff', encre: '#f6f1ff', vif: '#b48cff', clair: '#b48cff', police: "'Barlow Condensed', sans-serif", poids: 800, taille: 88, espace: '-0.01em', rayon: 0, majuscules: false, italique: true, mot: 'PREUM’S' },
  tiki_bar: { fond: '#2b0f1e', encre: '#ffb03d', vif: '#ff7a59', clair: '#ffb03d', police: "'Pacifico', cursive", poids: 400, taille: 62, espace: '0', rayon: 18, majuscules: false, italique: false, mot: 'Tiki Bar' },
  avis: { fond: '#e9e2d0', encre: '#1a1210', vif: '#c4161c', clair: '#e9e2d0', police: "'Rye', serif", poids: 400, taille: 38, espace: '0', rayon: 0, majuscules: false, italique: false, mot: 'AVIS DE\nRECHERCHE' },
  // Les acheteurs des autres Métropoles (PROVISOIRE : pas d'identité dans la maquette, on reprend la forme de Sellr).
  orebay: { fond: '#2f6bff', encre: '#f4f8ff', vif: '#6f9dff', clair: '#6f9dff', police: "'Big Shoulders Display', sans-serif", poids: 900, taille: 84, espace: '-0.01em', rayon: 0, majuscules: false, italique: false, mot: 'OREBAY' },
  cashcaillou: { fond: '#1f8f4d', encre: '#f1ffe0', vif: '#4fd68a', clair: '#4fd68a', police: "'Big Shoulders Display', sans-serif", poids: 900, taille: 70, espace: '-0.01em', rayon: 0, majuscules: false, italique: false, mot: 'CASHCAILLOU' },
};

export function identite(id: string): Identite {
  return ID[id] ?? ID.sellr;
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
    `--b-prix: ${['coyotech', 'coop_miniere', 'avis'].includes(id) ? 18 : 24}px`,
  ].join('; ');
}

/** Le signe de chaque marque (tracés 24 × 24, un trait commun ; ville.js `SIGNE`). */
export const SIGNES_ENSEIGNES: Record<string, string> = {
  sellr: 'M3 12V4h8l10 10-7 7z M5.9 8a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0-3.2 0',
  orebay: 'M3 12V4h8l10 10-7 7z M5.9 8a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0-3.2 0',
  cashcaillou: 'M3 12V4h8l10 10-7 7z M5.9 8a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0-3.2 0',
  repair: 'M12 2.5l8.2 4.75v9.5L12 21.5l-8.2-4.75v-9.5z M8.4 12a3.6 3.6 0 1 0 7.2 0a3.6 3.6 0 1 0-7.2 0',
  comptoir: 'M5 3h14a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z M8 8h8 M8 12h8 M8 16h5',
  coop_miniere: 'M3 9c5-5 13-5 18 0 M12 6v15',
  agency: 'M4 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0 M12 12h9 M18 12v3 M21 12v2',
  bazar: 'M3 8l9-5 9 5v10l-9 5-9-5z M3 8l9 5 9-5 M12 13v10',
  latter_electronics:
    'M8 7h8a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1z M10 3v4 M14 3v4 M10 17v4 M14 17v4 M3 10h4 M3 14h4 M17 10h4 M17 14h4',
  recyclage: 'M5 13a7 7 0 0 1 12.2-5.6 M19 11a7 7 0 0 1-12.2 5.6 M17.5 3.5v4h-4 M6.5 20.5v-4h4',
  coyotech: 'M2 12s3.6-6.5 10-6.5S22 12 22 12s-3.6 6.5-10 6.5S2 12 2 12z M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
  open_security: 'M12 2.5l8 3v6c0 4.8-3.4 8.6-8 10-4.6-1.4-8-5.2-8-10v-6z M8.5 12l2.4 2.4 4.6-4.8',
  defense_steel: 'M4 13l8-6 8 6 M4 19l8-6 8 6',
  astrocasse: 'M12 2.5l6.5 17-6.5-3.8-6.5 3.8z M12 9v6.5',
  total: 'M12 2.5s7 7.6 7 12.5a7 7 0 0 1-14 0c0-4.9 7-12.5 7-12.5z',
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

/** Les Métropoles ne vendent que la Gen I ; les Gen II et suivantes sont fabriquées par les Workers (règle de
 * Preda). Filtre PROVISOIRE côté client tant que les données du serveur les gardent. */
export function venduEnMetropole(objet: string, compagnie: string): boolean {
  if (/\bGen\s(II|III|IV|V|VI)\b/.test(nomObjet(objet))) return false;
  return true;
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
