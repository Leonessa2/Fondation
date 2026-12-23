<script lang="ts">
  // D1636 (Preda, 22/12 : « ok mais dédié à la ligue Worker ») : la commande spéciale de la semaine, sur la page de l'atelier :
  // qui la passe, sa contrainte, ce que paie chaque étoile. Un clic ouvre la planche de l'atelier, avec le matériel prêté.
  import { untrack } from 'svelte';
  import { agirPour, annoncer, atelierBras, jeu, nomObjet } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { mesure, specialeDe } from '../../lib/speciales';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { Prototype } from '../../types/Prototype';
  import type { VueBase } from '../../types/VueBase';
  import EtoilesMontage from './EtoilesMontage.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import MontageAssembleuse from './MontageAssembleuse.svelte';
  import MontageConstructeur from './MontageConstructeur.svelte';
  import MontageFaconneuse from './MontageFaconneuse.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment } = $props();

  const t = textes.jeu.speciales;
  const c = jeu.catalogue!;
  const s = $derived(specialeDe(c, vue, batiment));
  const tactile = $derived(ui.etroit || matchMedia('(hover: none) and (pointer: coarse)').matches);
  /** Les deux planches à la souris ne se montent pas au doigt (Q-MOB1) ; le plan du Constructeur, si. */
  const possible = $derived(batiment === 'constructeur' || !tactile);
  let ouverte = $state(false);

  async function rendre(prototype: Prototype): Promise<{ ok: boolean; texte: string }> {
    if (!s) return { ok: false, texte: '' };
    const { client } = s;
    const avant = vue.etat.tx;
    const buts = vue.etat.carnet.length;
    const r = await agirPour({ type: 'rendre_speciale', commande: s.ouverte.id, prototype });
    // L'aide de la Capitale pour un but du carnet atteint au même moment a sa propre annonce (D1362).
    const aide = c.carnet.but.filter((b) => jeu.vue?.etat.carnet.slice(buts).includes(b.id)).reduce((n, b) => n + b.tx, 0);
    if (r.ok) annoncer({ genre: 'succes', texte: remplir(t.rendu, { client, gain: nombre(Math.max(0, (jeu.vue?.etat.tx ?? avant) - avant - aide)) }) });
    return r;
  }
  const fermer = () => (ouverte = false);
</script>

{#if s}
  <section class="speciale" class:faite={s.ouverte.etoiles === 3} aria-label={t.titre}>
    <ImageObjet objet={s.sortie} taille={72} />
    <div class="texte">
      <p class="qui"><b>{t.titre}</b> · {s.client} · {s.qui} · <span class="mono">{duree(Math.max(0, s.ouverte.fin - vue.maintenant))}</span></p>
      <h3>{nomObjet(s.sortie)}</h3>
      <p class="mot">« {s.mot} »</p>
      <ul>{#each [...s.demandes, s.but] as d (d)}<li>{d}</li>{/each}</ul>
    </div>
    <ol>
      {#each s.fiche.paliers as p, i (i)}
        <li class:payee={s.ouverte.etoiles > i}>
          <EtoilesMontage n={i + 1} taille={13} />
          <span>{i < 2 ? remplir(t.au_plus, { v: mesure(c, vue, s.fiche, p) }) : mesure(c, vue, s.fiche, p)}</span>
          <b>{s.ouverte.etoiles > i ? t.payee : `${nombre(s.gains[i])} ${monnaie.sigle}`}</b>
        </li>
      {/each}
    </ol>
    {#if possible}
      {#if s.ouverte.etoiles < 3}<button class="btn" onclick={() => (ouverte = true)}>{s.ouverte.etoiles ? t.mieux : t.ouvrir}</button>{/if}
    {:else}<p class="pc">{t.sur_pc}</p>{/if}
  </section>

  {#if ouverte}
    {#if batiment === 'assembleuse'}
      {@const atelier = untrack(() => atelierBras(vue, s!.fiche.recette))}
      {#if atelier}<MontageAssembleuse recette={s.fiche.recette} sortie={s.sortie} {atelier} speciale={s} {rendre} {fermer} />{/if}
    {:else if batiment === 'faconneuse'}
      <MontageFaconneuse {vue} piece={{ id: s.fiche.recette, metal: s.fiche.metal ?? 'fer', moule: s.fiche.moule ?? 'lingot' }} speciale={s} {rendre} {fermer} />
    {:else}
      <MontageConstructeur {vue} recette={s.fiche.recette} sortie={s.sortie} speciale={s} {rendre} {fermer} />
    {/if}
  {/if}
{/if}

<style>
  .speciale {
    display: grid;
    grid-template-columns: 72px minmax(0, 1fr) minmax(250px, auto) auto;
    align-items: center;
    gap: 16px;
    padding: 12px 16px 12px 12px;
    border: 1px solid rgba(255, 207, 122, 0.45);
    background: linear-gradient(90deg, rgba(62, 44, 12, 0.72), rgba(28, 22, 10, 0.55));
  }
  .faite {
    opacity: 0.6;
  }
  .texte {
    min-width: 0;
  }
  .qui {
    margin: 0;
    font: 12.5px var(--corps);
    color: #b9a57c;
  }
  .qui b {
    color: #ffcf7a;
  }
  .mono {
    font-family: var(--mono);
  }
  h3 {
    margin: 2px 0;
    font: 700 18px/1.15 var(--titre);
    color: #e8f3ff;
  }
  .mot {
    margin: 0;
    font: italic 14px/1.35 var(--corps);
    color: #d9e6f5;
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    margin: 6px 0 0;
    padding: 0;
    list-style: none;
    font: 13px var(--corps);
    color: #ffcf7a;
  }
  ul li {
    padding-left: 8px;
    border-left: 2px solid #ffb547;
  }
  ol {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 0;
    padding: 0;
    list-style: none;
    font: 13px var(--corps);
    color: #c9dbef;
  }
  ol li {
    display: grid;
    grid-template-columns: 48px 1fr auto;
    gap: 8px;
    align-items: baseline;
  }
  ol b {
    font: 600 13px var(--mono);
    color: #ffcf7a;
  }
  ol .payee b {
    color: #5fe0a0;
  }
  .pc {
    margin: 0;
    font: 13px var(--corps);
    color: #8fb0d3;
  }
  @media (max-width: 1200px) {
    .speciale {
      grid-template-columns: 72px minmax(0, 1fr) auto;
    }
    .speciale > ol {
      grid-column: 2;
      grid-row: 2;
    }
  }
  :global(.fd.etroit) .speciale {
    grid-template-columns: 72px minmax(0, 1fr);
    align-items: start;
    gap: 10px 12px;
  }
  :global(.fd.etroit) .speciale > ol,
  :global(.fd.etroit) .speciale > .btn,
  :global(.fd.etroit) .speciale > .pc {
    grid-column: 1 / -1;
    grid-row: auto;
  }
  :global(.fd.etroit) .btn {
    min-height: 44px;
  }
</style>
