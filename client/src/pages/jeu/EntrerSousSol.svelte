<script lang="ts">
  // D2002 (Preda, 27/12) : le bouton qui descend dans le sous-sol prendre les commandes du mécha (D1651) ; à la page Étages et
  // sur la ligne de la Vis de forage. Une seule descente à la fois ; [Entrée] ne vaut qu'à la page Étages (`touche`).
  // D2011 (Preda, 28/12 : « devrait me mener à la prise de contrôle du mécha ») : il y mène toujours. Sans étage à creuser, le
  // mécha descend en entraînement : le serveur n'en sait rien, rien n'est remonté, usé ni dépensé.
  import type { ComponentProps } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { degats } from '../../lib/excavation';
  import { remplir } from '../../lib/format';
  import { sceneEnAvance } from '../../lib/scene-avance';
  import textes from '../../textes/fr.json';
  import type { Mecha } from '../../types/Mecha';
  import type { VueBase } from '../../types/VueBase';
  import Descente, { type Bilan } from './Descente.svelte';
  import { echeance } from './institutions';

  let {
    vue,
    touche = false,
    classe = 'cta',
    bref = false,
    retour = () => {},
  }: { vue: VueBase; touche?: boolean; classe?: string; bref?: boolean; retour?: (b: Bilan | null) => void } = $props();

  const t = textes.jeu.excavation;
  const c = jeu.catalogue!.excavation;
  const etage = $derived(vue.etat.excavation?.etage ?? null);
  const mecha = $derived(vue.etat.excavation?.mecha ?? null);
  const recherche = $derived(vue.etat.recherche ?? null);
  const fiche = (id?: string) => jeu.catalogue!.production.recherche.find((r) => r.id === id);
  const creuse = $derived(!!etage && !!mecha && !!recherche && !!c.etage.find((e) => e.m === etage.m)?.creuse);
  const abime = $derived(creuse && mecha ? degats(c, mecha, vue.maintenant) : 0);
  const panne = $derived(!!mecha?.panne && abime > 0);

  /** La descente en cours. Elle garde son étage : le chantier peut finir pendant qu'on est en bas, et l'étage s'ouvre alors sous nos yeux. */
  let descente = $state<Omit<ComponentProps<typeof Descente>, 'fermer'> | null>(null);
  const peut = $derived(!panne && !jeu.occupe);
  $effect(() => {
    if (peut) sceneEnAvance('/excavation/index.html');
  });

  /** Le mécha offert au premier chantier (excavation::offert), prêté pour l'entraînement à qui ne l'a pas encore. */
  function prete(): Mecha {
    const equipements = c.equipement.filter((e) => e.depart).map((e, i) => ({ id: i + 1, objet: e.id, niveau: 1, monte: true }));
    return { chassis: c.chassis[0].id, equipements, degats: 0, degats_le: vue.maintenant, panne: false };
  }
  function prendre() {
    if (!peut || descente) return;
    retour(null);
    if (creuse) {
      descente = { etage: $state.snapshot(etage!), mecha: $state.snapshot(mecha!), fin: recherche!.fin, robots: fiche(recherche!.id)?.robots ?? 0 };
      return;
    }
    const e = c.etage.find((x) => x.creuse)!;
    const r = fiche(e.recherche);
    const debut = vue.maintenant;
    descente = {
      etage: { m: e.m, mine: 1, debut, pris: '', cubes_pris: 0, caisses: [], permis: c.cubes_avance },
      mecha: { ...(mecha ? $state.snapshot(mecha) : prete()), degats: 0, degats_le: debut, panne: false },
      fin: debut + (r?.duree_s ?? 86400),
      robots: r?.robots ?? 0,
      entrainement: true,
    };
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
      const compte = !descente?.entrainement && r.cubes > 0;
      descente = null;
      retour(compte ? r : null);
    }}
  />
{/if}

<button class={classe} disabled={!peut} title={panne ? remplir(t.panne, { temps: echeance((abime / 100) * c.reparation_s) }) : undefined} onclick={prendre}>{t.prendre}{#if touche}&nbsp;<span class="touche">[Entrée]</span>{/if}</button>
{#if panne && !bref}<em>{remplir(t.panne, { temps: echeance((abime / 100) * c.reparation_s) })}</em>{/if}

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
