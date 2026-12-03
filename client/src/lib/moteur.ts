// Le moteur de règles (Rust compilé en WebAssembly) : les mêmes calculs que le serveur.
// Il n'est téléchargé que par les écrans qui en ont besoin.

export interface Moteur {
  version: string;
  /** Coût en TX de l'amélioration vers le niveau visé (B × 1,18^(n−1)) ; -1 si invalide. */
  coutAmelioration(baseTx: number, niveauVise: number): number;
  /** Recharge en secondes après l'amélioration vers le niveau visé ; -1 si invalide. */
  rechargeSecondes(niveauVise: number, multiplicateur: number): number;
}

let chargement: Promise<Moteur> | null = null;

export function chargerMoteur(): Promise<Moteur> {
  chargement ??= import('../moteur-wasm/moteur_wasm.js').then(async (module) => {
    await module.default();
    return {
      version: module.version_moteur(),
      coutAmelioration: module.cout_amelioration,
      rechargeSecondes: module.recharge_secondes,
    };
  });
  return chargement;
}

/** « 17 min », « 1 h 14 », « 24 h » … */
export function duree(secondes: number): string {
  if (secondes < 60) return `${Math.round(secondes)} s`;
  const minutes = Math.round(secondes / 60);
  if (minutes < 60) return `${minutes} min`;
  const heures = Math.floor(minutes / 60);
  const reste = minutes % 60;
  return reste === 0 ? `${heures} h` : `${heures} h ${String(reste).padStart(2, '0')}`;
}

export function nombre(valeur: number): string {
  return new Intl.NumberFormat('fr-FR').format(valeur);
}
