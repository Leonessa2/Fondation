<script lang="ts">
  // Nettoyer un bastion infecté (D862) : une flotte armée assez forte va au bastion et le nettoie en arrivant ;
  // ses véhicules y perdent des points d'état, le colon gagne du civisme. Ensuite le bastion se rebâtit avec des
  // plaques (fenêtre Livrer) et repart quand la chaîne de ravitaillement est remise.
  import { agir, apercuTrajet } from '../../lib/base.svelte';
  import type { Point } from '../../lib/carte';
  import { caracteristiques, estA, flottesFormees, nomFlotte } from '../../lib/flottes';
  import { duree, nombre, remplir } from '../../lib/format';
  import { bastions, nomBastion, regles } from '../../lib/front';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { Flotte } from '../../types/Flotte';
  import type { VueBase } from '../../types/VueBase';

  let { vue, numero, fermer }: { vue: VueBase; numero: number; fermer: () => void } = $props();

  const t = textes.jeu.front;
  const r = $derived(regles(numero));
  const nom = $derived(nomBastion(numero));
  const point = $derived(bastions()[numero].point as Point);

  /** La puissance de feu d'une flotte : ses véhicules encore debout. */
  function puissance(f: Flotte): number {
    return f.vaisseaux.filter((v) => v.degats_pct < 100).reduce((s, v) => s + caracteristiques(v).puissance, 0);
  }
  const flottes = $derived(
    flottesFormees(vue)
      .filter((f) => !f.flotte.saut && !f.flotte.trajet)
      .map((f) => ({ ...f, p: puissance(f.flotte) }))
      .filter((f) => f.p > 0),
  );
  function dureeVers(f: { numero: number; flotte: Flotte }): number | null {
    if (estA(f.flotte, point)) return 0;
    const trajet = apercuTrajet(f.numero, point);
    return trajet ? trajet.arrivee - trajet.depart : null;
  }

  async function envoyer(f: { numero: number; flotte: Flotte }) {
    const action: Action = estA(f.flotte, point)
      ? { type: 'nettoyer_bastion', flotte: f.numero, bastion: numero }
      : { type: 'aller_nettoyer', flotte: f.numero, bastion: numero };
    if (await agir(action, remplir(t.nettoyer_part, { nom }))) fermer();
  }
</script>

<div class="voile" role="presentation" onclick={fermer}></div>
<div class="fenetre" role="dialog" aria-label={`${t.nettoyer_titre} · ${nom}`}>
  <div class="tete">
    <div>
      <span class="k">{remplir(t.nettoyer_tete, { nom })}</span>
      <h1>{t.nettoyer_titre}</h1>
    </div>
    <button class="fermer" aria-label={t.fermer} onclick={fermer}><Icone trace={SIGNES.croix} taille={16} /></button>
  </div>
  <p class="texte">
    {remplir(t.nettoyer_texte, { p: nombre(r.nettoyage_puissance), d: nombre(r.nettoyage_degats_pct), c: nombre(r.nettoyage_civisme) })}
  </p>
  {#if flottes.length === 0}
    <p class="vide">{t.nettoyer_aucune}</p>
  {:else}
    <ul>
      {#each flottes as f (f.numero)}
        {@const assez = f.p + 1e-6 >= r.nettoyage_puissance}
        {@const temps = dureeVers(f)}
        <li class:faible={!assez}>
          {#if photoObjet(f.flotte.vaisseaux[0]?.modele ?? '')}<img src={photoObjet(f.flotte.vaisseaux[0].modele)} alt="" />{/if}
          <span class="nom">
            <b>{remplir(t.nettoyer_flotte, { flotte: nomFlotte(vue, f.numero), p: nombre(f.p) })}</b>
            <span class="m">{assez ? (temps === null ? '—' : duree(temps)) : t.nettoyer_faible}</span>
          </span>
          <button class="btn" disabled={!assez || temps === null} onclick={() => envoyer(f)}>
            {remplir(t.nettoyer_btn, { flotte: nomFlotte(vue, f.numero) })}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgba(2, 6, 14, 0.66);
  }
  .fenetre {
    position: fixed;
    z-index: 41;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: min(640px, calc(100vw - 48px));
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 22px 26px;
    background: rgba(6, 14, 28, 0.97);
    border: 1px solid rgba(192, 107, 255, 0.45);
  }
  .tete {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
  }
  .k {
    font: 600 13px/1.2 var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #c06bff;
  }
  h1 {
    margin: 4px 0 0;
    font: 700 28px/1.1 var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .fermer {
    border: 0;
    background: none;
    color: #8fb0d3;
    cursor: pointer;
  }
  .texte,
  .vide {
    margin: 0;
    font-size: 15px;
    line-height: 1.5;
    color: #c9dbef;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 56px minmax(0, 1fr) auto;
    gap: 12px;
    align-items: center;
    padding: 8px;
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  li.faible {
    opacity: 0.6;
  }
  li img {
    width: 56px;
    height: 56px;
    object-fit: cover;
  }
  .nom {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .m {
    font-family: var(--mono, 'Share Tech Mono', monospace);
    color: #8fb0d3;
  }
</style>
