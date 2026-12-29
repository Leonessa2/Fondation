<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Une institution de la Capitale en vue Composant (D697), maquette V5 (D742, D743, D748) : en haut la
  // barre des institutions, comme celle des bâtiments et des enseignes (« ‹ Capitale », puis les noms
  // courts, le nom entier au survol) ; dessous la bannière fondue derrière le titre, son rôle en une phrase
  // et le solde à droite ; puis le contenu. Le visiophone est posé sur la page (Jeu.svelte) : sa place n'est
  // réservée que sur sa hauteur, le contenu qui commence plus bas prend toute la largeur.
  import { untrack, type Snippet } from 'svelte';
  import { nombre } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { attente, TUTO } from '../../lib/visio.svelte';
  import { regieOuverte } from '../../lib/abonnements';
  import { INSTITUTIONS, ouverteAuTuto, SECTIONS, SIGNES_INSTITUTIONS } from './institutions';

  let { vue, id, children }: { vue: VueBase; id: string; children: Snippet } = $props();

  const t = textes.jeu.capitale;
  const s: Record<string, { nom: string; onglet: string; desc: string }> = t.services;
  const fiche = $derived(INSTITUTIONS.find((i) => i.id === id)!);
  const ouvertes = $derived(INSTITUTIONS.filter((i) => i.vers && (i.id !== 'reseaux' || regieOuverte(vue)) && (vue.etat.tutoriel >= TUTO.LIBRE || ouverteAuTuto(i.id))));

  /** D1568 : rangées par famille, comme les enseignes de la Métropole. */
  const familles = $derived(SECTIONS.map((section) => ouvertes.filter((i) => i.section === section)).filter((liste) => liste.length > 0));

  // D1432 (A4) : le service ouvert vient au milieu de la barre.
  let barre = $state<HTMLElement | null>(null);
  $effect(() => {
    void id;
    const nav = barre;
    if (nav === null) return;
    untrack(() => {
      const ici = nav.querySelector<HTMLElement>('.choisi');
      if (ici) nav.scrollLeft += ici.getBoundingClientRect().left - nav.getBoundingClientRect().left - (nav.clientWidth - ici.offsetWidth) / 2;
    });
  });
</script>

