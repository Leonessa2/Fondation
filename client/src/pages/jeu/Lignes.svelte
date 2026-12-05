<script lang="ts">
  // Les lignes du Centre d'exploitation minière (D548) : chaque ligne puise dans une source (le
  // sous-sol de la planète, une mine…) et reçoit ses équipements, les robots. Les robots remplissent
  // les lignes dans l'ordre ; un clic ouvre leur fiche dans le visiophone.
  import { agir, fiche, jeu, nomObjet } from '../../lib/base.svelte';
  import { apport } from '../../lib/batiments';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { CATEGORIES, COULEURS_GENERATION, dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.mine;
  const tc = textes.jeu.cases;
  const catalogue = jeu.catalogue!;
  const r = catalogue.production.foreuse;
  const SOUS_SOL = 'sous_sol';
  /** Les sources possibles : le sous-sol (tout le monde l'a), puis les gisements de la base (D549). */
  const choixSources = $derived([SOUS_SOL, ...(vue.etat.foreuse.gisements ?? [])]);
  const nomSource = (id: string) => (id === SOUS_SOL ? t.sources.sous_sol : nomObjet(id));
  /** Pendant la prise en main, le sous-sol donne encore le minerai brut. */
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);

  const niveau = $derived(vue.etat.batiments.foreuse?.niveau ?? 0);
  const nombreLignes = $derived(niveau === 0 ? 1 : r.cases_base + Math.floor(niveau / r.cases_tous_les));
  const parLigne = $derived(niveau === 0 ? r.places_niveau_0 : r.robots_par_case);
  /** Niveau du bâtiment qui ouvre la ligne suivante. */
  const prochainNiveau = $derived((nombreLignes + 1 - r.cases_base) * r.cases_tous_les);
  const lignes = $derived(
    Array.from({ length: nombreLignes }, (_, i) => {
      const robots = vue.etat.foreuse.robots.slice(i * parLigne, (i + 1) * parLigne);
      const groupes = new Map<number, number>();
      for (const g of robots) groupes.set(g, (groupes.get(g) ?? 0) + 1);
      return {
        i,
        source: vue.etat.foreuse.sources[i] ?? SOUS_SOL,
        robots: robots.length,
        groupes: [...groupes.entries()],
      };
    }),
  );
  /** Les robots se posent dans la première ligne qui a de la place. */
  const premiereLibre = $derived(lignes.findIndex((l) => l.robots < parLigne));

  function choisir(ligne: number, source: string) {
    void agir({ type: 'choisir_source', ligne, source }, remplir(t.choisie, { n: ligne + 1, nom: nomSource(source) }));
  }
</script>

