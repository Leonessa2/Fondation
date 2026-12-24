<script lang="ts">
  // D1352 : le prologue imaginé par Preda, avant la création de la base.
  //  1. Une porte de saut s'active, le vaisseau prison en sort.
  //  2. Le colon signe sa fiche de sortie (dossier militaire) : nom, âge (18 à 60 ans), biographie.
  //  3. Il entre dans une capsule, qui se referme (on ne voit jamais son visage).
  //  4. Depuis le hublot du vaisseau, il choisit la planète où il sera largué.
  //  5. Tir de la capsule ; elle s'écrase au pied d'un Superviseur.
  // Les plans 1, 3 et 5 seront des vidéos de Preda : déposées dans `src/videos/prologue/` sous les noms porte, capsule et
  // tir (.mp4 ou .webm), elles remplacent d'elles-mêmes les images provisoires. La fiche et le choix de la planète sont
  // interactifs. Rien n'est envoyé au serveur avant « Larguer la capsule » ; un refus (nom pris, planète pleine) ramène à
  // l'écran fautif.
  import { onMount } from 'svelte';
  import { api, ErreurApi, texteErreur } from '../../lib/api';
  import { remplir } from '../../lib/format';
  import { nomVille } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { Peuplement } from '../../types/Peuplement';
  import porte from '../../images/nef_ravitailleur.webp';
  import hangar from '../../images/nef_porte_vaisseaux.webp';
  import commandement from '../../images/ban_commandement.webp';
  import superviseur from '../../images/sup_tour.webp';
  import teide from '../../images/planetes/teide.webp';
  import aliare from '../../images/planetes/aliare.webp';
  import celean from '../../images/planetes/celean.webp';

  let {
    pseudo,
    planeteProposee,
    fin,
    passer,
  }: { pseudo: string; planeteProposee?: string; fin: (nom: string) => void; passer: () => void } = $props();

  const t = textes.jeu.prologue;
  const noms = textes.jeu.planetes as Record<string, string>;
  const objets = textes.jeu.objets as Record<string, string>;
  const descriptions = textes.inscription.planetes as Record<string, string>;
  const CARTES: Record<string, string> = { teide, aliare, celean };
  const PLANETES = ['teide', 'aliare', 'celean'];

  // Les vidéos de Preda, si elles sont là.
  const videos = import.meta.glob<string>('../../videos/prologue/*.{mp4,webm}', {
    eager: true,
    query: '?url',
    import: 'default',
  });
  function video(nom: string): string | undefined {
    return Object.entries(videos).find(([chemin]) => chemin.split('/').pop()?.startsWith(nom + '.'))?.[1];
  }

  type Plan = 'porte' | 'fiche' | 'capsule' | 'planete' | 'tir';
  let plan = $state<Plan>('porte');

  // La fiche.
  // svelte-ignore state_referenced_locally
  let nom = $state(pseudo);
  let age = $state(30);
  let biographie = $state('');
  const BIO_MAX = 500;
  let erreurFiche = $state('');

  // La planète.
  // svelte-ignore state_referenced_locally
  let rang = $state(Math.max(0, PLANETES.indexOf(planeteProposee ?? '')));
  let peuplement = $state<Peuplement | null>(null);
  let erreurPlanete = $state('');
  let envoi = $state(false);
  const choisie = $derived(PLANETES[rang]);
  const infos = $derived(peuplement?.planetes.find((p) => p.id === choisie));
  const pleine = $derived(infos !== undefined && !infos.accueille);

  /** D1432 : le peuplement n'a pas pu être lu ; le joueur le sait et peut le redemander. */
  let sansPeuplement = $state(false);
  /** D1432 : le largage est définitif (on ne change plus de planète) : il se confirme. */
  let sur = $state(false);
  function lirePeuplement() {
    sansPeuplement = false;
    api.peuplement().then(
      (p) => {
        peuplement = p;
        // Proposer d'abord une planète qui accueille.
        if (p.planetes.some((x) => x.id === choisie && !x.accueille)) {
          const libre = PLANETES.findIndex((id) => p.planetes.some((x) => x.id === id && x.accueille));
          if (libre >= 0) rang = libre;
        }
      },
      () => (sansPeuplement = true),
    );
  }
  onMount(lirePeuplement);

  // Les plans sans geste avancent seuls (ou à la fin de leur vidéo).
  const DUREES: Partial<Record<Plan, number>> = { porte: 7000, capsule: 5200, tir: 5600 };
  const SUIVANT: Partial<Record<Plan, Plan>> = { porte: 'fiche', capsule: 'planete' };
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const p = plan;
    clearTimeout(minuterie);
    const duree = DUREES[p];
    if (duree === undefined || video(p)) return;
    minuterie = setTimeout(() => avancer(p), duree);
    return () => clearTimeout(minuterie);
  });
  function avancer(depuis: Plan) {
    if (plan !== depuis) return;
    if (depuis === 'tir') fin(nom.trim());
    else plan = SUIVANT[depuis] ?? plan;
  }

  function signer(e: SubmitEvent) {
    e.preventDefault();
    erreurFiche = '';
    const n = nom.trim();
    if (!/^[\p{L}\p{N}_-]{3,20}$/u.test(n)) {
      erreurFiche = textes.erreurs.pseudo_invalide;
      return;
    }
    plan = 'capsule';
  }

  function changer(pas: number) {
    rang = (rang + pas + PLANETES.length) % PLANETES.length;
    erreurPlanete = '';
    sur = false;
  }

  async function larguer() {
    if (envoi || pleine) return;
    if (!sur) {
      sur = true;
      return;
    }
    sur = false;
    envoi = true;
    erreurPlanete = '';
    try {
      await api.signerFiche({
        nom: nom.trim(),
        age,
        planete: choisie,
        ...(biographie.trim() ? { biographie: biographie.trim() } : {}),
      });
      plan = 'tir';
    } catch (err) {
      const code = err instanceof ErreurApi ? err.code : '';
      if (code === 'pseudo_pris' || code === 'pseudo_invalide' || code === 'age_invalide' || code === 'biographie_trop_longue') {
        erreurFiche = texteErreur(err);
        plan = 'fiche';
      } else {
        erreurPlanete = texteErreur(err);
      }
    } finally {
      envoi = false;
    }
  }

  function touche(e: KeyboardEvent) {
    if (plan === 'planete') {
      if (e.key === 'ArrowLeft') changer(-1);
      else if (e.key === 'ArrowRight') changer(1);
      else if (e.key === 'Escape' && sur) sur = false;
      else if (e.key === 'Escape' && !envoi) plan = 'fiche';
    } else if ((plan === 'porte' || plan === 'capsule') && (e.key === 'Escape' || e.key === 'Enter')) {
      e.preventDefault();
      avancer(plan);
    }
  }
