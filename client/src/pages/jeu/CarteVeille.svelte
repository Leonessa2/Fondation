<script lang="ts">
  // D1838 (Preda, 24/12 : « un outil similaire, mais dans leur bâtiment Support à leur colonie, pour voir l'ensemble de la
  // carte ») : toute la planète, ce que les Superviseurs y gardent, les angles morts où un pillard passe sans être vu, les
  // plateformes de tous les Supports et les pillards repérés. Un clic ouvre la vraie carte à cet endroit.
  import { api } from '../../lib/api';
  import { heure, jeu } from '../../lib/base.svelte';
  import { ecart, type Point } from '../../lib/carte';
  import { cheminVue, SUJET_BASE } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { finRaid, placeRaid } from '../../lib/flottes';
  import { duree, nombre, rebours, remplir } from '../../lib/format';
  import { fondDe } from '../../lib/images-carte';
  import { ui } from '../../lib/interface.svelte';
  import { chanceA, couverture, dessiner, garder, lireCases, poserVeille } from '../../lib/veille';
  import { nomStructure } from '../../lib/villes';
  import { lireMenaces } from '../../lib/menaces.svelte';
  import { enRonde } from '../../lib/ronde';
  import textes from '../../textes/fr.json';
  import type { Menace } from '../../types/Menace';
  import type { Veille } from '../../types/Veille';
  import type { VueBase } from '../../types/VueBase';

  let { vue, planete }: { vue: VueBase; planete: string } = $props();

  const t = textes.jeu.veille;
  const carte = jeu.catalogue!.carte;
  let veille = $state.raw<Veille | null>(null);
  let menaces = $state.raw<Menace[]>([]);
  /** Le choix suit sur la vraie carte. */
  const vole = $derived(ui.veilleVol);
  $effect(() => {
    const ou = planete;
    const lire = () =>
      void api
        .veille(ou)
        .then((r) => (veille = r.sol.length > 0 ? r : null))
        .catch(() => {});
    lire();
    return enRonde(lire, 30_000);
  });
  // Ce qui bouge : relu toutes les 10 s, comme sur la carte.
  let instant = $state(heure());
  $effect(() => {
    const lire = () =>
      void lireMenaces()
        .then((liste) => (menaces = liste))
        .catch(() => {});
    lire();
    const arreter = enRonde(lire, 10_000);
    const avance = setInterval(() => (instant = heure()), 1000);
    return () => {
      arreter();
      clearInterval(avance);
    };
  });

  // Relues avec les radars, toutes les 30 s : rien n'est redessiné entre deux lectures.
  const postes = $derived(veille?.postes ?? []);
  const sol = $derived(veille ? lireCases(veille.sol) : null);
  const air = $derived(veille ? lireCases(veille.air) : null);
  const cases = $derived.by(() => {
    const lues = vole ? air : sol;
    return lues ? garder(lues, postes) : null;
  });
  // La planète entière tient dans la page : les petites taches n'y seraient que du bruit, la vraie carte les montre.
  const dessin = $derived(cases ? dessiner(cases, 36) : null);
  const gardee = $derived(cases ? couverture(cases) : null);
  /** Les pillards que quelqu'un voit : un Superviseur, une plateforme, un radar, ou ma flotte qui les suit. */
  const pillards = $derived(
    menaces
      .filter((m) => m.depart <= instant && instant < finRaid(m))
      .map((m) => ({ m, point: placeRaid(m.depuis, m, instant) }))
      .filter(({ m, point }) => m.poursuivants.length > 0 || m.vu_par != null || m.vu_radar || m.vu_plateforme || (air !== null && (chanceA(air, point) ?? 0) > 0)),
  );

  let largeur = $state(0);
  let toile = $state<HTMLCanvasElement | null>(null);
  const hauteur = $derived((largeur * carte.hauteur) / carte.largeur);
  $effect(() => {
    if (toile === null || largeur === 0) return;
    const finesse = Math.min(2, window.devicePixelRatio || 1);
    toile.width = Math.round(largeur * finesse);
    toile.height = Math.round(hauteur * finesse);
    const ctx = toile.getContext('2d');
    if (ctx === null) return;
    ctx.setTransform(finesse, 0, 0, finesse, 0, 0);
    if (dessin) poserVeille(ctx, dessin, 'support', 0, 0, largeur, hauteur, finesse);
    const k = largeur / carte.largeur;
    // Les plateformes : la carte boucle, leur cercle aussi.
    for (const p of postes)
      for (const dx of [-carte.largeur, 0, carte.largeur])
        for (const dy of [-carte.hauteur, 0, carte.hauteur]) {
          ctx.beginPath();
          ctx.arc((p.point[0] + dx) * k, (p.point[1] + dy) * k, p.rayon_u * k, 0, 2 * Math.PI);
          ctx.fillStyle = 'rgba(95, 224, 160, 0.16)';
          ctx.fill();
          ctx.lineWidth = 1.5;
          ctx.strokeStyle = '#5fe0a0';
          ctx.stroke();
        }
  });
  const gauche = (p: Point) => `${(100 * p[0]) / carte.largeur}%`;
  const haut = (p: Point) => `${(100 * p[1]) / carte.hauteur}%`;
  function ouvrir(point: Point) {
    ui.veille = true;
    ui.ouvrirPoint = point;
    aller(cheminVue('planete', SUJET_BASE));
  }
  function cliquer(e: MouseEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    ouvrir([((e.clientX - r.left) / r.width) * carte.largeur, ((e.clientY - r.top) / r.height) * carte.hauteur]);
  }
  function voirPillard(id: number) {
    ui.veille = true;
    ui.ouvrirLieu = `pillard${id}`;
    aller(cheminVue('planete', SUJET_BASE));
  }
  const distance = (p: Point) => Math.hypot(...ecart(vue.base as Point, p)) / 10;
