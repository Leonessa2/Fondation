// D1361, D1362 : le carnet de colonie. À la sortie de la prise en main, le joueur choisit sa route : produire, explorer ou
// défendre. Chaque voie montre son prochain but, ce qu'il en a déjà fait, le bouton qui y mène et l'aide au développement
// que la Capitale verse. Les buts et les aides sont dans donnees/carnet.toml ; le serveur verse l'aide et retient le but
// (moteur/src/carnet.rs, `etat.carnet`).
import { monnaie } from './monnaie.svelte';
import textes from '../textes/fr.json';
import type { ButCarnet } from '../types/ButCarnet';
import type { IdBatiment } from '../types/IdBatiment';
import type { MesureCarnet } from '../types/MesureCarnet';
import type { VoieCarnet } from '../types/VoieCarnet';
import type { VueBase } from '../types/VueBase';
import { contenuCargo, jeu } from './base.svelte';
import { distanceCarte } from './carte';
import { cheminBatiment, CHEMIN_CAPITALE, CHEMIN_PLANETE } from './ecrans';
import { CHEMIN_EPREUVES } from './epreuves-ligue';
import { nombre, remplir } from './format';

const t = textes.jeu.carnet;
const noms: Record<string, string> = t.buts;

export type But = ButCarnet & { nom: string; fait: number; vers?: string; lieu?: string; niveau?: IdBatiment };
export type Voie = { id: VoieCarnet; buts: But[]; faits: number; prochain: But | null };

const VOIES: VoieCarnet[] = ['produire', 'explorer', 'defendre'];

/** D1459 : ces buts demandent un niveau : leur bouton ouvre l'onglet Niveau du bâtiment. */
const NIVEAUX: Partial<Record<MesureCarnet, IdBatiment>> = { niveau_excavation: 'foreuse', niveau_perimetre: 'perimetre', niveau_commandement: 'commandement' };

/** Ce que la base a déjà fait (les mêmes mesures que le moteur) et la page où continuer ; aucune quand ce serait une
 *  boutique (D1560, Preda, 23/12 : « je ne veux pas de bouton qui incite à aller aux boutiques »). */
function mesures(vue: VueBase): Record<MesureCarnet, [fait: number, vers?: string]> {
  const e = vue.etat;
  const niveau = (id: 'foreuse' | 'perimetre' | 'commandement'): number => e.batiments[id]?.niveau ?? 0;
  const oui = (vrai: boolean): number => (vrai ? 1 : 0);
  return {
    niveau_excavation: [niveau('foreuse'), cheminBatiment('foreuse')],
    ventes_tx: [e.ventes_tx],
    recycleur: [oui(e.installes.includes('recycleur'))],
    fonderie: [oui(e.installes.includes('fonderie'))],
    courrier: [oui(e.missions_faites.includes('courrier_urgent')), `${CHEMIN_CAPITALE}/preums`],
    missions: [e.missions_faites.length, `${CHEMIN_CAPITALE}/preums`],
    vehicules: [e.hangar.length],
    trouvailles: [e.trouvailles, CHEMIN_PLANETE],
    niveau_perimetre: [niveau('perimetre'), cheminBatiment('perimetre')],
    vagues_repoussees: [e.combats.filter((c) => c.defense?.repoussee && !c.defense.tutoriel).length, cheminBatiment('perimetre')],
    tourelles: [e.tourelles.length, cheminBatiment('perimetre')],
    couvees_detruites: [e.combats.filter((c) => c.ruche_detruite).length, CHEMIN_PLANETE],
    toxine: [jeu.catalogue!.missions.mission.filter((m) => m.toxine && e.missions_faites.includes(m.id)).length, `${CHEMIN_CAPITALE}/preums`],
    pieces_fabriquees: [e.pieces_fabriquees, cheminBatiment('chantier')],
    niveau_commandement: [niveau('commandement'), cheminBatiment('commandement')],
    ligue: [oui(e.ligue != null), `${CHEMIN_CAPITALE}/chambre`],
    etoiles: [e.etoiles_ligue, CHEMIN_EPREUVES],
  };
}

/** D1552 : le but de la ligue dit le niveau que la Chambre demande. */
export const nomBut = (id: string): string => remplir(noms[id] ?? id, { n: jeu.catalogue?.ligues.niveau_commandement ?? 0 });

/** L'aide d'un but, en clair : « 500 TX · 4 × Lingot de fer » ; vide pour la quête de la toxine (D1588 : rien n'est payé). */
export function aide(b: { tx: number; objets: Partial<Record<string, number>> }): string {
  const objets = Object.entries(b.objets).map(([objet, quantite]) => ({ objet, quantite: quantite ?? 0 }));
  return [...(b.tx > 0 ? [`${nombre(b.tx)} ${monnaie.sigle}`] : []), ...(objets.length > 0 ? [contenuCargo(objets, true)] : [])].join(' · ');
}

/** D1364 : la trouvaille la plus proche de la base, à ouvrir sur la carte. */
function trouvailleProche(vue: VueBase): string | undefined {
  const loin = (p: [number, number]): number => distanceCarte(vue.base, p);
  const p = [...vue.etat.points_interet].sort((a, b) => loin(a.point) - loin(b.point))[0];
  return p && `interet${p.numero}`;
}

export function voies(vue: VueBase): Voie[] {
  const m = mesures(vue);
  const trouvaille = trouvailleProche(vue);
  // D1520 : la Chambre refuse avant ce niveau : le bouton de la ligue ouvre d'abord le niveau du Commandement.
  const tropTot = (vue.etat.batiments.commandement?.niveau ?? 0) < (jeu.catalogue?.ligues.niveau_commandement ?? 0);
  const buts = (jeu.catalogue?.carnet.but ?? []).map((b) => ({ ...b, nom: nomBut(b.id), fait: m[b.mesure][0], vers: m[b.mesure][1], lieu: b.mesure === 'trouvailles' ? trouvaille : undefined, niveau: b.mesure === 'ligue' && tropTot ? ('commandement' as const) : NIVEAUX[b.mesure] }));
  // Un but aidé le reste, même si la mesure redescend (un combat sort du journal, une tourelle se perd).
  const est = (b: But): boolean => vue.etat.carnet.includes(b.id) || b.fait >= b.cible;
  return VOIES.map((id) => {
    const siens = buts.filter((b) => b.voie === id);
    return { id, buts: siens, faits: siens.filter(est).length, prochain: siens.find((b) => !est(b)) ?? null };
  });
}

/** Le rang de la colonie, pour l'honneur : il monte avec les buts atteints. */
export function rang(faits: number): string {
  return t.rangs[Math.min(t.rangs.length - 1, Math.floor(faits / 4))];
}

let base: string | null = null;
let vus = 0;

/** Suit la base ; rend les buts dont l'aide vient d'être versée. Rien à l'ouverture du jeu : ce qui est fait est fait. */
export function suivreCarnet(vue: VueBase): But[] {
  const ici = `${vue.etat.planete}.${vue.etat.emplacement}`;
  const avant = base === ici ? vus : vue.etat.carnet.length;
  base = ici;
  vus = vue.etat.carnet.length;
  if (vus <= avant) return [];
  const nouveaux = vue.etat.carnet.slice(avant);
  return voies(vue)
    .flatMap((v) => v.buts)
    .filter((b) => nouveaux.includes(b.id));
}
