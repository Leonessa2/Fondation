<script lang="ts">
  // Le Recycleur (D552, D572) : il broie ce qu'on a chargé dans son stockage, puis, avec le bras
  // chargeur et en automatique, les scories de l'Entrepôt. Ce qu'il récupère sort dans son stockage ;
  // le reste part en poussière. Dessin de la maquette v4 (D590) : le circuit Entrée → Broyeur → Ce
  // qu'il récupère, puis le panneau des modules avec l'automatique. D627 : le Recycleur a des lignes,
  // comme le Centre minier ; la ligne suivante s'ouvre avec le niveau (PROVISOIRE : une ligne de
  // plus tous les 5 niveaux, comme les emplacements du Chantier, Q-K à trancher).
  import { agir, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { placesModules } from '../../lib/batiments';
  import { nombre, poids, pourcent, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { BANNIERES, photoObjet } from '../../lib/images';
  import { chargerDechets } from '../../lib/remedes';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import BoiteStockage from './circuit/BoiteStockage.svelte';
  import CarteMachine from './circuit/CarteMachine.svelte';
  import Circuit from './circuit/Circuit.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import Panneau from './circuit/Panneau.svelte';
  import Modules from './Modules.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.recyclage;
  const tm = textes.jeu.modules;
  const regles = jeu.catalogue!.production.recycleur;

  const etape = $derived(vue.etat.tutoriel);
  const auto = $derived(vue.etat.recycleur?.auto ?? true);
  const dedans = $derived(
    enStock(regles.charge) + regles.broyables.reduce((n, o) => n + (vue.etat.entrepot[`recycleur:${o}`] ?? 0), 0),
  );
  /** Le bras chargeur posé : sans lui, pas d'automatique (D572). */
  const bras = $derived((vue.etat.modules?.recycleur ?? []).includes(regles.module_auto));
  const entrepot = $derived(enStock(regles.objet));
  const machine = $derived(vue.bilan.machines.recycleur);
  const debit = $derived(machine?.debit_h ?? 0);
  const poussiere = $derived(Math.max(0, 1 - regles.sortie.reduce((s, p) => s + p.part, 0)));
  /** L'automatique ne se règle qu'en jeu libre. */
  const reglable = $derived(bras && etape >= TUTO.LIBRE);
  const places = $derived(placesModules(jeu.catalogue!, vue, 'recycleur'));
  const stockage = $derived(vue.batiments.find((b) => b.id === 'recycleur')?.stockage ?? null);
  const parts = $derived(
    [...regles.sortie.map((p) => `${nomObjet(p.objet)} ${pourcent(p.part * 100)}`), `${t.poussiere.toLowerCase()} ${pourcent(poussiere * 100)}`].join(' · '),
  );
  const dessin = $derived(dessinObjet(regles.objet, 'ressource'));
  const niveau = $derived(vue.etat.batiments.recycleur?.niveau ?? 0);
  const LIGNES_TOUS_LES = 5;
  /** Le moteur ne fait tourner qu’une ligne pour l’instant : la deuxième reste annoncée. */
  const prochainNiveau = $derived(Math.max(LIGNES_TOUS_LES, niveau + 1));

  function basculer() {
    void agir({ type: 'recyclage_auto', actif: !auto }, auto ? t.manuel_fait : t.auto_fait);
  }
</script>

<Panneau
  titre={remplir(t.ligne_de, { n: 1, nom: nomObjet(regles.objet) })}
  badge={debit > 1e-6 ? t.en_marche : t.a_l_arret}
  ton={debit > 1e-6 ? 'vert' : 'orange'}
  droite={t.aide_court}
>
  <Circuit
    colonnes="minmax(200px, 260px) var(--fleche, 88px) minmax(0, 1fr) var(--fleche, 88px) minmax(220px, 300px)"
    serre="minmax(140px, 170px) var(--fleche) minmax(0, 1fr) var(--fleche) minmax(160px, 190px)"
  >
    <ColonneTete titre={t.entree} col={1} />
    <div class="mini" style:--col={1}>
      <span class="img">
        {#if photoObjet(regles.objet)}<img src={photoObjet(regles.objet)} alt="" />{:else}<Icone
            trace={dessin.trace}
            couleur={dessin.couleur}
            taille={24}
          />{/if}
      </span>
      <span class="txt">
        <b>{nomObjet(regles.objet)}</b>
        <small>{t.dedans.toLowerCase()} · {t.entrepot.toLowerCase()} <em>{poids(entrepot)}</em></small>
      </span>
      <span class="q">{poids(dedans)}</span>
      <!-- B-REC (D1432) : charger d'un geste ; quand rien ne tourne, le même bouton est dans le bandeau de la page. -->
      {#if debit > 1e-6 && etape >= TUTO.LIBRE && jeu.catalogue}
        {#each chargerDechets(vue, jeu.catalogue) as r (r.bouton)}
          <button class="btn sm ghost charger" disabled={jeu.occupe} onclick={r.agir}>{r.bouton}</button>
        {/each}
      {/if}
    </div>
    <FlecheFlux col={2} />

    <ColonneTete
      titre={t.broyeur}
      valeur="{nombre(debit)} / {nombre(machine?.capacite_h ?? 0)}"
      unite="kg/h"
      col={3}
    />
    <div style:--col={3}>
      <CarteMachine
        image={BANNIERES.recycleur}
        tag={debit > 1e-6 ? t.en_marche : t.a_l_arret}
        titre={t.broyeur}
        valeur={nombre(debit)}
        unite="kg/h"
        sous={parts}
        hauteur={90}
      />
    </div>
    <FlecheFlux col={4} />

    <ColonneTete titre={textes.jeu.stockage.sortie} valeur={stockage?.sortie ? poids(stockage.sortie.poids_kg) : ''} couleur="#b48cff" col={5} />
    <BoiteStockage {vue} batiment="recycleur" partie="sortie" col={5} />
  </Circuit>
  {#if dedans < 1 && entrepot < 1}
    <p class="note">{auto && bras ? t.rien_auto : reglable ? t.rien : t.rien_main}</p>
  {/if}
</Panneau>
<p class="fermee"><Icone trace={SIGNES.cadenas} taille={14} />{remplir(t.ligne_fermee, { n: 2, niveau: prochainNiveau })}</p>

{#if places > 0}
  <Panneau titre={tm.titre} badge="{(vue.etat.modules?.recycleur ?? []).length} / {places}" droite={tm.aides.recycleur}>
    <div class="modules">
      <Modules {vue} batiment="recycleur" titre={false} />
      <div class="auto-bloc">
        <button
          class="auto"
          aria-pressed={auto && bras}
          disabled={jeu.occupe || !reglable}
          onclick={basculer}
        >
          <span class="interrupteur"><span></span></span>
          <b>{t.auto}</b>
        </button>
        <p class="etat-auto">{auto && bras ? t.auto_oui : t.auto_non}</p>
        {#if !bras}<p class="note">{t.sans_bras_court}</p>{/if}
      </div>
    </div>
  </Panneau>
{/if}

<style>
  .fermee {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 16px;
    border: 1px dashed rgba(120, 190, 255, 0.2);
    font-size: 14px;
    color: #8fb0d3;
  }
  .mini {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
    padding: 6px 12px 6px 6px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
  }
  .charger {
    grid-column: 1 / -1;
  }
  :global(.fd.etroit) .charger,
  :global(.fd.etroit) .auto {
    min-height: 44px;
  }
  .img {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    overflow: hidden;
    background: rgba(120, 190, 255, 0.08);
  }
  .img img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .txt {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.3;
  }
  .txt b {
    font: 600 14px var(--corps);
    color: #e8f3ff;
  }
  .txt small {
    font-size: 12px;
    color: #6f88ad;
  }
  .txt em {
    font: normal 12px var(--mono);
    color: #c9dbef;
  }
  .q {
    font: 17px var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .note {
    font-size: 13px;
    color: #8fb0d3;
  }
  .modules {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
  }
  @container (min-width: 620px) {
    .modules {
      grid-template-columns: minmax(220px, 280px) minmax(0, 1fr);
      gap: 20px;
      align-items: center;
    }
  }
  .auto-bloc {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .auto {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0;
    border: 0;
    background: none;
    color: #e8f3ff;
    cursor: pointer;
  }
  .auto:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .auto b {
    font: 700 12px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .interrupteur {
    flex: none;
    position: relative;
    width: 40px;
    height: 22px;
    border-radius: 11px;
    background: rgba(120, 190, 255, 0.15);
  }
  .interrupteur span {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #6f88ad;
    transition: left 0.15s;
  }
  .auto[aria-pressed='true'] .interrupteur {
    background: rgba(95, 224, 160, 0.3);
  }
  .auto[aria-pressed='true'] .interrupteur span {
    left: 21px;
    background: #5fe0a0;
  }
  .etat-auto {
    font-size: 14px;
    color: #c9dbef;
  }
</style>
