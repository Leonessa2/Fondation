<script lang="ts">
  // D2049 : la modération, à son adresse (/moderation), hors du jeu : les messages signalés, et ce qu'on y répond. Elle sert
  // aussi d'onglet au panneau d'essai.
  import { api, texteErreur } from '../lib/api';
  import { nomObjet } from '../lib/base.svelte';
  import { nombre, remplir } from '../lib/format';
  import textes from '../textes/fr.json';
  import type { GesteModeration } from '../types/GesteModeration';
  import type { PageModeration } from '../types/PageModeration';
  import type { PaireSuspecte } from '../types/PaireSuspecte';

  const t = textes.moderation;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const gestes: Record<string, string> = t.gestes;
  const canaux: Record<string, string> = t.canaux;
  let page = $state<PageModeration | null>(null);
  let erreur = $state('');
  let occupe = $state(false);
  let pseudo = $state('');
  let nouveau = $state('');
  let jours = $state(3);
  /** Suspendre et renommer se confirment. */
  let sur = $state('');

  const date = (s: number) => new Date(s * 1000).toLocaleString('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  const duree = (n: number) => (n >= 36_500 ? t.toujours : remplir(t.jours, { n }));

  async function lire() {
    try {
      page = await api.moderation();
      erreur = '';
    } catch (e) {
      erreur = texteErreur(e);
    }
  }
  $effect(() => void lire());

  async function agir(geste: GesteModeration) {
    if (occupe) return;
    occupe = true;
    erreur = '';
    sur = '';
    try {
      page = await api.moderer(geste);
      if (geste.type === 'renommer') {
        pseudo = geste.nouveau;
        nouveau = '';
      }
    } catch (e) {
      erreur = texteErreur(e);
    }
    occupe = false;
  }
  function confirmer(quoi: string, geste: GesteModeration) {
    if (sur === quoi) void agir(geste);
    else sur = quoi;
  }
  const vide = $derived(pseudo.trim() === '');

  /** D2055 : ce qui rend ces deux comptes suspects, en une ligne. */
  function raisons(p: PaireSuspecte): string {
    const solde = p.donne_tx - p.recu_tx;
    const [de, vers] = solde > 0 ? [p.a, p.b] : [p.b, p.a];
    return [
      p.appareil ? t.appareil : p.adresse ? t.adresse : '',
      solde !== 0 ? remplir(t.don, { de, vers, tx: nombre(Math.abs(solde)) }) : '',
      p.raids > 0 ? remplir(t.raids, { n: p.raids }) : '',
    ]
      .filter((r) => r !== '')
      .join(' · ');
  }
  /** D2056 : tout se recharge avec la partie de ce colon. */
  async function jouerComme() {
    if (sur !== 'jouer') return void (sur = 'jouer');
    occupe = true;
    erreur = '';
    try {
      await api.depannerCompte(pseudo);
      window.location.assign('/');
    } catch (e) {
      erreur = texteErreur(e);
      sur = '';
      occupe = false;
    }
  }
</script>

{#if erreur}<p class="alerte" role="alert">{erreur}</p>{/if}
{#if page}
  <h3>{t.signalements}</h3>
  <ul>
    {#each page.signalements as s (s.message)}
      <li>
        <p><button class="nom" onclick={() => (pseudo = s.vise)}>{s.vise}</button> <small>{planetes[s.planete] ?? s.planete} · {date(s.envoye_le)}</small></p>
        <q>{s.texte}</q>
        <small>{remplir(t.par, { noms: s.auteurs.join(', ') })}</small>
        <div class="ligne">
          <button class="geste" disabled={occupe} onclick={() => void agir({ type: 'retirer', message: s.message })}>{t.retirer}</button>
          <button class="geste" disabled={occupe} onclick={() => void agir({ type: 'classer', message: s.message })}>{t.classer}</button>
        </div>
      </li>
    {:else}
      <li class="note">{t.aucun}</li>
    {/each}
  </ul>

  <h3>{t.paires}</h3>
  <ul>
    {#each page.paires as p (`${p.a}/${p.b}`)}
      <li>
        <p><button class="nom" onclick={() => (pseudo = p.a)}>{p.a}</button> · <button class="nom" onclick={() => (pseudo = p.b)}>{p.b}</button></p>
        <p class="raison">{raisons(p)}</p>
        {#if p.derniers.length > 0}
          <ul class="journal">
            {#each p.derniers as e, i (i)}
              <li>{date(e.instant)} · {e.de} · {canaux[e.canal] ?? e.canal}{#if e.objet}{' · '}{nomObjet(e.objet)} × {nombre(e.quantite)}{/if} · {nombre(e.valeur_tx)} TX{#if e.contre_tx > 0 && e.canal !== 'pret'}{' '}{remplir(t.contre, { tx: nombre(e.contre_tx) })}{/if}</li>
            {/each}
          </ul>
        {/if}
        <div class="ligne">
          <button class="geste" disabled={occupe} onclick={() => void agir({ type: 'innocenter', a: p.a, b: p.b })}>{t.innocenter}</button>
        </div>
      </li>
    {:else}
      <li class="note">{t.aucune_paire}</li>
    {/each}
  </ul>

  <h3>{t.sanction}</h3>
  <div class="ligne">
    <input type="text" bind:value={pseudo} placeholder={textes.inscription.pseudo} aria-label={textes.inscription.pseudo} maxlength={20} />
    <select bind:value={jours} aria-label={t.duree}>
      {#each [1, 3, 7, 30, 36_500] as n (n)}<option value={n}>{duree(n)}</option>{/each}
    </select>
    <button class="geste" disabled={occupe || vide} onclick={() => void agir({ type: 'taire', pseudo, jours })}>{t.taire}</button>
    <button class="geste warn" disabled={occupe || vide} onclick={() => confirmer('suspendre', { type: 'suspendre', pseudo, jours })}>{sur === 'suspendre' ? t.sur : t.suspendre}</button>
    {#if page.depanne}<button class="geste" disabled={occupe || vide} onclick={() => void jouerComme()}>{sur === 'jouer' ? t.sur : t.jouer}</button>{/if}
  </div>
  <div class="ligne">
    <input type="text" bind:value={nouveau} placeholder={t.nouveau} aria-label={t.nouveau} minlength={3} maxlength={20} />
    <button class="geste" disabled={occupe || vide || nouveau.trim().length < 3} onclick={() => confirmer('renommer', { type: 'renommer', pseudo, nouveau })}>{sur === 'renommer' ? t.sur : t.renommer}</button>
  </div>

  {#if page.sanctionnes.length > 0}
    <h3>{t.en_cours}</h3>
    <ul>
      {#each page.sanctionnes as s (s.pseudo)}
        <li class="ligne">
          <b>{s.pseudo}</b>
          {#if s.muet}<button class="geste" disabled={occupe} onclick={() => void agir({ type: 'taire', pseudo: s.pseudo, jours: 0 })}>{remplir(t.rendre_parole, { date: date(s.muet) })}</button>{/if}
          {#if s.suspendu}<button class="geste" disabled={occupe} onclick={() => void agir({ type: 'suspendre', pseudo: s.pseudo, jours: 0 })}>{remplir(t.rouvrir, { date: date(s.suspendu) })}</button>{/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if page.gestes.length > 0}
    <h3>{t.journal}</h3>
    <ul class="journal">
      {#each page.gestes as g, i (i)}
        <li>{date(g.instant)} · {g.par} · {gestes[g.geste] ?? g.geste} · <b>{g.pseudo}</b> · {g.geste === 'taire' || g.geste === 'suspendre' ? (g.detail === '0' ? t.leve : duree(Number(g.detail))) : g.detail}</li>
      {/each}
    </ul>
  {/if}
{:else if !erreur}
  <p class="note" role="status">{textes.commun.chargement}</p>
{/if}

<style>
  h3 {
    margin: 8px 0 0;
    font: 700 13px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li:not(.ligne, .note) {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px;
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  ul.journal {
    gap: 4px;
  }
  .journal li:not(.ligne, .note) {
    display: block;
    padding: 0;
    border: 0;
    font-size: 13px;
    color: #a9bcd3;
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
  }
  q {
    quotes: '«\00a0' '\00a0»';
    font-size: 15px;
    overflow-wrap: anywhere;
  }
  .raison {
    font-size: 14px;
    color: #ffd28a;
  }
  small,
  .note {
    font-size: 13px;
    color: #a9bcd3;
  }
  .alerte {
    color: #ffb3b3;
  }
  .ligne {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .geste {
    min-height: 40px;
    padding: 0 14px;
    border: 1px solid #43d1ff;
    background: rgba(67, 209, 255, 0.08);
    color: #e8f3ff;
    font: 700 13px var(--titre);
    letter-spacing: 0.06em;
    cursor: pointer;
  }
  .geste.warn {
    border-color: #ffb547;
    background: rgba(255, 181, 71, 0.1);
  }
  .geste:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .nom {
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: 700 15px var(--titre);
    cursor: pointer;
  }
  input,
  select {
    min-height: 40px;
    min-width: 0;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: #07111f;
    color: #e8f3ff;
    font: 15px var(--corps, inherit);
  }
  @media (max-width: 900px) {
    .geste,
    input,
    select {
      min-height: 44px;
      font-size: 16px;
    }
  }
</style>
