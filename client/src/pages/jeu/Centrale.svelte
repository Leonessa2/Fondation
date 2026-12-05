<script lang="ts">
  // La Centrale (maquette : brique Centrale) : énergie de la base, salle des machines (lignes
  // pompe → chaudière → turbine), outils, combustible et réglage de la puissance.
  // Un clic sur une case ouvre sa fiche (poser, retirer) ; rien ne se règle ici à l'aveugle.
  import { agir, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { couleurEtat } from '../../lib/batiments';
  import { duree, mw, nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, COMBUSTIBLES, OUTIL_VIDE, OUTILS, SIGNES } from '../../lib/icones';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { Bilan } from '../../types/Bilan';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import Salle from './Salle.svelte';

  // `onglet` (D558, PC) : machines, combustible, puissance ou outils ; sinon tout.
  let { vue, compact = false, onglet = null }: { vue: VueBase; compact?: boolean; onglet?: string | null } = $props();
  const voir = (partie: string) => onglet === null || onglet === partie;

  const t = textes.jeu.centrale;
  const regles = jeu.catalogue!.centrale;

  const centrale = $derived(vue.etat.centrale);
  const bilan = $derived(vue.bilan);

  // --- Énergie de la base ----------------------------------------------------------------------

  const net = $derived(bilan.centrale.net_mw);
  const demande = $derived(bilan.demande_mw);
  const deficit = $derived(bilan.alimentation < 0.999);
  const echelle = $derived(Math.max(net, demande, bilan.capacite_mw, 1) * 1.1);

  let qui = $state(false);
  const consommateurs = $derived(
    (Object.entries(bilan.consommation_mw) as [IdBatiment, number][])
      .filter(([, valeur]) => valeur > 0)
      .sort((x, y) => y[1] - x[1]),
  );
  const plusGros = $derived(Math.max(1, ...consommateurs.map(([, valeur]) => valeur)));

  // --- Combustible -----------------------------------------------------------------------------

  const partStock = $derived(
    bilan.capacite_combustible_kg > 0 ? bilan.stock_combustible_kg / bilan.capacite_combustible_kg : 0,
  );

  // --- Puissance -------------------------------------------------------------------------------

  const modeActuel = $derived(centrale.mode);

  function autonomie(b: Bilan): string {
    return b.autonomie_h === undefined ? t.autonomie_infinie : duree(b.autonomie_h * 3600);
  }
  function usure(b: Bilan): string {
    return b.usure_pct_h > 0 ? remplir(t.usure_h, { pct: nombre(b.usure_pct_h, 1) }) : t.aucune_usure;
  }

  const reglageApplique = $derived(
    modeActuel === 'auto' ? t.auto : `${t.manuel} · ${centrale.charge_pct} %`,
  );
</script>

<div class="cjx" class:m={compact}>
  <!-- Énergie de la base -->
  {#if voir('puissance')}
  <section class="panel">
    <div class="ph">
      <h3>{t.energie_base}</h3>
      <span class="suite" class:ba={deficit}>{nombre(net)} / {mw(demande)}</span>
    </div>
    <div class="pb">
      <dl class="nombres">
        <div>
          <dt class="lab">{t.produit}</dt>
          <dd class:ba={deficit}>{nombre(net)}<small> MW</small></dd>
        </div>
        <div>
          <dt class="lab">{t.consomme}</dt>
          <dd>{nombre(demande)}<small> MW</small></dd>
        </div>
        <div>
          <dt class="lab">{t.capacite}</dt>
          <dd>{nombre(bilan.capacite_mw)}<small> MW</small></dd>
        </div>
        <div>
          <dt class="lab">{deficit ? t.manque : t.reserve}</dt>
          <dd class={deficit ? 'ba' : 'ok'}>{nombre(Math.abs(net - demande))}<small> MW</small></dd>
        </div>
      </dl>
      <div class="en-bar" role="img" aria-label={t.jauge}>
        <span class="plein" class:rouge={deficit} style:width="{(net / echelle) * 100}%"></span>
        <span class="zone" style:left="{(bilan.capacite_mw / echelle) * 100}%"></span>
        <span class="repere" style:left="{(demande / echelle) * 100}%"></span>
      </div>
      <p class="legende">
        <span><i class="l-plein"></i>{t.legende_produit}</span>
        <span><i class="l-repere"></i>{t.legende_demande}</span>
        <span><i class="l-zone"></i>{t.legende_capacite}</span>
      </p>
      <button class="lien" aria-expanded={qui} onclick={() => (qui = !qui)}>
        {t.qui_consomme}
        <Icone trace={qui ? SIGNES.haut : SIGNES.bas} taille={14} />
      </button>
      {#if qui}
        <ul class="cons-box">
          {#each consommateurs as [id, valeur] (id)}
            <li>
              <Icone trace={BATIMENTS[id].trace} couleur={BATIMENTS[id].couleur} taille={16} />
              <span class="nom">{textes.jeu.batiments[id].nom}</span>
              <span class="fil"><span style:width="{(valeur / plusGros) * 100}%" style:background="#ffb547"></span></span>
              <span class="mono">{mw(valeur)}</span>
            </li>
          {/each}
          <li class="note">{t.priorite_energie}</li>
        </ul>
      {/if}
    </div>
  </section>
  {/if}

  {#if voir('machines')}<Salle {vue} />{/if}

  <!-- Outils -->
  {#if voir('outils')}
  <section class="panel">
    <div class="ph">
      <h3>{t.outils}</h3>
      <span class="suite">
        {centrale.outils.filter((outil) => outil !== null).length} / {centrale.outils.length}
      </span>
    </div>
    <div class="pb outils">
      {#each centrale.outils as outil, emplacement (emplacement)}
        <button
          class="slot"
          class:vide={outil === null}
          class:choisie={estSelection({ genre: 'outil', emplacement })}
          onclick={() => basculer({ genre: 'outil', emplacement })}
        >
          {#if outil === null}
            <span class="picto"><Icone trace={OUTIL_VIDE} couleur="#5c7a9c" /></span>
            <span class="corps"><span class="nom">{t.outil_vide}</span><span class="desc">{t.outil_vide_aide}</span></span>
          {:else}
            <span class="picto"><Icone trace={OUTILS[outil].trace} couleur={OUTILS[outil].couleur} /></span>
            <span class="corps">
              <span class="nom">{nomObjet(outil)}</span>
              <span class="desc">{textes.jeu.outils[outil]}</span>
            </span>
          {/if}
        </button>
      {/each}
    </div>
  </section>
  {/if}

  <div class="duo" class:seul={onglet !== null}>
    <!-- Combustible -->
    {#if voir('combustible')}
    <section class="panel">
      <div class="ph">
        <h3>{t.combustible}</h3>
        <button
          class="btn sm ghost"
          aria-pressed={estSelection({ genre: 'combustibles', ligne: null })}
          onclick={() => basculer({ genre: 'combustibles', ligne: null })}
        >
          {t.reglages_generaux}
        </button>
      </div>
      <div class="pb">
        <p class="note mono">{poids(bilan.stock_combustible_kg)} / {poids(bilan.capacite_combustible_kg)}</p>
        <div class="jauge" role="img" aria-label={t.stock_jauge}>
          <span style:width="{Math.min(100, partStock * 100)}%" class:trop={partStock > 1 + 1e-6}></span>
        </div>
        <div class="cases">
          {#each centrale.priorites as combustible (combustible)}
            {@const enCentrale = centrale.stock[combustible] ?? 0}
            {@const reserve = enStock(combustible)}
            <button
              class="case"
              class:absent={enCentrale <= 0 && reserve <= 0}
              class:choisie={estSelection({ genre: 'combustible', combustible })}
              onclick={() => basculer({ genre: 'combustible', combustible })}
            >
              <Icone trace={COMBUSTIBLES[combustible].trace} couleur={COMBUSTIBLES[combustible].couleur} taille={24} />
              <span class="nom">{nomObjet(combustible)}</span>
              <span class="kg">{poids(enCentrale)}</span>
              {#if reserve > 0}<span class="reserve">+{poids(reserve)}</span>{/if}
            </button>
          {/each}
        </div>

      </div>
    </section>
    {/if}

    <!-- Puissance -->
    {#if voir('puissance')}
    <section class="panel">
      <div class="ph">
        <h3>{t.puissance}</h3>
        <span class="suite">{t.applique} : {reglageApplique}</span>
      </div>
      <div class="pb">
        <button
          class="btn sm ghost"
          aria-pressed={estSelection({ genre: 'puissance' })}
          onclick={() => basculer({ genre: 'puissance' })}
        >
          {t.regler}
        </button>
        <dl class="kvl">
          <dt>{t.brut}</dt>
          <dd>{mw(bilan.centrale.brut_mw)}</dd>
          <dt>{t.pompes}</dt>
          <dd>−{mw(bilan.centrale.pompes_mw)}</dd>
          <dt>{t.combustible_h}</dt>
          <dd>{nombre(bilan.centrale.combustible_kg_h)} kg/h</dd>
          <dt>{t.autonomie}</dt>
          <dd>{autonomie(bilan)}</dd>
          <dt>{t.usure}</dt>
          <dd class:wa={bilan.usure_pct_h > 0}>{usure(bilan)}</dd>
          <dt>{t.etat}</dt>
          <dd style:color={couleurEtat(bilan.etat_centrale_pct)}>{nombre(bilan.etat_centrale_pct)} %</dd>
        </dl>
        <p class="note">{remplir(t.etat_aide, { n: regles.etat_min_surcadence_pct })}</p>
        {#if vue.centrale.reparation_tx > 0}
          <button
            class="btn warn"
            disabled={jeu.occupe || vue.etat.tx < vue.centrale.reparation_tx}
            onclick={() => void agir({ type: 'reparer_centrale' }, t.repare)}
          >
            {remplir(t.reparer, { tx: nombre(vue.centrale.reparation_tx) })}
          </button>
          <p class="note">{t.reparer_par}</p>
        {/if}
      </div>
    </section>
    {/if}
  </div>
</div>

<style>
  .cjx {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  small {
    font-size: 0.6em;
    color: #8fb0d3;
  }

  /* --- Énergie ------------------------------------------------------------------------------- */
  .nombres {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
    margin: 0;
  }
  .nombres dd {
    margin: 2px 0 0;
    font: 19px/1.1 var(--mono);
    color: #e8f3ff;
  }
  .en-bar {
    position: relative;
    height: 12px;
    background: rgba(120, 190, 255, 0.1);
    overflow: hidden;
  }
  .plein {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    background: #43d1ff;
    transition: width 0.4s;
  }
  .plein.rouge {
    background: #ff6b6b;
  }
  .zone,
  .l-zone {
    background: repeating-linear-gradient(135deg, rgba(255, 181, 71, 0.5) 0 2px, transparent 2px 5px);
  }
  .zone {
    position: absolute;
    top: 0;
    bottom: 0;
    right: 0;
  }
  .repere {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: #fff;
    box-shadow: 0 0 4px #000;
  }
  .legende {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    font-size: 11px;
    color: #8fb0d3;
  }
  .legende span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .legende i {
    display: block;
    width: 12px;
    height: 8px;
  }
  .l-plein {
    background: #43d1ff;
  }
  .legende .l-repere {
    width: 2px;
    height: 10px;
    background: #fff;
  }
  .lien {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 28px;
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cons-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    background: rgba(0, 0, 0, 0.25);
    border: 1px solid rgba(120, 190, 255, 0.1);
  }
  .cons-box li:not(.note) {
    display: grid;
    grid-template-columns: 16px minmax(0, 130px) minmax(30px, 1fr) auto;
    align-items: center;
    gap: 10px;
    font-size: 12px;
  }
  .cons-box .nom {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .cons-box .mono {
    color: #e8f3ff;
  }

  .ph > .btn {
    margin-left: auto;
  }
  .btn[aria-pressed='true'] {
    border-color: #43d1ff;
    color: #e8f3ff;
  }

  /* --- Outils -------------------------------------------------------------------------------- */
  .pb.outils {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 8px;
  }
  .slot {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 56px;
    padding: 4px 10px 4px 4px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
  }
  .slot:hover,
  .slot.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .slot.vide {
    border-style: dashed;
  }
  .slot .picto {
    width: 46px;
    height: 46px;
  }
  .corps {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .corps .nom {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .desc {
    font-size: 11px;
    color: #8fb0d3;
  }

  /* --- Combustible et puissance --------------------------------------------------------------- */
  .duo {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    align-items: start;
  }
  .duo.seul {
    grid-template-columns: minmax(0, 1fr);
  }
  .jauge {
    height: 10px;
    background: rgba(120, 190, 255, 0.1);
    overflow: hidden;
  }
  .jauge span {
    display: block;
    height: 100%;
    background: #ffb547;
    transition: width 0.4s;
  }
  .jauge span.trop {
    background: #ff6b6b;
  }
  .cases {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 6px;
  }
  .case {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    min-height: 84px;
    padding: 8px 2px 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    cursor: pointer;
    min-width: 0;
  }
  .case:hover,
  .case.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .case.absent {
    opacity: 0.5;
  }
  .case .nom {
    max-width: 100%;
    font: 600 10px var(--titre);
    letter-spacing: 0.5px;
    text-transform: uppercase;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .kg {
    font: 12px var(--mono);
    color: #e8f3ff;
  }
  .reserve {
    font: 10px var(--mono);
    color: #5fe0a0;
  }


  /* --- Étroit -------------------------------------------------------------------------------- */
  @container (max-width: 760px) {
    .duo {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container (max-width: 520px) {
    .nombres {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .cons-box li:not(.note) {
      grid-template-columns: 16px minmax(0, 1fr) 50px auto;
    }
  }
</style>
