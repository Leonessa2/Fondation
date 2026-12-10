<script lang="ts">
  // Les lignes du Centre d'exploitation minière (D548) : chaque ligne puise dans une source (le
  // sous-sol de la planète, une mine…) et reçoit ses équipements, les robots. Les robots remplissent
  // les lignes dans l'ordre ; un clic ouvre leur fiche dans le visiophone. Dessin de la maquette v4
  // (D590) : par ligne, l'entrée → les robots → la réserve de l'Entrepôt.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { cheminBatiment } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { dureeJeuReel, nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { CATEGORIES, COULEURS_GENERATION, SIGNES } from '../../lib/icones';
  import { BANNIERES, photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import CarteMachine from './circuit/CarteMachine.svelte';
  import Circuit from './circuit/Circuit.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.mine;
  const catalogue = jeu.catalogue!;
  const r = catalogue.production.foreuse;
  const SOUS_SOL = 'sous_sol';
  const ROMAINS = ['', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X'];
  const ORANGE = '#e0803a';
  /** Pendant la prise en main, le sous-sol donne encore le minerai brut. */
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  /** Les sources possibles : le sous-sol (tout le monde l'a), puis les deux gisements de la base (D279), après la prise en main. */
  const choixSources = $derived([SOUS_SOL, ...(libre ? (vue.etat.foreuse.gisements ?? []) : [])]);
  const nomSource = (id: string) => (id === SOUS_SOL ? t.sources.sous_sol : nomObjet(id));

  const niveau = $derived(vue.etat.batiments.foreuse?.niveau ?? 0);
  const nombreLignes = $derived(niveau === 0 ? 1 : r.cases_base + Math.floor(niveau / r.cases_tous_les));
  const parLigne = $derived(niveau === 0 ? r.places_niveau_0 : r.robots_par_case);
  /** Niveau du bâtiment qui ouvre la ligne suivante. */
  const prochainNiveau = $derived((nombreLignes + 1 - r.cases_base) * r.cases_tous_les);
  const kgRobot = (g: number) => (g === 0 ? r.entretien.kg_h : (r.robx[g - 1]?.kg_h ?? 0));
  /** Les robots en marche : les premiers, autant que le CPU en laisse. */
  const actifs = $derived(vue.bilan.robots_actifs);
  const nominal = $derived(vue.etat.foreuse.robots.slice(0, actifs).reduce((s, g) => s + kgRobot(g), 0));
  const debit = $derived(vue.bilan.machines.foreuse?.debit_h ?? 0);
  const lignes = $derived(
    Array.from({ length: nombreLignes }, (_, i) => {
      const debut = i * parLigne;
      const robots = vue.etat.foreuse.robots.slice(debut, debut + parLigne);
      const enMarche = robots.slice(0, Math.max(0, actifs - debut));
      const kg = enMarche.reduce((s, g) => s + kgRobot(g), 0);
      return {
        i,
        source: vue.etat.foreuse.sources[i] ?? SOUS_SOL,
        // D838 : le temps qui reste avant de pouvoir changer de nouveau de source.
        attente: Math.max(0, (vue.etat.foreuse.changements?.[i] ?? 0) - vue.maintenant),
        robots,
        arretes: robots.length - enMarche.length,
        // Le débit réel de la ligne : sa part du débit de la machine.
        kg: nominal > 0 ? (debit * kg) / nominal : 0,
      };
    }),
  );
  /** Les robots se posent dans la première ligne qui a de la place. */
  const premiereLibre = $derived(lignes.findIndex((l) => l.robots.length < parLigne));

  /** La réserve : ce que la mine a déjà rangé dans l'Entrepôt. */
  const reserve = $derived.by(() => {
    const ids = libre ? catalogue.roches.roche.map((x) => x.id) : [r.objet];
    const liste = ids
      .map((id) => ({ id, kg: vue.etat.entrepot[id] ?? 0 }))
      .filter((x) => x.kg > 1e-6)
      .sort((a, b) => b.kg - a.kg);
    const total = liste.reduce((s, x) => s + x.kg, 0);
    const autres = liste.slice(4);
    return { total, premiers: liste.slice(0, 4), autres: autres.length, autresKg: autres.reduce((s, x) => s + x.kg, 0) };
  });
  const produit = $derived(libre ? t.roches_brutes : nomObjet(r.objet).toLowerCase());

  /** D838 : le changement d'entrée attend d'être validé, car la ligne ne pourra plus changer avant un moment. */
  let demande = $state<{ ligne: number; source: string } | null>(null);
  function valider() {
    if (demande === null) return;
    const { ligne, source } = demande;
    demande = null;
    void agir({ type: 'choisir_source', ligne, source }, remplir(t.choisie, { n: ligne + 1, nom: nomSource(source) }));
  }
  const court = (n: number) => nombre(n, Math.abs(n) < 10 && Math.abs(n % 1) >= 0.05 ? 1 : 0);
</script>

{#each lignes as ligne (ligne.i)}
  {@const libres = parLigne - ligne.robots.length}
  <Panneau
    titre={remplir(t.ligne, { n: ligne.i + 1 })}
    badge={ligne.kg > 1e-6 ? t.en_production : ligne.robots.length > 0 ? t.a_l_arret : t.en_attente}
    ton={ligne.kg > 1e-6 ? 'vert' : 'orange'}
    droite={remplir(t.resume, { n: ligne.robots.length, total: parLigne, kg: court(ligne.kg), quoi: produit })}
    aide={ligne.i === lignes.length - 1 ? (!libre ? t.aide_minerai : ligne.source === SOUS_SOL ? t.aide_roches : t.aide_gisement) : ''}
  >
    <Circuit
      colonnes="minmax(200px, 230px) var(--fleche, 88px) minmax(0, 1fr) var(--fleche, 88px) minmax(220px, 260px)"
      serre="minmax(140px, 170px) var(--fleche) minmax(0, 1fr) var(--fleche) minmax(160px, 190px)"
    >
      <ColonneTete titre={t.entree} col={1} />
      <div class="entree" style:--col={1}>
        <CarteMachine
          image={ligne.source === SOUS_SOL ? BANNIERES.foreuse : photoObjet(ligne.source)}
          titre={nomSource(ligne.source)}
          sous={ligne.source === SOUS_SOL
            ? choixSources.length === 1
              ? `${t.gisement} : ${t.aucun_gisement_court}`
              : libre
                ? t.melange
                : nomObjet(r.objet)
            : t.gisement_mine}
          hauteur={100}
        />
        {#if choixSources.length > 1}
          <div class="sources" role="radiogroup" aria-label={t.entree}>
            {#each choixSources as id (id)}
              <button
                class="source"
                role="radio"
                aria-checked={id === ligne.source}
                class:visee={demande?.ligne === ligne.i && demande.source === id}
                disabled={jeu.occupe || !libre || (ligne.attente > 0 && id !== ligne.source)}
                onclick={() => (demande = id === ligne.source ? null : { ligne: ligne.i, source: id })}
              >
                {nomSource(id)}
              </button>
            {/each}
          </div>
          {#if demande?.ligne === ligne.i}
            <div class="valider" role="alertdialog" aria-label={t.entree}>
              <p><b>{remplir(t.changer_vers, { n: ligne.i + 1, nom: nomSource(demande.source) })}</b></p>
              <p>{remplir(t.changer_delai, { temps: dureeJeuReel(r.delai_source_s) })}</p>
              <div class="boutons">
                <button class="oui" disabled={jeu.occupe} onclick={valider}>{t.valider}</button>
                <button class="non" onclick={() => (demande = null)}>{t.annuler}</button>
              </div>
            </div>
          {:else if ligne.attente > 0}
            <p class="attente">
              <Icone trace={SIGNES.cadenas} taille={12} />
              {remplir(t.attente_source, { temps: dureeJeuReel(ligne.attente) })}
            </p>
          {/if}
        {/if}
      </div>
      <FlecheFlux haut={40} col={2} />

      <ColonneTete
        titre={remplir(t.robots_titre, { n: ligne.robots.length })}
        valeur={court(ligne.kg)}
        unite="kg/h"
        col={3}
      />
      <div class="robots" style:--col={3}>
        {#each ligne.robots as g, k (k)}
          {@const photo = photoObjet(`robx_${g}`)}
          {@const arret = k >= ligne.robots.length - ligne.arretes}
          <button
            class="robot"
            title={nomObjet(`robx_${g}`)}
            class:arret
            class:choisie={estSelection({ genre: 'pose', sorte: 'robots', generation: g })}
            onclick={() => basculer({ genre: 'pose', sorte: 'robots', generation: g })}
          >
            <span class="photo">
              {#if photo}<img src={photo} alt="" />{:else}<Icone trace={CATEGORIES.robot.trace} couleur={COULEURS_GENERATION[g]} taille={30} />{/if}
              {#if arret || g > 0}<span class="tag">{arret ? t.arret_cpu : `Gen ${ROMAINS[g] ?? g}`}</span>{/if}
            </span>
            <span class="nom"><b>{nomObjet(`robx_${g}`)}</b><span class="v">{nombre(kgRobot(g))}<small> kg/h</small></span></span>
          </button>
        {/each}
        {#each Array(Math.max(0, libres)) as _, k (k)}
          {#if ligne.i === premiereLibre}
            <button
              class="robot libre"
              class:choisie={estSelection({ genre: 'libre', sorte: 'robots' })}
              onclick={() => basculer({ genre: 'libre', sorte: 'robots' })}
            >
              <Icone trace={SIGNES.plus} taille={16} couleur="#6f88ad" />
              <span>{t.poser}</span>
            </button>
          {:else}
            <span class="robot libre attend"><span>{t.poser}</span></span>
          {/if}
        {/each}
      </div>
      <FlecheFlux haut={40} col={4} />

      <ColonneTete titre={t.reserve} couleur={ORANGE} col={5} />
      <div class="reserve" style:--col={5}>
        <span class="gros">{nombre(reserve.total)}</span>
        <span class="k">{remplir(t.kg_de, { quoi: produit })}</span>
        {#if reserve.total > 0}
          <span class="barre" aria-hidden="true">
            {#each reserve.premiers as x, k (x.id)}
              <span style:flex-grow={x.kg} style:opacity={1 - k * 0.15}></span>
            {/each}
            {#if reserve.autresKg > 0}<span class="reste" style:flex-grow={reserve.autresKg}></span>{/if}
          </span>
          <ul>
            {#each reserve.premiers as x (x.id)}
              <li><span><i></i>{nomObjet(x.id)}</span><span class="m">{poids(x.kg)}</span></li>
            {/each}
            {#if reserve.autres > 0}
              <li class="autres"><span>{remplir(t.autres, { n: reserve.autres })}</span><span class="m">{poids(reserve.autresKg)}</span></li>
            {/if}
          </ul>
        {/if}
        <button class="lien" onclick={() => aller(cheminBatiment('entrepot'))}>{t.voir_entrepot} ›</button>
      </div>
    </Circuit>
  </Panneau>
{/each}

<p class="verrou">
  <Icone trace={SIGNES.cadenas} taille={14} />
  {remplir(t.ligne, { n: nombreLignes + 1 })} · {remplir(t.verrou, { n: prochainNiveau })}
</p>

<style>
  .entree {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .sources {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .source {
    padding: 4px 8px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.7);
    color: #c9dbef;
    font-size: 12px;
    cursor: pointer;
  }
  .source[aria-checked='true'] {
    border-color: #43d1ff;
    color: #e8f3ff;
  }
  .source:disabled {
    cursor: default;
    opacity: 0.5;
  }
  .source[aria-checked='true']:disabled {
    opacity: 1;
  }
  .source.visee {
    border-color: #e0803a;
    color: #ffd9b8;
  }
  .valider {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border: 1px solid rgba(224, 128, 58, 0.6);
    background: rgba(224, 128, 58, 0.08);
    font-size: 12px;
    color: #c9dbef;
  }
  .valider b {
    color: #e8f3ff;
    font-weight: 600;
  }
  .boutons {
    display: flex;
    gap: 6px;
  }
  .boutons button {
    padding: 4px 12px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(4, 10, 22, 0.8);
    color: #c9dbef;
    font-size: 12px;
    cursor: pointer;
  }
  .boutons .oui {
    border-color: #e0803a;
    background: rgba(224, 128, 58, 0.25);
    color: #fff;
  }
  .attente {
    display: flex;
    align-items: center;
    gap: 6px;
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .robots {
    display: grid;
    grid-template-columns: repeat(auto-fill, var(--item-largeur));
    gap: 8px;
  }
  .robot {
    display: flex;
    flex-direction: column;
    width: var(--item-largeur);
    height: var(--item-hauteur);
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .robot:hover,
  .robot.choisie {
    border-color: #43d1ff;
  }
  .robot.arret {
    opacity: 0.6;
  }
  .photo {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
    height: var(--item-photo);
    overflow: hidden;
    background: radial-gradient(circle at 50% 45%, rgba(67, 209, 255, 0.12), rgba(4, 10, 22, 0.95) 70%);
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .tag {
    position: absolute;
    left: 8px;
    bottom: 6px;
    padding: 0 6px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(2, 6, 14, 0.85);
    font: 700 11px var(--titre);
    letter-spacing: 0.12em;
    color: #c9dbef;
    text-transform: uppercase;
  }
  .nom {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    padding: 4px 0 0;
  }
  .nom b {
    overflow: hidden;
    font: 400 13px var(--corps);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .v {
    font: 12px var(--mono);
    white-space: nowrap;
  }
  .v small {
    font-size: 11px;
    color: #6f88ad;
  }
  .robot.libre {
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: 1px dashed rgba(120, 190, 255, 0.35);
    background: rgba(4, 10, 22, 0.4);
    color: #c9dbef;
    font-size: 13px;
    text-align: center;
  }
  .robot.libre.attend {
    cursor: default;
    opacity: 0.55;
  }
  .reserve {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 14px 12px;
    border: 1px solid rgba(224, 128, 58, 0.45);
    background: linear-gradient(180deg, rgba(224, 128, 58, 0.1), rgba(4, 10, 22, 0.8) 60%);
  }
  .gros {
    font: 32px/0.95 var(--mono);
    color: #e8f3ff;
  }
  .k {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    color: #e0803a;
    text-transform: uppercase;
  }
  .barre {
    display: flex;
    gap: 3px;
    height: 6px;
  }
  .barre span {
    flex-basis: 0;
    background: #e0803a;
  }
  .barre .reste {
    background: rgba(224, 128, 58, 0.25);
  }
  ul {
    display: flex;
    flex-direction: column;
  }
  li {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 4px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 13px;
    color: #c9dbef;
  }
  li i {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 8px;
    background: #e0803a;
  }
  li.autres {
    color: #8fb0d3;
  }
  .m {
    font-family: var(--mono);
    white-space: nowrap;
  }
  .lien {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font-size: 13px;
    cursor: pointer;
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
</style>
