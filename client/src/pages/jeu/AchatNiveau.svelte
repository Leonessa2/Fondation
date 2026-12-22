<script lang="ts">
  // D1506 : retaper un bâtiment en un clic. Le prix, la durée et ce qui manque sont écrits à côté du bouton : plus besoin
  // d'ouvrir le visiophone pour les lire (la fiche reste là pour rétrograder).
  import { agir, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { duree, nombre, rebours, remplir } from '../../lib/format';
  import { basculer } from '../../lib/interface.svelte';
  import { monnaie } from '../../lib/monnaie.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import type { VueBatiment } from '../../types/VueBatiment';

  /** D1533 : ce que ce niveau coûtera à la colonie (CPU ou courant dépassés), écrit au-dessus du bouton, avant le clic. */
  let { vue, fiche, avis = [] }: { vue: VueBase; fiche: VueBatiment; avis?: string[] } = $props();

  const t = textes.jeu.page_batiment.niveau;
  const blocages: Record<string, string> = textes.jeu.blocages;
  const cout = $derived(fiche.amelioration!);
  const prix = $derived([
    ...(cout.tx > 0 ? [{ nom: monnaie.sigle, valeur: nombre(cout.tx), manque: vue.etat.tx < cout.tx }] : []),
    ...cout.materiaux.map((m) => ({
      nom: nomObjet(m.objet),
      valeur: quantiteCourte(m.objet, m.quantite),
      manque: (vue.etat.entrepot[m.objet] ?? 0) + 1e-9 < m.quantite,
    })),
  ]);
  const recharge = $derived(fiche.recharge_restante_s > 0);
</script>

<div class="achat" class:pret={fiche.refus === undefined && !recharge}>
  <div class="mots">
    <h3>{remplir(t.titre, { a: fiche.niveau, b: fiche.niveau + 1 })}</h3>
    <ul>
      {#each prix as p (p.nom)}<li class:manque={p.manque}><b>{p.valeur}</b> {p.nom}</li>{/each}
      <li class="temps"><b>{duree(cout.recharge_s)}</b> {t.de_travaux}</li>
    </ul>
    {#if fiche.refus !== undefined && !recharge}<p class="refus">{blocages[fiche.refus] ?? fiche.refus}</p>{/if}
    {#each avis as a (a)}<p class="avis">{a}</p>{/each}
  </div>
  <div class="gestes">
    {#if fiche.niveau > 0 && !recharge}
      <button class="btn ghost" onclick={() => basculer({ genre: 'travaux', batiment: fiche.id, sens: -1 })}>{textes.jeu.travaux.retrograder}</button>
    {/if}
    <button class="btn plein" class:risque={avis.length > 0} disabled={jeu.occupe || recharge || fiche.refus !== undefined} onclick={() => void agir({ type: 'ameliorer', batiment: fiche.id })}>
      {recharge ? `${textes.jeu.travaux.recharge} · ${rebours(fiche.recharge_restante_s)}` : textes.jeu.travaux.ameliorer}
    </button>
  </div>
</div>

<style>
  .achat {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 14px 24px;
    padding: 18px 24px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-left: 3px solid rgba(143, 176, 211, 0.6);
  }
  .achat.pret {
    border-left-color: #43d1ff;
  }
  .mots {
    display: grid;
    gap: 8px;
  }
  h3 {
    font: 700 20px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 20px;
    font-size: 14px;
    color: #b9cbe0;
  }
  li b {
    font: 600 17px var(--titre);
    color: #e8f3ff;
  }
  li.manque,
  li.manque b,
  .refus {
    color: #ff8a95;
  }
  li.temps b {
    color: #9fdcff;
  }
  .refus {
    font-size: 14px;
  }
  .avis {
    max-width: 62ch;
    font-size: 14px;
    line-height: 1.4;
    color: #ffcf7a;
  }
  .gestes .btn.plein.risque:not(:disabled) {
    background: #ffb547;
    border-color: #ffb547;
    color: #1b1002;
  }
  .gestes {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-left: auto;
  }
  .gestes .btn {
    min-height: 48px;
  }
  .gestes .plein {
    min-width: 190px;
  }
  @container (max-width: 560px) {
    .achat {
      padding: 14px;
    }
    .gestes {
      width: 100%;
    }
    .gestes .btn {
      flex: 1;
      min-width: 0;
    }
  }
</style>
