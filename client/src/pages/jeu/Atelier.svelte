<script lang="ts">
  // Fonderie, Façonneuse, Chantier (D572) : on choisit le plan, puis le nombre voulu. La machine
  // prend ses matières dans son stockage (chargé depuis la barre rapide de l'Entrepôt) et y range ce
  // qu'elle fabrique, jusqu'au nombre commandé. Dessin de la maquette v4 (D589) : un circuit de
  // gauche à droite, ce qui est chargé → le plan → son stockage ; sur un écran étroit, l'un sous
  // l'autre.
  import { agir, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { dansBatiment, LIGUE_WORKER, resteCommande } from '../../lib/batiments';
  import { nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import BoiteStockage from './circuit/BoiteStockage.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import JaugeStockage from './circuit/JaugeStockage.svelte';

  // `entete` : sans lui, la ligne qui l'accueille donne déjà le titre (Chantier, D627).
  let {
    vue,
    batiment,
    entete = true,
  }: { vue: VueBase; batiment: 'fonderie' | 'faconneuse' | 'chantier' | 'assembleuse' | 'constructeur'; entete?: boolean } = $props();

  const t = textes.jeu.atelier;
  const freins: Record<string, string> = textes.jeu.freins;
  const catalogue = jeu.catalogue!;
  const p = catalogue.production;

  type Plan = { id: string; sortie: string; parUnite: number; entrees: { objet: string; quantite: number }[]; module?: string; ligue?: string; moule?: string };
  /** Les plans du bâtiment, tous au même format : ce qu'il faut pour une unité fabriquée. */
  const plans = $derived.by((): Plan[] => {
    if (batiment === 'fonderie') {
      // D1144 : seulement les recettes de la forme choisie (lingot, disque, carré, étoile, moulin).
      return p.fonderie.recette
        .filter((r) => (r.moule ?? 'lingot') === forme)
        .map((r) => ({
          id: r.id,
          sortie: r.sortie,
          parUnite: 1,
          entrees: [{ objet: r.entree, quantite: p.fonderie.minerai_par_lingot }],
          moule: r.moule ?? 'lingot',
        }));
    }
    const liste =
      // D1176 : le Constructeur fait les moules de la Fonderie.
      batiment === 'constructeur'
        ? p.constructeur.recette
        : batiment === 'assembleuse'
          ? p.assembleuse.recette
          : batiment === 'faconneuse'
            ? p.faconneuse.recette
            : p.chantier.recette;
    return liste.map((r) => ({ id: r.id, sortie: r.sortie, parUnite: r.quantite, entrees: r.entrees, module: r.module, ligue: r.ligue }));
  });
  const machine = $derived(vue.etat[batiment] ?? { recette: null });
  /** D1144 (Preda : « la Fonderie doit me donner un moyen de sélectionner le type de forme qu'elle doit produire en
   *  sortie ») : les moules de la Façonneuse à lignes ; le lingot toujours, les autres s'il y a le moule à l'Entrepôt. */
  const MOULES = catalogue.faconneuse_lignes.moule;
  const moulePossede = (m: string) => m === 'lingot' || (vue.etat.entrepot[`moule_${m}`] ?? 0) >= 1;
  let formeVue = $state<string | null>(null);
  const forme = $derived(
    formeVue ?? p.fonderie.recette.find((r) => r.id === vue.etat.fonderie?.recette)?.moule ?? 'lingot',
  );
  const choisi = $derived(plans.find((x) => x.id === machine.recette) ?? null);
  let vise = $state<string | null>(null);
  const plan = $derived(plans.find((x) => x.id === (vise ?? machine.recette)) ?? plans[0] ?? null);
  const modules = $derived(vue.etat.modules?.[batiment as IdBatiment] ?? []);
  // D862 : les munitions, aux Workers seulement.
  const ouvert = (x: Plan) =>
    (!x.module || modules.includes(x.module)) && (!x.ligue || vue.etat.ligue === x.ligue) && (!x.moule || moulePossede(x.moule));

  /** B-ASS (D1432) : beaucoup de recettes : leurs noms en liste, et une seule recette ouverte à côté. */
  const enListe = $derived(plans.length > 8);
  const montres = $derived(enListe ? (plan ? [plan] : []) : plans);
  /** Ce qu’on peut charger ici : les matières de ses plans, chacune une fois ; en liste, celles de la recette ouverte et
   *  celles déjà chargées. */
  const matieres = $derived.by(() => {
    const toutes = [...new Set(plans.flatMap((x) => x.entrees.map((e) => e.objet)))];
    return enListe ? toutes.filter((o) => plan?.entrees.some((e) => e.objet === o) || dansBatiment(vue, batiment, o) > 1e-6) : toutes;
  });

  /** Combien on peut en faire avec ce qui est chargé. */
  function possible(x: Plan): number {
    const parEntree = x.entrees.map((e) => dansBatiment(vue, batiment, e.objet) / e.quantite);
    return Math.floor(Math.min(...parEntree) * x.parUnite + 1e-9);
  }
  let voulu = $state(10);
  const reste = $derived(resteCommande(vue, batiment));
  /** Une commande en cours (une commande finie se lit dans la ligne d'état, sous les onglets). */
  const enCours = $derived(choisi !== null && (!machine.quantite || reste > 1e-9));
  const frein = $derived(vue.bilan.machines[batiment]?.frein ?? null);
  const stockage = $derived(vue.batiments.find((b) => b.id === batiment)?.stockage ?? null);

  function lancer() {
    if (!plan) return;
    const n = Math.max(1, Math.min(1_000_000, Math.floor(voulu)));
    void agir(
      { type: 'choisir_recette', batiment, recette: plan.id, quantite: n },
      remplir(t.lance, { n, nom: nomObjet(plan.sortie) }),
    );
    vise = null;
  }
  function arreter() {
    void agir({ type: 'choisir_recette', batiment }, t.arrete);
  }
  const pas = (d: number) => (voulu = Math.max(1, Math.min(1_000_000, Math.floor(voulu || 0) + d)));
</script>

{#snippet image(id: string, taille: number)}
  {@const dessin = dessinObjet(id, catalogue.objets.objet.find((o) => o.id === id)?.categorie ?? 'ressource')}
  <span class="img" style:width="{taille}px" style:height="{taille}px">
    {#if photoObjet(id)}<img src={photoObjet(id)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={Math.round(taille * 0.6)} />{/if}
  </span>
{/snippet}

<section class="atelier">
  {#if entete}
  <header>
    <h3>{batiment === 'assembleuse' ? textes.jeu.faconneuse.assemblages : batiment === 'constructeur' ? t.moules_constructeur : t.plans}</h3>
    {#if LIGUE_WORKER.includes(batiment)}<span class="ligue">{t.ligue_worker}</span>{/if}
  </header>
  {/if}

  {#if enCours && choisi}
    <div class="en-cours">
      <p>
        <b>{nomObjet(choisi.sortie)}</b>
        · {machine.quantite ? remplir(t.reste, { n: nombre(Math.ceil(reste - 1e-9)), total: machine.quantite }) : t.sans_fin}
      </p>
      {#if machine.quantite}
        <span class="fil"><span style:width="{Math.min(100, (1 - reste / machine.quantite) * 100)}%"></span></span>
      {/if}
      {#if frein}<p class="wa">{freins[frein] ?? frein}</p>{/if}
      <button class="btn sm ghost" disabled={jeu.occupe} onclick={arreter}>{t.arreter}</button>
    </div>
  {/if}

  <div class="cadre">
    <div class="circuit">
      <ColonneTete titre={textes.jeu.stockage.entree} col={1} />
      <div class="cellule" style:--col={1}>
        {#if stockage?.entree}<JaugeStockage kg={stockage.entree.poids_kg} max={stockage.entree.capacite_kg} />{/if}
        {#each matieres as objet (objet)}
          <div class="mini">
            {@render image(objet, 44)}
            <span class="txt"><b>{nomObjet(objet)}</b><small>{t.charge}</small></span>
            <span class="q">{quantiteCourte(objet, dansBatiment(vue, batiment, objet))}</span>
          </div>
        {/each}
      </div>
      <FlecheFlux col={2} />

      <ColonneTete titre={t.plan} col={3} />
      <div class="cellule" style:--col={3}>
        {#if batiment === 'fonderie'}
          <div class="formes" role="radiogroup" aria-label={t.forme}>
            <span class="lab">{t.forme}</span>
            {#each MOULES as m (m.id)}
              <button
                class="forme"
                role="radio"
                aria-checked={forme === m.id}
                title={moulePossede(m.id) ? m.role : t.moule_manquant}
                class:manque={!moulePossede(m.id)}
                onclick={() => {
                  formeVue = m.id;
                  vise = null;
                }}
              >
                {m.nom}{#if !moulePossede(m.id)}<small>{t.moule_manquant}</small>{/if}
              </button>
            {/each}
          </div>
        {/if}
        {#if enListe}
          <div class="noms" role="radiogroup" aria-label={t.plans}>
            {#each plans as x (x.id)}
              <button role="radio" aria-checked={plan?.id === x.id} class:en-marche={choisi?.id === x.id && enCours} class:ferme={!ouvert(x)} onclick={() => (vise = x.id)}>
                {nomObjet(x.sortie)}{#if possible(x) > 0}<small>{nombre(possible(x))}</small>{/if}
              </button>
            {/each}
          </div>
        {/if}
        <div class="plans" role="group" aria-label={t.plan}>
          {#each montres as x (x.id)}
            <button
              class="plan"
              aria-pressed={plan?.id === x.id}
              class:en-marche={choisi?.id === x.id && enCours}
              disabled={!ouvert(x)}
              onclick={() => (vise = x.id)}
            >
              <span class="entrees" class:serre={x.entrees.length > 1}>
                {#each x.entrees as e (e.objet)}
                  <span class="ligne">
                    {@render image(e.objet, x.entrees.length > 1 ? 30 : 40)}
                    <span class="txt">
                      <b>{nomObjet(e.objet)}</b>
                      <small>
                        <em>{quantiteCourte(e.objet, e.quantite)}</em> · {t.charge}
                        <em>{quantiteCourte(e.objet, dansBatiment(vue, batiment, e.objet))}</em>
                      </small>
                    </span>
                  </span>
                {/each}
              </span>
              <span class="vers"><Icone trace={SIGNES.fleche} taille={18} /></span>
              <span class="ligne">
                {@render image(x.sortie, 44)}
                <span class="txt">
                  <b>{nomObjet(x.sortie)}</b>
                  <small><em>×{nombre(x.parUnite)}</em></small>
                  {#if x.moule && !moulePossede(x.moule)}<small class="verrou">{t.moule_manquant}</small>
                  {:else if x.ligue && vue.etat.ligue !== x.ligue}<small class="verrou">{t.workers}</small>
                  {:else if !ouvert(x)}<small class="verrou">{remplir(t.module_requis, { nom: nomObjet(x.module ?? '') })}</small>{/if}
                </span>
              </span>
            </button>
          {/each}
        </div>

        {#if plan && ouvert(plan)}
          <div class="commande">
            <span class="nb">
              <span class="lab">{t.nombre}</span>
              <span class="pas">
                <button aria-label={t.moins} onclick={() => pas(-1)}>−</button>
                <input type="number" min="1" max="1000000" step="1" bind:value={voulu} aria-label={t.nombre} />
                <button aria-label={t.plus} onclick={() => pas(1)}>+</button>
                <!-- V5 (12) : un clic met le nombre voulu à ce qu'on peut faire avec ce qui est chargé. -->
                {#if possible(plan) > 0}
                  <button class="max" title={t.max_aide} onclick={() => (voulu = possible(plan))}>
                    {remplir(t.max, { n: possible(plan) })}
                  </button>
                {/if}
              </span>
            </span>
            <button class="btn plein" disabled={jeu.occupe || !(voulu >= 1)} onclick={lancer}>
              {remplir(t.lancer, { n: Math.max(1, Math.floor(voulu || 1)), nom: nomObjet(plan.sortie) })}
            </button>
            <p class="note" class:wa={possible(plan) === 0}>{remplir(t.possible, { n: possible(plan) })}{#if batiment !== 'faconneuse' && batiment !== 'fonderie' && choisi?.id !== plan.id}{` ${t.lancer_puis_charger}`}{/if}</p>
          </div>
        {/if}
      </div>
      <FlecheFlux col={4} />

      <ColonneTete titre={textes.jeu.stockage.sortie} valeur={stockage?.sortie ? poids(stockage.sortie.poids_kg) : ''} couleur="#b48cff" col={5} />
      <BoiteStockage {vue} {batiment} partie={stockage?.sortie ? 'sortie' : null} col={5} />
    </div>

    <p class="aide">
      <Icone trace={SIGNES.info} taille={14} />
      {batiment === 'fonderie' ? `${t.plans_aide} ${t.forme_aide}` : t.plans_aide}
    </p>
  </div>
</section>

<style>
  .atelier {
    display: flex;
    flex-direction: column;
    gap: 14px;
    container-type: inline-size;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 8px 14px;
  }
  h3 {
    font: 700 14px var(--titre);
    letter-spacing: 0.16em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .ligue {
    padding: 3px 9px;
    border: 1px solid rgba(255, 181, 71, 0.55);
    color: #ffcf7a;
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .en-cours {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    padding: 10px 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-left: 2px solid #43d1ff;
    background: rgba(255, 255, 255, 0.02);
  }
  .en-cours b {
    color: #e8f3ff;
  }
  .wa {
    color: #ffcf7a;
  }
  .fil {
    align-self: stretch;
    height: 4px;
    background: rgba(120, 190, 255, 0.12);
  }
  .fil span {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .cadre {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .circuit {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
  }
  .cellule {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  .circuit > :global(.fl) {
    display: none;
  }
  .mini {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
    padding: 6px 12px 6px 6px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
  }
  .img {
    display: grid;
    flex: none;
    place-items: center;
    overflow: hidden;
    background: rgba(120, 190, 255, 0.08);
  }
  .img img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .txt {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.3;
  }
  .txt b {
    font: 600 14px var(--corps);
    color: #e8f3ff;
  }
  .txt small {
    font-size: 12px;
    color: #6f88ad;
  }
  .txt em {
    font: normal 12px var(--mono);
    color: #c9dbef;
  }
  .q {
    font: 17px var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  /* D1144 : le choix de la forme de la coulée, au-dessus des plans de la Fonderie. */
  .formes {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin-bottom: 10px;
  }
  .formes .lab {
    font-size: 11px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #8fb0d3;
    margin-right: 4px;
  }
  .forme {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    padding: 5px 12px;
    font-size: 13px;
    color: #cfe6f5;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.22);
    cursor: pointer;
  }
  .forme[aria-checked='true'] {
    border-color: #43d1ff;
    color: #e8f3ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .forme.manque {
    color: #8299b4;
  }
  .forme small {
    font-size: 10px;
    color: #ffb547;
  }
  .noms {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 4px;
    max-height: 236px;
    overflow-y: auto;
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
  }
  .noms button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    min-height: 32px;
    padding: 4px 9px;
    border: 1px solid transparent;
    background: none;
    color: #c9dbef;
    font: 13px var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .noms button:hover {
    border-color: rgba(67, 209, 255, 0.4);
  }
  .noms button[aria-checked='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
  .noms button.en-marche {
    box-shadow: inset 2px 0 0 #5fe0a0;
  }
  .noms button.ferme {
    color: #6f88ad;
  }
  .noms small {
    font: 12px var(--mono);
    color: #5fe0a0;
  }
  :global(.fd.etroit) :is(.noms button, .forme) {
    min-height: 44px;
  }
  :global(.fd.etroit) .pas button {
    min-width: 44px;
    height: 44px;
  }
  :global(.fd.etroit) .pas input {
    height: 44px;
  }
  :global(.fd.etroit) :is(.commande, .en-cours) .btn {
    min-height: 44px;
  }
  :global(.fd.etroit) :is(.ligue, .formes .lab, .forme small) {
    font-size: 12px;
  }
  .plans {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .plan {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 28px minmax(0, 0.8fr);
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.7);
    color: #e8f3ff;
    cursor: pointer;
    text-align: left;
  }
  .plan[aria-pressed='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.08);
  }
  .plan.en-marche {
    box-shadow: inset 2px 0 0 #5fe0a0;
  }
  .plan:disabled {
    cursor: not-allowed;
    opacity: 0.55;
  }
  .entrees {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .entrees.serre {
    gap: 3px;
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .vers {
    color: #6f88ad;
  }
  .verrou {
    color: #ffcf7a !important;
  }
  .commande {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 4px;
  }
  .nb {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .lab {
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .pas {
    display: inline-flex;
    align-items: center;
    border: 1px solid rgba(120, 190, 255, 0.22);
  }
  .pas button {
    width: 34px;
    height: 34px;
    border: 0;
    background: none;
    color: #8fb0d3;
    font-size: 16px;
    cursor: pointer;
  }
  .pas .max {
    width: auto;
    padding: 0 10px;
    border-left: 1px solid rgba(120, 190, 255, 0.22);
    font: 700 12px var(--titre);
    letter-spacing: 0.08em;
    color: #43d1ff;
    text-transform: uppercase;
  }
  .pas .max:hover {
    color: #e8f3ff;
  }
  .pas input {
    width: 64px;
    height: 34px;
    border: 0;
    background: transparent;
    color: #e8f3ff;
    font: 16px var(--mono);
    text-align: center;
    appearance: textfield;
  }
  .pas input::-webkit-inner-spin-button {
    appearance: none;
  }
  .commande .btn.plein {
    width: 100%;
  }
  .commande .note {
    margin: 0;
    font-size: 13px;
  }
  .aide {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-top: 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    font-size: 14px;
    color: #c9dbef;
  }
  /* Entre 620 et 900 px, les flèches se resserrent : tout reste sur une ligne (D620). */
  @container (max-width: 899.98px) {
    .circuit {
      --fleche: 52px;
    }
  }
  @container (min-width: 620px) {
    .circuit {
      grid-template-columns: minmax(200px, 250px) var(--fleche, 88px) minmax(0, 1fr) var(--fleche, 88px) minmax(220px, 260px);
      grid-template-rows: auto auto;
      column-gap: 0;
      row-gap: 14px;
    }
    .circuit > :global(.ct) {
      grid-row: 1;
      grid-column: var(--col);
    }
    .circuit > :global(.cellule),
    .circuit > :global(.boite),
    .circuit > :global(.fl) {
      grid-row: 2;
      grid-column: var(--col);
    }
    .circuit > :global(.fl) {
      display: flex;
    }
  }
  /* Écran plus étroit (Canal Radio ouvert, affichage agrandi) : colonnes resserrées, une seule ligne (D620). */
  @container (min-width: 620px) and (max-width: 899.98px) {
    .circuit {
      grid-template-columns: minmax(140px, 170px) var(--fleche) minmax(0, 1fr) var(--fleche) minmax(160px, 190px);
    }
  }
</style>
