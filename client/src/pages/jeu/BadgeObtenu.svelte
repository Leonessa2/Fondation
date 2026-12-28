<script lang="ts">
  // D1779 (Preda, 25/12 : « un écran de récompense qui apparaît et qui met en valeur le badge que j'ai obtenu ») : l'épinglette en
  // grand, son nom, son texte. Plusieurs badges se suivent, un par un.
  import { untrack } from 'svelte';
  import { badgesNeufs, badgeVu } from '../../lib/badges-neufs';
  import { imageBadge, metalBadge, texteBadge } from '../../lib/badges';
  import { jeu } from '../../lib/base.svelte';
  import { replay } from '../../lib/combat.svelte';
  import { remplir } from '../../lib/format';
  import { ui } from '../../lib/interface.svelte';
  import { sonner } from '../../lib/son.svelte';
  import { vibrer } from '../../lib/vibration';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { HautFait } from '../../types/HautFait';

  const t = textes.jeu.badge_obtenu;

  let file = $state<HautFait[]>([]);
  let montre = $state<HautFait | null>(null);
  let rang = $state(1);
  let bouton = $state<HTMLButtonElement | null>(null);
  let depuis = 0;

  /** On ne coupe ni un combat rejoué, ni un écran ouvert, ni quelqu'un qui écrit. */
  function libre(): boolean {
    const a = document.activeElement;
    const ecrit = a instanceof HTMLTextAreaElement || (a instanceof HTMLInputElement && !/checkbox|radio|range|button/.test(a.type));
    // D2006 : les badges de la prise en main attendent la carte finale, puis le premier pas en jeu libre.
    return !document.hidden && !ecrit && !ui.adieux && replay.adresse === null && !document.querySelector('[role="dialog"], [aria-modal="true"]');
  }

  $effect(() => {
    const vue = jeu.vue;
    if (vue === null) return;
    const neufs = badgesNeufs(`${jeu.planete}/${jeu.nom}`, vue.etat.hauts_faits);
    const pret = vue.etat.tutoriel >= TUTO.LIBRE;
    untrack(() => {
      file = pret ? neufs.filter((h) => h !== montre && !(montre?.id === h.id && montre.niveau === h.niveau)) : [];
    });
  });

  // Il attend que l'écran soit libre, puis se montre.
  $effect(() => {
    if (montre !== null || file.length === 0) return;
    const essayer = () => {
      if (libre()) suivant(1);
    };
    essayer();
    const minuteur = window.setInterval(essayer, 700);
    return () => clearInterval(minuteur);
  });

  function suivant(n: number) {
    const [premier, ...reste] = untrack(() => file);
    montre = premier ?? null;
    file = reste;
    rang = n;
    if (!premier) return;
    badgeVu(premier);
    depuis = performance.now();
    sonner('chapitre');
    vibrer([18, 60, 18, 60, 40]);
  }

  $effect(() => {
    void montre;
    bouton?.focus();
  });

  function continuer() {
    // Un clic parti avant que l'écran arrive ne le ferme pas.
    if (performance.now() - depuis < 450) return;
    suivant(rang + 1);
  }
  function fermer() {
    if (performance.now() - depuis < 450) return;
    for (const h of file) badgeVu(h);
    file = [];
    montre = null;
  }
  function touche(e: KeyboardEvent) {
    if (!montre || (e.key !== 'Escape' && e.key !== 'Enter' && e.key !== ' ')) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (e.repeat) return;
    if (e.key === 'Escape') fermer();
    else continuer();
  }

  const fiche = $derived(montre ? texteBadge(montre.id) : null);
  const metal = $derived(montre && montre.niveau > 0 ? metalBadge(montre.niveau) : '');
  const paliers = $derived((jeu.catalogue?.capitale.haut_fait.find((f) => f.id === montre?.id)?.seuils.length ?? 0) > 1);
  const LUEURS: Record<number, string> = { 1: '214, 138, 82', 2: '196, 214, 232', 3: '255, 205, 96' };
  const lueur = $derived(paliers && montre ? (LUEURS[montre.niveau] ?? LUEURS[3]) : '120, 200, 255');
</script>

<svelte:window onkeydowncapture={touche} />

