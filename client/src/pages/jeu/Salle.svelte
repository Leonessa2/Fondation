<script lang="ts">
  // La Salle des machines de la Centrale, comme la maquette v4 (D578) : chaque ligne en trois étages,
  // pompes → chaudières → turbines, l'eau, la vapeur et l'électricité entre eux, la production au bout.
  // Un étage additionne ses pièces ; la ligne tourne au rythme du plus faible. D883 (maquette de Jonathan) :
  // chaque étage est une grande carte, dont le « Réglages » vaut pour toutes ses pièces de la ligne, et dessous
  // ses emplacements en petites cases. Les « Réglages généraux » ouvrent la puissance dans le visiophone (D538).
  // Pendant la prise en main, c'est la seule partie de la Centrale que l'IA montre, et seul ce bouton répond.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { etageDe, forceEtage, forcePiece, performance, PIECES_LIGNE } from '../../lib/batiments';
  import { mw, nombre, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_GENERATION, SIGNES } from '../../lib/icones';
  import { PHOTOS_PIECES } from '../../lib/images';
  import { basculer, estSelection, ui } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { CalculLigne } from '../../types/CalculLigne';
  import type { Combustible } from '../../types/Combustible';
  import type { Ligne } from '../../types/Ligne';
  import type { Piece } from '../../types/Piece';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.centrale;
  const generations = textes.jeu.generations;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.centrale;
  const UNITES: Record<Piece, string> = { pompe: 'm³/h', chaudiere: 't/h', turbine: 't/h' };
  const INFO = 'M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z M12 11v5 M12 7.5v.5';

  const centrale = $derived(vue.etat.centrale);
  const bilan = $derived(vue.bilan);
  const debut = $derived(vue.etat.tutoriel < TUTO.LIBRE);
  const places = $derived(vue.centrale.emplacements_etage);
  const compact = $derived(places > 1);

  /** Le combustible que brûle une chaudière : le premier de l'ordre en stock qu'elle accepte. */
  function combustibleDe(ligne: Ligne, generation: number): Combustible | null {
    const ordre = ligne.priorites ?? centrale.priorites;
    return (
      ordre.find((c) => {
        const fiche = regles.combustible.find((f) => f.id === c);
        return (centrale.stock[c] ?? 0) > 1e-9 && fiche !== undefined && Math.max(generation, 1) >= fiche.chaudiere_min;
      }) ?? null
    );
  }

  /** La ligne sous le nom de la pièce : sa consommation, son combustible, son rendement ou sa part. */
  function sousTitre(ligne: Ligne, calcul: CalculLigne | undefined, piece: Piece, generation: number): string {
    const g = regles.generation[generation];
    if (!g) return '';
    if (piece === 'pompe') return remplir(t.consomme, { mw: mw(g.pompe_mw) });
    if (piece === 'chaudiere') {
      const c = combustibleDe(ligne, generation);
      if (c !== null) return t.au_combustible[c];
      return generation > 0 ? t.a_sec : t.sans_combustible_origine;
    }
    if (!compact || !calcul) return remplir(t.par_vapeur, { n: nombre(g.mw_par_th, 1) });
    // Les turbines se partagent la vapeur selon leur capacité, chacune à son rendement (D578).
    const poids = (n: number | null) => {
      const autre = n === null ? undefined : regles.generation[n];
      return autre ? autre.turbine_th * autre.mw_par_th : 0;
    };
    const total = ligne.turbines.reduce((somme: number, n) => somme + poids(n), 0);
    return mw(total > 0 ? (calcul.mw * poids(generation)) / total : 0);
  }

  // D883 : la ligne sous le nom de l'étage : l'eau de la Capitale ou la consommation des pompes, le combustible
  // des chaudières, les MW des turbines.
  const abonneEau = $derived(
    vue.reseaux.some((r) => r.id === 'eau' && r.fin != null && r.fin > vue.maintenant) ||
      (vue.etat.tutoriel > TUTO.ALLUMER_CENTRALE && (vue.etat.sortie_aide == null || vue.maintenant < vue.etat.sortie_aide)),
  );
  function sousEtage(ligne: Ligne, calcul: CalculLigne | undefined, piece: Piece, posees: number[]): string {
    if (posees.length === 0) return t.etage_vide;
    if (piece === 'pompe') {
      if (ligne.source_eau === 'capitale' && abonneEau) return t.eau_capitale;
      const conso = posees.reduce((total, g) => total + (regles.generation[g]?.pompe_mw ?? 0), 0);
      return remplir(t.consomme, { mw: mw(conso) });
    }
    if (piece === 'chaudiere') {
      if (calcul?.combustible) return t.au_combustible[calcul.combustible];
      return sousTitre(ligne, calcul, piece, posees[0]);
    }
    return calcul && calcul.mw > 0 ? mw(calcul.mw) : sousTitre(ligne, calcul, piece, posees[0]);
  }

  function etatLigne(calcul: CalculLigne | undefined): { puce: string; ton: 'ok' | 'wa' | 'ba'; detail: string } {
    if (calcul && calcul.chaudieres_a_sec > 0 && calcul.vapeur_th <= 0) {
      return { puce: t.sans_combustible, ton: 'ba', detail: t.sans_combustible_aide };
    }
    if (!calcul || calcul.vapeur_th <= 0) return { puce: t.a_l_arret, ton: 'wa', detail: t.ligne_incomplete };
    let detail = remplir(t.vapeur, { n: nombre(calcul.vapeur_th, 1) });
    if (calcul.combustible !== null) {
      detail += ` · ${remplir(t.brule, { kg: nombre(calcul.combustible_kg_h), nom: nomObjet(calcul.combustible) })}`;
    }
    if (calcul.chaudieres_a_sec > 0) {
      detail += ` · ${calcul.chaudieres_a_sec === 1 ? t.a_sec_1 : remplir(t.a_sec_n, { n: calcul.chaudieres_a_sec })}`;
    }
    return { puce: t.en_marche, ton: 'ok', detail };
  }

  function rabattre(ligne: number) {
    ui.lignesRabattues = ui.lignesRabattues.includes(ligne)
      ? ui.lignesRabattues.filter((autre) => autre !== ligne)
      : [...ui.lignesRabattues, ligne];
  }
