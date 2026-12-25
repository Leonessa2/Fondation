<script lang="ts" module>
  import type { GesteTournee } from '../../types/GesteTournee';

  /** La tournée qu'on compose reste là quand on change d'onglet. */
  const brouillon = $state<{ gestes: GesteTournee[] }>({ gestes: [] });
</script>

<script lang="ts">
  // D1859 : les tournées du train. À gauche, le carnet de l'État ; à droite, le plan des lignes et la tournée : ses arrêts dans
  // l'ordre, le train tel qu'il repart de chacun. On touche une demande pour la prendre ; on avance ou recule un geste avec
  // les flèches (ou à la souris). Le moteur calcule tout : une tournée impossible ne se compose pas.
  import { onMount, untrack } from 'svelte';
  import { api } from '../../lib/api';
  import { demander, essayerTournee, jeu, libelleQuantite, ligneReguliere, ouvrirCarnet } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { DemandeTournee } from '../../types/DemandeTournee';
  import type { OffreEscorte } from '../../types/OffreEscorte';
  import type { PlanTournee } from '../../types/PlanTournee';
  import type { VueBase } from '../../types/VueBase';
  import ImageObjet from './ImageObjet.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.tournees;
  const refusTextes: Record<string, string> = textes.jeu.refus;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.ligues.tournees;
  const carte = catalogue.carte;

  const train = $derived(vue.etat.train ?? null);
  const enCours = $derived(vue.etat.tournee ?? null);
  const demandes = $derived(vue.etat.carnet_fret?.demandes ?? []);
  const coupes = $derived(vue.etat.carnet_fret?.coupes ?? []);
  const places = $derived(regles.carnet + Math.floor((vue.etat.batiments.gare?.niveau ?? 0) / regles.carnet_tous_les));
  const suivante = $derived(vue.etat.carnet_fret?.suivante_le ?? 0);
  const occupe = $derived(train !== null && train.libre_a > vue.maintenant);
  const gestes = $derived(brouillon.gestes);
  const prises = $derived(new Set(gestes.map((g) => g.demande)));

  onMount(() => void ouvrirCarnet());
  // Le train rentré, de nouvelles demandes attendent.
  let roulait = false;
  $effect(() => {
    const roule = enCours !== null;
    if (roulait && !roule) void ouvrirCarnet();
    roulait = roule;
  });
  // Une demande partie du carnet quitte la tournée.
  const connues = $derived(demandes.map((x) => x.id).join());
  $effect(() => {
    const ids = new Set(connues.split(',').map(Number));
    untrack(() => {
      if (brouillon.gestes.some((g) => !ids.has(g.demande))) brouillon.gestes = brouillon.gestes.filter((g) => ids.has(g.demande));
    });
  });

  const lettre = (id: number) => String.fromCharCode(65 + (id % 26));
  const teinte = (id: number) => `hsl(${Math.round((id * 137.5) % 360)} 62% 64%)`;
  const parId = $derived(new Map(demandes.map((x) => [x.id, x])));
  const lieu = (g: GesteTournee) => {
    const x = parId.get(g.demande);
    return x ? (g.livrer ? x.vers : x.de) : '';
  };

  // Recalculée seulement quand quelque chose change, pas à chaque seconde.
  const cle = $derived(JSON.stringify([gestes, connues, train?.gare, train?.wagons, train?.carburant_kg, coupes, (vue.etat.abonnement_lignes ?? 0) > vue.maintenant]));
  const plan = $derived.by((): PlanTournee | null => (cle !== '' && gestes.length > 0 ? (essayerTournee(untrack(() => $state.snapshot(brouillon.gestes)))?.plan ?? null) : null));
  const livraison = $derived(new Map(plan?.livraisons.map((l) => [l.demande, l]) ?? []));
  const net = $derived(plan ? plan.paie_tx - plan.peage_tx - plan.carburant_tx : 0);

  let refus = $state('');
  function poser(essai: GesteTournee[]): boolean {
    if (essai.length === 0) {
      brouillon.gestes = [];
      refus = '';
      return true;
    }
    if (essai.length > 2 * regles.demandes_max) {
      refus = remplir(t.trop, { n: regles.demandes_max });
      return false;
    }
    const r = essayerTournee(essai);
    if (r?.plan) {
      brouillon.gestes = essai;
      refus = '';
      return true;
    }
    refus = r?.refus === 'trop_lourd' ? t.plein : (refusTextes[r?.refus ?? ''] ?? '');
    return false;
  }

  /** Le dernier geste de la tournée à cette gare, après le rang `depuis`. */
  function dernier(liste: GesteTournee[], gare: string, depuis: number): number {
    for (let k = liste.length - 1; k > depuis; k--) if (lieu(liste[k]) === gare) return k;
    return -1;
  }
  const inserer = (liste: GesteTournee[], k: number, g: GesteTournee) => [...liste.slice(0, k), g, ...liste.slice(k)];

  /** Prend une demande : aux arrêts où le train passe déjà s'il a la place, sinon à la fin. Reprise : elle s'en va. */
  function basculer(x: DemandeTournee) {
    selection = -1;
    if (prises.has(x.id)) {
      poser(gestes.filter((g) => g.demande !== x.id));
      return;
    }
    const base = $state.snapshot(brouillon.gestes);
    const charger = { demande: x.id, livrer: false };
    const livrer = { demande: x.id, livrer: true };
    const a = dernier(base, x.de, -1);
    const i = a < 0 ? base.length : a + 1;
    const avec = inserer(base, i, charger);
    const b = dernier(avec, x.vers, i);
    if (poser(inserer(avec, b < 0 ? avec.length : b + 1, livrer))) return;
    poser([...base, charger, livrer]);
  }

  let selection = $state(-1);
  const signature = (p: PlanTournee) => JSON.stringify(p.etapes.map((e) => [e.gare, e.livrees, e.chargees, e.wagons]));
  /** Avance (−1) ou recule (+1) un geste jusqu'à ce que la tournée change vraiment. */
  function deplacer(k: number, sens: -1 | 1) {
    if (!plan) return;
    const avant = signature(plan);
    let essai: GesteTournee[] = $state.snapshot(brouillon.gestes);
    let ici = k;
    while (ici + sens >= 0 && ici + sens < essai.length) {
      essai = essai.slice();
      [essai[ici], essai[ici + sens]] = [essai[ici + sens], essai[ici]];
      ici += sens;
      const r = essayerTournee(essai);
      if (r?.plan && signature(r.plan) !== avant) {
        brouillon.gestes = essai;
        selection = ici;
        refus = '';
        return;
      }
    }
  }
  function touche(e: KeyboardEvent) {
    if (selection < 0 || !(e.target instanceof HTMLElement) || !e.target.classList.contains('geste')) return;
    if (e.key === 'ArrowUp' || e.key === 'ArrowLeft') deplacer(selection, -1);
    else if (e.key === 'ArrowDown' || e.key === 'ArrowRight') deplacer(selection, 1);
    else return;
    e.preventDefault();
  }
  // À la souris : on pose un geste devant un autre, ou à la fin d'un arrêt.
  let tenu = -1;
  function poserA(k: number) {
    if (tenu < 0) return;
    const liste: GesteTournee[] = $state.snapshot(brouillon.gestes);
    const [g] = liste.splice(tenu, 1);
    const la = tenu < k ? k - 1 : k;
    tenu = -1;
    selection = -1;
    poser(inserer(liste, la, g));
  }

  /** Les arrêts, chacun avec le rang de ses gestes. */
  const arrets = $derived.by(() => {
    let k = 0;
    return (plan?.etapes ?? []).map((e) => {
      const n = e.livrees.length + e.chargees.length;
      const rangs = Array.from({ length: n }, (_, i) => k + i);
      k += n;
      return { ...e, rangs };
    });
  });

  // D1862 : les Support qui s'offrent pour escorter ce train ; leur part est prise sur la paie.
  const te = textes.jeu.escorte;
  let offres = $state<OffreEscorte[]>([]);
  let choix = $state(-1);
  const lireOffres = () =>
    api
      .escortes()
      .then((r) => {
        offres = r;
        choix = -1;
      })
      .catch(() => {});
  $effect(() => {
    if (enCours === null) void lireOffres();
  });
  const garde = $derived(offres[choix] ?? null);
  const part = $derived(plan && garde ? plan.livraisons.reduce((s, l) => s + Math.floor((l.paie_tx * garde.part_pct) / 100), 0) : 0);

  async function partir() {
    const escorte = garde ? { base: garde.base, flotte: garde.flotte, part_pct: garde.part_pct } : undefined;
    const ok = await demander(() => api.partirTournee({ gestes: $state.snapshot(brouillon.gestes), escorte }), t.partie);
    if (!ok) void lireOffres();
    if (ok) {
      brouillon.gestes = [];
      selection = -1;
    } else void ouvrirCarnet();
  }

  // --- Le plan des lignes -----------------------------------------------------------------------
  type P = [number, number];
  const gares: { id: string; p: P; rang: number }[] = [
    { id: 'capitale', p: carte.capitale, rang: -1 },
    ...Object.entries(carte.villes).map(([v, p]) => ({ id: `metropole:${v}`, p: p as P, rang: -1 })),
    ...carte.superviseurs.map((p, rang) => ({ id: `superviseur:${rang}`, p, rang })),
  ];
  const point = new Map(gares.map((g) => [g.id, g.p]));
  /** Le trait de a à b par le plus court : la planète boucle, il peut sortir d'un bord et rentrer par l'autre. */
  function traits(a: P, b: P): string {
    const court = (d: number, n: number) => d - n * Math.round(d / n);
    const dx = court(b[0] - a[0], carte.largeur);
    const dy = court(b[1] - a[1], carte.hauteur);
    const droit = `M${a[0]} ${a[1]}l${dx} ${dy}`;
    return Math.abs(a[0] + dx - b[0]) + Math.abs(a[1] + dy - b[1]) < 1 ? droit : `${droit}M${b[0]} ${b[1]}l${-dx} ${-dy}`;
  }
  const longueur = (a: P, b: P) => {
    const x = Math.abs(a[0] - b[0]);
    const y = Math.abs(a[1] - b[1]);
    return Math.hypot(Math.min(x, carte.largeur - x), Math.min(y, carte.hauteur - y));
  };
  const reseau = gares
    .flatMap((a, i) => gares.slice(i + 1).map((b) => (longueur(a.p, b.p) <= catalogue.ligues.lignes.portee_u ? traits(a.p, b.p) : '')))
    .join('');
  function chemin(depuis: string, etapes: { gare: string; route: number[] }[]): string {
    let ici = point.get(depuis);
    let d = '';
    for (const e of etapes) {
      const suite = [...e.route.map((k) => carte.superviseurs[k]), point.get(e.gare)!];
      for (const p of suite) {
        if (ici && p && longueur(ici, p) > 1) d += traits(ici, p);
        ici = p;
      }
    }
    return d;
  }
  const trace = $derived(plan && train ? chemin(train.gare, plan.etapes) : '');
  const traceEnCours = $derived(enCours ? chemin(enCours.origine, enCours.etapes) : '');
  let survol = $state<number | null>(null);
  const vise = $derived(survol === null ? null : (parId.get(survol) ?? null));
  const rangs = $derived.by(() => {
    const m = new Map<string, number[]>();
    arrets.forEach((e, i) => m.set(e.gare, [...(m.get(e.gare) ?? []), i + 1]));
    return m;
  });
  const attendues = $derived.by(() => {
    const m = new Map<string, DemandeTournee[]>();
    for (const x of demandes) m.set(x.vers, [...(m.get(x.vers) ?? []), x]);
    return m;
  });

  // --- La tournée en cours ----------------------------------------------------------------------
  const depuis = $derived(enCours ? vue.maintenant - enCours.depart : 0);
  const prochaine = $derived(enCours?.etapes.find((e) => e.arrivee > depuis) ?? null);
  const gagne = $derived(enCours?.livraisons.reduce((s, l) => s + (l.faite ? l.paie_tx : 0), 0) ?? 0);
  const faites = $derived(enCours?.livraisons.filter((l) => l.faite).length ?? 0);
