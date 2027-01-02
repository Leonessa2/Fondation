<script lang="ts">
  // D2061 (Preda, 31/12 : « je veux pouvoir agir réellement avec mes vraies flottes, mes vrais Robx ») : la défense de la
  // colonie, dans la scène 3D (public/combat/defense.html). Cette page lui montre la vraie base, transmet chaque geste au
  // serveur, l'un après l'autre, puis lui rend l'état que le serveur a retenu. `combat` : une vraie attaque se revoit, avec
  // les aménagements du moment.
  import { untrack } from 'svelte';
  import { agirPour, ecranDefense, jeu } from '../../lib/base.svelte';
  import { replay } from '../../lib/combat.svelte';
  import { directionsRaids } from '../../lib/menaces.svelte';
  import { campDuJoueur } from '../../lib/rapport';
  import { cheminBatiment, cheminCompagnie } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import textes from '../../textes/fr.json';
  import type { Combat } from '../../types/Combat';
  import type { OrdreTranchees } from '../../types/OrdreTranchees';

  let { combat = null }: { combat?: Combat | null } = $props();

  const t = textes.jeu.tranchees;
  let cadre = $state<HTMLIFrameElement | null>(null);
  let prete = $state(false);
  let refus = $state('');
  let effacer: ReturnType<typeof setTimeout> | undefined;
  /** Les gestes qui attendent leur tour, et combien le serveur en a traité. */
  const file: OrdreTranchees[] = [];
  let faits = 0;
  let enTrain = false;

  const adresse = $derived(`/combat/defense.html?${combat ? 'attaque-reelle' : 'vrai'}`);
  const dire = (message: object) => cadre?.contentWindow?.postMessage(JSON.parse(JSON.stringify(message)), location.origin);

  function montrer(): void {
    if (!prete) return;
    if (combat?.tranchees) {
      // Un raid : celui qui attaque voit ses troupes, celui qui défend sa colonie (D2084).
      const mene = campDuJoueur(combat) === 'assaillant';
      const nom = (mene ? combat.raid?.cible : combat.raid?.attaquant) ?? '';
      dire({ type: 'attaque-defense', scene: combat.tranchees, mx: jeu.catalogue!.tranchees.horde.munitions_x, mene, nom });
      return;
    }
    const etat = ecranDefense();
    if (etat) dire({ type: 'etat-defense', etat, faits, raids: directionsRaids() });
  }
  async function traiter(): Promise<void> {
    if (enTrain) return;
    enTrain = true;
    while (file.length > 0) {
      // Un autre geste du jeu est en route : celui-ci attend son tour.
      if (jeu.occupe) {
        await new Promise((r) => setTimeout(r, 60));
        continue;
      }
      const ordre = file.shift()!;
      const r = await agirPour({ type: 'tranchees', ...ordre });
      faits += 1;
      if (!r.ok) {
        refus = r.texte;
        clearTimeout(effacer);
        effacer = setTimeout(() => (refus = ''), 4000);
      }
    }
    enTrain = false;
    montrer();
  }
  function fermer(): void {
    replay.adresse = null;
    replay.tranchees = null;
  }
  function message(e: MessageEvent): void {
    if (e.origin !== location.origin || e.source !== cadre?.contentWindow) return;
    const m = e.data;
    if (m?.type === 'defense-prete') {
      prete = true;
      montrer();
    } else if (m?.type === 'ordre-defense' && !combat) {
      file.push(m.ordre);
      void traiter();
    } else if (m?.type === 'aller-defense') {
      fermer();
      if (m.ou === 'munitions') aller(cheminBatiment('perimetre'));
      if (m.ou === 'constructeur') {
        aller(jeu.vue?.etat.ligue === 'worker' ? cheminBatiment('chantier') : cheminCompagnie(jeu.catalogue!.flottes.tourelles.compagnie));
      }
    }
  }

  // Le chantier avance tout seul : la scène reçoit l'état du moment, de temps en temps.
  $effect(() => {
    if (combat) return;
    const battement = setInterval(() => untrack(() => !enTrain && montrer()), 5000);
    return () => {
      clearInterval(battement);
      clearTimeout(effacer);
    };
  });
</script>

<svelte:window onmessage={message} />

<div class="defense">
  <iframe bind:this={cadre} src={adresse} title={t.titre}></iframe>
  {#if refus}<p class="refus" role="status">{refus}</p>{/if}
</div>

<style>
  .defense {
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
  .refus {
    position: absolute;
    left: 50%;
    top: 64px;
    max-width: min(560px, calc(100vw - 32px));
    margin: 0;
    padding: 10px 16px;
    transform: translateX(-50%);
    border: 1px solid #ff8a5c;
    background: rgba(24, 8, 4, 0.92);
    color: #ffd9c9;
    font-size: 14px;
    text-align: center;
    pointer-events: none;
  }
</style>