<section class="lignes">
  <p class="tete">
    <span class="titre">{t.lignes}</span>
    <span class="compte">{nombreLignes}</span>
    <span class="note">{t.aide}</span>
  </p>

  {#each lignes as ligne (ligne.i)}
    {@const sortie = ligne.source !== SOUS_SOL ? ligne.source : libre ? null : r.objet}
    {@const libres = parLigne - ligne.robots}
    <article class="ligne">
      <header>
        <span class="nom-ligne">{remplir(t.ligne, { n: ligne.i + 1 })}</span>
        <span class="compte">{remplir(t.robots, { n: ligne.robots, total: parLigne })}</span>
      </header>

      <div class="flux">
        <div class="bloc">
          <p class="lab">{t.entree}</p>
          <div class="sources" role="radiogroup" aria-label={t.entree}>
            {#each choixSources as id (id)}
              <button
                class="source"
                role="radio"
                aria-checked={id === ligne.source}
                disabled={jeu.occupe || !libre}
                onclick={() => id !== ligne.source && choisir(ligne.i, id)}
              >
                {nomSource(id)}
              </button>
            {/each}
          </div>
          {#if choixSources.length === 1}<small class="gisements">{t.gisements} · {t.aucun_gisement}</small>{/if}
        </div>
        <Icone trace={SIGNES.droite} taille={16} />
        <div class="bloc sortie">
          <p class="lab">{t.sortie}</p>
          {#if sortie === null}
            <p class="objet" title={t.melange_detail}>
              <Icone trace={dessinObjet('', 'roche').trace} taille={18} />
              {t.melange}
            </p>
            <small class="gisements">{t.melange_detail}</small>
          {:else}
            <p class="objet">
              {#if photoObjet(sortie)}
                <img src={photoObjet(sortie)} alt="" />
              {:else}
                <Icone trace={dessinObjet(sortie, fiche(sortie)?.categorie ?? '').trace} taille={18} />
              {/if}
              {nomObjet(sortie)}
            </p>
          {/if}
        </div>
      </div>

      <p class="lab">{t.equipements}</p>
      <div class="cases">
        {#each ligne.groupes as [generation, nombre] (generation)}
          {@const photo = photoObjet(`robx_${generation}`)}
          <button
            class="case"
            class:choisie={estSelection({ genre: 'pose', sorte: 'robots', generation })}
            onclick={() => basculer({ genre: 'pose', sorte: 'robots', generation })}
          >
            <span class="picto">
              {#if photo}
                <img src={photo} alt="" />
              {:else}
                <Icone trace={CATEGORIES.robot.trace} couleur={COULEURS_GENERATION[generation]} taille={28} />
              {/if}
            </span>
            <span class="corps">
              <span class="nom">{nomObjet(`robx_${generation}`)}{#if nombre > 1}<span class="fois">×{nombre}</span>{/if}</span>
              <span class="sub">{apport(catalogue, 'robots', generation)}</span>
            </span>
          </button>
        {/each}
        {#if libres > 0}
          {#if ligne.i === premiereLibre}
            <button
              class="case libre"
              class:choisie={estSelection({ genre: 'libre', sorte: 'robots' })}
              onclick={() => basculer({ genre: 'libre', sorte: 'robots' })}
            >
              <Icone trace={SIGNES.plus} taille={18} />
              <span class="sub">{libres === 1 ? tc.libre_une : remplir(tc.libres, { n: libres })}</span>
            </button>
          {:else}
            <span class="case libre attend">
              <span class="sub">{libres === 1 ? tc.libre_une : remplir(tc.libres, { n: libres })}</span>
            </span>
          {/if}
        {/if}
      </div>
    </article>
  {/each}

  <p class="verrou">
    <Icone trace={SIGNES.cadenas} taille={14} />
    {remplir(t.ligne, { n: nombreLignes + 1 })} · {remplir(t.verrou, { n: prochainNiveau })}
  </p>
</section>

<style>
  .lignes {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .tete {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 4px 12px;
  }
  .titre {
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .compte {
    font: 13px var(--mono);
    color: #9fdcff;
  }
  .ligne {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-left: 2px solid rgba(224, 128, 58, 0.7);
    background: rgba(255, 255, 255, 0.02);
  }
  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
  }
  .nom-ligne {
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .lab {
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #6f88ad;
    text-transform: uppercase;
  }
  .flux {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 12px;
    color: #6f88ad;
  }
  .bloc {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .sources {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .source {
    min-height: 30px;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: transparent;
    color: #c9dbef;
    font: 12px var(--corps);
    cursor: pointer;
  }
  .source[aria-checked='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
  .source:disabled {
    cursor: not-allowed;
    opacity: 0.45;
  }
  .gisements {
    max-width: 340px;
    font: 11px var(--corps);
    color: #6f88ad;
  }
  .objet {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 30px;
    font: 500 13px var(--corps);
    color: #e8f3ff;
  }
  .objet img {
    width: var(--vignette);
    height: var(--vignette);
    object-fit: cover;
  }
  .cases {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .case {
    display: flex;
    align-items: center;
    gap: 10px;
    height: calc(var(--vignette) + 10px);
    min-width: 200px;
    padding: 0 12px 0 4px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
  }
  .case:hover,
  .case.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .picto {
    flex: none;
    width: var(--vignette);
    height: var(--vignette);
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .picto img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .corps {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .nom {
    font: 500 14px var(--corps);
    color: #e8f3ff;
  }
  .fois {
    margin-left: 6px;
    font-family: var(--mono);
    color: #9fdcff;
  }
  .sub {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .case.libre {
    min-width: 60px;
    justify-content: center;
    padding: 0 14px;
    border-style: dashed;
    border-color: rgba(120, 190, 255, 0.3);
    background: transparent;
    color: #8fb0d3;
  }
  .case.libre .sub {
    color: #8fb0d3;
  }
  .case.attend {
    cursor: default;
    opacity: 0.6;
  }
  .verrou {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border: 1px dashed rgba(120, 190, 255, 0.2);
    font: 12px var(--mono);
    color: #6f88ad;
  }
</style>
