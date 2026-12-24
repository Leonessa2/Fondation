<script lang="ts">
  // D996 : une courbe de cours (action ou indice), en SVG : la ligne, une aire légère dessous, le plus haut et le plus
  // bas, la date du début et de la fin. Verte si la valeur monte sur la période, rouge sinon.
  import { nombre } from '../../lib/format';

  // D1850 : `autres`, les mêmes actions sur les autres planètes, en traits fins à la même échelle.
  let {
    points,
    unite = '',
    hauteur = 180,
    autres = [],
  }: { points: [number, number][]; unite?: string; hauteur?: number; autres?: [number, number][][] } = $props();

  const L = 600;
  const marge = 6;
  const valeurs = $derived(points.map((p) => p[1]));
  const bas = $derived(valeurs.length ? Math.min(...valeurs) : 0);
  const haut = $derived(valeurs.length ? Math.max(...valeurs) : 1);
  const toutes = $derived([...valeurs, ...autres.flat().map((p) => p[1])]);
  const plancher = $derived(toutes.length ? Math.min(...toutes) : 0);
  const ecart = $derived(Math.max((toutes.length ? Math.max(...toutes) : 1) - plancher, Math.abs(haut) * 0.002, 1e-9));
  const t0 = $derived(points[0]?.[0] ?? 0);
  const t1 = $derived(points[points.length - 1]?.[0] ?? 1);
  const monte = $derived(valeurs.length > 1 && valeurs[valeurs.length - 1] >= valeurs[0]);
  const x = (t: number) => marge + ((t - t0) / Math.max(t1 - t0, 1)) * (L - 2 * marge);
  const y = (v: number) => marge + (1 - (v - plancher) / ecart) * (hauteur - 2 * marge);
  const trace = (serie: [number, number][]) => serie.map((p) => `${x(p[0]).toFixed(1)},${y(p[1]).toFixed(1)}`).join(' ');
  const ligne = $derived(trace(points));
  const aire = $derived(points.length ? `${x(t0).toFixed(1)},${hauteur} ${ligne} ${x(t1).toFixed(1)},${hauteur}` : '');
  const date = (t: number) =>
    new Date(t * 1000).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
</script>

<figure class="courbe" class:monte class:baisse={!monte}>
  <svg viewBox="0 0 {L} {hauteur}" preserveAspectRatio="none" role="img" aria-label="{nombre(bas, 2)} – {nombre(haut, 2)} {unite}">
    {#each [0.25, 0.5, 0.75] as k (k)}
      <line x1="0" x2={L} y1={hauteur * k} y2={hauteur * k} class="grille" />
    {/each}
    {#each autres as serie, i (i)}
      <polyline points={trace(serie)} class="autre" vector-effect="non-scaling-stroke" />
    {/each}
    {#if points.length > 1}
      <polygon points={aire} class="aire" />
      <polyline points={ligne} class="trait" vector-effect="non-scaling-stroke" />
    {/if}
  </svg>
  <figcaption>
    <span>{t0 ? date(t0) : ''}</span>
    <span class="bornes">↑ {nombre(haut, 2)} · ↓ {nombre(bas, 2)} {unite}</span>
    <span>{t1 ? date(t1) : ''}</span>
  </figcaption>
</figure>

<style>
  .courbe {
    margin: 0;
    display: grid;
    gap: 6px;
  }
  svg {
    width: 100%;
    height: 180px;
    display: block;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 6px;
  }
  .grille {
    stroke: rgba(255, 255, 255, 0.06);
    stroke-width: 1;
  }
  .autre {
    fill: none;
    stroke: rgba(159, 182, 207, 0.45);
    stroke-width: 1;
  }
  .trait {
    fill: none;
    stroke-width: 2;
  }
  .monte .trait {
    stroke: #45d483;
  }
  .baisse .trait {
    stroke: #ff6b6b;
  }
  .monte .aire {
    fill: rgba(69, 212, 131, 0.1);
  }
  .baisse .aire {
    fill: rgba(255, 107, 107, 0.1);
  }
  figcaption {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 11px;
    color: #9fb6cf;
  }
  .bornes {
    font-variant-numeric: tabular-nums;
  }
</style>
