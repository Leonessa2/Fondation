<script lang="ts">
  // D1803, D1840 : partir attaquer une cible d'une autre planète, une colonie ou une structure de l'État. Tout colon y va tout
  // droit ; un Raider peut tracer sa route sur la carte, et son détecteur de radar dit ce qu'elle risque.
  import { untrack, type Snippet } from 'svelte';
  import { api } from '../../lib/api';
  import { jeu } from '../../lib/base.svelte';
  import type { Point } from '../../lib/carte';
  import { nomFlotte } from '../../lib/flottes';
  import { nombre, rebours, remplir } from '../../lib/format';
  import { oublierTrace, trace } from '../../lib/trace.svelte';
  import textes from '../../textes/fr.json';
  import type { DemandeRisque } from '../../types/DemandeRisque';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    cible,
    arrivee,
    flottes,
    detecteurs,
    libelle,
    depuis,
    duree,
    onpartir,
    oncadrer,
    plus,
  }: {
    vue: VueBase;
    /** Une colonie, ou une structure de l'État d'une planète. */
    cible: Pick<DemandeRisque, 'base' | 'planete' | 'cible'>;
    arrivee: Point;
    flottes: number[];
    /** Celles qui portent un détecteur de radar. */
    detecteurs: number[];
    /** « Raider avec {nom} ». */
    libelle: string;
    /** L'escale d'où part une flotte. */
    depuis: (numero: number) => Point | null;
    /** Les secondes de route d'une flotte par ces étapes. */
    duree: (numero: number, etapes: Point[]) => number | null;
    onpartir: (numero: number, etapes: Point[]) => void;
    /** Montre tout le trajet ; vrai : la fiche reste ouverte à côté. */
    oncadrer: (points: Point[], aCote: boolean) => void;
    /** D'autres ordres par la même route (l'éclaireur). */
    plus?: Snippet<[number, Point[]]>;
  } = $props();

  const t = textes.jeu.raid;
  const raider = $derived(vue.etat.ligue === 'raider');
  const nomCible = $derived(cible.base ?? `${cible.planete}/${cible.cible}`);
  const etapes = $derived(trace.cible === nomCible ? trace.etapes : []);
  /** La flotte dont la carte montre la route : la première. */
  const premiere = $derived(flottes[0]);
  const temps = (f: number): string => {
    const s = duree(f, etapes);
    return s === null ? '' : rebours(s);
  };

  // Une autre cible : sa route n'est pas celle-ci.
  $effect(() => {
    void nomCible;
    return () => oublierTrace();
  });
  $effect(() => {
    const e = etapes;
    const de = premiere === undefined ? null : depuis(premiere);
    const vers = arrivee;
    untrack(() => {
      trace.routes =
        de === null || !raider ? [] : [{ sorte: 'directe', points: [de, vers] }, ...(e.length > 0 ? [{ sorte: 'tracee' as const, points: [de, ...e, vers] }] : [])];
      trace.temps = premiere === undefined ? '' : temps(premiere);
    });
  });
  // Ce que risque la route, une fois l'étape posée : une demande au plus tous les quarts de seconde.
  const mesuree = $derived(raider && premiere !== undefined && detecteurs.includes(premiere) ? `${premiere}|${nomCible}|${etapes.map((p) => p.join(',')).join(';')}` : '');
  $effect(() => {
    if (!mesuree || trace.tenue !== null) return;
    const demandee = mesuree;
    const demande = untrack(() => ({ flotte: premiere!, ...cible, etapes: etapes.map((p): [number, number] => [p[0], p[1]]) }));
    const minuteur = setTimeout(() => {
      api
        .risqueRoute(demande)
        .then((r) => {
          if (demandee === mesuree) trace.risque = r;
        })
        // Sans réponse, la route se trace quand même.
        .catch(() => (trace.risque = null));
    }, 250);
    return () => clearTimeout(minuteur);
  });
  const risque = $derived(trace.risque && mesuree ? remplir(trace.risque.entier ? t.route_vue : t.route_vue_min, { pct: nombre(trace.risque.chance_pct) }) : '');

  function tracer() {
    trace.cible = nomCible;
    trace.max = jeu.catalogue!.metiers.raider.route.etapes_max;
    trace.enCours = true;
    // On trace en voyant d'où l'on part et où l'on va.
    const de = premiere === undefined ? null : depuis(premiere);
    if (de) oncadrer([de, ...etapes, arrivee], false);
  }
  // La route est tracée : la fiche revient à côté d'elle.
  let traçait = false;
  $effect(() => {
    const enCours = trace.enCours;
    untrack(() => {
      const de = premiere === undefined ? null : depuis(premiere);
      if (traçait && !enCours && de) oncadrer([de, ...etapes, arrivee], true);
      traçait = enCours;
    });
  });
</script>

{#each flottes as f (f)}
  {@const s = temps(f)}
  <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => onpartir(f, etapes)}>
    {remplir(libelle, { nom: nomFlotte(vue, f) })}{s ? ` · ${s}` : ''}{#if f === premiere && risque}<small>{risque}</small>{/if}
  </button>
{/each}
{#if raider && premiere !== undefined}
  <div class="deux">
    <button class="btn" onclick={tracer}>{etapes.length > 0 ? t.route_changer : t.route_tracer}</button>
    {@render plus?.(premiere, etapes)}
  </div>
{/if}

<style>
  .btn {
    white-space: normal;
  }
  /* Attaquer est rouge partout sur la carte. */
  .btn.rouge {
    display: grid;
    gap: 2px;
    justify-items: center;
    height: auto;
    min-height: 44px;
    padding: 6px 8px;
    line-height: 1.2;
    border-color: #ff5263;
    background: #a81f30;
    color: #fff;
  }
  .btn.rouge:hover:not(:disabled) {
    background: #c42a3a;
  }
  .btn.rouge small {
    font: 400 12px var(--mono, monospace);
    letter-spacing: 0;
    text-transform: none;
    opacity: 0.85;
  }
  .deux {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 6px;
  }
</style>
