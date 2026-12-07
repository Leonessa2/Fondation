<script lang="ts">
  // La vue Espace (D569, maquette « Vue Espace ») : le secteur Hélia en 3D, ses trois systèmes, leurs
  // planètes et portes de saut. Elle s'ouvre sur la planète du sujet choisi dans la colonne (la base,
  // une flotte, une Métropole : tous sur Teide pour l'instant). « Vue surface » mène à la carte du sujet.
  import { onMount, untrack } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { cheminSurface, cheminVue, PLANETES, type Sujet } from '../../lib/ecrans';
  import { Systeme, type ValeursEspace } from '../../lib/espace/systeme';
  import { escale, flottesFormees, nomFlotte } from '../../lib/flottes';
  import { remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import { nomVille } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, sujet }: { vue: VueBase; sujet: Sujet } = $props();

  const t = textes.jeu.espace;

  let cadre = $state<HTMLDivElement | null>(null);
  let toile = $state<HTMLCanvasElement | null>(null);
  let fiche = $state<HTMLElement | null>(null);
  let v = $state<ValeursEspace | null>(null);
  let moteur = $state<Systeme | null>(null);

  /** Le nom du sujet, pour la fiche de sa planète. */
  const nomSujet = $derived(
    sujet.genre === 'flotte'
      ? nomFlotte(vue, sujet.numero)
      : sujet.genre === 'metropole'
        ? nomVille(sujet.ville ?? vue.etat.metropole)
        : jeu.nom,
  );

  /** Une flotte en saut ou en escale n'est plus sur la planète du colon (D600). */
  const enSaut = $derived(sujet.genre === 'flotte' && !!vue.etat.flottes[sujet.numero]?.saut);

  /** La planète choisie dans la vue (son identifiant : teide, meride…). */
  const choisie = $derived(v && moteur ? (moteur.state.sel ?? '') : '');

  /** La caméra suit la planète du sujet : celle du colon, où tout se trouve pour l'instant (D684). */
  function centrer() {
    if (moteur === null) return;
    moteur.chezSoi = jeu.planete;
    moteur.follow = jeu.planete;
    moteur.focus = 'helia';
    moteur.camT.dist = 420;
    moteur.setState({ sel: jeu.planete, sys: 'helia' });
  }

  onMount(() => {
    if (cadre === null || toile === null || fiche === null) return;
    const m = new Systeme({});
    m.wrap = cadre;
    m.cv = toile;
    m.card = fiche;
    m.changed = () => (v = m.renderVals());
    m.componentDidMount();
    moteur = m;
    centrer();
    v = m.renderVals();
    return () => {
      m.componentWillUnmount();
      moteur = null;
    };
  });

  // Les flottes en saut (D600) : une route animée entre la planète du colon et celle visée, avec leur nom.
  $effect(() => {
    if (moteur === null) return;
    const decalage = vue.maintenant - Date.now() / 1000;
    const planetes = jeu.catalogue!.metropole.planete;
    moteur.routes = flottesFormees(vue).flatMap(({ numero, flotte }) => {
      const s = flotte.saut;
      if (!s || s.raid || escale(flotte, vue.maintenant)) return [];
      const ailleurs = planetes.find((p) => p.villes.includes(s.ville))?.id;
      if (!ailleurs) return [];
      const label = remplir(s.retour ? t.saut_retour : t.saut_vers, { nom: nomFlotte(vue, numero), ville: nomVille(s.ville) });
      return [{ de: s.retour ? ailleurs : jeu.planete, vers: s.retour ? jeu.planete : ailleurs, depart: s.depart, arrivee: s.arrivee, decalage, label }];
    });
  });

  // Choisir une autre possession dans la colonne recentre la vue sur elle.
  $effect(() => {
    void JSON.stringify(sujet);
    untrack(centrer);
  });
</script>

