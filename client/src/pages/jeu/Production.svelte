<script lang="ts">
  // La production : le Commandement (CPU, GPU) et la chaîne Foreuse → Raffinerie → Fonderie →
  // Façonneuse, plus le Recycleur.
  import { agir, enStock, generationsEnStock, jeu, libelleQuantite, nomObjet } from '../../lib/base.svelte';
  import Bloc from '../../lib/Bloc.svelte';
  import { mw, nombre, remplir } from '../../lib/format';
  import { BATIMENTS } from '../../lib/icones';
  import Jauge from '../../lib/Jauge.svelte';
  import Rangee, { type Option, type Place } from '../../lib/Rangee.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.production;
  const commun = textes.jeu.commun;
  const noms = textes.jeu.batiments;
  const freins: Record<string, string> = textes.jeu.freins;
  const regles = jeu.catalogue!.production;

  const bilan = $derived(vue.bilan);

  function niveau(id: IdBatiment): string {
    return remplir(commun.niveau_long, { n: vue.etat.batiments[id]?.niveau ?? 0 });
  }

  // --- Commandement ----------------------------------------------------------------------------

  const personnel = $derived(
    vue.etat.commandement.personnel.map((generation): Place =>
      generation === 0
        ? {
            nom: nomObjet('humain'),
            generation: 0,
            detail: remplir(t.donne_cpu, { n: regles.commandement.humain_cpu }),
            fixe: true,
          }
        : {
            nom: nomObjet(`androide_${generation}`),
            generation,
            detail: remplir(t.donne_cpu, { n: regles.commandement.androide_cpu[generation - 1] ?? 0 }),
          },
    ),
  );
  const androides = $derived(
    generationsEnStock('androide')
      .filter((generation) => generation >= 1)
      .map((generation): Option => ({
        generation,
        nom: nomObjet(`androide_${generation}`),
        detail: remplir(t.donne_cpu, { n: regles.commandement.androide_cpu[generation - 1] ?? 0 }),
        stock: enStock(`androide_${generation}`),
      })),
  );

  function ficheBaie(generation: number): string {
    return `${remplir(t.donne_gpu, { n: regles.commandement.baie_gpu[generation - 1] ?? 0 })} · ${mw(regles.commandement.baie_mw)}`;
  }
  const baies = $derived(
    vue.etat.commandement.baies.map(
      (generation): Place => ({ nom: nomObjet(`baie_${generation}`), generation, detail: ficheBaie(generation) }),
    ),
  );
  const baiesEnStock = $derived(
    generationsEnStock('baie')
      .filter((generation) => generation >= 1)
      .map((generation): Option => ({
        generation,
        nom: nomObjet(`baie_${generation}`),
        detail: ficheBaie(generation),
        stock: enStock(`baie_${generation}`),
      })),
  );

  // --- Foreuse ---------------------------------------------------------------------------------

  function ficheRobot(generation: number): string {
    const robx = regles.foreuse.robx[generation - 1];
    if (!robx) return '';
    return remplir(t.robot_fiche, { kg: nombre(robx.kg_h), gpu: robx.gpu, mw: nombre(robx.mw) });
  }
  const robots = $derived(
    vue.etat.foreuse.robots.map(
      (generation, position): Place => ({
        nom: nomObjet(`robx_${generation}`),
        generation,
        detail: ficheRobot(generation),
        alerte: position >= bilan.robots_actifs ? t.robot_arret : undefined,
      }),
    ),
  );
  const robotsEnStock = $derived(
    generationsEnStock('robx')
      .filter((generation) => generation >= 1)
      .map((generation): Option => ({
        generation,
        nom: nomObjet(`robx_${generation}`),
        detail: ficheRobot(generation),
        stock: enStock(`robx_${generation}`),
      })),
  );

  // --- Recettes --------------------------------------------------------------------------------

  function choisir(batiment: 'fonderie' | 'faconneuse', recette: string | null) {
    void agir(
      recette === null ? { type: 'choisir_recette', batiment } : { type: 'choisir_recette', batiment, recette },
      t.recette_choisie,
    );
  }
</script>

