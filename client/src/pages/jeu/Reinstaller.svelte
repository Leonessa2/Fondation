<script lang="ts">
  // D1188 (Preda, 18/12, Q-K280 : « à l'emplacement que le colon choisit ») : la colonie détruite pendant l'absence de
  // son colon attend qu'il choisisse un emplacement libre de la planète, où elle repart réparée. D1423 (Preda, 21/12,
  // Q-K285 : « sur la carte ») : les places libres sont des points sur la carte de la planète ; un clic dit tout d'une place.
  import { onMount, tick } from 'svelte';
  import { api, texteErreur } from '../../lib/api';
  import { jeu, nomObjet, reinstaller } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { fondDe } from '../../lib/images-carte';
  import { nomVille } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { EmplacementLibre } from '../../types/EmplacementLibre';

  let { quitter, sortie }: { quitter: () => void; sortie: boolean } = $props();

  const t = textes.jeu;
  const cedee = $derived(jeu.vue?.etat.place_cedee ?? false);
  let libres = $state<EmplacementLibre[] | null>(null);
  let erreur = $state('');

  const carte = $derived(jeu.catalogue?.carte);
  const villes = $derived(jeu.catalogue?.metropole.ville ?? []);
  const largeur = $derived(carte?.largeur ?? 4800);
  const hauteur = $derived(carte?.hauteur ?? 3000);
  /** Où est un point de la planète sur l'image, en % de ses côtés. */
  const place = (p: readonly [number, number]) => `left:${(p[0] / largeur) * 100}%;top:${(p[1] / hauteur) * 100}%`;
  let choisi = $state<number | null>(null);
  const vise = $derived(libres?.find((e) => e.lieu === choisi) ?? null);
  const nomMetropole = (rang: number) => (villes[rang - 1] ? nomVille(villes[rang - 1].id) : String(rang));

  // La carte se grandit (petits écrans) : le point choisi reste au milieu.
  const ZOOMS = [1, 2, 3.5];
  let zoom = $state(0);
  let cadre = $state<HTMLElement>();
  async function zoomer(pas: number): Promise<void> {
    if (!cadre) return;
    const avant = cadre;
    const x = (avant.scrollLeft + avant.clientWidth / 2) / avant.scrollWidth;
    const y = (avant.scrollTop + avant.clientHeight / 2) / avant.scrollHeight;
    const [cx, cy] = vise ? [vise.point[0] / largeur, vise.point[1] / hauteur] : [x, y];
    zoom = Math.min(ZOOMS.length - 1, Math.max(0, zoom + pas));
    await tick();
    avant.scrollTo(cx * avant.scrollWidth - avant.clientWidth / 2, cy * avant.scrollHeight - avant.clientHeight / 2);
  }

  async function charger(): Promise<void> {
    try {
      libres = await api.emplacementsLibres();
      erreur = '';
    } catch (e) {
      erreur = texteErreur(e);
    }
  }

  /** D1432 : la colonie ne bouge plus ensuite : s'installer se confirme. */
  let sur = $state<number | null>(null);
  function viser(lieu: number): void {
    choisi = lieu;
    sur = null;
  }
  /** D1432 : au doigt, la place libre la plus proche du toucher est prise (les points se touchent sur un petit écran). */
  function toucher(e: MouseEvent): void {
    if (e.detail === 0 || !libres) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const loin = (l: EmplacementLibre) =>
      Math.hypot(e.clientX - r.left - (l.point[0] / largeur) * r.width, e.clientY - r.top - (l.point[1] / hauteur) * r.height);
    const proche = libres.reduce<EmplacementLibre | null>((a, l) => (a === null || loin(l) < loin(a) ? l : a), null);
    if (proche && loin(proche) <= 30) viser(proche.lieu);
  }

  async function choisir(lieu: number): Promise<void> {
    if (sur !== lieu) {
      sur = lieu;
      return;
    }
    sur = null;
    // Pris entre-temps : la liste est relue.
    if (!(await reinstaller(lieu))) await charger();
  }

  onMount(() => void charger());
</script>

