<script lang="ts">
  // La Raffinerie (D544, D549, D572) : ses lignes traitent ce qu'on a chargé dans son stockage depuis
  // la barre rapide de l'Entrepôt (minerai brut, roches) ; pas de menu : la ligne 1 prend la première
  // matière chargée, la ligne 2 la deuxième… Ce qui en sort (minerais, scories) reste dans son
  // stockage jusqu'à ce qu'on la vide vers l'Entrepôt. Dessin de la maquette v4 (D589) : un circuit
  // de gauche à droite, l'entrée → la ligne → son stockage ; sur un écran étroit, l'un sous l'autre.
  import { accepte } from '../../lib/batiments';
  import { TUTO } from '../../lib/visio.svelte';
  import { agir, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre as chiffre, poids, pourcent, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { PartSortie } from '../../types/PartSortie';
  import type { VueBase } from '../../types/VueBase';
  import BoiteStockage from './circuit/BoiteStockage.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import JaugeStockage from './circuit/JaugeStockage.svelte';

  // D917 : `seule` : la sous-page d'une ligne n'en montre qu'une.
  let { vue, seule = null }: { vue: VueBase; seule?: number | null } = $props();

  const t = textes.jeu.raffinage;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.production.raffinerie;
  const roches = catalogue.roches.roche;
  /** Les autres matières (charbon, pétrole : D1153, D1157). */
  const matieres = regles.matiere ?? [];

  const niveau = $derived(vue.etat.batiments.raffinerie?.niveau ?? 0);
  const nombre = $derived(1 + Math.floor(niveau / Math.max(1, regles.lignes_tous_les)));
  /** Ce qui est chargé, dans l'ordre où le moteur le donne aux lignes : D1100, la file du joueur
   *  (`raffinerie.ordre`), les autres ensuite par ordre alphabétique ; l'ancienne charge de minerai brut devant. */
  const chargees = $derived.by(() => {
    const liste: { objet: string; quantite: number; file: boolean }[] = [];
    const ancienne = vue.etat.entrepot[regles.charge] ?? 0;
    if (ancienne > 1e-9) liste.push({ objet: regles.entree, quantite: ancienne, file: false });
    const ordre = vue.etat.raffinerie.ordre ?? [];
    const rang = (o: string) => (ordre.includes(o) ? ordre.indexOf(o) : Number.MAX_SAFE_INTEGER);
    const file: { objet: string; quantite: number; file: boolean }[] = [];
    for (const [cle, quantite] of Object.entries(vue.etat.entrepot)) {
      if (!cle.startsWith('raffinerie:') || quantite === undefined || quantite <= 1e-9) continue;
      const objet = cle.slice('raffinerie:'.length);
      if (accepte(catalogue, 'raffinerie', objet) && (!matieres.some((m) => m.entree === objet) || rang(objet) < Number.MAX_SAFE_INTEGER)) file.push({ objet, quantite, file: true });
    }
    file.sort((a, b) => rang(a.objet) - rang(b.objet));
    return [...liste, ...file];
  });
  /** La file seule (ce que le joueur réordonne), sans l'ancienne charge. */
  const file = $derived(chargees.filter((c) => c.file));
  /** D1100 : les lignes qui traitent la k-ième matière chargée (la ligne i prend la matière i modulo leur nombre). */
  function lignesDe(k: number): number[] {
    return Array.from({ length: nombre }, (_, i) => i).filter((i) => chargees.length > 0 && i % chargees.length === k);
  }
  function deplacer(objet: string, rang: number) {
    void agir({ type: 'ordonner_raffinerie', objet, rang }, remplir(t.deplacee, { nom: nomObjet(objet), n: rang + 1 }));
  }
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
    return roches.find((r) => r.id === entree)?.sortie ?? matieres.find((m) => m.entree === entree)?.sortie ?? [];
  }
  const pertes = (entree: string) => Math.max(0, 1 - sorties(entree).reduce((s, p) => s + p.part, 0));

  // D1416 (Preda, 21/12 : « la fenêtre Raffinage ne sert pas à grand-chose ») : à la place de la photo, ce qui sort de
  // chaque ligne ; et ce qui attend dans l'Entrepôt se charge ici, d'un clic (tout ce qui tient).
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const entree = $derived(stockage?.entree ?? null);
  const place = $derived(entree ? Math.max(0, entree.capacite_kg - entree.poids_kg) : 0);
  const dispo = $derived(
    libre
      ? Object.entries(vue.etat.entrepot)
          .map(([objet, q]) => ({ objet, quantite: q ?? 0 }))
          .filter((x) => x.quantite >= 1 && accepte(catalogue, 'raffinerie', x.objet))
          .sort((x, y) => y.quantite - x.quantite)
      : [],
  );
  function charger(objet: string, quantite: number) {
    const kg = catalogue.objets.objet.find((o) => o.id === objet)?.poids_kg || 1;
    const n = Math.min(quantite, place / kg);
    void agir({ type: 'charger', batiment: 'raffinerie', objet, quantite: n }, remplir(t.charge_ok, { nom: nomObjet(objet), kg: poids(n * kg) }));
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
    <!-- D1100 (Preda : « quand je charge plusieurs roches je ne vois pas où elles atterrissent, l'entrée ne m'en
         montre qu'une alors que la liste devrait apparaître ; je devrais pouvoir changer l'ordre ») : toute la file,
         la ligne qui traite chaque matière, et des flèches pour la réordonner. -->
    <div class="cellule" style:--col={1}>
      {#if entree}<JaugeStockage kg={entree.poids_kg} max={entree.capacite_kg} />{/if}
      {#if chargees.length === 0}
        <div class="libre" class:court={dispo.length > 0}>
          <Icone trace={SIGNES.plus} taille={16} couleur="#6f88ad" />
          <span>{t.rien}</span>
          <small>{!libre ? t.rien_sous : dispo.length > 0 ? t.rien_choisis : t.rien_dispo}</small>
        </div>
      {:else}
        <ol class="file" aria-label={t.file}>
          {#each chargees as charge, k (charge.objet + k)}
            {@const dessin = dessinObjet(charge.objet, 'ressource')}
            {@const qui = lignesDe(k)}
            {@const r = file.findIndex((f) => f.objet === charge.objet && charge.file)}
            <li class="mini" class:active={qui.length > 0} class:ici={seule !== null && qui.includes(seule)}>
              <span class="img">
                {#if photoObjet(charge.objet)}<img src={photoObjet(charge.objet)} alt="" />{:else}<Icone
                    trace={dessin.trace}
                    couleur={dessin.couleur}
                    taille={22}
                  />{/if}
              </span>
              <span class="txt">
                <b>{nomObjet(charge.objet)}</b>
                <small>
                  {quantiteCourte(charge.objet, charge.quantite)} ·
                  <span class:marche={qui.length > 0}>{qui.length > 0 ? qui.map((i) => remplir(t.ligne, { n: i + 1 })).join(', ') : remplir(t.en_file, { n: k + 1 })}</span>
                </small>
              </span>
              {#if charge.file && file.length > 1}
                <span class="fleches">
                  <button class="fl-btn" disabled={jeu.occupe || r <= 0} title={t.monter} aria-label={t.monter} onclick={() => deplacer(charge.objet, r - 1)}>▲</button>
                  <button class="fl-btn" disabled={jeu.occupe || r >= file.length - 1} title={t.descendre} aria-label={t.descendre} onclick={() => deplacer(charge.objet, r + 1)}>▼</button>
                </span>
              {/if}
            </li>
          {/each}
        </ol>
      {/if}
      {#if dispo.length > 0}
        <p class="k">{t.dans_entrepot}</p>
        <ul class="file">
          {#each dispo as x (x.objet)}
            {@const dessin = dessinObjet(x.objet, 'ressource')}
            <li class="mini active">
              <span class="img">{#if photoObjet(x.objet)}<img src={photoObjet(x.objet)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={22} />{/if}</span>
              <span class="txt"><b>{nomObjet(x.objet)}</b><small>{quantiteCourte(x.objet, x.quantite)}</small></span>
              <button class="btn sm" disabled={jeu.occupe || place < 1} title={place < 1 ? t.plein : undefined} onclick={() => charger(x.objet, x.quantite)}>{t.charger}</button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
    <FlecheFlux haut={40} col={2} />

    <ColonneTete titre={t.sort} valeur="{court(debit)} / {court(machine?.capacite_h ?? 0)}" unite="kg/h" col={3} />
    <div class="cellule" style:--col={3}>
      {#each lignes as charge, i (i)}
        {#if seule === null || seule === i}
        <article class="carte">
          {#if seule === null}
            <span class="nom">
              <b>{remplir(t.ligne, { n: i + 1 })}{#if charge}<small> · {nomObjet(charge.objet)}</small>{/if}</b>
              <span class="v">{court(charge && enMarche ? parLigne : 0)}<small> kg/h</small></span>
            </span>
          {/if}
          {#if charge}
            <ul class="sorties">
              {#each sorties(charge.objet) as p (p.objet)}
                {@const dessin = dessinObjet(p.objet, 'ressource')}
                <li>
                  <span class="petit">{#if photoObjet(p.objet)}<img src={photoObjet(p.objet)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={14} />{/if}</span>
                  <span class="quoi">{nomObjet(p.objet)}</span>
                  <span class="part">{pourcent(p.part * 100)}</span>
                  <span class="kg">{court(enMarche ? parLigne * p.part : 0)} kg/h</span>
                </li>
              {/each}
              {#if pertes(charge.objet) > 0.001}
                <li class="perdu">
                  <span class="petit"></span>
                  <span class="quoi">{t.pertes}</span>
                  <span class="part">{pourcent(pertes(charge.objet) * 100)}</span>
                  <span class="kg">{court(enMarche ? parLigne * pertes(charge.objet) : 0)} kg/h</span>
                </li>
              {/if}
            </ul>
          {:else}
            <p class="sous">{t.sort_vide}</p>
          {/if}
        </article>
        {/if}
      {/each}
    </div>
    <FlecheFlux haut={40} col={4} />

    <ColonneTete titre={textes.jeu.stockage.sortie} couleur="#b48cff" col={5} />
    <BoiteStockage {vue} batiment="raffinerie" partie="sortie" col={5} />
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
  .file {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .mini {
    display: grid;
    grid-template-columns: 36px minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px;
    padding: 5px 8px 5px 5px;
    border: 1px solid rgba(120, 190, 255, 0.14);
    background: rgba(4, 10, 22, 0.9);
    opacity: 0.8;
  }
  .mini.active {
    border-color: rgba(120, 190, 255, 0.4);
    opacity: 1;
  }
  .mini.ici {
    border-color: #43d1ff;
  }
  .txt small .marche {
    color: #5be49b;
  }
  .txt b {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fleches {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .fl-btn {
    width: 22px;
    height: 16px;
    padding: 0;
    font-size: 9px;
    line-height: 1;
    color: #9fb6cf;
    background: rgba(120, 190, 255, 0.08);
    border: 1px solid rgba(120, 190, 255, 0.2);
    cursor: pointer;
  }
  .fl-btn:hover:not(:disabled) {
    color: #e8f3ff;
    border-color: #43d1ff;
  }
  .fl-btn:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .img {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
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
  .libre.court {
    min-height: 0;
    padding: 12px 10px;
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
  .nom b small {
    font-weight: 400;
    color: #8fb0d3;
  }
  .sous {
    padding: 14px 12px;
    font-size: 13px;
    color: #8fb0d3;
  }
  .k {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .sorties {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 4px 12px 6px;
    list-style: none;
  }
  .sorties li {
    display: grid;
    grid-template-columns: 22px minmax(0, 1fr) auto 76px;
    align-items: center;
    gap: 8px;
    padding: 5px 0;
    font-size: 13px;
    color: #e8f3ff;
  }
  .sorties li + li {
    border-top: 1px solid rgba(120, 190, 255, 0.08);
  }
  .petit {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    overflow: hidden;
  }
  .petit img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .quoi {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .part {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .kg {
    font: 12px var(--mono);
    color: #8fb0d3;
    text-align: right;
  }
  .sorties .perdu {
    color: #8fa6c2;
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
      --fleche: 32px;
    }
  }
  @container (min-width: 620px) {
    .circuit {
      grid-template-columns: minmax(240px, 1fr) var(--fleche, 88px) minmax(240px, 1fr) var(--fleche, 88px) minmax(220px, 300px);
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
      grid-template-columns: minmax(0, 1fr) var(--fleche) minmax(0, 1fr) var(--fleche) minmax(150px, 180px);
    }
  }
</style>
