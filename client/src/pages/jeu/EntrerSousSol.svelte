<script lang="ts">
  // D2002 (Preda, 27/12) : le bouton qui descend dans le sous-sol prendre les commandes du mécha (D1651) ; à la page Étages et
  // sur la ligne de la Vis de forage. Une seule descente à la fois ; [Entrée] ne vaut qu'à la page Étages (`touche`).
  // D2011 (Preda, 28/12 : « devrait me mener à la prise de contrôle du mécha ») : il y mène toujours. Sans étage à creuser, le
  // mécha descend en entraînement : le serveur n'en sait rien, rien n'est remonté, usé ni dépensé.
  import type { ComponentProps } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { degats, type Fouille, MATIERES, releve } from '../../lib/excavation';
  import { remplir } from '../../lib/format';
  import { sceneEnAvance } from '../../lib/scene-avance';
  import textes from '../../textes/fr.json';
  import type { Mecha } from '../../types/Mecha';
  import type { VueBase } from '../../types/VueBase';
  import BilanFouille from './BilanFouille.svelte';
  import Descente from './Descente.svelte';
  import { echeance } from './institutions';

  let {
    vue,
    touche = false,
    classe = 'cta',
    bref = false,
  }: { vue: VueBase; touche?: boolean; classe?: string; bref?: boolean } = $props();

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
  /** D2079 (Preda, 01/01) : en sortant, une fenêtre résume ce que la fouille a donné. */
  let avant: ReturnType<typeof releve> | null = null;
  let fouille = $state<Fouille | null>(null);
  function resumer(m: number) {
    if (!avant) return;
    const a = releve(c, jeu.vue ?? vue, m);
    const toutes = c.etage.find((e) => e.m === m)?.caisses ?? [];
    const f: Fouille = {
      m,
      cubes: Object.fromEntries(MATIERES.map(([id]) => [id, Math.max(0, a.cubes[id] - avant!.cubes[id])])),
      caisses: a.caisses.filter((k) => !avant!.caisses.includes(k)).map((k) => toutes[k]).filter(Boolean),
      coups: Math.max(0, Math.round((avant.munitions - a.munitions) / c.kg_coup)),
      usure: Math.max(0, a.degats - avant.degats),
    };
    avant = null;
    if (Object.values(f.cubes).some((n) => n > 0) || f.caisses.length || f.coups || f.usure >= 1) fouille = f;
  }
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
    fouille = null;
    if (creuse) {
      avant = releve(c, vue, etage!.m);
      descente = { etage: $state.snapshot(etage!), mecha: $state.snapshot(mecha!), fin: recherche!.fin, robots: fiche(recherche!.id)?.robots ?? 0 };
      return;
    }
    const e = c.etage.find((x) => x.creuse)!;
    const r = fiche(e.recherche);
    const debut = vue.maintenant;
    descente = {
      etage: { ligne: 0, m: e.m, mine: 1, debut, pris: '', cubes_pris: 0, caisses: [], permis: c.cubes_avance },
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
    fermer={() => {
      const d = descente;
      descente = null;
      if (d && !d.entrainement) resumer(d.etage.m);
    }}
  />
{/if}
{#if fouille}<BilanFouille {fouille} fermer={() => (fouille = null)} />{/if}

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
