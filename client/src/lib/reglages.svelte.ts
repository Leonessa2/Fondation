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

export const reglages = $state<{ texte: number }>({ texte: lire() });

export function choisirTaille(pct: number): void {
  reglages.texte = pct;
  try {
    localStorage.setItem(CLE_TEXTE, String(pct));
  } catch {
    // Stockage refusé : le choix vaut pour la session.
  }
}
