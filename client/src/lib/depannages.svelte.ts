// D1814 : le dépannage. Un Logistic voit les flottes de sa planète qui l'appellent, sur la carte, dans les conseils de
// l'Aide de camp, et sous sa flotte quand elle est à côté.

import textes from '../textes/fr.json';
import type { AppelDepannage } from '../types/AppelDepannage';
import type { BesoinsDepannage } from '../types/BesoinsDepannage';
import { api } from './api';
import { agir, demander, jeu } from './base.svelte';
import { monnaie } from './monnaie.svelte';
import { nombre, poids, remplir } from './format';
import { nomVille } from './villes';
import type { VueBase } from '../types/VueBase';

export const appels = $state<{ liste: AppelDepannage[] }>({ liste: [] });

/** D1860 : un appel ; `convoi` : celui d'un convoi de l'État en panne. */
export type Appel = AppelDepannage & { convoi?: number };

/** Les appels qu'un Logistic voit : les flottes de ses voisins, puis les convois de l'État en panne. */
export const appelsDe = (vue: VueBase): Appel[] => [
  ...appels.liste,
  ...vue.convois.map((c) => ({ base: `convoi:${c.de}:${c.vers}`, flotte: c.id, point: c.point, vehicules: c.vehicules, besoins: c.besoins, convoi: c.id })),
];

/** Le nom de qui appelle : une base, ou « Port-Sélène → Val-Nadir » pour un convoi. */
export function nomAppel(base: string): string {
  const [sorte, de, vers] = base.split(':');
  return sorte === 'convoi' && de && vers ? remplir(t.convoi, { de: nomVille(de), vers: nomVille(vers) }) : base;
}

const parPlaque = (): number => jeu.catalogue!.metiers.logistic.depannage.points_par_plaque;

const PERIODE_MS = 30_000;
const t = textes.jeu.depannage;

const lire = () => {
  if (document.hidden) return;
  api
    .depannages()
    .then((r) => (appels.liste = r.appels))
    .catch(() => {});
};

/** Lit les appels tant que le jeu est ouvert et visible. Rend de quoi arrêter. */
export function suivreAppels(): () => void {
  lire();
  const minuteur = setInterval(lire, PERIODE_MS);
  document.addEventListener('visibilitychange', lire);
  return () => {
    clearInterval(minuteur);
    document.removeEventListener('visibilitychange', lire);
    appels.liste = [];
  };
}

/** Le repère d'un appel sur la carte. */
export const cleAppel = (a: AppelDepannage): string => `appel:${a.base}:${a.flotte}`;

/** « 240 points d'état, 800 kg de carburant, 150 kg de munitions ». */
export function direBesoins(b: BesoinsDepannage): string {
  const munitions = Object.values(b.munitions).reduce((s: number, q) => s + (q ?? 0), 0);
  return [
    b.points >= 1 ? remplir(t.points, { n: nombre(b.points) }) : '',
    b.carburant >= 1 ? remplir(t.carburant, { kg: poids(b.carburant) }) : '',
    munitions >= 1 ? remplir(t.munitions, { kg: poids(munitions) }) : '',
  ]
    .filter(Boolean)
    .join(', ');
}

/** Ce qu'il faut charger : un convoi se dit en plaques, une flotte en points d'état. */
export const direAppel = (a: Appel): string =>
  a.convoi === undefined ? direBesoins(a.besoins) : remplir(t.charge, { n: nombre(Math.ceil(a.besoins.points / parPlaque())), kg: poids(a.besoins.carburant) });

/** La soute porte de quoi aider : une plaque, du carburant ou les bonnes munitions ; tout ce qu'il faut pour un convoi. */
export function peutAider(soute: Partial<Record<string, number>>, a: Appel): boolean {
  const b = a.besoins;
  if (a.convoi !== undefined) return (soute.plaque ?? 0) >= Math.ceil(b.points / parPlaque()) && (soute.carburant ?? 0) >= b.carburant;
  return (b.points >= 1 && (soute.plaque ?? 0) >= 1) || (b.carburant >= 1 && (soute.carburant ?? 0) >= 1) || Object.keys(b.munitions).some((m) => (soute[m] ?? 0) >= 1);
}

export async function depanner(flotte: number, a: Appel): Promise<boolean> {
  if (a.convoi !== undefined) return agir({ type: 'depanner_convoi', flotte, convoi: a.convoi }, t.convoi_fait);
  let recu = 0;
  const fait = await demander(
    async () => {
      const r = await api.depanner({ flotte, base: a.base, cible: a.flotte });
      recu = r.fait.tx;
      return r.base;
    },
    remplir(t.fait, { base: a.base }),
  );
  if (fait && recu > 0) lire();
  return fait;
}

export const prixAu = (b: BesoinsDepannage): string => `${nombre(b.tx)} ${monnaie.sigle}`;
