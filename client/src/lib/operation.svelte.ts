// D1829 : l'opération de la semaine, commune aux ligues. Le serveur la tient (`GET /api/operation`) ; le jeu la relit chaque
// minute. Ici, son nom, ce que valent ses gestes, et le chemin vers sa cible.

import textes from '../textes/fr.json';
import type { PageOperation } from '../types/PageOperation';
import type { VueBase } from '../types/VueBase';
import type { VueOperation } from '../types/VueOperation';
import { api } from './api';
import { jeu } from './base.svelte';
import { CHEMIN_PLANETE, cheminSurface } from './ecrans';
import { aller } from './etat.svelte';
import { combattants } from './combat.svelte';
import { escale, flottesFormees } from './flottes';
import { remplir } from './format';
import { ui } from './interface.svelte';
import { ordre } from './lieu-carte';

export const CHEMIN_OPERATION = '/capitale/operation';
const PERIODE_MS = 60_000;

/** `retard` : l'heure du serveur moins celle du navigateur, en secondes. */
export const operation = $state<{ page: PageOperation | null; erreur: boolean; retard: number }>({ page: null, erreur: false, retard: 0 });

export function lireOperation(): Promise<void> {
  return api
    .operation()
    .then((page) => {
      operation.page = page;
      operation.retard = page.maintenant - Date.now() / 1000;
      operation.erreur = false;
    })
    .catch(() => {
      operation.erreur = true;
    });
}

/** La relit tant que le jeu est ouvert et visible. Rend de quoi arrêter. */
export function suivreOperation(): () => void {
  const lire = () => {
    if (!document.hidden) void lireOperation();
  };
  lire();
  const minuteur = setInterval(lire, PERIODE_MS);
  document.addEventListener('visibilitychange', lire);
  return () => {
    clearInterval(minuteur);
    document.removeEventListener('visibilitychange', lire);
    operation.page = null;
  };
}

const ORDRE = ['teide', 'aliare', 'celean'];
/** Son nom de guerre : le même pour les deux camps, un autre chaque semaine. */
export function nomOperation(semaine: number, attaquante: string): string {
  const noms = textes.jeu.operation.noms;
  const rang = Math.max(0, ORDRE.indexOf(attaquante));
  return remplir(textes.jeu.operation.nom, { nom: noms[(semaine * ORDRE.length + rang) % noms.length] });
}

/** Les flottes en escale sur la planète visée, prêtes à frapper. */
export function flottesSurPlace(vue: VueBase, o: VueOperation): number[] {
  const villes = jeu.catalogue!.metropole.planete.find((p) => p.id === o.visee)?.villes ?? [];
  return flottesFormees(vue)
    .filter((f) => villes.includes(escale(f.flotte, vue.maintenant) ?? '') && combattants(f.flotte) > 0)
    .map((f) => f.numero);
}

/** Ouvre la carte de la planète visée sur le Superviseur désigné : sa fiche y donne les ordres. */
export function voirCible(o: VueOperation, maPlanete: string, flotte: number | null = null): void {
  if (flotte !== null) {
    ui.flotte = flotte;
    ordre.garde = true;
  }
  ui.ouvrirPoint = [o.point[0], o.point[1]];
  aller(o.visee === maPlanete ? CHEMIN_PLANETE : cheminSurface(o.visee));
}
