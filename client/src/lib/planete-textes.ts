// Les textes parlent de Teide, de ses trois Métropoles et de la téidite. Un colon installé sur Aliare
// ou Celean (D684) lit les mêmes phrases avec sa planète, ses villes (rang pour rang) et son minerai
// exotique, et la monnaie de sa planète (D1446). Les noms propres eux-mêmes (planètes, objets, villes) et l'accueil ne changent pas.

import textes from '../textes/fr.json';
import type { Donnees } from '../types/Donnees';
import { monnaie, nomMonnaie } from './monnaie.svelte';

type Arbre = { [cle: string]: unknown };

const EXCLUS = ['jeu.planetes', 'jeu.objets', 'jeu.villes', 'accueil'];
const VILLES_TEIDE = ['port_selene', 'hautbourg', 'val_nadir'];

const racine = textes as unknown as Arbre;
/** Les textes tels qu'écrits (pour Teide), copiés au premier changement de planète. */
let originaux: Arbre | null = null;
let actuelle = '';

/** « de Teide » → « d’Aliare » : devant une voyelle, « de » s'élide. */
function de(nom: string): string {
  return /^[AEIOUYÀÂÉÈÊÎÔÛaeiouyàâéèêîôû]/.test(nom) ? `d’${nom}` : `de ${nom}`;
}

function remplacer(texte: string, paires: [RegExp, string][]): string {
  return paires.reduce((t, [motif, par]) => t.replace(motif, par), texte);
}

function parcourir(source: Arbre, cible: Arbre, chemin: string, paires: [RegExp, string][], monnaies: [RegExp, string][]): void {
  for (const [cle, valeur] of Object.entries(source)) {
    const ici = chemin === '' ? cle : `${chemin}.${cle}`;
    const les = EXCLUS.includes(ici) ? monnaies : paires;
    if (typeof valeur === 'string') cible[cle] = remplacer(valeur, les);
    else if (valeur !== null && typeof valeur === 'object') parcourir(valeur as Arbre, cible[cle] as Arbre, ici, les, monnaies);
  }
}

/** Met les textes à la planète du colon ; Teide ne change que le nom de la monnaie. */
export function textesDePlanete(planete: string, catalogue: Donnees): void {
  if (planete === actuelle) return;
  originaux ??= structuredClone(racine);
  const jeu = textes.jeu as unknown as Arbre;
  const noms = jeu.planetes as Record<string, string>;
  const objets = jeu.objets as Record<string, string>;
  const villes = jeu.villes as Record<string, { nom: string; sous: string }>;
  const villesOriginales = (originaux.jeu as Arbre).villes as Record<string, { nom: string; sous: string }>;

  // D1446 : la monnaie prend le nom de sa planète, partout (même dans les textes exclus des noms propres).
  monnaie.sigle = nomMonnaie(planete);
  const monnaies: [RegExp, string][] = [[/\bTX\b/g, monnaie.sigle]];
  const paires: [RegExp, string][] = [...monnaies];
  if (planete !== 'teide') {
    const nom = noms[planete] ?? planete;
    const ids = catalogue.metropole.ville.map((v) => v.id);
    const exotique = catalogue.metropole.planete.find((p) => p.id === planete)?.exotique ?? 'teidite';
    const minerai = objets[exotique] ?? exotique;
    VILLES_TEIDE.forEach((id, rang) => {
      const autre = ids[rang];
      if (autre === undefined) return;
      const ancien = villesOriginales[id].nom;
      const nouveau = villes[autre]?.nom ?? autre;
      paires.push([new RegExp(`\\bde ${ancien}`, 'g'), de(nouveau)]);
      paires.push([new RegExp(ancien, 'g'), nouveau]);
      paires.push([new RegExp(`^carte:${id}$`), `carte:${autre}`]);
      // Les villes nouvelles n'ont pas de sous-titre : celui de leur rang (la plus proche…).
      if (villes[autre] && villes[autre].sous === '') villes[autre].sous = villesOriginales[id].sous;
    });
    paires.push([/\bde Teide\b/g, de(nom)]);
    paires.push([/Teide/g, nom]);
    paires.push([/Téidite/g, minerai]);
    paires.push([/téidite/g, minerai.toLowerCase()]);
  }
  parcourir(originaux, racine, '', paires, monnaies);
  actuelle = planete;
}
