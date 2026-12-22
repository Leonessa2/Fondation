<script lang="ts">
  // D1502 : l'Appeau, au Périmètre. Le joueur choisit un palier, voit la horde, ses manœuvres (toutes s'il l'a déjà
  // essayé), règle son plan pour elle, et l'appelle : le combat se joue aussitôt et son replay s'ouvre (Replay.svelte).
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { munitionsDuCombat } from '../../lib/batiments';
  import { nomGenre } from '../../lib/combat.svelte';
  import { nombre, poids, points, remplir } from '../../lib/format';
  import { PHOTOS_ESSAIM } from '../../lib/images';
  import { appeau, garde, lireApercu, palierOuvert, regles, type Ordres } from '../../lib/plan.svelte';
  import textes from '../../textes/fr.json';
  import type { Annonce } from '../../types/Annonce';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import Etoiles from './Etoiles.svelte';
  import PlanDefense from './PlanDefense.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.plan;
  const ta = t.appeau;
  const r = regles().appeau;
  const etoiles = $derived(vue.etat.appeau?.etoiles ?? []);
  /** Le plus haut palier qu'on peut appeler : le premier pas encore réussi. */
  const ouvert = $derived(palierOuvert(etoiles));
  const total = $derived(etoiles.reduce((s, e) => s + e, 0));

  const palier = $derived(Math.min(ouvert, appeau.palier ?? ouvert));

  /** Cinq paliers en vue ; trois au téléphone (D1520) : à cinq, les étoiles se touchaient et les cases étaient trop étroites. */
  let largeur = $state(0);
  const parPage = $derived(largeur > 0 && largeur < 420 ? 3 : 5);
  let page = $state<number | null>(null);
  const premier = $derived(page ?? Math.max(1, palier - (parPage >> 1)));

  // Le plan de ce palier : celui de la base, puis ce que le joueur y change ; rien ne part avant l'appel.
  const ordres = $derived((appeau.plans[palier] ?? vue.etat.plan_defense) as Ordres);

  let vu = $state.raw<Annonce | null>(null);
  const cle = $derived(JSON.stringify([palier, ordres, etoiles, ...garde(vue.etat)]));
  $effect(() => {
    if (cle === '') return;
    let perime = false;
    void lireApercu(vue, palier, ordres).then((a) => {
      if (!perime) vu = a;
    });
    return () => (perime = true);
  });

  const refus = $derived(vue.etat.tourelles.length < r.tourelles_min ? ta.sans_tourelle : '');
  /** D1543 : un appel tire les mêmes munitions que la vraie horde : le dire avant, et prévenir quand il n'en resterait pas. */
  const munitions = $derived(munitionsDuCombat(vue));
  const courtes = $derived(vue.etat.vague !== undefined && vue.etat.vague !== null && munitions.some((m) => m.a < 2 * m.kg));
  const acquises = $derived(etoiles[palier - 1] ?? 0);
  const prime = $derived(r.prime_tx + r.prime_par_palier_tx * (palier - 1));

  async function appeler(): Promise<void> {
    // Le palier et son plan restent affichés au retour du replay : on change un ordre et on rappelle.
    appeau.palier = palier;
    appeau.plans[palier] = [...ordres] as Ordres;
    await agir({ type: 'appeler_horde', palier, ordres: [...ordres] as Ordres });
  }
</script>

