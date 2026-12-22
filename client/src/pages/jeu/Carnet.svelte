<script lang="ts">
  // D1361 : le carnet de colonie, à la place des « Premiers pas » : trois voies, le prochain but de chacune, sa jauge et le
  // bouton qui y mène. Le joueur choisit par où commencer. Repliable (D565) ; le choix est gardé sur cet appareil.
  import { agir, jeu } from '../../lib/base.svelte';
  import { aide, type But, rang, voies } from '../../lib/carnet.svelte';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { cheminVue, SUJET_BASE } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { ouvrirAppeau, ouvrirNiveau } from '../../lib/onglets.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.carnet;
  const tuto = textes.jeu.tutoriel;
  const lesVoies = $derived(voies(vue));
  const faits = $derived(lesVoies.reduce((n, v) => n + v.faits, 0));
  const total = $derived(lesVoies.reduce((n, v) => n + v.buts.length, 0));
  const part = (b: But): number => Math.max(0, Math.min(1, b.fait / b.cible));

  /** D1364 : la carte, ouverte sur la trouvaille la plus proche. */
  function voir(lieu: string): void {
    ui.ouvrirLieu = lieu;
    aller(cheminVue('planete', SUJET_BASE));
  }

  const CLE = 'fondation.premiers-pas.replie';
  let replie = $state(lireReplie());
  function lireReplie(): boolean {
    try {
      return localStorage.getItem(CLE) === '1';
    } catch {
      return false;
    }
  }
  function basculerReplie() {
    replie = !replie;
    try {
      localStorage.setItem(CLE, replie ? '1' : '0');
    } catch {
      // Stockage refusé : le choix vaut pour la session.
    }
  }
</script>

<section class="carnet" class:replie>
  <button class="tete" aria-expanded={!replie} onclick={basculerReplie} title={replie ? t.deplier : t.replier}>
    <h3>{t.titre}</h3>
    <span class="compte" title={remplir(t.rang, { rang: rang(faits) })}>{rang(faits)} · {faits} / {total}</span>
    <span class="fleche"><Icone trace={replie ? SIGNES.bas : SIGNES.haut} taille={14} /></span>
  </button>
  {#if !replie}
    {#if faits === total}
      <p class="note">{t.fini}</p>
    {:else}
      <p class="note">{t.intro}</p>
      <ul>
        {#each lesVoies as v (v.id)}
          <li class={v.id} class:finie={v.prochain === null}>
            <p class="voie">
              <span>{t.voies[v.id]}</span>
              <span class="pas" aria-label="{v.faits} / {v.buts.length}">
                {#each v.buts as b, i (b.id)}<i class:plein={i < v.faits}></i>{/each}
              </span>
            </p>
            {#if v.prochain}
              {@const b = v.prochain}
              <div class="ligne">
                <p class="but">{b.nom}</p>
                {#if b.lieu}
                  <button class="btn sm" onclick={() => voir(b.lieu!)}>{t.y_aller}</button>
                {:else if b.mesure === 'etoiles_appeau'}
                  <button class="btn sm" onclick={ouvrirAppeau}>{t.y_aller}</button>
                {:else if b.niveau}
                  <button class="btn sm" onclick={() => ouvrirNiveau(b.niveau!)}>{t.y_aller}</button>
                {:else}
                  <Lien vers={b.vers} classe="btn sm">{t.y_aller}</Lien>
                {/if}
              </div>
              {#if b.cible > 1}
                <div class="bas">
                  <span class="jauge"><span style:width="{part(b) * 100}%"></span></span>
                  <span class="mesure">{nombre(Math.floor(b.fait))} / {nombre(b.cible)}</span>
                </div>
              {/if}
              <p class="aide" title={t.aide_titre}>{remplir(t.aide, { aide: aide(b) })}</p>
            {:else}
              <p class="but">{t.voie_finie}</p>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if vue.etat.tutoriel === TUTO.LIBRE}
      <button class="reste" disabled={jeu.occupe} onclick={() => void agir({ type: 'passer_tutoriel' }, tuto.passe)}>{tuto.reconnecter}</button>
    {/if}
  {/if}
</section>

<style>
  .carnet {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 14px 14px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(12px);
  }
  .carnet.replie {
    padding-bottom: 12px;
  }
  .tete {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  h3 {
    flex: 1;
    font-size: 12px;
    letter-spacing: 1.5px;
  }
  .compte,
  .mesure {
    font: 12px var(--mono);
    color: #9fdcff;
    white-space: nowrap;
  }
  .fleche {
    display: flex;
    color: #8fb0d3;
  }
  .tete:hover .fleche {
    color: #e8f3ff;
  }
  .note {
    font-size: 12.5px;
    color: #9fb6d1;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  li {
    --teinte: #ffb547;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px 9px;
    background: rgba(0, 0, 0, 0.28);
    border-left: 2px solid var(--teinte);
  }
  li.explorer {
    --teinte: #43d1ff;
  }
  li.defendre {
    --teinte: #ff6f7d;
  }
  .voie {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font: 700 11px var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--teinte);
  }
  .pas {
    display: flex;
    gap: 3px;
  }
  .pas i {
    width: 12px;
    height: 4px;
    background: rgba(143, 176, 211, 0.25);
  }
  .pas i.plein {
    background: var(--teinte);
  }
  .but {
    font-size: 13px;
    line-height: 1.4;
    color: #e8f3ff;
  }
  .aide {
    font-size: 12px;
    color: #ffd27a;
  }
  li.finie .but {
    color: #5fe0a0;
  }
  .ligne,
  .bas {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .ligne .but {
    flex: 1;
    min-width: 0;
  }
  .ligne :global(.btn) {
    flex: none;
    white-space: nowrap;
  }
  .jauge {
    flex: 1;
    height: 4px;
    background: rgba(143, 176, 211, 0.2);
  }
  .jauge > span {
    display: block;
    height: 100%;
    background: var(--teinte);
    transition: width 0.6s ease-out;
  }
  .reste {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    font-size: 12px;
    color: #93abcc;
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  /* D1503 : sur la page de la base, les trois voies côte à côte. */
  @container (min-width: 700px) {
    ul {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 10px;
    }
    li {
      padding: 10px 12px 11px;
    }
    .ligne {
      flex: 1;
      align-items: flex-start;
    }
  }
  /* D1432 : au doigt. */
  @media (max-width: 900px) {
    .tete {
      min-height: 44px;
    }
  }
</style>