<div class="panne detruite" role="alert">
  <p class="lab">{cedee ? t.cedee_k : t.detruite_k}</p>
  <h1>{t.detruite_titre}</h1>
  <p class="note">{cedee ? t.cedee_texte : t.detruite_texte}</p>
  {#if erreur}
    <p class="note" role="alert">{erreur}</p>
    <button class="btn plein" onclick={() => void charger()}>{t.reessayer}</button>
  {:else if libres === null}
    <p class="lab attente" role="status">{t.ouverture}</p>
  {:else if libres.length === 0}
    <p class="note">{t.detruite_aucune}</p>
    <button class="btn plein" onclick={() => void charger()}>{t.reessayer}</button>
  {:else}
    <div class="aide">
      <p class="note">{t.detruite_aide}</p>
      <div class="zooms">
        <button class="btn sm" aria-label={t.detruite_plus} title={t.detruite_plus} disabled={zoom === ZOOMS.length - 1} onclick={() => void zoomer(1)}>+</button>
        <button class="btn sm" aria-label={t.detruite_moins} title={t.detruite_moins} disabled={zoom === 0} onclick={() => void zoomer(-1)}>−</button>
      </div>
    </div>
    <div class="choix">
      <div class="zone">
        <div class="cadre" bind:this={cadre}>
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
          <div class="carte" onclick={toucher} role="group" aria-label={t.detruite_carte} style:width="{ZOOMS[zoom] * 100}%" style:aspect-ratio="{largeur} / {hauteur}">
            <img src={fondDe(jeu.planete)} alt="" draggable="false" />
            {#each villes as v, i (v.id)}
              {@const p = carte?.villes[v.id]}
              {#if p}<span class="ville" class:sienne={vise?.metropole === i + 1} style={place(p)}><i></i>{nomVille(v.id)}</span>{/if}
            {/each}
            {#each libres as e (e.lieu)}
              <button
                class="site"
                class:choisi={e.lieu === choisi}
                style={place(e.point)}
                aria-pressed={e.lieu === choisi}
                aria-label={`${remplir(t.detruite_place, { ordre: e.ordre })}, ${remplir(t.detruite_metropole, { ville: nomMetropole(e.metropole) })}`}
                title={remplir(t.detruite_place, { ordre: e.ordre })}
                onclick={() => viser(e.lieu)}
              ></button>
            {/each}
          </div>
        </div>
      </div>
      {#if vise}
        <div class="place" aria-live="polite">
          <div>
            <b>{remplir(t.detruite_place, { ordre: vise.ordre })}</b>
            <span class="note">{remplir(t.detruite_metropole, { ville: nomMetropole(vise.metropole) })} · {remplir(t.detruite_distance, { km: nombre(vise.distance_u / 10, 1) })}</span>
            {#if vise.gisements.length > 0}
              <span class="note">{remplir(t.detruite_gisements, { roches: vise.gisements.map((r) => nomObjet(r)).join(', ') })}</span>
            {/if}
          </div>
          <button class="btn plein" disabled={jeu.occupe} onclick={() => void choisir(vise.lieu)}>{sur === vise.lieu ? t.detruite_sur : t.detruite_choisir}</button>
        </div>
      {/if}
    </div>
  {/if}
  <button class="btn ghost" onclick={quitter} disabled={sortie}>{t.quitter}</button>
</div>

<style>
  .panne {
    position: relative;
    margin: auto;
    width: min(94vw, 980px);
    max-height: 94dvh;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 24px;
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(12px);
  }
  .panne h1 {
    font-size: 22px;
    letter-spacing: 4px;
  }
  .detruite > .lab {
    color: #e0569a;
  }
  .panne > * {
    flex-shrink: 0;
  }
  .choix {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .zone {
    position: relative;
    /* La carte tient dans la fenêtre, avec les textes et le bouton. */
    width: min(100%, calc((94vh - 330px) * 1.6));
    min-width: min(100%, 420px);
    margin: 0 auto;
  }
  .cadre {
    overflow: auto;
    aspect-ratio: 8 / 5;
    border: 1px solid rgba(120, 190, 255, 0.2);
  }
  .carte {
    position: relative;
    overflow: hidden;
  }
  .carte img {
    display: block;
    width: 100%;
    height: 100%;
  }
  .site {
    position: absolute;
    width: 24px;
    height: 24px;
    margin: -12px 0 0 -12px;
    padding: 0;
    border: 0;
    background: radial-gradient(circle, #5fe0a0 0 4px, rgba(2, 8, 16, 0.85) 4.5px 6px, transparent 6.5px);
    cursor: pointer;
  }
  .site:hover,
  .site:focus-visible {
    background: radial-gradient(circle, #c8ffe2 0 6px, rgba(2, 8, 16, 0.85) 6.5px 8px, transparent 8.5px);
    z-index: 2;
  }
  .site.choisi {
    background: radial-gradient(circle, #fff 0 5px, rgba(2, 8, 16, 0.85) 5.5px 7px, #5fe0a0 7.5px 10px, transparent 10.5px);
    z-index: 3;
  }
  .ville {
    position: absolute;
    display: flex;
    align-items: center;
    gap: 5px;
    transform: translate(-5px, -50%);
    font-size: 12px;
    color: #dcebff;
    text-shadow: 0 0 4px #000, 0 0 4px #000;
    pointer-events: none;
    z-index: 1;
  }
  .ville i {
    width: 10px;
    height: 10px;
    background: #43d1ff;
    border: 1px solid #02101c;
    transform: rotate(45deg);
  }
  .ville.sienne {
    color: #ffd98a;
  }
  .ville.sienne i {
    background: #ffd98a;
  }
  .aide {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .zooms {
    display: flex;
    gap: 6px;
  }
  .place {
    flex-wrap: wrap;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 10px;
    border: 1px solid rgba(120, 190, 255, 0.12);
  }
  .place div {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  @media (max-width: 900px) {
    .panne {
      padding: 16px 12px;
    }
    .zooms .btn {
      width: 44px;
      height: 44px;
    }
    .panne .btn.plein,
    .panne .btn.ghost {
      min-height: 44px;
    }
    .place .btn {
      width: 100%;
    }
  }
</style>
