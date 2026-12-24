// D1903 : le fichier du moteur de règles, téléchargé dès qu'on sait qu'il servira (depart.ts), avant même la page du jeu.
import adresse from '../moteur-wasm/moteur_wasm_bg.wasm?url';

let demande: Promise<Response> | null = null;

export function telechargerMoteur(): void {
  demande ??= fetch(adresse, { credentials: 'same-origin' });
  demande.catch(() => (demande = null));
}

/** Le fichier demandé d'avance, ou demandé maintenant ; il ne se lit qu'une fois. */
export function fichierMoteur(): Promise<Response> {
  telechargerMoteur();
  const reponse = demande!;
  demande = null;
  return reponse;
}
