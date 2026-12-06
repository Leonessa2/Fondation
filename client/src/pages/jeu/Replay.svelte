<script lang="ts">
  // Le replay d'un combat (D603), par-dessus tout le jeu. Le cadre se ferme par son bouton ✕ ou Échap.
  import { untrack } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { ouvrirReplay, replay } from '../../lib/combat.svelte';
  import { cheminRapport } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';

  // Un combat qui vient d'avoir lieu sous les yeux du joueur (une flotte envoyée attaquer arrive,
  // D606) s'ouvre tout seul. Ceux d'avant l'ouverture du jeu se revoient depuis la flotte.
  let vu: string | null | undefined = undefined;
  $effect(() => {
    const c = jeu.vue?.etat.combats?.at(-1);
    const cle = c ? `${c.instant}-${c.flotte}-${c.ruche}` : null;
    if (vu !== undefined && cle !== null && cle !== vu) untrack(() => ouvrirReplay(jeu.vue!, c!));
    vu = cle;
  });

  function message(e: MessageEvent): void {
    if (e.origin !== location.origin) return;
    if (e.data?.type === 'fermer-replay') replay.adresse = null;
    // « Rapport détaillé » (D608) : le replay se ferme sur le rapport du même combat.
    if (e.data?.type === 'rapport-replay' && replay.instant !== null) {
      replay.adresse = null;
      aller(cheminRapport(replay.instant));
    }
  }
</script>

<svelte:window onmessage={message} />

{#if replay.adresse}
  <div class="replay">
    <iframe src={replay.adresse} title="Replay de combat"></iframe>
  </div>
{/if}

<style>
  .replay {
    position: fixed;
    inset: 0;
    z-index: 200;
    background: #020409;
  }
  iframe {
    width: 100%;
    height: 100%;
    border: 0;
  }
</style>
