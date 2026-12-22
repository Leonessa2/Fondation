<script lang="ts">
  // D1607, D1610, D1611 : la commande en cours d'un atelier, celles qui attendent, le Bras chargeur et ce qu'il garde en
  // stock. La même bande à la Fonderie, à la Façonneuse, à l'Assembleuse et au Constructeur.
  import { agir, attenduPar, enStock, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { attentes, nomCommande, parLot, sortieDe, type AvecFile } from '../../lib/ateliers';
  import { resteCommande } from '../../lib/batiments';
  import { duree, nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Bras from './Bras.svelte';
  import ImageObjet from './ImageObjet.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: AvecFile } = $props();

  const t = textes.jeu.atelier;
  const freins: Record<string, string> = textes.jeu.freins;
  const catalogue = jeu.catalogue!;
  const file = catalogue.production.file_ateliers;

  const niveau = $derived(vue.etat.batiments[batiment]?.niveau ?? 0);
  const machine = $derived(vue.etat[batiment]);
  const suite = $derived(machine.suite ?? []);
  const consignes = $derived(machine.consignes ?? []);
  const places = $derived(file.places + Math.floor(niveau / file.tous_les));
  const reste = $derived(resteCommande(vue, batiment));
  const occupe = $derived(!!machine.recette && (!machine.quantite || reste > 1e-6));
  const bilan = $derived(vue.bilan.machines[batiment] ?? null);
  const bras = $derived(vue.etat.modules?.[batiment]?.includes(file.bras) ?? false);
  const nom = (recette: string) => nomCommande(catalogue, vue, batiment, recette);
  const sortie = (recette: string) => sortieDe(catalogue, vue, batiment, recette);
  const pourcent = $derived(machine.quantite ? Math.min(100, (1 - reste / machine.quantite) * 100) : 0);
  /** Ce que l'atelier donne par heure : à la Fonderie, son débit est en minerai. */
  const parHeure = $derived.by(() => {
    if (!bilan || bilan.debit_h <= 1e-9) return 0;
    if (batiment !== 'fonderie') return bilan.debit_h * parLot(catalogue, vue, batiment);
    const f = catalogue.production.fonderie;
    return bilan.debit_h / (f.recette.find((r) => r.id === machine.recette)?.kg ?? f.minerai_par_lingot);
  });
  /** À l'arrêt avec une file : ce qu'elle attend. */
  const attendues = $derived(occupe ? [] : attentes(catalogue, vue, batiment));
  /** D1618 : des pièces promises sont parties ailleurs, et plus rien ne les prépare. */
  const manques = $derived(occupe || suite.length > 0 ? attenduPar(vue, batiment) : []);
  const resteH = $derived(occupe && machine.quantite && parHeure > 0 ? reste / parHeure : null);
</script>

<!-- L’enveloppe : les pages de bâtiment ôtent la marge intérieure de ce qu’elles empilent. -->
<div>
<div class="travail" class:arret={!occupe}>
  {#if occupe && machine.recette}
    <ImageObjet objet={sortie(machine.recette)} taille={52} />
    <div class="avance">
      <p class="ligne-haut">
        <b>{nom(machine.recette)}</b>
        <span class="mono">{machine.quantite ? `${nombre(Math.floor(machine.quantite - reste + 1e-6))} / ${nombre(machine.quantite)}` : t.sans_fin}</span>
        {#if resteH !== null}<span class="mono doux">{remplir(t.encore, { temps: duree(resteH * 3600) })}</span>{/if}
        {#if bilan?.frein}<span class="wa">{freins[bilan.frein] ?? bilan.frein}</span>{/if}
      </p>
      {#if machine.quantite}<span class="fil"><span style:width="{pourcent}%"></span></span>{/if}
    </div>
    <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => void agir({ type: 'choisir_recette', batiment }, t.arrete)}>{t.arreter}</button>
  {:else}
    <p class="rien">{attendues.length > 0 ? remplir(t.attend, { liste: attendues.map(nomObjet).join(', ') }) : t.arrete}</p>
  {/if}
  <div class="file" aria-label={t.file}>
    <span class="lab">{t.file} <span class="mono">{suite.length} / {places}</span></span>
    {#each suite as c, i (i)}
      <span class="attente">
        {nombre(c.quantite)} × {nom(c.recette)}
        <button aria-label={remplir(t.retirer, { nom: nom(c.recette) })} disabled={jeu.occupe} onclick={() => void agir({ type: 'retirer_commande', batiment, rang: i })}>×</button>
      </span>
    {/each}
    <Bras {vue} {batiment} />
  </div>
  {#if manques.length > 0}
    <div class="file">
      <span class="wa">{remplir(t.manque_pieces, { liste: manques.map((m) => `${quantiteCourte(m.objet, m.quantite)} × ${nomObjet(m.objet)}`).join(', ') })}</span>
      <button class="btn sm" disabled={jeu.occupe} onclick={() => void agir({ type: 'completer_chaine' }, t.refait)}>{t.refaire}</button>
    </div>
  {/if}
  {#if consignes.length > 0}
    <div class="file" class:endormi={!bras} aria-label={t.consignes}>
      <span class="lab">{t.consignes}</span>
      {#each consignes as c (c.recette)}
        {@const ai = enStock(sortie(c.recette))}
        <span class="attente">
          {nom(c.recette)} <span class="mono" class:bon={ai * 2 > c.stock}>{quantiteCourte(sortie(c.recette), ai)}</span> / {nombre(c.stock)}
          <button aria-label={remplir(t.consigne_retirer, { nom: nom(c.recette) })} disabled={jeu.occupe} onclick={() => void agir({ type: 'garder_en_stock', batiment, recette: c.recette, stock: 0 })}>×</button>
        </span>
      {/each}
      {#if !bras}<small class="wa">{t.consignes_sans_bras}</small>{/if}
    </div>
  {/if}
</div>
</div>

<style>
  .mono {
    font-family: var(--mono);
  }
  .doux {
    color: #8fb0d3;
  }
  .wa {
    color: #ffcf7a;
  }
  .bon {
    color: #5fe0a0;
  }
  .endormi .attente {
    opacity: 0.55;
  }
  .lab {
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    color: #8fb0d3;
    text-transform: uppercase;
    white-space: nowrap;
  }
  /* La commande en cours et la file. */
  .travail {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px 14px;
    padding: 12px 14px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: linear-gradient(90deg, rgba(95, 224, 160, 0.09), rgba(4, 10, 22, 0.7) 45%);
  }
  .travail.arret {
    grid-template-columns: minmax(0, 1fr);
    background: rgba(4, 10, 22, 0.6);
  }
  .avance {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }
  .ligne-haut {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 14px;
    font-size: 14px;
  }
  .ligne-haut b {
    font: 600 16px var(--corps);
    color: #e8f3ff;
  }
  .rien {
    color: #8fb0d3;
    font-size: 14px;
  }
  .fil {
    height: 4px;
    background: rgba(120, 190, 255, 0.12);
  }
  .fil span {
    display: block;
    height: 100%;
    background: #5fe0a0;
  }
  .file {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 13px;
  }
  .attente {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 4px 3px 10px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    color: #c9dbef;
  }
  .attente button {
    width: 24px;
    height: 24px;
    border: 0;
    background: none;
    color: #8fb0d3;
    font-size: 16px;
    cursor: pointer;
  }
  .attente button:hover {
    color: #ff8a8a;
  }
  :global(.fd.etroit) :is(.btn, .attente button) {
    min-height: 44px;
  }
  :global(.fd.etroit) .attente button {
    min-width: 44px;
  }
</style>
