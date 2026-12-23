<script lang="ts">
  // D1432 : l'adresse d'un bâtiment que la base n'a pas ouvrait le résumé sans un mot.
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';

  let { batiment }: { batiment: IdBatiment } = $props();
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
</script>

<p class="absent" role="status">
  {remplir(textes.jeu.resume.batiment_absent, { nom: noms[batiment].nom })}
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
