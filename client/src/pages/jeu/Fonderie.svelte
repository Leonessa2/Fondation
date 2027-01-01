<script lang="ts">
  // D2003 (Preda, 27/12 : « la Fonderie est compliquée à prendre en main ») : un seul panneau, dans l'ordre des gestes : le
  // métal, ce qu'on fond, la forme, combien, « Couler ». Toutes les recettes y sont (minerai, ferraille, débris). Dessous, les
  // lignes de la Façonneuse : ce qu'elles attendent, et un bouton qui remplit le panneau. Les postes de coulée (D1148), qui ne
  // faisaient que garder un moule en mémoire, n'ont plus d'onglet. L'onglet Moules reste : les moules du colon, ce qu'ils
  // servent, d'où ils viennent ; D2012 (Preda, 28/12) : ils y sont rangés, plus à l'Entrepôt. La matière est prise à l'Entrepôt, les coulées et les déchets y vont.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { promis } from '../../lib/ateliers';
  import { resteCommande } from '../../lib/batiments';
  import { ligneSauvee, nbLignesFaconneuse, nomPieces } from '../../lib/faconneuse';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { noterFabrication } from '../../lib/refaire.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import FileAtelier from './FileAtelier.svelte';
  import Garder from './Garder.svelte';
  import ImageObjet from './ImageObjet.svelte';

  let { vue, partie }: { vue: VueBase; partie: 'fonction' | 'moules' } = $props();

  const t = textes.jeu.fonderie;
  const catalogue = jeu.catalogue!;
  const f = catalogue.production.fonderie;
  const MOULES = catalogue.faconneuse_lignes.moule;
  const metaux: Record<string, string> = textes.jeu.faconneuse.metaux;
  const origines: Record<string, string> = t.origines;

  const possede = (m: string) => m === 'lingot' || (vue.etat.entrepot[`moule_${m}`] ?? 0) >= 1;
  const piecesDe = (m: string) => catalogue.faconneuse_lignes.piece.filter((p) => p.moule === m).map((p) => p.nom.toLowerCase()).join(', ');
  const stock = (objet: string) => vue.etat.entrepot[objet] ?? 0;

  /** D2079 : ce que la coulée en cours et la file vont prendre ; le reste seul peut se commander. */
  const reserve = (objet: string) => Math.min(stock(objet), promis(catalogue, vue, 'fonderie', objet));

  /** Toutes les recettes du four : le métal, la forme, ce qu'elles fondent et combien de coulées l'Entrepôt permet. */
  const recettes = $derived(
    f.recette.map((r) => {
      const kg = r.kg ?? f.minerai_par_lingot;
      return { id: r.id, entree: r.entree, sortie: r.sortie, metal: r.sortie.split('_').at(-1)!, forme: r.moule ?? 'lingot', kg, max: Math.floor((stock(r.entree) - reserve(r.entree)) / kg + 1e-9) };
    }),
  );
  type Recette = (typeof recettes)[number];
  const possibles = (m: string) => recettes.filter((r) => r.metal === m && r.forme === 'lingot').reduce((n, r) => n + r.max, 0);

  let choix = $state<{ metal?: string; source?: string; forme: string }>({ forme: 'lingot' });
  let voulu = $state(1);

  const metal = $derived(choix.metal ?? Object.keys(metaux).find((m) => possibles(m) > 0) ?? 'fer');
  const forme = $derived(possede(choix.forme) ? choix.forme : 'lingot');
  const sources = $derived(recettes.filter((r) => r.metal === metal && r.forme === forme));
  const r = $derived<Recette | undefined>(sources.find((x) => x.entree === choix.source) ?? sources.find((x) => x.max >= 1) ?? sources[0]);
  const maxi = $derived(r?.max ?? 0);
  const n = $derived(Math.max(0, Math.min(maxi, Math.floor(voulu || 0))));

  /** Le minerai fondu par heure au niveau du bâtiment. */
  const fonteH = $derived(vue.bilan.machines.fonderie?.capacite_h ?? f.base_kg_h);
  const reste = $derived(resteCommande(vue, 'fonderie'));
  /** La coulée en cours ; une commande finie (plus rien à couler) n'en est plus une. */
  const enCours = $derived(vue.etat.fonderie?.recette && !(vue.etat.fonderie.quantite && reste <= 1e-9) ? vue.etat.fonderie.recette : null);
  const pleine = $derived(
    (vue.etat.fonderie.suite ?? []).length >=
      catalogue.production.file_ateliers.places + Math.floor((vue.etat.batiments.fonderie?.niveau ?? 0) / catalogue.production.file_ateliers.tous_les),
  );

  /** Ce que prennent les lignes montées de la Façonneuse. */
  const lignes = $derived(
    vue.etat.installes.includes('faconneuse')
      ? Array.from({ length: nbLignesFaconneuse(vue.etat.batiments.faconneuse?.niveau ?? 0) }, (_, i) => ({ i, montage: ligneSauvee(vue, i)?.montage }))
          .filter((l) => l.montage)
          .map(({ i, montage }) => {
            const { moule, metal } = montage!;
            return { i, moule, metal, piece: montage!.piece, coulee: moule === 'lingot' ? `lingot_${metal}` : `coulee_${moule}_${metal}` };
          })
      : [],
  );

  /** D1610 : une coulée en cours : la suivante attend dans la file. */
  function couler(ensuite: boolean) {
    if (!r || n <= 0) return;
    const { id, sortie } = r;
    const quantite = n;
    void agir(
      { type: 'lancer_atelier', batiment: 'fonderie', recette: id, quantite, ensuite },
      remplir(ensuite && enCours !== null ? textes.jeu.atelier.en_file : t.lance, { n: quantite, nom: nomObjet(sortie).toLowerCase() }),
    ).then((ok) => ok && noterFabrication('fonderie', id, quantite));
  }
