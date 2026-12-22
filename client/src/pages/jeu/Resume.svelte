<script lang="ts" module>
  import type { IdBatiment } from '../../types/IdBatiment';

  // Durée la plus longue vue pour chaque recharge : sert à dessiner sa barre de progression.
  const departs = new Map<IdBatiment, number>();
</script>

<script lang="ts">
  // Le résumé de la base (maquette : anneau d'état, « à faire », chiffres clés, recharges).
  import { nomObjet, quantiteCourte, resumeStructure } from '../../lib/base.svelte';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { niveauBase } from '../../lib/ventes.svelte';
  import CombatAVoir from './CombatAVoir.svelte';
  import ResumeCombat from './ResumeCombat.svelte';
  import AppeauAccueil from './AppeauAccueil.svelte';
  import Imprevu from './Imprevu.svelte';
  import { alertes, couleurEtat } from '../../lib/batiments';
  import { debit, duree, nombre, rebours, remplir } from '../../lib/format';
  import { absence, absenceLue, pendantLAbsence } from '../../lib/absence.svelte';
  import { nouveaux } from '../../lib/rapports.svelte';
  import { CHEMIN_HISTORIQUE, cheminRapport } from '../../lib/ecrans';
  import { suivreLien } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import type { Snippet } from 'svelte';
  import type { Ligne } from '../../lib/journal';
  import { TUTO } from '../../lib/visio.svelte';
  import ReglerIci from './ReglerIci.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  // `children` : le carnet du téléphone, posé après « À faire » (D1432).
  let { vue, children }: { vue: VueBase; children?: Snippet } = $props();

  const t = textes.jeu.resume;
  const noms = textes.jeu.batiments;

  const b = $derived(vue.bilan);
  const etat = $derived(b.etat_base_pct);
  // D1510 : la première horde a son panneau juste au-dessus (Horde.svelte) : elle ne se redit pas ici.
  const aFaire = $derived(alertes(vue).filter((a) => a.cle !== 'vague' || !vue.etat.vague?.premiere || vue.etat.tutoriel < TUTO.LIBRE));
  /** D1543 : la base est à l'arrêt ou presque : ce qui la relance passe avant la victoire et les nouvelles de la nuit. */
  const presse = $derived(vue.etat.tutoriel >= TUTO.LIBRE && (b.alimentation < 0.5 || b.entrepot_bloque));
  // D1429 : « Pendant ton absence », en tête de l'avant-poste ; six lignes, le reste dans l'Historique.
  // D1524 : la victoire que la carte juste au-dessus annonce déjà ne se redit pas ; une défaite, si : sa ligne en dit plus.
  const dite = $derived(nouveaux(vue)[0]);
  const manques = $derived(
    pendantLAbsence(vue).filter((l) => !(dite && l.ton === 'ok' && l.lien?.chemin === cheminRapport(dite.instant))),
  );
  /** « NNN : … », la source une seule fois. */
  const avecSource = (l: Ligne) => (!l.source || l.texte.toUpperCase().startsWith(l.source.toUpperCase()) ? l.texte : `${l.source} : ${l.texte}`);
  const vagueEnRoute = $derived(alertes(vue).some((a) => a.cle === 'vague'));

  const PERIMETRE = 2 * Math.PI * 50;

  // D1414 : la Centrale et l'Entrepôt toujours, puis chaque bâtiment qui n'est pas à 100 %, le pire d'abord.
  const abimes = $derived(
    vue.batiments
      .filter((x) => x.connecte && x.id !== 'centrale' && x.id !== 'entrepot' && x.etat_pct < 99.95)
      .sort((x, y) => x.etat_pct - y.etat_pct),
  );
  // D1416 : d'abord ce qui fait l'état : ses bâtiments, et les dégâts reçus.
  const degats = $derived(Math.min(100, Math.max(0, vue.etat.degats_pct)));
  const batiments = $derived(degats < 100 ? Math.min(100, etat / (1 - degats / 100)) : 0);
  // D1432 : seulement ce qui fait baisser le grand chiffre.
  const mesures = $derived(
    [
      { nom: t.centrale, pct: b.etat_centrale_pct },
      { nom: t.entrepot, pct: vue.batiments.find((x) => x.id === 'entrepot')?.etat_pct ?? 100 },
      ...abimes.map((x) => ({ nom: noms[x.id].nom, pct: x.etat_pct })),
      { nom: t.rendement, pct: b.rendement * 100 },
    ].filter((m) => m.pct < 99.95),
  );

  const cles = $derived([
    {
      nom: t.energie,
      // D1432 : le même ordre que l'en-tête : demandé / produit.
      valeur: `${nombre(b.demande_mw)} / ${nombre(b.centrale.net_mw + b.reseau_mw)}`,
      unite: 'MW',
      sous: b.autonomie_h === undefined ? t.sans_combustible : remplir(t.autonomie, { duree: duree(b.autonomie_h * 3600) }),
      alerte: b.alimentation < 0.999,
    },
    {
      nom: t.cpu,
      valeur: `${b.cpu_utilise} / ${b.cpu_total}`,
      unite: '',
      sous: remplir(t.personnel, { n: vue.etat.commandement.personnel.length, max: vue.places.personnel }),
      alerte: b.cpu_utilise > b.cpu_total,
    },
    {
      nom: t.robots_titre,
      valeur: `${b.robots_actifs} / ${vue.etat.foreuse.robots.length}`,
      unite: '',
      sous: remplir(t.robots, { n: b.robots_actifs, max: vue.etat.foreuse.robots.length }),
      alerte: b.robots_actifs < vue.etat.foreuse.robots.length,
    },
    {
      nom: t.stock,
      valeur: `${nombre(b.entrepot_kg / 1000, 1)} / ${nombre(b.entrepot_capacite_kg / 1000, 1)}`,
      unite: 't',
      sous: debit(b.entrepot_kg_h, 'kg'),
      alerte: b.entrepot_bloque,
    },
  ]);

  const recharges = $derived(
    vue.batiments
      .filter((x) => x.recharge_restante_s > 0)
      .sort((x, y) => x.recharge_restante_s - y.recharge_restante_s)
      .map((x) => {
        const depart = Math.max(departs.get(x.id) ?? 0, x.recharge_restante_s);
        departs.set(x.id, depart);
        return { id: x.id, niveau: x.niveau, reste: x.recharge_restante_s, part: 1 - x.recharge_restante_s / depart };
      }),
  );
  $effect(() => {
    for (const x of vue.batiments) if (x.recharge_restante_s <= 0) departs.delete(x.id);
  });
