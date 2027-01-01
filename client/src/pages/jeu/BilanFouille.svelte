<script lang="ts">
  // D2079 (Preda, 01/01 : « quand je sors du contrôle du mécha, j'aimerais une fenêtre qui résume ce que j'ai gagné ») : les
  // matières remontées, les caisses ouvertes, ce que la fouille a coûté.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { fermable } from '../../lib/etat.svelte';
  import { type Fouille, MATIERES, nomChassis, nomMecha, ROCHE } from '../../lib/excavation';
  import { nombre, poids, remplir } from '../../lib/format';
  import { dessinObjet } from '../../lib/icones';
  import Icone from '../../lib/Icone.svelte';
  import { photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import { sonner } from '../../lib/son.svelte';
  import textes from '../../textes/fr.json';

  let { fouille, fermer }: { fouille: Fouille; fermer: () => void } = $props();

  const t = textes.jeu.excavation;
  const c = jeu.catalogue!.excavation;
  const kg = (id: string) => (id === ROCHE ? (c.etage.find((e) => e.m === fouille.m)?.kg_cube ?? 0) : (c.kg_minerai[id] ?? 0));
  const lots = $derived(MATIERES.map(([id, teinte]) => ({ id, teinte, n: fouille.cubes[id] ?? 0 })).filter((l) => l.n > 0));
  const total = $derived(lots.reduce((s, l) => s + l.n, 0));
  const nomCaisse = (id: string) => (c.chassis.some((x) => x.id === id) ? nomChassis(id) : nomMecha(id));
  const cout = $derived([fouille.coups > 0 ? remplir(t.tires, { n: nombre(fouille.coups) }) : '', fouille.usure >= 1 ? remplir(t.use, { n: nombre(fouille.usure) }) : ''].filter(Boolean));

  let bouton = $state<HTMLButtonElement | null>(null);
  $effect(() => {
    bouton?.focus();
    sonner('chapitre');
  });
  $effect(() => fermable(fermer));
  function portail(n: HTMLElement) {
    document.body.appendChild(n);
    return { destroy: () => n.remove() };
  }
  function touche(e: KeyboardEvent) {
    if (e.key !== 'Escape' && e.key !== 'Enter') return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (!e.repeat) fermer();
  }
</script>

<svelte:window onkeydowncapture={touche} />

<div class="fd fond" class:etroit={ui.etroit} use:portail role="dialog" aria-modal="true" aria-label={t.fouille}>
  <div class="carte">
    <p class="palier">{remplir(t.palier, { m: fouille.m })}</p>
    <h2>{t.fouille}</h2>
    {#if lots.length > 0}
      <!-- La pile de cubes : chaque matière y tient la place qu'elle a prise dans la benne. -->
      <div class="benne" aria-hidden="true">{#each lots as l (l.id)}<i style:flex={l.n} style:--t={l.teinte}></i>{/each}</div>
      <ul>
        {#each lots as l, i (l.id)}
          <li style:--t={l.teinte} style:--i={i}>
            <span class="ic">{#if photoObjet(l.id)}<img src={photoObjet(l.id)} alt="" />{:else}<Icone {...dessinObjet(l.id, 'minerai')} taille={40} />{/if}</span>
            <b>{poids(l.n * kg(l.id))}</b>
            <span class="nom">{nomObjet(l.id)}</span>
            <span class="n">{nombre(l.n)} / {nombre(total)}</span>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="vide">{t.fouille_vide}</p>
    {/if}
    {#each fouille.caisses as id, i (i)}
      <p class="caisse"><span>{t.de_la_caisse}</span><b>{nomCaisse(id)}</b></p>
    {/each}
    {#if cout.length > 0}<p class="cout">{cout.join(' · ')}</p>{/if}
    <button class="btn" bind:this={bouton} onclick={fermer}>{textes.jeu.moment.continuer}{#if !ui.etroit} <kbd>[{textes.jeu.moment.entree}]</kbd>{/if}</button>
  </div>
</div>

<style>
  .fond {
    position: fixed;
    inset: 0;
    z-index: 185;
    display: grid;
    place-items: center;
    padding: 20px;
    overflow: hidden auto;
    background: rgba(2, 6, 13, 0.86);
    animation: entrer 0.25s ease-out both;
  }
  .carte {
    display: flex;
    flex-direction: column;
    align-items: center;
    box-sizing: border-box;
    width: min(680px, 100%);
    padding: 30px 32px 28px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: linear-gradient(180deg, rgba(14, 30, 50, 0.97), rgba(5, 11, 22, 0.98));
  }
  .palier {
    margin: 0;
    font: 14px var(--mono);
    color: #8fd8f2;
  }
  h2 {
    margin: 6px 0 22px;
    font: 700 30px/1.1 var(--titre);
    text-transform: uppercase;
    text-align: center;
    color: #e8f3ff;
  }
  .benne {
    display: flex;
    gap: 2px;
    width: 100%;
    height: 16px;
    margin-bottom: 20px;
  }
  .benne i {
    min-width: 6px;
    background: var(--t);
    transform-origin: left;
    animation: remplir 0.7s 0.15s ease-out both;
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 14px;
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    justify-items: center;
    gap: 3px;
    flex: 1 1 104px;
    max-width: 150px;
    padding: 12px 6px 10px;
    background: rgba(120, 190, 255, 0.06);
    border-bottom: 2px solid var(--t);
    animation: lever 0.45s calc(0.2s + var(--i) * 0.09s) ease-out both;
  }
  .ic {
    display: grid;
    place-items: center;
    height: 48px;
  }
  .ic img {
    width: 48px;
    height: 48px;
    object-fit: cover;
  }
  li b {
    font: 20px var(--mono);
    color: #e8f3ff;
  }
  .nom {
    font-size: 14px;
    text-align: center;
    color: #c9dbef;
  }
  .n {
    font: 12px var(--mono);
    color: #8fa6c0;
  }
  .vide,
  .cout {
    margin: 16px 0 0;
    font-size: 14px;
    color: #a9c3df;
  }
  .caisse {
    display: grid;
    justify-items: center;
    gap: 2px;
    box-sizing: border-box;
    width: 100%;
    margin: 16px 0 0;
    padding: 12px;
    border: 1px solid rgba(255, 194, 71, 0.5);
    background: rgba(255, 194, 71, 0.1);
    font-size: 13px;
    color: #ffd98a;
  }
  .caisse b {
    font-size: 18px;
    color: #fff1cf;
  }
  .btn {
    min-width: 200px;
    min-height: 44px;
    margin-top: 24px;
  }
  kbd {
    font: inherit;
    opacity: 0.75;
  }
  .etroit .carte {
    padding: 22px 16px;
  }
  @keyframes entrer {
    from {
      opacity: 0;
    }
  }
  @keyframes remplir {
    from {
      transform: scaleX(0);
    }
  }
  @keyframes lever {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .fond,
    .fond * {
      animation: none !important;
    }
  }
</style>
