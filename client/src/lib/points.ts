// D1870, D1871 : les points de la carte qui ne sont d'abord qu'au colon : trouvailles de Savanah, camps de bandits, appels de
// détresse, étapes de quête. Leur nom, leur phrase, et combien de temps ils restent privés.
import textes from '../textes/fr.json';
import type { Donnees } from '../types/Donnees';
import type { EtapeQuete } from '../types/EtapeQuete';
import type { Ouvrage } from '../types/Ouvrage';
import { nomObjet } from './base.svelte';
import { remplir } from './format';
import type { PointInteret } from '../types/PointInteret';

type TexteQuete = { titre: string; fin: string; etapes: Record<string, { but: string; lieu?: string; radio?: string }> };
const quetes: Record<string, TexteQuete> = textes.jeu.quetes.liste;
const interets: Record<string, string> = textes.jeu.planete.interets;
const butins: Record<string, string> = textes.jeu.planete.butins;
const details: Record<string, string> = textes.jeu.planete.butins_details;

export const texteQuete = (id: string): TexteQuete | undefined => quetes[id];
const metiers: Record<string, Record<string, string>> = textes.jeu.quetes.metiers;
/** D2053 : le but d'une étape de la quête de métier. */
export const texteMetier = (ligue: string, etape: string): string => metiers[ligue]?.[etape] ?? etape;
export const texteEtape = (quete: string, etape: string) => quetes[quete]?.etapes[etape];

/** « chasseur:pilotage » : les textes de cette étape. */
function dePoint(p: PointInteret) {
  const [quete, etape] = (p.quete ?? '').split(':');
  return etape ? texteEtape(quete, etape) : undefined;
}

export const nomDuPoint = (p: PointInteret): string => dePoint(p)?.lieu ?? interets[p.sorte] ?? butins[p.sorte] ?? p.sorte;

/** Sa phrase sur la carte ; vide pour une trouvaille ordinaire. */
export const phraseDuPoint = (p: PointInteret): string => dePoint(p)?.but ?? details[p.sorte] ?? '';

const evenement = (c: Donnees, p: PointInteret) => c.evenements.sorte.find((s) => s.id === p.sorte);

/** Combien de temps il n'est qu'à son colon (`PointInteret::prive_s` du moteur). */
export const priveS = (c: Donnees, p: PointInteret): number => evenement(c, p)?.prive_s ?? c.flottes.interet.prive_s;

/** D1873 : un filon ou un astéroïde : il s'extrait. */
export const extrait = (c: Donnees, sorte: string): boolean => (c.evenements.sorte.find((s) => s.id === sorte)?.minerais.length ?? 0) > 0;

/** D1873, D1876 : ce que fait une flotte au travail sur un point. */
export const statutOuvrage = (o: Ouvrage): string =>
  o.prime_tx > 0 ? textes.jeu.ouvrage.repare : remplir(textes.jeu.ouvrage.extrait, { quoi: Object.keys(o.contenu).map(nomObjet).join(', ').toLowerCase() });

/** D1874 : la prime d'un convoi à ravitailler, plus grosse pour un gros (`ouvrages::prime_convoi`). */
export function primeConvoi(c: Donnees, p: PointInteret): number {
  const s = evenement(c, p);
  if (!s) return 0;
  const gros = Object.entries(s.besoin).some(([o, q]) => (p.contenu[o] ?? 0) > (q ?? 0) * 1.5);
  return Math.round(s.prime_tx * (gros ? Math.max(1, s.gros_prime_x) : 1));
}

/** La prime que l'État donne pour ce point. */
export const primeDuPoint = (c: Donnees, p: PointInteret): number => evenement(c, p)?.prime_tx ?? 0;

/** Le niveau d'un camp de bandits pour ce colon ; aucun : ce n'est pas un camp. */
export function niveauCamp(c: Donnees, p: PointInteret, commandement: number): number | null {
  if (p.sorte !== 'bandits') return null;
  const [quete, etape] = (p.quete ?? '').split(':');
  const e: EtapeQuete | undefined = c.quetes.quete.find((q) => q.id === quete)?.etape.find((x) => x.id === etape);
  return e ? Math.max(1, e.niveau) : 1 + Math.floor(commandement / c.evenements.regles.bandits_niveaux);
}
