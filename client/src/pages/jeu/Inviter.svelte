<script lang="ts">
  // D2051 : le lien d'invitation : l'ami qui le suit arrive sur la même planète.
  import { jeu } from '../../lib/base.svelte';
  import { session } from '../../lib/etat.svelte';
  import textes from '../../textes/fr.json';

  const t = textes.jeu.inviter;
  const lien = $derived(`${window.location.origin}/inscription?planete=${jeu.planete}&ami=${encodeURIComponent(session.moi?.pseudo ?? '')}`);
  let copie = $state(false);
  let montre = $state(false);

  async function inviter() {
    try {
      await navigator.clipboard.writeText(lien);
      copie = true;
      setTimeout(() => (copie = false), 3000);
    } catch {
      // Le presse-papiers est refusé : le lien s'affiche, prêt à être copié.
      montre = true;
    }
  }
</script>

<button class="btn ghost bloc" onclick={() => void inviter()}><span role="status">{copie ? t.copie : t.ouvrir}</span></button>
{#if montre}<input type="text" readonly value={lien} aria-label={t.ouvrir} onfocus={(e) => e.currentTarget.select()} />{/if}

<style>
  input {
    width: 100%;
    min-height: 40px;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: #07111f;
    color: #e8f3ff;
    font: 13px var(--mono);
  }
</style>
