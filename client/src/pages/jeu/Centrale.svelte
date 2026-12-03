<script lang="ts">
  // La Centrale : puissance et réglage, lignes pompe → chaudière → turbine, outils, combustible.
  import { agir, apercu, enStock, generationsEnStock, jeu, nomObjet } from '../../lib/base.svelte';
  import Bloc from '../../lib/Bloc.svelte';
  import { CHEMINS } from '../../lib/ecrans';
  import { duree, mw, nombre, poids, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, COMBUSTIBLES, COULEURS_GENERATION, OUTIL_VIDE, OUTILS, PIECES, SIGNES } from '../../lib/icones';
  import Jauge from '../../lib/Jauge.svelte';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { Bilan } from '../../types/Bilan';
  import type { CalculLigne } from '../../types/CalculLigne';
  import type { Combustible } from '../../types/Combustible';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { Mode } from '../../types/Mode';
  import type { Outil } from '../../types/Outil';
  import type { Piece } from '../../types/Piece';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.centrale;
  const commun = textes.jeu.commun;
  const generations = textes.jeu.generations;
  const regles = jeu.catalogue!.centrale;

  const ORDRE_PIECES: Piece[] = ['pompe', 'chaudiere', 'turbine'];
  const TOUS_OUTILS: Outil[] = ['regulateur', 'economiseur', 'refroidisseur'];

  const centrale = $derived(vue.etat.centrale);
  const bilan = $derived(vue.bilan);
  const niveau = $derived(vue.etat.batiments.centrale?.niveau ?? 0);

  // --- Réglage de la puissance -----------------------------------------------------------------

  // Valeurs simples : elles ne « changent » que si le réglage enregistré change vraiment, et non
  // à chaque seconde quand la vue est recalculée.
  const modeActuel = $derived(vue.etat.centrale.mode);
  const chargeActuelle = $derived(vue.etat.centrale.charge_pct);
  const aRegulateur = $derived(centrale.outils.includes('regulateur'));

  let modeVoulu = $state<Mode>('manuel');
  let chargeVoulue = $state(100);
  $effect(() => {
    modeVoulu = modeActuel;
    chargeVoulue = chargeActuelle;
  });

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

  const echelle = $derived(Math.max(bilan.centrale.net_mw, bilan.demande_mw, 1) * 1.12);

  // --- Lignes et outils ------------------------------------------------------------------------

  const noteLignes = $derived(
    [
      centrale.lignes.length === 1 ? t.lignes_note_une : remplir(t.lignes_note_plusieurs, { n: centrale.lignes.length }),
      ...(vue.centrale.generation_max >= 1
        ? [remplir(t.generation_max, { gen: generations[vue.centrale.generation_max] ?? '' })]
        : []),
    ].join(' · '),
  );

  type Choix = { genre: 'piece'; ligne: number; piece: Piece } | { genre: 'outil'; emplacement: number } | null;
  let choix = $state<Choix>(null);

  function capacite(piece: Piece, generation: number): string {
    const g = regles.generation[generation];
    if (!g) return '';
    if (piece === 'pompe') return `${nombre(g.pompe_m3h)} m³/h`;
    if (piece === 'chaudiere') return `${nombre(g.chaudiere_th)} t/h`;
    return `${nombre(g.turbine_th)} t/h`;
  }

  function resume(calcul: CalculLigne | undefined): { texte: string; ton: string } {
    if (!calcul || (calcul.vapeur_th <= 0 && !(calcul.besoin_combustible && calcul.combustible === null))) {
      return { texte: t.a_l_arret, ton: 'ton-attention' };
    }
    if (calcul.besoin_combustible && calcul.combustible === null) {
      return { texte: t.sans_combustible, ton: 'ton-danger' };
    }
    let texte = remplir(t.vapeur, { n: nombre(calcul.vapeur_th, 1) });
    if (calcul.combustible !== null) {
      texte += ` · ${remplir(t.brule, { kg: nombre(calcul.combustible_kg_h), nom: nomObjet(calcul.combustible) })}`;
    }
    return { texte, ton: '' };
  }

  async function poser(ligne: number, piece: Piece, generation: number) {
    if (await agir({ type: 'poser_equipement', ligne, piece, generation }, t.pose)) choix = null;
  }
  async function retirer(ligne: number, piece: Piece) {
    if (await agir({ type: 'retirer_equipement', ligne, piece }, t.retire)) choix = null;
  }
  async function poserOutil(emplacement: number, outil: Outil) {
    if (await agir({ type: 'poser_outil', emplacement, outil }, t.pose)) choix = null;
  }
  async function retirerOutil(emplacement: number) {
    if (await agir({ type: 'retirer_outil', emplacement }, t.retire)) choix = null;
  }

  const outilsDisponibles = $derived(
    TOUS_OUTILS.filter((outil) => enStock(outil) >= 1 && !centrale.outils.includes(outil)),
  );

  // --- Combustible -----------------------------------------------------------------------------

  function deplacer(position: number, sens: -1 | 1) {
    const ordre: Combustible[] = [...centrale.priorites];
    const autre = position + sens;
    if (autre < 0 || autre >= ordre.length) return;
    [ordre[position], ordre[autre]] = [ordre[autre], ordre[position]];
    void agir({ type: 'ordre_combustibles', ordre });
  }

  // --- Consommateurs ---------------------------------------------------------------------------

  const consommateurs = $derived(
    (Object.entries(bilan.consommation_mw) as [IdBatiment, number][])
      .filter(([, valeur]) => valeur > 0)
      .sort((a, b) => b[1] - a[1]),
  );
  const plusGros = $derived(Math.max(1, ...consommateurs.map(([, valeur]) => valeur)));
