<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Les classements de la Capitale (D801), au dessin de la maquette « Capitale · Classements » : les
  // sept classements en boutons, la portée (une planète ou tout le système) à droite, puis le tableau
  // (rang, colon, ligue, planète, valeur avec sa barre). Seulement ce que le jeu compte ; les pièces
  // fabriquées et les heures de couverture le sont depuis D802. La colonne « 7 J » donne les places
  // gagnées ou perdues depuis la photo quotidienne d'il y a sept jours (D803), « — » sans photo.
  import Panne from './Panne.svelte';
  import { api } from '../../lib/api';
  import { avatarDe } from '../../lib/avatar';
  import { jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { ui } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { ClassementsCapitale } from '../../types/ClassementsCapitale';
  const t = textes.jeu.classements;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const ligues: Record<string, { nom: string }> = textes.jeu.ligues.liste;
  const COULEURS_LIGUE: Record<string, string> = { raider: '#ff8a8d', trader: '#7fb2ff', worker: '#f0b429', support: '#5fe0a0', logistic: '#c4a6ff' };
  const SORTES = ['colons', 'raiders', 'traders', 'workers', 'supports', 'logistics', 'civisme', 'drapeaux', 'etoiles'] as const;
  const PORTEES = ['teide', 'aliare', 'celean', 'systeme'] as const;
  const noms: Record<string, { nom: string; unite: string }> = t.sortes;

  let sorte = $state<string>('colons');
  // Sa planète d'abord, comme la maquette.
  let portee = $state<string>((PORTEES as readonly string[]).includes(jeu.planete) ? jeu.planete : 'systeme');
  let page = $state<ClassementsCapitale | null>(null);
  let erreur = $state(false);
  /** D2053 : depuis toujours, ou depuis le début de la saison. */
  let saison = $state(false);
  function lire(s: typeof sorte, p: typeof portee, quand: boolean) {
    erreur = false;
    return api
      .classements(s, p, quand)
      .then((c) => {
        if (c.sorte === sorte && c.portee === portee && quand === saison) page = c;
      })
      .catch(() => (erreur = true));
  }
  $effect(() => void lire(sorte, portee, saison));

  /** D1432 (A10) : au téléphone, rang, nom et points ; la ligne touchée montre le reste. */
  let ouverte = $state<number | null>(null);

  const max = $derived(page ? Math.max(1e-9, ...page.lignes.map((l) => l.valeur)) : 1);
  const notes: Record<string, string> = { traders: t.note_traders, workers: t.note_workers, supports: t.note_supports };
  // La colonne « 7 J » de la maquette : ▲ en vert, ▼ en rouge, = en gris.
  const evolution = (e: number | undefined) =>
    e === undefined ? { texte: '—', ton: 'gris' } : e === 0 ? { texte: '=', ton: 'gris' } : e > 0 ? { texte: `▲ ${e}`, ton: 'vert' } : { texte: `▼ ${-e}`, ton: 'rouge' };
  const valeur = (v: number) => (sorte === 'traders' ? `${nombre(Math.round(v))} ${monnaie.sigle}` : nombre(Math.round(v)));
</script>

<div class="classements">
  <div class="choix">
    <div class="sortes">
      {#each SORTES as s (s)}
        <button class="sorte" class:choisi={sorte === s} aria-pressed={sorte === s} onclick={() => (sorte = s)}>{noms[s].nom}</button>
      {/each}
    </div>
    <span class="trait"></span>
    <div class="portees">
      <button class="portee" class:choisi={!saison} aria-pressed={!saison} onclick={() => (saison = false)}>{t.toujours}</button>
      <button class="portee" class:choisi={saison} aria-pressed={saison} onclick={() => (saison = true)}>{t.saison}</button>
    </div>
    <div class="portees">
      {#each PORTEES as p (p)}
        <button class="portee" class:choisi={portee === p} aria-pressed={portee === p} onclick={() => (portee = p)}>
          {p === 'systeme' ? t.systeme : (planetes[p] ?? p)}
        </button>
      {/each}
    </div>
  </div>

  <section class="tableau">
    <div class="ligne entete">
      <span>{t.rang}</span><span>{t.colon}</span><span>{t.ligue}</span><span>{t.planete}</span><span>{noms[sorte].unite}</span><span>{t.sept_jours}</span>
    </div>
    {#if erreur}
      <Panne texte={t.erreur} relire={() => lire(sorte, portee, saison)} />
    {:else if !page}
      <p class="vide">{t.charge}</p>
    {:else}
      {#each page.lignes as l, i (i)}
        {@const e = evolution(l.evolution)}
        <div class="ligne" class:moi={l.moi} class:ouverte={ouverte === i}>
          <span class="mono rang" class:podium={l.rang <= 3}>{l.rang}</span>
          <span class="colon">
            <span class="portrait"><img src={avatarDe(l.pseudo)} alt="" /></span>
            {#if ui.etroit}
              <button class="deplier" aria-expanded={ouverte === i} onclick={() => (ouverte = ouverte === i ? null : i)}>
                <b>{l.moi ? `${l.pseudo} ${t.vous}` : l.pseudo}</b>
              </button>
            {:else}
              {#if l.moi}<b>{l.pseudo} {t.vous}</b>{:else}<button class="nom" title={t.dossier} onclick={() => (ui.colon = l.pseudo)}><b>{l.pseudo}</b></button>{/if}
            {/if}
          </span>
          <span class="ligue" style:color={l.ligue ? COULEURS_LIGUE[l.ligue] : undefined}>{l.ligue ? (ligues[l.ligue]?.nom ?? l.ligue) : t.sans_ligue}</span>
          <span class="planete">{planetes[l.planete] ?? l.planete}</span>
          <span class="valeur">
            <span class="mono">{valeur(l.valeur)}</span>
            <span class="barre"><span style:width="{(l.valeur / max) * 100}%"></span></span>
          </span>
          <span class="mono evolution {e.ton}" title={l.evolution === undefined ? t.sans_photo : undefined}>{e.texte}</span>
          {#if ui.etroit && ouverte === i && !l.moi}<button class="btn voir" onclick={() => (ui.colon = l.pseudo)}>{t.dossier}</button>{/if}
        </div>
      {:else}
        <p class="vide">{t.personne}</p>
      {/each}
    {/if}
  </section>
  {#if notes[sorte]}<p class="note">{notes[sorte]}</p>{/if}
  {#if saison && page}
    <p class="note">{remplir(t.fin_saison, { date: new Date(page.fin_saison * 1000).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }) })}{#if page.palmares.length > 0}{' '}{remplir(t.palmares, { noms: page.palmares.join(', ') })}{/if}</p>
  {/if}
</div>

<style>
  .classements {
    display: flex;
    flex-direction: column;
    gap: 14px;
    /* Le visiophone est posé sur la page : une gouttière à droite, la marge du titre à gauche (D747). */
    padding: 0 14px 18px 18px;
  }
  .choix {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  /* D746, D747 : les classements et les portées, un seul contrôle segmenté sur fond sombre. */
  .sortes,
  .portees {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0;
    padding: 3px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(255, 255, 255, 0.12);
  }
  .trait {
    flex: 1;
  }
  .sorte,
  .portee {
    padding: 7px 12px;
    background: transparent;
    border: 0;
    font: 700 12px var(--titre);
    letter-spacing: 0.12em;
    color: #a9bcd3;
    text-transform: uppercase;
    cursor: pointer;
  }
  .sorte:hover,
  .portee:hover {
    color: #e8f3ff;
  }
  .sorte.choisi,
  .portee.choisi {
    background: rgba(67, 209, 255, 0.16);
    color: #fff;
  }
  .tableau {
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(10px);
  }
  .ligne {
    display: grid;
    grid-template-columns: 56px minmax(0, 2fr) 110px 100px minmax(0, 1.4fr) 70px;
    gap: 10px;
    align-items: center;
    padding: 8px 14px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.07);
    font-size: 13px;
    color: #e8f3ff;
  }
  .ligne.entete {
    padding: 10px 14px;
    border-bottom-color: rgba(120, 190, 255, 0.12);
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .ligne.moi {
    background: rgba(67, 209, 255, 0.1);
  }
  .mono {
    font-family: var(--mono);
  }
  .rang {
    color: #8fb0d3;
  }
  .rang.podium {
    color: #f0b429;
  }
  .moi .rang {
    color: #43d1ff;
  }
  .colon {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .portrait {
    flex: none;
    width: 30px;
    height: 30px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.25);
  }
  .portrait img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.7);
  }
  .colon b {
    overflow: hidden;
    font: 700 14px var(--titre);
    letter-spacing: 0.08em;
    text-overflow: ellipsis;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .ligue {
    font: 700 12px var(--titre);
    letter-spacing: 0.12em;
    color: #6f88ad;
    text-transform: uppercase;
  }
  .planete {
    color: #8fb0d3;
  }
  .valeur {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .barre {
    flex: 1;
    height: 4px;
    background: rgba(120, 190, 255, 0.12);
  }
  .barre span {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .evolution {
    font-size: 12px;
  }
  .evolution.gris {
    color: #6f88ad;
  }
  .evolution.vert {
    color: #5fe0a0;
  }
  .evolution.rouge {
    color: #ff7a7a;
  }
  .vide {
    padding: 14px;
    font-size: 13px;
    color: #8fb0d3;
  }
  .note {
    font-size: 12px;
    color: #6f88ad;
  }
  .nom {
    min-width: 0;
    padding: 0;
    background: none;
    border: 0;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .nom b {
    display: block;
  }
  .nom:hover b,
  .nom:focus-visible b {
    color: #9fdcff;
    text-decoration: underline;
  }
  .voir {
    position: relative;
    z-index: 1;
    grid-column: 1 / -1;
    min-height: 44px;
  }
  .deplier {
    min-width: 0;
    padding: 0;
    background: none;
    border: 0;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .deplier b {
    display: block;
  }
  .deplier::after {
    content: '';
    position: absolute;
    inset: 0;
  }
  /* Petit écran d'ordinateur, radio ouverte : le nom du colon garde sa place. */
  @media (min-width: 901px) and (max-width: 1200px) {
    .ligne {
      grid-template-columns: 38px minmax(150px, 2fr) 84px 60px minmax(44px, 1.4fr) 34px;
      gap: 8px;
    }
  }
  /* Téléphone : trois colonnes, le reste sous la ligne touchée (D1432, A10). */
  @media (max-width: 900px) {
    .trait {
      display: none;
    }
    .classements {
      padding: 0 12px 18px;
    }
    .choix > div {
      flex-wrap: nowrap;
      max-width: 100%;
      box-sizing: border-box;
      overflow-x: auto;
      scrollbar-width: none;
    }
    .sorte,
    .portee {
      flex: none;
      min-height: 44px;
      letter-spacing: 0.06em;
    }
    .ligne {
      position: relative;
      grid-template-columns: 34px minmax(0, 1fr) auto;
      min-height: 48px;
      padding: 6px 12px;
    }
    .ligne.entete > :nth-child(3),
    .ligne.entete > :nth-child(4),
    .ligne.entete > :nth-child(6),
    .ligne > .ligue,
    .ligne > .planete,
    .ligne > .evolution,
    .valeur .barre {
      display: none;
    }
    .valeur {
      grid-row: 1;
      grid-column: 3;
    }
    .ligne.ouverte > .ligue,
    .ligne.ouverte > .planete,
    .ligne.ouverte > .evolution {
      display: block;
      grid-row: 2;
      padding-bottom: 6px;
    }
    .ligne.ouverte > .evolution {
      grid-column: 1;
    }
    .ligne.ouverte > .ligue {
      grid-column: 2;
    }
    .ligne.ouverte > .planete {
      grid-column: 3;
      text-align: right;
    }
  }
</style>
