<script lang="ts">
  // D2081 (Preda, 01/01) : ce que le Périmètre garde. D'abord les munitions, avec les tourelles qui les tirent : on voit laquelle
  // n'en a pas, et ce qui ne sert à aucune. Puis les pièges, les tourelles, les modules…, prêts à servir.
  import { agir, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { estMunition, etatMunitions, munitions } from '../../lib/defense';
  import { poids, remplir } from '../../lib/format';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import JaugeStockage from './circuit/JaugeStockage.svelte';
  import Panneau from './circuit/Panneau.svelte';
  import ImageObjet from './ImageObjet.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.defense;
  const c = jeu.catalogue!;
  const s = $derived(vue.batiments.find((b) => b.id === 'perimetre')?.stockage ?? null);
  const liste = $derived(munitions(c, vue));
  const objets = $derived(
    Object.entries(s?.contenu ?? {})
      .map(([o, q]): [string, number] => [o, q ?? 0])
      .filter(([o, q]) => q > 1e-6 && !estMunition(c, o))
      .sort((a, b) => a[0].localeCompare(b[0])),
  );
  const aCharger = $derived(liste.some((m) => m.tourelles.length > 0 && m.entrepot >= 1));
  const manque = $derived(liste.some((m) => ['vide', 'court'].includes(etatMunitions(m))));
  /** La jauge : trois combats d'avance la remplissent. */
  const part = (kg: number, besoin: number) => Math.min(100, (kg / Math.max(1, besoin * 3)) * 100);
</script>

{#if s}
  <Panneau titre={t.reserve} badge={manque ? t.a_recharger : ''} ton="orange">
    <div class="corps">
      <ul class="munitions">
        {#each liste as m (m.objet)}
          {@const e = etatMunitions(m)}
          <li>
            <button class="ligne {e}" class:choisie={estSelection({ genre: 'munition', objet: m.objet })} onclick={() => basculer({ genre: 'munition', objet: m.objet })}>
              <ImageObjet objet={m.objet} taille={46} />
              <span class="quoi">
                <span class="haut"><b>{nomObjet(m.objet)}</b><span class="kg">{poids(m.kg)}</span></span>
                {#if e !== 'inutile'}<span class="barre"><i style:width="{part(m.kg, m.besoin)}%"></i></span>{/if}
                {#if e !== 'bon'}<small>{e === 'inutile' ? t.sert_a_rien : e === 'vide' ? t.sans_munition : remplir(t.munition_court, { kg: poids(m.besoin) })}</small>{/if}
              </span>
              {#if m.tourelles.length > 0}<span class="tours">{#each m.tourelles.slice(0, 5) as i (i)}<ImageObjet objet={vue.etat.tourelles[i]} taille={30} />{/each}{#if m.tourelles.length > 5}<span>+{m.tourelles.length - 5}</span>{/if}</span>{/if}
            </button>
          </li>
        {/each}
        {#if aCharger}<li><button class="btn sm" class:plein={manque} disabled={jeu.occupe} onclick={() => void agir({ type: 'charger_munitions' }, textes.jeu.combat.vague.charge)}>{textes.jeu.combat.vague.charger}</button></li>{/if}
      </ul>
      <div class="reste">
        <JaugeStockage kg={s.poids_kg} max={s.capacite_kg} />
        <ul class="objets">
          {#each objets as [objet, q] (objet)}
            <li>
              <button class:choisie={estSelection({ genre: 'objet', objet })} title={nomObjet(objet)} onclick={() => basculer({ genre: 'objet', objet })}>
                <ImageObjet {objet} taille={52} /><span>{quantiteCourte(objet, q)}</span>
              </button>
            </li>
          {:else}<li class="rien">{t.reserve_aide}</li>{/each}
        </ul>
      </div>
    </div>
  </Panneau>
{/if}

<style>
  .corps {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr);
    gap: 14px 24px;
  }
  @container (max-width: 699.98px) {
    .corps {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  ul {
    display: grid;
    align-content: start;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 62px;
    padding: 7px 10px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.8);
    color: #e8f3ff;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .ligne.vide {
    border-color: rgba(255, 138, 60, 0.75);
    background: linear-gradient(90deg, rgba(255, 138, 60, 0.16), rgba(4, 10, 22, 0.8) 60%);
  }
  .ligne.court {
    border-color: rgba(255, 207, 90, 0.5);
  }
  .ligne.inutile :global(.image) {
    filter: grayscale(0.9);
    opacity: 0.7;
  }
  .ligne:hover,
  .choisie {
    border-color: #43d1ff;
  }
  .quoi {
    display: grid;
    flex: 1;
    gap: 5px;
    min-width: 0;
  }
  .haut {
    display: flex;
    justify-content: space-between;
    gap: 10px;
  }
  .haut b {
    overflow: hidden;
    font: 400 14px var(--corps);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .kg {
    flex: none;
    font: 14px var(--mono);
  }
  .barre {
    height: 5px;
    background: rgba(120, 190, 255, 0.15);
  }
  .barre i {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .court .barre i {
    background: #ffcf5a;
  }
  small {
    font-size: 13px;
    color: #a9bfd9;
  }
  .vide small {
    color: #ffb27a;
  }
  .court small {
    color: #ffcf5a;
  }
  .tours {
    display: flex;
    flex: none;
    align-items: center;
    gap: 2px;
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .reste {
    display: grid;
    align-content: start;
    gap: 12px;
  }
  .objets {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .objets button {
    display: grid;
    justify-items: center;
    gap: 3px;
    padding: 5px 5px 4px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: 12px var(--mono);
    cursor: pointer;
  }
  .objets button:hover,
  .objets .choisie {
    border-color: #43d1ff;
  }
  .rien {
    font-size: 13px;
    color: #8fb0d3;
  }
</style>
