<script lang="ts">
  // D1607, D1610, D1611 : la commande en cours d'un atelier, celles qui attendent, le Bras chargeur et ce qu'il garde en
  // stock. La même bande à la Fonderie, à la Façonneuse, à l'Assembleuse et au Constructeur.
  import { agir, attenduPar, enStock, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { attentes, nomCommande, parLot, sortieDe, type AvecFile } from '../../lib/ateliers';
  import { resteCommande } from '../../lib/batiments';
  import { cleCommandeLigne, enParallele, ligneSauvee, piecesParCoulee, PREFIXE } from '../../lib/faconneuse';
  import { duree, nombre, remplir } from '../../lib/format';
  import { aRefaire, noterFabrication } from '../../lib/refaire.svelte';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { VueBase } from '../../types/VueBase';
  import Bras from './Bras.svelte';
  import MarqueBatiment from '../../lib/MarqueBatiment.svelte';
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
  type Travail = { recette: string; quantite: number | null; reste: number; parHeure: number; frein: string | null; arreter: () => void };
  /** Tout ce qui tourne : la commande de l'atelier et, à la Façonneuse, celles des autres lignes (D1183). */
  const travaux = $derived.by((): Travail[] => {
    const liste: Travail[] = [];
    if (occupe && machine.recette)
      liste.push({
        recette: machine.recette,
        quantite: machine.quantite ?? null,
        reste,
        parHeure,
        frein: bilan?.frein ?? null,
        arreter: () => void agir({ type: 'choisir_recette', batiment }, t.arrete),
      });
    if (batiment !== 'faconneuse') return liste;
    for (const p of vue.bilan.lignes_paralleles) {
      const ligne = Number(p.recette.slice(PREFIXE.length));
      const l = ligneSauvee(vue, ligne);
      if (!l || !enParallele(vue, ligne)) continue;
      liste.push({
        recette: p.recette,
        quantite: vue.etat.faconneuse_paralleles?.find((x) => x.recette === p.recette)?.quantite ?? null,
        reste: vue.etat.entrepot[cleCommandeLigne(ligne)] ?? 0,
        parHeure: p.machine.debit_h * piecesParCoulee(l),
        frein: p.machine.frein ?? null,
        arreter: () => void agir({ type: 'faire_tourner_ligne', ligne, marche: false }, t.arrete),
      });
    }
    return liste;
  });
  /** Les trois dernières fabrications : un clic les relance, à la suite de ce qui tourne. */
  const refaire = $derived(suite.length < places ? aRefaire(catalogue, vue, batiment).filter((f) => f.quantite >= 1) : []);
  async function relancer(f: (typeof refaire)[number]) {
    const lancement: Action = { type: 'lancer_atelier', batiment, recette: f.recette, quantite: f.quantite, ensuite: true };
    const action: Action = !occupe && f.ramener.length ? { type: 'lot', actions: [...f.ramener.map((b): Action => ({ type: 'vider', batiment: b, partie: 'sortie' })), lancement] } : lancement;
    if (await agir(action, remplir(occupe ? t.en_file : t.lance, { n: nombre(f.quantite), nom: nom(f.recette) }))) noterFabrication(batiment, f.recette, f.quantite);
  }
</script>

<!-- L’enveloppe : les pages de bâtiment ôtent la marge intérieure de ce qu’elles empilent. -->
<div class="enveloppe">
<div class="travail" class:arret={travaux.length === 0}>
  {#each travaux as x (x.recette)}
    <ImageObjet objet={sortie(x.recette)} taille={travaux.length > 1 ? 40 : 52} />
    <div class="avance">
      <p class="ligne-haut">
        <b>{nom(x.recette)}</b>
        <span class="mono">{x.quantite ? `${nombre(Math.floor(x.quantite - x.reste + 1e-6))} / ${nombre(x.quantite)}` : t.sans_fin}</span>
        {#if x.quantite && x.parHeure > 0}<span class="mono doux">{remplir(t.encore, { temps: duree((x.reste / x.parHeure) * 3600) })}</span>{/if}
        {#if x.frein}<span class="wa">{freins[x.frein] ?? x.frein}</span>{/if}
      </p>
      {#if x.quantite}<span class="fil"><span style:width="{Math.min(100, (1 - x.reste / x.quantite) * 100)}%"></span></span>{/if}
    </div>
    <button class="btn sm ghost" disabled={jeu.occupe} onclick={x.arreter}>{t.arreter}</button>
  {:else}
    <p class="rien">{attendues.length > 0 ? remplir(t.attend, { liste: attendues.map(nomObjet).join(', ') }) : t.arrete}</p>
  {/each}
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
  {#if refaire.length > 0}
    <div class="file">
      <span class="lab">{t.refaire_court}</span>
      {#each refaire as f (f.recette)}
        <button class="encore" disabled={jeu.occupe} onclick={() => relancer(f)}>
          <ImageObjet objet={sortie(f.recette)} taille={34} />
          {nombre(f.quantite)} × {nom(f.recette)}
        </button>
      {/each}
    </div>
  {/if}
  {#if manques.length > 0}
    <div class="file">
      <span class="wa">{t.manque_pieces.split('{liste}')[0]}{#each manques as m, i (m.objet)}{#if i > 0},{' '}{/if}<MarqueBatiment objet={m.objet} /> {quantiteCourte(m.objet, m.quantite)} × {nomObjet(m.objet)}{/each}{t.manque_pieces.split('{liste}')[1]}</span>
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
  .encore {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    padding: 0 12px 0 0;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.6);
    color: #e8f3ff;
    font: 500 13px var(--corps);
    cursor: pointer;
  }
  .encore:hover:not(:disabled) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .encore:disabled {
    opacity: 0.45;
    cursor: default;
  }
  :global(.fd.etroit) :is(.btn, .attente button, .encore) {
    min-height: 44px;
  }
  :global(.fd.etroit) .attente button {
    min-width: 44px;
  }
</style>
