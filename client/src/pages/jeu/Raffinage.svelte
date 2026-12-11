<script lang="ts">
  // La Raffinerie (D544, D549, D572) : ses lignes traitent ce qu'on a chargé dans son stockage depuis
  // la barre rapide de l'Entrepôt (minerai brut, roches) ; pas de menu : la ligne 1 prend la première
  // matière chargée, la ligne 2 la deuxième… Ce qui en sort (minerais, scories) reste dans son
  // stockage jusqu'à ce qu'on la vide vers l'Entrepôt. Dessin de la maquette v4 (D589) : un circuit
  // de gauche à droite, l'entrée → la ligne → son stockage ; sur un écran étroit, l'un sous l'autre.
  import { jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre as chiffre, poids, pourcent, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { BANNIERES, photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { PartSortie } from '../../types/PartSortie';
  import type { VueBase } from '../../types/VueBase';
  import BoiteStockage from './circuit/BoiteStockage.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';

  // D917 : `seule` : la sous-page d'une ligne n'en montre qu'une.
  let { vue, seule = null }: { vue: VueBase; seule?: number | null } = $props();

  const t = textes.jeu.raffinage;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.production.raffinerie;
  const roches = catalogue.roches.roche;

  const niveau = $derived(vue.etat.batiments.raffinerie?.niveau ?? 0);
  const nombre = $derived(1 + Math.floor(niveau / Math.max(1, regles.lignes_tous_les)));
  /** Ce qui est chargé, dans l'ordre où le moteur le donne aux lignes. */
  const chargees = $derived.by(() => {
    const liste: { objet: string; quantite: number }[] = [];
    const ancienne = vue.etat.entrepot[regles.charge] ?? 0;
    if (ancienne > 1e-9) liste.push({ objet: regles.entree, quantite: ancienne });
    for (const [cle, quantite] of Object.entries(vue.etat.entrepot)) {
      if (!cle.startsWith('raffinerie:') || quantite === undefined || quantite <= 1e-9) continue;
      const objet = cle.slice('raffinerie:'.length);
      if (objet === regles.entree || roches.some((r) => r.id === objet)) liste.push({ objet, quantite });
    }
    return liste;
  });
  const lignes = $derived(
    Array.from({ length: nombre }, (_, i) => (chargees.length > 0 ? chargees[i % chargees.length] : null)),
  );
  const machine = $derived(vue.bilan.machines.raffinerie);
  const debit = $derived(machine?.debit_h ?? 0);
  const enMarche = $derived(debit > 1e-6);
  /** Le débit d'une ligne qui tourne : celui de la machine partagé entre ses lignes chargées. */
  const parLigne = $derived(debit / Math.max(1, lignes.filter((l) => l !== null).length));
  const stockage = $derived(vue.batiments.find((b) => b.id === 'raffinerie')?.stockage ?? null);
  const court = (n: number) => chiffre(n, Math.abs(n) < 10 && Math.abs(n % 1) >= 0.05 ? 1 : 0);

  function sorties(entree: string): PartSortie[] {
    if (entree === regles.entree) return regles.sortie;
    return roches.find((r) => r.id === entree)?.sortie ?? [];
  }
  function detail(entree: string): string {
    const parts = sorties(entree);
    const pertes = Math.max(0, 1 - parts.reduce((s, p) => s + p.part, 0));
    const mots = parts.map((p) => `${nomObjet(p.objet)} ${pourcent(p.part * 100)}`);
    if (pertes > 0.001) mots.push(`${t.pertes.toLowerCase()} ${pourcent(pertes * 100)}`);
    return mots.join(' · ');
  }
</script>

<section class="raffinage">
  <header>
    <h3>{seule !== null ? remplir(t.ligne, { n: seule + 1 }) : nombre === 1 ? remplir(t.ligne, { n: 1 }) : t.titre}</h3>
    <span class="badge" class:marche={enMarche}>{enMarche ? t.en_marche : t.attend}</span>
    <span class="compte">{remplir(t.compte, { n: nombre })}</span>
  </header>

  <div class="circuit">
    <ColonneTete titre={t.entree} col={1} />
    <div class="cellule" style:--col={1}>
      {#each lignes as charge, i (i)}
        {#if seule !== null && seule !== i}{:else if charge}
          {@const dessin = dessinObjet(charge.objet, 'ressource')}
          <div class="mini">
            <span class="img">
              {#if photoObjet(charge.objet)}<img src={photoObjet(charge.objet)} alt="" />{:else}<Icone
                  trace={dessin.trace}
                  couleur={dessin.couleur}
                  taille={26}
                />{/if}
            </span>
            <span class="txt"><b>{nomObjet(charge.objet)}</b><small>{t.charge_court}</small></span>
            <span class="q">{quantiteCourte(charge.objet, charge.quantite)}</span>
          </div>
        {:else}
          <div class="libre">
            <Icone trace={SIGNES.plus} taille={16} couleur="#6f88ad" />
            <span>{t.rien}</span>
            <small>{t.rien_sous}</small>
          </div>
        {/if}
      {/each}
    </div>
    <FlecheFlux haut={40} col={2} />

    <ColonneTete titre={t.raffinage} valeur="{court(debit)} / {court(machine?.capacite_h ?? 0)}" unite="kg/h" col={3} />
    <div class="cellule" style:--col={3}>
      {#each lignes as charge, i (i)}
        {#if seule === null || seule === i}
        <article class="carte">
          <span class="photo">
            {#if BANNIERES.raffinerie}<img src={BANNIERES.raffinerie} alt="" />{/if}
            <span class="tag">{charge && enMarche ? t.en_marche : t.attend}</span>
          </span>
          <span class="nom">
            <b>{remplir(t.ligne, { n: i + 1 })}</b>
            <span class="v">{court(charge && enMarche ? parLigne : 0)}<small> kg/h</small></span>
          </span>
          <span class="sous">{charge ? detail(charge.objet) : t.sortie_generique}</span>
        </article>
        {/if}
      {/each}
    </div>
    <FlecheFlux haut={40} col={4} />

    <ColonneTete titre={textes.jeu.atelier.son_stockage} valeur={stockage ? poids(stockage.poids_kg) : ''} couleur="#b48cff" col={5} />
    <BoiteStockage {vue} batiment="raffinerie" col={5} />
  </div>

  <p class="aide">
    <Icone trace={SIGNES.info} taille={14} />
    {t.aide_court}
  </p>
</section>

{#if seule === null || seule === nombre - 1}
<p class="verrou">
  <Icone trace={SIGNES.cadenas} taille={14} />
  {remplir(t.ligne, { n: nombre + 1 })} · {remplir(t.verrou, { n: nombre * Math.max(1, regles.lignes_tous_les) })}
</p>
{/if}

<style>
  .raffinage {
    display: flex;
    flex-direction: column;
    gap: 16px;
    container-type: inline-size;
  }
  header {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 14px;
  }
  h3 {
    font: 700 14px var(--titre);
    letter-spacing: 0.16em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .badge {
    padding: 2px 8px;
    border: 1px solid rgba(255, 181, 71, 0.6);
    font: 700 11px var(--titre);
    letter-spacing: 0.12em;
    color: #ffb547;
    text-transform: uppercase;
  }
  .badge.marche {
    border-color: rgba(95, 224, 160, 0.6);
    color: #5fe0a0;
  }
  .compte {
    margin-left: auto;
    font-size: 14px;
    color: #8fb0d3;
  }
  .circuit {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
  }
  .circuit > :global(.fl) {
    display: none;
  }
  .cellule {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  .mini {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
    padding: 6px 12px 6px 6px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
  }
  .img {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    overflow: hidden;
    background: rgba(120, 190, 255, 0.08);
  }
  .img img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .txt {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.3;
  }
  .txt b {
    font: 600 14px var(--corps);
    color: #e8f3ff;
  }
  .txt small {
    font-size: 12px;
    color: #6f88ad;
  }
  .q {
    font: 17px var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .libre {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 5px;
    min-height: 120px;
    padding: 10px;
    border: 1px dashed rgba(120, 190, 255, 0.35);
    background: rgba(4, 10, 22, 0.4);
    font-size: 13px;
    color: #c9dbef;
    text-align: center;
  }
  .libre small {
    font-size: 12px;
    color: #6f88ad;
  }
  .carte {
    display: flex;
    flex-direction: column;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
  }
  .photo {
    position: relative;
    display: block;
    height: 100px;
    overflow: hidden;
    background: rgba(120, 190, 255, 0.08);
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .photo::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, transparent 55%, rgba(4, 10, 22, 0.9));
  }
  .tag {
    position: absolute;
    left: 10px;
    bottom: 8px;
    z-index: 1;
    padding: 1px 7px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(2, 6, 14, 0.8);
    font: 700 11px var(--titre);
    letter-spacing: 0.12em;
    color: #c9dbef;
    text-transform: uppercase;
  }
  .nom {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
    padding: 9px 12px 1px;
  }
  .nom b {
    font: 600 14px var(--corps);
    color: #e8f3ff;
  }
  .v {
    font: 17px var(--mono);
    color: #e8f3ff;
  }
  .v small {
    font-size: 12px;
    color: #6f88ad;
  }
  .sous {
    padding: 0 12px 9px;
    font-size: 12px;
    color: #6f88ad;
  }
  .aide {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-top: 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    font-size: 14px;
    color: #c9dbef;
  }
  .verrou {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 24px;
    border: 1px dashed rgba(120, 190, 255, 0.2);
    font-size: 14px;
    color: #8fb0d3;
  }
  /* Entre 620 et 900 px, les flèches se resserrent : tout reste sur une ligne (D620). */
  @container (max-width: 899.98px) {
    .circuit {
      --fleche: 52px;
    }
  }
  @container (min-width: 620px) {
    .circuit {
      grid-template-columns: minmax(200px, 260px) var(--fleche, 88px) minmax(0, 1fr) var(--fleche, 88px) minmax(220px, 300px);
      grid-template-rows: auto auto;
      column-gap: 0;
      row-gap: 14px;
    }
    .circuit > :global(.ct) {
      grid-row: 1;
      grid-column: var(--col);
    }
    .circuit > :global(.cellule),
    .circuit > :global(.boite),
    .circuit > :global(.fl) {
      grid-row: 2;
      grid-column: var(--col);
    }
    .circuit > :global(.fl) {
      display: flex;
    }
  }
  /* Écran plus étroit (Canal Radio ouvert, affichage agrandi) : colonnes resserrées, une seule ligne (D620). */
  @container (min-width: 620px) and (max-width: 899.98px) {
    .circuit {
      grid-template-columns: minmax(140px, 170px) var(--fleche) minmax(0, 1fr) var(--fleche) minmax(160px, 190px);
    }
  }
</style>
