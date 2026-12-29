<script lang="ts">
  // D1351 : chaque chapitre de la prise en main se termine sur une victoire (audit : « une victoire par chapitre »).
  // Un bandeau dit ce que le joueur vient d'accomplir et ce qui vient ensuite ; il s'efface seul. À la sortie de la
  // prise en main, une carte reste à l'écran jusqu'au clic. Rien quand on passe la prise en main, ni au chargement.
  import { untrack } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { replay } from '../../lib/combat.svelte';
  import { aide, type But, suivreCarnet, voies } from '../../lib/carnet.svelte';
  import { remplir } from '../../lib/format';
  import { lieuDe } from '../../lib/ecrans';
  import { route } from '../../lib/etat.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { ouvrirResume } from '../../lib/onglets.svelte';
  import { sonner } from '../../lib/son.svelte';
  import { attente, progression, TUTO, visio } from '../../lib/visio.svelte';
  import { lot } from '../../lib/ventes.svelte';
  import textes from '../../textes/fr.json';

  const t = textes.jeu.fin_chapitre;
  const titres: string[] = textes.jeu.tutoriel.chapitres;

  /** Le chapitre en cours (1 à 7), 8 une fois en jeu libre, 0 si la prise en main a été passée. */
  function chapitre(etape: number): number {
    if (etape >= TUTO.FINI) return 0;
    if (etape >= TUTO.LIBRE) return titres.length + 1;
    return progression(etape)?.numero ?? 1;
  }

  // D1513 : sur la carte, au téléphone, les commandes sont en haut : le bandeau se pose en bas.
  const surCarte = $derived(lieuDe(route.chemin)?.vue === 'surface');

  let vu: number | null = null;
  let fete = $state<{ numero: number; final: boolean } | null>(null);
  let minuterie: ReturnType<typeof setTimeout> | undefined;

  // D1361 : un but du carnet atteint se fête comme un chapitre.
  const tc = textes.jeu.carnet;
  let but = $state<{ buts: But[]; suite: But | null } | null>(null);
  let minuterieBut: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const vue = jeu.vue;
    if (vue === null) return;
    untrack(() => {
      const atteints = suivreCarnet(vue);
      if (atteints.length === 0) return;
      const suite = voies(vue).find((v) => v.id === atteints[0].voie)?.prochain ?? null;
      but = { buts: atteints, suite };
    });
  });
  // D1535 : un but atteint par un combat attend que son replay soit fermé : il passait dessous, sans être vu.
  $effect(() => {
    if (but === null || replay.adresse !== null) return;
    sonner('but');
    clearTimeout(minuterieBut);
    minuterieBut = setTimeout(() => (but = null), 7000);
  });

  $effect(() => {
    const etape = jeu.vue?.etat.tutoriel;
    if (etape === undefined) return;
    untrack(() => {
      const n = chapitre(etape);
      if (vu !== null && vu > 0 && n > vu) {
        const final = n > titres.length;
        const montrer = () => {
          fete = { numero: n - 1, final };
          if (final) ui.adieux = true;
          sonner('chapitre');
          if (!final) minuterie = setTimeout(() => (fete = null), 6000);
        };
        clearTimeout(minuterie);
        // D1360 : le premier chapitre finit sur la base qui se rallume : le bandeau la laisse d'abord voir.
        if (n === 2) minuterie = setTimeout(montrer, 2300);
        else montrer();
      }
      vu = n;
    });
  });

  /** D1459 : la carte finale mène au Résumé : le carnet y attend. */
  function jouer(): void {
    fete = null;
    ouvrirResume();
    depart = route.chemin;
  }

  // D2006 : le premier pas en jeu libre : le colon quitte le Résumé, les badges gagnés peuvent se montrer.
  let depart = $state<string | null>(null);
  $effect(() => {
    if (depart === null || route.chemin === depart) return;
    depart = null;
    ui.adieux = false;
  });

  // D2006 : dans la colonne de droite, le bandeau s'efface devant un panneau ouvert ou un choix à faire.
  const gene = $derived(
    !ui.etroit && (ui.selection !== null || ui.offre !== null || ui.mission !== null || lot.ouvert || (attente()?.startsWith('choix:') ?? false)),
  );
