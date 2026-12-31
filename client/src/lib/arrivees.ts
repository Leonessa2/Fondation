// D1521 : une flotte arrêtée là où il y a quelque chose à prendre ou à livrer attend un geste. L'avant-poste et la fiche du
// lieu, sur la carte, le proposent en un clic, avec la suite logique : partir livrer, ou rentrer une fois livrée (D2073 : prendre laisse la flotte sur place). Les autres gestes (acheter,
// jeter, attaquer) restent dans la barre de la flotte (Ordres.svelte).
import textes from '../textes/fr.json';
import type { VueBase } from '../types/VueBase';
import { agir, fiche, jeu, nomObjet, recupererPoint } from './base.svelte';
import { distanceCarte, type Point } from './carte';
import { appelsDe, depanner, direAppel, nomAppel, peutAider } from './depannages.svelte';
import { estA, nomFlotte } from './flottes';
import { nombre, remplir } from './format';
import { extrait, nomDuPoint, primeDuPoint } from './points';
import { avisToxine } from './toxine.svelte';
import { TUTO } from './visio.svelte';

export type Arrivee = { numero: number; texte: string; libelle: string; faire: () => Promise<boolean> };

const t = textes.jeu.arrivees;
const annonces: Record<string, { titre: string }> = textes.jeu.missions;
/** Ce qu'on rapporte pour la colonie. Le reste (munitions, rations, carburant, plaques de réparation) reste à bord exprès. */
const RAPPORTE = ['ressource', 'roche', 'piece'];
export const rapporte = (o: string): boolean => o !== 'plaque' && RAPPORTE.includes(fiche(o)?.categorie ?? '');

/** D1535 : la marchandise d'une mission à bord, la flotte part aussitôt la livrer : le même geste sur la carte et dans la
 *  barre de la flotte. */
export async function chargerEtLivrer(vue: VueBase, numero: number, livraison: Point): Promise<boolean> {
  const flotte = vue.etat.flottes[numero];
  if (!flotte || !(await agir({ type: 'recuperer', flotte: numero }))) return false;
  const [x, y] = livraison;
  const toxine = vue.missions.some((m) => m.toxine && m.id === vue.etat.mission);
  return estA(flotte, livraison) || agir({ type: 'deplacer', flotte: numero, x, y }, remplir(toxine ? textes.jeu.toxine.chargee : t.charge, { nom: nomFlotte(vue, numero) }));
}

/** D1812, D1839 : le rayon (u) d'une plateforme de surveillance, fixé quand elle se pose. */
export function rayonPlateforme(p: { radar: string; rayon_u?: number | null }): number {
  const c = jeu.catalogue!;
  const { plateforme, radar } = c.metiers.support;
  return p.rayon_u ?? plateforme.vue_u * (c.production.perimetre.radar.find((r) => r.id === p.radar)?.vue_x ?? 0) * radar.portee_x;
}
/** D1812 : la flotte peut laisser ici une plateforme de surveillance : un Support, un Radar en soute, et moins que le nombre permis. */
function poseUnePlateforme(vue: VueBase, ici: Point, soute: Partial<Record<string, number>>): boolean {
  if (vue.etat.ligue !== 'support') return false;
  const debout = (vue.etat.plateformes ?? []).filter((p) => p.fin > vue.maintenant);
  // Pas à moins d'un demi-rayon d'une autre : elle n'y verrait presque rien de plus.
  if (debout.some((p) => distanceCarte(p.point, ici) < Math.max(1, rayonPlateforme(p) / 2))) return false;
  return debout.length < jeu.catalogue!.metiers.support.plateforme.nombre_max && jeu.catalogue!.production.perimetre.radar.some((r) => (soute[r.id] ?? 0) >= 1);
}

export function arrivees(vue: VueBase): Arrivee[] {
  if (vue.etat.tutoriel < TUTO.LIBRE) return [];
  const liste: Arrivee[] = [];
  for (const [numero, flotte] of vue.etat.flottes.entries()) {
    if (!flotte || flotte.vaisseaux.length === 0 || flotte.trajet || flotte.saut || flotte.ouvrage) continue;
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
    if (ici.length === 0) {
      // D1814 : à côté d'une flotte qui appelle un Logistic, avec de quoi l'aider en soute.
      const appel = appelsDe(vue).find((a) => estA(flotte, a.point) && peutAider(flotte.soute, a));
      if (appel) {
        liste.push({
          numero,
          texte: remplir(appel.convoi === undefined ? textes.jeu.depannage.a_cote : textes.jeu.depannage.a_cote_convoi, { nom, base: nomAppel(appel.base), quoi: direAppel(appel) }),
          libelle: textes.jeu.depannage.depanner,
          faire: () => depanner(numero, appel),
        });
        continue;
      }
      // D1812 : un Radar en soute, arrêtée hors de la base : la plateforme de surveillance.
      if (poseUnePlateforme(vue, flotte.position, flotte.soute))
        liste.push({
          numero,
          texte: remplir(t.radar_a_bord, { nom }),
          libelle: t.poser_plateforme,
          faire: () => agir({ type: 'poser_plateforme', flotte: numero }, t.plateforme_posee),
        });
      continue;
    }
    // D1873 : un filon s'extrait sur place : la flotte y reste.
    const filon = ici.find((p) => extrait(jeu.catalogue!, p.sorte));
    if (filon) {
      liste.push({
        numero,
        texte: remplir(t.sur_place, { nom, lieu: nomDuPoint(filon) }),
        libelle: textes.jeu.ouvrage.extraire,
        faire: () => recupererPoint(numero, filon.numero),
      });
      continue;
    }
    // D1877 : un médicament se livre : la flotte part aussitôt là où on l'attend, elle ne rentre pas.
    const course = ici.find((p) => p.course);
    if (course) {
      liste.push({
        numero,
        texte: remplir(t.sur_place, { nom, lieu: nomDuPoint(course) }),
        libelle: remplir(textes.jeu.ouvrage.partir_course, { prime: nombre(primeDuPoint(jeu.catalogue!, course)) }),
        faire: () => recupererPoint(numero, course.numero),
      });
      continue;
    }
    const lieu = [...new Set(ici.map(nomDuPoint))].join(', ');
    // D2037 : un camp de bandits s'attaque : le bouton le dit. D2073 : la flotte garde ce qu'elle a pris et reste là.
    const camp = ici.some((p) => p.sorte === 'bandits');
    liste.push({
      numero,
      texte: remplir(t.sur_place, { nom, lieu }),
      libelle: camp ? textes.jeu.flotte.attaquer_camp : textes.jeu.flotte.recuperer_interet,
      faire: async () => {
        for (const p of ici) if (!(await recupererPoint(numero, p.numero, p.sorte === 'convoi' ? undefined : nomDuPoint(p)))) return false;
        return true;
      },
    });
  }
  return liste;
}