<div class="batiment">
  {#if fiche.image}
    <div class="banniere" aria-hidden="true"><img src={fiche.image} alt="" /></div>
  {/if}
  <div class="place-visio" aria-hidden="true"></div>

  <!-- Les institutions de la Capitale, comme la barre des bâtiments : un clic pour changer (D742). -->
  <nav class="barre" aria-label={t.batiments} bind:this={barre}>
    <Lien vers="/capitale" classe="retour" titre={t.retour}>
      <Icone trace={SIGNES.gauche} taille={14} />
      <span>{t.retour}</span>
    </Lien>
    {#each familles as liste (liste[0].section)}
      <span class="famille">
        {#each liste as i (i.id)}
          <!-- D1350 : l’onglet où l'IA envoie le joueur clignote (la Régie, depuis Floresance, ne se trouvait pas). -->
          <!-- D1568 (Preda, 23/12) : son symbole de couleur à côté du nom, comme les enseignes de la Métropole. -->
          <span class="racc" class:actif={i.id === id} style:--signe={SIGNES_INSTITUTIONS[i.id].couleur}>
            <Lien vers={i.vers!} classe={i.id === id ? 'onglet choisi' : attente() === `service:${i.id}` ? 'onglet clignote' : 'onglet'}>
              <Icone trace={SIGNES_INSTITUTIONS[i.id].trace} couleur={SIGNES_INSTITUTIONS[i.id].couleur} taille={16} />
              <span title={s[i.id].nom}>{s[i.id].onglet}</span>
            </Lien>
          </span>
        {/each}
      </span>
    {/each}
  </nav>

  <header class="tete">
    <div class="identite">
      <h2>{s[id].nom}</h2>
      <p class="role">{s[id].desc}</p>
    </div>
    <div class="chiffres">
      <span class="lib">{t.solde}</span>
      <span class="val">{nombre(vue.etat.tx)}<small>{monnaie.sigle}</small></span>
    </div>
  </header>

  <div class="contenu">
    {@render children()}
  </div>
</div>

<style>
  .batiment {
    position: relative;
    isolation: isolate;
    padding: 0 0 24px;
  }
  .banniere {
    position: absolute;
    z-index: -1;
    top: 0;
    left: 0;
    right: 0;
    height: 420px;
    overflow: hidden;
    pointer-events: none;
    -webkit-mask-image: linear-gradient(180deg, #000 0, #000 52%, transparent 100%);
    mask-image: linear-gradient(180deg, #000 0, #000 52%, transparent 100%);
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

  /* Le visiophone posé sur la page (Jeu.svelte, .droite.dessus) : sa place, sur sa hauteur seulement (D743). */
  .place-visio {
    display: none;
    float: right;
    width: var(--place-visio, 286px);
    height: var(--haut-visio, 0px);
  }
  :global(.corps:has(> .droite.dessus)) .place-visio {
    display: block;
  }

  /* --- Barre des institutions (D742, D743) ------------------------------------------------ */
  .barre {
    /* Elle reste en haut quand la page défile, comme celle des enseignes. */
    position: sticky;
    top: 0;
    z-index: 5;
    display: flex;
    align-items: stretch;
    height: 46px;
    /* D1521 : jusqu’au bord quand le visiophone est replié. */
    margin-right: min(14px, var(--haut-visio, 0px));
    padding: 0 12px;
    background: rgba(4, 10, 22, 0.94);
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
    -webkit-backdrop-filter: blur(10px);
    backdrop-filter: blur(10px);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .barre :global(.retour) {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
    padding: 0 14px 0 4px;
    font: 600 13px/1 var(--titre);
    letter-spacing: 0.12em;
    color: #b9c6d8;
    text-decoration: none;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .barre :global(.retour:hover) {
    color: #fff;
  }
  .famille {
    display: flex;
    flex: none;
    align-items: stretch;
    padding: 0 3px;
    border-left: 1px solid rgba(255, 255, 255, 0.12);
  }
  .racc {
    display: flex;
    flex: none;
  }
  .barre :global(.onglet) {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
    /* Les douze institutions, leur symbole compris, tiennent sur une ligne en 1366. */
    padding: 0 7px;
    border-bottom: 2px solid transparent;
    font: 700 12px var(--titre);
    letter-spacing: 0.04em;
    color: #b4c6dc;
    text-decoration: none;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .barre :global(.onglet:hover) {
    color: #fff;
  }
  .barre :global(.onglet.choisi) {
    color: #fff;
    border-bottom-color: var(--signe, #43d1ff);
  }

  /* D2041 : sur un petit écran, le nom passe sous son symbole, comme dans la barre des bâtiments : tout tient. */
  @media (min-width: 901px) and (max-width: 1240px) {
    .barre {
      padding: 0 4px;
    }
    .barre :global(.retour) {
      padding: 0 8px;
    }
    .barre :global(.retour span) {
      display: none;
    }
    .famille {
      flex: 1 1 auto;
      justify-content: space-around;
      padding: 0;
    }
    .barre :global(.onglet) {
      flex-direction: column;
      justify-content: center;
      gap: 3px;
      padding: 0 4px;
      font-size: 10.5px;
      letter-spacing: 0.02em;
    }
  }

  /* --- En-tête : le titre comme les bâtiments, le solde à droite (D743, D748) --------------- */
  .tete {
    position: relative;
    z-index: 1;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 24px;
    padding: 26px 14px 18px 18px;
  }
  .identite {
    flex: 1 1 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  h2 {
    font: 700 48px/1 var(--titre);
    letter-spacing: 0.08em;
    color: #e8f3ff;
    text-transform: uppercase;
    text-shadow: 0 2px 18px rgba(2, 6, 14, 0.8);
  }
  .role {
    max-width: 760px;
    font-size: 17px;
    line-height: 1.4;
    color: #dbe8f6;
    text-shadow: 0 1px 10px rgba(2, 6, 14, 0.9);
  }
  /* D750 : l'or des institutions est accepté. */
  .chiffres {
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 12px 22px;
    background: rgba(2, 6, 14, 0.72);
    border: 1px solid rgba(255, 207, 122, 0.22);
    backdrop-filter: blur(10px);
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
    margin-left: 2px;
    font-size: 14px;
    color: #c9b48a;
  }
  .contenu {
    position: relative;
    z-index: 1;
  }

  /* --- Boutons des institutions (D746, D747) ------------------------------------------------
     Un seul bouton désactivé : pointillé gris, la raison écrite dedans. Le manque de TX reste orange,
     hachuré : « Il te manque N TX ». */
  .contenu :global(button.desactive:disabled),
  .contenu :global(button.desactive:disabled:hover) {
    background: transparent;
    border: 1px dashed rgba(169, 188, 211, 0.55);
    color: #a9bcd3;
    box-shadow: none;
    opacity: 1;
    cursor: not-allowed;
  }
  .contenu :global(button.manque:disabled),
  .contenu :global(button.manque:disabled:hover) {
    background: repeating-linear-gradient(135deg, rgba(255, 138, 31, 0.1) 0 6px, transparent 6px 12px);
    border: 1px dashed rgba(255, 138, 31, 0.75);
    color: #ffb27a;
    box-shadow: none;
    opacity: 1;
    cursor: not-allowed;
  }

  :global(.etroit) .tete {
    flex-wrap: wrap;
    padding: 18px 12px 14px;
  }
  :global(.etroit) h2 {
    font-size: 32px;
  }
  /* Téléphone : le visiophone n'est pas posé sur la page. */
  @media (max-width: 900px) {
    .place-visio {
      display: none;
    }
  }
  @media (max-width: 900px) {
    /* D1432 (A3) : le solde est déjà dans l'en-tête du téléphone. */
    .chiffres {
      display: none;
    }
    .barre {
      margin-right: 0;
    }
    .barre :global(.onglet) {
      padding: 0 12px;
    }
    .contenu :global(.btn) {
      font-size: 13px;
      height: auto;
      min-height: 44px;
      white-space: normal;
    }
  }
</style>
