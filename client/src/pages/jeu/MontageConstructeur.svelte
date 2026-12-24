<script lang="ts">
  // D1628 (Preda, 22/12 : « la première idée ») : le plan de montage du Constructeur, en plein écran. Le joueur donne chaque
  // étape à un bras ; tout ce qui attend se voit sur les pistes. Les règles et les temps viennent du moteur
  // (`moteur/src/montages.rs`), le hall en 3D n'en est que l'image : sans WebGL 2, la photo de l'objet le remplace (D1220).
  import { onDestroy, untrack } from 'svelte';
  import { agirPour, annoncer, deroulerMontage, jeu, nomObjet, plansMontage, proposerMontage, quantiteCourte } from '../../lib/base.svelte';
  import { dureeUsine } from '../../lib/ateliers';
  import { duree, nombre, remplir } from '../../lib/format';
  import { monnaie } from '../../lib/monnaie.svelte';
  import type { Hall, PoseBras } from '../../lib/hall/hall.js';
  import { descendre, qualiteHall, REGLAGES } from '../../lib/hall/qualite';
  import { OUTILS, TRACES } from '../../lib/icones-montage';
  import { BANNIERES, photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import { sonner } from '../../lib/son.svelte';
  import type { Speciale } from '../../lib/speciales';
  import textes from '../../textes/fr.json';
  import type { EtapeMontage } from '../../types/EtapeMontage';
  import type { Ingredient } from '../../types/Ingredient';
  import type { OutilMontage } from '../../types/OutilMontage';
  import type { Prototype } from '../../types/Prototype';
  import type { VueBase } from '../../types/VueBase';
  import EtoilesMontage from './EtoilesMontage.svelte';
  import ImageObjet from './ImageObjet.svelte';

  /** D1636 : `speciale` : un prototype à rendre, avec les bras prêtés ; le plan sauvegardé ne bouge pas. */
  type Props = { vue: VueBase; recette: string; sortie: string; speciale?: Speciale; rendre?: (p: Prototype) => Promise<{ ok: boolean; texte: string }>; fermer: () => void };
  let { vue, recette, sortie, speciale, rendre, fermer }: Props = $props();

  const t = textes.jeu.montage;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.montages.regles;
  const niveau = $derived(vue.etat.batiments.constructeur?.niveau ?? 0);
  const ts = textes.jeu.speciales;
  const suivant = $derived(speciale ? undefined : regles.bras_aux_niveaux.find((n) => n > niveau));

  // --- Le plan -----------------------------------------------------------------------------------
  // svelte-ignore state_referenced_locally
  let bras = $state.raw<string[][]>(speciale ? reprendre(speciale) : (proposerMontage(recette)?.bras ?? [[], []]));
  /** L'essai laissé la dernière fois sur cette commande, sinon des bras vides. */
  function reprendre(s: Speciale): string[][] {
    const vides = Array.from({ length: s.fiche.bras ?? 2 }, (): string[] => []);
    try {
      const garde = JSON.parse(localStorage.getItem(`fondation.speciale.${s.fiche.id}`) ?? 'null') as string[][] | null;
      return garde && garde.length === vides.length && deroulerMontage(recette, { bras: garde }) ? garde : vides;
    } catch {
      return vides;
    }
  }
  const d = $derived(deroulerMontage(recette, { bras })!);
  const etoiles = $derived(speciale ? (d.complet ? speciale.fiche.paliers.filter((p) => d.total * 100 <= p + 1e-6).length : 0) : d.etoiles);
  const etapes = $derived(Object.fromEntries(d.etapes.map((e) => [e.id, e])) as Record<string, EtapeMontage>);
  const placees = $derived(new Set(bras.flat()));
  const reste = $derived(d.etapes.filter((e) => !placees.has(e.id)));
  const usine = $derived(dureeUsine(catalogue, vue, recette));
  const temps = (part: number) => duree(part * usine);
  /** Ce que la largeur des pistes représente. */
  const ech = $derived(Math.max(0.82, d.total * 1.06));
  const pc = (x: number) => `${((x / ech) * 100).toFixed(3)}%`;
  const attente = $derived(d.bras.flat().reduce((s, x) => s + (x.sorte === 'attente' ? x.fin - x.debut : 0), 0));
  const outilsChanges = $derived(d.bras.flat().filter((x) => x.sorte === 'outil').length);
  /** Le temps gagné, en part de ce que gagne le meilleur plan connu : la jauge, où chaque étoile a son trait. */
  const gagne = $derived(d.complet ? Math.max(0, Math.min(1, (1 - d.total) / Math.max(1e-6, 1 - d.meilleur))) : 0);
  const sauve = $derived(vue.etat.plans_montage?.[recette]);
  const sauveTemps = $derived(plansMontage(vue)[recette] ?? null);
  const pareil = $derived(speciale ? etoiles <= speciale.ouverte.etoiles : !!sauve && JSON.stringify(sauve.bras.filter((l) => l.length)) === JSON.stringify(bras.filter((l) => l.length)));
  const pas = $derived.by(() => {
    const s = ech * usine;
    return [60, 120, 300, 600, 900, 1800, 3600, 7200, 14400, 28800, 86400].find((p) => s / p <= (ui.etroit ? 5 : 9)) ?? 172800;
  });

  let sur = $state<string | null>(null);
  let tenue = $state<string | null>(null);
  let cible = $state(-1);
  const detail = $derived(sur ? etapes[sur] : null);
  const liens = $derived(new Set(detail?.apres ?? []));
  /** Le hall compte en « minutes » de démonstration, le moteur en parts du montage d'usine. */
  const cadence = $derived(d.etapes.length * 12);
  const marge = $derived(3 / cadence);
  const fini = $derived(d.total + marge);

  let instant = $state(0);
  let joue = $state(false);
  let monte = $state(false);

  function changer(nouveau: string[][]) {
    bras = nouveau;
    joue = false;
    monte = false;
    instant = fini;
  }
  const retirer = (id: string) => changer(bras.map((l) => l.filter((x) => x !== id)));
  const finDe = (plan: string[][], id: string) => {
    for (const p of deroulerMontage(recette, { bras: plan })?.bras.flat() ?? []) if (p.sorte === 'etape' && p.id === id) return p.fin;
    return Infinity;
  };
  /** Un clic sur une étape : elle va au bras qui la finit le plus tôt. */
  function auPlusTot(id: string) {
    let mieux: { fin: number; plan: string[][] } | null = null;
    for (let b = 0; b < bras.length; b++) {
      const plan = bras.map((l, i) => (i === b ? [...l, id] : l));
      const fin = Math.min(finDe(plan, id), 1e6 + bras[b].length);
      if (!mieux || fin < mieux.fin - 1e-9) mieux = { fin, plan };
    }
    if (mieux) changer(mieux.plan);
  }

  // --- Glisser une étape ---------------------------------------------------------------------------
  let pistes = $state<HTMLElement | null>(null);
  let fantome = $state<{ id: string; x: number; y: number } | null>(null);
  let lacher: (() => void) | null = null;
  function tenir(e: PointerEvent, id: string) {
    if (e.button || lacher) return;
    e.preventDefault();
    const x0 = e.clientX;
    const y0 = e.clientY;
    const avant = bras;
    const deja = placees.has(id);
    const base = bras.map((l) => l.filter((x) => x !== id));
    const milieux = new Map((deroulerMontage(recette, { bras: base })?.bras ?? []).flat().flatMap((p) => (p.sorte === 'etape' ? [[p.id, (p.debut + p.fin) / 2] as const] : [])));
    let bouge = false;
    let vise = '';
    const move = (v: PointerEvent) => {
      if (v.pointerId !== e.pointerId || (!bouge && Math.hypot(v.clientX - x0, v.clientY - y0) < 6)) return;
      bouge = true;
      tenue = id;
      fantome = { id, x: v.clientX, y: v.clientY };
      const lignes = [...(pistes?.children ?? [])].map((p) => p.getBoundingClientRect());
      const b = lignes.findIndex((r) => v.clientY > r.top - 3 && v.clientY < r.bottom + 3 && v.clientX > r.left - 80);
      const ici = b < 0 ? 0 : ((v.clientX - lignes[b].left) / lignes[b].width) * ech;
      const rang = b < 0 ? 0 : base[b].filter((x) => (milieux.get(x) ?? 1e9) < ici).length;
      if (`${b}:${rang}` === vise) return;
      vise = `${b}:${rang}`;
      cible = b;
      changer(b < 0 ? base : base.map((l, i) => (i === b ? [...l.slice(0, rang), id, ...l.slice(rang)] : l)));
    };
    const fin = (v?: PointerEvent) => {
      if (v && v.pointerId !== e.pointerId) return;
      removeEventListener('pointermove', move);
      removeEventListener('pointerup', fin);
      removeEventListener('pointercancel', annuler);
      lacher = fantome = tenue = null;
      cible = -1;
      if (bouge) return;
      if (!deja) return auPlusTot(id);
      const p = d.bras.flat().find((q) => q.sorte === 'etape' && q.id === id);
      if (p) {
        joue = false;
        instant = p.debut + (p.fin - p.debut) * 0.8;
      }
    };
    const annuler = (v?: PointerEvent) => {
      if (v && v.pointerId !== e.pointerId) return;
      if (bouge) changer(avant);
      bouge = true;
      fin();
    };
    lacher = annuler;
    addEventListener('pointermove', move);
    addEventListener('pointerup', fin);
    addEventListener('pointercancel', annuler);
  }
  function regler(e: PointerEvent) {
    const r = e.currentTarget as HTMLElement;
    if (e.type === 'pointerdown') r.setPointerCapture(e.pointerId);
    else if (!r.hasPointerCapture(e.pointerId)) return;
    const c = r.getBoundingClientRect();
    joue = false;
    monte = false;
    instant = Math.max(0, Math.min(d.total, ((e.clientX - c.left) / c.width) * ech));
  }

  // --- Sauvegarder, fermer --------------------------------------------------------------------------
  let refus = $state('');
  async function sauvegarder(): Promise<boolean> {
    if (!d.complet || pareil) return !speciale && pareil;
    const r = await (rendre ? rendre({ sorte: 'plan', plan: { bras } }) : agirPour({ type: 'sauvegarder_montage', recette, plan: { bras } }));
    refus = r.texte;
    if (r.ok) sonner('succes');
    if (r.ok && speciale) void partir();
    return r.ok;
  }
  /** Un plan fini et plus rapide que le sien ne se perd pas en fermant. */
  async function partir() {
    if (speciale) {
      try {
        localStorage.setItem(`fondation.speciale.${speciale.fiche.id}`, JSON.stringify(bras));
      } catch {
        /* Sans mémoire, tant pis. */
      }
    } else if (d.complet && d.total < (sauveTemps?.[0] ?? 1) - 1e-6 && (await sauvegarder())) annoncer({ genre: 'succes', texte: remplir(t.sauve, { nom: nomObjet(sortie), temps: temps(d.total) }) });
    fermer();
  }
  function jouer() {
    if (!d.total) return;
    monte = false;
    if (!joue && instant >= d.total - 1e-3) instant = 0;
    joue = !joue;
  }
  function touche(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const bouton = e.target instanceof HTMLButtonElement;
    if (e.key === 'Escape') {
      if (lacher) lacher();
      else void partir();
    } else if (e.code === 'Space') jouer();
    else if (e.key === 'Enter' && !bouton) void sauvegarder();
    else if (e.key === 's' || e.key === 'S') void sauvegarder();
    else return;
    e.preventDefault();
    e.stopImmediatePropagation();
  }

  // --- Le hall en 3D --------------------------------------------------------------------------------
  let qualite = $state(qualiteHall());
  let toile = $state<HTMLCanvasElement | null>(null);
  let hall = $state.raw<Hall | null>(null);
  let poses = $state.raw<PoseBras[]>([]);
  let demande = 0;
  let avant = 0;
  let mesures: number[] = [];

  $effect(() => {
    const c = toile;
    const q = REGLAGES[qualite];
    if (!c || !q.finesse) return;
    let vivant = true;
    let h: Hall | null = null;
    const perdu = (e: Event) => {
      e.preventDefault();
      if (vivant) qualite = 'image';
    };
    c.addEventListener('webglcontextlost', perdu);
    const oeil = new ResizeObserver(() => dessiner());
    void import('../../lib/hall/hall.js').then((m) => {
      if (!vivant) return;
      h = new m.Hall(c, q.ombre);
      const g = famille;
      if (!h.pret || !g || !h.charger(g, sortie, untrack(() => d.etapes), untrack(() => bras.length))) {
        qualite = 'image';
        return;
      }
      hall = h;
      oeil.observe(c);
    }, () => vivant && (qualite = 'image'));
    return () => {
      vivant = false;
      oeil.disconnect();
      c.removeEventListener('webglcontextlost', perdu);
      hall = null;
      h?.fermer();
    };
  });
  // svelte-ignore state_referenced_locally
  const famille = catalogue.montages.gabarit.find((g) => g.objets.some((m) => { const [a, b] = m.split('*'); return b === undefined ? m === sortie : sortie.length >= a.length + b.length && sortie.startsWith(a) && sortie.endsWith(b); }))?.id;
  /** Le plan tel que le hall le joue. */
  const pourHall = $derived.by(() => {
    const k = cadence;
    return { pistes: d.bras.map((p) => p.map((x) => ({ ...x, debut: x.debut * k, fin: x.fin * k }))), total: d.total * k, allume: d.complet ? d.total * k : Infinity };
  });

  function dessiner() {
    if (!demande) demande = requestAnimationFrame(image);
  }
  function image(ms: number) {
    demande = 0;
    const dt = avant ? (ms - avant) / 1000 : 0;
    avant = ms;
    if (joue) {
      instant += (Math.min(0.25, dt) * d.total) / Math.max(14, (d.total * cadence) / 7.5);
      if (instant >= fini) {
        instant = fini;
        joue = false;
        if (d.complet) {
          monte = true;
          sonner('succes');
        }
      }
      // Trop lent plusieurs fois de suite : un cran de qualité en moins, retenu pour cette machine.
      if (dt > 0 && dt < 1) mesures.push(dt);
      if (mesures.length >= 60) {
        const m = [...mesures].sort((a, b) => a - b)[30];
        mesures = [];
        if (m > 0.045 && qualite !== 'image') qualite = descendre(qualite);
      }
    } else mesures = [];
    try {
      if (hall) poses = hall.dessiner(instant * cadence, pourHall, { surligne: sur, vif: ms / 1000, dpr: Math.min(devicePixelRatio || 1, REGLAGES[qualite].finesse) }) ?? [];
    } catch (e) {
      // La 3D tombe : la photo de l'objet prend sa place, le jeu continue.
      console.error('Hall en 3D arrêté', e);
      qualite = 'image';
    }
    if (joue) dessiner();
    else avant = 0;
  }
  $effect(() => {
    void [hall, pourHall, sur, instant, joue];
    dessiner();
  });
  // svelte-ignore state_referenced_locally
  instant = d.total + 3 / (d.etapes.length * 12);
  onDestroy(() => {
    cancelAnimationFrame(demande);
    lacher?.();
  });

  let tourne: { id: number; x: number; y: number } | null = null;
  function tourner(e: PointerEvent) {
    if (e.type === 'pointerdown') {
      tourne = { id: e.pointerId, x: e.clientX, y: e.clientY };
      toile?.setPointerCapture(e.pointerId);
    } else if (e.type !== 'pointermove') tourne = null;
    else if (tourne?.id === e.pointerId && hall) {
      hall.cam.a -= (e.clientX - tourne.x) * 0.006;
      hall.cam.h = Math.max(0.08, Math.min(1.35, hall.cam.h + (e.clientY - tourne.y) * 0.005));
      tourne = { id: e.pointerId, x: e.clientX, y: e.clientY };
      dessiner();
    }
  }
  function zoomer(e: WheelEvent) {
    e.preventDefault();
    if (!hall) return;
    hall.cam.d = Math.max(2.4, Math.min(9, hall.cam.d * (e.deltaY > 0 ? 1.08 : 0.925)));
    dessiner();
  }

  let bas = $state(0);
  let boite = $state<HTMLElement | null>(null);
  $effect(() => boite?.focus());
  /** Posé sous <body>, hors des cadres flous de la page (qui retiennent un élément « fixed »). */
  function portail(n: HTMLElement) {
    document.body.appendChild(n);
    return { destroy: () => n.remove() };
  }
  /** Les touches ne se montrent pas au téléphone. */
  const cle = (nom: string, touche: string) => (ui.etroit ? nom : `${nom} [${touche}]`);
  /** « 4 × Plaque », « 30 kg Titane ». */
  const combien = (c: Ingredient) => {
    const q = quantiteCourte(c.objet, c.quantite);
    return `${q}${Number.isNaN(Number(q.at(-1))) ? '' : ' ×'} ${nomObjet(c.objet)}`;
  };
  const nomEtapes = (ids: string[]) => ids.map((a) => etapes[a].nom.toLowerCase()).join(', ');
</script>

<svelte:window onkeydowncapture={touche} />

{#snippet trace(o: OutilMontage)}<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d={TRACES[o]} /></svg>{/snippet}
{#snippet carte(e: EtapeMontage)}
  {@render trace(e.outil)}<strong>{e.nom}</strong><time>{temps(e.temps)}</time>
  <small>{t.zones[e.zone]}{#if e.apres.length}{` · ${remplir(t.apres, { liste: nomEtapes(e.apres) })}`}{/if}</small>
{/snippet}

<div class="hall" use:portail bind:this={boite} tabindex="-1" role="dialog" aria-modal="true" aria-label={`${t.titre} : ${nomObjet(sortie)}`} style:--bas="{bas}px">
  {#if REGLAGES[qualite].finesse}
    {#key qualite}
      <canvas bind:this={toile} onpointerdown={tourner} onpointermove={tourner} onpointerup={tourner} onpointercancel={tourner} onwheel={zoomer}></canvas>
    {/key}
    {#if !hall}<p class="ouverture">{t.ouverture}</p>{/if}
  {:else}
    <div class="photo" style:background-image="url({BANNIERES.constructeur})"></div>
    {#if photoObjet(sortie)}<img class="objet" src={photoObjet(sortie)} alt="" style:--fait={Math.max(0.12, Math.min(1, instant / (d.total || 1)) * (placees.size / d.etapes.length))} />{/if}
  {/if}

  {#if hall && instant < d.total}
    <div class="etiquettes">
      {#each poses as p, b (b)}
        {#if p.etape}
          {@const [x, y] = hall.ecran([p.pt[0], p.pt[1] + 0.34, p.pt[2]])}
          <div style="--x:{x}px;--y:{y}px;--c:var(--{p.outil})">{remplir(t.bras, { n: b + 1 })} · {etapes[p.etape.id]?.nom}</div>
        {/if}
      {/each}
    </div>
  {/if}

  <header>
    <h2>{nomObjet(sortie)}</h2>
    <p>{speciale ? `${ts.titre} · ${speciale.client} · ${speciale.demandes.join(' · ')}` : t.titre}{#if suivant}<span>{` · ${remplir(t.bras_suivant, { n: suivant })}`}</span>{/if}</p>
    {#if speciale}<p class="mot">{speciale.qui} : « {speciale.mot} »</p>{/if}
  </header>
  <button class="btn discret fermer" onclick={() => void partir()}>{cle(t.fermer, 'Échap')}</button>

  <div class="verre gauche">
    <p class="sur">{t.etapes}</p>
    <ul>
      {#each reste as e (e.id)}
        <li>
          <button
            class="piece"
            class:tard={!e.apres.every((a) => placees.has(a))}
            style="--c:var(--{e.outil})"
            onpointerdown={(v) => tenir(v, e.id)}
            onclick={(v) => v.detail === 0 && auPlusTot(e.id)}
            onpointerenter={() => (sur = e.id)}
            onpointerleave={() => (sur = null)}>{@render carte(e)}</button
          >
        </li>
      {:else}
        <li class="vide">{t.tout_place}</li>
      {/each}
    </ul>
  </div>

  <div class="verre droite">
    <div class="temps" class:incomplet={!d.complet}>{d.total ? temps(d.total) : '—'}</div>
    <div class="note"><EtoilesMontage n={etoiles} taille={22} /></div>
    {#if speciale}
      <ol class="paliers">
        {#each speciale.fiche.paliers as p, i (i)}
          <li class:pris={etoiles > i}><EtoilesMontage n={i + 1} taille={13} /><span>{i < 2 ? remplir(ts.au_plus, { v: temps(p / 100) }) : temps(p / 100)}</span><b>{speciale.ouverte.etoiles > i ? ts.payee : `${nombre(speciale.gains[i])} ${monnaie.sigle}`}</b></li>
        {/each}
      </ol>
    {:else}
    <div class="jauge">
      <i style:width="{gagne * 100}%"></i>
      {#each regles.etoiles as p, i (i)}<b style:left="{p * 100}%" class:pris={d.complet && d.etoiles > i}></b>{/each}
    </div>
    {/if}
    <dl>
      {#if !speciale}<div><dt>{t.usine}</dt><dd>{temps(1)}</dd></div>{/if}
      <div class="gagne">
        <dt>{d.complet && !speciale ? t.gain : t.placees}</dt>
        <dd class:ok={d.complet && d.total < 1}>
          {#if !d.complet || speciale}{remplir(t.places, { n: placees.size, total: d.etapes.length })}{:else}{temps(Math.max(0, 1 - d.total))} · {nombre(Math.max(0, 1 - d.total) * 100)} %{/if}
        </dd>
      </div>
      <div><dt>{t.arret}</dt><dd class:att={attente > 1e-6}>{temps(attente)}</dd></div>
      <div><dt>{t.changements}</dt><dd>{outilsChanges} × {temps(d.changement)}</dd></div>
      {#if !speciale}<div><dt>{t.garde}</dt><dd>{sauveTemps ? temps(sauveTemps[0]) : t.garde_non}</dd></div>{/if}
    </dl>
    <div class="boutons">
      <button class="btn plein" disabled={!d.complet || pareil || jeu.occupe} onclick={() => void sauvegarder()}>{speciale ? cle(ts.rendre, 'S') : pareil ? t.sauvegarde : cle(t.sauvegarder, 'S')}</button>
      <button class="btn" disabled={!d.total} onclick={jouer}>{cle(joue ? t.pause : t.voir, 'Espace')}</button>
      <button class="btn discret vider" disabled={!placees.size} onclick={() => changer(bras.map(() => []))}>{t.vider}</button>
    </div>
    {#if refus}<p class="refus" role="alert">{refus}</p>{/if}
    {#if detail}
      <div class="detail" style="--c:var(--{detail.outil})">
        <p>{@render trace(detail.outil)}<b>{detail.nom}</b> {t.outils[detail.outil].toLowerCase()}</p>
        {#if detail.composants.length}
          <ul>
            {#each detail.composants as c (c.objet)}<li><ImageObjet objet={c.objet} taille={30} /><span>{combien(c)}</span></li>{/each}
          </ul>
        {:else}<small>{t.rien}</small>{/if}
      </div>
    {:else}
      <div class="outils">{#each OUTILS as o (o)}<span style="--c:var(--{o})">{@render trace(o)}{t.outils[o]}</span>{/each}</div>
    {/if}
  </div>

  <div class="verre plan" bind:offsetHeight={bas}>
    <div class="regle" role="slider" tabindex="-1" aria-label={t.regle} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((instant / (d.total || 1)) * 100)} onpointerdown={regler} onpointermove={regler}>
      {#each { length: Math.floor((ech * 0.97 * usine) / pas) + 1 } as _, i (i)}
        <span style:left={pc((i * pas) / usine)}>{i ? duree(i * pas) : '0'}</span><i style:left={pc((i * pas) / usine)}></i>
      {/each}
    </div>
    <div class="pistes" bind:this={pistes}>
      {#each d.bras as piste, b (b)}
        {@const bout = piste.at(-1)?.fin ?? 0}
        <div class="piste" class:cible={cible === b}>
          <span class="nom" data-n={b + 1}>{remplir(t.bras, { n: b + 1 })}</span>
          {#each piste as x (x.sorte === 'etape' ? x.id : `${x.sorte}${x.debut}`)}
            {#if x.sorte === 'outil'}
              <div class="outil" title={remplir(t.changement, { nom: t.outils[x.outil] })} style="left:{pc(x.debut)};width:{pc(x.fin - x.debut)};--c:var(--{x.outil})">{@render trace(x.outil)}</div>
            {:else if x.sorte === 'attente'}
              {@const quoi = x.zone ? remplir(t.pris, { zone: t.zones[x.zone] }) : remplir(t.attend, { nom: etapes[x.etape ?? '']?.nom.toLowerCase() ?? '' })}
              <div class="trou" title={x.zone ? remplir(t.attend_zone, { zone: t.zones[x.zone] }) : quoi} style="left:{pc(x.debut)};width:{pc(x.fin - x.debut)}">{(x.fin - x.debut) / ech > (ui.etroit ? 0.15 : 0.07) ? quoi : ''}</div>
            {:else}
              {@const e = etapes[x.id]}
              <div
                class="pose"
                class:tenue={tenue === x.id}
                class:lien={liens.has(x.id)}
                role="button"
                tabindex="0"
                title={remplir(t.retirer, { nom: e.nom })}
                style="left:{pc(x.debut)};width:{pc(x.fin - x.debut)};--c:var(--{e.outil})"
                onpointerdown={(v) => tenir(v, x.id)}
                onpointerenter={() => (sur = x.id)}
                onpointerleave={() => (sur = null)}
                oncontextmenu={(v) => (v.preventDefault(), retirer(x.id))}
                onkeydown={(v) => (v.key === 'Delete' || v.key === 'Backspace') && retirer(x.id)}
              >
                <strong>{e.nom}</strong><small>{t.zones[e.zone]}{(x.fin - x.debut) / ech > 0.1 ? ` · ${temps(e.temps)}` : ''}</small>
              </div>
            {/if}
          {/each}
          {#each d.bloques[b] as id, i (id)}
            {@const e = etapes[id]}
            {@const manque = e.apres.find((a) => !placees.has(a))}
            <div
              class="pose bloquee"
              role="button"
              tabindex="0"
              style="left:{pc(bout + ech * (0.01 + i * 0.13))};width:12%;--c:var(--{e.outil})"
              onpointerdown={(v) => tenir(v, id)}
              onpointerenter={() => (sur = id)}
              onpointerleave={() => (sur = null)}
              oncontextmenu={(v) => (v.preventDefault(), retirer(id))}
              onkeydown={(v) => (v.key === 'Delete' || v.key === 'Backspace') && retirer(id)}
            >
              <strong>{e.nom}</strong><small>{manque ? remplir(t.manque, { nom: etapes[manque].nom.toLowerCase() }) : t.bloque}</small>
            </div>
          {/each}
        </div>
      {/each}
    </div>
    <div class="glissiere"><div class="curseur" style:left={pc(Math.min(instant, d.total))}></div></div>
  </div>

  {#if monte}
    <div class="monte"><b>{nomObjet(sortie)}</b><span>{remplir(t.monte_en, { temps: temps(d.total) })}</span></div>
  {/if}
  {#if fantome}
    {@const e = etapes[fantome.id]}
    <div class="piece fantome" style="left:{fantome.x - 30}px;top:{fantome.y - 22}px;--c:var(--{e.outil})">{@render carte(e)}</div>
  {/if}
</div>

<style>
  .hall {
    --soudure: #ffb547;
    --vissage: #43d1ff;
    --levage: #9fb6cf;
    --cablage: #b998ff;
    --lisere: rgba(120, 190, 255, 0.2);
    --lisere-fort: rgba(120, 190, 255, 0.38);
    --discret: #7c98b8;
    position: fixed;
    inset: 0;
    z-index: 900;
    overflow: hidden;
    background: #02060e;
    color: #e8f3ff;
    font: 400 15px/1.4 var(--corps);
    outline: none;
  }
  .hall :global(*) {
    box-sizing: border-box;
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
    cursor: grab;
    touch-action: none;
  }
  canvas:active {
    cursor: grabbing;
  }
  .photo {
    position: absolute;
    inset: 0;
    background-position: center;
    background-size: cover;
    filter: brightness(0.35);
  }
  .objet {
    position: absolute;
    left: 50%;
    top: calc((100% - var(--bas)) / 2 + 20px);
    width: min(44vw, 560px);
    max-height: 46vh;
    object-fit: cover;
    transform: translate(-50%, -50%);
    border: 1px solid var(--lisere-fort);
    filter: brightness(calc(0.2 + 0.8 * var(--fait))) saturate(var(--fait));
  }
  .ouverture {
    position: absolute;
    left: 50%;
    top: 40%;
    transform: translateX(-50%);
    color: var(--discret);
  }
  header {
    position: absolute;
    left: 50%;
    top: 14px;
    width: min(760px, calc(100% - 600px));
    transform: translateX(-50%);
    text-align: center;
    pointer-events: none;
    text-shadow: 0 1px 10px #000;
  }
  h2 {
    margin: 0;
    font: 700 30px/1.05 var(--titre);
    letter-spacing: 0.05em;
    text-transform: uppercase;
    text-wrap: balance;
  }
  header p {
    margin: 4px 0 0;
    color: #a9c3e0;
    font-size: 14px;
  }
  .btn {
    padding: 9px 12px;
    border: 1px solid #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
    font: 700 14px var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .btn:hover:not(:disabled) {
    background: rgba(67, 209, 255, 0.24);
  }
  .btn.plein {
    background: #43d1ff;
    color: #03101c;
  }
  .btn.plein:hover:not(:disabled) {
    background: #7fe0ff;
  }
  .btn:disabled {
    opacity: 0.45;
    cursor: default;
    border-color: var(--lisere-fort);
  }
  .btn.plein:disabled {
    background: none;
    color: #e8f3ff;
  }
  .btn.discret {
    border-color: var(--lisere-fort);
    background: none;
    color: #a9c3e0;
    font-size: 13px;
    padding: 7px 11px;
  }
  .btn.fermer {
    position: absolute;
    right: 16px;
    top: 14px;
    background: rgba(4, 10, 22, 0.82);
  }
  .btn:focus-visible,
  .pose:focus-visible,
  .piece:focus-visible {
    outline: 2px solid #43d1ff;
    outline-offset: 2px;
  }
  .verre {
    position: absolute;
    padding: 14px;
    border: 1px solid var(--lisere);
    background: rgba(4, 10, 22, 0.82);
  }
  .gauche {
    left: 16px;
    top: 14px;
    width: 268px;
    max-height: calc(100% - var(--bas) - 28px);
    display: flex;
    flex-direction: column;
  }
  .droite {
    right: 16px;
    top: 58px;
    width: 268px;
    max-height: calc(100% - var(--bas) - 72px);
    overflow: auto;
    scrollbar-width: thin;
  }
  .sur {
    margin: 0 0 8px;
    color: var(--discret);
    font: 600 13px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-height: 0;
    margin: 0;
    padding: 0;
    overflow: auto;
    list-style: none;
    scrollbar-width: thin;
  }
  .piece {
    display: grid;
    grid-template-columns: 22px 1fr auto;
    gap: 1px 8px;
    align-items: center;
    width: 100%;
    padding: 4px 9px;
    border: 1px solid var(--lisere);
    border-left: 3px solid var(--c);
    background: rgba(120, 190, 255, 0.05);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .piece:hover {
    border-color: var(--lisere-fort);
    border-left-color: var(--c);
    background: rgba(120, 190, 255, 0.11);
  }
  .piece.tard {
    opacity: 0.6;
  }
  .piece :global(svg) {
    grid-row: span 2;
    width: 20px;
    height: 20px;
    color: var(--c);
  }
  .piece strong {
    font: 600 15px/1.15 var(--titre);
  }
  .piece time {
    color: #a9c3e0;
    font: 400 13px var(--mono);
    white-space: nowrap;
  }
  .piece small {
    grid-column: 2 / 4;
    overflow: hidden;
    color: var(--discret);
    font-size: 12.5px;
    line-height: 1.2;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fantome {
    position: fixed;
    z-index: 9;
    width: 230px;
    background: rgba(10, 21, 37, 0.95);
    pointer-events: none;
  }
  .vide {
    color: var(--discret);
    font-size: 14px;
  }
  .temps {
    font: 700 44px/1 var(--titre);
  }
  .temps.incomplet {
    color: var(--discret);
  }
  .note {
    margin-top: 6px;
  }
  header .mot {
    font-style: italic;
    color: #ffdf9e;
  }
  .paliers {
    display: flex;
    flex-direction: column;
    gap: 5px;
    margin: 0 0 8px;
    padding: 0;
    list-style: none;
    font: 13px var(--corps);
    color: #c9dbef;
  }
  .paliers li {
    display: grid;
    grid-template-columns: 42px 1fr auto;
    align-items: baseline;
    gap: 6px;
    padding: 4px 6px;
    white-space: nowrap;
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  .paliers .pris {
    border-color: #5fe0a0;
    background: rgba(95, 224, 160, 0.1);
  }
  .paliers b {
    font: 600 13px var(--mono);
    color: #ffcf7a;
  }
  .jauge {
    position: relative;
    height: 6px;
    margin: 10px 0 8px;
    background: rgba(120, 190, 255, 0.14);
  }
  .jauge i {
    position: absolute;
    inset: 0 auto 0 0;
    background: #5fe0a0;
    transition: width 0.2s;
  }
  .jauge b {
    position: absolute;
    top: -3px;
    bottom: -3px;
    width: 2px;
    background: rgba(255, 207, 90, 0.55);
  }
  .jauge b.pris {
    background: #ffcf5a;
  }
  dl {
    margin: 0;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 2px 0;
    color: #a9c3e0;
    font-size: 14px;
  }
  dd {
    margin: 0;
    color: #e8f3ff;
    font: 400 14px var(--mono);
    white-space: nowrap;
  }
  dd.ok {
    color: #5fe0a0;
  }
  dd.att {
    color: #ffb547;
  }
  .boutons {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 10px;
  }
  .refus {
    margin: 8px 0 0;
    color: #ff8a8a;
    font-size: 13px;
  }
  .outils,
  .detail {
    margin-top: 12px;
    padding-top: 10px;
    border-top: 1px solid var(--lisere);
    color: #a9c3e0;
    font-size: 13px;
  }
  .outils {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 3px 8px;
  }
  .outils span,
  .detail p {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .outils :global(svg),
  .detail :global(svg) {
    width: 16px;
    height: 16px;
    flex: none;
    color: var(--c);
  }
  .detail p {
    margin: 0 0 6px;
  }
  .detail b {
    color: #e8f3ff;
  }
  .detail li {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .plan {
    left: 0;
    right: 0;
    bottom: 0;
    padding: 0 16px 12px;
    border-width: 1px 0 0;
  }
  .regle {
    position: relative;
    height: 26px;
    margin-left: 74px;
    cursor: ew-resize;
    touch-action: none;
    outline: none;
  }
  .regle span {
    position: absolute;
    bottom: 4px;
    transform: translateX(-50%);
    color: var(--discret);
    font: 400 12.5px var(--mono);
    white-space: nowrap;
    pointer-events: none;
  }
  .regle i {
    position: absolute;
    bottom: 0;
    width: 1px;
    height: 4px;
    background: var(--lisere-fort);
    pointer-events: none;
  }
  .piste {
    position: relative;
    height: 50px;
    margin: 0 0 5px 74px;
    border: 1px solid var(--lisere);
    background: rgba(120, 190, 255, 0.045);
  }
  .piste.cible {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.08);
  }
  .nom {
    position: absolute;
    left: -74px;
    top: 0;
    bottom: 0;
    display: flex;
    align-items: center;
    width: 66px;
    color: #a9c3e0;
    font: 600 15px var(--titre);
    letter-spacing: 0.04em;
  }
  .pose,
  .trou,
  .outil {
    position: absolute;
    top: 3px;
    bottom: 3px;
    overflow: hidden;
    transition:
      left 0.16s,
      width 0.16s;
  }
  .pose {
    padding: 3px 6px;
    border: 1px solid var(--lisere-fort);
    border-left: 3px solid var(--c);
    background: linear-gradient(rgba(16, 32, 52, 0.95), rgba(10, 21, 37, 0.95));
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .pose strong,
  .pose small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pose strong {
    font: 600 14px/1.2 var(--titre);
  }
  .pose small {
    color: #a9c3e0;
    font: 400 12px/1.25 var(--mono);
  }
  .pose:hover,
  .pose.lien {
    border-color: #43d1ff;
    border-left-color: var(--c);
  }
  .pose.tenue {
    border-style: dashed;
    opacity: 0.6;
  }
  .pose.bloquee {
    border-color: #ff5f5f;
  }
  .pose.bloquee small {
    color: #ff8a8a;
  }
  .trou {
    padding: 4px 5px;
    background: repeating-linear-gradient(-45deg, transparent 0 5px, rgba(255, 181, 71, 0.13) 5px 7px);
    color: #ffb547;
    font: 400 12px/1.2 var(--corps);
  }
  .outil {
    display: grid;
    place-items: center;
    background: rgba(120, 190, 255, 0.07);
    color: var(--c);
  }
  .outil :global(svg) {
    width: 15px;
    height: 15px;
  }
  .glissiere {
    position: absolute;
    left: 90px;
    right: 16px;
    top: 20px;
    bottom: 12px;
    pointer-events: none;
  }
  .curseur {
    position: absolute;
    top: 0;
    bottom: 0;
    border-left: 1px solid #e8f3ff;
  }
  .curseur::before {
    content: '';
    position: absolute;
    top: -3px;
    left: -6px;
    border: 6px solid transparent;
    border-top: 7px solid #e8f3ff;
    border-bottom: 0;
  }
  .etiquettes {
    position: absolute;
    inset: 0;
    overflow: hidden;
    pointer-events: none;
  }
  /* Une étiquette ne passe ni sur les panneaux ni sur le titre : elle s'arrête à leur bord. */
  .etiquettes div {
    position: absolute;
    left: clamp(var(--bord, 375px), var(--x), calc(100% - var(--bord, 375px)));
    top: max(118px, var(--y));
    transform: translate(-50%, -100%);
    padding: 2px 8px;
    border-left: 2px solid var(--c);
    background: rgba(4, 10, 22, 0.72);
    font: 600 14px var(--titre);
    letter-spacing: 0.04em;
    white-space: nowrap;
  }
  .monte {
    position: absolute;
    left: 50%;
    top: calc((100% - var(--bas)) * 0.8);
    width: calc(100% - 620px);
    transform: translate(-50%, -50%);
    text-align: center;
    text-shadow:
      0 2px 18px #000,
      0 0 4px #000;
    pointer-events: none;
    animation: monte 0.7s ease-out;
  }
  .monte b {
    display: block;
    font: 700 46px/1 var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .monte span {
    color: #43d1ff;
    font: 400 18px var(--mono);
  }
  @keyframes monte {
    from {
      opacity: 0;
      translate: 0 14px;
    }
  }
  @media (max-width: 1100px), (max-height: 700px) {
    .etiquettes {
      --bord: 320px;
    }
    .gauche,
    .droite {
      width: 226px;
      padding: 10px;
    }
    header {
      width: calc(100% - 500px);
    }
    h2 {
      font-size: 24px;
    }
    .temps {
      font-size: 36px;
    }
    .outils {
      display: none;
    }
    .monte b {
      font-size: 34px;
    }
  }
  @media (max-width: 760px) {
    .etiquettes {
      --bord: 90px;
    }
    header {
      left: 10px;
      top: calc(8px + env(safe-area-inset-top, 0px));
      width: calc(100% - 130px);
      transform: none;
      text-align: left;
    }
    h2 {
      font-size: 20px;
    }
    header p {
      overflow: hidden;
      font-size: 13px;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    /* La réplique est déjà sur la carte de la commande. */
    header p span,
    header .mot {
      display: none;
    }
    .paliers {
      grid-column: 1 / -1;
      margin: 2px 0 4px;
    }
    .btn.fermer {
      right: 8px;
      top: calc(8px + env(safe-area-inset-top, 0px));
      min-height: 44px;
    }
    .gauche {
      left: 6px;
      right: 6px;
      top: auto;
      bottom: calc(var(--bas) + 6px);
      width: auto;
      max-height: none;
      padding: 8px;
    }
    .gauche ul {
      flex-direction: row;
      overflow-x: auto;
    }
    .gauche li {
      flex: 0 0 172px;
    }
    .gauche .piece {
      min-height: 48px;
      touch-action: pan-x;
    }
    .gauche .vide {
      flex: 1;
    }
    .sur {
      display: none;
    }
    .droite {
      left: 6px;
      right: 6px;
      top: calc(64px + env(safe-area-inset-top, 0px));
      display: grid;
      grid-template-columns: auto 1fr;
      gap: 2px 12px;
      align-items: center;
      width: auto;
      padding: 8px 10px;
    }
    .temps {
      font-size: 28px;
    }
    .note {
      margin: 0;
    }
    .jauge {
      grid-column: 1 / -1;
      margin: 5px 0;
    }
    dl {
      grid-column: 1 / -1;
    }
    dl div:not(.gagne) {
      display: none;
    }
    .boutons {
      grid-column: 1 / -1;
      flex-direction: row;
      margin-top: 2px;
    }
    .boutons .btn {
      flex: 1;
      min-height: 44px;
      font-size: 13px;
    }
    .boutons .vider {
      flex: 0 0 auto;
    }
    .detail {
      display: none;
    }
    .plan {
      padding: 0 8px calc(8px + env(safe-area-inset-bottom, 0px));
    }
    .regle,
    .piste {
      margin-left: 26px;
    }
    .glissiere {
      left: 34px;
      right: 8px;
    }
    .nom {
      left: -24px;
      width: 22px;
      font-size: 0;
    }
    .nom::after {
      content: attr(data-n);
      font-size: 15px;
    }
    .piste {
      height: 46px;
    }
    .pose {
      padding: 3px 3px 3px 4px;
    }
    .pose strong {
      font-size: 12.5px;
      line-height: 32px;
      text-overflow: clip;
    }
    .pose small {
      display: none;
    }
    .monte {
      width: 92%;
      top: 45%;
    }
  }
</style>
