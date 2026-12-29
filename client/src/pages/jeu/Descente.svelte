<script lang="ts">
  // D1651 (Preda, 23/12 : « 3D seulement aux commandes ») : la descente du mécha, en plein écran, dans un cadre du jeu
  // (client/public/excavation). La page y lit `window.__excavation` à son ouverture ; chaque remontée passe par le serveur.
  import { onDestroy } from 'svelte';
  import { agirPour, heure, jeu } from '../../lib/base.svelte';
  import { fermable } from '../../lib/etat.svelte';
  import { degats, fiche, nomMecha } from '../../lib/excavation';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { EtageEnCours } from '../../types/EtageEnCours';
  import type { Mecha } from '../../types/Mecha';
  import type { Remontee } from '../../types/Remontee';

  export type Bilan = { cubes: number; roche: number; minerai: number };
  /** `entrainement` (D2011) : aucun étage en chantier ; rien ne passe par le serveur. */
  let { etage, mecha, fin, robots, entrainement = false, fermer }: { etage: EtageEnCours; mecha: Mecha; fin: number; robots: number; entrainement?: boolean; fermer: (b: Bilan) => void } = $props();

  const t = textes.jeu.excavation;
  const c = jeu.catalogue!.excavation;
  const page = window as unknown as { __excavation?: object };
  let enBas = false;

  /** Un geste du jeu peut être en route (la base se relit) : la remontée attend son tour, elle ne se perd pas. */
  async function envoyer(action: Action): Promise<{ ok: boolean; texte: string; code: string }> {
    if (entrainement) return { ok: true, texte: '', code: '' };
    for (let i = 0; i < 100 && jeu.occupe; i++) await new Promise((r) => setTimeout(r, 80));
    return agirPour(action);
  }
  async function remonter(remontee: Remontee) {
    const r = await envoyer({ type: 'remonter_mecha', remontee });
    if (remontee.fini || r.code === 'etage_fini') enBas = false;
    return r;
  }

  // Le cadre lit ces données une fois, à son ouverture.
  // svelte-ignore state_referenced_locally
  page.__excavation = {
    catalogue: $state.snapshot(c),
    etage: $state.snapshot(etage),
    mecha: $state.snapshot(mecha),
    degats: degats(c, mecha, heure()),
    // Quatre chargeurs pleins à l'entraînement ; sinon, celles de l'Entrepôt.
    munitions: entrainement ? 4 * c.kg_coup * Math.max(...mecha.equipements.map((e) => (e.monte ? (fiche(c, e.objet)?.coups ?? 0) : 0))) : mecha.equipements.some((e) => e.monte && (fiche(c, e.objet)?.coups ?? 0) > 0) ? (jeu.vue?.etat.entrepot[c.munition] ?? 0) : 0,
    fin,
    robots,
    entrainement,
    maintenant: heure,
    nom: nomMecha,
    descendre: async () => {
      const r = await envoyer({ type: 'descendre_mecha' });
      enBas = r.ok;
      return r;
    },
    remonter,
    fermer: (b: Bilan) => fermer(b),
  };
  onDestroy(() => {
    delete page.__excavation;
    // Fermé sans passer par la cale : le mécha se range, ce qu'il portait reste dû.
    if (enBas) void remonter({ cubes: [], caisses: [], coups: 0, degats: 0, entres: 0, fini: true });
    window.focus();
  });

  // D2041 : au téléphone, Retour remonte du sous-sol au lieu de quitter la page.
  $effect(() => fermable(() => fermer({ cubes: 0, roche: 0, minerai: 0 })));

  /** Posé sous <body>, hors des cadres flous de la page (qui retiennent un élément « fixed »). */
  function portail(n: HTMLElement) {
    document.body.appendChild(n);
    return { destroy: () => n.remove() };
  }
  function touche(e: KeyboardEvent) {
    if (e.key === 'Escape' && e.target === document.body) fermer({ cubes: 0, roche: 0, minerai: 0 });
  }
</script>

<svelte:window onkeydown={touche} />

<div class="descente" use:portail role="dialog" aria-modal="true" aria-label={t.descente}>
  <iframe src="/excavation/index.html" title={t.descente} allow="autoplay" onload={(e) => (e.currentTarget as HTMLIFrameElement).contentWindow?.focus()}></iframe>
</div>

<style>
  .descente {
    position: fixed;
    inset: 0;
    z-index: 900;
    background: #020409;
  }
  iframe {
    width: 100%;
    height: 100%;
    border: 0;
    display: block;
  }
</style>
