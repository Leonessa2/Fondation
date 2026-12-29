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

/** D1757 (Preda, 24/12) : les animations de la carte Planète, que le joueur peut couper. Propre à l'appareil, comme la qualité. */
const CLE_ANIMATIONS = 'fondation.carte.animations';
function lireAnimations(): boolean {
  try {
    return localStorage.getItem(CLE_ANIMATIONS) !== '0';
  } catch {
    return true;
  }
}

export const reglages = $state<{ texte: number; vibrations: boolean; animations: boolean; }>({
  texte: lire(),
  vibrations: lireVibrations(),
  animations: lireAnimations(),
});

export function reglerAnimations(oui: boolean): void {
  reglages.animations = oui;
  try {
    localStorage.setItem(CLE_ANIMATIONS, oui ? '1' : '0');
  } catch {
    // Stockage refusé : le choix vaut pour la session.
  }
}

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