</script>

<section class="veille">
  <header>
    <h3>{t.titre}</h3>
    {#if gardee !== null}<span class="part">{remplir(t.couverture, { pct: nombre(gardee) })}</span>{/if}
    <div class="vues" role="group" aria-label={t.pour}>
      <button class="btn sm" class:plein={!vole} aria-pressed={!vole} onclick={() => (ui.veilleVol = false)}>{t.au_sol}</button>
      <button class="btn sm" class:plein={vole} aria-pressed={vole} onclick={() => (ui.veilleVol = true)}>{t.en_vol}</button>
    </div>
  </header>
  <div class="poste-veille">
    <div class="salle">
      <div class="ecran" style:aspect-ratio="{carte.largeur} / {carte.hauteur}" bind:clientWidth={largeur}>
        <img src={fondDe(planete, vue.saison)} alt="" draggable="false" />
        <canvas bind:this={toile}></canvas>
        <button class="toucher" aria-label={t.ouvrir} title={t.ouvrir} onclick={cliquer}></button>
        {#each carte.superviseurs as s, i (i)}
          <i class="point superviseur" class:eteint={veille?.chances[i] == null} style:left={gauche(s as Point)} style:top={haut(s as Point)}></i>
        {/each}
        {#each postes as p, i (i)}<i class="point poste" style:left={gauche(p.point)} style:top={haut(p.point)}></i>{/each}
        <i class="point colonie" style:left={gauche(vue.base as Point)} style:top={haut(vue.base as Point)}></i>
        {#each pillards as p (p.m.id)}
          <button class="pillard" style:left={gauche(p.point)} style:top={haut(p.point)} aria-label={p.m.pillard} title={p.m.pillard} onclick={() => voirPillard(p.m.id)}></button>
        {/each}
      </div>
      <p class="cles">
        <span><i class="cle vu"></i>{t.garde}</span>
        <span><i class="cle libre"></i>{t.angle_mort}</span>
        <span><i class="cle poste"></i>{t.plateforme}</span>
        <span><i class="cle colonie"></i>{t.colonie}</span>
        <span><i class="cle pillard-cle"></i>{t.pillard}</span>
      </p>
    </div>
    <div class="listes">
      <section>
        <h4>{t.pillards}</h4>
        {#each pillards as { m, point } (m.id)}
          <div class="rang">
            <span><b>{m.pillard}</b><small>{m.structure ? nomStructure(m.structure, planete) : m.cible} · {rebours(Math.max(0, finRaid(m) - instant))} · {nombre(distance(point))} km</small></span>
            <button class="btn sm" onclick={() => voirPillard(m.id)}>{t.voir}</button>
          </div>
        {:else}
          <p class="note">{t.aucun_pillard}</p>
        {/each}
      </section>
      <section>
        <h4>{t.plateformes}</h4>
        {#each postes as p, i (i)}
          <div class="rang">
            <span><b>{p.base}</b><small>{nombre(p.rayon_u / 10, 1)} km · {remplir(t.tient, { temps: duree(Math.max(60, p.fin - instant)) })}</small></span>
            <button class="btn sm" onclick={() => ouvrir(p.point)}>{t.voir}</button>
          </div>
        {:else}
          <p class="note">{t.aucune_plateforme}</p>
        {/each}
      </section>
    </div>
  </div>
</section>

<style>
  .veille {
    display: grid;
    gap: 12px;
    container-type: inline-size;
  }
  /* La carte d'un côté, ce qu'on y suit de l'autre : tout tient d'un regard. */
  .poste-veille {
    display: grid;
    gap: 16px 24px;
  }
  @container (min-width: 960px) {
    .poste-veille {
      grid-template-columns: minmax(0, 1fr) 310px;
      align-items: start;
    }
    .poste-veille .listes {
      grid-template-columns: 1fr;
    }
  }
  .salle {
    display: grid;
    gap: 10px;
    min-width: 0;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
  }
  h3 {
    margin: 0;
    font: 600 15px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .part {
    color: #76deff;
    font-size: 14px;
  }
  .vues {
    display: flex;
    gap: 6px;
    margin-left: auto;
  }
  .ecran {
    position: relative;
    overflow: hidden;
    border: 1px solid rgba(118, 222, 255, 0.3);
    background: #040c18;
  }
  .ecran img,
  canvas,
  .toucher {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .ecran img {
    object-fit: fill;
    filter: saturate(0.55) brightness(0.72);
  }
  .toucher {
    padding: 0;
    border: 0;
    background: none;
    cursor: crosshair;
  }
  .point {
    position: absolute;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    box-shadow: 0 0 0 2px rgba(2, 8, 18, 0.7);
    pointer-events: none;
  }
  .superviseur {
    background: #76deff;
  }
  .superviseur.eteint {
    background: #64748b;
  }
  .point.poste {
    background: #5fe0a0;
  }
  .point.colonie {
    width: 11px;
    height: 11px;
    border-radius: 2px;
    background: #fff;
    transform: translate(-50%, -50%) rotate(45deg);
  }
  .pillard {
    position: absolute;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    background: none;
    transform: translate(-50%, -50%);
    cursor: pointer;
  }
  .pillard::before {
    content: '';
    position: absolute;
    inset: 7px;
    border: 2px solid #fff;
    border-radius: 50%;
    background: #ff4848;
    box-shadow: 0 0 10px 3px rgba(255, 72, 72, 0.7);
  }
  .cles {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 18px;
    margin: 0;
    color: #c9dbef;
    font-size: 13px;
  }
  .cles span {
    display: inline-flex;
    align-items: center;
    gap: 7px;
  }
  .cle {
    width: 18px;
    height: 12px;
    border: 1.5px solid transparent;
  }
  .cle.vu {
    background: rgba(67, 160, 220, 0.45);
  }
  .cle.libre {
    background: repeating-linear-gradient(135deg, rgba(255, 181, 71, 0.75) 0 1px, rgba(255, 170, 60, 0.12) 1px 5px);
    border-color: #ffb84d;
  }
  .cle.poste {
    background: rgba(95, 224, 160, 0.25);
    border-color: #5fe0a0;
  }
  .cle.colonie {
    width: 9px;
    height: 9px;
    background: #fff;
    transform: rotate(45deg);
  }
  .cle.pillard-cle {
    width: 12px;
    border: 2px solid #fff;
    border-radius: 50%;
    background: #ff4848;
  }
  .listes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 16px 24px;
  }
  .listes section {
    display: grid;
    align-content: start;
    gap: 6px;
  }
  h4 {
    margin: 0;
    font: 600 13px var(--corps);
    color: #9fb6cf;
  }
  .rang {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  .rang span {
    display: grid;
    min-width: 0;
  }
  .rang small {
    color: #9fb6cf;
    font-size: 12px;
  }
  .note {
    margin: 0;
    color: #9fb6cf;
    font-size: 13px;
  }
  :global(.fd.etroit) .veille .btn {
    min-height: 44px;
  }
</style>
