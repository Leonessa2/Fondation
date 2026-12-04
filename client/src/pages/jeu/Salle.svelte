<script lang="ts">
  // La Salle des machines de la Centrale : les lignes pompe → chaudière → turbine. Ses « Réglages
  // généraux » ouvrent la puissance dans le visiophone (D538). Pendant la prise en main, c'est la
  // seule partie de la Centrale que l'IA montre, et seul ce bouton répond.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { performance } from '../../lib/batiments';
  import { nombre, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_GENERATION, SIGNES } from '../../lib/icones';
  import { PHOTOS_PIECES } from '../../lib/images';
  import { basculer, estSelection, ui } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { CalculLigne } from '../../types/CalculLigne';
  import type { Piece } from '../../types/Piece';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.centrale;
  const generations = textes.jeu.generations;
  const regles = jeu.catalogue!.centrale;
  const ORDRE_PIECES: Piece[] = ['pompe', 'chaudiere', 'turbine'];

  const centrale = $derived(vue.etat.centrale);
  const bilan = $derived(vue.bilan);
  const debut = $derived(vue.etat.tutoriel < TUTO.LIBRE);

  function capacite(piece: Piece, generation: number): string {
    const g = regles.generation[generation];
    if (!g) return '';
    if (piece === 'pompe') return `${nombre(g.pompe_m3h)} m³/h`;
    if (piece === 'chaudiere') return `${nombre(g.chaudiere_th)} t/h`;
    return `${nombre(g.turbine_th)} t/h`;
  }

  function etatLigne(calcul: CalculLigne | undefined): { puce: string; ton: 'ok' | 'wa' | 'ba'; detail: string } {
    if (calcul && calcul.besoin_combustible && calcul.combustible === null) {
      return { puce: t.sans_combustible, ton: 'ba', detail: t.sans_combustible_aide };
    }
    if (!calcul || calcul.vapeur_th <= 0) return { puce: t.a_l_arret, ton: 'wa', detail: t.ligne_incomplete };
    let detail = remplir(t.vapeur, { n: nombre(calcul.vapeur_th, 1) });
    if (calcul.combustible !== null) {
      detail += ` · ${remplir(t.brule, { kg: nombre(calcul.combustible_kg_h), nom: nomObjet(calcul.combustible) })}`;
    }
    return { puce: t.en_marche, ton: 'ok', detail };
  }

  function rabattre(ligne: number) {
    ui.lignesRabattues = ui.lignesRabattues.includes(ligne)
      ? ui.lignesRabattues.filter((autre) => autre !== ligne)
      : [...ui.lignesRabattues, ligne];
  }
</script>

