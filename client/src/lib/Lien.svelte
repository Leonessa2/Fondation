<script lang="ts">
  // Lien interne : change d'écran sans recharger la page.
  import type { Snippet } from 'svelte';
  import { aller } from './etat.svelte';

  let { vers, classe = '', titre = undefined, children }: { vers: string; classe?: string; titre?: string; children: Snippet } = $props();

  function suivre(evenement: MouseEvent) {
    if (evenement.button !== 0 || evenement.ctrlKey || evenement.metaKey || evenement.shiftKey) return;
    evenement.preventDefault();
    aller(vers);
  }
</script>

<a href={vers} class={classe} title={titre} onclick={suivre}>{@render children()}</a>
