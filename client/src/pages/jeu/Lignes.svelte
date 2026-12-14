<script lang="ts">
  // Les lignes de l'Excavation (D548) : chaque ligne puise dans une source (le
  // sous-sol de la planète, une mine…) et reçoit ses équipements, les robots. Les robots remplissent
  // les lignes dans l'ordre ; un clic ouvre leur fiche dans le visiophone. Dessin de la maquette v4
  // (D590) : par ligne, l'entrée → les robots → la réserve de l'Entrepôt.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { profondeurLigne } from '../../lib/batiments';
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

  // D917 : `seule` : la sous-page d'une ligne n'en montre qu'une.
  let { vue, seule = null }: { vue: VueBase; seule?: number | null } = $props();

  const t = textes.jeu.mine;
  const tr = textes.jeu.recherches;
  const tm = textes.jeu.modules_ligne;
  const tp = textes.jeu.production;
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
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

  /** D887 : le stockage de l'Excavation, ce qu'elle a foré et pas encore vidé vers l'Entrepôt. */
  const stock = $derived.by(() => {
    const s = vue.batiments.find((b) => b.id === 'foreuse')?.stockage ?? null;
    const liste = Object.entries(s?.contenu ?? {})
      .map(([id, kg]) => ({ id, kg: kg ?? 0 }))
      .filter((x) => x.kg > 1e-6)
      .sort((a, b) => b.kg - a.kg);
    const autres = liste.slice(4);
    const total = s?.poids_kg ?? 0;
    const capacite = s?.capacite_kg ?? 0;
    return {
      total,
      capacite,
      plein: capacite > 0 && total >= capacite - 1e-6,
      premiers: liste.slice(0, 4),
      autres: autres.length,
      autresKg: autres.reduce((somme, x) => somme + x.kg, 0),
    };
  });
  const produit = $derived(libre ? t.roches_brutes : nomObjet(r.objet).toLowerCase());

  const court = (n: number) => nombre(n, Math.abs(n) < 10 && Math.abs(n % 1) >= 0.05 ? 1 : 0);
</script>

{#each lignes.filter((l) => seule === null || l.i === seule) as ligne (ligne.i)}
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
          sous={!libre
            ? ligne.source === SOUS_SOL
              ? nomObjet(r.objet)
              : t.gisement_mine
            : `${profondeurLigne(jeu.catalogue!, vue, ligne.i) === 0 ? tr.surface : remplir(tr.a_m, { m: profondeurLigne(jeu.catalogue!, vue, ligne.i) })} · ${
                ligne.source === SOUS_SOL
                  ? choixSources.length === 1
                    ? `${t.gisement} : ${t.aucun_gisement_court}`
                    : t.melange
                  : t.gisement_mine
              }`}
          hauteur={100}
        />
        <!-- D887 : ce que la ligne excave se règle dans le visiophone (sous-sol ou gisements de la base). -->
        <button
          class="btn sm ghost regl"
          class:choisi={estSelection({ genre: 'source', ligne: ligne.i })}
          aria-pressed={estSelection({ genre: 'source', ligne: ligne.i })}
          disabled={!libre}
          onclick={() => basculer({ genre: 'source', ligne: ligne.i })}
        >
          {t.reglages}
        </button>
        <!-- D943 : le module de vidage de la ligne (fabriqué par les Workers) ; sa fiche s'ouvre dans le visiophone. -->
        <button
          class="btn sm ghost regl module"
          class:pose={(vue.etat.foreuse.vidages ?? []).includes(ligne.i)}
          class:choisi={estSelection({ genre: 'module_ligne', batiment: 'foreuse', ligne: ligne.i })}
          aria-pressed={estSelection({ genre: 'module_ligne', batiment: 'foreuse', ligne: ligne.i })}
          disabled={!libre}
          onclick={() => basculer({ genre: 'module_ligne', batiment: 'foreuse', ligne: ligne.i })}
        >
          {tm.bouton_vidage} · {(vue.etat.foreuse.vidages ?? []).includes(ligne.i) ? tm.pose : tm.sans_module}
        </button>
        {#if ligne.attente > 0}
          <p class="attente">
            <Icone trace={SIGNES.cadenas} taille={12} />
            {remplir(t.attente_source, { temps: dureeJeuReel(ligne.attente) })}
          </p>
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

      <!-- D887 : tout ce que fore l'Excavation reste dans son stockage, que le joueur vide vers l'Entrepôt. -->
      <ColonneTete titre={t.stockage} couleur={ORANGE} col={5} />
      <div class="reserve" class:plein={stock.plein} style:--col={5}>
        <span class="gros">{nombre(stock.total)}&nbsp;<small>/ {nombre(stock.capacite)} kg</small></span>
        <span class="barre" aria-hidden="true">
          {#each stock.premiers as x, k (x.id)}
            <span style:flex-grow={x.kg} style:opacity={1 - k * 0.15}></span>
          {/each}
          {#if stock.autresKg > 0}<span class="reste" style:flex-grow={stock.autresKg}></span>{/if}
          <span class="vide-reste" style:flex-grow={Math.max(0, stock.capacite - stock.total)}></span>
        </span>
        {#if stock.plein}<p class="alerte">{t.plein_vider}</p>{/if}
        {#if stock.premiers.length > 0}
          <ul>
            {#each stock.premiers as x (x.id)}
              <li><span><i></i>{nomObjet(x.id)}</span><span class="m">{poids(x.kg)}</span></li>
            {/each}
            {#if stock.autres > 0}
              <li class="autres"><span>{remplir(t.autres, { n: stock.autres })}</span><span class="m">{poids(stock.autresKg)}</span></li>
            {/if}
          </ul>
        {/if}
        {#if libre}
          <button
            class="btn sm vider"
            disabled={jeu.occupe || stock.total <= 1e-6}
            onclick={() => void agir({ type: 'vider', batiment: 'foreuse' }, remplir(tp.vide_fait, { nom: noms.foreuse.nom }))}
          >
            {tp.vider}
          </button>
        {/if}
        <button class="lien" onclick={() => aller(cheminBatiment('entrepot'))}>{t.voir_entrepot} ›</button>
      </div>
    </Circuit>
  </Panneau>
{/each}

{#if seule === null || seule === nombreLignes - 1}
<p class="verrou">
  <Icone trace={SIGNES.cadenas} taille={14} />
  {remplir(t.ligne, { n: nombreLignes + 1 })} · {remplir(t.verrou, { n: prochainNiveau })}
</p>
{/if}

<style>

  .regl.module.pose {
    border-color: rgba(63, 214, 198, 0.6);
    color: #3fd6c6;
  }
  .entree {
    display: flex;
    flex-direction: column;
    gap: 8px;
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
  .regl {
    align-self: flex-start;
  }
  .regl.choisi {
    border-color: #43d1ff;
    color: #43d1ff;
  }
  .vider {
    align-self: stretch;
    margin-top: 6px;
  }
  .alerte {
    margin: 0;
    font-size: 12px;
    color: #ff8a6c;
  }
  .reserve.plein .barre {
    outline: 1px solid #ff8a6c;
  }
  .vide-reste {
    background: transparent !important;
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
