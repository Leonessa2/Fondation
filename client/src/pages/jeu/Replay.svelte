<script lang="ts">
  // Le replay d'un combat (D603), par-dessus tout le jeu. Le cadre se ferme par son bouton ✕ ou Échap.
  import { untrack } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { ouvrirReplay, replay } from '../../lib/combat.svelte';
  import { cheminRapport } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { lire } from '../../lib/rapports.svelte';
  import { auxCouleursDuJoueur } from '../../lib/replay-couleurs';
  import { attente, repliqueSuivante } from '../../lib/visio.svelte';
  import ReplayDefense from './ReplayDefense.svelte';
  import Tranchees from './Tranchees.svelte';

  // Un combat qui vient d'avoir lieu sous les yeux du joueur (une flotte envoyée attaquer arrive,
  // D606) s'ouvre tout seul. Ceux d'avant l'ouverture du jeu se revoient depuis la flotte.
  let vu: string | null | undefined = undefined;
  /** Un combat de moins de deux minutes vient d'avoir lieu sous les yeux du joueur. */
  const RECENT_S = 120;
  $effect(() => {
    const c = jeu.vue?.etat.combats?.at(-1);
    const cle = c ? `${c.instant}-${c.flotte}-${c.ruche}` : null;
    // D881 : seulement s'il vient d'avoir lieu. Une vague qui a frappé la base en l'absence du joueur n'est comptée
    // qu'à sa prochaine action (poser des robots…) : elle ne s'ouvre pas alors, elle est au journal et aux rapports.
    const recent = c !== undefined && jeu.vue !== null && jeu.vue !== undefined && jeu.vue.maintenant - c.instant <= RECENT_S;
    // D2037 : l'assaut d'un camp se regarde si on veut : son rapport attend, avec les autres.
    if (vu !== undefined && cle !== null && cle !== vu && recent && !c!.camp) untrack(() => ouvrirReplay(jeu.vue!, c!));
    vu = cle;
  });

  // D1509 : un combat revu en replay est lu : son rapport ne se réclame plus.
  $effect(() => {
    if (replay.adresse === null || replay.instant === null) return;
    const instant = replay.instant;
    untrack(() => jeu.vue && lire(jeu.vue, [instant]));
  });

  // D1354 : l’IA annonce la horde du chapitre 9 et attend : la vague passée (repoussée, ou jamais lancée), elle reprend.
  $effect(() => {
    const enRoute = jeu.vue?.etat.vague != null;
    if (jeu.vue && !enRoute && attente() === 'combat') untrack(() => repliqueSuivante());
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

<!-- D1430 : [Échap] ferme aussi quand le jeu, et non le cadre, a le clavier. -->
<svelte:window onmessage={message} onkeydown={(e) => e.key === 'Escape' && (replay.adresse = null)} />

{#if replay.adresse && replay.tranchees}
  {#key replay.tranchees}<Tranchees combat={replay.tranchees === 'chantier' ? null : replay.tranchees} />{/key}
{:else if replay.adresse && replay.defense}
  {#key replay.adresse}<ReplayDefense combat={replay.defense} adresse={replay.adresse} />{/key}
{:else if replay.adresse}
  <div class="replay">
    <iframe src={replay.adresse} title="Replay de combat" onload={(e) => auxCouleursDuJoueur(e.currentTarget as HTMLIFrameElement, replay.subi)}></iframe>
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