<section class="panel salle">
  <div class="ph">
    <h3>{t.salle}</h3>
    <button
      class="btn sm ghost"
      class:clignote={vue.etat.tutoriel === TUTO.REGLER_CHARGE && pret() && !estSelection({ genre: 'puissance' })}
      aria-pressed={estSelection({ genre: 'puissance' })}
      onclick={() => basculer({ genre: 'puissance' })}
    >
      {t.reglages_generaux}
    </button>
  </div>
  <div class="pb">
    <p class="note">{t.ligne_aide}</p>
    {#each centrale.lignes as ligne, i (i)}
      {@const calcul = bilan.centrale.lignes[i]}
      {@const etat = etatLigne(calcul)}
      {@const perf = performance(jeu.catalogue!, ligne)}
      {@const ouverte = !ui.lignesRabattues.includes(i)}
      {@const attente = ligne.fin_installation - vue.maintenant}
      <article class="ligne">
        <header class="lh2">
          <h4>
            <button class="rabat" aria-expanded={ouverte} onclick={() => rabattre(i)}>
              <Icone trace={ouverte ? SIGNES.haut : SIGNES.bas} taille={14} />
              {remplir(t.ligne, { n: i + 1 })}
            </button>
          </h4>
          <span class="puce {etat.ton}">{etat.puce}</span>
          <span class="mwl">{nombre((calcul?.mw ?? 0) - (calcul?.pompe_mw ?? 0), 1)}<small> MW</small></span>
        </header>
        <p class="lsub">
          {#if perf}
            <span class={perf.freins.length > 0 ? 'wa' : 'ok'}>
              {remplir(t.performance, { pct: nombre(perf.pct) })}{#if perf.freins.length > 0}, {remplir(t.bridee, {
                  noms: perf.freins.map((piece) => nomObjet(piece)).join(' + '),
                })}{/if}
            </span> ·
          {/if}
          {etat.detail}
        </p>
        {#if attente > 0}
          <p class="verrou">
            <Icone trace={SIGNES.cadenas} taille={14} />
            {remplir(t.installation, { rebours: rebours(attente) })}
          </p>
        {/if}
        {#if ouverte}
        <div class="cards">
          {#each ORDRE_PIECES as piece (piece)}
            {@const generation = ligne[piece]}
            <button
              class="card"
              class:vide={generation === null}
              class:choisie={estSelection({ genre: 'piece', ligne: i, piece })}
              disabled={debut}
                onclick={() => basculer({ genre: 'piece', ligne: i, piece })}
            >
              <img src={PHOTOS_PIECES[piece]} alt="" />
              <span class="type">{nomObjet(piece)}</span>
              {#if generation === null}
                <span class="gen">{t.case_vide}</span>
                <span class="cap">{t.poser_ici}</span>
              {:else}
                <span class="gen" style:color={COULEURS_GENERATION[generation]}>{generations[generation]}</span>
                <span class="cap">{capacite(piece, generation)}</span>
                {#if perf?.freins.includes(piece)}<span class="frein">{t.freine}</span>{/if}
              {/if}
            </button>
          {/each}
        </div>
        <button
          class="btn sm ghost"
          aria-pressed={estSelection({ genre: 'combustibles', ligne: i })}
          disabled={debut}
            onclick={() => basculer({ genre: 'combustibles', ligne: i })}
        >
          {ligne.priorites === null ? t.reglages_suivis : t.reglages_ligne}
        </button>
        {/if}
      </article>
    {/each}
    {#if vue.centrale.prochaine_ligne_niveau !== undefined}
      <p class="ligne-fermee">
        <Icone trace={SIGNES.cadenas} taille={16} />
        {remplir(t.prochaine_ligne, { n: centrale.lignes.length + 1, niveau: vue.centrale.prochaine_ligne_niveau })}
      </p>
    {/if}
  </div>
</section>

<style>
  .salle {
    container-type: inline-size;
  }
  small {
    font-size: 0.6em;
    color: #8fb0d3;
  }
  .ligne {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .ligne > .btn {
    align-self: flex-start;
  }
  .ph > .btn {
    margin-left: auto;
  }
  .btn[aria-pressed='true'] {
    border-color: #43d1ff;
    color: #e8f3ff;
  }
  /* Toute la largeur de l'en-tête rabat la ligne. */
  .rabat {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    cursor: pointer;
  }
  .rabat::after {
    content: '';
    position: absolute;
    inset: 0;
  }
  .lh2 {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
  }
  h4 {
    font-size: 13px;
    letter-spacing: 3px;
  }
  .puce {
    padding: 1px 7px;
    border: 1px solid currentColor;
    font: 700 10px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .mwl {
    margin-left: auto;
    font: 20px/1 var(--mono);
    color: #e8f3ff;
  }
  .lsub {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .card {
    position: relative;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: auto auto auto 1fr;
    column-gap: 10px;
    align-items: start;
    min-height: 76px;
    padding: 6px 10px 6px 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .card:hover,
  .card.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .card img {
    grid-row: 1 / -1;
    width: clamp(64px, 11cqw, 104px);
    aspect-ratio: 1;
    object-fit: cover;
  }
  .card.vide {
    border-style: dashed;
  }
  .card.vide img {
    filter: grayscale(1) brightness(0.4);
  }
  .type {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .gen {
    font-size: 13px;
  }
  .cap {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .card.vide .gen,
  .card.vide .cap {
    color: #8fb0d3;
  }
  .frein {
    align-self: end;
    font: 700 9.5px var(--titre);
    letter-spacing: 1.5px;
    color: #ffcf7a;
    text-transform: uppercase;
  }
  .ligne-fermee {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border: 1px dashed rgba(120, 190, 255, 0.22);
    font-size: 12px;
    color: #6f88ad;
  }
  .card:disabled {
    cursor: default;
    border-color: rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
  }
  .verrou {
    display: flex;
    align-items: center;
    gap: 7px;
    font: 12px var(--mono);
    color: #ffcf7a;
  }
  @container (max-width: 520px) {
    .card {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto;
      align-content: start;
      justify-items: center;
      padding: 6px 4px 8px;
      text-align: center;
    }
    .card img {
      grid-row: auto;
      width: 100%;
      max-width: 96px;
      margin-bottom: 4px;
    }
  }
</style>
