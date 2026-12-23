<script lang="ts">
  // D891 : un Superviseur en vue Composant, comme un bastion (Bastion.svelte) : la fiche (photo, identité, état),
  // puis ses bâtiments en lignes, chacun au niveau de son projet planétaire (chantier de la Capitale) : la Gare de
  // transit (les lots qu'il relaie), la Douane (les frais d'acheminement qu'il prélève), le Radar, le Globe et
  // l'Émetteur contre les vers (D828).
  import { api } from '../../lib/api';
  import GestionChantier from './GestionChantier.svelte';
  import ReparerAvecFlotte from './ReparerAvecFlotte.svelte';
  import {
    DEPOT_SUPERVISEUR,
    EMETTEUR,
    GARE,
    chanceReperage,
    detectionRegion,
    niveauEtat,
    niveauRadar,
    niveauStructure,
    tourellesStructure,
    niveauMaxEtat,
    RADAR,
    reglesFront,
    reglesSuperviseurs,
  } from '../../lib/batimentsEtat';
  import { heure, jeu, resumeStructure } from '../../lib/base.svelte';
  import ResumeCombat from './ResumeCombat.svelte';
  import { coordonnees, ecart, type Point } from '../../lib/carte';
  import { cheminBastion, cheminVue } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { dureeJeuReel, nombre, poids, remplir } from '../../lib/format';
  import { bastions, nomBastion, superviseurProche } from '../../lib/front';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { BANNIERES, IMAGES } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { magasinEtat } from '../../lib/missiles';
  import { nomRegion, regionSuperviseur } from '../../lib/regions';
  import textes from '../../textes/fr.json';
  import type { FrontBastion } from '../../types/FrontBastion';
  import type { LotFront } from '../../types/LotFront';
  import type { VueBase } from '../../types/VueBase';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import type { LigneVue } from '../../types/LigneVue';
  import { texteChantier } from '../../lib/chantierEtat';

  let { vue, numero }: { vue: VueBase; numero: number } = $props();

  const t = textes.jeu.superviseur;
  const tf = textes.jeu.front;
  const tv = textes.jeu.vehicule;
  const point = $derived((jeu.catalogue!.carte.superviseurs as Point[])[numero] ?? null);
  const id = $derived(`superviseur:${numero}`);
  const contre = $derived(magasinEtat(vue, id));
  const nom = $derived(remplir(textes.jeu.raid.nom_superviseur, { n: numero + 1 }));
  // D936 : la région du Superviseur (celle de la ville la plus proche), qui donne le niveau de son Radar.
  const regionRadar = $derived(regionSuperviseur(numero) ?? 'capitale');

  let instant = $state(Math.floor(heure()));
  $effect(() => {
    const minuteur = setInterval(() => (instant = Math.floor(heure())), 5000);
    return () => clearInterval(minuteur);
  });

  // L'état (D817), les prises de l'Essaim (D847), le rayon et les taxes prélevées viennent du serveur ; les lots en
  // transit du front de la planète (D864). Relus chaque minute.
  let pct = $state(100);
  // D1127 : à 0 %, infesté par l'Essaim jusqu'à sa désinfection.
  let infeste = $state(false);
  let prise = $state(false);
  let rayon = $state(0);
  // D1160, D1193 : ses propres réserves, les plaques de sa gare (son Chantier les pose).
  let plaques = $state(0);
  // D1167 : son Chantier (ses robots ouvriers).
  let chantier = $state<ChantierEtat | null>(null);
  $effect(() => {
    const planete = jeu.planete;
    const id = `superviseur:${numero}`;
    void vue.maintenant;
    api
      .chantiersEtat(planete)
      .then((r) => (chantier = r.find((c) => c.id === id) ?? null))
      .catch(() => (chantier = null));
  });
  /** D1193 : ses lignes : autant de trains à la fois vers les autres Superviseurs. */
  let ligne = $state<LigneVue | null>(null);
  $effect(() => {
    const rang = numero;
    void vue.maintenant;
    api
      .lignes()
      .then((r) => (ligne = r.superviseurs[rang] ?? null))
      .catch(() => (ligne = null));
  });
  let front = $state<FrontBastion[]>([]);
  $effect(() => {
    const planete = jeu.planete;
    const rang = numero;
    const lire = () => {
      void api
        .superviseurs(planete)
        .then((r) => {
          pct = r.etats[rang]?.pct ?? 100;
          infeste = r.etats[rang]?.infeste ?? false;
          prise = r.prises.includes(`superviseur:${rang}`);
          rayon = r.rayon_u;
          plaques = r.plaques_gares[rang] ?? 0;
        })
        .catch(() => {});
      void api
        .front()
        .then((f) => (front = f))
        .catch(() => {});
    };
    lire();
    const minuteur = setInterval(lire, 60_000);
    return () => clearInterval(minuteur);
  });

  const hs = $derived(prise || pct <= 0);
  const km = $derived.by(() => {
    if (!point) return 0;
    const e = ecart(vue.base as Point, point);
    return Math.hypot(e[0], e[1]) / 10;
  });
  const couvre = $derived(rayon > 0 && km * 10 <= rayon);
  /** Les bastions de sa région : ceux dont il est le Superviseur le plus proche (D862). */
  const region = $derived(
    bastions()
      .map((b, rang) => ({ b, rang }))
      .filter(({ b }) => superviseurProche(b.point as Point)?.numero === numero)
      .map(({ rang }) => rang),
  );
  /** Les envois à quai dans sa gare (D864, D1155 : un entrepôt de transit) : en attente d'un train ou de son convoi, vers
   *  quel bastion. Ceux à bord d'un train parti d'ici n'y sont plus. */
  const lots = $derived(
    front.flatMap((f) => f.lots.filter((l) => l.noeud === id && l.train == null).map((l): [number, LotFront] => [f.bastion, l])),
  );
  const kgTransit = $derived(lots.reduce((s, [, l]) => s + l.kg, 0));
  // D937 : ses bâtiments ont le niveau de sa région. D1193 : Gare, Dépôt, Enceinte (le Radar), et la Douane, module du
  // Chantier ; plus de Globe.
  const rf = $derived(reglesFront(regionRadar));
  const rs = $derived(reglesSuperviseurs(regionRadar));
  const capacite = $derived(rf.logistique.capacite_lots);
  const vers = $derived(vue.etat.chantiers?.[EMETTEUR]?.actif_jusqu_a ?? null);
  const versReste = $derived(vers != null && vers > instant ? vers - instant : 0);
  const couleurEtat = $derived(hs ? '#ff6b78' : pct < 100 ? '#ffb547' : '#5fe0a0');

  type Ligne = { id: string; image: string | undefined; nom: string; role: string; etat: string; pouvoir: string; ok: boolean; projet?: boolean; sansNiveau?: boolean; module?: boolean };
  const lignes = $derived.by((): Ligne[] => {
    const b = t.batiments;
    const p = t.pouvoirs;
    return [
      {
        id: GARE,
        image: IMAGES.supGare,
        nom: b.gare.nom,
        role: b.gare.role,
        etat: ligne ? remplir(t.trains_n, { n: ligne.prises, max: ligne.ouvertes }) : '',
        pouvoir: remplir(p.gare, { n: ligne?.totales ?? 0, ouvertes: ligne?.ouvertes ?? 0 }),
        ok: !hs && (ligne?.ouvertes ?? 0) > 0,
      },
      { id: DEPOT_SUPERVISEUR, image: BANNIERES.entrepot, nom: b.depot.nom, role: b.depot.role, etat: remplir(t.lots_n, { n: lots.length, cap: capacite }), pouvoir: remplir(p.depot, { n: capacite, kg: poids(kgTransit), plaques: nombre(plaques) }), ok: !hs && lots.length < capacite },
      { id: RADAR, image: IMAGES.supRadars, nom: b.radar.nom, role: b.radar.role, etat: hs ? t.eteint : t.en_veille, pouvoir: remplir(p.radar, { region: nomRegion(regionRadar), niveau: niveauRadar(regionRadar), max: rs.radar_max, reperage: nombre(chanceReperage(niveauRadar(regionRadar)), 1), pct: nombre(detectionRegion(regionRadar)), tourelles: tourellesStructure('superviseur').length }), ok: !hs },
      ...(chantier ? [{ id: 'chantier', image: BANNIERES.chantier, nom: textes.jeu.chantier_etat.nom, role: textes.jeu.chantier_etat.role, etat: remplir(textes.jeu.chantier_etat.robots, { n: chantier.robots }), pouvoir: texteChantier(chantier, pct, vue.maintenant), ok: !hs && chantier.robots > 0 && chantier.plaques > 0, sansNiveau: true }] : []),
      // D1193 (Preda, 18/12) : Teide Network News et l'Émetteur sont des modules de son Chantier (D1401 : plus de Douane).
      // D1175 (Preda, 17/12, Q-K87 : « le relais devient un bâtiment du Superviseur, Teide Network News, adapté à chaque
      // planète ») : il porte les alertes, les nouvelles de la planète et le tchat dans son rayon ; hors service, plus rien (D817).
      {
        id: 'tnn',
        image: IMAGES.supRelais,
        nom: remplir(b.tnn.nom, { planete: (textes.jeu.planetes as Record<string, string>)[jeu.planete] ?? jeu.planete }),
        role: b.tnn.role,
        etat: hs ? t.tnn_coupe : t.tnn_en_ligne,
        pouvoir: remplir(p.tnn, { rayon: nombre(rs.rayon_u) }),
        ok: !hs,
        sansNiveau: true,
        module: true,
      },
      { id: EMETTEUR, image: IMAGES.supVers, nom: b.emetteur.nom, role: b.emetteur.role, etat: versReste > 0 ? remplir(t.actif, { temps: dureeJeuReel(versReste) }) : t.repos, pouvoir: p.emetteur, ok: !hs && versReste > 0, projet: true, module: true },
    ];
  });

  function voirCarte() {
    ui.lieuCarte = `superviseur${numero}`;
    aller(cheminVue('planete', { genre: 'base' }));
  }
