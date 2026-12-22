<script lang="ts">
  // D1627 : la première fois qu'un objet sort du Constructeur, ou qu'une fusion atteint un palier, tout l'écran le montre :
  // ce qui le compose s'allume pièce par pièce, puis l'objet sort de l'ombre. Un clic, [Entrée] ou [Échap] le referme à
  // tout moment. Des images du jeu et des transformations CSS : rien à calculer pour les petites configurations (D1220).
  import { untrack } from 'svelte';
  import { jeu, nomEmplacement, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { effetObjet } from '../../lib/batiments';
  import { nombre, remplir } from '../../lib/format';
  import { BANNIERES, photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import { momentNouveau, type Moment } from '../../lib/moments.svelte';
  import { sonner } from '../../lib/son.svelte';
  import { vibrer } from '../../lib/vibration';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import ImageObjet from './ImageObjet.svelte';

  const t = textes.jeu.moment;
  const catalogue = jeu.catalogue!;
  const recettes = catalogue.production.constructeur.recette;
  const recetteDe = (objet: string) => recettes.find((r) => r.sortie === objet);
  /** Une fusion passe devant, du plus haut niveau au plus bas ; puis ce qui demande le plus de travail. */
  const fusionDe = (objet: string) => {
    const k = /^(kit_[a-z]+)_n(\d+)$/.exec(objet);
    return k && Number(k[2]) > 1 ? { kit: k[1], niveau: Number(k[2]) } : null;
  };
  const rang = (objet: string) => {
    const f = fusionDe(objet);
    return f ? 1000 + f.niveau : (recetteDe(objet)?.duree ?? 0);
  };

  let moment = $state<Moment | null>(null);
  let sortie = $state(false);
  let bouton = $state<HTMLButtonElement | null>(null);

  /** On ne coupe ni un combat rejoué, ni un écran ouvert, ni quelqu'un qui écrit. */
  function libre(): boolean {
    const a = document.activeElement;
    const ecrit = a instanceof HTMLTextAreaElement || (a instanceof HTMLInputElement && !/checkbox|radio|range|button/.test(a.type));
    return !document.hidden && !ecrit && !document.querySelector('[role="dialog"], [aria-modal="true"]');
  }

  $effect(() => {
    const vue = jeu.vue;
    if (vue === null || vue.etat.tutoriel < TUTO.LIBRE) return;
    untrack(() => {
      if (moment || !libre()) return;
      const neuf = momentNouveau(vue, `${jeu.planete}/${jeu.nom}`, rang);
      if (!neuf) return;
      moment = neuf;
      sortie = false;
      sonner('chapitre');
      vibrer([18, 60, 18, 60, 40]);
    });
  });

  $effect(() => bouton?.focus());

  function fermer() {
    if (sortie) return;
    sortie = true;
    setTimeout(() => (moment = null), 380);
  }
  function touche(e: KeyboardEvent) {
    if (!moment || (e.key !== 'Escape' && e.key !== 'Enter' && e.key !== ' ')) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    fermer();
  }

  const fusion = $derived(moment ? fusionDe(moment.objet) : null);
  const fiche = $derived(moment ? recetteDe(moment.objet) : undefined);
  const fond = $derived(fusion ? (BANNIERES.fusionneur ?? BANNIERES.constructeur) : BANNIERES.constructeur);
  const nom = $derived.by(() => {
    if (!moment) return '';
    if (!fusion) return nomObjet(moment.objet);
    const e = catalogue.production.fusionneur.kits.kit.find((k) => k.id === fusion.kit)?.equipement ?? '';
    return remplir(t.fusion_nom, { nom: nomEmplacement(e), n: fusion.niveau });
  });
  const faits = $derived(recettes.filter((r) => jeu.vue?.etat.sorties_faites?.[r.sortie] !== undefined).length);
  /** Le retard de l'objet : il attend que ses pièces soient allumées. */
  const pieces = $derived(fiche?.entrees ?? []);
  const revele = $derived(0.5 + Math.min(pieces.length, 6) * 0.16);
</script>

<svelte:window onkeydowncapture={touche} />

{#if moment}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (les touches sont prises par la fenêtre) -->
  <div class="moment" class:sortie class:etroit={ui.etroit} role="dialog" aria-modal="true" aria-label={nom} tabindex="-1" style:--revele="{revele}s" onclick={fermer}>
    {#if fond}<img class="fond" src={fond} alt="" />{/if}
    <span class="voile" aria-hidden="true"></span>
    <div class="scene">
      <div class="objet">
        {#if photoObjet(moment.objet)}<img src={photoObjet(moment.objet)} alt="" />{:else}<ImageObjet objet={moment.objet} taille={220} />{/if}
        <span class="eclat" aria-hidden="true"></span>
      </div>
      <div class="dit">
        <p class="surtitre">{fusion ? t.fusion : t.premiere}</p>
        <h2>{nom}</h2>
        <p class="effet">
          {fusion ? remplir(t.fusion_vaut, { n: nombre((fusion.niveau * (fusion.niveau + 1)) / 2) }) : effetObjet(catalogue, moment.objet)}
        </p>
        {#if pieces.length > 0}
          <ul class="pieces" aria-label={t.compose}>
            {#each pieces as e, i (e.objet)}
              <li style:--i={i}>
                <ImageObjet objet={e.objet} taille={40} />
                <span><b>{quantiteCourte(e.objet, e.quantite)}</b> {nomObjet(e.objet)}</span>
              </li>
            {/each}
          </ul>
        {/if}
        {#if moment.aussi.length > 0}<p class="aussi">{remplir(t.aussi, { liste: moment.aussi.map(nomObjet).join(', ') })}</p>{/if}
        <div class="bas">
          {#if !fusion}
            <div class="collection">
              <span>{remplir(t.collection, { n: faits, total: recettes.length })}</span>
              <span class="fil"><span style:width="{(faits / recettes.length) * 100}%"></span></span>
            </div>
          {/if}
          <button class="btn" bind:this={bouton} onclick={fermer}>{t.continuer}{#if !ui.etroit} <kbd>[{t.entree}]</kbd>{/if}</button>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .moment {
    position: fixed;
    inset: 0;
    z-index: 190;
    display: grid;
    place-items: center;
    overflow: hidden;
    background: #02060d;
    animation: entrer 0.45s ease-out both;
    transition: opacity 0.36s ease;
  }
  .moment.sortie {
    opacity: 0;
  }
  .fond {
    position: absolute;
    inset: -4%;
    width: 108%;
    height: 108%;
    object-fit: cover;
    filter: blur(7px) brightness(0.34) saturate(0.7);
    animation: approcher 14s ease-out both;
  }
  .voile {
    position: absolute;
    inset: 0;
    background: radial-gradient(ellipse at 34% 48%, transparent 0, rgba(2, 6, 13, 0.62) 58%, rgba(2, 6, 13, 0.94) 100%);
  }
  .scene {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr);
    align-items: center;
    gap: clamp(24px, 4vw, 64px);
    width: min(1160px, calc(100vw - 64px));
  }
  .objet {
    position: relative;
    display: grid;
    place-items: center;
    aspect-ratio: 4 / 3;
    max-height: calc(100dvh - 120px);
    overflow: hidden;
    background: #050b16;
    box-shadow:
      0 40px 90px rgba(0, 0, 0, 0.7),
      0 0 0 1px rgba(120, 190, 255, 0.2);
  }
  .objet img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    animation: sortir 1.5s var(--revele) cubic-bezier(0.2, 0.7, 0.2, 1) both;
  }
  .eclat {
    position: absolute;
    inset: 0;
    background: linear-gradient(104deg, transparent 38%, rgba(226, 244, 255, 0.5) 50%, transparent 62%);
    transform: translateX(-110%);
    animation: passer 1.1s calc(var(--revele) + 0.15s) ease-in-out both;
  }
  .surtitre {
    margin: 0 0 6px;
    font: 600 15px var(--titre);
    letter-spacing: 0.08em;
    color: #7fd6ff;
    animation: lever 0.6s calc(var(--revele) + 0.35s) ease-out both;
  }
  h2 {
    margin: 0;
    font: 700 clamp(34px, 4.4vw, 60px) / 1 var(--titre);
    letter-spacing: 0.02em;
    text-transform: uppercase;
    text-wrap: balance;
    color: #f2f8ff;
    animation: lever 0.7s calc(var(--revele) + 0.45s) ease-out both;
  }
  .effet {
    margin: 14px 0 0;
    max-width: 46ch;
    font: 16px / 1.5 var(--corps);
    color: #c9dbef;
    animation: lever 0.7s calc(var(--revele) + 0.6s) ease-out both;
  }
  .pieces {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 16px;
    margin: 20px 0 0;
    padding: 0;
    list-style: none;
  }
  .pieces li {
    display: flex;
    align-items: center;
    gap: 9px;
    font: 14px var(--corps);
    color: #a9c3df;
    animation: allumer 0.5s calc(0.3s + var(--i) * 0.16s) ease-out both;
  }
  .pieces b {
    font: 14px var(--mono);
    color: #e8f3ff;
  }
  .aussi {
    margin: 16px 0 0;
    font: 14px / 1.45 var(--corps);
    color: #8fb0d3;
    animation: lever 0.6s calc(var(--revele) + 0.8s) ease-out both;
  }
  .bas {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 14px 24px;
    margin-top: 26px;
  }
  .collection {
    flex: 1 1 190px;
    display: grid;
    gap: 7px;
    font: 13.5px var(--corps);
    color: #a9c3df;
    animation: lever 0.6s calc(var(--revele) + 0.9s) ease-out both;
  }
  .fil {
    height: 3px;
    background: rgba(120, 190, 255, 0.18);
  }
  .fil span {
    display: block;
    height: 100%;
    background: #5fe0a0;
  }
  kbd {
    font: inherit;
    opacity: 0.75;
  }
  .etroit .scene {
    grid-template-columns: minmax(0, 1fr);
    align-content: center;
    gap: 20px;
    width: calc(100vw - 32px);
    max-height: 100dvh;
    padding: 16px 0;
    overflow-y: auto;
  }
  .etroit .objet {
    aspect-ratio: 16 / 10;
  }
  .etroit .bas .btn {
    flex: 1 1 100%;
    min-height: 44px;
  }
  @keyframes entrer {
    from {
      opacity: 0;
    }
  }
  @keyframes approcher {
    from {
      transform: scale(1);
    }
    to {
      transform: scale(1.05);
    }
  }
  @keyframes sortir {
    from {
      filter: brightness(0.05) saturate(0);
      transform: scale(1.09);
    }
    45% {
      filter: brightness(1.35) saturate(0.9);
    }
    to {
      filter: none;
      transform: scale(1);
    }
  }
  @keyframes passer {
    to {
      transform: translateX(110%);
    }
  }
  @keyframes lever {
    from {
      opacity: 0;
      transform: translateY(14px);
    }
  }
  @keyframes allumer {
    from {
      opacity: 0;
      filter: brightness(2.2);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .moment,
    .moment * {
      animation: none !important;
    }
    .eclat {
      display: none;
    }
  }
</style>
