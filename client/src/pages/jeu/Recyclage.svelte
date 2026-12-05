<script lang="ts">
  // Le Recycleur (D552) : il broie d'abord les scories qu'on lui a données (son stockage), puis, en
  // automatique, celles de l'Entrepôt. Il en récupère un peu de ferraille ; le reste part en poussière.
  import { agir, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { nombre, poids, pourcent } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.recyclage;
  const regles = jeu.catalogue!.production.recycleur;

  const etape = $derived(vue.etat.tutoriel);
  const auto = $derived(vue.etat.recycleur?.auto ?? true);
  const dedans = $derived(enStock(regles.charge));
  const entrepot = $derived(enStock(regles.objet));
  const machine = $derived(vue.bilan.machines.recycleur);
  const poussiere = $derived(Math.max(0, 1 - regles.sortie.reduce((s, p) => s + p.part, 0)));
  /** Pendant la prise en main, l'automatique ne se règle qu'au moment voulu, et seulement pour l'allumer. */
  const reglable = $derived(etape >= TUTO.LIBRE || (etape === TUTO.RECYCLAGE_AUTO && !auto));

  function basculer() {
    void agir({ type: 'recyclage_auto', actif: !auto }, auto ? t.manuel_fait : t.auto_fait);
  }
</script>

{#snippet objet(id: string, detail: string)}
  {@const dessin = dessinObjet(id, 'ressource')}
  <span class="objet">
    {#if photoObjet(id)}<img src={photoObjet(id)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={28} />{/if}
    <b>{nomObjet(id)}</b>
    <span>{detail}</span>
  </span>
{/snippet}

<section class="recyclage">
  <p class="tete">
    <span class="titre">{t.titre}</span>
    <span class="note">{t.aide}</span>
  </p>

  <div class="flux">
    {@render objet(regles.objet, `${t.dedans} · ${poids(dedans)}`)}
    <Icone trace={SIGNES.fleche} taille={20} />
    {#each regles.sortie as sortie (sortie.objet)}
      {@render objet(sortie.objet, pourcent(sortie.part * 100))}
    {/each}
    <span class="pertes">{t.poussiere} · {pourcent(poussiere * 100)}</span>
  </div>

  <dl class="chiffres">
    <dt>{t.entrepot}</dt>
    <dd>{poids(entrepot)}</dd>
    {#if machine}
      <dt>{t.rythme}</dt>
      <dd>{nombre(machine.debit_h)} / {nombre(machine.capacite_h)} kg/h</dd>
    {/if}
  </dl>
  {#if dedans < 1 && !(auto && entrepot >= 1)}
    <p class="note">{auto ? t.rien_auto : reglable ? t.rien : t.rien_main}</p>
  {/if}

  <button
    class="auto"
    class:clignote={etape === TUTO.RECYCLAGE_AUTO && pret() && !auto}
    aria-pressed={auto}
    disabled={jeu.occupe || !reglable}
    onclick={basculer}
  >
    <span class="interrupteur"><span></span></span>
    <span class="texte">
      <b>{t.auto}</b>
      <small>{auto ? t.auto_oui : t.auto_non}</small>
    </span>
  </button>
</section>

<style>
  .recyclage {
    align-self: stretch;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .tete {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 4px 12px;
  }
  .titre {
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .note {
    font-size: 13px;
    color: #8fb0d3;
  }
  .flux {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 10px;
    color: #6f88ad;
  }
  .objet {
    display: grid;
    grid-template-columns: var(--vignette) auto;
    grid-template-rows: auto auto;
    column-gap: 8px;
    align-items: center;
    padding: 4px 10px 4px 4px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(2, 6, 14, 0.6);
  }
  .objet > :global(:first-child) {
    grid-row: span 2;
    width: var(--vignette);
    height: var(--vignette);
    object-fit: cover;
    place-self: center;
  }
  .objet b {
    font-size: 13px;
    color: #e8f3ff;
  }
  .objet span {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .pertes {
    font: 12px var(--mono);
    color: #8fa3bf;
  }
  .chiffres {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 4px 14px;
    font-size: 13px;
  }
  .chiffres dt {
    color: #8fb0d3;
  }
  .chiffres dd {
    margin: 0;
    font-family: var(--mono);
    color: #e8f3ff;
  }
  .auto {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(2, 6, 14, 0.6);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .auto:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .auto.clignote {
    opacity: 1;
  }
  .interrupteur {
    flex: none;
    position: relative;
    width: 38px;
    height: 20px;
    border: 1px solid rgba(120, 190, 255, 0.4);
    background: rgba(120, 190, 255, 0.08);
  }
  .interrupteur span {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    background: #6f88ad;
    transition: left 0.15s;
  }
  .auto[aria-pressed='true'] .interrupteur {
    border-color: #5fe0a0;
    background: rgba(95, 224, 160, 0.15);
  }
  .auto[aria-pressed='true'] .interrupteur span {
    left: 20px;
    background: #5fe0a0;
  }
  .texte {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .texte b {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .texte small {
    font-size: 12px;
    color: #8fb0d3;
  }
</style>