</script>

{#snippet jauge(libelle: string, valeur: string, pctJauge: number, couleur = '#43d1ff')}
  <div class="jauge">
    <p><span>{libelle}</span><b>{valeur}</b></p>
    <span class="fil"><span style:width="{Math.min(100, Math.max(0, pctJauge))}%" style:background={couleur}></span></span>
  </div>
{/snippet}

{#if point === null}
  <p class="introuvable">{nom}</p>
{:else}
  <div class="page-sup" class:etroit={ui.etroit}>
    <nav class="retour">
      <button class="jeton" onclick={voirCarte}><Icone trace={SIGNES.gauche} taille={14} />{tf.retour}</button>
      <span class="jeton mono">{nom}</span>
      <span class="jeton mono" style:color={couleurEtat}>{prise ? t.pris : hs ? t.hors_service : pct < 100 ? t.abime : t.en_service}</span>
    </nav>

    <section class="hero">
      <div class="photo" class:carcasse={hs}>
        <img src={IMAGES.superviseur} alt="" />
        {#if hs}<span class="etiquette">{prise ? t.pris : t.hors_service}</span>{/if}
      </div>
      <div class="identite">
        <h1>{nom}</h1>
        <p class="texte">{t.role}</p>
        <dl>
          <div><dt>{tv.position}</dt><dd>{coordonnees(point, 1)}</dd></div>
          <div><dt>{t.distance}</dt><dd>{remplir(textes.jeu.reseau.km, { km: nombre(km, km < 10 ? 1 : 0) })}</dd></div>
          <div><dt>{t.rayon}</dt><dd>{remplir(textes.jeu.reseau.km, { km: nombre(rayon / 10) })}</dd></div>
          <div><dt>{t.ta_base}</dt><dd class:vert={couvre}>{couvre ? t.dans_rayon : t.hors_rayon}</dd></div>
          <div>
            <dt>{textes.jeu.reseau.region}</dt>
            <dd>
              {#if region.length === 0}{textes.jeu.reseau.aucun}{/if}
              {#each region as r, k (r)}{k > 0 ? ' · ' : ''}<Lien vers={cheminBastion(r)}>{nomBastion(r)}</Lien>{/each}
            </dd>
          </div>
        </dl>
        <!-- D1112 : son résumé de combat, comme un véhicule. -->
        <ResumeCombat
          resume={resumeStructure('superviseur', niveauStructure('superviseur', regionRadar), [], prise ? 0 : pct)}
        />
      </div>
      <div class="mesures">
        <!-- D1432 : une seule fois son état, en jauge. -->
        {@render jauge(t.etat, `${Math.round(pct)} %`, pct, couleurEtat)}
        {#if prise}
          <p class="note rouge">{t.pris_texte}</p>
        {:else if infeste}
          <p class="note rouge">{t.panne}</p>
        {:else if hs}
          <p class="note rouge">{t.hs_texte}</p>
        {/if}
        {#if contre && !hs}
          <!-- D1820 : son système contre-mesure, contre les missiles des Raiders. -->
          {@render jauge(textes.jeu.contremesures_etat.titre, remplir(textes.jeu.contremesures_etat.valeur, contre), (100 * contre.n) / Math.max(1, contre.max), contre.n > 0 ? '#5fe0a0' : '#ff6b78')}
        {/if}
        <h3>{t.transit}</h3>
        {@render jauge(t.lots, `${lots.length} / ${capacite}`, (lots.length / Math.max(1, capacite)) * 100, lots.length >= capacite ? '#ff6b78' : '#43d1ff')}
        <p class="note">{remplir(t.transit_kg, { kg: poids(kgTransit) })}</p>
      </div>
    </section>

    <!-- Les bâtiments du Superviseur, comme les équipements d'un véhicule ; leur niveau vient de la Capitale. -->
    <section class="equipements">
      <h3>{t.batiments_titre}</h3>
      {#each lignes as c (c.id)}
        <article class:absent={!c.ok} class:module={c.module}>
          <span class="vue"><img src={c.image} alt="" /></span>
          <div class="nom">
            <b>
              {c.nom}
              {#if c.module}<span class="niv module-du">{t.module_chantier}</span>{/if}
              <!-- D936, D937 : ses bâtiments ont le niveau de sa région (10 à 100). -->
              {#if !c.sansNiveau}<span class="niv">{c.projet ? t.projet : `${remplir(tf.niv, { n: niveauEtat(c.id, regionRadar) })} / ${niveauMaxEtat(c.id)}`}</span>{/if}
            </b>
            <span>{c.etat}</span>
          </div>
          <div class="apports">
            <span>{c.role}</span>
            <span class="pouvoir">{c.pouvoir}</span>
            {#if c.id === 'chantier'}<ReparerAvecFlotte {vue} cible={`superviseur:${numero}`} {point} abimee={pct < 99.95 && !prise} /><GestionChantier {vue} id={`superviseur:${numero}`} {chantier} />{/if}
          </div>
          <div class="stock">
            {#if c.id === GARE}
              <!-- D1193 : ses lignes, les trains en route. -->
              {@render jauge(t.trains, ligne ? `${ligne.prises} / ${ligne.ouvertes}` : '—', ligne ? (ligne.prises / Math.max(1, ligne.ouvertes)) * 100 : 0, '#43d1ff')}
            {:else if c.id === DEPOT_SUPERVISEUR}
              {#if lots.length === 0}
                <span class="vide">{t.aucun_lot}</span>
              {:else}
                <ul class="lots">
                  {#each lots as [bastion, l], i (i)}
                    <li class:coince={l.coince}>
                      <span>{remplir(t.lot_pour, { nom: nomBastion(bastion) })}</span>
                      <span class="m">{poids(l.kg)}</span>
                      <span class="de">{l.pseudo ?? t.capitale}{l.coince ? ` · ${t.coince}` : ''}</span>
                    </li>
                  {/each}
                </ul>
              {/if}
            {:else if c.id === 'chantier'}
              <!-- D1167 : les plaques que ses robots ont à poser (celles de sa gare). -->
              <div class="gros"><b>{nombre(chantier?.plaques ?? 0)}</b> <span>{textes.jeu.chantier_etat.plaques_court}</span></div>
            {:else if c.id === 'tnn'}
              <!-- D1175 : le relais, en ligne tant que la tour tient. -->
              {@render jauge(t.etat, hs ? t.tnn_coupe : t.tnn_en_ligne, hs ? 0 : 100, couleurEtat)}
            {:else if c.id === RADAR}
              {@render jauge(t.reperage, `${nombre(chanceReperage(niveauRadar(regionRadar)), 1)} %`, chanceReperage(niveauRadar(regionRadar)), '#43d1ff')}
            {:else}
              {@render jauge(t.emetteur_jauge, versReste > 0 ? dureeJeuReel(versReste) : t.repos, versReste > 0 ? 100 : 0, '#c06bff')}
            {/if}
          </div>
        </article>
      {/each}
      <p class="note">{t.ameliorer} <Lien vers="/capitale/chantiers">{tf.ameliorer_lien}</Lien></p>
    </section>
  </div>
{/if}

<style>
  .page-sup {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 22px 18px 28px;
  }
  .page-sup.etroit {
    padding: 8px 10px 16px;
    gap: 10px;
  }
  .introuvable {
    padding: 24px 18px;
  }
  .hero {
    display: grid;
    grid-template-columns: minmax(220px, 1.15fr) minmax(210px, 1fr) minmax(210px, 1fr);
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  @container (max-width: 760px) {
    .hero {
      grid-template-columns: 1fr 1fr;
    }
    .photo {
      grid-column: 1 / -1;
      max-height: 210px;
    }
  }
  @container (max-width: 480px) {
    .hero {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  h1 {
    margin: 0;
    font-size: clamp(22px, 3vw, 30px);
    line-height: 1.1;
    letter-spacing: 4px;
  }
  h3 {
    margin: 0;
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .m {
    font-family: var(--mono, 'Share Tech Mono', monospace);
    font-variant-numeric: tabular-nums;
  }
  .retour {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .retour .jeton {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    padding: 0 12px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.8);
    color: #e8f3ff;
    font: 700 13px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .retour button.jeton {
    cursor: pointer;
  }
  .etroit .retour button.jeton,
  .etroit dd :global(a) {
    min-height: 44px;
  }
  .etroit dd :global(a) {
    display: inline-flex;
    align-items: center;
  }
  .etroit .niv,
  .etroit .lots .de {
    font-size: 12px;
  }
  .retour .mono {
    font: 12px var(--mono);
    letter-spacing: 0;
    text-transform: none;
    color: #9db6d8;
  }
  .photo {
    position: relative;
    min-height: 190px;
    overflow: hidden;
    background: #02060e;
  }
  .photo img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .carcasse img {
    filter: grayscale(0.85) brightness(0.6);
  }
  .etiquette {
    position: absolute;
    left: 10px;
    top: 10px;
    padding: 3px 10px;
    background: #ff6b78;
    color: #1c0206;
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .identite,
  .mesures {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    min-width: 0;
  }
  .texte {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: #b4cde6;
  }
  dl {
    margin: 0;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 4px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
  }
  dt {
    color: #9db6d8;
  }
  dd {
    margin: 0;
    color: #e8f3ff;
    font-weight: 600;
    text-align: right;
  }
  .vert {
    color: #5fe0a0;
  }
  .jauge p {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin: 0;
    font: 12px var(--mono);
    color: #9db6d8;
  }
  .jauge b {
    font-weight: 400;
    color: #e8f3ff;
  }
  .fil {
    display: block;
    height: 6px;
    background: rgba(120, 190, 255, 0.14);
  }
  .fil span {
    display: block;
    height: 100%;
    transition: width 0.6s;
  }
  .note {
    margin: 0;
    font-size: 12px;
    color: #9db6d8;
  }
  .note.rouge {
    color: #ff8a94;
  }
  .equipements {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  article {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    padding: 0 14px 0 0;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .absent {
    border: 1px dashed rgba(255, 181, 71, 0.6);
  }
  /* D1193 : les modules du Chantier, rangés sous lui. */
  article.module {
    margin-left: 28px;
  }
  .module-du {
    border-color: rgba(255, 181, 71, 0.5);
    color: #ffcf85;
  }
  .vue {
    flex: none;
    display: grid;
    place-items: center;
    width: var(--item);
    height: var(--item);
    overflow: hidden;
    background: #02060e;
  }
  .vue img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    flex: 0 1 210px;
    display: flex;
    flex-direction: column;
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .nom b {
    font: 700 16px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .niv {
    margin-left: 6px;
    padding: 1px 5px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    font: 600 10px var(--mono);
    letter-spacing: 0.06em;
    color: #7fe8ff;
    vertical-align: middle;
  }
  .apports {
    flex: 1 1 160px;
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
    padding: 4px 0;
    font-size: 13px;
    color: #c9dbef;
  }
  .pouvoir {
    color: #7fe8ff;
  }
  .stock {
    flex: 1 1 220px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px 0;
  }
  .vide {
    font-size: 12px;
    color: #6f88a8;
  }
  .lots {
    display: flex;
    flex-direction: column;
    max-height: 140px;
    overflow-y: auto;
  }
  .lots li {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0 10px;
    padding: 3px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 12px;
    color: #c9dbef;
  }
  .lots .de {
    grid-column: 1 / -1;
    font-size: 11px;
    color: #8fb0d3;
  }
  .lots li.coince,
  .lots li.coince .de {
    color: #ff8a94;
  }
  .gros {
    font-size: 13px;
    color: #9db6d8;
  }
  .gros b {
    font: 700 22px var(--mono);
    color: #e8f3ff;
  }
  @media (max-width: 900px) {
    .note :global(a) {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
    }
  }
</style>
