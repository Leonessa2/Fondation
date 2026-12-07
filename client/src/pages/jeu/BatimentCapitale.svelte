<script lang="ts">
  // Un bâtiment de la Capitale en vue Composant (D697, Jonathan 07/12 : « vois ses bâtiments dans une vue
  // composant ») : le même dessin que la page d'un bâtiment de la base (D577) — la bannière fondue derrière
  // le titre, la famille, le nom, son rôle en une phrase, le solde à droite — puis la barre des bâtiments de
  // la Capitale pour passer de l'un à l'autre d'un clic, et le contenu du service dessous.
  import type { Snippet } from 'svelte';
  import { nombre } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { INSTITUTIONS } from './institutions';

  let { vue, id, children }: { vue: VueBase; id: string; children: Snippet } = $props();

  const t = textes.jeu.capitale;
  const s: Record<string, { nom: string; desc: string }> = t.services;
  const familles: Record<string, string> = t.familles;
  const fiche = $derived(INSTITUTIONS.find((i) => i.id === id)!);
  const ouvertes = INSTITUTIONS.filter((i) => i.vers);
</script>

<div class="batiment">
  {#if fiche.image}
    <div class="banniere" aria-hidden="true"><img src={fiche.image} alt="" /></div>
  {/if}
  <header class="tete">
    <div class="haut">
      <div class="identite">
        <Lien vers="/capitale" classe="retour">
          <Icone trace={SIGNES.gauche} taille={13} />
          {t.retour}
        </Lien>
        <p class="famille">{familles[fiche.famille]}</p>
        <h2>{s[id].nom}</h2>
        <p class="role">{s[id].desc}</p>
      </div>
      <div class="chiffres">
        <div class="chiffre">
          <span class="lib">{t.solde}</span>
          <span class="val">{nombre(vue.etat.tx)}<small> TX</small></span>
        </div>
      </div>
    </div>
    <!-- Les bâtiments de la Capitale, comme les onglets d'une page bâtiment : un clic pour changer. -->
    <nav class="barre" aria-label={t.batiments}>
      {#each ouvertes as i (i.id)}
        <Lien vers={i.vers!} classe={i.id === id ? 'onglet choisi' : 'onglet'}>{s[i.id].nom}</Lien>
      {/each}
    </nav>
  </header>
  {@render children()}
</div>

<style>
  .batiment {
    position: relative;
    isolation: isolate;
    padding: 0 0 24px;
  }
  .batiment > :global(* + *) {
    margin-top: 16px;
  }
  .banniere {
    position: absolute;
    z-index: -1;
    top: -40px;
    left: -32px;
    right: calc(-1 * var(--place-visio, 286px) - 40px);
    height: 420px;
    overflow: hidden;
    pointer-events: none;
    -webkit-mask-image: linear-gradient(180deg, transparent 0, #000 12%, #000 52%, transparent 100%);
    mask-image: linear-gradient(180deg, transparent 0, #000 12%, #000 52%, transparent 100%);
  }
  .banniere img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 40%;
    filter: saturate(0.95) brightness(0.9);
  }
  .banniere::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, rgba(2, 6, 14, 0.94) 0%, rgba(2, 6, 14, 0.62) 32%, rgba(2, 6, 14, 0.18) 62%, rgba(2, 6, 14, 0.5) 100%);
  }
  .tete {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding-top: 14px;
  }
  .haut {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 16px 32px;
  }
  .identite {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    line-height: 1.1;
  }
  .identite :global(.retour) {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 22px;
    margin-bottom: 2px;
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    color: #ffcf7a;
    text-transform: uppercase;
  }
  .identite :global(.retour:hover) {
    color: #fff6e0;
  }
  .famille {
    font: 600 12px var(--titre);
    letter-spacing: 0.14em;
    color: #c9b48a;
    text-transform: uppercase;
  }
  h2 {
    font: 700 48px/1 var(--titre);
    letter-spacing: 0.08em;
    color: #e8f3ff;
    text-transform: uppercase;
    text-shadow: 0 2px 18px rgba(2, 6, 14, 0.8);
  }
  .role {
    max-width: 820px;
    font-size: 17px;
    line-height: 1.4;
    color: #dbe8f6;
    text-shadow: 0 1px 10px rgba(2, 6, 14, 0.9);
  }
  .chiffres {
    display: flex;
    gap: 24px;
    padding: 12px 22px;
    background: rgba(2, 6, 14, 0.72);
    border: 1px solid rgba(255, 207, 122, 0.22);
    backdrop-filter: blur(10px);
  }
  .chiffre {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .lib {
    font: 600 12px/1.2 var(--titre);
    letter-spacing: 0.12em;
    color: #c9b48a;
    text-transform: uppercase;
  }
  .val {
    font: 30px/1 var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .val small {
    font-size: 14px;
    color: #c9b48a;
  }
  .barre {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid rgba(255, 207, 122, 0.25);
    background: rgba(2, 6, 14, 0.66);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .barre :global(.onglet) {
    flex: none;
    padding: 12px 18px;
    border-bottom: 2px solid transparent;
    font: 700 13px var(--titre);
    letter-spacing: 0.12em;
    color: #8fb0d3;
    text-transform: uppercase;
    text-decoration: none;
  }
  .barre :global(.onglet:hover) {
    color: #fff6e0;
  }
  .barre :global(.onglet.choisi) {
    color: #ffcf7a;
    border-bottom-color: #ffcf7a;
  }
</style>