<Panneau titre={ta.titre} badge={total > 0 ? remplir(total > 1 ? ta.total : ta.total_1, { n: total }) : ''} ton="orange" aide={ta.aide}>
  <div class="paliers" bind:clientWidth={largeur}>
    <button class="fl" aria-label={ta.precedent} disabled={premier <= 1} onclick={() => (page = Math.max(1, premier - parPage))}>‹</button>
    <ol>
      {#each Array.from({ length: parPage }, (_, i) => premier + i) as n (n)}
        <li>
          <button class="palier" class:choisi={n === palier} disabled={n > ouvert} aria-pressed={n === palier} aria-label={remplir(ta.palier, { n })} onclick={() => (appeau.palier = n)}>
            <b>{n}</b>
            <Etoiles n={etoiles[n - 1] ?? 0} taille={13} />
          </button>
        </li>
      {/each}
    </ol>
    <button class="fl" aria-label={ta.suivant} disabled={premier + parPage > ouvert + 1} onclick={() => (page = premier + parPage)}>›</button>
  </div>

  {#if vu}
    <div class="corps">
      <div class="plan-de">
        <PlanDefense {ordres} manoeuvres={vu.manoeuvres} occupe={jeu.occupe} changer={(o) => (appeau.plans[palier] = o)} />
      </div>
      <div class="fiche">
        <!-- D1534 : les chances et l'appel d'abord : à 1366 × 768, le bouton passait sous la barre d'inventaire. -->
        <!-- D1543 : au téléphone, les chances et l'appel restent en bas de l'écran pendant qu'on change ses ordres. -->
        <div class="appel">
        <p class="chances" class:faible={vu.coups_pct > r.etoiles[0] || vu.chances.repoussee_pct < 70} role="status">
          <b>{remplir(t.chances, { pct: nombre(vu.chances.repoussee_pct) })}</b>
          <span>{vu.coups_pct >= 0.5 ? remplir(t.coups, { pct: points(vu.coups_pct) }) : t.intacte}</span>
        </p>
        <button class="btn plein" disabled={jeu.occupe || refus !== ''} onclick={appeler}>{ta.appeler}</button>
        </div>
        {#if refus}<p class="note">{refus}</p>
        {:else if munitions.length > 0}
          <p class="note" class:court={courtes}>{remplir(ta.munitions, { liste: munitions.map((m) => remplir(ta.munition, { nom: nomObjet(m.objet), kg: nombre(m.kg), a: poids(m.a) })).join(' · ') })}{#if courtes}&nbsp;{ta.sans_munitions}{/if}</p>
        {/if}
        <ul class="horde" aria-label={ta.horde}>
          {#each vu.unites as [genre, n] (genre)}
            <li><img src={PHOTOS_ESSAIM[genre]} alt="" loading="lazy" /><span><b>{n}</b> {nomGenre(genre, n)}</span></li>
          {/each}
        </ul>
        <div class="prix">
          <p>{ta.etoile_si}</p>
          <ul>
            {#each r.etoiles as max, i (max)}
              <li class:acquise={acquises > i}><Etoiles n={i + 1} taille={14} /><span>{remplir(ta.etoile, { pct: points(max) })}</span></li>
            {/each}
          </ul>
          <p>{acquises >= 3 ? ta.tout_gagne : remplir(ta.gain, { tx: nombre(prime) })}</p>
        </div>
      </div>
    </div>
  {/if}
</Panneau>

<style>
  .note.court {
    color: #ffb547;
  }
  .paliers {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr) 44px;
    gap: 8px;
    align-items: stretch;
  }
  ol,
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .paliers ol {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: 8px;
  }
  .palier,
  .fl {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    width: 100%;
    min-height: 54px;
    padding: 6px 2px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.5);
    color: #e8f3ff;
    cursor: pointer;
  }
  .palier b {
    font: 600 22px/1 var(--titre);
  }
  .fl {
    font: 500 24px var(--titre);
    color: #8fb0d3;
  }
  .palier:hover:not(:disabled),
  .fl:hover:not(:disabled) {
    border-color: #43d1ff;
  }
  .palier.choisi {
    border-color: #ffd36b;
    background: rgba(255, 211, 107, 0.12);
    opacity: 1;
  }
  .palier:disabled:not(.choisi),
  .fl:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .corps {
    display: grid;
    gap: 18px 26px;
  }
  .plan-de {
    display: grid;
    gap: 10px;
    align-content: start;
    min-width: 0;
  }
  .fiche {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .appel {
    display: contents;
  }
  .fiche .btn {
    min-height: 50px;
  }
  .horde {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 20px;
  }
  .horde li {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 15px;
    color: #b9cbe0;
  }
  .horde b {
    font: 600 20px var(--titre);
    color: #e8f3ff;
  }
  .horde img {
    width: 56px;
    height: 56px;
    object-fit: cover;
  }
  .prix {
    font-size: 13.5px;
    color: #9fb6d1;
  }
  .prix li {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 1px 0;
  }
  .prix li.acquise {
    color: #ffd36b;
  }
  .prix p {
    margin: 5px 0 0;
    color: #ffd36b;
    font: 600 15px var(--titre);
  }
  .chances {
    margin: 0;
    font-size: 15px;
    color: #b9cbe0;
  }
  .chances b {
    display: block;
    font: 600 17px var(--titre);
    color: #5fe0a0;
  }
  .chances.faible b {
    color: #ffb547;
  }
  .note {
    margin: 0;
    font-size: 13.5px;
    color: #ffb547;
  }
  @container (min-width: 820px) {
    .corps {
      grid-template-columns: minmax(0, 1fr) 280px;
    }
  }
  /* Écran moyen : la horde, l'enjeu et l'appel en ligne, au-dessus du plan. */
  @container (min-width: 560.02px) and (max-width: 819.98px) {
    .fiche {
      order: -1;
      display: grid;
      grid-template-columns: 1fr auto 230px;
      grid-template-rows: auto auto 1fr;
      gap: 8px 24px;
    }
    .horde {
      grid-area: 1 / 1 / 4 / 2;
      flex-direction: column;
      flex-wrap: nowrap;
    }
    .prix {
      grid-area: 1 / 2 / 4 / 3;
    }
    .chances,
    .fiche .btn,
    .fiche .note {
      grid-column: 3;
    }
  }
  /* Au téléphone : la horde et l'enjeu d'abord, le plan ensuite, l'appel au bout. */
  @container (max-width: 560px) {
    .corps {
      display: flex;
      flex-direction: column;
    }
    .fiche {
      display: contents;
    }
    .appel {
      position: sticky;
      bottom: 0;
      z-index: 3;
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      align-items: center;
      gap: 4px 12px;
      margin: 0 -12px;
      padding: 10px 12px;
      border-top: 1px solid rgba(255, 211, 107, 0.45);
      background: #060d1a;
    }
    .appel .chances {
      font-size: 13.5px;
      line-height: 1.25;
    }
    .appel .chances b {
      font-size: 16px;
    }
    .appel .btn {
      padding: 0 14px;
      letter-spacing: 1px;
    }
    .horde,
    .prix {
      order: -1;
    }
  }
  @container (max-width: 560px) {
    .paliers {
      gap: 5px;
    }
    .paliers ol {
      gap: 5px;
    }
  }
</style>
