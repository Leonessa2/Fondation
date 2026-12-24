<script lang="ts">
  // D1148 : la Fonderie de la maquette de l'atelier (v48, la maquette fait foi). Fonctionnement : les postes de coulée (un
  // par ligne de la Façonneuse), le four et le stockage de l'Entrepôt ; un onglet par poste : la ligne nourrie, le métal, le
  // moule (Preda, 17/12 : « chaque ligne doit pouvoir choisir son moule de sortie ») et « Couler » ; l'onglet Moules :
  // chaque moule, s'il est au colon, les pièces qu'il sert sans perte et d'où il vient. Le minerai est pris à l'Entrepôt,
  // les coulées et les déchets y vont.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { resteCommande } from '../../lib/batiments';
  import { facteurNiveau, ligneSauvee, nbPostesFonderie, nomPieces } from '../../lib/faconneuse';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { noterFabrication } from '../../lib/refaire.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import FileAtelier from './FileAtelier.svelte';
  import Garder from './Garder.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import Lot from './Lot.svelte';

  let {
    vue,
    partie,
    ouvrir = () => {},
  }: { vue: VueBase; partie: 'fonction' | 'moules' | number; ouvrir?: (o: string) => void } = $props();

  const t = textes.jeu.fonderie;
  const catalogue = jeu.catalogue!;
  const f = catalogue.production.fonderie;
  const MOULES = catalogue.faconneuse_lignes.moule;
  const metaux: Record<string, string> = textes.jeu.faconneuse.metaux;
  const metauxDe: Record<string, string> = textes.jeu.faconneuse.metaux_de;
  const origines: Record<string, string> = t.origines;

  /** Un poste par ligne de la Façonneuse ; sans Façonneuse, un seul (lingots pour la Métropole et les niveaux). */
  const postes = $derived(Array.from({ length: nbPostesFonderie(vue) }, (_, i) => i));

  const possede = (m: string) => m === 'lingot' || (vue.etat.entrepot[`moule_${m}`] ?? 0) >= 1;
  const nomMoule = (m: string) => MOULES.find((x) => x.id === m)?.nom ?? m;
  /** Le moule du poste (comme `faconneuse::moule_poste`). */
  function moulePoste(i: number): string {
    const choisi = vue.etat.moules_postes?.[i];
    return choisi || ligneSauvee(vue, i)?.montage.moule || 'lingot';
  }
  /** Le métal du poste : celui choisi ici, sinon celui du produit de la ligne, sinon le fer. */
  let metauxVus = $state<Record<number, string>>({});
  const metalPoste = (i: number) => metauxVus[i] ?? ligneSauvee(vue, i)?.montage.metal ?? 'fer';
  const coulee = (moule: string, metal: string) => (moule === 'lingot' ? `lingot_${metal}` : `coulee_${moule}_${metal}`);
  const minerai = (metal: string) => f.recette.find((r) => r.sortie === `lingot_${metal}`)?.entree ?? 'ferrite';
  const stock = (objet: string) => vue.etat.entrepot[objet] ?? 0;

  /** Ce que la Fonderie sort : les métaux, et les coulées de forme qu'on a. */
  const sorties = $derived([...new Set(f.recette.filter((r) => !r.moule || stock(r.sortie) >= 1).map((r) => r.sortie))]);

  const machine = $derived(vue.bilan.machines.fonderie);
  /** Le minerai fondu par heure au niveau du bâtiment. */
  const fonteH = $derived(machine?.capacite_h ?? f.base_kg_h);
  /** D1590 : ce qu'ajoute le prochain niveau (plein, puis réduit). */
  const gainNiveau = $derived.by(() => {
    const n = vue.etat.batiments.fonderie?.niveau ?? 1;
    return facteurNiveau(catalogue, f.par_niveau, n + 1) - facteurNiveau(catalogue, f.par_niveau, n);
  });
  const tempsCoulee = $derived(fonteH > 0 ? (f.minerai_par_lingot / fonteH) * 3600 : 0);
  const kgCoulee = $derived(catalogue.faconneuse_lignes.cubes_coulee);
  const reste = $derived(resteCommande(vue, 'fonderie'));
  /** La coulée en cours ; une commande finie (plus rien à couler) n'en est plus une. */
  const enCours = $derived(
    vue.etat.fonderie?.recette && !(vue.etat.fonderie.quantite && reste <= 1e-9) ? vue.etat.fonderie.recette : null,
  );

  /** B-FON (D1432) : ce qu'il reste à faire à ce poste, dit sur sa rangée. */
  function prochaine(i: number): { badge: string; ton: 'vert' | 'orange' | ''; bouton: string } {
    const c = coulee(moulePoste(i), metalPoste(i));
    if (enCours === c) return { badge: t.coule, ton: 'vert', bouton: t.ouvrir };
    if (!possede(moulePoste(i))) return { badge: t.moule_manquant, ton: 'orange', bouton: t.choisir_moule };
    if (stock(minerai(metalPoste(i))) < f.minerai_par_lingot)
      return { badge: remplir(t.sans_minerai, { minerai: nomObjet(minerai(metalPoste(i))).toLowerCase() }), ton: 'orange', bouton: t.ouvrir };
    return { badge: enCours === null ? t.pret_couler : t.pret, ton: '', bouton: enCours === null ? t.couler : t.ouvrir };
  }

  // L'onglet d'un poste.
  let voulu = $state(12);
  const poste = $derived(typeof partie === 'number' ? partie : null);
  const ligne = $derived(poste === null ? null : ligneSauvee(vue, poste));
  const moule = $derived(poste === null ? 'lingot' : moulePoste(poste));
  const metal = $derived(poste === null ? 'fer' : metalPoste(poste));
  const maxi = $derived(Math.floor(stock(minerai(metal)) / f.minerai_par_lingot + 1e-9));
  const n = $derived(Math.max(0, Math.min(maxi, Math.floor(voulu || 0))));

  /** D1601 : ce que le four fait d'autre, sans moule ni ligne : la refonte de la ferraille et des débris. */
  const autres = $derived(
    f.recette
      .filter((r) => r.kg !== undefined)
      .map((r) => ({ ...r, kg: r.kg!, max: Math.floor(stock(r.entree) / r.kg! + 1e-9) })),
  );
  /** Une carte par métal obtenu : sa forme (lingot, ou un moule qu'on a), et ce qu'on refond pour l'avoir. */
  let choixRefonte = $state<Record<string, { forme?: string; source?: string }>>({});
  const refontes = $derived(
    [...new Set(autres.map((r) => r.sortie.split('_').at(-1)!))].map((metal) => {
      const recettes = autres.filter((r) => r.sortie.endsWith(`_${metal}`));
      const formes = [...new Set(recettes.map((r) => r.moule ?? 'lingot'))];
      const voulue = choixRefonte[metal]?.forme ?? 'lingot';
      const forme = formes.includes(voulue) ? voulue : formes[0];
      const sources = recettes.filter((r) => (r.moule ?? 'lingot') === forme);
      const r = sources.find((x) => x.entree === choixRefonte[metal]?.source) ?? sources.find((x) => x.max >= 1) ?? sources[0];
      return { metal, recettes, formes, forme, sources, r };
    }),
  );
  /** D1610 : une coulée en cours : la suivante attend dans la file. */
  function lancer(recette: string, sortie: string, quantite: number, ensuite: boolean) {
    void agir(
      { type: 'lancer_atelier', batiment: 'fonderie', recette, quantite, ensuite },
      remplir(ensuite && enCours !== null ? textes.jeu.atelier.en_file : t.lance, { n: quantite, nom: nomObjet(sortie).toLowerCase() }),
    ).then((ok) => ok && noterFabrication('fonderie', recette, quantite));
  }
  const pleine = $derived(
    (vue.etat.fonderie.suite ?? []).length >=
      catalogue.production.file_ateliers.places + Math.floor((vue.etat.batiments.fonderie?.niveau ?? 0) / catalogue.production.file_ateliers.tous_les),
  );

  function choisirMoule(m: string) {
    if (poste === null || !possede(m) || m === moule) return;
    void agir({ type: 'choisir_moule_poste', poste, moule: m }, remplir(t.moule_choisi, { n: poste + 1, moule: nomMoule(m) }));
  }
  function couler(ensuite: boolean) {
    if (n > 0) lancer(coulee(moule, metal), coulee(moule, metal), n, ensuite);
  }
  function arreter() {
    void agir({ type: 'choisir_recette', batiment: 'fonderie' }, t.arrete);
  }
