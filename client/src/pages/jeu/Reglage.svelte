<script lang="ts">
  // La fenêtre de réglage d'un bâtiment (maquette Reglage) : état, recette, ce qui entre et ce
  // qui sort, chiffres du bâtiment. Tout est lu dans le bilan calculé par le moteur.
  import { agir, enStock, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { couleurEtat, type Portrait, TEINTES } from '../../lib/batiments';
  import { debit, duree, mw, nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, portrait, compact = false }: { vue: VueBase; portrait: Portrait; compact?: boolean } = $props();

  const t = textes.jeu.reglage;
  const freins: Record<string, string> = textes.jeu.freins;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.production;

  const id = $derived(portrait.id);
  const b = $derived(vue.bilan);
  const machine = $derived(b.machines[id]);

  // --- Recettes (Fonderie, Façonneuse) ---------------------------------------------------------

  type Recette = { id: string; nom: string; detail: string };

  const recettes = $derived.by((): Recette[] | null => {
    if (id === 'fonderie') {
      return regles.fonderie.recette.map((r) => ({
        id: r.id,
        nom: nomObjet(r.sortie),
        detail: remplir(t.recette_fonderie, {
          n: nombre(regles.fonderie.minerai_par_lingot),
          entree: nomObjet(r.entree),
          sortie: nomObjet(r.sortie),
        }),
      }));
    }
    if (id === 'faconneuse') {
      return regles.faconneuse.recette.map((r) => ({
        id: r.id,
        nom: nomObjet(r.sortie),
        detail: remplir(t.recette_faconneuse, {
          entrees: r.entrees.map((entree) => libelleQuantite(entree.objet, entree.quantite)).join(' + '),
          sortie: libelleQuantite(r.sortie, r.quantite),
        }),
      }));
    }
    return null;
  });
  const choisie = $derived(id === 'fonderie' || id === 'faconneuse' ? vue.etat[id].recette : null);
  const recette = $derived(recettes?.find((r) => r.id === choisie) ?? null);

  let deroule = $state(false);
  const listeOuverte = $derived(recettes !== null && (deroule || recette === null));

  async function choisir(nouvelle: string | null) {
    if (id !== 'fonderie' && id !== 'faconneuse') return;
    const fait = await agir(
      nouvelle === null
        ? { type: 'choisir_recette', batiment: id }
        : { type: 'choisir_recette', batiment: id, recette: nouvelle },
      t.recette_choisie,
    );
    if (fait) deroule = false;
  }

  // --- Ce qui entre et ce qui sort -------------------------------------------------------------

  type Flux = { objet: string; parHeure: number };

  const flux = $derived.by((): { entrees: Flux[]; sorties: Flux[] } | null => {
    if (!machine) return null;
    const d = machine.debit_h;
    if (id === 'foreuse') return { entrees: [], sorties: [{ objet: regles.foreuse.objet, parHeure: d }] };
    if (id === 'raffinerie') {
      return {
        entrees: [{ objet: regles.raffinerie.entree, parHeure: d }],
        sorties: regles.raffinerie.sortie.map((s) => ({ objet: s.objet, parHeure: d * s.part })),
      };
    }
    if (id === 'fonderie') {
      const r = regles.fonderie.recette.find((x) => x.id === choisie);
      if (!r) return null;
      const lingots = d / regles.fonderie.minerai_par_lingot;
      return {
        entrees: [{ objet: r.entree, parHeure: d }],
        sorties: [
          { objet: r.sortie, parHeure: lingots },
          { objet: regles.fonderie.dechets, parHeure: lingots * regles.fonderie.dechets_par_lingot },
        ],
      };
    }
    if (id === 'faconneuse') {
      const r = regles.faconneuse.recette.find((x) => x.id === choisie);
      if (!r) return null;
      return {
        entrees: r.entrees.map((entree) => ({ objet: entree.objet, parHeure: entree.quantite * d })),
        sorties: [{ objet: r.sortie, parHeure: r.quantite * d }],
      };
    }
    if (id === 'recycleur') return { entrees: [{ objet: regles.recycleur.objet, parHeure: d }], sorties: [] };
    return null;
  });

  function cadence(objet: string, parHeure: number): string {
    const valeur = nombre(parHeure, parHeure < 10 && parHeure % 1 !== 0 ? 1 : 0);
    return fiche(objet)?.vrac ? `${valeur} kg/h` : `${valeur} /h`;
  }

  // --- Chiffres du bâtiment --------------------------------------------------------------------

  type Ligne = { cle: string; valeur: string; ton?: 'wa' | 'ba' };

  const lignes = $derived.by((): Ligne[] => {
    const f = portrait.fiche;
    const rangs: Ligne[] = [];
    if (machine) {
      const unite = id === 'faconneuse' ? t.unite_pieces : 'kg/h';
      rangs.push({ cle: t.capacite, valeur: `${nombre(machine.capacite_h, machine.capacite_h < 10 ? 1 : 0)} ${unite}` });
    }
    if (id === 'entrepot') {
      rangs.push({ cle: t.poids, valeur: `${poids(b.entrepot_kg)} / ${poids(b.entrepot_capacite_kg)}` });
      rangs.push({ cle: t.variation, valeur: debit(b.entrepot_kg_h, 'kg') });
      if (b.entrepot_kg_h > 1e-6 && b.entrepot_kg < b.entrepot_capacite_kg) {
        const secondes = ((b.entrepot_capacite_kg - b.entrepot_kg) / b.entrepot_kg_h) * 3600;
        rangs.push({ cle: t.plein_dans, valeur: duree(secondes) });
      }
      if (b.entrepot_surcharge_pct > 0) {
        rangs.push({ cle: t.surcharge, valeur: `+${nombre(b.entrepot_surcharge_pct)} %`, ton: b.entrepot_bloque ? 'ba' : 'wa' });
      }
    }
    if (id === 'commandement') {
      rangs.push({ cle: t.cpu_base, valeur: `${b.cpu_utilise} / ${b.cpu_total}`, ton: b.cpu_utilise > b.cpu_total ? 'ba' : undefined });
      rangs.push({ cle: t.gpu_base, valeur: `${b.gpu_utilise} / ${b.gpu_total}` });
      rangs.push({
        cle: t.robots_actifs,
        valeur: `${b.robots_actifs} / ${vue.etat.foreuse.robots.length}`,
        ton: b.robots_actifs < vue.etat.foreuse.robots.length ? 'wa' : undefined,
      });
    }
    rangs.push({ cle: t.energie, valeur: mw(f.consommation_mw) });
    if (f.consommation_suivante_mw !== undefined) {
      rangs.push({ cle: t.energie_suivante, valeur: mw(f.consommation_suivante_mw) });
    }
    rangs.push({
      cle: t.cpu,
      valeur: f.cpu_suivant !== f.cpu ? remplir(t.puis, { avant: f.cpu, apres: f.cpu_suivant }) : String(f.cpu),
    });
    return rangs;
  });

  const teinte = $derived(TEINTES[portrait.statut]);
  const frein = $derived(machine?.frein ?? null);
  const seuil = catalogue.batiments.regles.etat_min_ameliorations_pct;
</script>

{#snippet objets(liste: Flux[])}
  {#each liste as ligne (ligne.objet)}
    {@const dessin = dessinObjet(ligne.objet, fiche(ligne.objet)?.categorie ?? '')}
    <li>
      <span class="picto"><Icone trace={dessin.trace} couleur={dessin.couleur} taille={24} /></span>
      <span class="corps">
        <span class="nom">{nomObjet(ligne.objet)}</span>
        <span class="taux">{cadence(ligne.objet, ligne.parHeure)}</span>
        <span class="stock">{remplir(t.en_stock, { n: quantiteCourte(ligne.objet, enStock(ligne.objet)) })}</span>
      </span>
    </li>
  {/each}
{/snippet}

<div class="reglage" class:compact>
  <div class="tete">
    <span class="etat" style:color={teinte.texte} style:border-color={teinte.bord}>
      <span class="point" style:background={teinte.point}></span>
      {t.statuts[portrait.statut]}
    </span>
    {#if machine && portrait.usage !== null}
      <span class="chiffre"><span class="lab">{t.productivite}</span> {nombre(portrait.usage)} %</span>
    {/if}
    <span class="chiffre energie"><span class="lab">{t.energie}</span> {mw(portrait.fiche.consommation_mw)}</span>
  </div>
  <p class="description">{textes.jeu.batiments[id].role}</p>

  {#if recettes !== null}
    <div class="panel">
      <div class="ph">
        <span class="lab">{t.recette}</span>
        <h3>{recette?.nom ?? t.aucune_recette}</h3>
        {#if recette !== null}
          <button class="btn sm ghost suite" aria-expanded={listeOuverte} onclick={() => (deroule = !deroule)}>
            {t.changer}
          </button>
        {/if}
      </div>
      {#if listeOuverte}
        <ul class="recettes">
          {#each recettes as r (r.id)}
            <li>
              <button class:active={r.id === choisie} disabled={jeu.occupe} onclick={() => choisir(r.id)}>
                <span class="marque">{#if r.id === choisie}<Icone trace={SIGNES.coche} taille={14} />{/if}</span>
                <span class="nom">{r.nom}</span>
                <span class="detail">{r.detail}</span>
              </button>
            </li>
          {/each}
          {#if choisie !== null}
            <li>
              <button class="arret" disabled={jeu.occupe} onclick={() => choisir(null)}>
                <span class="marque"></span>
                <span class="nom">{t.arreter}</span>
              </button>
            </li>
          {/if}
        </ul>
      {/if}
    </div>
  {/if}

  {#if flux !== null}
    <div class="panel flux">
      <div class="cote">
        <p class="lab">{t.entrees}</p>
        <ul>
          {@render objets(flux.entrees)}
          {#if flux.entrees.length === 0}<li class="rien">{t.sol}</li>{/if}
        </ul>
      </div>
      <div class="cycle" aria-hidden="true">
        <span class="fil">
          <span style:width="{Math.min(100, portrait.usage ?? 0)}%" style:background={teinte.point === 'transparent' ? '#43d1ff' : teinte.point}></span>
        </span>
        <Icone trace={SIGNES.fleche} taille={22} couleur="#43d1ff" />
      </div>
      <div class="cote">
        <p class="lab">{t.sorties}</p>
        <ul>
          {@render objets(flux.sorties)}
          {#if flux.sorties.length === 0}<li class="rien">{t.evacue}</li>{/if}
        </ul>
      </div>
    </div>
  {/if}

  {#if frein !== null && frein !== 'sans_recette'}
    <p class="avertissement">
      <Icone trace={SIGNES.alerte} taille={16} couleur="#ffb547" />
      {freins[frein] ?? frein}
    </p>
  {/if}

  <dl class="kvl lignes">
    {#each lignes as ligne (ligne.cle)}
      <dt>{ligne.cle}</dt>
      <dd class={ligne.ton}>{ligne.valeur}</dd>
    {/each}
  </dl>

  <div class="integrite">
    {#if compact}
      <p>
        <span class="lab">{t.etat_batiment}</span>
        <span class="mono">{nombre(portrait.etat)} %</span>
      </p>
      <span class="fil"><span style:width="{Math.min(100, portrait.etat)}%" style:background={couleurEtat(portrait.etat)}></span></span>
    {/if}
    <p class="note">{remplir(t.etat_note, { n: seuil })}</p>
  </div>
</div>

<style>
  .reglage {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-width: 860px;
  }
  .tete {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 18px;
  }
  .etat {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 26px;
    padding: 0 10px;
    border: 1px solid;
    background: rgba(0, 0, 0, 0.3);
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .point {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .chiffre {
    font: 14px var(--mono);
    color: #e8f3ff;
  }
  .chiffre.energie {
    color: #ffd28a;
  }
  .description {
    font-size: 12px;
    color: #9fb6d1;
  }

  /* Recette. */
  .recettes {
    display: flex;
    flex-direction: column;
  }
  .recettes button {
    display: grid;
    grid-template-columns: 18px minmax(0, auto) minmax(0, 1fr);
    align-items: center;
    gap: 4px 10px;
    width: 100%;
    min-height: 44px;
    padding: 6px 14px;
    border: 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    background: transparent;
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
  }
  .recettes li:first-child button {
    border-top: 0;
  }
  .recettes button:hover:not(:disabled) {
    background: rgba(67, 209, 255, 0.08);
  }
  .recettes button.active {
    background: rgba(67, 209, 255, 0.12);
  }
  .marque {
    display: grid;
    place-items: center;
    color: #43d1ff;
  }
  .recettes .nom {
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .recettes .arret .nom {
    color: #ffcf7a;
  }
  .detail {
    font: 12px var(--mono);
    color: #8fb0d3;
  }

  /* Entrées → sorties. */
  .flux {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 70px minmax(0, 1fr);
    gap: 10px;
    padding: 12px 14px;
  }
  .cote {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }
  .cote ul {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .cote li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .cote li.rien {
    font-size: 12px;
    color: #6f88ad;
  }
  .picto {
    width: 44px;
    height: 44px;
  }
  .corps {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .corps .nom {
    font: 700 13px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .taux {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .stock {
    font-size: 11px;
    color: #6f88ad;
  }
  .cycle {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }
  .cycle .fil {
    width: 100%;
  }

  .avertissement {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border: 1px solid rgba(255, 181, 71, 0.45);
    background: rgba(255, 181, 71, 0.06);
    font-size: 12px;
    color: #ffcf7a;
  }
  .lignes {
    padding: 10px 14px;
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .integrite {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .integrite p:first-child {
    display: flex;
    justify-content: space-between;
    font-size: 13px;
    color: #e8f3ff;
  }

  /* Étroit (téléphone, accordéon) : entrées et sorties l'une sous l'autre. */
  .compact .flux {
    grid-template-columns: minmax(0, 1fr);
  }
  .compact .cycle {
    flex-direction: row;
  }
  .compact .recettes button {
    grid-template-columns: 18px minmax(0, 1fr);
  }
  .compact .detail {
    grid-column: 2;
  }
</style>
