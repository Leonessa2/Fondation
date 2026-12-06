<script lang="ts">
  // La Tour de drones (maquette v4, D592) : les drones ne sont pas encore dans le jeu ; le panneau le
  // dit, sans rien promettre de plus.
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS } from '../../lib/icones';
  import textes from '../../textes/fr.json';
  import Panneau from './circuit/Panneau.svelte';

  const t = textes.jeu.drones;
</script>

<Panneau titre={t.titre} badge={t.bientot}>
  <div class="vide">
    <Icone trace={BATIMENTS.tour_drones.trace} couleur="#8fb0d3" taille={34} />
    <b>{t.arrivent}</b>
    <p>{t.stockage}</p>
  </div>
</Panneau>

<style>
  .vide {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    min-height: 300px;
    border: 1px dashed rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.4);
    text-align: center;
  }
  b {
    font: 600 20px var(--corps);
    color: #e8f3ff;
  }
  p {
    font-size: 15px;
    color: #c9dbef;
  }
</style>
