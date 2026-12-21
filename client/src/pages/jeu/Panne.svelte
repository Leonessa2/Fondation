<script lang="ts">
  // D1432 (G6) : une page que le serveur n'a pas pu remplir le dit, et se relit d'un clic.
  import textes from '../../textes/fr.json';

  let { texte, relire }: { texte: string; relire: () => unknown } = $props();
  let attend = $state(false);

  async function reessayer(): Promise<void> {
    attend = true;
    try {
      await relire();
    } finally {
      // Un clic se voit, même quand la réponse tombe tout de suite.
      setTimeout(() => (attend = false), 600);
    }
  }
</script>

<div class="panne" role="alert">
  <p>{texte}</p>
  <button class="btn sm" disabled={attend} onclick={() => void reessayer()}>{textes.commun.reessayer}</button>
</div>

<style>
  .panne {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
    padding: 14px 16px;
    border-left: 2px solid #ffb547;
    background: rgba(4, 10, 22, 0.8);
    font-size: 13px;
    color: #ffcf7a;
  }
  .panne p {
    margin: 0;
  }
  @media (max-width: 900px) {
    .panne .btn {
      min-height: 44px;
    }
  }
</style>
