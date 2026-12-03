<script lang="ts">
  // La Centrale (maquette : brique Centrale) : énergie de la base, salle des machines (lignes
  // pompe → chaudière → turbine), outils, combustible et réglage de la puissance.
  // Un clic sur une case ouvre sa fiche (poser, retirer) ; rien ne se règle ici à l'aveugle.
  import { agir, apercu, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { couleurEtat } from '../../lib/batiments';
  import { duree, mw, nombre, poids, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, COMBUSTIBLES, COULEURS_GENERATION, OUTIL_VIDE, OUTILS, SIGNES } from '../../lib/icones';
  import { PHOTOS_PIECES } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { Bilan } from '../../types/Bilan';
  import type { CalculLigne } from '../../types/CalculLigne';
  import type { Combustible } from '../../types/Combustible';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { Mode } from '../../types/Mode';
  import type { Piece } from '../../types/Piece';
  import type { VueBase } from '../../types/VueBase';

  let { vue, compact = false }: { vue: VueBase; compact?: boolean } = $props();

  const t = textes.jeu.centrale;
  const generations = textes.jeu.generations;
  const regles = jeu.catalogue!.centrale;
  const ORDRE_PIECES: Piece[] = ['pompe', 'chaudiere', 'turbine'];

  const centrale = $derived(vue.etat.centrale);
  const bilan = $derived(vue.bilan);

  // --- Énergie de la base ----------------------------------------------------------------------

  const net = $derived(bilan.centrale.net_mw);
  const demande = $derived(bilan.demande_mw);
  const deficit = $derived(bilan.alimentation < 0.999);
  const echelle = $derived(Math.max(net, demande, bilan.capacite_mw, 1) * 1.1);

  let qui = $state(false);
  const consommateurs = $derived(
    (Object.entries(bilan.consommation_mw) as [IdBatiment, number][])
      .filter(([, valeur]) => valeur > 0)
      .sort((x, y) => y[1] - x[1]),
  );
  const plusGros = $derived(Math.max(1, ...consommateurs.map(([, valeur]) => valeur)));

  // --- Salle des machines ----------------------------------------------------------------------

  function capacite(piece: Piece, generation: number): string {
    const g = regles.generation[generation];
    if (!g) return '';
    if (piece === 'pompe') return `${nombre(g.pompe_m3h)} m³/h`;
    if (piece === 'chaudiere') return `${nombre(g.chaudiere_th)} t/h`;
    return `${nombre(g.turbine_th)} t/h`;
  }

  function etatLigne(calcul: CalculLigne | undefined): { puce: string; ton: 'ok' | 'wa' | 'ba'; detail: string } {
    if (calcul && calcul.besoin_combustible && calcul.combustible === null) {
      return { puce: t.sans_combustible, ton: 'ba', detail: t.sans_combustible_aide };
    }
    if (!calcul || calcul.vapeur_th <= 0) return { puce: t.a_l_arret, ton: 'wa', detail: t.ligne_incomplete };
    let detail = remplir(t.vapeur, { n: nombre(calcul.vapeur_th, 1) });
    if (calcul.combustible !== null) {
      detail += ` · ${remplir(t.brule, { kg: nombre(calcul.combustible_kg_h), nom: nomObjet(calcul.combustible) })}`;
    }
    return { puce: t.en_marche, ton: 'ok', detail };
  }

  /** L'équipement le plus faible d'une ligne en marche : c'est lui qui freine les deux autres. */
  function maillonFaible(calcul: CalculLigne | undefined): Piece | null {
    if (!calcul) return null;
    const forces: [Piece, number][] = [
      ['pompe', calcul.pompe_m3h],
      ['chaudiere', calcul.chaudiere_th],
      ['turbine', calcul.turbine_th],
    ];
    if (forces.some(([, force]) => force <= 0)) return null;
    const mini = Math.min(...forces.map(([, force]) => force));
    const faibles = forces.filter(([, force]) => force <= mini + 1e-9);
    return faibles.length === 1 ? faibles[0][0] : null;
  }

  // --- Combustible -----------------------------------------------------------------------------

  const partStock = $derived(
    bilan.capacite_combustible_kg > 0 ? bilan.stock_combustible_kg / bilan.capacite_combustible_kg : 0,
  );

  function deplacer(position: number, sens: -1 | 1) {
    const ordre: Combustible[] = [...centrale.priorites];
    const autre = position + sens;
    if (autre < 0 || autre >= ordre.length) return;
    [ordre[position], ordre[autre]] = [ordre[autre], ordre[position]];
    void agir({ type: 'ordre_combustibles', ordre });
  }

  // --- Puissance -------------------------------------------------------------------------------

  // Valeurs simples : elles ne « changent » que si le réglage enregistré change vraiment, et non
  // à chaque seconde quand la vue est recalculée.
  const modeActuel = $derived(vue.etat.centrale.mode);
  const chargeActuelle = $derived(vue.etat.centrale.charge_pct);
  const aRegulateur = $derived(centrale.outils.includes('regulateur'));
  const verrou = $derived(vue.centrale.verrou_restant_s);

  let modeVoulu = $state<Mode>('manuel');
  let chargeVoulue = $state(100);
  function annuler() {
    modeVoulu = modeActuel;
    chargeVoulue = chargeActuelle;
  }
  $effect(annuler);

  const modifie = $derived(
    modeVoulu !== modeActuel || (modeVoulu === 'manuel' && chargeVoulue !== chargeActuelle),
  );
  const prevu = $derived.by((): Bilan | null => {
    if (!modifie) return null;
    const mode = modeVoulu;
    const charge = chargeVoulue;
    return apercu((etat) => {
      etat.centrale.mode = mode;
      etat.centrale.charge_pct = charge;
    });
  });

  async function valider() {
    await agir({ type: 'regler_puissance', mode: modeVoulu, charge_pct: chargeVoulue }, t.regle);
  }

  function autonomie(b: Bilan): string {
    return b.autonomie_h === undefined ? t.autonomie_infinie : duree(b.autonomie_h * 3600);
  }
  function usure(b: Bilan): string {
    return b.usure_pct_h > 0 ? remplir(t.usure_h, { pct: nombre(b.usure_pct_h, 1) }) : t.aucune_usure;
  }
  function ecart(avant: number, apres: number, unite: string): string {
    const d = apres - avant;
    if (Math.abs(d) < 0.05) return '=';
    return `${d > 0 ? '+' : '−'}${nombre(Math.abs(d), Math.abs(d) < 10 ? 1 : 0)} ${unite}`;
  }

  const reglageApplique = $derived(
    modeActuel === 'auto' ? t.auto : `${t.manuel} · ${chargeActuelle} %`,
  );
  const surcadence = $derived((100 / regles.charge_max_pct) * 100);
</script>

<div class="cjx" class:m={compact}>
  <!-- Énergie de la base -->
  <section class="panel">
    <div class="ph">
      <h3>{t.energie_base}</h3>
      <span class="suite" class:ba={deficit}>{nombre(net)} / {mw(demande)}</span>
    </div>
    <div class="pb">
      <dl class="nombres">
        <div>
          <dt class="lab">{t.produit}</dt>
          <dd class:ba={deficit}>{nombre(net)}<small> MW</small></dd>
        </div>
        <div>
          <dt class="lab">{t.consomme}</dt>
          <dd>{nombre(demande)}<small> MW</small></dd>
        </div>
        <div>
          <dt class="lab">{t.capacite}</dt>
          <dd>{nombre(bilan.capacite_mw)}<small> MW</small></dd>
        </div>
        <div>
          <dt class="lab">{deficit ? t.manque : t.reserve}</dt>
          <dd class={deficit ? 'ba' : 'ok'}>{nombre(Math.abs(net - demande))}<small> MW</small></dd>
        </div>
      </dl>
      <div class="en-bar" role="img" aria-label={t.jauge}>
        <span class="plein" class:rouge={deficit} style:width="{(net / echelle) * 100}%"></span>
        <span class="zone" style:left="{(bilan.capacite_mw / echelle) * 100}%"></span>
        <span class="repere" style:left="{(demande / echelle) * 100}%"></span>
      </div>
      <p class="legende">
        <span><i class="l-plein"></i>{t.legende_produit}</span>
        <span><i class="l-repere"></i>{t.legende_demande}</span>
        <span><i class="l-zone"></i>{t.legende_capacite}</span>
      </p>
      <button class="lien" aria-expanded={qui} onclick={() => (qui = !qui)}>
        {t.qui_consomme}
        <Icone trace={qui ? SIGNES.haut : SIGNES.bas} taille={14} />
      </button>
      {#if qui}
        <ul class="cons-box">
          {#each consommateurs as [id, valeur] (id)}
            <li>
              <Icone trace={BATIMENTS[id].trace} couleur={BATIMENTS[id].couleur} taille={16} />
              <span class="nom">{textes.jeu.batiments[id].nom}</span>
              <span class="fil"><span style:width="{(valeur / plusGros) * 100}%" style:background="#ffb547"></span></span>
              <span class="mono">{mw(valeur)}</span>
            </li>
          {/each}
          <li class="note">{t.priorite_energie}</li>
        </ul>
      {/if}
    </div>
  </section>

  <!-- Salle des machines -->
  <section class="panel">
    <div class="ph">
      <h3>{t.salle}</h3>
      <span class="suite">
        {vue.centrale.generation_max >= 1
          ? remplir(t.generation_max, { gen: generations[vue.centrale.generation_max] ?? '' })
          : t.generation_origine}
      </span>
    </div>
    <div class="pb">
      <p class="note">{t.ligne_aide}</p>
      {#each centrale.lignes as ligne, i (i)}
        {@const calcul = bilan.centrale.lignes[i]}
        {@const etat = etatLigne(calcul)}
        {@const faible = maillonFaible(calcul)}
        <article class="ligne">
          <header class="lh2">
            <h4>{remplir(t.ligne, { n: i + 1 })}</h4>
            <span class="puce {etat.ton}">{etat.puce}</span>
            <span class="mwl">{nombre((calcul?.mw ?? 0) - (calcul?.pompe_mw ?? 0), 1)}<small> MW</small></span>
          </header>
          <p class="lsub">{etat.detail}</p>
          <div class="cards">
            {#each ORDRE_PIECES as piece (piece)}
              {@const generation = ligne[piece]}
              <button
                class="card"
                class:vide={generation === null}
                class:choisie={estSelection({ genre: 'piece', ligne: i, piece })}
                onclick={() => basculer({ genre: 'piece', ligne: i, piece })}
              >
                <img src={PHOTOS_PIECES[piece]} alt="" />
                <span class="type">{nomObjet(piece)}</span>
                {#if generation === null}
                  <span class="gen">{t.case_vide}</span>
                  <span class="cap">{t.poser_ici}</span>
                {:else}
                  <span class="gen" style:color={COULEURS_GENERATION[generation]}>{generations[generation]}</span>
                  <span class="cap">{capacite(piece, generation)}</span>
                  {#if faible === piece}<span class="frein">{t.freine}</span>{/if}
                {/if}
              </button>
            {/each}
          </div>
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

  <!-- Outils -->
  <section class="panel">
    <div class="ph">
      <h3>{t.outils}</h3>
      <span class="suite">
        {centrale.outils.filter((outil) => outil !== null).length} / {centrale.outils.length}
      </span>
    </div>
    <div class="pb outils">
      {#each centrale.outils as outil, emplacement (emplacement)}
        <button
          class="slot"
          class:vide={outil === null}
          class:choisie={estSelection({ genre: 'outil', emplacement })}
          onclick={() => basculer({ genre: 'outil', emplacement })}
        >
          {#if outil === null}
            <span class="picto"><Icone trace={OUTIL_VIDE} couleur="#5c7a9c" /></span>
            <span class="corps"><span class="nom">{t.outil_vide}</span><span class="desc">{t.outil_vide_aide}</span></span>
          {:else}
            <span class="picto"><Icone trace={OUTILS[outil].trace} couleur={OUTILS[outil].couleur} /></span>
            <span class="corps">
              <span class="nom">{nomObjet(outil)}</span>
              <span class="desc">{textes.jeu.outils[outil]}</span>
            </span>
          {/if}
        </button>
      {/each}
    </div>
  </section>

  <div class="duo">
    <!-- Combustible -->
    <section class="panel">
      <div class="ph">
        <h3>{t.combustible}</h3>
        <span class="suite">{poids(bilan.stock_combustible_kg)} / {poids(bilan.capacite_combustible_kg)}</span>
      </div>
      <div class="pb">
        <div class="jauge" role="img" aria-label={t.stock_jauge}>
          <span style:width="{Math.min(100, partStock * 100)}%" class:trop={partStock > 1 + 1e-6}></span>
        </div>
        <div class="cases">
          {#each centrale.priorites as combustible (combustible)}
            {@const enCentrale = centrale.stock[combustible] ?? 0}
            {@const reserve = enStock(combustible)}
            <button
              class="case"
              class:absent={enCentrale <= 0 && reserve <= 0}
              class:choisie={estSelection({ genre: 'combustible', combustible })}
              onclick={() => basculer({ genre: 'combustible', combustible })}
            >
              <Icone trace={COMBUSTIBLES[combustible].trace} couleur={COMBUSTIBLES[combustible].couleur} taille={24} />
              <span class="nom">{nomObjet(combustible)}</span>
              <span class="kg">{poids(enCentrale)}</span>
              {#if reserve > 0}<span class="reserve">+{poids(reserve)}</span>{/if}
            </button>
          {/each}
        </div>

        <p class="lab">{t.priorite}</p>
        <ol class="pr">
          {#each centrale.priorites as combustible, position (combustible)}
            {@const brule = bilan.centrale.combustibles_kg_h[combustible] ?? 0}
            <li>
              <span class="rang">{position + 1}</span>
              <span class="nom">{nomObjet(combustible)}</span>
              {#if brule > 0}<span class="en-cours">{t.en_cours} · {nombre(brule)} kg/h</span>{/if}
              <button
                class="fleche"
                disabled={position === 0 || jeu.occupe}
                aria-label={remplir(t.monter, { nom: nomObjet(combustible) })}
                onclick={() => deplacer(position, -1)}
              >
                <Icone trace={SIGNES.haut} taille={16} />
              </button>
              <button
                class="fleche"
                disabled={position === centrale.priorites.length - 1 || jeu.occupe}
                aria-label={remplir(t.descendre, { nom: nomObjet(combustible) })}
                onclick={() => deplacer(position, 1)}
              >
                <Icone trace={SIGNES.bas} taille={16} />
              </button>
            </li>
          {/each}
        </ol>
        <p class="note">{t.priorite_aide}</p>
      </div>
    </section>

    <!-- Puissance -->
    <section class="panel">
      <div class="ph">
        <h3>{t.puissance}</h3>
        <span class="suite">{t.applique} : {reglageApplique}</span>
      </div>
      <div class="pb">
        <div class="seg" role="group" aria-label={t.reglage}>
          <button aria-pressed={modeVoulu === 'manuel'} disabled={verrou > 0} onclick={() => (modeVoulu = 'manuel')}>
            {t.manuel}
          </button>
          <button
            aria-pressed={modeVoulu === 'auto'}
            disabled={!aRegulateur || verrou > 0}
            onclick={() => (modeVoulu = 'auto')}
          >
            {t.auto}
          </button>
        </div>
        {#if !aRegulateur}<p class="note">{t.auto_sans_regulateur}</p>{/if}

        {#if modeVoulu === 'auto'}
          <p class="note">{t.auto_aide}</p>
        {:else}
          <label class="charge">
            <span class="ligne-charge">
              <span class="lab">{t.charge}</span>
              <span class="valeur" class:wa={chargeVoulue > 100}>{chargeVoulue} %</span>
            </span>
            <span class="piste">
              <span class="zones"><i style:left="{surcadence}%"></i></span>
              <input
                type="range"
                min="0"
                max={regles.charge_max_pct}
                step="5"
                disabled={verrou > 0}
                bind:value={chargeVoulue}
              />
            </span>
            <span class="graduations" aria-hidden="true">
              <span>0</span>
              <span style:left="{surcadence / 2}%">50</span>
              <span style:left="{surcadence}%">100</span>
              <span class="fin">{regles.charge_max_pct} %</span>
            </span>
          </label>
          {#if chargeVoulue > 100}<p class="note wa">{t.charge_aide}</p>{/if}
        {/if}

        {#if prevu}
          <div class="pend">
            <table class="prev">
              <caption class="lab">{t.si_valide}</caption>
              <thead>
                <tr>
                  <td></td>
                  <th scope="col">{t.maintenant}</th>
                  <th scope="col">{t.apres}</th>
                  <th scope="col">{t.ecart}</th>
                </tr>
              </thead>
              <tbody>
                <tr>
                  <th scope="row">{t.net}</th>
                  <td>{mw(net)}</td>
                  <td class:ba={prevu.alimentation < 0.999}>{mw(prevu.centrale.net_mw)}</td>
                  <td>{ecart(net, prevu.centrale.net_mw, 'MW')}</td>
                </tr>
                <tr>
                  <th scope="row">{t.combustible_h}</th>
                  <td>{nombre(bilan.centrale.combustible_kg_h)} kg/h</td>
                  <td>{nombre(prevu.centrale.combustible_kg_h)} kg/h</td>
                  <td>{ecart(bilan.centrale.combustible_kg_h, prevu.centrale.combustible_kg_h, 'kg/h')}</td>
                </tr>
                <tr>
                  <th scope="row">{t.autonomie}</th>
                  <td>{autonomie(bilan)}</td>
                  <td colspan="2">{autonomie(prevu)}</td>
                </tr>
                <tr>
                  <th scope="row">{t.usure}</th>
                  <td>{usure(bilan)}</td>
                  <td colspan="2" class:wa={prevu.usure_pct_h > 0}>{usure(prevu)}</td>
                </tr>
              </tbody>
            </table>
            <div class="actions">
              <button class="btn sm ghost" onclick={annuler}>{t.annuler}</button>
              <button class="btn sm plein" disabled={jeu.occupe || verrou > 0} onclick={valider}>{t.valider}</button>
            </div>
          </div>
        {/if}

        {#if verrou > 0}
          <p class="verrou">
            <Icone trace={SIGNES.cadenas} taille={14} />
            {remplir(t.verrouille, { rebours: rebours(verrou) })}
          </p>
        {:else}
          <p class="note">{remplir(t.verrou_aide, { duree: duree(regles.verrou_s) })}</p>
        {/if}

        <dl class="kvl">
          <dt>{t.brut}</dt>
          <dd>{mw(bilan.centrale.brut_mw)}</dd>
          <dt>{t.pompes}</dt>
          <dd>−{mw(bilan.centrale.pompes_mw)}</dd>
          <dt>{t.combustible_h}</dt>
          <dd>{nombre(bilan.centrale.combustible_kg_h)} kg/h</dd>
          <dt>{t.autonomie}</dt>
          <dd>{autonomie(bilan)}</dd>
          <dt>{t.usure}</dt>
          <dd class:wa={bilan.usure_pct_h > 0}>{usure(bilan)}</dd>
          <dt>{t.etat}</dt>
          <dd style:color={couleurEtat(bilan.etat_centrale_pct)}>{nombre(bilan.etat_centrale_pct)} %</dd>
        </dl>
        <p class="note">{remplir(t.etat_aide, { n: regles.etat_min_surcadence_pct })}</p>
        {#if vue.centrale.reparation_tx > 0}
          <button
            class="btn warn"
            disabled={jeu.occupe || vue.etat.tx < vue.centrale.reparation_tx}
            onclick={() => void agir({ type: 'reparer_centrale' }, t.repare)}
          >
            {remplir(t.reparer, { tx: nombre(vue.centrale.reparation_tx) })}
          </button>
          <p class="note">{t.reparer_par}</p>
        {/if}
      </div>
    </section>
  </div>
</div>

<style>
  .cjx {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  small {
    font-size: 0.6em;
    color: #8fb0d3;
  }

  /* --- Énergie ------------------------------------------------------------------------------- */
  .nombres {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
    margin: 0;
  }
  .nombres dd {
    margin: 2px 0 0;
    font: 19px/1.1 var(--mono);
    color: #e8f3ff;
  }
  .en-bar {
    position: relative;
    height: 12px;
    background: rgba(120, 190, 255, 0.1);
    overflow: hidden;
  }
  .plein {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    background: #43d1ff;
    transition: width 0.4s;
  }
  .plein.rouge {
    background: #ff6b6b;
  }
  .zone,
  .l-zone {
    background: repeating-linear-gradient(135deg, rgba(255, 181, 71, 0.5) 0 2px, transparent 2px 5px);
  }
  .zone {
    position: absolute;
    top: 0;
    bottom: 0;
    right: 0;
  }
  .repere {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: #fff;
    box-shadow: 0 0 4px #000;
  }
  .legende {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    font-size: 11px;
    color: #8fb0d3;
  }
  .legende span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .legende i {
    display: block;
    width: 12px;
    height: 8px;
  }
  .l-plein {
    background: #43d1ff;
  }
  .legende .l-repere {
    width: 2px;
    height: 10px;
    background: #fff;
  }
  .lien {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 28px;
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cons-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    background: rgba(0, 0, 0, 0.25);
    border: 1px solid rgba(120, 190, 255, 0.1);
  }
  .cons-box li:not(.note) {
    display: grid;
    grid-template-columns: 16px minmax(0, 130px) minmax(30px, 1fr) auto;
    align-items: center;
    gap: 10px;
    font-size: 12px;
  }
  .cons-box .nom {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .cons-box .mono {
    color: #e8f3ff;
  }

  /* --- Salle des machines -------------------------------------------------------------------- */
  .ligne {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .lh2 {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  h4 {
    font-size: 13px;
    letter-spacing: 3px;
  }
  .puce {
    padding: 1px 7px;
    border: 1px solid currentColor;
    font: 700 10px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .mwl {
    margin-left: auto;
    font: 20px/1 var(--mono);
    color: #e8f3ff;
  }
  .lsub {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .card {
    position: relative;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: auto auto auto 1fr;
    column-gap: 10px;
    align-items: start;
    min-height: 76px;
    padding: 6px 10px 6px 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .card:hover,
  .card.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .card img {
    grid-row: 1 / -1;
    width: clamp(64px, 11cqw, 104px);
    aspect-ratio: 1;
    object-fit: cover;
  }
  .card.vide {
    border-style: dashed;
  }
  .card.vide img {
    filter: grayscale(1) brightness(0.4);
  }
  .type {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .gen {
    font-size: 13px;
  }
  .cap {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .card.vide .gen,
  .card.vide .cap {
    color: #8fb0d3;
  }
  .frein {
    align-self: end;
    font: 700 9.5px var(--titre);
    letter-spacing: 1.5px;
    color: #ffcf7a;
    text-transform: uppercase;
  }
  .ligne-fermee {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border: 1px dashed rgba(120, 190, 255, 0.22);
    font-size: 12px;
    color: #6f88ad;
  }

  /* --- Outils -------------------------------------------------------------------------------- */
  .pb.outils {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 8px;
  }
  .slot {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 56px;
    padding: 4px 10px 4px 4px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
  }
  .slot:hover,
  .slot.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .slot.vide {
    border-style: dashed;
  }
  .slot .picto {
    width: 46px;
    height: 46px;
  }
  .corps {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .corps .nom {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .desc {
    font-size: 11px;
    color: #8fb0d3;
  }

  /* --- Combustible et puissance --------------------------------------------------------------- */
  .duo {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    align-items: start;
  }
  .jauge {
    height: 10px;
    background: rgba(120, 190, 255, 0.1);
    overflow: hidden;
  }
  .jauge span {
    display: block;
    height: 100%;
    background: #ffb547;
    transition: width 0.4s;
  }
  .jauge span.trop {
    background: #ff6b6b;
  }
  .cases {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 6px;
  }
  .case {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    min-height: 84px;
    padding: 8px 2px 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    cursor: pointer;
    min-width: 0;
  }
  .case:hover,
  .case.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .case.absent {
    opacity: 0.5;
  }
  .case .nom {
    max-width: 100%;
    font: 600 10px var(--titre);
    letter-spacing: 0.5px;
    text-transform: uppercase;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .kg {
    font: 12px var(--mono);
    color: #e8f3ff;
  }
  .reserve {
    font: 10px var(--mono);
    color: #5fe0a0;
  }
  .pr {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .pr li {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding-left: 8px;
    background: rgba(0, 0, 0, 0.25);
    font-size: 12px;
  }
  .rang {
    font: 12px var(--mono);
    color: #6f88ad;
  }
  .pr .nom {
    flex: 1;
    min-width: 0;
    color: #e8f3ff;
  }
  .en-cours {
    font: 700 10px var(--titre);
    letter-spacing: 1px;
    color: #5fe0a0;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .fleche {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 0;
    border-left: 1px solid rgba(120, 190, 255, 0.12);
    background: transparent;
    color: #9fdcff;
    cursor: pointer;
  }
  .fleche:disabled {
    opacity: 0.25;
    cursor: not-allowed;
  }

  .seg {
    display: flex;
    align-self: flex-start;
    border: 1px solid rgba(120, 190, 255, 0.3);
  }
  .seg button {
    height: 32px;
    padding: 0 18px;
    border: 0;
    background: transparent;
    color: #8fb0d3;
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .seg button[aria-pressed='true'] {
    background: #43d1ff;
    color: #03101c;
  }
  .seg button:disabled {
    cursor: not-allowed;
  }
  .seg button:disabled:not([aria-pressed='true']) {
    opacity: 0.4;
  }
  .charge {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .ligne-charge {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  .valeur {
    font: 20px/1 var(--mono);
    color: #e8f3ff;
  }
  .piste {
    position: relative;
    display: block;
    height: 28px;
  }
  .zones {
    position: absolute;
    left: 0;
    right: 0;
    top: 11px;
    height: 6px;
    background: rgba(120, 190, 255, 0.14);
    pointer-events: none;
  }
  .zones i {
    position: absolute;
    top: 0;
    bottom: 0;
    right: 0;
    background: rgba(255, 181, 71, 0.55);
  }
  input[type='range'] {
    position: relative;
    width: 100%;
    height: 28px;
    margin: 0;
    background: transparent;
    accent-color: #43d1ff;
    cursor: pointer;
    appearance: none;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 6px;
    background: transparent;
  }
  input[type='range']::-moz-range-track {
    height: 6px;
    background: transparent;
  }
  input[type='range']::-webkit-slider-thumb {
    appearance: none;
    width: 14px;
    height: 22px;
    margin-top: -8px;
    border: 2px solid #03101c;
    background: #43d1ff;
    box-shadow: 0 0 8px rgba(67, 209, 255, 0.6);
  }
  input[type='range']::-moz-range-thumb {
    width: 12px;
    height: 20px;
    border: 2px solid #03101c;
    border-radius: 0;
    background: #43d1ff;
  }
  input[type='range']:disabled {
    cursor: not-allowed;
    opacity: 0.5;
  }
  .graduations {
    position: relative;
    display: block;
    height: 14px;
    font: 10px var(--mono);
    color: #6f88ad;
  }
  .graduations span {
    position: absolute;
    top: 0;
    transform: translateX(-50%);
  }
  .graduations span:first-child {
    transform: none;
  }
  .graduations .fin {
    right: 0;
    transform: none;
  }
  .pend {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px 12px;
    border: 1px solid rgba(67, 209, 255, 0.4);
    background: rgba(67, 209, 255, 0.05);
  }
  .prev {
    width: 100%;
    border-collapse: collapse;
    font: 12px var(--mono);
  }
  .prev caption {
    padding-bottom: 6px;
    text-align: left;
  }
  .prev th {
    font: 600 10px var(--titre);
    letter-spacing: 1.5px;
    color: #8fb0d3;
    text-align: left;
    text-transform: uppercase;
  }
  .prev td,
  .prev th {
    padding: 3px 8px 3px 0;
  }
  .prev tbody td {
    color: #e8f3ff;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .verrou {
    display: flex;
    align-items: center;
    gap: 7px;
    font: 12px var(--mono);
    color: #ffcf7a;
  }

  /* --- Étroit -------------------------------------------------------------------------------- */
  @container (max-width: 760px) {
    .duo {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container (max-width: 520px) {
    .nombres {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .card {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto;
      justify-items: center;
      padding: 6px 4px 8px;
      text-align: center;
    }
    .card img {
      grid-row: auto;
      width: 100%;
      max-width: 96px;
      margin-bottom: 4px;
    }
    .cons-box li:not(.note) {
      grid-template-columns: 16px minmax(0, 1fr) 50px auto;
    }
  }
  .m .fleche {
    width: 40px;
    height: 40px;
  }
  .m .seg button {
    height: 40px;
  }
</style>
