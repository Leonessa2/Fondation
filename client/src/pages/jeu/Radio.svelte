<script lang="ts">
  // Le Canal Radio (maquette CanalRadio) : le journal de la base, noté par le moteur même hors
  // connexion (D610), et ce que le joueur a fait pendant la session. Le tchat entre colons arrivera plus tard.
  import { contenuCargo, jeu, marquerLu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { lire, type Ligne } from '../../lib/journal';
  import Lien from '../../lib/Lien.svelte';
  import { nombre, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const prixFormat = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 2 });
  const etape = $derived(vue.etat.tutoriel);
  const viser = $derived(etape === TUTO.OUVRIR_RADIO && pret());

  const t = textes.jeu.radio;
  const heure = new Intl.DateTimeFormat('fr-FR', { hour: '2-digit', minute: '2-digit' });
  const jour = new Intl.DateTimeFormat('fr-FR', { day: '2-digit', month: '2-digit' });
  /** L'heure d'un message ; un autre jour qu'aujourd'hui, la date avant (D610). */
  function quand(instant: number): string {
    const d = new Date(instant * 1000);
    const memeJour = jour.format(d) === jour.format(new Date(vue.maintenant * 1000));
    return memeJour ? heure.format(d) : `${jour.format(d)} ${heure.format(d)}`;
  }

  // L'IA montre d'abord la ligne de la commande : le canal ne se referme qu'ensuite (D538).
  const retenu = $derived(etape === TUTO.FERMER_RADIO && !pret());
  function fermer() {
    if (!retenu) ui.radio = false;
  }

  // Ce qui est affiché est lu.
  $effect(() => {
    if (ui.radio && jeu.non_lus > 0) marquerLu();
  });

  /** Le journal du moteur et celui de la session, du plus récent au plus ancien. */
  const fil = $derived.by((): Ligne[] => {
    const base = (vue.etat.journal ?? []).map((m) => lire(vue, m));
    const session = jeu.journal.map((m): Ligne => ({
      instant: m.instant,
      source: '',
      ton: m.genre === 'erreur' ? 'alerte' : 'ok',
      texte: m.texte,
    }));
    return [...base, ...session].sort((a, b) => b.instant - a.instant).slice(0, 80);
  });
</script>