</script>

<!-- D625 : au dessin de la maquette v4 : l'état | les chiffres clés, puis « À faire » | le combat. D1152 (Preda : « chasse
     aux informations inutiles, n'afficher que le strict minimum ») : quatre chiffres clés sans sous-ligne (le détail est
     sur la page de chaque bâtiment, en bulle ici) ; les recharges seulement s'il y en a ; les cadres passent à la ligne
     plutôt que de se serrer (plus de chiffres qui se chevauchent en 1024 × 768). -->
{#snippet taches()}
  <!-- Rien à faire : la ligne d'état de la page le dit déjà. -->
  {#if aFaire.length > 0 || vue.etat.tutoriel < TUTO.LIBRE}
  <section class="cadre a-faire">
    <h3 class="lab">{t.a_faire}</h3>
    <ul class="taches">
      {#each aFaire as alerte (alerte.texte)}
        <li class:grave={alerte.grave}>
          <span>{alerte.texte}{#if alerte.suite}<small>{alerte.suite}</small>{/if}</span>
          <div class="gestes">
            <ReglerIci {vue} {alerte} />
            <Lien vers={alerte.vers} classe="btn sm">{alerte.action}</Lien>
          </div>
        </li>
      {:else}
        <li class="calme"><span>{t.rien}</span></li>
      {/each}
    </ul>
  </section>
  {/if}
{/snippet}

<div class="resume">
  <!-- D1503 : ce qui compte d'abord, à gauche ; à droite, la base en grand. -->
  <div class="heros" class:serre={vue.etat.vague?.premiere === true}>
  {#if presse}{@render taches()}{/if}
  <CombatAVoir {vue} />
  {#if absence.depuis !== null && (manques.length > 0 || absence.ecarts.length > 0)}
    <section class="cadre absence">
      <h3 class="lab">{remplir(t.absence, { duree: duree(vue.maintenant - absence.depuis) })}</h3>
      <!-- D1538 : ce que la base a gagné et dépensé sans lui. -->
      {#if absence.ecarts.length > 0}
        <ul class="ecarts">
          {#each absence.ecarts as e (e.objet)}
            <li class:moins={e.n < 0}><b>{e.n < 0 ? '−' : '+'}{e.objet ? quantiteCourte(e.objet, Math.abs(e.n)) : nombre(Math.abs(e.n))}</b> {e.objet ? nomObjet(e.objet) : monnaie.sigle}</li>
          {/each}
        </ul>
      {/if}
      <ul class="taches">
        {#each manques.slice(0, 6) as l, i (i)}
          <li class:grave={l.ton === 'alerte'} class:bien={l.ton === 'ok'}>
            {#if l.lien}
              <button class="evenement" title={l.lien.libelle} onclick={() => suivreLien(l.lien!)}><span class="mot">{avecSource(l)}</span><i aria-hidden="true">›</i></button>
            {:else}<span>{avecSource(l)}</span>{/if}
          </li>
        {/each}
      </ul>
      <p class="bas">
        <Lien vers={CHEMIN_HISTORIQUE} classe="btn sm ghost">{manques.length > 6 ? remplir(t.absence_reste, { n: manques.length - 6 }) : t.historique}</Lien>
        <button class="btn sm" onclick={absenceLue}>{t.absence_vu}</button>
      </p>
    </section>
  {/if}
  <Imprevu {vue} />
  {#if !presse}{@render taches()}{/if}
  <AppeauAccueil {vue} />
  </div>
  {@render children?.()}
  <div class="rangee">
  <div class="etat cadre">
    <div class="anneau">
      <svg viewBox="0 0 120 120" width="120" height="120" aria-hidden="true">
        <circle cx="60" cy="60" r="50" fill="none" stroke="rgba(120,190,255,.12)" stroke-width="9" />
        <circle
          cx="60"
          cy="60"
          r="50"
          fill="none"
          stroke={couleurEtat(etat)}
          stroke-width="9"
          stroke-dasharray="{(Math.min(100, etat) / 100) * PERIMETRE} {PERIMETRE}"
          transform="rotate(-90 60 60)"
        />
      </svg>
      <p>
        <span class="pct">{nombre(etat)}<small>%</small></span>
        <span class="lab">{t.etat}</span>
      </p>
    </div>
    <div class="mesures" title={t.etat_note}>
      {#if degats > 0}
      <p class="mesure tete">
        <span class="lab">{t.batiments}</span>
        <span class="fil"><span style:width="{batiments}%" style:background={couleurEtat(batiments)}></span></span>
        <span class="mono">{nombre(batiments)} %</span>
      </p>
      <p class="mesure tete" class:touchee={degats > 0}>
        <span class="lab">{t.degats}</span>
        <span class="fil"><span style:width="{degats}%" style:background="#ff6b6b"></span></span>
        <span class="mono">{nombre(degats)} %</span>
      </p>
      <span class="trait" aria-hidden="true"></span>
      {/if}
      {#each mesures as mesure (mesure.nom)}
        <p class="mesure">
          <span class="lab">{mesure.nom}</span>
          <span class="fil"><span style:width="{Math.min(100, mesure.pct)}%" style:background={couleurEtat(mesure.pct)}></span></span>
          <span class="mono">{nombre(mesure.pct)} %</span>
        </p>
      {/each}
    </div>
  </div>
  <ul class="cles cadre">
    {#each cles as cle (cle.nom)}
      <li title={cle.sous}>
        <span class="lab">{cle.nom}</span>
        <span class="valeur" class:ba={cle.alerte}>{cle.valeur}<small>&nbsp;{cle.unite}</small></span>
      </li>
    {/each}
  </ul>
  </div>

  <div class="rangee">


  {#if recharges.length > 0}
  <section class="cadre">
    <h3 class="lab">{t.recharges}</h3>
      <ul class="recharges">
        {#each recharges as recharge (recharge.id)}
          <li>
            <p class="ligne">
              <span class="nom">{noms[recharge.id].nom}</span>
              <span class="temps">{rebours(recharge.reste)}</span>
            </p>
            <p class="desc">{remplir(t.recharge_desc, { n: recharge.niveau })}</p>
            <span class="progres"><span style:width="{recharge.part * 100}%"></span></span>
          </li>
        {/each}
      </ul>
  </section>
  {/if}

  <!-- D1112 : l'avant-poste au combat, résumé comme un véhicule (niveau, puissance, blindage, défense, attaque, état). -->
  <section class="cadre">
    <!-- D1432 : replié en temps de paix. -->
    <details open={vagueEnRoute}>
      <summary class="lab">{t.combat}</summary>
      <ResumeCombat resume={resumeStructure('colonie', niveauBase(vue), vue.etat.tourelles, 100 - vue.etat.degats_pct)} />
    </details>
  </section>
  </div>
</div>

<style>
  .taches small {
    display: block;
    font-size: 12px;
    color: #9fb6d1;
  }
  .taches li.bien {
    border-left-color: #5fe0a0;
  }
  /* Une ligne chacun : toute la ligne mène à ce dont elle parle. */
  .evenement {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 30px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .evenement:hover {
    color: #43d1ff;
  }
  .taches li .evenement .mot {
    flex: 1;
    max-width: none;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .evenement i {
    flex: none;
    color: #43d1ff;
    font-style: normal;
  }
  .gestes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .ecarts {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
    font-size: 14px;
    color: #c9dbef;
  }
  .ecarts b {
    color: #5fe0a0;
  }
  .ecarts .moins b {
    color: #ffb58a;
  }
  .absence {
    border-color: rgba(67, 209, 255, 0.4);
  }
  .bas {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  summary {
    cursor: pointer;
  }
  details[open] summary {
    margin-bottom: 8px;
  }
  .trait {
    display: block;
    height: 1px;
    background: rgba(120, 190, 255, 0.14);
  }
  .mesure.tete .lab {
    color: #e8f3ff;
  }
  .mesure.touchee .lab,
  .mesure.touchee .mono {
    color: #ff9a9a;
  }
  .resume {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .heros {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  @container (min-width: 700px) {
    .heros {
      max-width: min(600px, 62%);
      min-height: clamp(200px, 31vh, 400px);
    }
    /* Sous le panneau de la première horde, la base est déjà plus haut : pas de vide. */
    .heros.serre {
      min-height: 0;
    }
  }
  .rangee {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 14px;
    align-items: stretch;
  }
  .cadre {
    padding: 14px 16px;
    background: rgba(4, 10, 22, 0.55);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .etat {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 16px 28px;
  }
  .anneau {
    position: relative;
    width: 120px;
    height: 120px;
    flex: none;
  }
  .anneau p {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
  }
  .pct {
    font: 30px/1 var(--mono);
    color: #e8f3ff;
  }
  .pct small {
    font-size: 14px;
    color: #8fb0d3;
  }
  .mesures {
    flex: 1 1 200px;
    display: flex;
    flex-direction: column;
    gap: 9px;
    max-width: 560px;
  }
  .mesure {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .mesure .lab {
    width: 96px;
    flex: none;
  }
  .mesure .fil {
    flex: 1;
  }
  .mesure .mono {
    width: 48px;
    font-size: 13px;
    color: #e8f3ff;
    text-align: right;
  }

  .taches {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .taches li {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    padding: 7px 10px 7px 12px;
    background: rgba(0, 0, 0, 0.25);
    border-left: 2px solid #ffb547;
    font-size: 13px;
    color: #e8f3ff;
  }
  /* D1432 : les boutons suivent le texte : au bord droit, le visiophone ouvert les couvrait. */
  .taches li {
    flex-wrap: wrap;
  }
  .taches li span {
    flex: 0 1 auto;
    min-width: 0;
    max-width: 62ch;
  }
  .valeur small {
    margin-left: 4px;
  }
  @media (max-width: 900px) {
    .taches li span {
      flex-basis: 100%;
    }
    .taches li :global(.btn),
    .bas :global(.btn) {
      min-height: 44px;
    }
  }
  .taches li.grave {
    border-left-color: #ff6b6b;
  }
  .taches li.calme {
    border-left-color: #5fe0a0;
    color: #c9dbef;
  }

  .cles {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-content: start;
    gap: 16px 12px;
  }
  .cles li {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .cles .lab {
    letter-spacing: 2px;
  }
  .valeur {
    font: 20px/1.2 var(--mono);
    color: #e8f3ff;
    overflow-wrap: anywhere;
  }
  .valeur small {
    font-size: 12px;
    color: #8fb0d3;
  }

  .recharges {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 8px;
  }
  .recharges li {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 10px 12px;
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .ligne {
    display: flex;
    justify-content: space-between;
    gap: 10px;
  }
  .nom {
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .temps {
    font: 13px var(--mono);
    color: #9fdcff;
  }
  .desc {
    font-size: 11px;
    color: #8fb0d3;
  }
  .progres {
    display: block;
    height: 3px;
    margin-top: 4px;
    background: rgba(120, 190, 255, 0.12);
  }
  .progres span {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
</style>
