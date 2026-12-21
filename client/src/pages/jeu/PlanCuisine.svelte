<script lang="ts">
  // D1433 (maquette v5.4 de l'atelier) : le plan de travail d'une ligne de la Cuisine, le jeu de déduction : le garde-manger
  // et les machines à gauche, la ration visée et les entrées au centre, le carnet à droite. Il s'ouvre dans la zone de
  // contenu du jeu, comme le montage de la Façonneuse (D1147). Goûter et sauvegarder passent par le serveur.
  import { agirPour, jeu, nomObjet } from '../../lib/base.svelte';
  import {
    assez,
    cat,
    echantillon,
    enStock,
    entreesMax,
    estSaveur,
    etatCuisine,
    evaluer,
    ferme,
    ficheRation,
    fraicheur,
    garderBrouillon,
    ligneCuisine,
    lireBrouillon,
    machineCuisine,
    machinesMax,
    machinesPosees,
    memeMontage,
    mesurer,
    niveauCuisine,
    nomMachine,
    NUTRIMENTS,
    perissable,
    possede,
    quantites,
    SAVEURS,
    texteCle,
    VERBES,
    versions,
  } from '../../lib/cuisine';
  import { cheminCompagnie } from '../../lib/ecrans';
  import { duree, nombre, remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { MontageCuisine } from '../../types/MontageCuisine';
  import type { VueBase } from '../../types/VueBase';
  import EtoilesCuisine from './EtoilesCuisine.svelte';
  import Signes from './Signes.svelte';
  import TuileCuisine from './TuileCuisine.svelte';

  let { vue, ligne, fermer }: { vue: VueBase; ligne: number; fermer: () => void } = $props();

  const t = textes.jeu.cuisine;
  const regles = cat().regles;
  const niveau = $derived(niveauCuisine(vue));

  // svelte-ignore state_referenced_locally
  let m = $state<MontageCuisine>(lireBrouillon(vue, ligne));
  $effect(() => garderBrouillon(ligne, $state.snapshot(m)));

  /** La machine prise en main ; l'élément choisi sur le plan (k = −1 : la denrée de l'entrée). */
  let main = $state<string | null>(null);
  let choisi = $state<{ v: number; k: number } | null>(null);
  let message = $state<{ texte: string; ton: '' | 'ok' | 'err' } | null>(null);
  let neuves = $state<string[]>([]);
  let signesNeufs = $state<string[]>([]);
  let survol = $state<string[]>([]);
  /** Au téléphone, une seule colonne à la fois. */
  let volet = $state<'garde' | 'plan' | 'carnet'>('plan');

  const fiche = $derived(ficheRation(m.ration));
  const plat = $derived(evaluer(vue, m));
  const x = $derived(m.entrees.length ? mesurer(vue, m) : null);
  const recette = $derived(ligneCuisine(vue, ligne).recette ?? null);
  const enProduction = $derived(!!ligneCuisine(vue, ligne).serie);
  const sauve = $derived(!!recette && memeMontage(recette, m));
  const posees = $derived(machinesPosees(m));
  const places = $derived(machinesMax(niveau) - posees);
  const tropGrand = $derived(places < 0 || m.entrees.length > entreesMax(niveau));
  const essai = $derived(echantillon(m));
  const possedees = $derived(cat().machine.filter((y) => possede(vue, y)));
  const absentes = $derived(m.entrees.flatMap((e) => e.machines).filter((id) => !possede(vue, machineCuisine(id))));
  const vus = $derived(new Set(etatCuisine(vue).carnet.flatMap((n) => n.code)));
  const auLivre = $derived(versions(vue, m.ration));
  const denrees = $derived(cat().denree.map((d) => ({ objet: d.objet, stock: enStock(vue, d.objet), ferme: ferme(vue, d.objet), frais: fraicheur(vue, d.objet) })));
  const deSaison = $derived(denrees.filter((d) => perissable(d.objet) && (d.ferme?.ouverte || d.stock >= 1)));
  const horsSaison = $derived(denrees.filter((d) => perissable(d.objet) && !d.ferme?.ouverte && d.stock < 1));
  const synthese = $derived(denrees.filter((d) => !perissable(d.objet)));

  const etat = $derived.by((): { ton: string; texte: string } => {
    if (!m.entrees.length) return { ton: 'vide', texte: t.etat_vide };
    if (plat.manque) return { ton: 'regler', texte: t.etat_mixeur };
    if (tropGrand) return { ton: 'regler', texte: t.etat_trop };
    if (plat.inconnues) return { ton: 'essai', texte: t.etat_gouter };
    if (!plat.conforme) return { ton: 'regler', texte: t.etat_faux };
    return sauve ? { ton: 'sauve', texte: t.etat_sauve } : { ton: 'valide', texte: t.etat_trouvee };
  });
  const verdict = $derived.by((): { ton: string; texte: string } => {
    if (!m.entrees.length) return { ton: '', texte: t.plat_vide };
    if (plat.manque) return { ton: 'err', texte: t.verdict_mixeur };
    if (plat.inconnues) return { ton: 'inc', texte: remplir(plat.inconnues > 1 ? t.verdict_inconnues : t.verdict_inconnue, { n: plat.inconnues }) };
    if (!plat.bonsSignes) {
      const liste = (f: (l: { demande: number; obtenu: number }) => number) =>
        plat.lignes.filter((l) => f(l) > 0).map((l) => `${l.signe}\u00a0×\u00a0${f(l)}`).join(', ');
      const manque = liste((l) => l.demande - l.obtenu);
      const trop = liste((l) => l.obtenu - l.demande);
      return { ton: 'err', texte: [manque && remplir(t.verdict_manque, { l: manque }), trop && remplir(t.verdict_trop, { l: trop })].filter(Boolean).join(' · ') };
    }
    if (plat.intruses.length || plat.absentes.length) {
      const noms = (l: string[]) => l.map((o) => nomObjet(o).toLowerCase()).join(', ');
      return { ton: 'err', texte: remplir(t.verdict_denrees, { l: noms(Object.keys(fiche.fournee)) }) + (plat.intruses.length ? ` ${remplir(t.verdict_retire, { l: noms(plat.intruses) })}` : '') };
    }
    return { ton: 'ok', texte: t.verdict_ok };
  });
  const signesPlat = $derived([
    ...plat.lignes.flatMap((l) => [
      ...Array.from({ length: l.obtenu }, (_, k) => ({ s: l.signe, trop: k >= l.demande })),
      ...(plat.inconnues || !m.entrees.length ? [] : Array.from({ length: Math.max(0, l.demande - l.obtenu) }, () => ({ s: l.signe, manque: true }))),
    ]),
    ...Array.from({ length: plat.inconnues }, () => '?'),
  ]);

  /** Le carnet, par denrée, de la combinaison la plus courte à la plus longue. */
  const carnet = $derived.by(() => {
    const par = new Map<string, { cle: string; code: string[] }[]>();
    for (const n of etatCuisine(vue).carnet) {
      const d = n.cle.split('>')[0];
      par.set(d, [...(par.get(d) ?? []), n]);
    }
    return [...par].map(([objet, l]) => ({ objet, l: l.sort((a, b) => a.cle.length - b.cle.length || a.cle.localeCompare(b.cle)) }));
  });

  let minuteur: ReturnType<typeof setTimeout> | undefined;
  function dire(texte: string, ton: '' | 'ok' | 'err' = '') {
    clearTimeout(minuteur);
    message = { texte, ton };
    minuteur = setTimeout(() => (message = null), 6000);
  }
  function viser(ration: string) {
    m.ration = ration;
    main = choisi = null;
  }
  function ajouter(objet: string) {
    if (m.entrees.length >= entreesMax(niveau)) return dire(remplir(t.plein_entrees, { n: entreesMax(niveau), niveau }), 'err');
    m.entrees.push({ objet, machines: [] });
    volet = 'plan';
  }
  /** Une denrée : elle remplace celle de l'entrée choisie, sinon elle ouvre une entrée. */
  function denree(objet: string) {
    if (choisi && choisi.k < 0 && m.entrees[choisi.v]) {
      m.entrees[choisi.v].objet = objet;
      choisi = null;
    } else ajouter(objet);
  }
  function prendre(id: string) {
    main = main === id ? null : id;
    choisi = null;
    if (main) volet = 'plan';
  }
  function poser(v: number) {
    if (!main) {
      volet = 'garde';
      return dire(t.prends_machine);
    }
    if (places <= 0) return dire(remplir(t.plein_machines, { n: machinesMax(niveau), niveau }), 'err');
    m.entrees[v].machines.push(main);
    if (places <= 1) main = null;
  }
  function retirer() {
    if (!choisi) return;
    if (choisi.k < 0) m.entrees.splice(choisi.v, 1);
    else m.entrees[choisi.v].machines.splice(choisi.k, 1);
    choisi = null;
  }
  async function gouter() {
    const avant = new Set(etatCuisine(vue).carnet.map((n) => n.cle));
    const connus = new Set(vus);
    const versionsAvant = auLivre.length;
    main = choisi = null;
    const r = await agirPour({ type: 'gouter_plat', montage: $state.snapshot(m) });
    if (!r.ok) return dire(r.texte, 'err');
    const notes = etatCuisine(jeu.vue!).carnet.filter((n) => !avant.has(n.cle));
    neuves = notes.map((n) => n.cle);
    signesNeufs = [...new Set(notes.flatMap((n) => n.code))].filter((s) => !connus.has(s));
    const apres = versions(jeu.vue!, m.ration).length;
    if (apres > versionsAvant) dire(remplir(versionsAvant ? t.nouvelle_version : t.nouvelle_recette, { nom: nomObjet(m.ration) }), 'ok');
    else if (evaluer(jeu.vue!, m).conforme) dire(t.c_est_la_recette, 'ok');
    else dire(remplir(t.goute, { n: neuves.length, s: signesNeufs.length }));
  }
  async function sauvegarder() {
    const r = await agirPour({ type: 'sauvegarder_cuisine', ligne, montage: $state.snapshot(m) });
    dire(r.ok ? t.sauvegardee : r.texte, r.ok ? 'ok' : 'err');
  }

  // Posé sous <body>, à la place exacte du contenu de la page (comme MontageFaconneuse).
  let zone = $state({ left: 0, top: 0, width: 0, height: 0 });
  const etroit = $derived(zone.width < 900);
  function placer() {
    const page = document.querySelector('main');
    if (!page) return;
    const p = page.getBoundingClientRect();
    if (innerWidth < 900) {
      zone = { left: 0, top: 0, width: innerWidth, height: innerHeight };
      return;
    }
    const barre = page.querySelector('.barre-cadre')?.getBoundingClientRect();
    const top = Math.max(0, barre ? barre.bottom : p.top);
    zone = { left: p.left, top, width: p.width, height: Math.max(0, innerHeight - top) };
  }
  function portail(noeud: HTMLElement) {
    document.body.appendChild(noeud);
    placer();
    const page = document.querySelector('main');
    const suivre = new ResizeObserver(placer);
    if (page) suivre.observe(page);
    addEventListener('resize', placer);
    return {
      destroy: () => {
        clearTimeout(minuteur);
        suivre.disconnect();
        removeEventListener('resize', placer);
        noeud.remove();
      },
    };
  }
  function touche(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
    if (e.key === 'Escape') {
      if (main || choisi) main = choisi = null;
      else fermer();
    } else if ((e.key === 'Delete' || e.key === 'Backspace') && choisi) {
      e.preventDefault();
      retirer();
    }
  }
</script>

<svelte:window onkeydown={touche} />

{#snippet ligneDenree(d: (typeof denrees)[number])}
  <button class="denree" onclick={() => denree(d.objet)} title={remplir(t.nouvelle_entree, { nom: nomObjet(d.objet) })}>
    <TuileCuisine objet={d.objet} l={38} h={32} />
    <span>
      <b>{nomObjet(d.objet)}</b>
      <small class="m">{remplir(t.a_l_entrepot, { q: nombre(Math.floor(d.stock + 1e-6)) })} ·</small>
      {#if d.frais}<small class:peri={d.frais.bientot > 0}>{d.frais.bientot > 0 ? remplir(t.bientot, { q: nombre(d.frais.bientot) }) : remplir(t.frais_court, { duree: duree(d.frais.reste_s) })}</small>
      {:else}<small>{d.ferme ? d.ferme.nom : t.synthese_court}</small>{/if}
    </span>
  </button>
{/snippet}

<div
  class="fd plan"
  class:etroit
  use:portail
  style:left="{zone.left}px"
  style:top="{zone.top}px"
  style:width="{zone.width}px"
  style:height="{zone.height}px"
  role="dialog"
  aria-modal="true"
  aria-label={t.plan}
>
  <header class="entete">
    <button class="retour" onclick={fermer} title={t.retour_titre}>‹ <span><b>{t.nom}</b><small>{remplir(textes.jeu.resume_lignes.ligne, { n: ligne + 1 })}</small></span></button>
    <nav class="rations" aria-label={t.visee}>
      {#each cat().ration as r (r.id)}
        {@const vs = versions(vue, r.id).length}
        <button aria-pressed={r.id === m.ration} disabled={r.niveau > niveau || enProduction} onclick={() => viser(r.id)}>
          <TuileCuisine objet={r.id} l={34} h={30} />
          <span><b>{nomObjet(r.id)}</b><small class:ok={vs > 0}>{r.niveau > niveau ? remplir(t.au_niveau, { n: r.niveau }) : vs ? t.au_livre : t.a_trouver}</small></span>
        </button>
      {/each}
    </nav>
    <span class="etat {etat.ton}" role="status">{etat.texte}</span>
    <button class="btn plein" disabled={jeu.occupe || etat.ton !== 'valide' || enProduction || absentes.length > 0} title={enProduction ? t.en_prod_titre : undefined} onclick={sauvegarder}>{t.sauvegarder}</button>
  </header>

  {#if etroit}
    <nav class="volets">
      {#each ['garde', 'plan', 'carnet'] as const as v (v)}<button aria-pressed={volet === v} onclick={() => (volet = v)}>{t.volets[v]}</button>{/each}
    </nav>
  {/if}

  <div class="colonnes">
    <aside class="panneau garde" hidden={etroit && volet !== 'garde'}>
      <h3>{t.garde_manger}</h3>
      <h4>{t.de_saison}</h4>
      {#each deSaison as d (d.objet)}{@render ligneDenree(d)}{/each}
      {#if horsSaison.length}<p class="aide">{remplir(t.hors_saison, { l: horsSaison.map((d) => nomObjet(d.objet).toLowerCase()).join(', ') })}</p>{/if}
      <h4>{t.de_synthese}</h4>
      {#each synthese as d (d.objet)}{@render ligneDenree(d)}{/each}
      <h4>{textes.jeu.resume_lignes.machines} <small>{places > 0 ? remplir(places > 1 ? t.places : t.place, { n: places }) : t.plein}</small></h4>
      <div class="rayon">
        {#each possedees as y (y.id)}
          <button aria-pressed={main === y.id} disabled={places <= 0} onclick={() => prendre(y.id)} title={remplir(t.machine_detail, { g: 'I'.repeat(y.gen), p: nombre(y.pertes, 1), s: nombre(y.temps_s), mw: nombre(y.mw, 1) })}>
            <TuileCuisine objet={y.id} l={62} h={36} />
            <b>{nomMachine(y.id)}</b><small class="m">{remplir(t.pertes_court, { p: nombre(y.pertes, 1) })}</small>
          </button>
        {/each}
      </div>
      <Lien vers={cheminCompagnie(regles.compagnie)} classe="btn sm">{t.enseigne}</Lien>
      <p class="aide">{t.aide_poser}</p>
      <p class="aide m">{remplir(t.eau_huile, { eau: nombre(Math.floor(enStock(vue, regles.eau))), huile: nombre(Math.floor(enStock(vue, regles.huile))) })}</p>
    </aside>

    <section class="centre" hidden={etroit && volet !== 'plan'}>
      <div class="panneau recette">
        <TuileCuisine objet={m.ration} l={76} h={68} />
        <div class="visee">
          <span class="k">{t.visee}</span>
          <b class="nom">{nomObjet(m.ration)}</b>
          <Signes code={fiche.code} taille="grand" />
          <small>{remplir(t.fournee_texte, { prend: quantites(Object.entries(fiche.fournee).map(([o, q]) => [o, q ?? 0])), n: fiche.ref_etapes, q: regles.rations_precise })}</small>
        </div>
        <div class="huile">
          <p><b>{t.huile_titre}</b> {remplir(t.huile_texte, { km: nombre(fiche.km), sup: nombre(fiche.km_sup) })}</p>
          <button class="btn sm" aria-pressed={m.huile} class:actif={m.huile} onclick={() => (m.huile = !m.huile)}>{m.huile ? t.huile_mise : t.huile_mettre}</button>
        </div>
      </div>

      <div class="panneau travail">
        <h3>
          {t.plan}
          <small>{t.entrees} <b class:plein={m.entrees.length >= entreesMax(niveau)}>{m.entrees.length} / {entreesMax(niveau)}</b> · {t.machines} <b class:plein={places <= 0}>{posees} / {machinesMax(niveau)}</b></small>
          <button class="btn sm ghost" disabled={!m.entrees.length} onclick={() => { m.entrees = []; choisi = null; }}>{t.vider}</button>
        </h3>
        <p class="avis {message?.ton ?? ''}" class:main={!message && main} role="status">
          {message?.texte ?? (main ? remplir(t.en_main, { nom: nomMachine(main), verbe: VERBES[machineCuisine(main).famille] }) + (machineCuisine(main).famille === 'mixer' ? ` ${t.en_main_mixer}` : '') : m.entrees.length ? t.aide_gouter : t.aide_vide)}
        </p>
        <div class="table">
          <div class="voies">
            {#each m.entrees as e, v (v)}
              {@const r = plat.voies[v]}
              <div class="voie" class:absorbee={r.dans !== null}>
                <span class="num">{v + 1}</span>
                <button class="case" class:choisi={choisi?.v === v && choisi.k < 0} onclick={() => { choisi = { v, k: -1 }; main = null; }}>
                  <TuileCuisine objet={e.objet} l={68} h={58} /><small>{nomObjet(e.objet)}</small>
                </button>
                {#each e.machines as id, k (k)}
                  <span class="fl" aria-hidden="true"></span>
                  <button class="case" class:choisi={choisi?.v === v && choisi.k === k} class:absente={!possede(vue, machineCuisine(id))} onclick={() => { choisi = { v, k }; main = null; }}>
                    <TuileCuisine objet={id} l={74} h={58} /><small>{nomMachine(id)}</small>
                  </button>
                {/each}
                {#if e.machines.length < regles.machines_par_entree && places > 0}
                  <span class="fl eteint" aria-hidden="true"></span>
                  <button class="libre" class:appel={main} onclick={() => poser(v)}>{t.plus_machine}</button>
                {/if}
                <span class="fl" aria-hidden="true"></span>
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <span class="res" onmouseenter={() => (survol = r.code ?? [])} onmouseleave={() => (survol = [])}>
                  {#if r.dans !== null}<span class="vers">{remplir(t.vers_mixeur, { n: r.dans + 1 })}</span>{:else}<Signes code={r.code} />{/if}
                </span>
              </div>
            {/each}
            {#if m.entrees.length < entreesMax(niveau)}
              <div class="voie">
                <span class="num">{m.entrees.length + 1}</span>
                <button class="libre denree-libre" onclick={() => { choisi = null; volet = 'garde'; dire(t.choisis_denree); }}>{t.plus_denree}</button>
              </div>
            {/if}
          </div>
          <div class="plat">
            <span class="k">{t.le_plat}</span>
            <TuileCuisine objet={m.ration} l={84} h={64} />
            {#if m.entrees.length}<Signes code={signesPlat} taille="moyen" />{/if}
            <p class="verdict {verdict.ton}">{verdict.texte}</p>
            {#if x}
              <p class="rend">{remplir(t.pertes_v, { p: nombre(x.pertes, 1), r: nombre(fiche.ref_pertes, 1) })}<b class:moins={x.rations < regles.rations_precise} class:plus={x.rations > regles.rations_precise}>{remplir(plat.conforme ? t.rend : t.rend_si, { q: x.rations })}</b></p>
            {/if}
          </div>
        </div>
        <div class="fiche">
          {#if choisi && m.entrees[choisi.v]}
            {@const e = m.entrees[choisi.v]}
            {@const id = choisi.k >= 0 ? e.machines[choisi.k] : null}
            <span><b>{id ? nomMachine(id) : nomObjet(e.objet)}</b> · {remplir(t.entree_n, { n: choisi.v + 1 })}{#if id}{@const y = machineCuisine(id)} · {remplir(t.machine_detail, { g: 'I'.repeat(y.gen), p: nombre(y.pertes, 1), s: nombre(y.temps_s), mw: nombre(y.mw, 1) })}{:else} · {t.changer_denree}{/if}</span>
            <button class="btn sm" onclick={retirer}>{t.retirer} [Suppr]</button>
          {:else}<span>{t.aide_choisir}</span>{/if}
        </div>
      </div>

      <div class="panneau pupitre">
        <button class="gouter" disabled={jeu.occupe || !m.entrees.length || plat.manque || tropGrand || absentes.length > 0 || !assez(vue, essai)} onclick={gouter}>
          <span class="rond" aria-hidden="true">▶</span>
          <span><b>{t.gouter}</b><small>{!m.entrees.length ? t.gouter_vide : absentes.length ? remplir(t.machine_absente, { nom: nomMachine(absentes[0]) }) : assez(vue, essai) ? remplir(t.gouter_prend, { quoi: quantites(essai) }) : remplir(t.il_manque, { quoi: quantites(essai.filter(([o, q]) => enStock(vue, o) < q)) })}</small></span>
        </button>
        {#if x}
          <dl>
            <div><dt>{t.temps_fournee}</dt><dd>{nombre(x.temps_s)} s</dd></div>
            <div><dt>{textes.jeu.faconneuse.puissance}</dt><dd>{nombre(x.mw, 1)} MW</dd></div>
            <div><dt>{t.energie_court}</dt><dd>{nombre(x.energie)} MJ</dd></div>
          </dl>
          {#if plat.conforme}<EtoilesCuisine {x} />{/if}
        {/if}
        {#if auLivre.length && !plat.conforme && !enProduction}
          <button class="btn sm ghost" onclick={() => { m.entrees = auLivre[0].entrees.map((e) => ({ objet: e.objet, machines: [...e.machines] })); choisi = null; }}>{t.reprendre_livre}</button>
        {/if}
      </div>
    </section>

    <aside class="panneau carnet" hidden={etroit && volet !== 'carnet'}>
      <h3>{t.carnet}</h3>
      <div class="tableaux">
        {#each [SAVEURS, NUTRIMENTS] as tableau, k (k)}
          <div class="tableau" aria-label={k ? t.tableau_nutriments : t.tableau_saveurs}>
            <span class="k">{k ? t.tableau_nutriments : t.tableau_saveurs}</span>
            {#each tableau as s (s)}<i class={estSaveur(s) ? 's' : 'n'} class:vu={vus.has(s)} class:neuf={signesNeufs.includes(s)} class:survol={survol.includes(s)} title={vus.has(s) ? undefined : t.pas_decouvert}>{vus.has(s) ? s : ''}</i>{/each}
            {#each [0, 1, 2, 3] as v (v)}<i class="verrou"></i>{/each}
          </div>
        {/each}
      </div>
      <h4>{t.combinaisons}</h4>
      {#each carnet as g (g.objet)}
        <div class="notes">
          <div class="tete"><TuileCuisine objet={g.objet} l={34} h={30} /><b>{nomObjet(g.objet)}</b></div>
          {#each g.l as n (n.cle)}
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div class="note" class:neuve={neuves.includes(n.cle)} onmouseenter={() => (survol = n.code)} onmouseleave={() => (survol = [])}>
              <span>{texteCle(n.cle).split(' › ').slice(1).join(' › ') || t.seule}</span><Signes code={n.code} />
            </div>
          {/each}
        </div>
      {:else}<p class="aide">{t.carnet_vide}</p>{/each}
      <p class="compteurs">{remplir(t.compteurs, { s: vus.size, g: etatCuisine(vue).gouts, c: etatCuisine(vue).carnet.length })}</p>
    </aside>
  </div>
</div>

<style>
  .plan {
    position: fixed;
    z-index: 900;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px;
    background: radial-gradient(ellipse at 50% 45%, #0a1c33 0%, #040b16 60%, #02060e 100%);
    color: #e8f3ff;
    font-size: 13px;
    overflow: hidden;
  }
  [hidden] {
    display: none !important;
  }
  .k,
  h3,
  h4 {
    font: 700 13px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    margin: 0;
  }
  .k,
  h4 {
    font-size: 12px;
    color: #9db9d8;
  }
  h4 {
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  h3 small,
  h4 small {
    font: 12px var(--mono);
    letter-spacing: 0;
    text-transform: none;
    color: #8fa6c2;
  }
  small {
    font-size: 12px;
    color: #9db9d8;
  }
  .m {
    font-family: var(--mono);
  }
  .panneau {
    background: linear-gradient(180deg, #0c1b2e, #07111e);
    border: 1px solid rgba(120, 190, 255, 0.3);
    padding: 10px 12px;
  }
  .entete {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px 10px;
  }
  .retour {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 44px;
    padding: 0 8px;
    border: 1px solid transparent;
    background: none;
    color: #9db9d8;
    font: 700 20px var(--titre);
    text-align: left;
    cursor: pointer;
  }
  .retour:hover {
    border-color: rgba(120, 190, 255, 0.4);
  }
  .retour b,
  .retour small {
    display: block;
    text-transform: uppercase;
    letter-spacing: 0.1em;
    line-height: 1.05;
  }
  .retour small {
    color: #43d1ff;
  }
  .rations {
    flex: 1;
    display: flex;
    gap: 5px;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: thin;
  }
  .rations button {
    flex: 1 0 118px;
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    max-width: 176px;
    padding: 3px 6px 3px 4px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(120, 190, 255, 0.04);
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .rations button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .rations button[aria-pressed='true'] {
    opacity: 1;
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .rations b {
    display: block;
    font: 600 13px/1.05 var(--titre);
  }
  .ok {
    color: #5fe0a0;
  }
  .etat {
    max-width: 190px;
    padding: 5px 9px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    font-size: 12.5px;
    line-height: 1.2;
    color: #9db9d8;
  }
  .etat.regler {
    border-color: #ffb547;
    background: #2a1d06;
    color: #ffe3b8;
  }
  .etat.essai {
    border-color: #43d1ff;
    background: #062033;
    color: #d6ecff;
  }
  .etat.valide {
    border-color: #5fe0a0;
    background: #06281a;
    color: #c8ffe2;
  }
  .etat.sauve {
    border-color: #5fe0a0;
    background: #5fe0a0;
    color: #03101c;
  }
  .colonnes {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: clamp(214px, 19%, 236px) minmax(0, 1fr) clamp(200px, 21%, 270px);
    gap: 8px;
  }
  .garde,
  .carnet,
  .centre {
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: thin;
  }
  .garde,
  .carnet {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .garde {
    padding: 10px 9px;
  }
  .garde > :global(.btn) {
    flex: none;
    white-space: normal;
    height: auto;
    min-height: 30px;
    text-align: center;
    letter-spacing: 1px;
  }
  .denree {
    flex: none;
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 3px;
    border: 1px solid rgba(120, 190, 255, 0.12);
    background: rgba(120, 190, 255, 0.03);
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .denree:hover,
  .rayon button:hover:not(:disabled) {
    border-color: rgba(120, 190, 255, 0.5);
  }
  .denree span {
    min-width: 0;
  }
  .denree b {
    display: block;
  }
  .denree small {
    line-height: 1.2;
    white-space: nowrap;
  }
  .denree b {
    font: 600 14.5px/1.1 var(--titre);
  }
  .peri {
    color: #ffb547;
  }
  .aide {
    margin: 2px 0;
    font-size: 12px;
    line-height: 1.4;
    color: #9db9d8;
  }
  .rayon {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(84px, 1fr));
    gap: 4px;
  }
  .rayon button {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    min-width: 0;
    padding: 4px 2px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: #0d1e31;
    color: inherit;
    cursor: pointer;
  }
  .rayon button[aria-pressed='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.18);
  }
  .rayon button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .rayon b {
    font: 600 12.5px/1.1 var(--titre);
    text-align: center;
  }
  .centre {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .recette {
    flex: none;
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .visee {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }
  .nom {
    font: 700 22px/1.05 var(--titre);
  }
  .huile {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    flex: 0 1 210px;
    padding-left: 12px;
    border-left: 1px solid rgba(120, 190, 255, 0.2);
  }
  .huile p {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.35;
    color: #9db9d8;
  }
  .huile p b {
    color: #e8f3ff;
  }
  .btn.actif {
    background: rgba(67, 209, 255, 0.25);
  }
  .travail {
    flex: 1 0 auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .travail h3 {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .travail h3 .btn {
    margin-left: auto;
  }
  .travail h3 b.plein {
    color: #ffb547;
  }
  .avis {
    margin: 0;
    padding: 5px 10px;
    border: 1px solid rgba(120, 190, 255, 0.12);
    background: rgba(120, 190, 255, 0.04);
    color: #9db9d8;
  }
  .avis.main {
    border-color: #43d1ff;
    color: #d6ecff;
  }
  .avis.ok {
    border-color: #5fe0a0;
    background: #06281a;
    color: #c8ffe2;
  }
  .avis.err {
    border-color: #ff5f5f;
    background: #2a0c0c;
    color: #ffd0d0;
  }
  .table {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(150px, 196px);
    gap: 12px;
  }
  .voie {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-height: 90px;
    padding: 6px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
  }
  .voie.absorbee {
    background: rgba(67, 209, 255, 0.05);
  }
  .num {
    width: 14px;
    font: 700 17px var(--titre);
    color: #8fa6c2;
  }
  .case {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    max-width: 90px;
    padding: 2px;
    border: 0;
    background: none;
    color: inherit;
    cursor: pointer;
  }
  .case small {
    font: 600 12px/1.05 var(--titre);
    text-align: center;
  }
  .case:hover {
    box-shadow: 0 0 0 1px rgba(120, 190, 255, 0.5);
  }
  .case.choisi {
    box-shadow: 0 0 0 2px #43d1ff;
  }
  .case.absente {
    box-shadow: 0 0 0 2px #ff5f5f;
  }
  .fl {
    flex: none;
    width: 12px;
    height: 2px;
    background: #5b7898;
  }
  .fl.eteint {
    opacity: 0.3;
  }
  .libre {
    width: 74px;
    height: 58px;
    border: 1px dashed #4f7398;
    background: rgba(120, 190, 255, 0.02);
    color: #9db9d8;
    font: 600 12.5px var(--titre);
    text-transform: uppercase;
    cursor: pointer;
  }
  .libre:hover,
  .libre.appel {
    border-color: #43d1ff;
    color: #43d1ff;
  }
  .res {
    min-width: 0;
    max-width: 170px;
  }
  .vers {
    font-size: 12.5px;
    color: #43d1ff;
  }
  .plat {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    padding-left: 12px;
    border-left: 2px solid #2f4a68;
  }
  .verdict,
  .rend {
    align-self: stretch;
    margin: 0;
    padding: 6px 9px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    line-height: 1.35;
  }
  .verdict.ok {
    border-color: #5fe0a0;
    background: #06281a;
    color: #c8ffe2;
  }
  .verdict.err {
    border-color: #ffb547;
    background: #2a1d06;
    color: #ffe3b8;
  }
  .verdict.inc {
    border-color: #43d1ff;
    background: #062033;
    color: #d6ecff;
  }
  .rend {
    font-size: 12px;
    color: #9db9d8;
  }
  .rend b {
    display: block;
    font: 700 15px var(--titre);
    color: #e8f3ff;
  }
  .rend b.moins {
    color: #ffb547;
  }
  .rend b.plus {
    color: #5fe0a0;
  }
  .fiche {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-height: 38px;
    padding: 4px 10px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(120, 190, 255, 0.05);
    color: #9db9d8;
  }
  .fiche b {
    color: #e8f3ff;
  }
  .pupitre {
    flex: none;
    position: sticky;
    bottom: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    box-shadow: 0 -8px 16px rgba(2, 6, 14, 0.7);
  }
  .gouter {
    display: flex;
    flex: 1 1 250px;
    max-width: 420px;
    align-items: center;
    gap: 12px;
    min-height: 52px;
    padding: 6px 14px;
    border: 1px solid #43d1ff;
    background: #0d3047;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .gouter:hover:not(:disabled) {
    background: #14455f;
  }
  .gouter:disabled {
    opacity: 0.55;
    cursor: default;
  }
  .rond {
    flex: none;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: #43d1ff;
    color: #03101c;
  }
  .gouter b {
    display: block;
    font: 700 18px/1.1 var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  dl {
    display: flex;
    gap: 14px;
    margin: 0;
  }
  dt {
    font: 600 11px var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #8fa6c2;
  }
  dd {
    margin: 0;
    font: 16px var(--mono);
  }
  .tableaux {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }
  .tableau {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 3px;
  }
  .tableau .k {
    grid-column: 1 / 5;
    text-align: center;
  }
  .tableau i {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    min-width: 0;
    border: 1px solid rgba(120, 190, 255, 0.14);
    background: #0e1b2c;
    font: 700 17px/1 var(--titre);
  }
  .tableau i.vu.s {
    color: #ffd23f;
    background: #2a2408;
    border-color: #6b5a0a;
  }
  .tableau i.vu.n {
    color: #3ddc84;
    background: #0a2a1b;
    border-color: #17603a;
  }
  .tableau i.verrou {
    border-style: dashed;
    opacity: 0.5;
  }
  .tableau i.survol {
    box-shadow: inset 0 0 0 2px #43d1ff;
  }
  .tableau i.neuf {
    animation: neuf 1.2s ease-out;
  }
  @keyframes neuf {
    0% {
      box-shadow: 0 0 0 3px #fff;
    }
  }
  .notes {
    padding: 4px 0 6px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
  }
  .tete {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 3px;
    font: 600 15px var(--titre);
  }
  .note {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    align-items: start;
    gap: 6px;
    padding: 2px 0;
    color: #9db9d8;
  }
  .note.neuve {
    color: #fff;
    box-shadow: inset 2px 0 0 #43d1ff;
    padding-left: 6px;
  }
  .compteurs {
    margin: auto 0 0;
    padding-top: 8px;
    font: 12px var(--mono);
    color: #9db9d8;
  }
  .volets {
    flex: none;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 4px;
  }
  .volets button {
    min-height: 44px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(8, 18, 34, 0.8);
    color: #9db9d8;
    font: 700 13px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .volets button[aria-pressed='true'] {
    border-color: #43d1ff;
    color: #43d1ff;
  }
  .etroit .colonnes {
    grid-template-columns: minmax(0, 1fr);
  }
  .etroit .entete {
    flex-wrap: wrap;
  }
  .etroit .rations {
    order: 3;
    flex-basis: 100%;
  }
  .etroit .etat {
    flex: 1;
  }
  /* Petit écran de PC (1024) : l'huile passe sous la ration, sur une ligne. */
  @container (max-width: 600px) {
    .recette {
      flex-wrap: wrap;
    }
    .huile {
      flex: 1 1 100%;
      flex-direction: row;
      align-items: center;
      justify-content: space-between;
      padding: 8px 0 0;
      border-left: 0;
      border-top: 1px solid rgba(120, 190, 255, 0.2);
    }
  }
  @media (max-width: 720px) {
    .recette {
      flex-wrap: wrap;
    }
    .huile {
      flex-basis: 100%;
      padding: 8px 0 0;
      border-left: 0;
      border-top: 1px solid rgba(120, 190, 255, 0.2);
    }
    .table {
      grid-template-columns: minmax(0, 1fr);
    }
    .plat {
      padding: 10px 0 0;
      border-left: 0;
      border-top: 2px solid #2f4a68;
    }
    .plan :global(.btn.sm) {
      min-height: 44px;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .tableau i.neuf {
      animation: none;
    }
  }
</style>
