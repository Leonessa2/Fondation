// Les trois Métropoles de Teide (D539) : laquelle est connue, favorite, ouverte.

import { remplir } from './format';
import textes from '../textes/fr.json';
import type { Ville } from '../types/Ville';
import type { VueBase } from '../types/VueBase';
import { catalogueDe, jeu } from './base.svelte';
import { TUTO } from './visio.svelte';

const noms: Record<string, { nom: string; sous: string }> = textes.jeu.villes;

function toutes(): Ville[] {
  return jeu.catalogue!.metropole.ville;
}

export function villeProche(): Ville {
  return toutes()[0];
}

/** Au début, l'IA ne connaît que la plus éloignée : ses données datent. */
export function villesConnues(vue: VueBase): Ville[] {
  return vue.etat.tutoriel < TUTO.REVENDRE ? toutes().slice(-1) : toutes();
}

/** La Métropole que montre cette adresse : celle demandée, celle de la compagnie, sinon la favorite. */
export function villeOuverte(vue: VueBase, ville: string | null, compagnie: string | null): Ville {
  const connues = villesConnues(vue);
  return (
    connues.find((v) => v.id === ville) ??
    connues.find((v) => v.acheteur === compagnie) ??
    // D1353 : pendant l’achat de carburant de la prise en main, la Métropole où le Fox vient de livrer (la première de
    // la planète, comme la mission) et non la favorite : elles diffèrent selon l’emplacement de la base.
    (vue.etat.tutoriel === TUTO.ACHETER_CARBURANT ? connues.find((v) => v.id === villeProche().id) : undefined) ??
    connues.find((v) => v.id === vue.etat.metropole) ??
    connues[0]
  );
}

export function nomVille(id: string): string {
  return noms[id]?.nom ?? id;
}

/** Le nom d'une structure d'État qu'on sabote (D829) : « Superviseur 2 », une Métropole, la Capitale. D1833 : `planete` : la
 *  sienne ; un bastion y porte son nom (« le Bastion Ferro »), sinon son numéro. */
export function nomStructure(id: string, planete?: string): string {
  if (id.startsWith('superviseur:')) return remplir(textes.jeu.raid.nom_superviseur, { n: Number(id.slice('superviseur:'.length)) + 1 });
  if (id.startsWith('metropole:')) return nomVille(id.slice('metropole:'.length));
  // D862 : un bastion du front.
  if (id.startsWith('bastion:')) {
    const rang = Number(id.slice('bastion:'.length));
    const nom = planete ? catalogueDe(planete)?.carte.bastion?.[rang]?.nom : undefined;
    return nom ? remplir(textes.jeu.raid.bastion_nomme, { nom }) : remplir(textes.jeu.raid.nom_bastion, { n: rang + 1 });
  }
  // D1157 : une infrastructure de la carte.
  if (id.startsWith('infra:')) {
    const i = id.slice('infra:'.length);
    return (textes.jeu.infra.noms as Record<string, string>)[i] ?? i;
  }
  return textes.jeu.raid.nom_capitale;
}

/** D1827 : ce que vise une attaque, dans une phrase : une base (son nom) ou une structure de l'État (son identifiant,
 *  `bastion:3`), avec son article. */
export function nomCible(cible: string, planete?: string): string {
  if (!estStructure(cible)) return cible;
  const nom = nomStructure(cible, planete);
  if (cible.startsWith('superviseur:')) return `le ${nom}`;
  if (!cible.startsWith('infra:')) return nom;
  return `${/^infra:(usine|arsenal)/.test(cible) ? 'l’' : cible.startsWith('infra:barrage') ? 'le ' : 'la '}${nom}`;
}
export const estStructure = (cible: string): boolean => /^(superviseur|metropole|bastion|infra):|^capitale$/.test(cible);

/** D1463 : le même nom en tête de phrase ou de titre (« La Capitale »). */
export function titreStructure(id: string, planete?: string): string {
  return nomStructure(id, planete).replace(/^./, (c) => c.toUpperCase());
}

/** D1122 : le nom de ce qu'une flotte couvre : la base d'un voisin, ou une structure de la planète qu'elle soutient. */
export function nomCouvert(c: { nom: string; base: string; structure?: boolean }): string {
  return c.structure && (c.base.startsWith('metropole:') || c.base === 'capitale') ? nomStructure(c.base) : c.nom;
}

export function sousVille(id: string): string {
  return noms[id]?.sous ?? '';
}

/** « 45 s », « 5 min », « 1 min 30 ». */
export function trajet(secondes: number): string {
  if (secondes < 60) return `${secondes} s`;
  const reste = secondes % 60;
  const minutes = `${Math.floor(secondes / 60)} min`;
  return reste === 0 ? minutes : `${minutes} ${String(reste).padStart(2, '0')}`;
}

/** D1856 : la ville d'une petite compagnie (« ville.numéro ») ; vide pour une grande. */
export const villeDeCompagnie = (id: string): string => (id.includes('.') ? id.split('.')[0] : '');
/** Son nom : trois par ville, à tour de rôle. */
export function nomPetite(id: string): string | undefined {
  const noms = (textes.jeu.bourse.locales as Record<string, string[]>)[villeDeCompagnie(id)];
  return noms?.[Number(id.split('.')[1]) % noms.length];
}
