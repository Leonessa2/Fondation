<script lang="ts">
  // Le contenu d'un bâtiment pendant la prise en main (D529 à D531) : seulement ce que l'IA a
  // déjà remis en route. Le bouton de remise en route, lui, est dans la bannière (ActionDebut).
  import { agir, jeu } from '../../lib/base.svelte';
  import { mw, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { basculer, estSelection, ui } from '../../lib/interface.svelte';
  import { pret, remplissageForeuse, TUTO } from '../../lib/visio.svelte';
  import { placesCargos, quaisOuverts } from '../../lib/quais';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import Cases from './Cases.svelte';
  import Chargement from './Chargement.svelte';
  import JaugeStockage from './circuit/JaugeStockage.svelte';
  import Stockage from './Stockage.svelte';
  import VisForage from './VisForage.svelte';
  import Defense from './Defense.svelte';
  import Hangar from './Hangar.svelte';
  import ContenuEntrepot from './ContenuEntrepot.svelte';
  import Inventaire from './Inventaire.svelte';
  import Maintenance from './Maintenance.svelte';
  import Operateurs from './Operateurs.svelte';
  import Raffinage from './Raffinage.svelte';
  import Salle from './Salle.svelte';
  import Programme from './Programme.svelte';

  let { vue, batiment, compact = false }: { vue: VueBase; batiment: IdBatiment; compact?: boolean } = $props();

  const t = textes.jeu.tutoriel;
  const etape = $derived(vue.etat.tutoriel);
  const allumee = $derived(etape > TUTO.ALLUMER_CENTRALE);
  const quais = $derived(quaisOuverts(vue.etat.batiments.quai?.niveau ?? 0));

  // Le stockage de la Foreuse se remplit sous les yeux du joueur, jusqu'à l'alerte de l'IA (D539).
  let part = $state(0);
  const plein = $derived(etape === TUTO.VIDER_FOREUSE && pret());
  $effect(() => {
    const suivre = () => (part = remplissageForeuse(etape));
    suivre();
    if (etape !== TUTO.VIDER_FOREUSE || plein) return;
    const minuterie = setInterval(suivre, 250);
    return () => clearInterval(minuterie);
  });
  const stockForeuse = $derived(Math.floor(vue.etat.foreuse.stock * part));
  const capacite = jeu.catalogue!.depart.arrivee.revente_minerai;
</script>

<div class="debut">
  {#if batiment === 'commandement'}
    {#if etape === TUTO.TRANSFERER_IA}
      <p class="etat"><span class="point"></span>{ui.etroit ? t.hexatag.inserer_tel : t.hexatag.inserer}</p>
      <button
        class="objet"
        class:clignote={pret() && !estSelection({ genre: 'objet', objet: 'hexatag' })}
        class:choisie={estSelection({ genre: 'objet', objet: 'hexatag' })}
        onclick={() => basculer({ genre: 'objet', objet: 'hexatag' })}
      >
        <Icone trace={SIGNES.hexagone} couleur="#43d1ff" taille={46} />
        <span>{t.hexatag.nom}</span>
      </button>
    {:else if etape <= TUTO.ALLUMER_CENTRALE}
      <p class="etat"><span class="point"></span>{t.commandement.eteint_long}</p>
      <p class="note">{t.commandement.ia}</p>
    {:else if etape === TUTO.REBRANCHER_COMMANDEMENT}
      <p class="etat"><span class="point"></span>{t.commandement.debranche}</p>
    {:else}
      <p class="etat ok"><span class="point"></span>{t.commandement.allume}</p>
      <!-- D881 : les deux emplacements du Commandement, modules et opérateurs, comme en jeu libre. -->
      <Operateurs {vue} />
    {/if}
  {:else if batiment === 'chantier'}
    <!-- L'équipe de maintenance travaille au Chantier (D572). -->
    <Maintenance {vue} />
    {#if compact}<Inventaire {vue} {batiment} />{/if}
  {:else if batiment === 'centrale'}
    <!-- « À l'arrêt » / « En marche » est déjà sous le nom (D869) : ici, seulement ce qu'elle produit. -->
    {#if allumee}
      <!-- D877 : d'où vient le courant, quand la Capitale en offre une part (sinon on lit 40 MW pour 20 produits). -->
      <p class="etat ok"><span class="point"></span>{vue.bilan.reseau_mw > 0
          ? remplir(t.centrale.produit_offert, {
              mw: mw(vue.bilan.centrale.net_mw + vue.bilan.reseau_mw),
              centrale: mw(vue.bilan.centrale.net_mw),
              reseau: mw(vue.bilan.reseau_mw),
            })
          : remplir(t.centrale.produit, { mw: mw(vue.bilan.centrale.net_mw + vue.bilan.reseau_mw) })}</p>
    {/if}
    {#if etape >= TUTO.REGLER_CHARGE}
      <!-- Le joueur découvre la Salle des machines : ses réglages généraux s'ouvrent dans le visiophone (D538). -->
      <Salle {vue} />
    {/if}
    <!-- D877 : le programme d'aide (électricité et eau offertes) remplace la simple note. -->
    {#if allumee}<Programme {vue} />{/if}
  {:else if batiment === 'entrepot'}
    <ContenuEntrepot {vue} />
  {:else if batiment === 'quai' || batiment === 'spatioport'}
    {@const textesBatiment = batiment === 'quai' ? t.quai : t.spatioport}
    <!-- Éteint : l'en-tête le dit déjà (D869). -->
    {#if etape > (batiment === 'quai' ? TUTO.ACTIVER_QUAI : TUTO.ACTIVER_SPATIOPORT)}
      <p class="etat ok"><span class="point"></span>{remplir(textesBatiment.marche, { q: quais, n: placesCargos(vue) })}</p>
      {#if batiment === 'spatioport'}<Hangar {vue} />{/if}
      {#if batiment === 'quai' && etape >= TUTO.CHARGER_PIECES}<Chargement {vue} />{/if}
    {/if}
  {:else if batiment === 'perimetre'}
    {#if etape > TUTO.RELANCER_PERIMETRE}
      <Defense {vue} />
      {#if compact}<Inventaire {vue} {batiment} />{/if}
    {/if}
  {:else if batiment === 'raffinerie'}
    <Raffinage {vue} />
    {#if compact}<Inventaire {vue} {batiment} />{/if}
  {:else if batiment === 'foreuse'}
    <!-- À l'arrêt : l'en-tête le dit déjà (D869). -->
    {#if etape > TUTO.RELANCER_FOREUSE}
      <!-- Les emplacements de la Foreuse : on y voit les places libres et les robots en place (D533). -->
      <VisForage {vue} />
      {#if etape <= TUTO.RETIRER_ROBOTS || vue.etat.foreuse.robots.length > 0}<Cases {vue} {batiment} />{/if}
      <!-- D1571 : ce stockage-là ne sert qu'à apprendre à le vider ; après, le minerai va droit à l'Entrepôt et un « 0 kg / 200 kg »
           figé laissait croire la mine en panne. -->
      {#if etape > TUTO.VIDER_FOREUSE}
        <p class="note">{t.foreuse.droit_entrepot}</p>
      {:else if etape >= TUTO.POSER_ROBOTS}
        <section class="zone">
          <h3>{t.foreuse.stockage}</h3>
          <div class="charge">
            <div class="stock"><JaugeStockage kg={stockForeuse} max={capacite} /></div>
            <button
              class="btn plein"
              class:clignote={plein}
              disabled={jeu.occupe || !plein}
              onclick={() => void agir({ type: 'vider_foreuse' })}
            >
              {t.foreuse.vider}
            </button>
          </div>
          <p class="note">{plein ? t.foreuse.plein : etape === TUTO.VIDER_FOREUSE ? t.foreuse.remplit : t.foreuse.vide}</p>
        </section>
      {/if}
      {#if compact && etape >= TUTO.POSER_ROBOTS}
        <Inventaire {vue} {batiment} />
      {/if}
    {/if}
  {/if}
  <!-- Le stockage de chaque bâtiment (D546), sous ce que l’IA fait faire (D869). La mine a le sien, scripté : il se remplit jusqu'à l'alerte de l'IA. -->
  {#if batiment !== 'entrepot' && batiment !== 'foreuse' && vue.batiments.find((b) => b.id === batiment)?.connecte}
    <Stockage {vue} {batiment} />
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
  .debut > :global(.lignes),
  .debut > :global(.stockage),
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
  .objet {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
    width: var(--item);
    /* D1518 : la case grandit si le texte grandit (12 px au téléphone) : son nom n'est plus coupé en bas. */
    height: auto;
    min-height: var(--item);
    padding: 4px 4px 6px;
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
  .charge {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px;
    margin-bottom: 10px;
  }
  .stock {
    flex: 1 1 260px;
    max-width: 420px;
  }
</style>
