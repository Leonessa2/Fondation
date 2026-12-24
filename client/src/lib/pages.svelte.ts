// D1901 : chaque grande page du jeu est un fichier à part. Le jeu s'ouvre sans attendre les pages qu'on ne regarde pas ;
// elles se téléchargent ensuite, une par une, pendant que le joueur lit la première : un clic les trouve déjà là.
// Sur une page pas encore arrivée, la page quittée reste à l'écran (Jeu.svelte) : ni écran vide, ni clignotement.

import type { Lieu } from './ecrans';

const CHARGEURS = {
  composant: () => import('../pages/jeu/Composant.svelte'),
  mobile: () => import('../pages/jeu/Mobile.svelte'),
  batiment: () => import('../pages/jeu/Batiment.svelte'),
  fiche: () => import('../pages/jeu/Fiche.svelte'),
  metropole: () => import('../pages/jeu/Metropole.svelte'),
  planete: () => import('../pages/jeu/Planete.svelte'),
  capitale: () => import('../pages/jeu/Capitale.svelte'),
  flotte: () => import('../pages/jeu/Flotte.svelte'),
  dossier: () => import('../pages/jeu/Dossier.svelte'),
  espace: () => import('../pages/jeu/Espace.svelte'),
  galaxie: () => import('../pages/jeu/Galaxie.svelte'),
  rapport: () => import('../pages/jeu/Rapport.svelte'),
  infrastructures: () => import('../pages/jeu/Infrastructures.svelte'),
  infrastructure: () => import('../pages/jeu/Infrastructure.svelte'),
  distribution: () => import('../pages/jeu/Distribution.svelte'),
  superviseur: () => import('../pages/jeu/Superviseur.svelte'),
  bastion: () => import('../pages/jeu/Bastion.svelte'),
  gouvernement: () => import('../pages/jeu/Gouvernement.svelte'),
  couvee: () => import('../pages/jeu/Couvee.svelte'),
  marchenoir: () => import('../pages/jeu/MarcheNoir.svelte'),
  admin: () => import('../pages/jeu/Admin.svelte'),
};
type Cle = keyof typeof CHARGEURS;
type Pages = { [K in Cle]: Awaited<ReturnType<(typeof CHARGEURS)[K]>>['default'] };

/** Les pages arrivées. Une page ne s'affiche qu'une fois là (`pagePrete`). */
export const pages = $state({}) as Pages;
export const telechargement = $state({ panne: false });

const demandes = new Map<Cle, Promise<void>>();
function demander(cle: Cle): Promise<void> {
  let d = demandes.get(cle);
  if (d === undefined) {
    d = (CHARGEURS[cle] as () => Promise<{ default: Pages[Cle] }>)().then(
      (m) => {
        (pages as Record<Cle, Pages[Cle]>)[cle] = m.default;
      },
      (erreur: unknown) => {
        // Coupure de réseau, ou nouvelle version en ligne : on la redemandera.
        demandes.delete(cle);
        throw erreur;
      },
    );
    demandes.set(cle, d);
  }
  return d;
}

/** Les fichiers qui montrent ce lieu, séparés par « + » ; aucun : il tient dans une ligne de Jeu.svelte, ou se télécharge
 *  lui-même (le Wiki). */
export function pageDe(lieu: Lieu, etroit: boolean): string {
  switch (lieu.vue) {
    case 'composant':
      return (etroit ? 'mobile' : 'composant') + (lieu.batiment === null ? '' : '+batiment');
    case 'surface':
      return 'planete';
    case 'reseau':
      return 'distribution';
    case 'wiki':
      return '';
    default:
      return lieu.vue;
  }
}
const cles = (page: string) => page.split('+').filter((c): c is Cle => c in CHARGEURS);

export function pagePrete(page: string): boolean {
  return cles(page).every((c) => pages[c] !== undefined);
}

/** Une nouvelle version mise en ligne pendant la partie : l'ancienne page n'existe plus sur le serveur. Le jeu se relit, au même
 *  endroit ; une seule fois par minute, pour ne pas tourner en rond si le serveur ne répond plus. */
function relire(): boolean {
  const CLE = 'fondation.relu';
  try {
    if (!navigator.onLine || Date.now() - Number(sessionStorage.getItem(CLE) ?? 0) < 60_000) return false;
    sessionStorage.setItem(CLE, String(Date.now()));
  } catch {
    return false;
  }
  window.location.reload();
  return true;
}

/** Télécharge cette page, si ce n'est pas déjà fait. */
export function demanderPage(page: string): void {
  telechargement.panne = false;
  Promise.all(cles(page).map(demander)).catch(() => {
    if (!relire()) telechargement.panne = true;
  });
}

/** La fiche d'un objet choisi (elle s'ouvre dans le visiophone de toutes les pages). */
export function demanderFiche(): void {
  demander('fiche').catch(() => {});
}

/** Les autres pages, une par une et quand le navigateur n'a rien d'autre à faire. Les pages de l'État et de Preda ne viennent
 *  qu'à la demande. */
const AVANCE: Cle[] = ['fiche', 'planete', 'metropole', 'capitale', 'flotte', 'dossier', 'espace', 'galaxie', 'rapport', 'superviseur', 'infrastructures', 'infrastructure', 'distribution'];
export function avancerPages(etroit: boolean): () => void {
  if ((navigator as { connection?: { saveData?: boolean } }).connection?.saveData) return () => {};
  const suite: Cle[] = [etroit ? 'mobile' : 'composant', 'batiment', ...AVANCE];
  let fini = false;
  const souffler = () => new Promise<void>((r) => ('requestIdleCallback' in window ? requestIdleCallback(() => r(), { timeout: 2000 }) : setTimeout(r, 200)));
  void (async () => {
    for (const cle of suite) {
      await souffler();
      if (fini) return;
      await demander(cle).catch(() => {});
    }
  })();
  return () => (fini = true);
}
