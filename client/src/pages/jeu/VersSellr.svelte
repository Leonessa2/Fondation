<script lang="ts">
  // D746 (41) : il te manque des TX ; la sortie est juste dessous : vendre l'Entrepôt à l'acheteur de la
  // Métropole. L'estimation est celle du lot entier (cours du jour, moins la taxe et la course), et la ligne
  // du dessous dit si elle suffit.
  import { jeu } from '../../lib/base.svelte';
  import { cheminCompagnie } from '../../lib/ecrans';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import { venteEntrepot } from '../../lib/ventes.svelte';
  import textes from '../../textes/fr.json';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    ville,
    manques,
  }: {
    vue: VueBase;
    ville: Ville;
    /** Ce qui manque, par panier ou par contrat : [nom, TX]. Le nom vide : « ce panier ». */
    manques: [string, number][];
  } = $props();

  const t = textes.jeu.ville_v5.sellr_sortie;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const acheteur = $derived(ville.acheteur);
  const estimation = $derived(venteEntrepot(vue, jeu.catalogue!, acheteur));
  const suffit = $derived.by(() => {
    const est = estimation.net;
    const non = manques.filter(([, m]) => m > est);
    const oui = manques.filter(([, m]) => m <= est);
    if (manques.length === 0) return '';
    if (non.length === 0) return manques.length > 1 ? t.tous : t.un;
    if (manques.length === 1 || oui.length === 0) {
      return non.length === 1 ? remplir(t.encore, { tx: nombre(non[0][1] - est) }) : t.pas_assez;
    }
    return remplir(t.assez_pour, {
      noms: oui.map(([n]) => n).join(', '),
      reste: non.map(([n, m]) => remplir(t.encore_pour, { tx: nombre(m - est), nom: n })).join(', '),
    });
  });
</script>

{#if estimation.objets > 0}
  <Lien vers={cheminCompagnie(acheteur, ville.id)} classe="vers-sellr">
    <span class="texte">
      <b>{remplir(t.titre, { nom: compagnies[acheteur]?.nom ?? acheteur })}</b>
      <small>{remplir(estimation.objets === 1 ? t.detail_un : t.detail, { n: estimation.objets, tx: nombre(estimation.net) })}</small>
      {#if suffit}<small class="suffit">{suffit}</small>{/if}
    </span>
    <Icone trace={SIGNES.droite} taille={16} couleur="#43d1ff" />
  </Lien>
{/if}

<style>
  :global(.vers-sellr) {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 8px;
    padding: 9px 12px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: rgba(67, 209, 255, 0.08);
    color: #dff6ff;
    text-decoration: none;
  }
  :global(.vers-sellr:hover) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.14);
  }
  .texte {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  b {
    font: 600 13px/1.2 var(--corps);
    color: #fff;
  }
  small {
    font: 400 12px/1.25 var(--corps);
    color: #b4cde6;
  }
  .suffit {
    display: block;
    margin-top: 3px;
    line-height: 1.4;
    color: #ffcf9e;
  }
</style>
