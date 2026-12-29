// D2030 (Preda, 29/12 : « le Quai doit fonctionner comme les autres bâtiments : des lignes qui se débloquent au fur et à mesure
// des améliorations, mais on les appelle des quais ») : un quai de plus tous les `quai_niveaux` niveaux, et une place de cargo de
// plus par niveau, sur le dernier quai ouvert. Miroir de `ReglesMetropole::quais_ouverts` et de `EtatBase::quais` du moteur.
import type { Commande } from '../types/Commande';
import type { VueBase } from '../types/VueBase';
import { jeu } from './base.svelte';
import { ficheVaisseau } from './flottes';

export type QuaiVu = { n: number; places: number; cargos: Commande[] };

const regles = () => jeu.catalogue!.metropole.regles;
const niveauQuai = (vue: VueBase) => vue.etat.batiments.quai?.niveau ?? 0;

/** Les cargos que les stations marchandes déployées reçoivent en plus (D981). */
const placesStations = (vue: VueBase) =>
  vue.etat.flottes.filter((f) => f.deployee && f.vaisseaux.some((v) => ficheVaisseau(v.modele)?.station === 'marchande')).length *
  jeu.catalogue!.flottes.station.quais_marchande;

/** Combien de cargos vont et viennent en même temps, au plus. */
export const placesCargos = (vue: VueBase): number => regles().quais_base + niveauQuai(vue) + placesStations(vue);

export const quaisPris = (vue: VueBase): boolean => vue.etat.commandes.length >= placesCargos(vue);

export const quaisOuverts = (niveau: number): number => regles().quais_base + Math.floor(niveau / Math.max(1, regles().quai_niveaux));

/** Le niveau qui ouvre le quai suivant. */
export const niveauQuaiSuivant = (vue: VueBase): number | null => {
  const niveau = (quaisOuverts(niveauQuai(vue)) + 1 - regles().quais_base) * regles().quai_niveaux;
  return niveau <= jeu.catalogue!.batiments.regles.niveau_max ? niveau : null;
};

/** Les quais ouverts et leurs cargos, le premier parti au premier quai. Ceux des stations marchandes vont au dernier. */
export function quaisDe(vue: VueBase): QuaiVu[] {
  const n = quaisOuverts(niveauQuai(vue));
  const total = placesCargos(vue);
  const cargos = [...vue.etat.commandes].sort((a, b) => a.depart - b.depart);
  let de = 0;
  return Array.from({ length: n }, (_, i) => {
    const places = i === n - 1 ? total - de : regles().quai_niveaux;
    const siens = i === n - 1 ? cargos.slice(de) : cargos.slice(de, de + places);
    de += places;
    return { n: i + 1, places, cargos: siens.sort((a, b) => a.arrivee - b.arrivee) };
  });
}