{#if ui.radio}
  {#if ui.etroit}
    <button class="fond" aria-label={t.fermer} onclick={fermer}></button>
  {/if}
  <section class="radio" class:tiroir={ui.etroit} aria-label={t.titre}>
    <header>
      <h2>{t.titre}</h2>
      <span class="direct"><span class="point"></span>{t.direct}</span>
      <button
        class="replier"
        class:clignote={etape === TUTO.FERMER_RADIO && pret()}
        aria-label={t.fermer}
        disabled={retenu}
        onclick={fermer}
      >
        <Icone trace={ui.etroit ? SIGNES.croix : SIGNES.gauche} taille={18} />
      </button>
    </header>
    <p class="frequence">{t.frequence}</p>

    <ol class="messages">
      <!-- Les commandes en cours : chaque communication avec une compagnie est consignée ici. -->
      {#each vue.etat.commandes as c (c.depart + c.objet)}
        <li class="commande" class:pulse={etape === TUTO.OUVRIR_RADIO || (etape === TUTO.FERMER_RADIO && !pret())}>
          <span class="quand">{quand(c.depart)}</span>
          {c.compagnie === 'repair' ? remplir(t.commande_repair, { points: nombre(c.quantite) }) : c.lignes.length > 1 ? remplir(c.achat ? t.commande_panier : t.commande_lot, {
            compagnie: compagnies[c.compagnie]?.nom ?? c.compagnie,
            contenu: contenuCargo(c.lignes),
            tx: nombre(c.achat ? c.brut_tx + c.taxe_tx + c.course_tx : c.brut_tx),
          }) : c.achat ? remplir(t.commande_achat, {
            compagnie: compagnies[c.compagnie]?.nom ?? c.compagnie,
            quantite: quantiteCourte(c.objet, c.quantite),
            objet: nomObjet(c.objet).toLowerCase(),
            tx: nombre(c.brut_tx + c.taxe_tx + c.course_tx),
          }) : remplir(t.commande, {
            compagnie: compagnies[c.compagnie]?.nom ?? c.compagnie,
            quantite: nombre(c.quantite),
            objet: nomObjet(c.objet).toLowerCase(),
            taux: prixFormat.format(c.quantite > 0 ? c.brut_tx / c.quantite : 0),
          })}
          <span class="route">
            {c.scripte ? t.en_cours : remplir(t.en_route, { temps: rebours(Math.max(0, c.arrivee - vue.maintenant)) })}
          </span>
        </li>
      {/each}
      {#each fil as message, i (i)}
        <li class:erreur={message.ton === 'alerte'} class:info={message.ton === 'info'}>
          <span class="quand">{quand(message.instant)}</span>
          {#if message.source}<b class="source">{message.source}</b>{/if}
          {message.texte}
          {#if message.lien}<Lien vers={message.lien.chemin} classe="aller">{message.lien.libelle} ›</Lien>{/if}
        </li>
      {:else}
        {#if vue.etat.commandes.length === 0}<li class="silence">{t.vide}</li>{/if}
      {/each}
    </ol>
  </section>
{:else if !ui.etroit}
  <button class="languette" class:jaune={viser} aria-label={t.ouvrir} onclick={() => (ui.radio = true)}>
    <Icone trace={SIGNES.radio} taille={18} />
    {#if jeu.non_lus > 0}<span class="badge">{jeu.non_lus > 9 ? '9+' : jeu.non_lus}</span>{/if}
    <span class="vertical">{t.titre}</span>
  </button>
{/if}

<style>
  /* En bleu : le jaune est réservé à ce que la prise en main demande de cliquer (D538). */
  .messages .commande {
    border-left-color: #43d1ff;
  }
  .route {
    display: block;
    margin-top: 3px;
    color: #43d1ff;
    font: 700 11px var(--mono);
  }
  .radio {
    position: relative;
    z-index: 5;
    flex: none;
    width: 300px;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: rgba(2, 6, 14, 0.72);
    backdrop-filter: blur(14px);
    border-right: 1px solid rgba(120, 190, 255, 0.12);
  }
  .radio.tiroir {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    z-index: 50;
    width: min(320px, 88vw);
    background: rgba(2, 6, 14, 0.97);
    box-shadow: 12px 0 40px rgba(0, 0, 0, 0.7);
  }
  .fond {
    position: absolute;
    inset: 0;
    z-index: 49;
    border: 0;
    background: rgba(0, 0, 0, 0.55);
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 8px 4px 14px;
  }
  h2 {
    font-size: 15px;
    letter-spacing: 4px;
  }
  .direct {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #5fe0a0;
  }
  .point {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #5fe0a0;
    animation: pouls 1.6s ease-in-out infinite;
  }
  @keyframes pouls {
    50% {
      opacity: 0.3;
    }
  }
  .replier {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    margin-left: auto;
    border: 0;
    background: transparent;
    color: #8fb0d3;
    cursor: pointer;
  }
  .replier:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .replier:hover:not(:disabled) {
    color: #43d1ff;
  }
  .frequence {
    padding: 0 14px 10px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font: 11px var(--mono);
    color: #6f88ad;
  }
  .messages {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px 12px 12px 14px;
  }
  .messages li {
    padding: 3px 0 3px 9px;
    border-left: 2px solid #5fe0a0;
    font: 12px/1.5 var(--mono);
    color: #c9dbef;
    overflow-wrap: anywhere;
  }
  .messages li.erreur {
    border-left-color: #ffb547;
    color: #ffcf7a;
  }
  .messages li.silence {
    border-left-color: rgba(120, 190, 255, 0.25);
    color: #6f88ad;
  }
  .quand {
    margin-right: 6px;
    color: #6f88ad;
  }
  /* La source et le bouton qui mène où agir (maquette CanalRadio, D610). */
  .source {
    margin-right: 6px;
    font: 700 12px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .messages li.info {
    border-left-color: #43d1ff;
  }
  .messages :global(.aller) {
    display: inline-block;
    margin-left: 6px;
    font: 700 11px var(--titre);
    letter-spacing: 1px;
    color: #43d1ff;
    text-transform: uppercase;
    white-space: nowrap;
  }

  /* Replié : une languette sur le bord gauche. */
  .languette {
    position: relative;
    z-index: 5;
    flex: none;
    width: 36px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 14px 0;
    border: 0;
    border-right: 1px solid rgba(120, 190, 255, 0.12);
    background: rgba(2, 6, 14, 0.72);
    backdrop-filter: blur(14px);
    color: #9fdcff;
    cursor: pointer;
  }
  /* Prise en main : la barre s'allume en jaune par intermittence pour se faire remarquer. */
  .languette.jaune {
    animation: appel 1.1s ease-in-out infinite;
  }
  @keyframes appel {
    50% {
      background: rgba(255, 196, 20, 0.85);
      box-shadow: 0 0 22px rgba(255, 196, 20, 0.6);
    }
  }
  .commande.pulse {
    animation: battement 2.6s ease-in-out infinite;
  }
  @keyframes battement {
    50% {
      background: rgba(67, 209, 255, 0.16);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .languette.jaune {
      animation: none;
      background: rgba(255, 196, 20, 0.6);
    }
    .commande.pulse {
      animation: none;
      background: rgba(67, 209, 255, 0.12);
    }
  }
  .languette:hover {
    background: rgba(67, 209, 255, 0.1);
  }
  .vertical {
    writing-mode: vertical-rl;
    transform: rotate(180deg);
    font: 700 11px var(--titre);
    letter-spacing: 4px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .badge {
    min-width: 18px;
    height: 18px;
    padding: 0 4px;
    border-radius: 9px;
    background: #ffb547;
    color: #03101c;
    font: 11px/18px var(--mono);
    text-align: center;
  }
</style>
