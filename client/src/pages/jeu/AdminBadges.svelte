<script lang="ts">
  // D1740 (Preda, 24/12 : « que tu me donnes la possibilité d'en attribuer dans le panneau admin ») : on choisit un colon,
  // puis un badge ; ceux qu'il a sont cerclés d'or. Un badge à paliers se donne en bronze, en argent ou en or.
  import { metalBadge, texteBadge } from '../../lib/badges';
  import { jeu } from '../../lib/base.svelte';
  import { remplir } from '../../lib/format';
  import ImageBadge from '../../lib/ImageBadge.svelte';
  import textes from '../../textes/fr.json';
  import type { ColonBadges } from '../../types/ColonBadges';
  import type { DemandeAdmin } from '../../types/DemandeAdmin';

  let { colons, commander }: { colons: ColonBadges[]; commander: (demande: DemandeAdmin, message: string) => Promise<void> } = $props();

  const t = textes.jeu.admin.badges;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const fiches = jeu.catalogue?.capitale.haut_fait ?? [];

  let pseudo = $state('');
  let cherche = $state('');
  let choisi = $state('');
  const colon = $derived(colons.find((c) => c.pseudo === pseudo) ?? colons[0]);
  const tenus = $derived(new Map((colon?.badges ?? []).map((b) => [b.id, b.niveau])));
  const simple = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').replace(/’/g, "'").toLowerCase();
  const trouves = $derived(fiches.filter((f) => simple(texteBadge(f.id).nom).includes(simple(cherche.trim()))));
  const groupes = $derived(
    [
      { nom: t.equipe, badges: trouves.filter((f) => f.equipe) },
      { nom: t.auto, badges: trouves.filter((f) => !f.equipe) },
    ].filter((g) => g.badges.length > 0),
  );
  const fiche = $derived(fiches.find((f) => f.id === choisi));
  /** Les métaux à donner : un seul choix, sans métal, pour un badge ordinaire. */
  const niveaux = $derived(fiche && fiche.seuils.length > 1 ? fiche.seuils.map((_, i) => i + 1) : [0]);

  function donner(niveau: number) {
    if (!fiche || !colon) return;
    void commander({ type: 'donner_badge', colon: colon.pseudo, badge: fiche.id, niveau }, remplir(t.donne, { colon: colon.pseudo, nom: texteBadge(fiche.id).nom }));
  }
  function retirer() {
    if (!fiche || !colon) return;
    void commander({ type: 'retirer_badge', colon: colon.pseudo, badge: fiche.id }, remplir(t.retire, { colon: colon.pseudo, nom: texteBadge(fiche.id).nom }));
  }
</script>