</script>

<section class="panel salle">
  <div class="ph">
    <h3>{t.salle}</h3>
    <button
      class="btn sm ghost"
      class:clignote={vue.etat.tutoriel === TUTO.REGLER_CHARGE && pret() && !estSelection({ genre: 'puissance' })}
      aria-pressed={estSelection({ genre: 'puissance' })}
      onclick={() => basculer({ genre: 'puissance' })}
    >
      {t.reglages_generaux}
    </button>
  </div>
  <div class="pb">
    {#each centrale.lignes as ligne, i (i)}
      {@const calcul = bilan.centrale.lignes[i]}
      {@const etat = etatLigne(calcul)}
      {@const perf = performance(catalogue, ligne)}
      {@const forces = PIECES_LIGNE.map((piece) => forceEtage(catalogue, ligne, piece))}
      {@const ouverte = !ui.lignesRabattues.includes(i)}
      {@const attente = ligne.fin_installation - vue.maintenant}
      <article class="ligne">
        <header class="lh2">
          <h4>
            <button class="rabat" aria-expanded={ouverte} onclick={() => rabattre(i)}>
              <Icone trace={ouverte ? SIGNES.haut : SIGNES.bas} taille={14} />
              {remplir(t.ligne, { n: i + 1 })}
            </button>
          </h4>
          <span class="puce {etat.ton}">{etat.puce}</span>
          <p class="lsub">
            {#if perf}
              <span class={perf.freins.length > 0 ? 'wa' : ''}>
                {remplir(t.performance, { pct: nombre(perf.pct) })}{#if perf.freins.length > 0}, {remplir(t.bridee, {
                    noms: perf.freins.map((piece) => t.etages[piece].toLowerCase()).join(' + '),
                  })}{/if}
              </span> ·
            {/if}
            {etat.detail}
          </p>
          {#if !ouverte}<span class="mwl">{mw((calcul?.mw ?? 0) - (calcul?.pompe_mw ?? 0))}</span>{/if}
        </header>
        {#if attente > 0}
          <p class="verrou">
            <Icone trace={SIGNES.cadenas} taille={14} />
            {remplir(t.installation, { rebours: rebours(attente) })}
          </p>
        {/if}
        {#if ouverte}
          <div class="etages">
            {#each PIECES_LIGNE as piece, e (piece)}
              {@const etage = etageDe(ligne, piece)}
              {@const frein = perf?.freins.includes(piece) ?? false}
              {@const posees = etage.filter((g): g is number => g !== null)}
              {@const memeGen = posees.length > 0 && posees.every((g) => g === posees[0]) ? posees[0] : null}
              {@const choisi = estSelection({ genre: 'etage', ligne: i, piece })}
              <div class="corps" style:--col={2 * e + 1} style:--etage={e + 1}>
                <!-- D883 (maquette de Jonathan) : la grande carte est l'étage entier de la ligne ; son bouton
                     « Réglages » vaut pour toutes ses pièces (sources, ordre des combustibles, puissance). -->
                <button
                  class="piece etage"
                  class:frein
                  class:choisie={choisi}
                  aria-pressed={choisi}
                  disabled={debut}
                  onclick={() => basculer({ genre: 'etage', ligne: i, piece })}
                >
                  <span class="photo">
                    <img src={PHOTOS_PIECES[piece]} alt="" />
                    {#if memeGen !== null}
                      <span class="gen" style:color={COULEURS_GENERATION[memeGen]}>{generations[memeGen]}</span>
                    {:else if posees.length > 1}
                      <span class="gen">{remplir(t.n_pieces, { n: posees.length })}</span>
                    {/if}
                  </span>
                  <span class="texte">
                    <span class="nom">
                      <b>{t.etages[piece]}</b>
                      <span class="v">{nombre(forces[e])}<small> {UNITES[piece]}</small></span>
                    </span>
                    <span class="ligne-bas">
                      <span class="sous">{frein ? t.bride : sousEtage(ligne, calcul, piece, posees)}</span>
                      <span class="regl">{t.reglages_etage}</span>
                    </span>
                  </span>
                </button>
                <!-- Dessous, ses emplacements : une petite case par pièce posée ou à poser. -->
                <div class="cases">
                  {#each { length: places } as _, place (place)}
                    {@const generation = etage[place] ?? null}
                    {@const choisie = estSelection({ genre: 'piece', ligne: i, piece, place })}
                    <button
                      class="case"
                      class:libre={generation === null}
                      class:choisie
                      title={remplir(t.emplacement_k, { n: place + 1 })}
                      disabled={debut}
                      onclick={() => basculer({ genre: 'piece', ligne: i, piece, place })}
                    >
                      {#if generation === null}
                        <Icone trace={SIGNES.plus} taille={14} />
                        <span>{t.case_libre}</span>
                      {:else}
                        <span class="cg" style:color={COULEURS_GENERATION[generation]}>{generations[generation]}</span>
                        <span class="cv">{nombre(forcePiece(catalogue, piece, generation))}<small> {UNITES[piece]}</small></span>
                      {/if}
                    </button>
                  {/each}
                </div>
                {#if vue.centrale.prochain_emplacement_niveau !== undefined}
                  <p class="ferme">
                    <Icone trace={SIGNES.cadenas} taille={14} />
                    {remplir(t.emplacement_ferme, { n: places + 1, niveau: vue.centrale.prochain_emplacement_niveau })}
                  </p>
                {/if}
              </div>
              <div class="fleche" style:--col={2 * e + 2} aria-hidden="true">
                <svg width="72" height="12" viewBox="0 0 72 12">
                  <path d="M2 6h64" stroke="rgba(143,176,211,.55)" stroke-width="1.5" stroke-dasharray="4 4" />
                  <path d="M62 1l6 5-6 5" fill="none" stroke="rgba(143,176,211,.8)" stroke-width="1.5" />
                </svg>
              </div>
            {/each}
            <div class="etage-tete prod" style:--col={7} style:--etage="1 / -1">
              <p><span class="k">{t.production}</span></p>
              <span class="barre"><span style:width="100%"></span></span>
            </div>
            <div class="corps prod" style:--col={7} style:--etage="1 / -1">
              <div class="sortie">
                <p class="total">
                  <span class="net">{nombre((calcul?.mw ?? 0) - (calcul?.pompe_mw ?? 0), 1)}</span>
                  <span class="k">{t.mw_nets}</span>
                </p>
                <dl>
                  <dt>{t.brut}</dt>
                  <dd>{mw(calcul?.mw ?? 0)}</dd>
                  <dt>{ligne.pompes.filter((g) => g !== null).length > 1 ? t.pompes : nomObjet('pompe')}</dt>
                  <dd>{(calcul?.pompe_mw ?? 0) > 0 ? `− ${mw(calcul?.pompe_mw ?? 0)}` : mw(0)}</dd>
                </dl>
              </div>
            </div>
          </div>
          <footer class="pied">
            <p><Icone trace={INFO} taille={16} /> {t.ligne_aide}</p>
            <button
              class="btn sm ghost"
              aria-pressed={estSelection({ genre: 'combustibles', ligne: i })}
              disabled={debut}
              onclick={() => basculer({ genre: 'combustibles', ligne: i })}
            >
              {ligne.priorites === null ? t.reglages_suivis : t.reglages_ligne}
            </button>
          </footer>
        {/if}
      </article>
    {/each}
    {#if vue.centrale.prochaine_ligne_niveau !== undefined}
      <p class="ligne-fermee">
        <Icone trace={SIGNES.cadenas} taille={16} />
        {remplir(t.prochaine_ligne, { n: centrale.lignes.length + 1, niveau: vue.centrale.prochaine_ligne_niveau })}
      </p>
    {/if}
  </div>
</section>

<style>
  .salle {
    container-type: inline-size;
  }
  /* V5 (15) : le fond sombre des autres bâtiments (avant : presque transparent, la photo se mêlait aux machines). */
  .panel.salle {
    background: rgba(4, 10, 22, 0.8);
    backdrop-filter: blur(12px);
  }
  small {
    font-size: 0.62em;
    color: #8fb0d3;
  }
  .k {
    font: 600 12px/1.2 var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .ph > .btn {
    margin-left: auto;
  }
  .btn[aria-pressed='true'] {
    border-color: #43d1ff;
    color: #e8f3ff;
  }

  /* Chaque ligne est une carte, avec la couleur de la Centrale sur le côté (D572). */
  .ligne {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 12px 16px 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-left: 2px solid rgba(255, 181, 71, 0.75);
    background: rgba(255, 255, 255, 0.02);
  }
  .ligne + .ligne {
    margin-top: 10px;
  }
  /* Toute la largeur de l'en-tête rabat la ligne. */
  .rabat {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    cursor: pointer;
  }
  .rabat::after {
    content: '';
    position: absolute;
    inset: 0;
  }
  .lh2 {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: 12px;
    row-gap: 2px;
  }
  h4 {
    font-size: 15px;
    letter-spacing: 3px;
  }
  .puce {
    padding: 1px 7px;
    border: 1px solid currentColor;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .lsub {
    margin-left: auto;
    font-size: 13px;
    color: #8fb0d3;
  }
  .lsub .wa {
    color: #ffb547;
  }
  .mwl {
    font: 18px/1 var(--mono);
    color: #e8f3ff;
  }
  .verrou {
    display: flex;
    align-items: center;
    gap: 7px;
    font: 12px var(--mono);
    color: #ffcf7a;
  }

  /* Les étages. Étroit : l'un sous l'autre, l'eau qui descend ; large : côte à côte comme la
     maquette v4, les têtes sur une rangée, les pièces et les flux sur la suivante. */
  .etages {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    row-gap: 8px;
  }
  .etage-tete p {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
  }
  .barre {
    display: block;
    height: 3px;
    margin-top: 8px;
    background: rgba(120, 190, 255, 0.12);
  }
  .barre > span {
    display: block;
    height: 3px;
    background: rgba(143, 176, 211, 0.7);
  }
  .etage-tete.prod .k {
    color: #5fe0a0;
  }
  .etage-tete.prod .barre > span {
    background: rgba(95, 224, 160, 0.6);
  }
  .corps {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }
  /* D883 (maquette de Jonathan) : la grande carte de l'étage, son « Réglages », et dessous les petites cases
     de ses emplacements. */
  .piece.frein {
    border-color: rgba(255, 181, 71, 0.7);
  }
  .piece.frein .sous {
    color: #ffb547;
  }
  .ligne-bas {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }
  .regl {
    flex: none;
    padding: 3px 8px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    font: 600 10.5px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: #c9dbef;
  }
  .piece:hover:not(:disabled) .regl,
  .piece.choisie .regl {
    border-color: #43d1ff;
    color: #43d1ff;
  }
  .cases {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 4px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.55);
  }
  .case {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    width: 86px;
    aspect-ratio: 1;
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.28);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    text-align: center;
    cursor: pointer;
    transition:
      border-color 0.15s,
      box-shadow 0.15s;
  }
  .case.libre {
    border-style: dashed;
    color: #9fb6d3;
    font-size: 10.5px;
    line-height: 1.2;
  }
  .cg {
    font: 700 10.5px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .cv {
    font: 15px/1 var(--mono);
    white-space: nowrap;
  }
  .fleche {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 2px 0 6px;
  }
  .fleche svg {
    transform: rotate(90deg);
    width: 36px;
  }

  /* La grande carte de l'étage (D883). */
  .piece {
    display: flex;
    flex-direction: column;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
    transition:
      border-color 0.15s,
      box-shadow 0.15s;
  }
  .piece:hover,
  .piece.choisie,
  .case:hover,
  .case.choisie {
    border-color: #43d1ff;
    box-shadow: 0 10px 28px rgba(67, 209, 255, 0.18);
  }
  .photo {
    position: relative;
    display: block;
    aspect-ratio: 2 / 1;
    overflow: hidden;
  }
  .photo img {
    display: block;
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
  .gen {
    position: absolute;
    z-index: 1;
    left: 8px;
    bottom: 6px;
    padding: 1px 6px;
    background: rgba(2, 6, 14, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.3);
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .texte {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px 12px;
    min-width: 0;
  }
  .nom {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
  }
  .nom b {
    font: 600 15px var(--corps);
  }
  .v {
    font: 19px/1 var(--mono);
    white-space: nowrap;
  }
  .sous {
    font-size: 12.5px;
    color: #8fb0d3;
  }
  .piece:disabled,
  .case:disabled {
    cursor: default;
    box-shadow: none;
  }
  .piece:disabled {
    border-color: rgba(120, 190, 255, 0.22);
  }
  .ferme {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    padding: 4px 12px;
    border: 1px dashed rgba(120, 190, 255, 0.18);
    font-size: 12.5px;
    color: #93abcc;
  }

  /* La production de la ligne, au bout. */
  .sortie {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 16px 16px 12px;
    border: 1px solid rgba(95, 224, 160, 0.35);
    background: linear-gradient(180deg, rgba(95, 224, 160, 0.1), rgba(4, 10, 22, 0.75) 70%);
  }
  .total {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .net {
    font: 44px/0.95 var(--mono);
    color: #f4fff9;
  }
  .sortie .k {
    color: #5fe0a0;
  }
  dl {
    display: grid;
    grid-template-columns: 1fr auto;
    margin-top: 10px;
    font-size: 13px;
    color: #c9dbef;
  }
  dt,
  dd {
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  dd {
    font-family: var(--mono);
    text-align: right;
  }
  .pied {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding-top: 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  .pied p {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: #c9dbef;
  }
  .ligne-fermee {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border: 1px dashed rgba(120, 190, 255, 0.22);
    font-size: 12px;
    color: #93abcc;
  }

  /* Entre les deux : les trois étages côte à côte, sans les flux, et la production dessous. */
  @container (min-width: 520px) and (max-width: 859.98px) {
    .etages {
      grid-template-columns: repeat(3, minmax(0, 1fr));
      column-gap: 12px;
      row-gap: 10px;
    }
    .etage-tete {
      grid-row: 1;
      grid-column: var(--etage);
      display: flex;
      flex-direction: column;
      justify-content: flex-end;
    }
    .corps {
      grid-row: 1 / 3;
      grid-column: var(--etage);
    }
    .fleche {
      display: none;
    }
    .etage-tete.prod {
      grid-row: 3;
      margin-top: 6px;
    }
    .corps.prod {
      grid-row: 4;
    }
    .sortie {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr);
      align-items: center;
      column-gap: 28px;
    }
    .sortie dl {
      margin-top: 0;
    }
  }

  @container (min-width: 860px) {
    .etages {
      grid-template-columns:
        minmax(0, 1fr) 84px minmax(0, 1fr) 84px minmax(0, 1fr) 84px
        minmax(170px, 220px);
      row-gap: 14px;
    }
    /* Une tête qui passe sur deux lignes (« bride la ligne ») garde sa barre alignée sur les autres. */
    .etage-tete {
      grid-row: 1;
      grid-column: var(--col);
      display: flex;
      flex-direction: column;
      justify-content: flex-end;
    }
    .corps {
      grid-row: 1 / 3;
      grid-column: var(--col);
    }
    .corps.prod {
      grid-row: 2;
    }
    .fleche {
      grid-row: 1 / 3;
      grid-column: var(--col);
      flex-direction: column;
      align-self: start;
      gap: 6px;
      margin-top: 72px;
      padding: 0;
    }
    .fleche svg {
      transform: none;
      width: 72px;
    }
  }
  /* V5 (5) : écran bas, les cartes des machines s'élargissent (flèches plus courtes, têtes sur une ligne). */
  @media (max-height: 860px) {
    @container (min-width: 860px) {
      .etages {
        grid-template-columns:
          minmax(0, 1fr) 40px minmax(0, 1fr) 40px minmax(0, 1fr) 40px
          minmax(170px, 210px);
      }
      .fleche svg {
        width: 36px;
      }
      .etage-tete p {
        white-space: nowrap;
      }
      .etage-tete .k {
        letter-spacing: 0.08em;
      }
      p.ferme {
        gap: 6px;
        padding: 5px 8px;
        font-size: 11.5px;
        line-height: 1.25;
      }
    }
  }
</style>