</script>

{#if partie !== 'moules'}<FileAtelier {vue} batiment="fonderie" />{/if}
{#if partie === 'fonction'}
  <Panneau titre={t.postes} droite={t.postes_note}>
    <div class="rangees">
      {#each postes as i (i)}
        {@const l = ligneSauvee(vue, i)}
        {@const m = moulePoste(i)}
        {@const c = coulee(m, metalPoste(i))}
        {@const suite = prochaine(i)}
        <button class="rangee" onclick={() => ouvrir(`poste_${i}`)}>
          <span class="num">{remplir(t.poste, { n: i + 1 })}</span>
          <span class="quoi">
            <b>{remplir(t.moule_metal, { moule: nomMoule(m).toLowerCase(), metal: metaux[metalPoste(i)] ?? metalPoste(i) })}</b>
            <small>{l ? remplir(t.pour_ligne, { n: i + 1, pieces: nomPieces(catalogue, l.montage.piece).toLowerCase() }) : t.sans_ligne}</small>
          </span>
          <span class="stock"><b>{nombre(Math.floor(stock(c) + 1e-9))}</b> {t.en_stock}</span>
          <span class="badge {suite.ton}">{suite.badge}</span>
          <span class="ouvrir">{suite.bouton}</span>
        </button>
      {/each}
    </div>
  </Panneau>
  <Panneau titre={t.autres}>
    <div class="refonte">
      {#each refontes as c (c.metal)}
        <article class="metal" class:coule={enCours !== null && c.recettes.some((r) => r.id === enCours)} class:vide={c.recettes.every((r) => r.max < 1)}>
          <header>
            <ImageObjet objet={c.r.sortie} taille={64} />
            <div>
              <h3>{nomObjet(c.r.sortie)}</h3>
              <span class="stock"><b>{nombre(Math.floor(stock(c.r.sortie) + 1e-9))}</b> {t.en_stock}</span>
            </div>
          </header>
          {#if c.formes.length > 1}
            <div class="choix" role="radiogroup" aria-label={t.moule}>
              {#each c.formes as m (m)}
                <button class="opt" role="radio" aria-checked={c.forme === m} disabled={!possede(m)} title={possede(m) ? undefined : t.pas_a_toi} onclick={() => (choixRefonte[c.metal] = { ...choixRefonte[c.metal], forme: m })}>{nomMoule(m)}</button>
              {/each}
            </div>
          {/if}
          <div class="sources" role="radiogroup" aria-label={t.prend}>
            {#each c.sources as r (r.id)}
              <button class="source" role="radio" aria-checked={c.r.id === r.id} class:manque={r.max < 1} onclick={() => (choixRefonte[c.metal] = { ...choixRefonte[c.metal], source: r.entree })}>
                <span>{remplir(t.autre_prend, { kg: nombre(r.kg), nom: nomObjet(r.entree).toLowerCase() })}</span>
                <span class="mono">{poids(Math.floor(stock(r.entree)))}</span>
              </button>
            {/each}
          </div>
          {#if enCours === c.r.id}
            <button class="btn sm ghost" disabled={jeu.occupe} onclick={arreter}>{t.arreter}</button>
          {:else if c.r.max >= 1}
            {#key c.r.id}<Lot max={c.r.max} libelle={enCours === null ? t.couler : t.ensuite} classe="sm" disabled={enCours !== null && pleine} onvalide={(q) => lancer(c.r.id, c.r.sortie, q, true)} />{/key}
          {:else}
            <span class="badge">{remplir(t.sans_minerai, { minerai: nomObjet(c.r.entree).toLowerCase() })}</span>
          {/if}
        </article>
      {/each}
    </div>
  </Panneau>
  <div class="deux">
    <Panneau titre={t.four} droite={t.four_note}>
      <dl class="four">
        <dt>{t.une_coulee}</dt>
        <dd><b>{remplir(t.cubes, { n: kgCoulee })}</b><small>{t.cube_kg}</small></dd>
        <dt>{t.prend}</dt>
        <dd>
          <b>{remplir(t.kg_minerai, { kg: nombre(f.minerai_par_lingot) })}</b>
          <small>{remplir(t.par_kg, { n: nombre(f.minerai_par_lingot / kgCoulee, 1) })}</small>
        </dd>
        <dt>{t.laisse}</dt>
        <dd>
          <b>{remplir(t.kg_dechets, { kg: nombre(f.dechets_par_lingot, 1) })}</b>
          <small>{remplir(t.dechets_par_kg, { n: nombre(f.dechets_par_lingot / kgCoulee, 1) })}</small>
        </dd>
        <dt>{t.temps}</dt>
        <dd>
          <b>{duree(tempsCoulee)}</b>
          <small>{remplir(t.fonte, { kg: nombre(fonteH), pct: nombre(gainNiveau * 100) })}</small>
        </dd>
      </dl>
    </Panneau>
    <Panneau titre={t.stockage} droite={t.entrepot}>
      <ul class="stocks">
        {#each [...new Set(f.recette.map((r) => r.entree))] as o (o)}
          <li><span>{nomObjet(o)}</span><b>{nombre(stock(o))}</b></li>
        {/each}
        <!-- Un métal sort de plusieurs recettes (minerai, ferraille, débris) : une seule ligne chacun. -->
        {#each sorties as o (o)}
          <li><span>{nomObjet(o)}</span><b>{nombre(Math.floor(stock(o) + 1e-9))}</b></li>
        {/each}
        <li><span>{nomObjet(f.dechets)}</span><b>{nombre(stock(f.dechets))}</b></li>
      </ul>
    </Panneau>
  </div>
{:else if partie === 'moules'}
  <Panneau titre={t.moules} droite={remplir(t.moules_compte, { n: MOULES.filter((m) => possede(m.id)).length, total: MOULES.length })}>
    <div class="moules">
      {#each MOULES as m (m.id)}
        {@const sans = catalogue.faconneuse_lignes.piece.filter((p) => p.moule === m.id)}
        <article class="moule" class:a-toi={possede(m.id)}>
          <span class="badge" class:vert={possede(m.id)}>{possede(m.id) ? t.possede : t.pas_a_toi}</span>
          <h3>{m.nom}</h3>
          <small>{m.dims}</small>
          <p><b>{t.sans_perte}</b> {sans.length ? sans.map((p) => p.nom.toLowerCase()).join(', ') : t.aucune}</p>
          <p class="origine">{origines[m.id] ?? ''}</p>
        </article>
      {/each}
    </div>
    <p class="note">{t.moules_note}</p>
  </Panneau>
{:else if poste !== null}
  <Panneau
    titre={remplir(t.poste_titre, { n: poste + 1 })}
    droite={remplir(t.nourrit, { n: poste + 1 })}
    badge={enCours === coulee(moule, metal) ? t.coule : possede(moule) ? t.pret : t.moule_manquant}
    ton={enCours === coulee(moule, metal) ? 'vert' : possede(moule) ? 'neutre' : 'orange'}
  >
    <div class="poste">
      <div class="col">
        <span class="k">{remplir(t.ligne_de, { n: poste + 1 })}</span>
        <b>{ligne ? nomPieces(catalogue, ligne.montage.piece) : t.sans_ligne_court}</b>
      </div>
      <div class="col">
        <span class="k">{t.metal}</span>
        <div class="choix">
          {#each Object.keys(metaux) as x (x)}
            <button class="opt" aria-pressed={metal === x} onclick={() => (metauxVus[poste] = x)}>{metaux[x]}</button>
          {/each}
        </div>
        <small>{remplir(t.fondu_depuis, { minerai: nomObjet(minerai(metal)).toLowerCase() })}</small>
      </div>
      <div class="col large">
        <span class="k">{t.moule}</span>
        <div class="choix" role="radiogroup" aria-label={t.moule}>
          {#each MOULES as m (m.id)}
            <button
              class="opt moule-opt"
              role="radio"
              aria-checked={moule === m.id}
              class:manque={!possede(m.id)}
              disabled={jeu.occupe || !possede(m.id)}
              title={m.role}
              onclick={() => choisirMoule(m.id)}
            >
              {m.nom}<small>{possede(m.id) ? (ligne && catalogue.faconneuse_lignes.piece.find((p) => p.id === ligne.montage.piece)?.moule === m.id ? t.sans_perte_court : '') : t.pas_a_toi}</small>
            </button>
          {/each}
        </div>
        {#if ligne && ligne.montage.moule !== moule}
          <small class="wa">{remplir(t.ligne_autre_moule, { n: poste + 1, ancien: nomMoule(ligne.montage.moule).toLowerCase(), moule: nomMoule(moule).toLowerCase() })}</small>
        {/if}
      </div>
    </div>
    <div class="prod">
        <div class="qte">
          <span class="k">{t.a_faire}</span>
          <button class="pas" aria-label={t.moins} onclick={() => (voulu = Math.max(0, n - 1))}>−</button>
          <b>{n}</b>
          <button class="pas" aria-label={t.plus} onclick={() => (voulu = Math.min(maxi, n + 1))}>+</button>
          <button class="pas max" onclick={() => (voulu = maxi)}>{t.max}</button>
        </div>
        {#if n > 0}
          <div class="res">
            <div>
              <span class="k">{t.resultat}</span>
              <b>{remplir(t.resultat_v, { n, metal: metauxDe[metal] ?? metal, dechets: nombre(n * f.dechets_par_lingot, 1) })}</b>
            </div>
            <div><span class="k">{t.duree}</span><b>{duree(n * tempsCoulee)}</b></div>
            <div><span class="k">{t.prend}</span><b>{remplir(t.prend_v, { kg: nombre(n * f.minerai_par_lingot), minerai: nomObjet(minerai(metal)).toLowerCase() })}</b></div>
          </div>
        {:else}
          <p class="note wa">{remplir(t.pas_de_minerai, { kg: nombre(f.minerai_par_lingot), minerai: nomObjet(minerai(metal)).toLowerCase() })}</p>
        {/if}
        {#if enCours === null}
          <button class="btn plein" disabled={jeu.occupe || n <= 0 || !possede(moule)} onclick={() => couler(false)}>{t.couler}</button>
        {:else}
          <div class="deux-boutons">
            <button class="btn plein" disabled={jeu.occupe || n <= 0 || !possede(moule) || pleine} onclick={() => couler(true)}>{pleine ? textes.jeu.atelier.file_pleine : t.ensuite}</button>
            <button class="btn ghost" disabled={jeu.occupe || n <= 0 || !possede(moule)} onclick={() => couler(false)}>{textes.jeu.atelier.tout_de_suite}</button>
          </div>
        {/if}
        {#if possede(moule)}<Garder {vue} batiment="fonderie" recette={coulee(moule, metal)} sortie={coulee(moule, metal)} depart={20} />{/if}
    </div>
  </Panneau>
{/if}

<style>
  .deux-boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .deux-boutons .plein {
    flex: 1 1 240px;
    width: auto;
  }
  /* D1601 : l'alliage et la refonte, une carte par métal. */
  .refonte {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
    gap: 12px;
  }
  .metal {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(2, 6, 14, 0.5);
  }
  .metal.coule {
    border-color: rgba(95, 224, 160, 0.55);
  }
  .metal.vide header {
    opacity: 0.6;
  }
  .metal header {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .metal h3 {
    margin: 0 0 3px;
    font: 600 17px/1.2 var(--corps);
    color: #e8f3ff;
  }
  .sources {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .source {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    min-height: 34px;
    align-items: center;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: none;
    color: #c9dbef;
    font: 13px var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .source:hover {
    border-color: rgba(67, 209, 255, 0.5);
  }
  .source[aria-checked='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
    color: #e8f3ff;
  }
  .source .mono {
    font-family: var(--mono);
    color: #5fe0a0;
  }
  .source.manque .mono {
    color: #8fb0d3;
  }
  .metal > :global(:last-child) {
    margin-top: auto;
  }
  .metal .badge {
    align-self: flex-start;
  }
  :global(.fd.etroit) .source {
    min-height: 44px;
  }
  .rangees {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .rangee {
    display: grid;
    grid-template-columns: 90px minmax(0, 1fr) auto auto auto;
    align-items: center;
    gap: 14px;
    padding: 10px 14px;
    text-align: left;
    color: inherit;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.16);
    cursor: pointer;
  }
  .rangee:hover {
    border-color: rgba(67, 209, 255, 0.5);
  }
  .num,
  .k,
  dt {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fa6c2;
  }
  .quoi {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  b {
    color: #e8f3ff;
  }
  small,
  .stock,
  .note {
    color: #8fa6c2;
    font-size: 12px;
  }
  .note {
    margin: 10px 0 0;
    font-size: 13px;
  }
  .wa,
  .note.wa {
    color: #ffb547;
  }
  .badge {
    padding: 2px 8px;
    font: 600 10px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8fb0d3;
    border: 1px solid rgba(143, 176, 211, 0.4);
  }
  .badge.vert {
    color: #5fe0a0;
    border-color: rgba(95, 224, 160, 0.5);
  }
  .badge.orange {
    color: #ffb547;
    border-color: rgba(255, 181, 71, 0.5);
  }
  /* P1e : la forme d'un bouton ; toute la rangée se clique. */
  .ouvrir {
    min-width: 84px;
    padding: 5px 10px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    font: 600 12px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    color: #43d1ff;
    text-align: center;
  }
  .rangee:hover .ouvrir {
    background: rgba(67, 209, 255, 0.14);
  }
  .deux {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px;
  }
  .four {
    display: grid;
    grid-template-columns: 1fr;
    gap: 4px;
    margin: 0;
  }
  .four dd {
    display: flex;
    flex-direction: column;
    margin: 0 0 8px;
  }
  .stocks {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .stocks li {
    display: flex;
    justify-content: space-between;
    padding: 5px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 13px;
    color: #cfe6f5;
  }
  .moules {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 10px;
  }
  .moule {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.16);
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
  .poste {
    display: grid;
    grid-template-columns: minmax(0, 0.8fr) minmax(0, 0.9fr) minmax(0, 2fr);
    gap: 18px;
    margin-bottom: 14px;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .choix {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .opt {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    padding: 6px 12px;
    font-size: 13px;
    color: #cfe6f5;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.22);
    cursor: pointer;
  }
  .opt[aria-pressed='true'],
  .opt[aria-checked='true'] {
    border-color: #43d1ff;
    color: #e8f3ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .opt.manque {
    color: #6f86a3;
    cursor: not-allowed;
  }
  .opt small {
    font-size: 10px;
    color: #5fe0a0;
  }
  .opt.manque small {
    color: #ffb547;
  }
  .prod {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
  }
  .qte {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .qte .k {
    flex: 1;
  }
  .qte b {
    min-width: 40px;
    text-align: center;
    font-size: 17px;
  }
  .pas {
    min-width: 32px;
    height: 30px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(8, 18, 34, 0.8);
    color: #e8f3ff;
    cursor: pointer;
  }
  .pas.max {
    padding: 0 10px;
  }
  .res {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }
  .res div {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  /* Au téléphone (D1432) : tout s'empile, les boutons se touchent au doigt. */
  :global(.fd.etroit) .rangee {
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px 12px;
  }
  :global(.fd.etroit) .rangee .quoi {
    grid-row: 2;
    grid-column: 1 / -1;
  }
  :global(.fd.etroit) .rangee .badge {
    grid-row: 1;
    grid-column: 2;
  }
  :global(.fd.etroit) .rangee .stock {
    align-self: center;
  }
  :global(.fd.etroit) .rangee .ouvrir {
    padding: 12px 16px;
  }
  :global(.fd.etroit) .deux,
  :global(.fd.etroit) .poste,
  :global(.fd.etroit) .res {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(.fd.etroit) .moules {
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  }
  :global(.fd.etroit) .qte {
    flex-wrap: wrap;
  }
  :global(.fd.etroit) .qte .k {
    flex: 1 1 100%;
  }
  :global(.fd.etroit) .pas {
    min-width: 44px;
    height: 44px;
  }
  :global(.fd.etroit) .opt {
    justify-content: center;
    min-height: 44px;
  }
  :global(.fd.etroit) .prod .btn {
    min-height: 44px;
  }
  :global(.fd.etroit) :is(.badge, .opt small, .num, .k, dt) {
    font-size: 12px;
  }
</style>
