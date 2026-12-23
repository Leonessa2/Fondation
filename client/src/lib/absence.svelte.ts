// D1429, D1432 : « Pendant ton absence » : ce que le journal du moteur a noté depuis la dernière fois que le joueur
// regardait sa base sur cet appareil.

import type { VueBase } from '../types/VueBase';
import textes from '../textes/fr.json';
import { remplir } from './format';
import { lire, type Ligne } from './journal';

/** Moins longtemps que ça, le joueur n'est pas parti (secondes). */
const ABSENCE_MIN_S = 600;

/** D1538 : ce qu'il y avait dans la base la dernière fois que le joueur la regardait. */
type Photo = { tx: number; entrepot: { [cle in string]?: number } };
/** Ce qui a changé sans lui : un objet, ou les TX (`objet` nul). Figé à son retour : ce qu'il fait ensuite n'y compte pas. */
export type Ecart = { objet: string | null; n: number };

export const absence = $state<{ depuis: number | null; ecarts: Ecart[] }>({ depuis: null, ecarts: [] });
/** D1546 : l'imprévu du jour, tel qu'il attendait à l'arrivée du joueur. Un autre jour qui commence pendant qu'il joue n'en
 *  fait pas surgir un : il vient à la reconnexion. */
export const retour = $state<{ imprevu: string | null }>({ imprevu: null });
let cle = '';
let vuLe = 0;
let photo: Photo | null = null;
let derniere: VueBase | null = null;

/** Chaque chose de la base, l'Entrepôt et les stocks des bâtiments (« foreuse:roche_brute ») ensemble. */
function parObjet(entrepot: { [cle in string]?: number }): Map<string, number> {
  const total = new Map<string, number>();
  for (const [cle, n] of Object.entries(entrepot)) {
    const objet = cle.slice(cle.indexOf(':') + 1);
    total.set(objet, (total.get(objet) ?? 0) + (n ?? 0));
  }
  return total;
}

const clePhoto = (): string => `${cle}.photo`;

function comparer(avant: Photo, vue: VueBase): Ecart[] {
  const [hier, la] = [parObjet(avant.entrepot), parObjet(vue.etat.entrepot)];
  const ecarts: Ecart[] = [...new Set([...hier.keys(), ...la.keys()])]
    .map((objet) => ({ objet, n: (la.get(objet) ?? 0) - (hier.get(objet) ?? 0) }))
    .filter((e) => Math.abs(e.n) >= 1)
    .sort((a, b) => b.n - a.n);
  const tx = vue.etat.tx - avant.tx;
  return [
    ...(Math.abs(tx) >= 1 ? [{ objet: null, n: tx }] : []),
    ...ecarts.filter((e) => e.n > 0).slice(0, 5),
    ...ecarts.filter((e) => e.n < 0).slice(-3).reverse(),
  ];
}

function noter(vue: VueBase): void {
  vuLe = vue.maintenant;
  photo = { tx: vue.etat.tx, entrepot: vue.etat.entrepot };
  try {
    localStorage.setItem(cle, String(vuLe));
    localStorage.setItem(clePhoto(), JSON.stringify(photo));
  } catch {
    // Stockage refusé : rien à retenir.
  }
}

/** À chaque battement, page visible : le joueur est là. Un trou de plus de dix minutes est une absence. */
export function suivrePresence(nom: string, vue: VueBase): void {
  const maintenant = vue.maintenant;
  // Il s'en va : la photo est celle de cette seconde, ses derniers gestes compris.
  if (derniere === null) document.addEventListener('visibilitychange', () => document.hidden && derniere && noter(derniere));
  derniere = vue;
  const laSienne = `fondation.vu.${nom}`;
  if (cle !== laSienne) {
    cle = laSienne;
    retour.imprevu = vue.incident?.id ?? null;
    try {
      vuLe = Number(localStorage.getItem(cle) ?? 0);
      photo = JSON.parse(localStorage.getItem(clePhoto()) ?? 'null') as Photo | null;
    } catch {
      vuLe = 0;
      photo = null;
    }
  }
  if (vuLe > 0 && maintenant - vuLe >= ABSENCE_MIN_S) {
    absence.depuis = vuLe;
    retour.imprevu = vue.incident?.id ?? null;
    absence.ecarts = photo ? comparer(photo, vue) : [];
  }
  if (maintenant - vuLe >= 15 || maintenant < vuLe) noter(vue);
}

/** Les événements de l'absence, les alertes d'abord, puis du plus récent au plus ancien. */
export function pendantLAbsence(vue: VueBase): Ligne[] {
  const depuis = absence.depuis;
  if (depuis === null) return [];
  return (vue.etat.journal ?? [])
    .filter((m) => m.instant > depuis)
    .flatMap((m) => {
      // D1543 : un stockage annoncé « à 90 % » cette nuit est plein ce matin, ou déjà vidé.
      if (m.quoi.type !== 'stockage_presque_plein') return [lire(vue, m)];
      const id = m.quoi.batiment;
      const s = vue.batiments.find((b) => b.id === id)?.stockage;
      const c = s?.sortie ?? s;
      const part = c && c.capacite_kg > 0 ? c.poids_kg / c.capacite_kg : 0;
      if (part < 0.9) return [];
      const ligne = lire(vue, m);
      return [part < 0.995 ? ligne : { ...ligne, texte: remplir(textes.jeu.journal.stockage_plein, { nom: textes.jeu.batiments[id].nom }) }];
    })
    .sort((a, b) => Number(b.ton === 'alerte') - Number(a.ton === 'alerte') || b.instant - a.instant);
}

export function absenceLue(): void {
  absence.depuis = null;
  absence.ecarts = [];
}