<div class="espace" bind:this={cadre} style:cursor={v?.cursor ?? 'grab'}>
  <canvas bind:this={toile}></canvas>
  <div class="voile" aria-hidden="true"></div>

  {#if v}
    <div class="barre" title={t.aide}>
      <span class="secteur">{t.secteur}</span>
      <span class="sep" aria-hidden="true"></span>
      <span class="horloge">{v.clock}</span>
      <button class="lecture" aria-label={moteur?.state.playing ? t.pause : t.reprendre} onclick={v.togglePlay}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d={v.playIcon} /></svg>
      </button>
      <button class="mot" onclick={() => { v?.resetView(); centrer(); }}>{t.recadrer}</button>
    </div>

    <div class="systemes" role="tablist" aria-label={t.systemes}>
      {#each v.systems as s (s.n)}
        <button role="tab" aria-selected={s.on} class:on={s.on} style:border-bottom-color={s.on ? s.c : 'transparent'} title={s.tip} onclick={s.go}>
          <span class="point" style:background={s.c} style:box-shadow="0 0 6px {s.c}"></span>{s.n}
        </button>
      {/each}
    </div>
  {/if}

  <!-- La fiche suit la planète choisie : le moteur la déplace lui-même (transform). -->
  <aside class="fiche" bind:this={fiche} aria-label={t.fiche} style:display={v?.cardDisp === 'none' ? 'none' : 'flex'} style:border-left-color={v?.pl.color}>
    {#if v}
      <div class="tete"><h2>{v.pl.name}</h2><span style:color={v.pl.color}>{v.pl.tag}</span></div>
      {#if choisie === jeu.planete && !enSaut}<p class="ici">{remplir(t.ici, { nom: nomSujet })}</p>{/if}
      <p class="info">{v.pl.info}</p>
      <div class="lignes">
        {#each v.pl.rows as r, i (i)}
          <span>{r.k} <b style:color={r.c}>{r.v}</b></span>
        {/each}
      </div>
      <div class="actions">
        <button class="suivre" onclick={v.followSel}>{t.suivre}</button>
        {#if choisie === jeu.planete}
          <Lien vers={cheminVue('planete', sujet)} classe="surface">{t.vue_surface}</Lien>
        {:else if PLANETES.includes(choisie)}
          <!-- Les autres planètes se visitent (D570) : leur surface, sans y agir. -->
          <Lien vers={cheminSurface(choisie)} classe="surface">{t.vue_surface}</Lien>
        {:else}
          <span class="surface ferme">{v.pl.link ? t.bientot : v.pl.btn}</span>
        {/if}
      </div>
    {/if}
  </aside>
</div>

<style>
  .espace {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: #010309;
    touch-action: none;
    user-select: none;
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
  }
  .voile {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background:
      linear-gradient(180deg, rgba(1, 3, 9, 0.55), transparent 90px),
      radial-gradient(ellipse at 42% 50%, transparent 52%, rgba(1, 3, 9, 0.78) 100%);
  }
  /* Le décor passe sous la colonne des vues (Rail) : les outils commencent après elle. */
  .barre,
  .systemes {
    position: absolute;
    left: 74px;
    display: flex;
    align-items: center;
    background: rgba(4, 10, 22, 0.62);
    backdrop-filter: blur(10px);
    border: 1px solid rgba(120, 190, 255, 0.12);
  }
  .barre {
    top: 14px;
    gap: 2px;
    height: 36px;
    padding: 0 4px 0 10px;
  }
  .secteur {
    font: 700 13px var(--titre);
    letter-spacing: 3px;
    color: #c9dbef;
    text-transform: uppercase;
  }
  .sep {
    width: 1px;
    height: 18px;
    margin: 0 8px;
    background: rgba(120, 190, 255, 0.15);
  }
  .horloge {
    min-width: 70px;
    font: 13px var(--mono);
    color: #9fdcff;
  }
  .lecture {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 0;
    background: transparent;
    color: #43d1ff;
    cursor: pointer;
  }
  .mot {
    height: 30px;
    padding: 0 8px;
    border: 0;
    background: transparent;
    color: #8fb0d3;
    font: 600 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .mot:hover {
    color: #e8f3ff;
  }
  .systemes {
    top: 56px;
  }
  .systemes button {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 11px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: #9fb6d2;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    cursor: pointer;
  }
  .systemes button.on {
    background: rgba(67, 209, 255, 0.1);
    color: #e8f3ff;
  }
  .point {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .fiche {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 2;
    width: 250px;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    transform: translate(-600px, -600px);
    background: rgba(4, 10, 22, 0.66);
    backdrop-filter: blur(14px);
    border: 1px solid rgba(120, 190, 255, 0.14);
    border-left: 2px solid #43d1ff;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
  }
  .tete {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .tete h2 {
    font: 700 20px var(--titre);
    letter-spacing: 4px;
  }
  .tete span {
    font: 600 10px var(--titre);
    letter-spacing: 2px;
  }
  .ici {
    font: 600 12px var(--corps);
    color: #43d1ff;
  }
  .info {
    font-size: 12px;
    line-height: 1.45;
    color: #a9bfd8;
  }
  .lignes {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    font-size: 12px;
    color: #8fb0d3;
  }
  .lignes b {
    font-weight: 600;
  }
  .actions {
    display: flex;
    gap: 6px;
    margin-top: 2px;
  }
  .suivre,
  .actions :global(.surface) {
    flex: 1;
    height: 32px;
    display: flex;
    align-items: center;
    justify-content: center;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    text-decoration: none;
  }
  .suivre {
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: transparent;
    color: #e8f3ff;
    cursor: pointer;
  }
  .actions :global(.surface) {
    background: #43d1ff;
    border: 1px solid #43d1ff;
    color: #03101c;
  }
  .actions .surface.ferme {
    background: transparent;
    border-color: rgba(120, 190, 255, 0.2);
    color: #6f88ad;
  }
  @media (max-width: 900px) {
    .barre,
    .systemes {
      left: 10px;
    }
  }
</style>