</script>

<svelte:window onkeydown={touche} />

{#snippet wagon(id: number)}
  <i class="wagon" style:--teinte={teinte(id)}>{lettre(id)}</i>
{/snippet}

<section class="tournees" aria-label={t.titre}>
  <div class="carnet">
    <h4>{t.carnet} · {demandes.length} / {places}{#if demandes.length < places && suivante > vue.maintenant}<small>{remplir(t.suivante, { temps: duree(suivante - vue.maintenant) })}</small>{/if}</h4>
    <ul>
      {#each demandes as x (x.id)}
        <li>
          <button
            class="demande"
            class:prise={prises.has(x.id)}
            style:--teinte={teinte(x.id)}
            aria-pressed={prises.has(x.id)}
            disabled={train === null || x.wagons > train.wagons}
            onclick={() => basculer(x)}
            onpointerenter={() => (survol = x.id)}
            onpointerleave={() => (survol = null)}
            onfocus={() => (survol = x.id)}
            onblur={() => (survol = null)}
          >
            <ImageObjet objet={x.objet} taille={44} />
            <span class="quoi">
              <b>{nomStructure(x.de)} → {nomStructure(x.vers)}</b>
              <span>{libelleQuantite(x.objet, x.quantite)}{#if x.motif !== 'commerce'}<em>{t.motifs[x.motif]}</em>{/if}</span>
            </span>
            <span class="wagons" title={remplir(x.wagons === 1 ? t.wagon : t.wagons, { n: x.wagons })}>{#each { length: x.wagons }, i (i)}{@render wagon(x.id)}{/each}</span>
            <span class="prix"><b>{nombre(x.paie_tx)} {monnaie.sigle}</b><small>{remplir(t.avant, { temps: duree(x.delai_s) })}</small></span>
          </button>
        </li>
      {/each}
    </ul>
  </div>

  <div class="tournee">
    {#if enCours}
      <div class="cours" role="status">
        <b>{t.en_cours}</b>
        {#if enCours.escorte}<span>{remplir(te.avec, { base: enCours.escorte.nom })}</span>{/if}
        {#if enCours.pille_le !== undefined && enCours.pille_le <= vue.maintenant}
          <span class="mal">{t.pille}</span>
        {:else if prochaine}
          <span>{remplir(t.prochaine, { gare: nomStructure(prochaine.gare), temps: duree(prochaine.arrivee - depuis) })}</span>
        {/if}
        <span>{remplir(t.livrees, { n: faites, max: enCours.livraisons.length, tx: nombre(gagne), sigle: monnaie.sigle })}</span>
        <span class="jauge" aria-hidden="true"><span style:width="{Math.min(100, (depuis / Math.max(1, enCours.fin - enCours.depart)) * 100)}%"></span></span>
      </div>
    {/if}

    <svg class="plan" viewBox="0 0 {carte.largeur} {carte.hauteur}" role="img" aria-label={t.plan}>
      <path class="reseau" d={reseau} />
      {#if traceEnCours}<path class="encours" d={traceEnCours} />{/if}
      {#if trace}<path class="trace" d={trace} />{/if}
      {#if vise}<path class="vise" style:stroke={teinte(vise.id)} d={traits(point.get(vise.de)!, point.get(vise.vers)!)} />{/if}
      {#each gares as g (g.id)}
        {@const nums = rangs.get(g.id)}
        <g transform="translate({g.p[0]} {g.p[1]})" class="gare" class:coupee={g.rang >= 0 && coupes.includes(g.rang)} class:arret={nums !== undefined} class:grande={g.rang < 0} class:ici={train?.gare === g.id && !occupe}>
          <title>{nomStructure(g.id)}</title>
          {#if g.id === 'capitale'}<rect x="-62" y="-62" width="124" height="124" transform="rotate(45)" />{:else if g.rang < 0}<rect x="-52" y="-52" width="104" height="104" />{:else}<circle r="38" />{/if}
          {#if nums}<text class="num" y="34">{nums.join('·')}</text>{/if}
          {#each attendues.get(g.id) ?? [] as x, i (x.id)}
            <text class="lettre" x={76 + i * 84} y={-44} style:fill={teinte(x.id)} opacity={prises.has(x.id) || prises.size === 0 ? 1 : 0.55}>{lettre(x.id)}</text>
          {/each}
        </g>
      {/each}
    </svg>

    {#if train === null}
      <p class="note">{t.sans_train}</p>
    {:else if arrets.length === 0}
      <p class="note">{t.vide}</p>
    {:else}
      <ol class="arrets">
        {#each arrets as e, n (n)}
          <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
          <li ondragover={(ev) => ev.preventDefault()} ondrop={() => poserA(e.rangs[e.rangs.length - 1] + 1)}>
            <span class="rang">{n + 1}</span>
            <span class="ou"><b>{nomStructure(e.gare)}</b><small>{duree(e.arrivee)}{#if e.ecartes > 0}<em>{remplir(t.manoeuvre, { temps: duree(e.ecartes * regles.manoeuvre_s) })}</em>{/if}</small></span>
            <span class="gestes">
              {#each e.rangs as k (k)}
                {@const g = gestes[k]}
                {@const l = g?.livrer ? livraison.get(g.demande) : undefined}
                {#if g}
                  <button
                    class="geste"
                    class:choisi={selection === k}
                    class:retard={l && !l.a_l_heure}
                    style:--teinte={teinte(g.demande)}
                    draggable="true"
                    aria-label={remplir(g.livrer ? t.livrer : t.charger, { l: lettre(g.demande) })}
                    onclick={() => (selection = selection === k ? -1 : k)}
                    ondragstart={() => (tenu = k)}
                    ondragover={(ev) => ev.preventDefault()}
                    ondrop={(ev) => {
                      ev.stopPropagation();
                      poserA(k);
                    }}
                    onpointerenter={() => (survol = g.demande)}
                    onpointerleave={() => (survol = null)}
                  >
                    <span aria-hidden="true">{g.livrer ? '▼' : '▲'}</span><b>{lettre(g.demande)}</b>{#if l}<small>{l.a_l_heure ? `+${nombre(l.paie_tx)}` : t.retard}</small>{/if}
                  </button>
                  {#if selection === k}
                    <button class="fleche" aria-label={t.plus_tot} title={t.plus_tot} onclick={() => deplacer(k, -1)}>↑</button>
                    <button class="fleche" aria-label={t.plus_tard} title={t.plus_tard} onclick={() => deplacer(k, 1)}>↓</button>
                  {/if}
                {/if}
              {/each}
            </span>
            <span class="rame" aria-label={remplir(t.repart, { n: e.wagons.length, max: train.wagons })}>
              <i class="motrice"></i>
              {#each { length: train.wagons }, i (i)}{#if e.wagons[i] !== undefined}{@render wagon(e.wagons[i])}{:else}<i class="wagon libre"></i>{/if}{/each}
            </span>
          </li>
        {/each}
      </ol>
    {/if}

    {#if train !== null}
      <div class="depart">
        {#if plan}
          <dl>
            <div><dt>{t.gain}</dt><dd class:mal={net - part <= 0}>{nombre(net - part)} {monnaie.sigle}</dd></div>
            <div><dt>{t.duree}</dt><dd>{duree(plan.duree_s)}</dd></div>
            <div><dt>{t.frais}</dt><dd>{nombre(plan.peage_tx + plan.carburant_tx)} {monnaie.sigle}</dd></div>
            {#if garde}<div><dt>{te.part}</dt><dd>{nombre(part)} {monnaie.sigle}</dd></div>{/if}
          </dl>
        {/if}
        {#if offres.length > 0 && !occupe}
          <label class="escorte">
            {te.choisir}
            <select bind:value={choix}>
              <option value={-1}>{te.sans}</option>
              {#each offres as o, i (o.base + o.flotte)}
                <option value={i}>{remplir(te.offre, { base: o.base, n: o.vehicules, etat: nombre(Math.round(o.etat_pct)), pct: nombre(o.part_pct) })}</option>
              {/each}
            </select>
          </label>
        {/if}
        {#if refus}<span class="mal" role="alert">{refus}</span>{/if}
        <span class="boutons">
          {#if gestes.length > 0}<button class="btn sm ghost" onclick={() => poser([])}>{t.effacer}</button>{/if}
          <button class="btn sm" title={t.reguliere_aide} disabled={demandes.length === 0} onclick={() => poser(ligneReguliere())}>{t.reguliere}</button>
          <button class="btn plein" disabled={jeu.occupe || occupe || !plan} onclick={() => void partir()}>
            {occupe ? remplir(textes.jeu.fret.libre_dans, { temps: duree(train.libre_a - vue.maintenant) }) : t.partir}
          </button>
        </span>
      </div>
    {/if}
  </div>
</section>

<style>
  .tournees {
    display: grid;
    grid-template-columns: minmax(300px, 5fr) minmax(0, 7fr);
    align-items: start;
    gap: 16px;
  }
  h4 {
    margin: 0 0 8px;
    font: 700 13px/1.2 var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--secondaire);
  }
  ul,
  ol {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .escorte {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    color: var(--secondaire);
    font-size: 13px;
  }
  .escorte select {
    min-width: 0;
    max-width: 300px;
    padding: 6px 8px;
    border: 1px solid var(--lisere);
    background: rgba(6, 13, 26, 0.85);
    color: inherit;
    font: 13px var(--mono);
  }
  .demande {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 6px 10px 6px 6px;
    text-align: left;
    color: var(--texte);
    font: 13px/1.3 var(--corps);
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid var(--lisere);
    cursor: pointer;
  }
  .demande:hover:not(:disabled) {
    border-color: var(--lisere-fort);
  }
  .demande.prise {
    border-color: var(--teinte);
    background: color-mix(in srgb, var(--teinte) 12%, rgba(6, 13, 26, 0.8));
  }
  .demande:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .quoi {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  .quoi > span {
    color: var(--secondaire);
    font-size: 12px;
  }
  h4 small {
    margin-left: 10px;
    text-transform: none;
    letter-spacing: 0;
  }
  em {
    display: inline-block;
    margin-left: 8px;
    white-space: nowrap;
    font-style: normal;
    color: var(--attention);
  }
  .prix {
    display: grid;
    justify-items: end;
    font: 13px/1.3 var(--mono);
    white-space: nowrap;
  }
  .prix b {
    font-weight: 400;
  }
  small {
    font: 12px var(--mono);
    color: var(--secondaire);
  }
  .wagons,
  .rame {
    display: flex;
    gap: 3px;
  }
  .wagon {
    display: grid;
    place-items: center;
    width: 22px;
    height: 18px;
    font: 700 12px/1 var(--mono);
    color: #04101c;
    background: var(--teinte);
  }
  .wagon.libre {
    background: none;
    box-shadow: inset 0 0 0 1px var(--lisere);
  }
  .motrice {
    width: 24px;
    height: 18px;
    background: #9d6bff;
    clip-path: polygon(0 0, 100% 0, 100% 100%, 0 100%, 0 60%);
    border-radius: 7px 0 0 3px;
  }
  .tournee {
    position: sticky;
    top: 8px;
    display: grid;
    gap: 12px;
    min-width: 0;
  }
  .cours {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 16px;
    padding: 8px 12px;
    font-size: 13px;
    color: var(--texte);
    background: rgba(157, 107, 255, 0.1);
    border: 1px solid rgba(157, 107, 255, 0.4);
  }
  .jauge {
    flex: 1 0 100%;
    height: 3px;
    background: rgba(255, 255, 255, 0.08);
  }
  .jauge span {
    display: block;
    height: 100%;
    background: #9d6bff;
  }
  .plan {
    display: block;
    width: 100%;
    max-height: 300px;
    background: rgba(2, 6, 14, 0.75);
    border: 1px solid var(--lisere);
  }
  .plan path {
    fill: none;
    stroke-linecap: round;
  }
  .reseau {
    stroke: rgba(120, 190, 255, 0.13);
    stroke-width: 7;
  }
  .encours {
    stroke: rgba(157, 107, 255, 0.45);
    stroke-width: 20;
  }
  .trace {
    stroke: var(--accent);
    stroke-width: 20;
  }
  .vise {
    stroke-width: 14;
    stroke-dasharray: 34 34;
  }
  .gare circle,
  .gare rect {
    fill: #0b1a2e;
    stroke: #6f93bd;
    stroke-width: 10;
  }
  .gare.grande rect {
    stroke: #d6e6fb;
  }
  .gare.coupee circle {
    stroke: var(--danger);
    stroke-dasharray: 26 18;
  }
  .gare.ici circle,
  .gare.ici rect {
    stroke: #9d6bff;
    stroke-width: 22;
  }
  .gare.arret circle,
  .gare.arret rect {
    fill: var(--accent);
    stroke: var(--accent);
  }
  .gare.arret circle {
    r: 56px;
  }
  .num {
    fill: #03101c;
    font: 700 92px var(--mono);
    text-anchor: middle;
  }
  .lettre {
    font: 700 104px var(--mono);
    paint-order: stroke;
    stroke: #02060e;
    stroke-width: 22;
  }
  .arrets li {
    display: grid;
    grid-template-columns: 24px minmax(120px, 1fr) minmax(0, 1.6fr) auto;
    align-items: center;
    gap: 10px;
    padding: 6px 10px;
    font-size: 13px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid var(--lisere);
  }
  .rang {
    font: 700 15px var(--mono);
    color: var(--accent);
  }
  .ou {
    display: grid;
    gap: 1px;
  }
  .gestes {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .geste,
  .fleche {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 30px;
    padding: 2px 8px;
    font: 13px var(--mono);
    color: var(--texte);
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid var(--teinte, var(--lisere-fort));
    cursor: pointer;
  }
  .geste span,
  .geste b {
    color: var(--teinte);
  }
  .geste.choisi {
    background: color-mix(in srgb, var(--teinte) 24%, transparent);
  }
  .geste.retard small {
    color: var(--danger);
  }
  .fleche {
    padding: 2px 10px;
    font-size: 16px;
  }
  .depart {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 20px;
  }
  dl {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 22px;
    margin: 0;
  }
  dt {
    font: 600 12px/1.2 var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--secondaire);
  }
  dd {
    margin: 2px 0 0;
    font: 18px/1.1 var(--mono);
    color: var(--texte);
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-left: auto;
  }
  .mal {
    color: var(--danger);
  }
  .note {
    margin: 0;
    font-size: 13px;
    color: var(--secondaire);
  }
  @media (max-width: 1100px) {
    .arrets li {
      grid-template-columns: 24px minmax(0, 1fr) auto;
    }
    .gestes {
      grid-column: 2 / -1;
      grid-row: 2;
    }
  }
  @media (max-width: 820px) {
    .tournees {
      grid-template-columns: minmax(0, 1fr);
    }
    .tournee {
      position: static;
    }
    .demande {
      grid-template-columns: 44px minmax(0, 1fr) auto;
    }
    .demande .wagons {
      grid-column: 2;
      grid-row: 2;
    }
    .prix {
      grid-row: 1;
      grid-column: 3;
    }
    .geste,
    .fleche {
      min-height: 40px;
    }
  }
</style>
