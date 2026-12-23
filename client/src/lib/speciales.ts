// D1636 : les commandes spéciales de la ligue Worker (moteur/src/speciales.rs) : ce que l'écran en dit, le même sur la page de
// l'atelier et dans les trois planches.
import type { Donnees } from '../types/Donnees';
import type { FicheSpeciale } from '../types/FicheSpeciale';
import type { IdBatiment } from '../types/IdBatiment';
import type { SpecialeOuverte } from '../types/SpecialeOuverte';
import type { VueBase } from '../types/VueBase';
import textes from '../textes/fr.json';
import { dureeUsine } from './ateliers';
import { duree, nombre, remplir } from './format';
import { monnaie } from './monnaie.svelte';

const t = textes.jeu.speciales;
const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;

export type Speciale = {
  ouverte: SpecialeOuverte;
  fiche: FicheSpeciale;
  client: string;
  qui: string;
  mot: string;
  /** Ce que l'atelier doit sortir. */
  sortie: string;
  demandes: string[];
  /** Ce qui départage deux prototypes. */
  but: string;
  /** Ce que paie chaque étoile, la taxe de la vente retirée. */
  gains: [number, number, number];
};

/** Celle de cet atelier, cette semaine. */
export function specialeDe(c: Donnees, vue: VueBase, batiment: IdBatiment): Speciale | null {
  for (const ouverte of vue.etat.speciales?.liste ?? []) {
    const fiche = c.speciales.speciale.find((f) => f.id === ouverte.id);
    if (!fiche || fiche.batiment !== batiment) continue;
    const recettes = batiment === 'constructeur' ? c.production.constructeur.recette : c.production.assembleuse.recette;
    const taxe = c.metropole.regles.taxe_pct;
    return {
      ouverte,
      fiche,
      client: compagnies[fiche.client]?.nom ?? fiche.client,
      qui: (t.qui as Record<string, string>)[fiche.client] ?? '',
      mot: (t.mots as Record<string, string>)[fiche.id] ?? '',
      sortie: batiment === 'faconneuse' ? fiche.recette : (recettes.find((r) => r.id === fiche.recette)?.sortie ?? fiche.recette),
      demandes: demandes(c, fiche),
      but: t.mesures[fiche.mesure],
      gains: ouverte.prix_tx.map((p) => p - Math.floor((p * taxe) / 100)) as [number, number, number],
    };
  }
  return null;
}

function demandes(c: Donnees, f: FicheSpeciale): string[] {
  const metaux: Record<string, string> = t.metaux;
  const machine = (id: string) => {
    const m = c.faconneuse_lignes.machine.find((x) => x.id === id);
    return m ? (m.gen > 1 ? remplir(t.gen, { nom: m.nom, n: m.gen }) : m.nom) : id;
  };
  return [
    ...(f.metal ? [remplir(t.metal, { metal: metaux[f.metal] ?? f.metal })] : []),
    ...f.interdites.map((id) => remplir(t.en_panne, { machine: machine(id) })),
    ...(f.perte_max === undefined ? [] : [f.perte_max ? remplir(t.perte_max, { p: nombre(f.perte_max) }) : t.sans_perte]),
    ...(f.bras === undefined ? [] : [f.bras === 1 ? t.un_bras : remplir(t.des_bras, { n: f.bras })]),
    ...(f.bloquees.length ? [t.cuve] : []),
  ];
}

/** Une mesure en clair : « 18 cases », « 24 pas par objet », « 1 h 12 ». */
export function mesure(c: Donnees, vue: VueBase, f: FicheSpeciale, v: number): string {
  return f.mesure === 'temps' ? duree((v / 100) * dureeUsine(c, vue, f.recette)) : `${nombre(v, v % 1 ? 1 : 0)} ${t.unites[f.mesure]}`;
}

/** Ce que lit la planche (`public/faconneuse/montage.js`, `JS`). */
export const pourPlanche = (speciale: Speciale) => ({
    id: speciale.fiche.id,
    client: speciale.client,
    qui: speciale.qui,
    mot: `« ${speciale.mot} »`,
    demandes: speciale.demandes,
    pret: remplir(t.pret, { client: speciale.client }),
    mesure: speciale.fiche.mesure,
    unite: t.unites[speciale.fiche.mesure],
    paliers: [...speciale.fiche.paliers],
    gains: speciale.gains.map((g) => `${nombre(g)} ${monnaie.sigle}`),
    etoiles: speciale.ouverte.etoiles,
    perte_max: speciale.fiche.perte_max ?? null,
    bloquees: speciale.fiche.bloquees.map((q) => `${q.x},${q.y}`),
  });