<div class="choix">
  <label>
    <span class="lab">{t.colon}</span>
    <select value={colon?.pseudo} onchange={(e) => (pseudo = e.currentTarget.value)}>
      {#each colons as c (c.pseudo)}<option value={c.pseudo}>{c.pseudo} · {planetes[c.planete] ?? c.planete} · {remplir(c.badges.length > 1 ? t.nombre : t.un, { n: c.badges.length })}</option>{/each}
    </select>
  </label>
  <label>
    <span class="lab">{t.chercher}</span>
    <input type="search" bind:value={cherche} />
  </label>
</div>

<div class="table">
  <div class="fiche">
    {#if fiche && colon}
      {@const texte = texteBadge(fiche.id)}
      {@const tenu = tenus.get(fiche.id)}
      <ImageBadge id={fiche.id} niveau={tenu ?? 0} taille={112} />
      <div class="textes">
        <b>{texte.nom}{tenu ? ` · ${metalBadge(tenu)}` : ''}</b>
        <p>{texte.texte}</p>
        {#if texte.condition ?? texte.indice}<p class="condition">{texte.condition ?? texte.indice}</p>{/if}
      </div>
      <div class="gestes">
        {#if tenu === undefined || tenu < niveaux[niveaux.length - 1]}
          {#if niveaux.length > 1}<span class="lab">{remplir(t.donner, { colon: colon.pseudo })}</span>{/if}
          <div class="metaux">
            {#each niveaux as n (n)}
              <button class="btn plein" disabled={jeu.occupe || (tenu !== undefined && tenu >= n)} onclick={() => donner(n)}>{n > 0 ? metalBadge(n) : remplir(t.donner, { colon: colon.pseudo })}</button>
            {/each}
          </div>
        {/if}
        {#if tenu !== undefined}
          <button class="btn warn" disabled={jeu.occupe} onclick={retirer}>{remplir(t.retirer, { colon: colon.pseudo })}</button>
          {#if !fiche.equipe}<p class="condition">{t.revient}</p>{/if}
        {/if}
      </div>
    {:else}
      <p class="condition">{t.choisir}</p>
    {/if}
  </div>

  <div class="groupes">
    {#each groupes as g (g.nom)}
      <h4>{g.nom}</h4>
      <ul>
        {#each g.badges as f (f.id)}
          <li>
            <button class="case" class:tenu={tenus.has(f.id)} class:choisi={f.id === choisi} aria-pressed={f.id === choisi} onclick={() => (choisi = f.id)}>
              <ImageBadge id={f.id} niveau={tenus.get(f.id) ?? 0} taille={72} />
              {texteBadge(f.id).nom}{#if tenus.has(f.id)}<small>{metalBadge(tenus.get(f.id) ?? 0) || t.obtenu}</small>{/if}
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="condition">{t.rien}</p>
    {/each}
  </div>
</div>

<style>
  .choix {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 18px;
  }
  .choix label {
    display: grid;
    gap: 4px;
    flex: 0 1 280px;
  }
  .lab {
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    color: #ffb547;
    text-transform: uppercase;
  }
  input,
  select {
    width: 100%;
    height: 36px;
    padding: 4px 8px;
    background: rgba(8, 18, 34, 0.9);
    border: 1px solid rgba(120, 190, 255, 0.25);
    color: #e6f1ff;
    font-size: 14px;
  }
  .table {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 280px;
    gap: 16px;
    align-items: start;
  }
  .groupes {
    grid-area: 1 / 1;
    display: grid;
    gap: 10px;
    max-height: 62vh;
    overflow-y: auto;
  }
  h4 {
    margin: 0;
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    color: #9fdcff;
    text-transform: uppercase;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(108px, 1fr));
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .case {
    display: grid;
    justify-items: center;
    align-content: start;
    gap: 4px;
    width: 100%;
    height: 100%;
    padding: 8px 6px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.14);
    color: #c9dbef;
    font: 600 13px/1.2 var(--titre);
    text-align: center;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .case:hover {
    border-color: rgba(120, 190, 255, 0.45);
  }
  .case.tenu {
    border-color: rgba(240, 180, 41, 0.7);
    background: rgba(240, 180, 41, 0.09);
    color: #ffd98a;
  }
  .case.choisi {
    outline: 2px solid #43d1ff;
    outline-offset: -2px;
  }
  .case small {
    font-size: 12px;
    color: #f0b429;
  }
  .fiche {
    grid-area: 1 / 2;
    display: grid;
    justify-items: center;
    gap: 12px;
    padding: 14px;
    background: #071120;
    border: 1px solid rgba(120, 190, 255, 0.22);
  }
  .textes,
  .gestes {
    display: grid;
    gap: 6px;
    width: 100%;
  }
  .textes b {
    color: #e6f1ff;
    font: 700 18px/1.2 var(--titre);
  }
  p {
    margin: 0;
    font-size: 14px;
    line-height: 1.35;
  }
  .condition {
    color: #8fa6bf;
    font-size: 13px;
  }
  .metaux {
    display: flex;
    gap: 6px;
  }
  .metaux .btn {
    flex: 1;
  }
  .gestes .btn {
    height: auto;
    min-height: 36px;
    white-space: normal;
  }
  /* En étroit : la fiche reste en haut, la grille défile dessous. */
  @media (max-width: 900px) {
    .choix label {
      flex: 1 1 100%;
    }
    input,
    select {
      height: 44px;
      font-size: 16px;
    }
    .table {
      grid-template-columns: minmax(0, 1fr);
    }
    .fiche {
      grid-area: auto;
      grid-template-columns: auto minmax(0, 1fr);
      justify-items: start;
      align-items: center;
      padding: 10px;
    }
    .gestes {
      grid-column: 1 / -1;
    }
    .gestes .btn {
      min-height: 44px;
    }
    .fiche > .condition {
      grid-column: 1 / -1;
    }
    .groupes {
      grid-area: auto;
      max-height: 60vh;
    }
  }
</style>