</script>

<div class="grille">
  <Bloc titre={t.puissance} note={remplir(commun.niveau_long, { n: niveau })}>
    <div class="releve">
      <p>
        <span class="chiffre mono" class:ton-danger={bilan.alimentation < 0.999}>{nombre(bilan.centrale.net_mw)}</span>
        <span class="unite">MW · {t.net}</span>
      </p>
      <p class="demande">
        <span class="mono">{mw(bilan.demande_mw)}</span>
        <span class="unite">{t.demande}</span>
      </p>
    </div>
    <Jauge
      part={bilan.centrale.net_mw / echelle}
      repere={bilan.demande_mw / echelle}
      ton={bilan.alimentation < 0.999 ? 'danger' : 'ok'}
      libelle={t.jauge}
    />
    <dl class="mesures">
      <div>
        <dt>{t.brut}</dt>
        <dd>{mw(bilan.centrale.brut_mw)}</dd>
      </div>
      <div>
        <dt>{t.pompes}</dt>
        <dd>−{mw(bilan.centrale.pompes_mw)}</dd>
      </div>
      <div>
        <dt>{t.combustible_h}</dt>
        <dd>{nombre(bilan.centrale.combustible_kg_h)} kg/h</dd>
      </div>
      <div>
        <dt>{t.autonomie}</dt>
        <dd>{autonomie(bilan)}</dd>
      </div>
      <div>
        <dt>{t.usure}</dt>
        <dd class:ton-attention={bilan.usure_pct_h > 0}>{usure(bilan)}</dd>
      </div>
    </dl>

    <div class="reglage">
      <h3>{t.reglage}</h3>
      <div class="modes" role="group" aria-label={t.reglage}>
        <button class="mode" aria-pressed={modeVoulu === 'manuel'} onclick={() => (modeVoulu = 'manuel')}>
          {t.manuel}
        </button>
        <button
          class="mode"
          aria-pressed={modeVoulu === 'auto'}
          disabled={!aRegulateur}
          onclick={() => (modeVoulu = 'auto')}
        >
          {t.auto}
        </button>
      </div>
      {#if modeVoulu === 'auto'}
        <p class="aide">{t.auto_aide}</p>
      {:else}
        <label class="charge">
          <span class="ligne-charge">
            <span>{t.charge}</span>
            <span class="mono valeur" class:ton-attention={chargeVoulue > 100}>{chargeVoulue} %</span>
          </span>
          <input type="range" min="0" max={regles.charge_max_pct} step="5" bind:value={chargeVoulue} />
        </label>
        {#if chargeVoulue > 100}<p class="aide">{t.charge_aide}</p>{/if}
      {/if}
      {#if !aRegulateur}<p class="aide">{t.auto_sans_regulateur}</p>{/if}

      {#if prevu}
        <dl class="mesures apercu" aria-label={t.apercu}>
          <div>
            <dt>{t.net}</dt>
            <dd class:ton-danger={prevu.alimentation < 0.999}>
              {nombre(bilan.centrale.net_mw)} → {mw(prevu.centrale.net_mw)}
            </dd>
          </div>
          <div>
            <dt>{t.combustible_h}</dt>
            <dd>{nombre(bilan.centrale.combustible_kg_h)} → {nombre(prevu.centrale.combustible_kg_h)} kg/h</dd>
          </div>
          <div>
            <dt>{t.autonomie}</dt>
            <dd>{autonomie(prevu)}</dd>
          </div>
          <div>
            <dt>{t.usure}</dt>
            <dd class:ton-attention={prevu.usure_pct_h > 0}>{usure(prevu)}</dd>
          </div>
        </dl>
      {/if}

      {#if vue.centrale.verrou_restant_s > 0}
        <button class="bouton petit bloque" disabled>
          {remplir(t.verrouille, { rebours: rebours(vue.centrale.verrou_restant_s) })}
        </button>
      {:else}
        <button class="bouton petit" disabled={!modifie || jeu.occupe} class:bloque={!modifie} onclick={valider}>
          {t.valider}
        </button>
        <p class="discret">{t.verrou_aide}</p>
      {/if}
    </div>
  </Bloc>

  <Bloc titre={t.lignes} note={noteLignes}>
    <p class="aide">{t.ligne_aide}</p>
    {#each centrale.lignes as ligne, i (i)}
      {@const calcul = bilan.centrale.lignes[i]}
      {@const etat = resume(calcul)}
      <article class="ligne">
        <header>
          <h3>{remplir(t.ligne, { n: i + 1 })}</h3>
          <span class="mono">{mw((calcul?.mw ?? 0) - (calcul?.pompe_mw ?? 0))}</span>
        </header>
        <div class="cases">
          {#each ORDRE_PIECES as piece (piece)}
            {@const generation = ligne[piece]}
            {@const ouverte = choix?.genre === 'piece' && choix.ligne === i && choix.piece === piece}
            <button
              class="case"
              class:vide={generation === null}
              aria-expanded={ouverte}
              onclick={() => (choix = ouverte ? null : { genre: 'piece', ligne: i, piece })}
            >
              <Icone trace={PIECES[piece].trace} couleur={generation === null ? 'var(--discret)' : PIECES[piece].couleur} />
              <span class="nom">{nomObjet(piece)}</span>
              {#if generation === null}
                <span class="generation">{commun.vide}</span>
              {:else}
                <span class="generation" style:color={COULEURS_GENERATION[generation]}>{generations[generation]}</span>
                <span class="mono capacite">{capacite(piece, generation)}</span>
              {/if}
            </button>
          {/each}
        </div>
        <p class="resume {etat.ton}">{etat.texte}</p>

        {#if choix?.genre === 'piece' && choix.ligne === i}
          {@const piece = choix.piece}
          {@const options = generationsEnStock(piece)}
          <div class="choix">
            <p class="etiquette">{remplir(t.choisir, { nom: nomObjet(piece) })}</p>
            {#each options as generation (generation)}
              {@const verrou = generation > vue.centrale.generation_max}
              <button
                class="option"
                class:verrou
                disabled={jeu.occupe || verrou}
                onclick={() => poser(i, piece, generation)}
              >
                <span style:color={COULEURS_GENERATION[generation]}>{generations[generation]}</span>
                <span class="mono">{capacite(piece, generation)}</span>
                {#if verrou}
                  <span class="ton-attention">
                    {remplir(t.niveau_requis, { n: regles.generation[generation]?.niveau_requis ?? 0 })}
                  </span>
                {:else}
                  <span class="discret">{remplir(commun.en_stock, { n: enStock(`${piece}_${generation}`) })}</span>
                {/if}
              </button>
            {:else}
              <p class="aide">
                {commun.rien_en_stock}
                <Lien vers={CHEMINS.metropole}>{commun.acheter_metropole}</Lien>
              </p>
            {/each}
            <div class="pied">
              {#if ligne[piece] !== null}
                <button class="lien-bouton" disabled={jeu.occupe} onclick={() => retirer(i, piece)}>
                  {commun.retirer}
                </button>
              {/if}
              <button class="lien-bouton" onclick={() => (choix = null)}>{commun.fermer}</button>
            </div>
          </div>
        {/if}
      </article>
    {/each}
    {#if vue.centrale.prochaine_ligne_niveau !== undefined}
      <p class="discret">{remplir(t.prochaine_ligne, { n: vue.centrale.prochaine_ligne_niveau })}</p>
    {/if}
  </Bloc>

  <Bloc titre={t.combustible} note="{poids(bilan.stock_combustible_kg)} / {poids(bilan.capacite_combustible_kg)}">
    <Jauge
      part={bilan.capacite_combustible_kg > 0 ? bilan.stock_combustible_kg / bilan.capacite_combustible_kg : 0}
      ton={bilan.stock_combustible_kg > bilan.capacite_combustible_kg + 1e-6 ? 'attention' : 'accent'}
      libelle={t.stock_jauge}
    />
    <p class="aide">{t.priorite}</p>
    <ol class="combustibles">
      {#each centrale.priorites as combustible, position (combustible)}
        {@const enCentrale = centrale.stock[combustible] ?? 0}
        {@const reserve = enStock(combustible)}
        {@const brule = bilan.centrale.combustibles_kg_h[combustible] ?? 0}
        <li class:absent={enCentrale <= 0 && reserve <= 0}>
          <div class="ordre">
            <button
              class="bouton-icone"
              disabled={position === 0 || jeu.occupe}
              aria-label={remplir(t.monter, { nom: nomObjet(combustible) })}
              onclick={() => deplacer(position, -1)}
            >
              <Icone trace={SIGNES.haut} taille={18} />
            </button>
            <button
              class="bouton-icone"
              disabled={position === centrale.priorites.length - 1 || jeu.occupe}
              aria-label={remplir(t.descendre, { nom: nomObjet(combustible) })}
              onclick={() => deplacer(position, 1)}
            >
              <Icone trace={SIGNES.bas} taille={18} />
            </button>
          </div>
          <Icone trace={COMBUSTIBLES[combustible].trace} couleur={COMBUSTIBLES[combustible].couleur} />
          <div class="corps">
            <p class="nom">{nomObjet(combustible)}</p>
            <p class="mono detail">
              {poids(enCentrale)}{#if brule > 0}<span class="ton-attention"> · −{nombre(brule)} kg/h</span>{/if}
            </p>
            {#if reserve > 0}
              <p class="discret">{remplir(t.charger_aide, { n: poids(reserve) })}</p>
            {:else if combustible === 'nucleaire'}
              <p class="discret">{t.nucleaire_aide}</p>
            {/if}
          </div>
          <div class="gestes">
            {#if reserve > 0}
              <button
                class="bouton petit fantome"
                disabled={jeu.occupe}
                onclick={() => void agir({ type: 'ajouter_combustible', combustible, kg: reserve }, t.charge_fait)}
              >
                {t.charger}
              </button>
            {/if}
            {#if enCentrale > 0}
              <button
                class="lien-bouton"
                disabled={jeu.occupe}
                onclick={() => void agir({ type: 'retirer_combustible', combustible }, t.vide_fait)}
              >
                {t.vider}
              </button>
            {/if}
          </div>
        </li>
      {/each}
    </ol>
    <Lien vers={CHEMINS.metropole}>{commun.acheter_metropole}</Lien>
  </Bloc>

  <Bloc titre={t.outils} note={centrale.outils.length === 1
      ? t.outils_note_un
      : remplir(t.outils_note_plusieurs, { n: centrale.outils.length })}>
    <div class="outils">
      {#each centrale.outils as outil, emplacement (emplacement)}
        {@const ouvert = choix?.genre === 'outil' && choix.emplacement === emplacement}
        <button
          class="case large"
          class:vide={outil === null}
          aria-expanded={ouvert}
          onclick={() => (choix = ouvert ? null : { genre: 'outil', emplacement })}
        >
          {#if outil === null}
            <Icone trace={OUTIL_VIDE} couleur="var(--discret)" />
            <span class="generation">{t.outil_vide}</span>
          {:else}
            <Icone trace={OUTILS[outil].trace} couleur={OUTILS[outil].couleur} />
            <span class="nom">{nomObjet(outil)}</span>
            <span class="detail-outil">{textes.jeu.outils[outil]}</span>
          {/if}
        </button>
        {#if ouvert}
          <div class="choix">
            {#each outilsDisponibles as disponible (disponible)}
              <button class="option" disabled={jeu.occupe} onclick={() => poserOutil(emplacement, disponible)}>
                <span>{nomObjet(disponible)}</span>
                <span class="discret">{textes.jeu.outils[disponible]}</span>
              </button>
            {:else}
              <p class="aide">
                {commun.rien_en_stock}
                <Lien vers={CHEMINS.metropole}>{commun.acheter_metropole}</Lien>
              </p>
            {/each}
            <div class="pied">
              {#if outil !== null}
                <button class="lien-bouton" disabled={jeu.occupe} onclick={() => retirerOutil(emplacement)}>
                  {commun.retirer}
                </button>
              {/if}
              <button class="lien-bouton" onclick={() => (choix = null)}>{commun.fermer}</button>
            </div>
          </div>
        {/if}
      {/each}
    </div>

    <div class="etat">
      <h3>{t.etat}</h3>
      <p class="mono etat-valeur" class:ton-danger={bilan.etat_centrale_pct < 50}>
        {nombre(bilan.etat_centrale_pct)} %
      </p>
      <Jauge
        part={bilan.etat_centrale_pct / 100}
        ton={bilan.etat_centrale_pct < 50 ? 'danger' : bilan.etat_centrale_pct < 80 ? 'attention' : 'ok'}
        libelle={t.etat}
      />
      <p class="aide">{t.etat_aide}</p>
      {#if vue.centrale.reparation_tx > 0}
        <button
          class="bouton petit"
          class:bloque={vue.etat.tx < vue.centrale.reparation_tx}
          disabled={jeu.occupe || vue.etat.tx < vue.centrale.reparation_tx}
          onclick={() => void agir({ type: 'reparer_centrale' }, t.repare)}
        >
          {remplir(t.reparer, { tx: nombre(vue.centrale.reparation_tx) })}
        </button>
        <p class="discret">{t.reparer_par}</p>
      {/if}
    </div>
  </Bloc>

  <Bloc titre={t.consommateurs} note={mw(bilan.demande_mw)}>
    <ul class="consommateurs">
      {#each consommateurs as [id, valeur] (id)}
        <li>
          <Icone trace={BATIMENTS[id].trace} couleur={BATIMENTS[id].couleur} taille={18} />
          <span class="nom">{textes.jeu.batiments[id].nom}</span>
          <span class="barre"><span style:width="{(valeur / plusGros) * 100}%"></span></span>
          <span class="mono">{mw(valeur)}</span>
        </li>
      {/each}
    </ul>
    <p class="aide">{t.priorite_energie}</p>
  </Bloc>
</div>

<style>
  h3 {
    font-size: 0.86rem;
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: var(--secondaire);
  }

  /* Relevé de puissance. */
  .releve {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 1rem;
    flex-wrap: wrap;
  }
  .chiffre {
    font-size: 2.6rem;
    line-height: 1;
  }
  .unite {
    color: var(--secondaire);
    font: 600 0.78rem var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
  }
  .demande {
    text-align: right;
  }

  .reglage,
  .etat {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.65rem;
    padding-top: 0.9rem;
    border-top: 1px solid var(--lisere);
  }
  .reglage > :global(*),
  .etat > :global(.jauge) {
    max-width: 100%;
  }
  .etat :global(.jauge) {
    align-self: stretch;
  }
  .modes {
    display: flex;
    border: 1px solid var(--lisere-fort);
  }
  .mode {
    min-height: 40px;
    padding: 0 1.2rem;
    border: 0;
    background: transparent;
    color: var(--secondaire);
    font: 600 0.88rem var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .mode[aria-pressed='true'] {
    background: var(--accent);
    color: var(--sur-accent);
  }
  .mode:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .charge {
    align-self: stretch;
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }
  .ligne-charge {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    color: var(--secondaire);
  }
  .ligne-charge .valeur {
    color: var(--texte);
    font-size: 1.25rem;
  }
  input[type='range'] {
    width: 100%;
    height: 32px;
    accent-color: var(--accent);
    cursor: pointer;
  }
  .apercu {
    align-self: stretch;
    padding: 0.7rem 0.8rem;
    border: 1px dashed var(--lisere-fort);
  }
  .etat-valeur {
    font-size: 1.6rem;
    line-height: 1;
  }

  /* Lignes : trois cases. */
  .ligne {
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
    padding-top: 0.85rem;
    border-top: 1px solid var(--lisere);
  }
  .ligne header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  .cases {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 0.5rem;
  }
  .case {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.2rem;
    min-height: 104px;
    padding: 0.65rem 0.3rem;
    border: 1px solid var(--lisere-fort);
    border-radius: 3px;
    background: rgba(2, 6, 14, 0.55);
    color: var(--texte);
    font: inherit;
    text-align: center;
    cursor: pointer;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .case:hover,
  .case[aria-expanded='true'] {
    border-color: var(--accent);
    background: rgba(67, 209, 255, 0.07);
  }
  .case.vide {
    border-style: dashed;
    color: var(--secondaire);
  }
  .case .nom {
    font: 600 0.82rem var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  .generation {
    font-size: 0.86rem;
  }
  .capacite {
    font-size: 0.8rem;
    color: var(--secondaire);
  }
  .case.large {
    flex-direction: row;
    flex-wrap: wrap;
    justify-content: flex-start;
    gap: 0.3rem 0.65rem;
    min-height: 56px;
    padding: 0.6rem 0.8rem;
    text-align: left;
  }
  .detail-outil {
    flex-basis: 100%;
    color: var(--secondaire);
    font-size: 0.85rem;
  }
  .resume {
    font-size: 0.9rem;
    color: var(--secondaire);
  }
  .resume.ton-danger {
    color: var(--danger);
  }
  .resume.ton-attention {
    color: var(--attention);
  }

  /* Liste de choix ouverte sous une case. */
  .choix {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    padding: 0.75rem;
    border: 1px solid var(--lisere-fort);
    background: rgba(2, 6, 14, 0.7);
  }
  .option {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.2rem 0.9rem;
    min-height: 44px;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--lisere);
    border-radius: 3px;
    background: transparent;
    color: var(--texte);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .option:hover:not(:disabled) {
    border-color: var(--accent);
    background: rgba(67, 209, 255, 0.08);
  }
  .option:disabled {
    cursor: progress;
    opacity: 0.6;
  }
  .option.verrou:disabled {
    cursor: not-allowed;
    opacity: 1;
    border-style: dashed;
  }
  .pied {
    display: flex;
    gap: 1.25rem;
  }
  .pied .lien-bouton {
    padding: 0.5rem 0;
  }
  .outils {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  /* Combustibles, dans l'ordre où ils brûlent. */
  .combustibles {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
  }
  .combustibles li {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    padding: 0.55rem 0;
    border-top: 1px solid var(--lisere);
  }
  .combustibles li.absent .corps,
  .combustibles li.absent :global(svg) {
    opacity: 0.55;
  }
  .ordre {
    display: flex;
    gap: 0.25rem;
  }
  .corps {
    flex: 1;
    min-width: 0;
  }
  .corps .nom {
    font-weight: 600;
  }
  .detail {
    font-size: 0.9rem;
  }
  .gestes {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 0.2rem;
  }
  .gestes .lien-bouton {
    align-self: flex-end;
    padding: 0.35rem 0;
    font-size: 0.88rem;
  }

  .consommateurs {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
  }
  .consommateurs li {
    display: grid;
    grid-template-columns: auto minmax(0, 9.5rem) 1fr auto;
    align-items: center;
    gap: 0.6rem;
    font-size: 0.92rem;
  }
  .consommateurs .nom {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .barre {
    height: 6px;
    background: rgba(120, 190, 255, 0.12);
  }
  .barre span {
    display: block;
    height: 100%;
    background: var(--attention);
  }
  @media (max-width: 420px) {
    .consommateurs li {
      grid-template-columns: auto minmax(0, 1fr) 3.5rem auto;
    }
    .chiffre {
      font-size: 2.2rem;
    }
  }
</style>
