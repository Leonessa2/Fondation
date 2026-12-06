<script lang="ts">
  // La Capitale (D77, D628), au dessin de la rue d'une Métropole (D577, D629) : le décor en grand, le
  // titre et ses chiffres, puis les institutions en cartes illustrées. Un clic ouvre le service, avec
  // un bandeau « ‹ Capitale » qui reste en haut quand la page défile. La Chambre de Commerce (les
  // ligues) y est (D626) ; les classements sont dans le dossier (D540). Les autres services (D23) ne
  // sont pas encore faits : leur carte le dit. Images : celles déjà dans le jeu, provisoires.
  import { nombre } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { BANNIERES, IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Ligues from './Ligues.svelte';
  import Parlement from './Parlement.svelte';
  import Chantiers from './Chantiers.svelte';

  let { vue, service }: { vue: VueBase; service: string | null } = $props();

  const t = textes.jeu.capitale;
  const s: Record<string, { nom: string; desc: string }> = t.services;
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const OR = '#ffcf7a';
  /** Les institutions, dans l'ordre de la maquette ; `vers` : celles qui s'ouvrent déjà. */
  const INSTITUTIONS: { id: string; image: string | undefined; vers?: string }[] = [
    { id: 'chambre', image: IMAGES.metropole, vers: '/capitale/chambre' },
    { id: 'parlement', image: IMAGES.capitale, vers: '/capitale/parlement' },
    { id: 'decrets', image: BANNIERES.commandement },
    { id: 'chantiers', image: BANNIERES.chantier, vers: '/capitale/chantiers' },
    { id: 'effort', image: BANNIERES.perimetre },
    { id: 'classements', image: BANNIERES.spatioport, vers: '/dossier' },
  ];
  const ouvertes = $derived(libre ? INSTITUTIONS.filter((i) => i.vers).length : 0);
</script>

{#if service === 'chambre' && libre}
  <div class="service">
    <header class="bandeau-service">
      <Lien vers="/capitale" classe="retour">
        <Icone trace={SIGNES.gauche} taille={14} />
        {t.retour}
      </Lien>
      <span class="nom-service">{s.chambre.nom}</span>
      <span class="solde">{nombre(vue.etat.tx)} TX</span>
    </header>
    <Ligues {vue} />
  </div>
{:else if service === 'parlement' && libre}
  <div class="service">
    <header class="bandeau-service">
      <Lien vers="/capitale" classe="retour">
        <Icone trace={SIGNES.gauche} taille={14} />
        {t.retour}
      </Lien>
      <span class="nom-service">{s.parlement.nom}</span>
      <span class="solde">{nombre(vue.etat.tx)} TX</span>
    </header>
    <Parlement />
  </div>
{:else if service === 'chantiers' && libre}
  <div class="service">
    <header class="bandeau-service">
      <Lien vers="/capitale" classe="retour">
        <Icone trace={SIGNES.gauche} taille={14} />
        {t.retour}
      </Lien>
      <span class="nom-service">{s.chantiers.nom}</span>
      <span class="solde">{nombre(vue.etat.tx)} TX</span>
    </header>
    <Chantiers {vue} />
  </div>
{:else}
  <div class="ville" style:--q={OR}>
    <img class="decor" src={IMAGES.capitale} alt="" />
    <div class="voile"></div>

    <header class="tete">
      <div class="titres">
        <p class="surtitre">{t.sur}</p>
        <h1><span class="carre"></span>{t.titre}</h1>
        <p class="devise">{t.texte}</p>
      </div>
      <dl class="chiffres">
        <div><dt>{t.institutions}</dt><dd>{INSTITUTIONS.length}</dd></div>
        <div><dt>{t.ouvertes}</dt><dd>{ouvertes}</dd></div>
      </dl>
    </header>

    <div class="cartes">
      {#each INSTITUTIONS as i (i.id)}
        {@const ouverte = libre && i.vers !== undefined}
        {#snippet contenu()}
          <span class="image">{#if i.image}<img src={i.image} alt="" />{/if}</span>
          {#if !ouverte}<span class="etiquettes"><span class="pastille">{t.bientot}</span></span>{/if}
          <span class="bas">
            <span class="nom">{s[i.id].nom}</span>
            <span class="desc">{s[i.id].desc}</span>
            {#if ouverte}
              <span class="entrer">{t.entrer} <Icone trace={SIGNES.droite} taille={12} /></span>
            {:else}
              <span class="entrer ferme">{t.bientot_long}</span>
            {/if}
          </span>
        {/snippet}
        <div class="tenue">
          {#if ouverte}
            <Lien vers={i.vers!} classe="institution">{@render contenu()}</Lien>
          {:else}
            <div class="institution fermee">{@render contenu()}</div>
          {/if}
        </div>
      {/each}
    </div>
    <p class="note">{t.institutions_sous}</p>
  </div>
{/if}

<style>
  /* Le même dessin que la rue d'une Métropole (Quartiers.svelte), en or. */
  .ville {
    position: relative;
    isolation: isolate;
    min-height: 100%;
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding: 22px calc(var(--place-visio, 286px) + 20px) 22px 80px;
    color: #e8f3ff;
  }
  .decor,
  .voile {
    position: absolute;
    inset: 0;
    z-index: -1;
    width: 100%;
    height: 100%;
  }
  .decor {
    object-fit: cover;
    object-position: center top;
  }
  .voile {
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.78), rgba(2, 6, 14, 0.2) 55%, rgba(2, 6, 14, 0.35)),
      linear-gradient(0deg, rgba(2, 6, 14, 0.95), rgba(2, 6, 14, 0.4) 50%, rgba(2, 6, 14, 0.15));
  }
  .tete {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px 32px;
    min-height: 220px;
  }
  .surtitre {
    margin: 0 0 10px;
    font: 600 11px var(--titre);
    letter-spacing: 3px;
    color: var(--q);
    text-transform: uppercase;
  }
  h1 {
    display: flex;
    align-items: center;
    gap: 16px;
    margin: 0;
    font-size: clamp(38px, 5.4vw, 86px);
    line-height: 1;
    letter-spacing: clamp(4px, 0.7vw, 10px);
    color: #fff6e0;
    text-transform: uppercase;
    text-shadow: 0 2px 18px rgba(0, 0, 0, 0.6);
  }
  .carre {
    flex: none;
    width: 0.24em;
    height: 0.24em;
    background: var(--q);
  }
  .devise {
    max-width: 58ch;
    margin: 10px 0 0;
    font-size: 15px;
    color: #e3d8bf;
  }
  .chiffres {
    display: flex;
    margin: 0;
  }
  .chiffres div {
    padding: 0 18px;
    border-left: 1px solid rgba(255, 207, 122, 0.3);
  }
  .chiffres dt {
    font: 600 10px var(--titre);
    letter-spacing: 2px;
    color: #c9b48a;
    text-transform: uppercase;
  }
  .chiffres dd {
    margin: 6px 0 0;
    font: 26px var(--mono);
    color: #fff6e0;
  }

  .cartes {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 18px;
  }
  .tenue {
    display: flex;
    container-type: inline-size;
  }
  .tenue :global(.institution) {
    position: relative;
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 250px;
    border: 1px solid color-mix(in srgb, var(--q) 40%, rgba(120, 190, 255, 0.18));
    border-top: 3px solid var(--q);
    background: rgba(6, 12, 24, 0.92);
    color: #e8f3ff;
    text-decoration: none;
    transition: border-color 0.15s ease;
  }
  .tenue :global(a.institution:hover) {
    border-color: var(--q);
  }
  .tenue :global(.institution.fermee) {
    border-top-color: rgba(201, 180, 138, 0.5);
  }
  .image {
    position: relative;
    flex: 1;
    min-height: 150px;
    overflow: hidden;
    background: #050a14;
  }
  .image img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  :global(.institution.fermee) .image img {
    filter: grayscale(0.7) brightness(0.6);
  }
  .image::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(0deg, rgba(6, 12, 24, 0.95), transparent 50%);
  }
  .etiquettes {
    position: absolute;
    z-index: 1;
    top: 16px;
    left: 16px;
  }
  .pastille {
    display: inline-flex;
    padding: 5px 10px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    background: rgba(2, 6, 14, 0.85);
    font-size: 13px;
    color: #c9dbef;
  }
  .bas {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: -56px;
    padding: 0 22px 20px;
  }
  .nom {
    font: 700 clamp(18px, 6.5cqi, 28px) var(--titre);
    letter-spacing: 2px;
    color: #fff6e0;
    text-transform: uppercase;
  }
  .desc {
    padding-bottom: 14px;
    border-bottom: 1px solid rgba(255, 207, 122, 0.18);
    font-size: 15px;
    color: #c9dbef;
  }
  .entrer {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
    font: 700 12px var(--titre);
    letter-spacing: 2.5px;
    color: var(--q);
    text-transform: uppercase;
  }
  .entrer.ferme {
    font: 13px var(--corps);
    letter-spacing: 0;
    color: #7d95b8;
    text-transform: none;
  }
  .note {
    margin: 0;
    font-size: 13px;
    color: #c9b48a;
  }

  .service {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .bandeau-service {
    position: sticky;
    top: 0;
    z-index: 4;
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 8px 18px;
    border-bottom: 2px solid #ffcf7a;
    background: rgba(2, 6, 14, 0.96);
  }
  .bandeau-service :global(.retour) {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: 600 13px var(--titre);
    letter-spacing: 0.1em;
    color: #ffcf7a;
    text-decoration: none;
    text-transform: uppercase;
  }
  .nom-service {
    flex: 1;
    font: 700 14px var(--titre);
    letter-spacing: 0.12em;
    color: #fff6e0;
    text-transform: uppercase;
  }
  .solde {
    font: 13px var(--mono);
    color: #e8f3ff;
  }

  @media (max-width: 1280px) {
    .cartes {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  :global(.etroit) .ville {
    padding: 14px 12px 20px;
  }
  :global(.etroit) .tete {
    min-height: 0;
  }
  :global(.etroit) .cartes {
    grid-template-columns: 1fr;
  }
</style>