{#snippet debit(id: IdBatiment, unite: string)}
  {@const machine = bilan.machines[id]}
  {#if machine}
    <div class="debit">
      <p>
        <span class="mono chiffre">{nombre(machine.debit_h, machine.debit_h % 1 === 0 ? 0 : 1)}</span>
        <span class="mono secondaire">/ {nombre(machine.capacite_h, machine.capacite_h % 1 === 0 ? 0 : 1)} {unite}/h</span>
      </p>
      {#if machine.frein}<span class="puce attention">{freins[machine.frein]}</span>{/if}
    </div>
    <Jauge
      part={machine.capacite_h > 0 ? machine.debit_h / machine.capacite_h : 0}
      ton={machine.frein ? 'attention' : 'ok'}
      libelle="{t.debit} : {noms[id].nom}"
    />
  {/if}
{/snippet}

<div class="production">
  <p class="aide">{t.chaine_aide}</p>

  <div class="grille">
    <Bloc titre={noms.foreuse.nom} note={niveau('foreuse')} dessin={BATIMENTS.foreuse}>
      {@render debit('foreuse', 'kg')}
      <Rangee
        titre={t.robots}
        note={remplir(t.robots_note, { n: robots.length, max: vue.places.robots })}
        places={robots}
        libres={vue.places.robots - robots.length}
        options={robotsEnStock}
        texteAjouter={t.ajouter_robot}
        ajouter={(generation) => agir({ type: 'poser_robot', generation }, t.robot_pose)}
        retirer={(position) => void agir({ type: 'retirer_robot', position }, t.robot_retire)}
      />
    </Bloc>

    <Bloc titre={noms.raffinerie.nom} note={niveau('raffinerie')} dessin={BATIMENTS.raffinerie}>
      {@render debit('raffinerie', 'kg')}
      <p class="aide">
        {nomObjet(regles.raffinerie.entree)} →
        {#each regles.raffinerie.sortie as sortie, i (sortie.objet)}
          {i > 0 ? ' · ' : ''}{nomObjet(sortie.objet)}
          <span class="mono">{nombre(sortie.part * 100)} %</span>
        {/each}
      </p>
    </Bloc>

    <Bloc titre={noms.fonderie.nom} note={niveau('fonderie')} dessin={BATIMENTS.fonderie}>
      {@render debit('fonderie', 'kg')}
      <div class="recettes" role="group" aria-label={t.recette}>
        {#each regles.fonderie.recette as recette (recette.id)}
          <button
            class="recette"
            aria-pressed={vue.etat.fonderie.recette === recette.id}
            disabled={jeu.occupe}
            onclick={() => choisir('fonderie', recette.id)}
          >
            <span class="nom">{nomObjet(recette.sortie)}</span>
            <span class="detail">
              {remplir(t.recette_fonderie, {
                n: nombre(regles.fonderie.minerai_par_lingot),
                entree: nomObjet(recette.entree),
                sortie: nomObjet(recette.sortie),
              })}
            </span>
          </button>
        {/each}
        <button
          class="recette arret"
          aria-pressed={vue.etat.fonderie.recette === null}
          disabled={jeu.occupe}
          onclick={() => choisir('fonderie', null)}
        >
          <span class="nom">{t.arret}</span>
        </button>
      </div>
    </Bloc>

    <Bloc titre={noms.faconneuse.nom} note={niveau('faconneuse')} dessin={BATIMENTS.faconneuse}>
      {@render debit('faconneuse', t.pieces)}
      <div class="recettes" role="group" aria-label={t.recette}>
        {#each regles.faconneuse.recette as recette (recette.id)}
          <button
            class="recette"
            aria-pressed={vue.etat.faconneuse.recette === recette.id}
            disabled={jeu.occupe}
            onclick={() => choisir('faconneuse', recette.id)}
          >
            <span class="nom">{nomObjet(recette.sortie)}</span>
            <span class="detail">
              {remplir(t.recette_faconneuse, {
                entrees: recette.entrees.map((entree) => libelleQuantite(entree.objet, entree.quantite)).join(' + '),
                sortie: libelleQuantite(recette.sortie, recette.quantite),
              })}
            </span>
          </button>
        {/each}
        <button
          class="recette arret"
          aria-pressed={vue.etat.faconneuse.recette === null}
          disabled={jeu.occupe}
          onclick={() => choisir('faconneuse', null)}
        >
          <span class="nom">{t.arret}</span>
        </button>
      </div>
    </Bloc>

    <Bloc titre={noms.recycleur.nom} note={niveau('recycleur')} dessin={BATIMENTS.recycleur}>
      {@render debit('recycleur', 'kg')}
      <p class="aide">{remplir(t.evacue, { nom: nomObjet(regles.recycleur.objet) })}</p>
    </Bloc>

    <Bloc titre={noms.commandement.nom} note={niveau('commandement')} dessin={BATIMENTS.commandement}>
      <Rangee
        titre={t.personnel}
        note={remplir(t.personnel_note, {
          n: personnel.length,
          max: vue.places.personnel,
          cpu: `${bilan.cpu_utilise} / ${bilan.cpu_total}`,
        })}
        places={personnel}
        libres={vue.places.personnel - personnel.length}
        options={androides}
        texteAjouter={t.ajouter_androide}
        ajouter={(generation) => agir({ type: 'poser_androide', generation }, t.androide_pose)}
        retirer={(position) => void agir({ type: 'retirer_androide', position }, t.range)}
      />
      <p class="aide">{t.cpu_aide}</p>
      <Rangee
        titre={t.baies}
        note={remplir(t.baies_note, {
          n: baies.length,
          max: vue.places.baies,
          gpu: `${bilan.gpu_utilise} / ${bilan.gpu_total}`,
        })}
        places={baies}
        libres={vue.places.baies - baies.length}
        options={baiesEnStock}
        texteAjouter={t.ajouter_baie}
        ajouter={(generation) => agir({ type: 'poser_baie', generation }, t.baie_posee)}
        retirer={(position) => void agir({ type: 'retirer_baie', position }, t.range)}
      />
      <p class="aide">{t.gpu_aide}</p>
    </Bloc>
  </div>
</div>

<style>
  .production {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }
  .debit {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem 1rem;
    flex-wrap: wrap;
  }
  .chiffre {
    font-size: 1.7rem;
    line-height: 1;
  }
  .recettes {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }
  .recette {
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    min-height: 44px;
    justify-content: center;
    padding: 0.5rem 0.8rem;
    border: 1px solid var(--lisere-fort);
    border-left-width: 3px;
    border-radius: 3px;
    background: transparent;
    color: var(--texte);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .recette:hover:not(:disabled) {
    border-color: var(--accent);
  }
  .recette[aria-pressed='true'] {
    border-color: var(--accent);
    background: rgba(67, 209, 255, 0.1);
  }
  .recette.arret[aria-pressed='true'] {
    border-color: var(--attention);
    background: rgba(255, 181, 71, 0.08);
  }
  .recette:disabled {
    cursor: progress;
  }
  .recette .nom {
    font: 600 0.92rem var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .recette .detail {
    color: var(--secondaire);
    font-size: 0.86rem;
  }
</style>
