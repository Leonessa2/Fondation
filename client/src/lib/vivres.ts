// D1460 : les rations des garnisons de l'État. On compte en rations simples : un plat de la Cuisine en vaut autant de fois
// qu'il fait marcher plus loin (comme `moteur::vivres`).
import { jeu } from './base.svelte';
import { bastions } from './front';

type Stock = { [objet: string]: number | undefined };

/** Les rations simples de ce stock. */
export function rationsDe(stock: Stock): number {
  const r = jeu.catalogue!.flottes.unites.repas;
  return [{ objet: r.objet, km: r.km }, ...r.plats].reduce((s, p) => s + (Math.floor(stock[p.objet] ?? 0) * p.km) / r.km, 0);
}

/** Ce que le stock couvre d'un besoin de la Capitale : pour des rations, les plats comptent. */
export function enStock(stock: Stock, objet: string): number {
  return objet === jeu.catalogue!.flottes.unites.repas.objet ? rationsDe(stock) : (stock[objet] ?? 0);
}

/** Où est la garnison de cette structure (`bastion:3`, `metropole:x`, `capitale`). */
export function lieuGarnison(id: string): [number, number] | null {
  const carte = jeu.catalogue!.carte;
  if (id === 'capitale') return carte.capitale as [number, number];
  const [genre, reste] = id.split(':');
  if (genre === 'bastion') return (bastions()[Number(reste)]?.point as [number, number] | undefined) ?? null;
  return (carte.villes[reste] as [number, number] | undefined) ?? null;
}
