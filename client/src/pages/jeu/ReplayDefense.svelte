<script lang="ts">
  // D1501 : le replay d'un combat commandé d'avance : une défense de la base (une horde de l'Essaim, ou un palier de
  // l'Appeau), l'assaut d'une couvée par une flotte (D1516), ou un raid, mené ou subi (D1528). La scène 3D est celle de
  // tous les replays (public/combat/cinema.html) ; son tableau de bord est ici, dans les mots et les couleurs du jeu : le
  // joueur en bleu, l'adversaire en rouge, et à chaque temps ce que l'un et l'autre ont fait.
  // Au bout, le bilan. Rien ne se décide pendant le replay (Preda, 22/12). Sans 3D, l'ancien replay prend le relais.
  import { onDestroy } from 'svelte';
  import { fiche, jeu } from '../../lib/base.svelte';
  import { donneesDefense, donneesRaid, donneesRuche, replay } from '../../lib/combat.svelte';
  import { primeDefense } from '../../lib/rapports.svelte';
  import { cheminRapport } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { nombre, poids, points, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { ouvrirAppeau } from '../../lib/onglets.svelte';
  import { appeau, dureeBreche, tempsJoues } from '../../lib/plan.svelte';
  import { campDuJoueur } from '../../lib/rapport';
  import { TUTO } from '../../lib/visio.svelte';
  import { prendre, type Scene } from '../../lib/scene3d';
  import { monnaie } from '../../lib/monnaie.svelte';
  import textes from '../../textes/fr.json';
  import type { Combat } from '../../types/Combat';
  import Deroule from './Deroule.svelte';
  import Etoiles from './Etoiles.svelte';

  let { combat, adresse }: { combat: Combat; adresse: string } = $props();

  const t = textes.jeu.plan;
  const tr = t.replay;
  const primeTx = $derived(jeu.vue ? primeDefense(jeu.vue, combat) : 0);

  let cadre = $state<HTMLIFrameElement | null>(null);
  let scene: Scene | null = null;
  /** La scène : en chargement, prête, ou absente de cet appareil (l'ancien replay, avec son propre tableau de bord). */
  let etat3d = $state<'charge' | 'prete' | 'sans'>('charge');
  /** Où en est le combat, en salves (1,5 : au milieu de la deuxième) ; avant la première : négatif. */
  let salve = $state(-1);
  let fini = $state(false);
  let vitesse = $state(1);

  /** L'issue d'une défense contre l'Essaim, ou celle d'un raid ; aucune des deux : un assaut. */
  const defense = $derived(combat.defense ?? null);
  const raid = $derived(combat.raid ?? null);
  /** Le joueur attaque (un assaut, un raid mené). */
  const attaque = $derived(raid ? campDuJoueur(combat) === 'assaillant' : !defense);
  const palier = $derived(defense?.palier ?? null);
  const total = $derived(combat.salves.length);
  const titre = $derived(raid ? textes.jeu.raid.titre_replay : !defense ? tr.assaut : palier !== null ? remplir(tr.appeau, { n: palier }) : tr.titre);

  /** Les temps que le combat a atteints : leurs salves, la manœuvre et l'ordre. */
  const temps = $derived(tempsJoues(combat));
  const courant = $derived(salve < 0 ? null : (temps.filter((x) => salve >= x.debut).at(-1) ?? null));

  $effect(() => {
    if (!cadre) return;
    void prendre(cadre).then((s) => {
      scene = s;
      etat3d = s ? 'prete' : 'sans';
    });
  });

  /** Le bilan paraît un peu après la dernière salve : le temps de voir tomber les dernières bêtes. */
  const APRES_S = 2.4;
  let image = requestAnimationFrame(battre);
  function battre(): void {
    image = requestAnimationFrame(battre);
    if (!scene) return;
    const { t: ici, INTRO, SAL, fin } = scene.B;
    salve = Math.min(total, (ici - INTRO) / SAL);
    if (!fini && ici > fin + APRES_S) fini = true;
  }
  onDestroy(() => cancelAnimationFrame(image));

  // --- Les jauges ----------------------------------------------------------------------------------------------------
  const defendue = $derived(defense ? donneesDefense(jeu.vue!, combat, defense) : null);
  const raidee = $derived(raid ? donneesRaid(jeu.vue!, combat, raid) : null);
  const donnees = $derived(raidee ?? defendue ?? donneesRuche(jeu.vue!, combat));
  /** La santé de la base attaquée, et celle de son bouclier s'il était allumé. */
  const sol = $derived(raidee ?? defendue);
  /** Où lire les jauges : au bilan, la fin du combat, même passé. */
  const x = $derived(fini ? total : Math.max(0, salve));
  function entre(suite: number[] | undefined): number {
    if (!suite || suite.length === 0) return 0;
    const i = Math.min(suite.length - 1, Math.floor(x));
    const j = Math.min(suite.length - 1, i + 1);
    return suite[i] + (suite[j] - suite[i]) * (x - Math.floor(x));
  }
  const FIXES = ['ruche', 'bat', 'tour'];
  /** Les unités d'en face, sans ce qui est bâti. */
  const adverses = $derived(donnees.unites.flatMap((u, i) => (u.camp === (attaque ? 'D' : 'A') && !FIXES.includes(u.type) ? [i] : [])));
  const vehicules = $derived(!attaque ? [] : donnees.unites.flatMap((u, i) => (u.camp === 'A' ? [i] : [])));
  /** D1516 : la santé moyenne de la flotte, et celle de la couvée, à chaque salve. */
  const flotte = $derived(donnees.sante.map((s) => vehicules.reduce((n, i) => n + (s[i] ?? 0), 0) / Math.max(1, vehicules.length)));
  const rang = $derived(combat.unites.findIndex((u) => u.genre === 'ruche'));
  const couvees = $derived(combat.sante.map((s) => s[rang] ?? 0));
  const debout = (qui: number[], a: number) => qui.filter((i) => (donnees.sante[Math.min(donnees.sante.length - 1, a)]?.[i] ?? 0) > 1e-9).length;
  /** Une jauge du tableau de bord : une part de santé, ou un nombre d'unités debout. */
  interface Jauge {
    nom: string;
    part: number;
    texte: string;
    dome?: boolean;
  }
  const sante = (nom: string, part: number, dome = false, d = 0): Jauge => ({ nom, part, texte: `${nombre(part * 100, d)} %`, dome });
  const compte = (nom: string): Jauge => {
    const n = debout(adverses, Math.floor(x + 0.35));
    return { nom, part: adverses.length > 0 ? n / adverses.length : 0, texte: remplir(tr.restent, { n, max: adverses.length }) };
  };
  const base = (nom: string): Jauge[] => [sante(nom, entre(sol?.sante_base)), ...(sol?.bouclier ? [sante(tr.bouclier, entre(sol.bouclier), true)] : [])];
  const nous = $derived(attaque ? [sante(tr.flotte, entre(flotte))] : base(tr.base));
  const eux = $derived.by((): Jauge[] => {
    if (raid && !attaque) return [compte(t.raid.assaillant)];
    if (raid) {
      const colonie = base(t.raid.colonie);
      return colonie.length === 1 && adverses.length > 0 ? [...colonie, compte(t.raid.defense)] : colonie;
    }
    return defense ? [compte(tr.essaim)] : [sante(tr.couvee, entre(couvees), false, 1), compte(tr.garde)];
  });
  const kgPille = $derived(raid ? Object.entries(raid.pille).reduce((n, [o, q]) => n + (q ?? 0) * (fiche(o)?.poids_kg ?? 1), 0) : 0);
  const perdu = $derived(attaque ? combat.flotte_detruite : raid ? kgPille > 0 : !defense?.repoussee);
  const derniere = $derived(combat.sante.length - 1);

  // --- Les gestes -----------------------------------------------------------------------------------------------------
  function fermer(): void {
    replay.adresse = null;
    replay.defense = null;
  }
  /** Les boutons du replay lui-même, cachés, font le travail. */
  const toucher = (id: string) => cadre?.contentDocument?.getElementById(id)?.click();
  function passer(): void {
    toucher('bSkip');
    fini = true;
  }
  function accelerer(): void {
    toucher('bSpd');
    vitesse = vitesse === 1 ? 2 : vitesse === 2 ? 4 : 1;
  }
  function revoir(): void {
    fini = false;
    salve = -1;
    toucher('bRe');
  }
  /** Retour à l'Appeau, sur ce palier. */
  function versAppeau(n: number): void {
    appeau.palier = n;
    fermer();
    ouvrirAppeau();
  }
  const gagne = $derived.by(() => {
    const m = jeu.vue?.etat.journal.find((j) => j.instant === combat.instant && j.quoi.type === 'appeau');
    return m?.quoi.type === 'appeau' ? m.quoi.tx : 0;
  });
  function clavier(e: KeyboardEvent): void {
    if (e.key !== 'Escape') return;
    e.preventDefault();
    e.stopPropagation();
    fermer();
  }
</script>

<svelte:window onkeydowncapture={clavier} />

<div class="replay-defense" role="dialog" aria-modal="true" aria-label={titre}>
  <iframe bind:this={cadre} src={adresse} title={titre} class:visible={etat3d !== 'charge'} class:ancien={etat3d === 'sans'} onload={() => cadre?.contentWindow?.addEventListener('keydown', clavier)}></iframe>
  {#if etat3d === 'charge'}<p class="charge">{tr.chargement}</p>{/if}
  {#if etat3d === 'sans'}
    <button class="fermer seul" onclick={fermer} aria-label={tr.fermer} title="{tr.fermer} [Échap]">✕</button>
  {:else}
    <div class="ombres" aria-hidden="true"></div>
    <header>
      <div class="camp base">
        {#each nous as j (j.nom)}
          <span class="nom">{j.nom}</span>
          <span class="jauge" class:dome={j.dome}><i style:width="{j.part * 100}%"></i></span>
          <b class="chiffres">{j.texte}</b>
        {/each}
      </div>
      <div class="titre">
        <span class="sur">{titre}</span>
        <strong>{courant ? t.temps[courant.k] : attaque ? tr.assaut_approche : raid ? t.raid.approche : tr.approche}</strong>
      </div>
      <div class="camp essaim">
        {#each eux as j (j.nom)}
          <b class="chiffres">{j.texte}</b>
          <span class="jauge"><i style:width="{j.part * 100}%"></i></span>
          <span class="nom">{j.nom}</span>
        {/each}
      </div>
      <button class="fermer" onclick={fermer} aria-label={tr.fermer} title="{tr.fermer} [Échap]">✕</button>
    </header>

    {#if courant && !fini}
      {#key courant.k}
        <p class="coup"><span class:barre={courant.eux.annule} style:color={courant.eux.couleur}>{courant.eux.nom}</span> <small>{courant.nous.nom}</small></p>
      {/key}
    {/if}

    {#if fini}
      <section class="bilan" class:perdu>
        <span class="sur">{titre}</span>
        <h2>{raidee ? raidee.issue.h : defense ? (defense.repoussee ? tr.tenue : tr.percee) : combat.ruche_detruite ? tr.couvee_detruite : combat.flotte_detruite ? tr.flotte_perdue : tr.couvee_tient}</h2>
        {#if defense && palier !== null}<Etoiles n={defense.etoiles} taille={44} />{/if}
        <div class="deroule"><Deroule {combat} /></div>
        <dl>
          {#if raid}
            <div><dt>{attaque ? t.raid.etat : t.raid.etat_base}</dt><dd>{remplir(t.raid.etat_valeur, { avant: nombre(raid.base_avant_pct), apres: nombre(raid.base_apres_pct) })}</dd></div>
            {#if (raid.bouclier_pct ?? 0) > 0.05}<div><dt>{tr.arretes}</dt><dd>{points(raid.bouclier_pct)}</dd></div>{/if}
            <div class:or={attaque && kgPille > 0}><dt>{t.raid.pille}</dt><dd>{kgPille > 0 ? poids(kgPille) : t.raid.rien}</dd></div>
            {#if attaque}<div><dt>{tr.hors_combat}</dt><dd>{remplir(tr.restent, { n: vehicules.length - debout(vehicules, derniere), max: vehicules.length })}</dd></div>{/if}
          {:else if defense}
          <div><dt>{tr.degats}</dt><dd>{defense.degats_pct < 0.05 ? tr.aucun : points(defense.degats_pct)}</dd></div>
          {#if defense.bouclier_pct > 0.05}<div><dt>{tr.arretes}</dt><dd>{points(defense.bouclier_pct)}</dd></div>{/if}
          {#if defense.breche}<div class="breche"><dt>{tr.breche}</dt><dd>{remplir(tr.breche_valeur, { nom: textes.jeu.batiments[defense.breche].nom, temps: dureeBreche() })}</dd></div>{/if}
          {:else}
            <div><dt>{tr.ote}</dt><dd>{points(((couvees[0] ?? 0) - couvees[derniere]) * 100)}</dd></div>
            <div><dt>{tr.reste}</dt><dd>{nombre(couvees[derniere] * 100, 1)} %</dd></div>
            <div><dt>{tr.hors_combat}</dt><dd>{remplir(tr.restent, { n: vehicules.length - debout(vehicules, derniere), max: vehicules.length })}</dd></div>
          {/if}
          {#if adverses.length > 0}<div><dt>{raid ? t.raid.abattus : tr.tombes}</dt><dd>{remplir(tr.restent, { n: adverses.length - debout(adverses, derniere), max: adverses.length })}</dd></div>{/if}
          {#if attaque && (raid?.prime_tx ?? 0) > 0}<div class="or"><dt>{t.raid.prime}</dt><dd>+{nombre(raid!.prime_tx!)} {monnaie.sigle}</dd></div>{/if}
          {#if primeTx > 0}<div class="or"><dt>{tr.prime}</dt><dd>+{nombre(primeTx)} {monnaie.sigle}</dd></div>{/if}
          {#if (defense?.biomasse_kg ?? 0) >= 0.5}<div class="or"><dt>{tr.biomasse}</dt><dd>+{poids(defense!.biomasse_kg)}</dd></div>{/if}
          {#if gagne > 0}<div class="or"><dt>{tr.gagne}</dt><dd>+{nombre(gagne)} {monnaie.sigle}</dd></div>{/if}
        </dl>
        <div class="gestes">
          {#if defense && palier !== null && defense.etoiles > 0}
            <button class="btn plein" onclick={() => versAppeau(palier + 1)}>{remplir(tr.suivant, { n: palier + 1 })}</button>
            {#if defense.etoiles < 3}<button class="btn" onclick={() => versAppeau(palier)}>{tr.plan}</button>{/if}
          {:else if palier !== null}
            <button class="btn plein" onclick={() => versAppeau(palier)}>{tr.plan}</button>
          {:else}
            <button class="btn plein" onclick={fermer}>{tr.continuer}</button>
          {/if}
          <button class="btn ghost" onclick={revoir}>{tr.revoir}</button>
          <!-- D1535 : pendant la prise en main, la page des rapports n'est pas encore là. -->
          {#if (jeu.vue?.etat.tutoriel ?? 0) >= TUTO.LIBRE}<button class="btn ghost" onclick={() => { const ou = cheminRapport(combat.instant); fermer(); aller(ou); }}>{tr.rapport}</button>{/if}
        </div>
      </section>
    {:else if etat3d === 'prete'}
      <footer>
        {#if temps.length > 0}
          <ol class="temps">
            {#each temps as x (x.k)}
              <li class="carte" class:joue={courant !== null && x.k < courant.k} class:cible={courant?.k === x.k}>
                <span class="fil"><i style:width="{Math.min(100, Math.max(0, ((salve - x.debut) / (x.fin - x.debut)) * 100))}%"></i></span>
                <span class="quand">{t.temps[x.k]}</span>
                <span class="eux" class:perce={x.eux.annule} style:--ton={x.eux.couleur}><Icone trace={x.eux.trace} taille={18} />{x.eux.court}</span>
                <span class="nous" class:contree={x.nous.annule}><Icone trace={x.nous.trace} taille={18} />{x.nous.court}</span>
              </li>
            {/each}
          </ol>
        {/if}
        <div class="commandes">
          <button class="btn" onclick={accelerer} aria-label="{tr.vitesse} ×{vitesse}">×{vitesse}</button>
          <button class="btn" onclick={passer}>{tr.passer}</button>
        </div>
      </footer>
    {/if}
  {/if}
</div>

<style>
  .replay-defense {
    position: fixed;
    inset: 0;
    z-index: 190;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    overflow: hidden;
    background: #020409;
    color: #e8f3ff;
  }
  iframe {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    opacity: 0;
    transition: opacity 0.9s ease;
  }
  iframe.visible {
    opacity: 1;
  }
  .ombres {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background:
      linear-gradient(180deg, rgba(2, 4, 9, 0.72), transparent 22%),
      linear-gradient(0deg, rgba(2, 4, 9, 0.82), rgba(2, 4, 9, 0.3) 14%, transparent 26%);
  }
  .charge {
    position: absolute;
    left: 50%;
    top: 42%;
    transform: translate(-50%, -50%);
    margin: 0;
    width: min(90vw, 520px);
    text-align: center;
    color: #9fb6d1;
    font: 500 17px var(--titre);
    letter-spacing: 0.08em;
  }
  .chiffres {
    font-variant-numeric: tabular-nums;
  }
  header {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr) 44px;
    gap: 20px;
    align-items: start;
    padding: 18px 20px 0 28px;
  }
  .camp {
    display: grid;
    grid-template-columns: auto minmax(60px, 260px) auto;
    align-items: center;
    gap: 8px 12px;
    font: 600 14px var(--titre);
    letter-spacing: 0.06em;
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.8);
  }
  .essaim {
    justify-content: end;
  }
  .camp b {
    font: 600 18px var(--titre);
    white-space: nowrap;
  }
  .base .nom {
    color: #7fd8ff;
  }
  .essaim .nom {
    color: #ff8a95;
  }
  .jauge {
    height: 8px;
    background: rgba(232, 243, 255, 0.14);
    overflow: hidden;
  }
  .jauge i {
    display: block;
    height: 100%;
    background: linear-gradient(90deg, #1f8fd6, #56d4ff);
    transition: width 0.4s ease-out;
  }
  .jauge.dome i {
    background: linear-gradient(90deg, #6fb7c9, #c9f4ff);
  }
  .essaim .jauge i {
    margin-left: auto;
    background: linear-gradient(270deg, #c3283a, #ff6b6b);
  }
  .titre {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    text-shadow: 0 1px 8px rgba(0, 0, 0, 0.9);
  }
  .sur {
    font: 600 14px var(--titre);
    letter-spacing: 0.06em;
    color: #b9cbe0;
  }
  .titre strong {
    font: 500 34px/1.1 var(--titre);
    letter-spacing: 0.02em;
  }
  .fermer {
    width: 44px;
    height: 44px;
    border: 1px solid rgba(232, 243, 255, 0.28);
    background: rgba(4, 10, 22, 0.6);
    color: #e8f3ff;
    font-size: 16px;
    cursor: pointer;
  }
  .fermer.seul {
    position: absolute;
    right: 20px;
    top: 18px;
  }
  .fermer:hover {
    border-color: #e8f3ff;
  }
  .coup {
    position: absolute;
    left: 0;
    right: 0;
    top: 15%;
    margin: 0;
    text-align: center;
    font: 600 clamp(34px, 4.6vw, 68px) / 1 var(--titre);
    letter-spacing: 0.02em;
    color: #fff;
    text-shadow: 0 2px 16px rgba(0, 0, 0, 0.85);
    pointer-events: none;
    animation: coup 2.6s cubic-bezier(0.16, 1, 0.3, 1) both;
  }
  .coup .barre {
    text-decoration: line-through;
    text-decoration-thickness: 3px;
  }
  .coup small {
    display: block;
    margin-top: 8px;
    font-size: 0.42em;
    font-weight: 500;
    color: #b8ecff;
  }
  @keyframes coup {
    0% {
      opacity: 0;
      transform: scale(1.35);
      filter: blur(10px);
    }
    16%,
    70% {
      opacity: 1;
      transform: none;
      filter: none;
    }
    100% {
      opacity: 0;
      transform: scale(0.98);
    }
  }
  footer {
    position: relative;
    display: flex;
    align-items: flex-end;
    gap: 14px;
    width: min(1240px, 100%);
    margin: 0 auto;
    padding: 0 28px 22px;
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .temps {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
  }
  .carte {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 16px;
    width: 100%;
    min-height: 48px;
    padding: 11px 14px 9px;
    border: 0;
    background: rgba(5, 12, 24, 0.72);
    color: #e8f3ff;
    font: 500 15px var(--titre);
    text-align: left;
  }
  .carte.cible {
    background: rgba(16, 52, 80, 0.86);
  }
  .carte.joue {
    opacity: 0.55;
  }
  .fil {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    height: 3px;
    background: rgba(232, 243, 255, 0.16);
  }
  .fil i {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .carte .quand {
    flex: 1;
    font-weight: 600;
  }
  .eux,
  .nous {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }
  .eux {
    color: var(--ton, #9fb6d1);
  }
  .eux.perce {
    color: #5fe0a0;
    text-decoration: line-through;
  }
  .nous {
    color: #7fd8ff;
  }
  .nous.contree {
    color: #ffb547;
    text-decoration: line-through;
  }
  .commandes {
    display: flex;
    gap: 8px;
    margin-left: auto;
  }
  .commandes .btn {
    min-width: 60px;
    min-height: 48px;
    background: rgba(5, 12, 24, 0.72);
  }
  .bilan {
    position: relative;
    align-self: center;
    margin: auto 16px;
    width: min(640px, calc(100% - 32px));
    max-height: calc(100dvh - 120px);
    overflow: auto;
    padding: 28px 34px 26px;
    background: rgba(4, 10, 20, 0.88);
    border-top: 3px solid #5fe0a0;
    text-align: center;
    animation: entree 0.7s cubic-bezier(0.16, 1, 0.3, 1) both;
  }
  .bilan.perdu {
    border-top-color: #ff6b6b;
  }
  @keyframes entree {
    from {
      opacity: 0;
      translate: 0 26px;
    }
  }
  .bilan h2 {
    margin: 2px 0 12px;
    font: 500 44px/1.05 var(--titre);
  }
  .deroule {
    margin: 18px 0 4px;
    text-align: left;
    font: 500 15px var(--titre);
  }
  dl {
    margin: 0;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    padding: 8px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  dt {
    color: #a9bfd8;
  }
  dd {
    margin: 0;
    font: 600 17px var(--titre);
  }
  .breche dd {
    color: #ffb547;
  }
  .or dd {
    color: #ffd36b;
  }
  .gestes {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
    margin-top: 20px;
  }
  .gestes .btn {
    min-height: 46px;
  }
  @media (prefers-reduced-motion: reduce) {
    .coup,
    .bilan {
      animation: none;
    }
  }
  @media (max-width: 1180px) {
    .camp {
      grid-template-columns: auto minmax(40px, 160px) auto;
    }
  }
  /* Téléphone debout. */
  @media (max-width: 760px) {
    header {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 44px;
      gap: 6px 12px;
      padding: 10px 10px 0 14px;
    }
    .titre {
      order: -1;
      grid-column: 1 / 3;
      align-items: flex-start;
      text-align: left;
    }
    .fermer {
      order: -1;
    }
    .titre strong {
      font-size: 26px;
    }
    .camp {
      grid-template-columns: 1fr auto;
      gap: 3px 8px;
    }
    .camp .jauge {
      grid-column: 1 / -1;
      order: 3;
    }
    .essaim {
      justify-content: stretch;
      grid-column: 2 / 4;
    }
    .essaim .nom {
      order: -1;
    }
    .essaim .nom:nth-of-type(n + 3) {
      order: 4;
    }
    .essaim b:nth-of-type(2) {
      order: 5;
    }
    .essaim .jauge:nth-of-type(n + 3) {
      order: 6;
    }
    .base .nom:nth-of-type(n + 2) {
      order: 4;
    }
    .base .jauge.dome {
      order: 6;
    }
    .base b:last-child {
      order: 5;
    }
    .camp b {
      font-size: 15px;
    }
    footer {
      flex-direction: column;
      align-items: stretch;
      padding: 0 10px calc(10px + env(safe-area-inset-bottom));
      gap: 8px;
    }
    .temps {
      gap: 6px;
    }
    .carte {
      flex-direction: column;
      align-items: flex-start;
      gap: 3px;
      padding: 9px 8px 7px;
      font-size: 13px;
    }
    .commandes .btn {
      flex: 1;
    }
    .commandes {
      margin: 0;
    }
    .bilan {
      padding: 20px 18px;
    }
    .bilan h2 {
      font-size: 34px;
    }
  }
  /* Téléphone couché : tout tient en deux bandes, la scène au milieu. */
  @media (max-height: 480px) and (min-width: 600px) {
    header {
      padding: 6px 8px 0 12px;
    }
    .titre strong {
      font-size: 22px;
    }
    footer {
      gap: 5px;
      padding: 0 10px 8px;
    }
    .carte {
      min-height: 40px;
      padding: 7px 10px 5px;
      font-size: 13px;
      gap: 2px 10px;
    }
    /* Les ordres à gauche, le bilan à droite : les boutons restent à l’écran. */
    .bilan {
      display: grid;
      grid-template-columns: 1.25fr 1fr;
      gap: 0 26px;
      width: min(800px, calc(100% - 20px));
      max-height: calc(100dvh - 66px);
      margin: auto 10px 8px;
      padding: 10px 18px;
    }
    .bilan > * {
      grid-column: 1 / -1;
    }
    .bilan .sur {
      display: none;
    }
    .bilan h2 {
      font-size: 26px;
      margin: 0 0 4px;
    }
    .bilan .deroule {
      grid-column: 1;
      margin: 0;
    }
    .bilan dl {
      grid-column: 2;
    }
    .bilan dl div {
      padding: 5px 0;
    }
    .bilan .gestes {
      margin-top: 10px;
    }
  }
</style>
