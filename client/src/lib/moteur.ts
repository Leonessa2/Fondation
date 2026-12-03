// Le moteur de règles (Rust compilé en WebAssembly) : les mêmes calculs que le serveur.
// Il n'est téléchargé que par les écrans de jeu.

import type { Bilan } from '../types/Bilan';
import type { Donnees } from '../types/Donnees';
import type { EtatBase } from '../types/EtatBase';
import type { VueBase } from '../types/VueBase';

export interface Moteur {
  version: string;
  /** Tous les chiffres du jeu (donnees/*.toml). */
  catalogue: Donnees;
  /** La vue complète de la base à l'instant donné (secondes), calculée par les vraies règles. */
  vue(etatJson: string, maintenant: number): VueBase | null;
  /** Le bilan d'un état tel quel : pour les aperçus (« si je règle la charge à 70 %… »). */
  bilan(etat: EtatBase): Bilan | null;
}

let chargement: Promise<Moteur> | null = null;

function lire<T>(texte: string): T | null {
  return texte === '' ? null : (JSON.parse(texte) as T);
}

export function chargerMoteur(): Promise<Moteur> {
  chargement ??= import('../moteur-wasm/moteur_wasm.js').then(async (module) => {
    await module.default();
    const catalogue = lire<Donnees>(module.catalogue());
    if (catalogue === null) throw new Error('catalogue du moteur illisible');
    return {
      version: module.version_moteur(),
      catalogue,
      vue: (etatJson, maintenant) => lire<VueBase>(module.vue_base(etatJson, maintenant)),
      bilan: (etat) => lire<Bilan>(module.bilan_base(JSON.stringify(etat))),
    };
  });
  return chargement;
}
