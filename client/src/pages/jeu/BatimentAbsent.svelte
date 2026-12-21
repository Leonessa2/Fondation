<script lang="ts">
  // D1432 : l'adresse d'un bâtiment que la base n'a pas ouvrait le résumé sans un mot.
  import { cheminCompagnie } from '../../lib/ecrans';
  import { remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';

  let { batiment }: { batiment: IdBatiment } = $props();
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
</script>

<p class="absent" role="status">
  {remplir(textes.jeu.resume.batiment_absent, { nom: noms[batiment].nom })}
  <Lien vers={cheminCompagnie('agency')} classe="btn sm">{compagnies.agency.nom}</Lien>
</p>

<style>
  .absent {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
    margin-bottom: 14px;
    padding: 10px 14px;
    border-left: 2px solid #ffb547;
    background: rgba(4, 10, 22, 0.8);
    font-size: 13px;
    color: #ffcf7a;
  }
</style>
