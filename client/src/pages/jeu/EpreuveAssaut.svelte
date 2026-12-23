<script lang="ts">
  // D1549 : l'épreuve des Raiders. À gauche la horde, ses armures et ses armes ; à droite la flotte prêtée, à composer dans son
  // budget. Le combat se joue d'un coup par le moteur : ses chiffres sortent aussitôt, le replay se regarde si on veut.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { adresseEpreuve, nomGenre } from '../../lib/combat.svelte';
  import type { Juger } from '../../lib/epreuves-ligue';
  import { remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { Enonce } from '../../types/Enonce';
  import type { Jugement } from '../../types/Jugement';
  import type { Reponse } from '../../types/Reponse';
  import type { VueBase } from '../../types/VueBase';

  let { vue, enonce, depart, juger, rendre }: { vue: VueBase; enonce: Extract<Enonce, { genre: 'assaut' }>; depart: Reponse | null; juger: Juger; rendre: (r: Reponse | null, j: Jugement | null) => void } = $props();

  const t = textes.jeu.epreuves_ligue.assaut;
  const ta: Record<string, string> = textes.jeu.armes.attaques;
  const tr: Record<string, string> = textes.jeu.armes.armures;
  const f = jeu.catalogue!.flottes;

  // svelte-ignore state_referenced_locally
  let flotte = $state<Record<string, number>>(depart?.genre === 'assaut' ? { ...depart.flotte } : {});
  let jugement = $state.raw<Jugement | null>(null);
  let film = $state<string | null>(null);
  const pris = $derived(enonce.vehicules.reduce((s, v) => s + v.points * (flotte[v.modele] ?? 0), 0));
  const n = $derived(Object.values(flotte).reduce((s, x) => s + x, 0));

  export function effacer(): void {
    flotte = {};
    oublier();
  }
  function oublier(): void {
    jugement = null;
    rendre(null, null);
  }
  function changer(modele: string, de: number): void {
    const points = enonce.vehicules.find((v) => v.modele === modele)?.points ?? 0;
    if (de > 0 && (pris + points > enonce.budget || n >= enonce.vehicules_max)) return;
    flotte = { ...flotte, [modele]: Math.max(0, (flotte[modele] ?? 0) + de) };
    oublier();
  }
  function lancer(): void {
    const reponse: Reponse = { genre: 'assaut', flotte: Object.fromEntries(Object.entries(flotte).filter(([, k]) => k > 0)) };
    jugement = juger(reponse);
    rendre(reponse, jugement);
  }
  const debout = $derived.by(() => {
    const c = jugement?.combat;
    const fin = c?.sante.at(-1) ?? [];
    return c ? c.unites.filter((u, i) => u.camp === 'defenseur' && (fin[i] ?? 0) > 1e-9).length : 0;
  });
  const ennemi = (genre: string) => f.combat.essaim.find((e) => e.genre === genre);
  const vaisseau = (id: string) => f.vaisseau.find((v) => v.id === id);
</script>

<div class="assaut">
  <section>
    <h3>{t.horde}</h3>
    <ul class="horde">
      {#each enonce.ennemis as [genre, k] (genre)}
        {@const e = ennemi(genre)}
        <li>
          <b class="n">{k}</b>
          <span class="qui"><b>{nomGenre(genre, k)}</b><small>{remplir(t.armure, { armure: (tr[e?.armure ?? ''] ?? '').toLowerCase() })} · {remplir(t.attaque, { attaque: (ta[e?.attaque ?? ''] ?? '').toLowerCase() })}</small></span>
          <span class="ou" class:vole={e?.vole}>{e?.vole ? t.vole : t.sol}</span>
        </li>
      {/each}
    </ul>
  </section>
  <section>
    <h3>{t.flotte}<span class="compte" class:plein={pris === enonce.budget}>{remplir(t.points, { n: pris, max: enonce.budget })} · {remplir(t.places, { n, max: enonce.vehicules_max })}</span></h3>
    <div class="jauge"><i style:width="{(pris / enonce.budget) * 100}%"></i></div>
    <ul class="flotte">
      {#each enonce.vehicules as v (v.modele)}
        {@const fiche = vaisseau(v.modele)}
        {@const k = flotte[v.modele] ?? 0}
        <li class:pris={k > 0}>
          <img src={photoObjet(v.modele)} alt="" />
          <span class="qui"><b>{nomObjet(v.modele)}</b><small>{remplir(t.attaque, { attaque: (ta[fiche?.attaque ?? ''] ?? '').toLowerCase() })} · {remplir(t.armure, { armure: (tr[fiche?.armure ?? ''] ?? '').toLowerCase() })}</small></span>
          <span class="cout">{remplir(t.cout, { n: v.points })}</span>
          <span class="pas">
            <button aria-label="− {nomObjet(v.modele)}" disabled={k === 0} onclick={() => changer(v.modele, -1)}>−</button>
            <b>{k}</b>
            <button aria-label="+ {nomObjet(v.modele)}" disabled={pris + v.points > enonce.budget || n >= enonce.vehicules_max} onclick={() => changer(v.modele, 1)}>+</button>
          </span>
        </li>
      {/each}
    </ul>
    <div class="issue" aria-live="polite">
      <button class="btn plein" disabled={n === 0} onclick={lancer}>{t.lancer}</button>
      {#if jugement?.combat}
        <button class="btn" onclick={() => (film = adresseEpreuve(vue, jugement!.combat!, t.pretee))}>{t.revoir}</button>
        <p class:bon={jugement.reussie}>{jugement.reussie ? t.gagne : jugement.combat.flotte_detruite ? t.perdu : remplir(t.tient, { n: debout })}</p>
      {:else}
        <p>{t.attente}</p>
      {/if}
    </div>
  </section>
</div>

{#if film}
  <div class="film">
    <iframe src={film} title={t.revoir}></iframe>
    <button class="btn" onclick={() => (film = null)}>{textes.jeu.epreuves_ligue.fermer}</button>
  </div>
{/if}

<style>
  .assaut {
    display: grid;
    grid-template-columns: minmax(0, 0.8fr) minmax(0, 1.2fr);
    gap: 28px;
    align-items: start;
  }
  h3 {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 14px;
    margin: 0 0 12px;
    font: 600 20px/1.2 var(--titre);
    color: #fff;
  }
  .compte {
    margin-left: auto;
    font: 500 15px var(--corps);
    color: #9db9d8;
  }
  .plein {
    color: #ffd97a;
  }
  .jauge {
    height: 4px;
    margin-bottom: 12px;
    background: rgba(143, 176, 211, 0.18);
  }
  .jauge i {
    display: block;
    height: 100%;
    background: #ff8a8d;
    transition: width 0.18s ease-out;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 60px;
    padding: 6px 12px 6px 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(8, 16, 32, 0.78);
  }
  .horde li {
    padding-left: 14px;
    border-color: rgba(255, 138, 141, 0.28);
  }
  .pris {
    border-color: rgba(255, 138, 141, 0.6);
  }
  .n {
    min-width: 34px;
    font: 700 28px/1 var(--titre);
    color: #ff9a9d;
  }
  .qui {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .qui b {
    font: 600 16px/1.2 var(--corps);
    color: #e8f3ff;
  }
  .horde .qui b::first-letter {
    text-transform: uppercase;
  }
  small {
    font-size: 13px;
    line-height: 1.3;
    color: #9db9d8;
  }
  .ou {
    font-size: 13px;
    color: #9db9d8;
  }
  .vole {
    color: #8fd6ff;
  }
  img {
    flex: none;
    width: 72px;
    height: 48px;
    object-fit: cover;
  }
  .cout {
    font: 600 15px var(--corps);
    white-space: nowrap;
    color: #ffd97a;
  }
  .pas {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .pas b {
    min-width: 26px;
    font: 700 20px/1 var(--titre);
    text-align: center;
    color: #fff;
  }
  .pas button {
    width: 44px;
    height: 44px;
    border: 1px solid rgba(120, 190, 255, 0.35);
    background: rgba(20, 36, 64, 0.8);
    color: #e8f3ff;
    font: 400 24px/1 var(--corps);
    cursor: pointer;
  }
  .pas button:hover:not(:disabled) {
    border-color: #43d1ff;
  }
  .pas button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .issue {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 14px;
    margin-top: 14px;
  }
  .issue p {
    flex: 1 1 200px;
    margin: 0;
    font-size: 15px;
    line-height: 1.4;
    color: #c9dbef;
  }
  .issue .bon {
    color: #7fe0a8;
  }
  .film {
    position: fixed;
    inset: 0;
    z-index: 5;
    background: #020409;
  }
  .film iframe {
    width: 100%;
    height: 100%;
    border: 0;
  }
  .film button {
    position: absolute;
    top: 14px;
    right: 14px;
  }
  @media (max-width: 1200px) {
    .assaut {
      grid-template-columns: minmax(0, 0.55fr) minmax(0, 1fr);
      gap: 18px;
    }
    li {
      gap: 10px;
    }
    .flotte img {
      width: 46px;
    }
    .flotte small,
    .horde small {
      font-size: 12px;
    }
    .horde .ou {
      display: none;
    }
    .horde li {
      padding-left: 10px;
    }
  }
  @media (max-width: 900px) {
    .assaut {
      grid-template-columns: minmax(0, 1fr);
      gap: 22px;
    }
  }
  @media (max-width: 480px) {
    .flotte img {
      width: 48px;
    }
    li {
      gap: 10px;
      padding-right: 6px;
    }
    .issue .btn {
      flex: 1;
    }
  }
</style>
