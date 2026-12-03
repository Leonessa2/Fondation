<script lang="ts">
  // La base : tous les bâtiments, rangés par famille, avec leur amélioration.
  import { agir, jeu, libelleQuantite } from '../../lib/base.svelte';
  import { CHEMINS, type Ecran } from '../../lib/ecrans';
  import { duree, mw, nombre, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import type { VueBatiment } from '../../types/VueBatiment';
  import PremiersPas from './PremiersPas.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu;
  const familles: Record<string, string> = t.familles;
  const blocages: Record<string, string> = t.blocages;
  const refus: Record<string, string> = t.refus;

  const ORDRE = ['essentiel', 'production', 'industrie', 'logistique', 'craft', 'flottes', 'defense'];
  /** Bâtiments dont le rôle arrive avec les prochains jalons (carte, flottes, craft, combat). */
  const A_VENIR: IdBatiment[] = ['tour_drones', 'quai', 'spatioport', 'atelier', 'fusionneur', 'perimetre'];
  const ECRAN_DE: Partial<Record<IdBatiment, Ecran>> = {
    centrale: 'centrale',
    commandement: 'production',
    foreuse: 'production',
    raffinerie: 'production',
    fonderie: 'production',
    faconneuse: 'production',
    recycleur: 'production',
    entrepot: 'entrepot',
  };

  const groupes = $derived(
    ORDRE.map((famille) => ({ famille, batiments: vue.batiments.filter((b) => b.famille === famille) })).filter(
      (groupe) => groupe.batiments.length > 0,
    ),
  );

  let aRetrograder = $state<IdBatiment | null>(null);

  function ameliorer(b: VueBatiment) {
    aRetrograder = null;
    void agir(
      { type: 'ameliorer', batiment: b.id },
      remplir(t.base.ameliore, { nom: t.batiments[b.id].nom, n: b.niveau + 1 }),
    );
  }

  function retrograder(b: VueBatiment) {
    aRetrograder = null;
    void agir(
      { type: 'retrograder', batiment: b.id },
      remplir(t.base.retrograde, { nom: t.batiments[b.id].nom, n: b.niveau - 1 }),
    );
  }

  function manque(objet: string, quantite: number): boolean {
    return (vue.etat.entrepot[objet] ?? 0) + 1e-9 < quantite;
  }

  function tonEtat(pct: number): string {
    return pct < 50 ? 'ton-danger' : pct < 80 ? 'ton-attention' : '';
  }
</script>

<div class="base">
  <PremiersPas {vue} />
  {#each groupes as groupe (groupe.famille)}
    <section>
      <h2 class="etiquette">{familles[groupe.famille] ?? groupe.famille}</h2>
      <div class="cartes">
        {#each groupe.batiments as b (b.id)}
          {@const dessin = BATIMENTS[b.id]}
          {@const ecran = ECRAN_DE[b.id]}
          <article class="carte">
            <header>
              <span class="embleme" style:border-color={dessin.couleur}>
                <Icone trace={dessin.trace} couleur={dessin.couleur} taille={26} />
              </span>
              <div class="titre">
                <h3>{t.batiments[b.id].nom}</h3>
                <p class="mono niveau">{remplir(t.commun.niveau_long, { n: b.niveau })}</p>
              </div>
              {#if ecran}
                <Lien vers={CHEMINS[ecran]} classe="ouvrir">{t.commun.ouvrir}</Lien>
              {:else if A_VENIR.includes(b.id)}
                <span class="puce">{t.commun.a_venir}</span>
              {/if}
            </header>

            <p class="aide">{t.batiments[b.id].role}</p>

            <dl class="mesures">
              <div>
                <dt>{t.base.etat}</dt>
                <dd class={tonEtat(b.etat_pct)}>{nombre(b.etat_pct)} %</dd>
              </div>
              <div>
                <dt>{t.base.consommation}</dt>
                <dd>{b.consommation_mw > 0 ? mw(b.consommation_mw) : '—'}</dd>
              </div>
              <div>
                <dt>{t.base.cpu}</dt>
                <dd>{b.cpu > 0 ? b.cpu : '—'}</dd>
              </div>
            </dl>

            {#if b.amelioration}
              {@const cout = b.amelioration}
              <div class="suite">
                <p class="vers">{remplir(t.base.prochain, { n: b.niveau + 1 })}</p>
                <ul class="cout mono">
                  <li class:ton-danger={vue.etat.tx < cout.tx}>{nombre(cout.tx)} TX</li>
                  {#each cout.materiaux as materiau (materiau.objet)}
                    <li class:ton-danger={manque(materiau.objet, materiau.quantite)}>
                      {libelleQuantite(materiau.objet, materiau.quantite)}
                    </li>
                  {/each}
                  <li class="secondaire">{remplir(t.base.recharge, { duree: duree(cout.recharge_s) })}</li>
                  {#if b.consommation_suivante_mw !== undefined && b.consommation_suivante_mw > 0}
                    <li class="secondaire">{mw(b.consommation_suivante_mw)}</li>
                  {/if}
                  {#if b.cpu_suivant !== b.cpu}
                    <li class="secondaire" class:ton-danger={b.refus === 'cpu_insuffisant'}>
                      {t.base.cpu}
                      {b.cpu_suivant}
                    </li>
                  {/if}
                </ul>
              </div>
            {/if}

            <div class="actions">
              {#if b.recharge_restante_s > 0}
                <button class="bouton petit bloque" disabled>
                  {remplir(t.base.en_recharge, { rebours: rebours(b.recharge_restante_s) })}
                </button>
              {:else if b.refus}
                <button class="bouton petit bloque" disabled>{blocages[b.refus] ?? refus[b.refus]}</button>
              {:else}
                <button class="bouton petit" disabled={jeu.occupe} onclick={() => ameliorer(b)}>
                  {t.base.ameliorer}
                </button>
              {/if}
              {#if b.niveau > 0 && b.recharge_restante_s === 0}
                {#if aRetrograder === b.id}
                  <button class="bouton petit danger" disabled={jeu.occupe} onclick={() => retrograder(b)}>
                    {t.base.retrograder_confirmer}
                  </button>
                  <button class="lien-bouton" onclick={() => (aRetrograder = null)}>{t.base.annuler}</button>
                {:else}
                  <button class="lien-bouton discret" onclick={() => (aRetrograder = b.id)}>
                    {t.base.retrograder}
                  </button>
                {/if}
              {/if}
            </div>
          </article>
        {/each}
      </div>
    </section>
  {/each}
  <p class="discret">{t.base.points}</p>
</div>

<style>
  .base {
    display: flex;
    flex-direction: column;
    gap: 1.6rem;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 0.7rem;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 300px), 1fr));
    gap: 0.9rem;
  }
  .carte {
    display: flex;
    flex-direction: column;
    gap: 0.8rem;
    padding: 1rem 1.05rem 1.1rem;
    background: var(--verre);
    border: 1px solid var(--lisere);
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    min-width: 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }
  .embleme {
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    flex: none;
    border: 1px solid;
    background: rgba(2, 6, 14, 0.6);
  }
  .titre {
    flex: 1;
    min-width: 0;
  }
  h3 {
    font-size: 1.15rem;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .niveau {
    color: var(--accent);
    font-size: 0.88rem;
  }
  header :global(.ouvrir) {
    font: 600 0.8rem var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    padding: 0.6rem 0.2rem;
  }
  .carte .mesures {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .suite {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    padding-top: 0.75rem;
    border-top: 1px solid var(--lisere);
  }
  .vers {
    color: var(--secondaire);
    font: 600 0.72rem var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
  }
  .cout {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.15rem 0.9rem;
    font-size: 0.92rem;
  }
  .actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.5rem 1rem;
    margin-top: auto;
  }
  .actions .lien-bouton {
    align-self: center;
    padding: 0.55rem 0;
    font-size: 0.88rem;
  }
  .actions .lien-bouton.discret {
    color: var(--discret);
  }
  .actions .lien-bouton.discret:hover {
    color: var(--secondaire);
  }
</style>