</script>

{#if partie === 'fonction'}
  <FileAtelier {vue} batiment="fonderie" />
  <Panneau titre={t.nouvelle}>
    <div class="etapes">
      <span class="k" id="fonderie-metal">{t.metal}</span>
      <div class="metaux" role="radiogroup" aria-labelledby="fonderie-metal">
        {#each Object.keys(metaux) as m (m)}
          {@const p = possibles(m)}
          <button class="opt metal" class:vide={p < 1} role="radio" aria-checked={metal === m} onclick={() => (choix = { metal: m, forme: choix.forme })}>
            <ImageObjet objet={`lingot_${m}`} taille={48} />
            <span><b>{metaux[m]}</b><small>{p < 1 ? t.rien_a_fondre : remplir(p === 1 ? t.possible : t.possibles, { n: nombre(p) })}</small></span>
          </button>
        {/each}
      </div>

      <span class="k" id="fonderie-source">{t.a_fondre}</span>
      <div class="choix" role="radiogroup" aria-labelledby="fonderie-source">
        {#each sources as x (x.id)}
          <button class="opt" class:vide={x.max < 1} role="radio" aria-checked={r?.id === x.id} onclick={() => (choix = { ...choix, metal, source: x.entree })}>
            <b>{nomObjet(x.entree)}</b><small>{remplir(t.a_l_entrepot, { kg: poids(Math.floor(stock(x.entree))) })}{#if reserve(x.entree) >= 1}<br />{remplir(t.reserve, { kg: poids(Math.floor(reserve(x.entree))) })}{/if}</small>
          </button>
        {/each}
      </div>

      <span class="k" id="fonderie-forme">{t.forme}</span>
      <div class="choix" role="radiogroup" aria-labelledby="fonderie-forme">
        {#each MOULES as m (m.id)}
          <button class="opt" role="radio" aria-checked={forme === m.id} disabled={!possede(m.id)} onclick={() => (choix = { ...choix, metal, forme: m.id })}>
            <b>{m.nom}</b><small>{possede(m.id) ? piecesDe(m.id) : t.pas_a_toi}</small>
          </button>
        {/each}
      </div>

      <span class="k">{t.combien}</span>
      <div class="qte">
        <button class="pas" aria-label={t.moins} disabled={n <= 1} onclick={() => (voulu = Math.max(1, n - 1))}>−</button>
        <output>{n}</output>
        <button class="pas" aria-label={t.plus} disabled={n >= maxi} onclick={() => (voulu = Math.min(maxi, n + 1))}>+</button>
        <button class="pas max" disabled={n >= maxi} onclick={() => (voulu = maxi)}>{t.max}</button>
      </div>
    </div>

    {#if r}
      <div class="res" class:manque={n < 1}>
        {#if n > 0}
          <p><span>{poids(n * r.kg)} {nomObjet(r.entree).toLowerCase()}</span><i aria-hidden="true">→</i><b>{n} × {nomObjet(r.sortie).toLowerCase()}</b><small>{duree((n * r.kg * 3600) / Math.max(1e-9, fonteH))}</small></p>
          {#if enCours === null}
            <button class="btn plein" disabled={jeu.occupe} onclick={() => couler(false)}>{t.couler}</button>
          {:else}
            <span class="deux-boutons">
              <button class="btn plein" disabled={jeu.occupe || pleine} onclick={() => couler(true)}>{pleine ? textes.jeu.atelier.file_pleine : t.ensuite}</button>
              <button class="btn ghost" disabled={jeu.occupe} onclick={() => couler(false)}>{textes.jeu.atelier.tout_de_suite}</button>
            </span>
          {/if}
        {:else}
          <p>{remplir(t.pas_de_minerai, { kg: nombre(r.kg), minerai: nomObjet(r.entree).toLowerCase() })}</p>
        {/if}
      </div>
      <Garder {vue} batiment="fonderie" recette={r.id} sortie={r.sortie} depart={20} />
    {/if}
  </Panneau>

  {#if lignes.length > 0}
    <Panneau titre={t.pour_faconneuse}>
      <div class="rangees">
        {#each lignes as l (l.i)}
          <div class="rangee">
            <span class="k">{remplir(t.ligne, { n: l.i + 1 })}</span>
            <span class="quoi"><b>{nomObjet(l.coulee)}</b><small>{remplir(t.pour_pieces, { pieces: nomPieces(catalogue, l.piece).toLowerCase() })}</small></span>
            <span class="stock"><b>{nombre(Math.floor(stock(l.coulee) + 1e-9))}</b> {t.en_stock}</span>
            {#if possede(l.moule)}
              <button class="btn sm ghost" aria-pressed={metal === l.metal && forme === l.moule} onclick={() => (choix = { metal: l.metal, forme: l.moule })}>{t.choisir}</button>
            {:else}
              <span class="badge orange">{t.moule_manquant}</span>
            {/if}
          </div>
        {/each}
      </div>
    </Panneau>
  {/if}
{:else}
  <Panneau titre={t.moules} droite={remplir(t.moules_compte, { n: MOULES.filter((m) => possede(m.id)).length, total: MOULES.length })}>
    <div class="moules">
      {#each MOULES as m (m.id)}
        {@const objet = `moule_${m.id}`}
        {@const n = Math.floor(stock(objet) + 1e-9)}
        <svelte:element
          this={n > 0 ? 'button' : 'article'}
          class="moule"
          class:a-toi={possede(m.id)}
          class:choisi={n > 0 && estSelection({ genre: 'objet', objet })}
          role={n > 0 ? 'button' : undefined}
          onclick={n > 0 ? () => basculer({ genre: 'objet', objet }) : undefined}
        >
          <span class="badge" class:vert={possede(m.id)}>{possede(m.id) ? t.possede : t.pas_a_toi}{n > 1 ? ` ×${n}` : ''}</span>
          <h3>{m.nom}</h3>
          <small>{m.dims}</small>
          <p><b>{t.sans_perte}</b> {piecesDe(m.id) || t.aucune}</p>
          <p class="origine">{origines[m.id] ?? ''}</p>
        </svelte:element>
      {/each}
    </div>
    <p class="note">{t.moules_note}</p>
  </Panneau>
{/if}

<style>
  .etapes {
    display: grid;
    grid-template-columns: 110px minmax(0, 1fr);
    align-items: center;
    gap: 14px 18px;
  }
  .metaux {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .choix,
  .deux-boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .opt {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-height: 44px;
    max-width: 230px;
    padding: 7px 14px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.6);
    font: 14px var(--corps);
    color: #cfe6f5;
    text-align: left;
    cursor: pointer;
  }
  .metal {
    flex-direction: row;
    align-items: center;
    gap: 12px;
    max-width: none;
  }
  .metal span {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .metal b::first-letter {
    text-transform: uppercase;
  }
  .opt:hover:not(:disabled) {
    border-color: rgba(67, 209, 255, 0.6);
  }
  .opt[aria-checked='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .opt:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }
  .opt.vide small {
    color: #ffb547;
  }
  .k {
    font: 600 max(11px, var(--texte-min, 0px)) var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fa6c2;
  }
  b {
    font-weight: 600;
    color: #e8f3ff;
  }
  small,
  .stock,
  .note {
    font-size: 12px;
    color: #8fa6c2;
  }
  .note {
    margin: 10px 0 0;
    font-size: 13px;
  }
  .qte {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .qte output {
    min-width: 48px;
    font: 18px var(--mono);
    color: #e8f3ff;
    text-align: center;
  }
  .pas {
    min-width: 38px;
    height: 36px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(8, 18, 34, 0.8);
    color: #e8f3ff;
    cursor: pointer;
  }
  .pas.max {
    padding: 0 14px;
  }
  .pas:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .res {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px 20px;
    margin-top: 18px;
    padding: 14px 16px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
  }
  .res p {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 12px;
    margin: 0;
    font-size: 15px;
    color: #cfe6f5;
  }
  .res i {
    font-style: normal;
    color: #43d1ff;
  }
  .res.manque p {
    color: #ffb547;
  }
  .res .btn.plein {
    width: auto;
    min-width: 180px;
  }
  .rangees {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .rangee {
    display: grid;
    grid-template-columns: 80px minmax(0, 1fr) auto 130px;
    align-items: center;
    gap: 14px;
    padding: 10px 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
  }
  .quoi {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .badge {
    padding: 2px 8px;
    border: 1px solid rgba(143, 176, 211, 0.4);
    font: 600 max(10px, var(--texte-min, 0px)) var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .badge.vert {
    border-color: rgba(95, 224, 160, 0.5);
    color: #5fe0a0;
  }
  .badge.orange {
    border-color: rgba(255, 181, 71, 0.5);
    color: #ffb547;
  }
  .moules {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 10px;
  }
  button.moule {
    font-family: inherit;
    text-align: left;
    cursor: pointer;
  }
  button.moule:hover,
  .moule.choisi {
    border-color: #43d1ff;
  }
  .moule {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
    font-size: 12px;
    color: #cfe6f5;
  }
  .moule.a-toi {
    border-color: rgba(95, 224, 160, 0.4);
  }
  .moule h3 {
    margin: 0;
    font: 700 14px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  .moule p {
    margin: 0;
  }
  .moule .badge {
    align-self: flex-start;
  }
  .origine {
    color: #8fa6c2;
  }
  :global(.fd.etroit) .etapes {
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }
  :global(.fd.etroit) .etapes .k:not(:first-child) {
    margin-top: 8px;
  }
  :global(.fd.etroit) .metaux {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(.fd.etroit) .choix .opt {
    flex: 1 1 130px;
    max-width: none;
  }
  :global(.fd.etroit) .pas {
    min-width: 44px;
    height: 44px;
  }
  :global(.fd.etroit) .res .btn {
    flex: 1 1 100%;
  }
  :global(.fd.etroit) .rangee {
    grid-template-columns: minmax(0, 1fr) auto;
  }
  :global(.fd.etroit) .moules {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
</style>