</script>

<!-- D1432 : la carte finale se ferme aussi au clavier. -->
<svelte:window onkeydown={(e) => e.key === 'Escape' && fete?.final && jouer()} />

<!-- D1353 : la carte finale attend la dernière réplique de l’IA (ses adieux d’abord). -->
{#if fete && (fete.final ? visio.file.length <= 1 : !gene)}
  {@const f = fete}
  <div class="fete" class:bas={surCarte} class:chapitre={!f.final} class:final={f.final} role="status" aria-live="polite">
    <span class="eclat" aria-hidden="true"></span>
    <p class="numero">{remplir(t.termine, { n: f.numero, total: titres.length })}</p>
    <h2>{titres[f.numero - 1]}</h2>
    <p class="acquis">{t.acquis[f.numero - 1]}</p>
    {#if f.final}
      <p class="texte">{t.final_texte}</p>
      <button class="btn plein" onclick={jouer}>{t.final_bouton} <kbd>[Échap]</kbd></button>
    {:else}
      <p class="suite">{remplir(t.suite, { titre: titres[f.numero] })}</p>
    {/if}
  </div>
{/if}

{#if but && !fete && replay.adresse === null}
  <div class="fete" class:bas={surCarte} role="status" aria-live="polite">
    <span class="eclat" aria-hidden="true"></span>
    <p class="numero">{tc.atteint}</p>
    {#each but.buts as b (b.id)}
      <p class="acquis fort">{b.nom}</p>
      {#if aide(b) !== ''}<p class="verse">{remplir((jeu.vue?.etat.primes_dues?.aide_capitale ?? 0) > 0 ? tc.a_venir : tc.verse, { aide: aide(b) })}</p>{/if}
    {/each}
    <p class="suite">{but.suite ? remplir(tc.ensuite, { but: but.suite.nom }) : tc.voie_finie}</p>
  </div>
{/if}

<style>
  .verse {
    margin-top: 4px;
    color: #ffd27a;
  }
  .fort {
    font-size: 18px;
    color: #e6f1ff;
  }
  .fete {
    position: fixed;
    z-index: 120;
    /* D1360 : sous la barre des bâtiments, que le joueur doit pouvoir lire. */
    top: 136px;
    left: 50%;
    width: min(520px, calc(100vw - 32px));
    transform: translateX(-50%);
    padding: 16px 22px 16px;
    box-sizing: border-box;
    text-align: center;
    background: linear-gradient(180deg, #081e34, #040c18);
    border: 1px solid rgba(67, 209, 255, 0.55);
    box-shadow:
      0 0 0 1px rgba(67, 209, 255, 0.12),
      0 18px 60px rgba(0, 0, 0, 0.6),
      0 0 46px rgba(67, 209, 255, 0.25);
    color: #e6f1ff;
    overflow: hidden;
    pointer-events: none;
    animation: entree 0.55s cubic-bezier(0.2, 1.3, 0.4, 1) both;
  }
  /* D1369, D1535 : sur PC, un chapitre fini comme un but atteint se dit dans la colonne de droite, au-dessus de l'avis du
     moment : il ne cache rien de la page. */
  @media (min-width: 901px) {
    .fete:not(.final) {
      top: auto;
      bottom: 112px;
      left: auto;
      right: 14px;
      width: 270px;
      padding: 14px 16px;
      transform: none;
      animation-name: entree-colonne;
    }
    .fete.chapitre h2 {
      font-size: 20px;
      letter-spacing: 0.06em;
    }
    .fete.chapitre .acquis {
      font-size: 13px;
    }
    .fete:not(.final) .fort {
      font-size: 16px;
    }
  }
  @keyframes entree-colonne {
    from {
      opacity: 0;
      transform: translateX(24px);
    }
  }
  .fete.final {
    top: 50%;
    transform: translate(-50%, -50%);
    padding: 26px 28px 24px;
    pointer-events: auto;
    animation-name: entree-final;
  }
  /* Un trait de lumière qui traverse le bandeau à son arrivée. */
  .eclat {
    position: absolute;
    inset: 0;
    background: linear-gradient(105deg, transparent 35%, rgba(120, 220, 255, 0.35) 50%, transparent 65%);
    transform: translateX(-100%);
    animation: balayage 1.2s ease-out 0.35s both;
  }
  .numero {
    margin: 0 0 4px;
    font: 700 11px var(--titre);
    letter-spacing: 0.32em;
    text-transform: uppercase;
    color: #5fe0a0;
  }
  h2 {
    margin: 0 0 6px;
    font: 700 26px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    text-shadow: 0 0 24px rgba(67, 209, 255, 0.35);
  }
  .final h2 {
    font-size: 34px;
  }
  .acquis {
    margin: 0 0 8px;
    font-size: 14px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .texte {
    margin: 4px 0 16px;
    font-size: 14px;
    line-height: 1.5;
    color: #c9dbef;
  }
  .suite {
    margin: 0;
    font: 700 11px var(--titre);
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  kbd {
    margin-left: 8px;
    font: inherit;
    opacity: 0.7;
  }
  @media (max-width: 900px) {
    .numero,
    .suite {
      font-size: 12px;
      letter-spacing: 0.12em;
    }
    /* D1367 : sous la rangée des lieux et les onglets, où se trouve souvent le geste suivant. */
    .fete:not(.final) {
      top: 208px;
    }
    .fete.bas:not(.final) {
      top: auto;
      bottom: 84px;
    }
    /* D1464 : au téléphone, le chapitre fini tient en trois lignes : il cache le moins possible de la page. */
    /* D1580 : il se pose sur le nom de la base, en haut, et non plus sur le titre de la page et ses boutons. */
    .fete.chapitre,
    .fete.chapitre.bas {
      top: 4px;
      bottom: auto;
      padding: 6px 14px;
    }
    .fete.chapitre h2 {
      margin: 0;
      font-size: 18px;
      line-height: 1.2;
      letter-spacing: 0.08em;
    }
    .fete.chapitre .numero {
      margin: 0;
    }
    .fete.chapitre .acquis {
      display: none;
    }
    .fete.chapitre .suite {
      display: none;
    }
    .fete.final {
      max-height: calc(100dvh - 24px);
      overflow-y: auto;
    }
    .final .btn {
      min-height: 44px;
    }
    kbd {
      display: none;
    }
  }
  /* D1518 : téléphone couché, le bandeau se posait sur le bouton à toucher : il tient dans l'en-tête, avant le portrait. */
  @media (max-height: 480px) and (min-width: 600px) and (max-width: 900px) {
    .fete.chapitre:not(.final),
    .fete:not(.chapitre):not(.final) {
      top: 58px;
      bottom: auto;
      left: auto;
      right: 82px;
      width: 270px;
      transform: none;
      animation-name: entree-colonne;
    }
    .fete.chapitre:not(.final) {
      top: 3px;
      right: 62px;
      width: 250px;
      padding: 5px 10px;
    }
    .fete.chapitre:not(.final) .numero {
      margin: 0;
      letter-spacing: 0.06em;
    }
    .fete.chapitre:not(.final) h2 {
      margin: 0;
      font-size: 17px;
      line-height: 1.15;
    }
    .fete.chapitre:not(.final) .acquis {
      display: none;
    }
  }
  @keyframes entree {
    from {
      opacity: 0;
      transform: translate(-50%, -16px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: translate(-50%, 0) scale(1);
    }
  }
  @keyframes entree-final {
    from {
      opacity: 0;
      transform: translate(-50%, -50%) scale(0.92);
    }
    to {
      opacity: 1;
      transform: translate(-50%, -50%) scale(1);
    }
  }
  @keyframes balayage {
    to {
      transform: translateX(100%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .fete,
    .eclat {
      animation: none;
    }
    .eclat {
      display: none;
    }
  }
</style>
