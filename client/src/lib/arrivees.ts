// D1521 : une flotte arrêtée là où il y a quelque chose à prendre ou à livrer attend un geste. L'avant-poste et la fiche du
// lieu, sur la carte, le proposent en un clic, avec la suite logique : rentrer, ou partir livrer. Les autres gestes (acheter,
// jeter, attaquer) restent dans la barre de la flotte (Ordres.svelte).
import textes from '../textes/fr.json';
import type { VueBase } from '../types/VueBase';
import { agir, fiche, nomObjet } from './base.svelte';
import type { Point } from './carte';
import { estA, nomFlotte } from './flottes';
import { remplir } from './format';
import { avisToxine } from './toxine.svelte';
import { TUTO } from './visio.svelte';

export type Arrivee = { numero: number; texte: string; libelle: string; faire: () => Promise<boolean> };

const t = textes.jeu.arrivees;
const interets: Record<string, string> = textes.jeu.planete.interets;
const annonces: Record<string, { titre: string }> = textes.jeu.missions;
/** Ce qu'on rapporte pour la colonie. Le reste (munitions, rations, carburant, plaques de réparation) reste à bord exprès. */
const RAPPORTE = ['ressource', 'roche', 'piece'];
const rapporte = (o: string): boolean => o !== 'plaque' && RAPPORTE.includes(fiche(o)?.categorie ?? '');

/** D1535 : la marchandise d'une mission à bord, la flotte part aussitôt la livrer : le même geste sur la carte et dans la
 *  barre de la flotte. */
export async function chargerEtLivrer(vue: VueBase, numero: number, livraison: Point): Promise<boolean> {
  const flotte = vue.etat.flottes[numero];
  if (!flotte || !(await agir({ type: 'recuperer', flotte: numero }))) return false;
  const [x, y] = livraison;
  const toxine = vue.missions.some((m) => m.toxine && m.id === vue.etat.mission);
  return estA(flotte, livraison) || agir({ type: 'deplacer', flotte: numero, x, y }, remplir(toxine ? textes.jeu.toxine.chargee : t.charge, { nom: nomFlotte(vue, numero) }));
}

export function arrivees(vue: VueBase): Arrivee[] {
  if (vue.etat.tutoriel < TUTO.LIBRE) return [];
  const liste: Arrivee[] = [];
  for (const [numero, flotte] of vue.etat.flottes.entries()) {
    if (!flotte || flotte.vaisseaux.length === 0 || flotte.trajet || flotte.saut) continue;
    const nom = nomFlotte(vue, numero);
    // Déjà au bon endroit (une mission livrée à la base, par exemple) : il n'y a pas de route à faire.
    const partir = async ([x, y]: Point, succes: string) => estA(flotte, [x, y]) || agir({ type: 'deplacer', flotte: numero, x, y }, succes);
    const portee = vue.missions.find((m) => m.id === flotte.mission);
    const marquee = vue.missions.find((m) => m.id === vue.etat.mission);
    if (portee && estA(flotte, portee.livraison)) {
      liste.push({
        numero,
        texte: portee.toxine ? remplir(textes.jeu.toxine.au_nid, { nom, avis: avisToxine() }).trim() : remplir(t.a_livrer, { nom, lieu: annonces[portee.id].titre }),
        // D1588 : la toxine se verse dans le nid, qui se réveille ; la flotte file.
        libelle: portee.toxine ? textes.jeu.toxine.verser_rentrer : t.livrer,
        faire: async () => (await agir({ type: 'livrer', flotte: numero })) && partir(vue.base, portee.toxine ? textes.jeu.toxine.versee : remplir(t.livre, { nom })),
      });
      continue;
    }
    if (marquee && !portee && estA(flotte, marquee.retrait)) {
      liste.push({
        numero,
        texte: remplir(t.sur_place, { nom, lieu: annonces[marquee.id].titre }),
        libelle: marquee.toxine ? textes.jeu.toxine.charger_partir : t.charger,
        faire: () => chargerEtLivrer(vue, numero, marquee.livraison),
      });
      continue;
    }
    if (estA(flotte, vue.base)) {
      const chargee = Object.keys(flotte.soute).filter((o) => (flotte.soute[o] ?? 0) > 0 && rapporte(o));
      if (chargee.length === 0) continue;
      liste.push({
        numero,
        texte: remplir(t.a_la_base, { nom, quoi: chargee.map((o) => nomObjet(o).toLowerCase()).join(', ') }),
        libelle: textes.jeu.flotte.decharger,
        faire: () => agir({ type: 'decharger', flotte: numero }, textes.jeu.flotte.decharge),
      });
      continue;
    }
    const ici = vue.etat.points_interet.filter((p) => estA(flotte, p.point));
    if (ici.length === 0) continue;
    const lieu = [...new Set(ici.map((p) => interets[p.sorte] ?? p.sorte))].join(', ');
    liste.push({
      numero,
      texte: remplir(t.sur_place, { nom, lieu }),
      libelle: t.recuperer,
      faire: async () => {
        for (const p of ici) if (!(await agir({ type: 'recuperer_interet', flotte: numero, numero: p.numero }))) return false;
        return partir(vue.base, remplir(t.recupere, { nom, lieu }));
      },
    });
  }
  return liste;
}
