// D1432 : les réglages de confort du joueur, gardés sur cet appareil.

const CLE_TEXTE = 'fondation.texte';
export const TAILLES = [100, 110, 120] as const;

function lire(): number {
  try {
    const n = Number(localStorage.getItem(CLE_TEXTE));
    return (TAILLES as readonly number[]).includes(n) ? n : 100;
  } catch {
    return 100;
  }
}

/** D1464 : les vibrations du téléphone, allumées tant que le joueur ne les coupe pas. */
const CLE_VIBRATIONS = 'fondation.vibrations';
function lireVibrations(): boolean {
  try {
    return localStorage.getItem(CLE_VIBRATIONS) !== '0';
  } catch {
    return true;
  }
}

export const reglages = $state<{ texte: number; vibrations: boolean }>({ texte: lire(), vibrations: lireVibrations() });

export function reglerVibrations(oui: boolean): void {
  reglages.vibrations = oui;
  try {
    localStorage.setItem(CLE_VIBRATIONS, oui ? '1' : '0');
  } catch {
    // Stockage refusé : le choix vaut pour la session.
  }
}

export function choisirTaille(pct: number): void {
  reglages.texte = pct;
  try {
    localStorage.setItem(CLE_TEXTE, String(pct));
  } catch {
    // Stockage refusé : le choix vaut pour la session.
  }
}

/** D1503 : la base en 3D derrière l'avant-poste, sur PC. Éteinte d'elle-même sur un appareil qui peine ; le joueur peut la
 *  couper. */
const CLE_VIVANTE = 'fondation.base-vivante';
function lireVivante(): boolean {
  try {
    return localStorage.getItem(CLE_VIVANTE) !== '0';
  } catch {
    return true;
  }
}
/** Un appareil où la scène n'a pas pu tourner garde l'image une journée, sans recharger la 3D à chaque page. */
const CLE_LENTE = 'fondation.base-vivante.lente';
const JOUR_MS = 86_400_000;
function lireLente(): boolean {
  try {
    return Date.now() - Number(localStorage.getItem(CLE_LENTE) ?? 0) < JOUR_MS;
  } catch {
    return false;
  }
}
export const baseVivante = $state<{ active: boolean; lente: boolean }>({ active: lireVivante(), lente: lireLente() });
export function baseVivanteLente(): void {
  baseVivante.lente = true;
  try {
    localStorage.setItem(CLE_LENTE, String(Date.now()));
  } catch {
    // Stockage refusé : vaut pour la session.
  }
}
export function reglerBaseVivante(oui: boolean): void {
  baseVivante.active = oui;
  baseVivante.lente = false;
  try {
    localStorage.setItem(CLE_VIVANTE, oui ? '1' : '0');
    localStorage.removeItem(CLE_LENTE);
  } catch {
    // Stockage refusé : le choix vaut pour la session.
  }
}
