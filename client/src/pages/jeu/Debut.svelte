<script lang="ts">
  // Le contenu d'un bâtiment pendant la prise en main (D529) : seulement ce que l'IA a déjà
  // remis en route, et le geste attendu. Les réglages complets reviennent à la fin du chapitre.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { couleurEtat } from '../../lib/batiments';
  import { mw, nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { COMBUSTIBLES, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { TUTO, visio } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Combustible } from '../../types/Combustible';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import Cases from './Cases.svelte';
  import Inventaire from './Inventaire.svelte';
  import Maintenance from './Maintenance.svelte';

  let { vue, batiment, compact = false }: { vue: VueBase; batiment: IdBatiment; compact?: boolean } = $props();

  const t = textes.jeu.tutoriel;
  const etape = $derived(vue.etat.tutoriel);
  /** On ne fait clignoter un bouton qu'une fois que l'IA a fini de parler. */
  const libre = $derived(visio.file.length === 0);
  const stock = $derived(
    (Object.entries(vue.etat.centrale.stock) as [Combustible, number][]).filter(([, kg]) => kg > 0.05),
  );
  const allumee = $derived(etape > TUTO.ALLUMER_CENTRALE);
  /** L'état du bâtiment : il s'affiche dès que l'IA a fait son premier constat. */
  const etatPct = $derived(vue.batiments.find((b) => b.id === batiment)?.etat_pct ?? 0);
  const quais = $derived(jeu.catalogue!.metropole.regles.quais_base + (vue.etat.batiments.quai?.niveau ?? 0));
  const chargeMax = $derived(jeu.catalogue!.centrale.charge_max_pct);
  const charge = $derived(vue.etat.centrale.charge_pct);
  function regler(pct: number) {
    void agir(
      { type: 'regler_puissance', mode: 'manuel', charge_pct: pct },
      remplir(t.charge.reglee, { pct }),
    );
  }
</script>

<div class="debut">
  {#if etape >= TUTO.ACTIVER_QUAI}
    <p class="dommages" style:color={couleurEtat(etatPct)}>
      <span class="fil"><span style:width="{Math.min(100, etatPct)}%" style:background={couleurEtat(etatPct)}></span></span>
      {remplir(t.dommages, { pct: nombre(etatPct) })}
    </p>
  {/if}
  {#if batiment === 'commandement'}
    {#if etape === TUTO.TRANSFERER_IA}
      <p class="etat"><span class="point"></span>{t.hexatag.inserer}</p>
      <button
        class="objet"
        class:clignote={libre && !estSelection({ genre: 'objet', objet: 'hexatag' })}
        class:choisie={estSelection({ genre: 'objet', objet: 'hexatag' })}
        onclick={() => basculer({ genre: 'objet', objet: 'hexatag' })}
      >
        <Icone trace={SIGNES.hexagone} couleur="#43d1ff" taille={46} />
        <span>{t.hexatag.nom}</span>
      </button>
    {:else}
      <p class="etat" class:ok={allumee}>
        <span class="point"></span>{allumee ? t.commandement.allume : t.commandement.eteint}
      </p>
      <p class="note">{t.commandement.ia}</p>
      {#if etape >= TUTO.AFFECTER_MAINTENANCE}<Maintenance {vue} />{/if}
    {/if}
  {:else if batiment === 'centrale'}
    <p class="etat" class:ok={allumee}>
      <span class="point"></span>
      {allumee ? t.centrale.marche : t.centrale.arret}
      {#if allumee}<b>{remplir(t.centrale.produit, { mw: mw(vue.bilan.centrale.net_mw) })}</b>{/if}
    </p>
    <section class="zone">
      <h3>{t.centrale.stockage}</h3>
      <div class="tuiles">
        {#each stock as [combustible, kg] (combustible)}
          <div class="tuile">
            {#if photoObjet(combustible)}
              <img src={photoObjet(combustible)} alt="" />
            {:else}
              <Icone trace={COMBUSTIBLES[combustible].trace} couleur={COMBUSTIBLES[combustible].couleur} taille={38} />
            {/if}
            <span class="combien">{poids(kg)}</span>
            <span class="nom">{nomObjet(combustible)}</span>
          </div>
        {/each}
      </div>
    </section>
    {#if etape === TUTO.ALLUMER_CENTRALE}
      <button
        class="btn plein gros"
        class:clignote={libre}
        disabled={jeu.occupe}
        onclick={() => void agir({ type: 'allumer_centrale' }, t.centrale.allumee)}
      >
        {t.centrale.allumer}
      </button>
    {:else if etape >= TUTO.REGLER_CHARGE}
      <section class="zone">
        <h3>{t.charge.titre}</h3>
        <div class="charge">
          <button
            class="btn"
            aria-label={t.charge.moins}
            disabled={jeu.occupe || charge <= 50}
            onclick={() => regler(charge - 10)}
          >
            <Icone trace={SIGNES.moins} taille={16} />
          </button>
          <b>{remplir(t.charge.valeur, { pct: charge })}</b>
          <button
            class="btn"
            class:clignote={libre && etape === TUTO.REGLER_CHARGE}
            aria-label={t.charge.plus}
            disabled={jeu.occupe || charge + 10 > chargeMax}
            onclick={() => regler(charge + 10)}
          >
            <Icone trace={SIGNES.plus} taille={16} />
          </button>
        </div>
        <p class="note">{t.charge.note}</p>
      </section>
    {:else if allumee}
      <p class="note">{t.centrale.note}</p>
    {/if}
  {:else if batiment === 'entrepot'}
    <Inventaire {vue} {batiment} grand />
  {:else if batiment === 'quai' || batiment === 'spatioport'}
    {@const textesBatiment = batiment === 'quai' ? t.quai : t.spatioport}
    {@const aActiver = etape === (batiment === 'quai' ? TUTO.ACTIVER_QUAI : TUTO.ACTIVER_SPATIOPORT)}
    {#if aActiver}
      <p class="etat"><span class="point"></span>{textesBatiment.arret}</p>
      <button
        class="btn plein gros"
        class:clignote={libre}
        disabled={jeu.occupe}
        onclick={() => void agir({ type: 'relancer', batiment }, textesBatiment.active)}
      >
        {textesBatiment.activer}
      </button>
    {:else}
      <p class="etat ok">
        <span class="point"></span>{remplir(textesBatiment.marche, { n: quais })}
      </p>
    {/if}
  {:else if batiment === 'foreuse'}
    {#if etape === TUTO.RELANCER_FOREUSE}
      <p class="etat"><span class="point"></span>{t.foreuse.arret}</p>
      <button
        class="btn plein gros"
        class:clignote={libre}
        disabled={jeu.occupe}
        onclick={() => void agir({ type: 'relancer', batiment: 'foreuse' }, t.foreuse.relancee)}
      >
        {t.foreuse.relancer}
      </button>
    {:else}
      {#if vue.etat.foreuse.robots.length === 0}
        <p class="etat"><span class="point"></span>{t.foreuse.sans_robot}</p>
      {/if}
      <Cases {vue} {batiment} />
      {#if compact && etape >= TUTO.POSER_ROBOTS}
        <Inventaire {vue} {batiment} />
      {/if}
    {/if}
  {/if}
</div>

<style>
  .debut {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 14px;
  }
  .debut > :global(*) {
    max-width: 100%;
  }
  .debut > :global(section),
  .zone {
    align-self: stretch;
  }
  .etat {
    display: flex;
    align-items: center;
    gap: 9px;
    color: #ffb547;
    font-size: 14px;
  }
  .etat.ok {
    color: #5fe0a0;
  }
  .etat b {
    margin-left: 6px;
    font: 700 14px var(--mono);
    color: #e8f3ff;
  }
  .point {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: currentColor;
  }
  .zone {
    padding: 12px;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .zone h3 {
    margin-bottom: 10px;
    font-size: 12px;
    letter-spacing: 3px;
    color: #8fb0d3;
  }
  .tuiles {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .tuile,
  .objet {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
    width: 92px;
    height: 92px;
    padding: 6px;
    overflow: hidden;
    background: rgba(2, 6, 14, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.22);
    color: #e8f3ff;
    font: 11px var(--corps);
  }
  .objet {
    justify-content: center;
    cursor: pointer;
  }
  .objet.choisie {
    border-color: #43d1ff;
    box-shadow: 0 0 16px rgba(67, 209, 255, 0.4);
  }
  .tuile img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.75;
  }
  .combien {
    position: absolute;
    top: 4px;
    right: 5px;
    padding: 0 4px;
    background: rgba(2, 6, 14, 0.8);
    font: 700 11px var(--mono);
  }
  .nom {
    position: relative;
    padding: 0 4px;
    background: rgba(2, 6, 14, 0.8);
  }
  .dommages {
    align-self: stretch;
    display: flex;
    align-items: center;
    gap: 10px;
    font: 700 12px var(--mono);
  }
  .fil {
    flex: 1;
    max-width: 320px;
    height: 4px;
    background: rgba(120, 190, 255, 0.14);
  }
  .fil span {
    display: block;
    height: 100%;
  }
  .charge {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 10px;
  }
  .charge b {
    min-width: 70px;
    text-align: center;
    font: 700 20px var(--mono);
    color: #e8f3ff;
  }
  .gros {
    min-width: 180px;
    min-height: 44px;
    font-size: 15px;
  }
</style>