</script>

<svelte:window onkeydown={touche} />

<div class="prologue" role="dialog" aria-modal="true" aria-label={t.titre}>
  {#key plan}
    <div class="plan p-{plan}">
      {#if plan === 'porte' || plan === 'capsule' || plan === 'tir'}
        {@const v = video(plan)}
        {#if v}
          <!-- svelte-ignore a11y_media_has_caption -->
          <video src={v} autoplay muted playsinline onended={() => avancer(plan)}></video>
        {:else}
          <img class="fond" src={plan === 'porte' ? porte : plan === 'capsule' ? hangar : superviseur} alt="" />
          {#if plan === 'porte'}<span class="eclair-porte" aria-hidden="true"></span>{/if}
          {#if plan === 'capsule'}<span class="porte-g" aria-hidden="true"></span><span class="porte-d" aria-hidden="true"></span>{/if}
          {#if plan === 'tir'}<span class="trainee" aria-hidden="true"></span><span class="impact" aria-hidden="true"></span>{/if}
        {/if}
        <span class="voile" aria-hidden="true"></span>
        <p class="legende">{t[plan]}</p>
        {#if plan !== 'tir'}
          <button class="passer" onclick={() => avancer(plan)}>{t.passer} <kbd>[Échap]</kbd></button>
        {/if}
      {:else if plan === 'fiche'}
        <img class="fond flou" src={commandement} alt="" />
        <span class="voile" aria-hidden="true"></span>
        <p class="legende haut">{t.fiche_legende}</p>
        <form class="fiche" onsubmit={signer}>
          <header>
            <p class="cachet">{t.fiche_cachet}</p>
            <h1>{t.fiche_titre}</h1>
            <p class="sous">{t.fiche_sous}</p>
          </header>
          <label class="champ">
            <span>{t.nom}</span>
            <input bind:value={nom} maxlength="20" minlength="3" autocomplete="off" required />
            <small>{t.nom_aide}</small>
          </label>
          <label class="champ">
            <span>{t.age} <b>{remplir(t.age_valeur, { age })}</b></span>
            <input type="range" min="18" max="60" bind:value={age} />
          </label>
          <label class="champ">
            <span>{t.biographie} <i>{t.facultatif}</i></span>
            <textarea bind:value={biographie} maxlength={BIO_MAX} rows="4" placeholder={t.biographie_aide}></textarea>
            <small class="compte">{biographie.length} / {BIO_MAX}</small>
          </label>
          {#if erreurFiche}<p class="erreur" role="alert">{erreurFiche}</p>{/if}
          <button class="btn plein" type="submit">{t.signer}</button>
        </form>
      {:else}
        <div class="espace" aria-hidden="true"></div>
        {#key choisie}
          <div class="sphere" style:background-image={`url(${CARTES[choisie]})`} aria-hidden="true"></div>
        {/key}
        <span class="hublot" aria-hidden="true"></span>
        <p class="legende haut">{t.planete_legende}</p>
        <div class="choix">
          <button class="fleche" onclick={() => changer(-1)} aria-label={t.precedente}>‹</button>
          <div class="fiche-planete">
            <h2>{noms[choisie]}</h2>
            <p>{descriptions[choisie]}</p>
            {#if infos}
              <p class="colons" class:pleine>
                {pleine ? t.pleine : remplir(infos.colons === 1 ? t.colon : t.colons, { n: infos.colons })}
              </p>
              {#if infos.arrivee}
                <!-- D1478 : le choix est définitif : ce qui entourera la base, planète par planète. D1578 : et le minerai qu’elle seule possède. -->
                <dl class="autour">
                  <div>
                    <dt>{remplir(t.arrivee_ville, { nom: nomVille(infos.arrivee.ville) })}</dt>
                    <dd>{remplir(t.arrivee_km, { km: infos.arrivee.ville_km })}</dd>
                  </div>
                  <div>
                    <dt>{t.arrivee_superviseur}</dt>
                    <dd>{remplir(t.arrivee_km, { km: infos.arrivee.superviseur_km })}</dd>
                  </div>
                  <div>
                    <dt>{t.exotique}</dt>
                    <dd>{objets[infos.arrivee.exotique] ?? infos.arrivee.exotique}</dd>
                  </div>
                </dl>
              {/if}
            {:else if sansPeuplement}
              <button class="relire" onclick={lirePeuplement}>{t.sans_peuplement} · {textes.jeu.reessayer}</button>
            {/if}
          </div>
          <button class="fleche" onclick={() => changer(1)} aria-label={t.suivante}>›</button>
        </div>
        {#if erreurPlanete}<p class="erreur centre" role="alert">{erreurPlanete}</p>{/if}
        <button class="btn plein larguer" onclick={larguer} disabled={envoi || pleine}>{sur ? t.larguer_sur : t.larguer}</button>
        <!-- D1432 : corriger sa fiche avant le largage, sans attendre un refus. -->
        <button class="passer-tout retour" onclick={() => (plan = 'fiche')} disabled={envoi}>{t.retour_fiche} <kbd>[Échap]</kbd></button>
      {/if}
    </div>
  {/key}
  <span class="bandes" aria-hidden="true"></span>
  <!-- Preda, 20/12 : le prologue se passe d’un clic. Sans fiche, la base va sur la planète proposée (D1141). -->
  {#if plan !== 'tir'}<button class="passer-tout" onclick={passer}>{planeteProposee && noms[planeteProposee] ? remplir(t.passer_vers, { planete: noms[planeteProposee] }) : t.passer_tout}</button>{/if}
</div>

<style>
  .prologue {
    position: fixed;
    inset: 0;
    z-index: 210;
    background: #000;
    color: #e6f1ff;
    overflow: hidden;
  }
  .plan {
    position: absolute;
    inset: 0;
    animation: fondu 1s ease both;
  }
  @keyframes fondu {
    from {
      opacity: 0;
    }
  }
  .fond,
  video {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .fond {
    animation: approche 8s ease-out forwards;
  }
  .fond.flou {
    filter: blur(6px) brightness(0.45);
    transform: scale(1.08);
    animation: none;
  }
  @keyframes approche {
    from {
      transform: scale(1.03);
    }
    to {
      transform: scale(1.18);
    }
  }
  .voile {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background:
      radial-gradient(ellipse at 50% 45%, transparent 35%, rgba(0, 0, 0, 0.8) 100%),
      linear-gradient(to top, rgba(0, 0, 0, 0.85) 0%, transparent 45%);
  }
  .bandes {
    position: absolute;
    inset: 0;
    pointer-events: none;
    box-shadow:
      inset 0 6vh 0 #000,
      inset 0 -6vh 0 #000;
  }
  .legende {
    position: absolute;
    left: 8vw;
    right: 8vw;
    bottom: 14vh;
    margin: 0;
    max-width: 40ch;
    font: 400 clamp(17px, 2.1vw, 24px) / 1.4 var(--corps);
    text-shadow: 0 2px 12px rgba(0, 0, 0, 0.9);
    animation: monte 1s ease 0.5s both;
  }
  .legende.haut {
    top: calc(6vh + 22px);
    bottom: auto;
    left: 0;
    right: 0;
    max-width: none;
    text-align: center;
    font: 700 13px var(--titre);
    letter-spacing: 0.3em;
    text-transform: uppercase;
    color: #43d1ff;
  }
  /* `translate` et non `transform` : la fiche garde son centrage, elle ne glisse plus en diagonale. */
  @keyframes monte {
    from {
      opacity: 0;
      translate: 0 10px;
    }
  }
  .passer {
    position: absolute;
    right: 4vw;
    bottom: calc(6vh + 12px);
    padding: 8px 14px;
    border: 1px solid rgba(120, 190, 255, 0.35);
    background: rgba(2, 6, 14, 0.6);
    color: #c9dbef;
    font: 700 12px var(--titre);
    letter-spacing: 0.2em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .passer kbd,
  .retour kbd {
    margin-left: 6px;
    font: inherit;
    color: #8fa6bf;
  }

  .passer-tout {
    position: absolute;
    top: calc(6vh + 14px);
    right: 4vw;
    z-index: 5;
    padding: 6px 12px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(2, 6, 14, 0.5);
    color: #8fa6bf;
    font: 700 12px var(--titre);
    letter-spacing: 0.2em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .passer-tout.retour {
    right: auto;
    left: 4vw;
  }
  .relire {
    min-height: 44px;
    border: 0;
    background: none;
    color: #ffb547;
    font: 400 14px var(--corps);
    text-decoration: underline;
    cursor: pointer;
  }
  .passer-tout:hover {
    color: #fff;
    border-color: #43d1ff;
  }

  /* 1. La porte de saut : un anneau de lumière qui s'ouvre avant que le vaisseau n'apparaisse. */
  .eclair-porte {
    position: absolute;
    left: 50%;
    top: 42%;
    width: 60vmin;
    height: 60vmin;
    border-radius: 50%;
    transform: translate(-50%, -50%) scale(0.2);
    background: radial-gradient(circle, rgba(200, 240, 255, 0.95) 0%, rgba(67, 209, 255, 0.55) 30%, transparent 65%);
    mix-blend-mode: screen;
    animation: porte 3.2s ease-out forwards;
    pointer-events: none;
  }
  @keyframes porte {
    0% {
      opacity: 0;
      transform: translate(-50%, -50%) scale(0.1);
    }
    30% {
      opacity: 1;
      transform: translate(-50%, -50%) scale(1.1);
    }
    100% {
      opacity: 0;
      transform: translate(-50%, -50%) scale(2.4);
    }
  }
  .p-porte .fond {
    animation:
      apparition-vaisseau 1.6s ease-out 0.9s both,
      approche 8s ease-out forwards;
  }
  @keyframes apparition-vaisseau {
    from {
      opacity: 0;
      filter: brightness(3) blur(8px);
    }
  }

  /* 3. La capsule se referme : deux battants qui glissent jusqu'au noir. */
  .porte-g,
  .porte-d {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 51%;
    background: linear-gradient(90deg, #05080d, #111820 85%, #2a3644);
    animation: 1.4s cubic-bezier(0.6, 0, 0.3, 1) 2.6s both;
    z-index: 2;
  }
  .porte-g {
    left: 0;
    animation-name: ferme-g;
  }
  .porte-d {
    right: 0;
    transform: scaleX(-1);
    animation-name: ferme-d;
  }
  @keyframes ferme-g {
    from {
      transform: translateX(-100%);
    }
  }
  @keyframes ferme-d {
    from {
      transform: scaleX(-1) translateX(-100%);
    }
  }
  .p-capsule .legende,
  .p-capsule .passer {
    z-index: 3;
  }

  /* 2. La fiche de sortie. */
  .fiche {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    width: min(480px, calc(100vw - 32px));
    max-height: calc(100dvh - 12vh - 80px);
    overflow-y: auto;
    box-sizing: border-box;
    padding: 22px 26px 24px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    background: linear-gradient(180deg, rgba(14, 22, 30, 0.97), rgba(6, 10, 16, 0.97));
    border: 1px solid rgba(120, 190, 255, 0.3);
    box-shadow: 0 24px 80px rgba(0, 0, 0, 0.7);
    animation: monte 0.8s ease 0.3s both;
  }
  .fiche header {
    border-bottom: 1px dashed rgba(120, 190, 255, 0.3);
    padding-bottom: 12px;
  }
  .cachet {
    margin: 0 0 4px;
    font: 700 12px var(--titre);
    letter-spacing: 0.3em;
    text-transform: uppercase;
    color: #e08a3c;
  }
  .fiche h1 {
    margin: 0;
    font: 700 24px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .sous {
    margin: 4px 0 0;
    font-size: 13px;
    color: #8fb0d3;
  }
  .champ {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .champ > span {
    font: 700 12px var(--titre);
    letter-spacing: 0.2em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .champ b {
    margin-left: 8px;
    color: #e6f1ff;
    letter-spacing: 0.05em;
  }
  .champ i {
    margin-left: 6px;
    font-style: normal;
    color: #5f7891;
    letter-spacing: 0.1em;
  }
  .champ input:not([type='range']),
  .champ textarea {
    padding: 9px 11px;
    background: rgba(0, 0, 0, 0.4);
    border: 1px solid rgba(120, 190, 255, 0.3);
    border-bottom-color: rgba(120, 190, 255, 0.6);
    color: #e6f1ff;
    font: 400 16px var(--corps);
    resize: vertical;
  }
  .champ input:focus,
  .champ textarea:focus {
    outline: 1px solid #43d1ff;
  }
  .champ input[type='range'] {
    accent-color: #43d1ff;
  }
  .champ small {
    font-size: 12px;
    color: #5f7891;
  }
  .compte {
    align-self: flex-end;
  }
  .erreur {
    margin: 0;
    color: #ff8a7a;
    font-size: 14px;
  }
  .erreur.centre {
    position: absolute;
    left: 0;
    right: 0;
    bottom: calc(6vh + 84px);
    text-align: center;
  }

  /* 4. Le hublot du vaisseau prison et la planète qui tourne. */
  .espace {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(1px 1px at 12% 22%, #fff 50%, transparent 51%),
      radial-gradient(1px 1px at 78% 14%, #cfe 50%, transparent 51%),
      radial-gradient(1.5px 1.5px at 64% 72%, #fff 50%, transparent 51%),
      radial-gradient(1px 1px at 30% 82%, #9cf 50%, transparent 51%),
      radial-gradient(1px 1px at 88% 58%, #fff 50%, transparent 51%),
      radial-gradient(1px 1px at 44% 10%, #fff 50%, transparent 51%),
      radial-gradient(ellipse at 70% 30%, #0b1a33 0%, #02040a 70%);
  }
  .sphere {
    position: absolute;
    left: 50%;
    top: 46%;
    width: min(58vmin, 520px);
    aspect-ratio: 1;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    background-size: auto 100%;
    background-repeat: repeat-x;
    box-shadow:
      inset -50px -30px 90px rgba(0, 0, 0, 0.92),
      inset 12px 8px 40px rgba(255, 255, 255, 0.12),
      0 0 60px rgba(67, 209, 255, 0.28);
    animation:
      rotation 60s linear infinite,
      entree-sphere 0.9s ease both;
  }
  @keyframes rotation {
    to {
      background-position: -200% 0;
    }
  }
  @keyframes entree-sphere {
    from {
      opacity: 0;
      transform: translate(-50%, -50%) scale(0.9);
    }
  }
  .hublot {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: radial-gradient(ellipse 62% 70% at 50% 47%, transparent 92%, rgba(0, 0, 0, 0.9) 96%);
    box-shadow: inset 0 0 120px rgba(0, 0, 0, 0.9);
  }
  .choix {
    position: absolute;
    left: 50%;
    bottom: calc(6vh + 92px);
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 18px;
    width: min(620px, calc(100vw - 24px));
  }
  .fiche-planete {
    flex: 1;
    text-align: center;
  }
  .fiche-planete h2 {
    margin: 0 0 4px;
    font: 700 clamp(30px, 5vw, 52px) / 1 var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    text-shadow: 0 0 30px rgba(67, 209, 255, 0.4);
  }
  .fiche-planete p {
    margin: 0;
    font-size: 15px;
    color: #c9dbef;
  }
  .colons {
    margin-top: 6px !important;
    font: 700 12px var(--titre) !important;
    letter-spacing: 0.2em;
    text-transform: uppercase;
    color: #5fe0a0 !important;
  }
  .autour {
    display: flex;
    justify-content: center;
    gap: 8px 28px;
    margin: 10px 0 0;
  }
  .autour dt {
    font-size: 13px;
    color: #8fb0d3;
  }
  .autour dd {
    margin: 0;
    font: 400 17px var(--mono);
    color: #e6f1ff;
  }
  .colons.pleine {
    color: #ff8a7a !important;
  }
  .fleche {
    width: 46px;
    height: 46px;
    border: 1px solid rgba(120, 190, 255, 0.4);
    background: rgba(2, 6, 14, 0.6);
    color: #e6f1ff;
    font-size: 26px;
    line-height: 1;
    cursor: pointer;
  }
  .fleche:hover {
    border-color: #43d1ff;
  }
  .larguer {
    position: absolute;
    left: 50%;
    bottom: calc(6vh + 24px);
    transform: translateX(-50%);
    min-width: 240px;
  }

  /* 5. Le tir : une traînée qui tombe, un éclair blanc à l'impact, l'image qui tremble. */
  .p-tir .fond {
    animation:
      secousse 0.5s ease-out 1.6s both,
      approche 8s ease-out forwards;
  }
  .trainee {
    position: absolute;
    left: 58%;
    top: -20%;
    width: 6px;
    height: 40%;
    background: linear-gradient(to bottom, transparent, rgba(255, 200, 120, 0.9), #fff);
    filter: blur(1px) drop-shadow(0 0 12px rgba(255, 170, 80, 0.9));
    transform: rotate(18deg);
    animation: chute 1.5s cubic-bezier(0.5, 0, 1, 1) both;
  }
  @keyframes chute {
    from {
      transform: translate(30vw, -40vh) rotate(18deg);
    }
    to {
      transform: translate(0, 70vh) rotate(18deg);
      opacity: 1;
    }
  }
  .impact {
    position: absolute;
    inset: 0;
    background: #fff;
    opacity: 0;
    animation: eclair 0.9s ease-out 1.5s both;
    pointer-events: none;
  }
  @keyframes eclair {
    0% {
      opacity: 0;
    }
    10% {
      opacity: 1;
    }
    100% {
      opacity: 0;
    }
  }
  @keyframes secousse {
    0%,
    100% {
      translate: 0 0;
    }
    20% {
      translate: -12px 8px;
    }
    40% {
      translate: 10px -6px;
    }
    60% {
      translate: -6px 4px;
    }
    80% {
      translate: 3px -2px;
    }
  }
  .p-tir .legende {
    animation-delay: 2.4s;
  }

  @media (prefers-reduced-motion: reduce) {
    .fond,
    .sphere,
    .trainee,
    .p-porte .fond,
    .p-tir .fond {
      animation: none;
    }
    .impact,
    .eclair-porte {
      display: none;
    }
  }
  /* D1432 : au téléphone, des boutons au doigt, des textes lisibles, et la légende du haut sous « Passer le prologue ». */
  @media (max-width: 900px) {
    .passer,
    .passer-tout {
      min-height: 44px;
      font-size: 12px;
      letter-spacing: 0.12em;
    }
    .legende.haut {
      top: calc(6vh + 66px);
      padding: 0 16px;
      letter-spacing: 0.2em;
    }
    .cachet,
    .champ > span,
    .colons {
      font-size: 12px !important;
    }
    .fiche {
      top: calc(6vh + 96px);
      transform: translateX(-50%);
      max-height: calc(100dvh - 12vh - 104px);
      padding: 16px 18px 18px;
      animation-name: fondu;
    }
    .champ input[type='range'] {
      height: 44px;
    }
    .btn {
      min-height: 44px;
    }
  }
  /* D1478 : sur PC, la planète laisse la place aux lignes sous son nom. */
  @media (min-width: 701px) {
    .sphere {
      top: 39%;
      width: min(50vmin, 520px);
    }
  }
  @media (max-width: 700px) {
    .passer kbd,
    .retour kbd {
      display: none;
    }
    .choix {
      gap: 8px;
    }
  }
</style>