{#if montre && fiche}
  {#key `${montre.id}${montre.niveau}`}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (les touches sont prises par la fenêtre) -->
    <div class="recompense" class:etroit={ui.etroit} role="dialog" aria-modal="true" aria-label={fiche.nom} tabindex="-1" style:--lueur={lueur} onclick={continuer}>
      <span class="faisceau" aria-hidden="true"></span>
      <div class="badge">
        <span class="halo" aria-hidden="true"></span>
        <img src={imageBadge(montre.id, montre.niveau)} alt="" />
        <span class="reflet" aria-hidden="true" style:--masque="url('{imageBadge(montre.id, montre.niveau)}')"></span>
      </div>
      <p class="surtitre">{paliers && metal ? remplir(t.titre_metal, { metal }) : t.titre}</p>
      <h2>{fiche.nom}</h2>
      {#if fiche.texte}<p class="texte">{fiche.texte}</p>{/if}
      <div class="bas">
        <button class="btn" bind:this={bouton} onclick={(e) => { e.stopPropagation(); continuer(); }}>
          {file.length > 0 ? t.suivant : textes.jeu.moment.continuer}{#if !ui.etroit} <kbd>[{textes.jeu.moment.entree}]</kbd>{/if}
        </button>
        {#if rang + file.length > 1}<span class="compte">{rang} / {rang + file.length}</span>{/if}
      </div>
    </div>
  {/key}
{/if}

<style>
  .recompense {
    position: fixed;
    inset: 0;
    z-index: 190;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 24px;
    box-sizing: border-box;
    overflow: hidden auto;
    text-align: center;
    background:
      radial-gradient(ellipse 60% 55% at 50% 38%, rgba(var(--lueur), 0.16), transparent 70%),
      rgba(2, 6, 13, 0.93);
    animation: entrer 0.35s ease-out both;
  }
  /* La lumière tombe d'en haut sur l'épinglette. */
  .faisceau {
    position: absolute;
    top: -10%;
    left: 50%;
    width: min(760px, 150vw);
    height: 78%;
    transform: translateX(-50%);
    background: linear-gradient(180deg, rgba(var(--lueur), 0.2), transparent 88%);
    clip-path: polygon(44% 0, 56% 0, 92% 100%, 8% 100%);
    filter: blur(22px);
    pointer-events: none;
    animation: tomber 0.9s 0.15s ease-out both;
  }
  .badge {
    position: relative;
    flex: none;
    width: clamp(180px, 44dvh, 340px);
    aspect-ratio: 1;
    animation: poser 0.9s 0.2s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  .badge img {
    position: relative;
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
    filter: drop-shadow(0 26px 30px rgba(0, 0, 0, 0.65));
  }
  .halo {
    position: absolute;
    inset: -22%;
    background: radial-gradient(circle, rgba(var(--lueur), 0.34), transparent 64%);
    animation: respirer 4s ease-in-out infinite alternate;
  }
  /* Le reflet ne passe que sur le métal du badge. */
  .reflet {
    position: absolute;
    inset: 0;
    background: linear-gradient(108deg, transparent 40%, rgba(255, 255, 255, 0.75) 50%, transparent 60%) no-repeat 180% 0 / 260% 100%;
    -webkit-mask: var(--masque) center / contain no-repeat;
    mask: var(--masque) center / contain no-repeat;
    mix-blend-mode: screen;
    animation: passer 1.3s 0.9s ease-in-out both;
  }
  .surtitre {
    position: relative;
    margin: 26px 0 6px;
    font: 600 15px var(--titre);
    letter-spacing: 0.1em;
    color: rgb(var(--lueur));
    animation: lever 0.6s 0.6s ease-out both;
  }
  h2 {
    position: relative;
    margin: 0;
    font: 700 clamp(32px, 5vw, 60px) / 1.02 var(--titre);
    letter-spacing: 0.02em;
    text-transform: uppercase;
    text-wrap: balance;
    overflow-wrap: anywhere;
    color: #f2f8ff;
    animation: lever 0.6s 0.7s ease-out both;
  }
  .texte {
    position: relative;
    margin: 14px 0 0;
    max-width: 52ch;
    font: 17px / 1.5 var(--corps);
    text-wrap: pretty;
    color: #c9dbef;
    animation: lever 0.6s 0.85s ease-out both;
  }
  .bas {
    position: relative;
    display: grid;
    justify-items: center;
    gap: 10px;
    margin-top: 28px;
    animation: lever 0.6s 1s ease-out both;
  }
  .bas .btn {
    min-width: 200px;
    min-height: 44px;
  }
  .compte {
    font: 14px var(--mono);
    color: #a9c3df;
  }
  kbd {
    font: inherit;
    opacity: 0.75;
  }
  .etroit .badge {
    width: min(62vw, 38dvh);
  }
  @keyframes entrer {
    from {
      opacity: 0;
    }
  }
  @keyframes tomber {
    from {
      opacity: 0;
    }
  }
  @keyframes poser {
    from {
      opacity: 0;
      transform: translateY(-34px) scale(1.28);
      filter: brightness(2.4);
    }
  }
  @keyframes respirer {
    from {
      opacity: 0.65;
    }
  }
  @keyframes passer {
    to {
      background-position: -80% 0;
    }
  }
  @keyframes lever {
    from {
      opacity: 0;
      transform: translateY(14px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .recompense,
    .recompense * {
      animation: none !important;
    }
    .reflet {
      display: none;
    }
  }
</style>
