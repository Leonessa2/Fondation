<script lang="ts">
  // D2002 (Preda, 27/12) : le bouton qui descend dans le sous-sol prendre les commandes du mécha (D1651) ; à la page Étages et
  // sur la ligne de la Vis de forage. Une seule descente à la fois ; [Entrée] ne vaut qu'à la page Étages (`touche`).
  import type { ComponentProps } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { degats } from '../../lib/excavation';
  import { remplir } from '../../lib/format';
  import { sceneEnAvance } from '../../lib/scene-avance';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Descente, { type Bilan } from './Descente.svelte';
  import { echeance } from './institutions';

  let {
    vue,
    touche = false,
    classe = 'cta',
    retour = () => {},
    ouvrir,
  }: { vue: VueBase; touche?: boolean; classe?: string; retour?: (b: Bilan | null) => void; ouvrir?: (o: string) => void } = $props();

  const t = textes.jeu.excavation;
  const c = jeu.catalogue!.excavation;
  const etage = $derived(vue.etat.excavation?.etage ?? null);
  const mecha = $derived(vue.etat.excavation?.mecha ?? null);
  const recherche = $derived(vue.etat.recherche ?? null);
  const robots = $derived(jeu.catalogue!.production.recherche.find((r) => r.id === recherche?.id)?.robots ?? 0);
  const creuse = $derived(!!etage && !!c.etage.find((e) => e.m === etage.m)?.creuse);
  const abime = $derived(mecha ? degats(c, mecha, vue.maintenant) : 0);
  const panne = $derived(!!mecha?.panne && abime > 0);

  /** La descente en cours. Elle garde son étage : le chantier peut finir pendant qu'on est en bas, et l'étage s'ouvre alors sous nos yeux. */
  let descente = $state<Omit<ComponentProps<typeof Descente>, 'fermer'> | null>(null);
  const peut = $derived(creuse && !!mecha && !panne && !jeu.occupe);
  $effect(() => {
    if (peut) sceneEnAvance('/excavation/index.html');
  });
  function prendre() {
    if (!peut || descente || !etage || !mecha || !recherche) return;
    retour(null);
    descente = { etage: $state.snapshot(etage), mecha: $state.snapshot(mecha), fin: recherche.fin, robots };
  }
  function clavier(e: KeyboardEvent) {
    if (!touche || e.key !== 'Enter' || e.repeat || descente || (e.target as HTMLElement | null)?.closest?.('button, input, textarea, select, a')) return;
    e.preventDefault();
    prendre();
  }
</script>

<svelte:window onkeydown={clavier} />

{#if descente}
  <Descente
    {...descente}
    fermer={(r) => {
      descente = null;
      retour(r.cubes > 0 ? r : null);
    }}
  />
{/if}

{#if creuse && mecha}
  <button class={classe} disabled={!peut} onclick={prendre}>{t.prendre}{#if touche}&nbsp;<span class="touche">[Entrée]</span>{/if}</button>
  {#if panne}<em>{remplir(t.panne, { temps: echeance((abime / 100) * c.reparation_s) })}</em>{/if}
{:else if ouvrir}
  <!-- Pas d'étage à creuser : le mécha attend qu'un chantier s'ouvre. -->
  <button class={classe} onclick={() => ouvrir('niveau')}>{t.ouvrir_etage}</button>
{/if}

<style>
  .cta {
    min-height: 52px;
    padding: 12px 30px;
    border: 1px solid #43d1ff;
    background: rgba(67, 209, 255, 0.16);
    color: #e8f3ff;
    font: 700 17px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta:hover:not(:disabled) {
    background: rgba(67, 209, 255, 0.3);
  }
  .cta:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .touche {
    margin-left: 8px;
    font: 400 14px var(--mono);
    letter-spacing: 0;
    text-transform: none;
    color: #8fd8f2;
  }
  :global(.fd.etroit) .cta {
    width: 100%;
  }
  :global(.fd.etroit) .touche {
    display: none;
  }
  em {
    font-style: normal;
    font-size: 13px;
    color: #ffb547;
  }
</style>
