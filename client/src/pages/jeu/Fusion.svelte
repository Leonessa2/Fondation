<script lang="ts">
  // Le Fusionneur (D572), comme la Façonneuse (D627) : on choisit le plan de la ligne (une famille
  // d'équipements et sa génération de départ), puis la ligne se lit de gauche à droite : ce qui est
  // chargé → le plan → son stockage. « nombre » objets de génération n en donnent un de génération
  // n + « saut ». Les objets se chargent depuis la barre rapide ; le résultat reste dans le stockage
  // jusqu'à ce qu'on le vide. Le plan choisi est gardé par le jeu (D628).
  import { agir, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { generationDe, LIGUE_WORKER } from '../../lib/batiments';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_GENERATION, dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import BoiteStockage from './circuit/BoiteStockage.svelte';
  import Circuit from './circuit/Circuit.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import Panneau from './circuit/Panneau.svelte';
  import Lot from './Lot.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.fusion;
  const noms: Record<string, string> = textes.jeu.objets;
  const generations: string[] = textes.jeu.generations;
  const catalogue = jeu.catalogue!;
  const r = catalogue.production.fusionneur;

  type Plan = { entree: string; sortie: string; racine: string; generation: number };
  /** Tous les plans possibles : chaque génération qui a une génération « saut » crans au-dessus. */
  const plans: Plan[] = catalogue.objets.objet.flatMap((o): Plan[] => {
    const g = generationDe(o.id);
    if (!g) return [];
    const vers = g.generation + r.saut;
    const sortie = `${g.racine}_${vers}`;
    if (vers > r.generation_max || !catalogue.objets.objet.some((x) => x.id === sortie)) return [];
    return [{ entree: o.id, sortie, racine: g.racine, generation: g.generation }];
  });
  const toutes = [...new Set(plans.map((p) => p.racine))];
  const nomsPlans: Record<string, string> = t.familles;
  /** Jamais un nom technique : sans nom de famille, celui de sa première génération, sans « Gen I ». */
  const nomFamille = (f: string) => nomsPlans[f] ?? noms[f] ?? nomObjet(`${f}_1`).replace(/ Gen I$/, '');

  const charge = (objet: string) => Math.floor((vue.etat.entrepot[`fusionneur:${objet}`] ?? 0) + 1e-9);
  /** Le plan de la ligne : celui gardé par le jeu ; sans plan, celui dont on a chargé le plus. */
  const plan = $derived(
    plans.find((p) => p.entree === vue.etat.plan_fusion) ??
      [...plans].sort((a, b) => charge(b.entree) - charge(a.entree))[0],
  );
  const dedans = $derived(plan ? charge(plan.entree) : 0);
  /** D1630 : à partir de la Gen II, il en faut moins. */
  const nombre = $derived(plan && plan.generation > 1 ? r.nombre_ensuite : r.nombre);
  const fois = $derived(Math.floor(dedans / nombre));

  /** B-FUS (D1432) : d'abord les plans dont le joueur a des pièces (à l'Entrepôt ou déjà chargées) ; les autres à part. */
  const avecPieces = $derived(
    toutes.filter((f) => f === plan?.racine || plans.some((p) => p.racine === f && (charge(p.entree) > 0 || enStock(p.entree) >= 1))),
  );
  const sansPieces = $derived(toutes.filter((f) => !avecPieces.includes(f)));
  let tout = $state(false);
  const familles = $derived(tout ? [...avecPieces, ...sansPieces] : avecPieces);

  function choisir(entree: string) {
    if (entree === vue.etat.plan_fusion) return;
    void agir({ type: 'choisir_plan_fusion', objet: entree }, remplir(t.plan_choisi, { nom: nomObjet(entree) }));
  }
  function famille(racine: string) {
    const meme = plans.filter((p) => p.racine === racine);
    choisir((meme.find((p) => charge(p.entree) > 0) ?? meme.find((p) => enStock(p.entree) >= 1) ?? meme[0]).entree);
  }
  function fusionner(n: number) {
    if (!plan) return;
    void agir({ type: 'fusionner', objet: plan.entree, fois: n }, remplir(t.fait, { n, nom: nomObjet(plan.sortie) }));
  }
</script>

{#snippet image(id: string, generation: number, taille: number)}
  {@const dessin = dessinObjet(id, catalogue.objets.objet.find((o) => o.id === id)?.categorie ?? 'piece')}
  {#if photoObjet(id)}<img src={photoObjet(id)} alt="" />{:else}<Icone trace={dessin.trace} couleur={COULEURS_GENERATION[generation]} taille={taille} />{/if}
{/snippet}

<Panneau
  titre={plan ? remplir(t.ligne_de, { nom: nomObjet(plan.sortie) }) : t.titre}
  badge={fois >= 1 ? t.pret : t.a_charger}
  ton={fois >= 1 ? 'vert' : 'orange'}
  ligue={LIGUE_WORKER.includes('fusionneur') ? textes.jeu.atelier.ligue_worker : ''}
  aide={remplir(t.aide, { n: r.nombre, m: r.nombre_ensuite })}
>
  {#if plan}
    <Circuit
      colonnes="minmax(260px, 340px) var(--fleche, 88px) minmax(0, 1fr) var(--fleche, 88px) minmax(220px, 300px)"
      serre="minmax(170px, 210px) var(--fleche) minmax(0, 1fr) var(--fleche) minmax(160px, 190px)"
    >
      <ColonneTete titre={nomObjet(plan.entree)} valeur="{dedans} / {nombre}" col={1} />
      <div class="cases" style:--col={1}>
        <!-- D1551 : les pièces chargées seulement ; le compte du titre dit ce qui manque. -->
        {#each { length: Math.min(nombre, dedans) }, k (k)}
          <span class="case">{@render image(plan.entree, plan.generation, 22)}</span>
        {/each}
        {#if dedans > nombre}<span class="plus">+{dedans - nombre}</span>{/if}
      </div>
      <FlecheFlux col={2} />

      <ColonneTete titre={t.plan} col={3} />
      <div class="plan" style:--col={3}>
        <div class="familles" role="group" aria-label={t.famille}>
          {#each familles as f (f)}
            <button aria-pressed={plan.racine === f} disabled={jeu.occupe} onclick={() => famille(f)}>{nomFamille(f)}</button>
          {/each}
          {#if sansPieces.length > 0}
            <button class="autres" aria-expanded={tout} onclick={() => (tout = !tout)}>{tout ? t.moins : remplir(t.autres, { n: sansPieces.length })}</button>
          {/if}
        </div>
        <div class="gens" role="radiogroup" aria-label={t.generation}>
          {#each plans.filter((p) => p.racine === plan.racine) as p (p.entree)}
            <button role="radio" aria-checked={p.entree === plan.entree} disabled={jeu.occupe} onclick={() => choisir(p.entree)}>
              <span style:color={COULEURS_GENERATION[p.generation]}>{generations[p.generation] ?? p.generation}</span>
              <Icone trace={SIGNES.fleche} taille={12} />
              <span style:color={COULEURS_GENERATION[p.generation + r.saut]}>{generations[p.generation + r.saut]}</span>
              {#if charge(p.entree) > 0}<small>{charge(p.entree)}</small>{/if}
            </button>
          {/each}
        </div>
        <div class="recette">
          <span class="bout">
            <span class="img">{@render image(plan.entree, plan.generation, 28)}</span>
            <small>×{nombre}</small>
          </span>
          <Icone trace={SIGNES.fleche} taille={18} />
          <span class="bout">
            <span class="img">{@render image(plan.sortie, plan.generation + r.saut, 28)}</span>
            <small>×1</small>
          </span>
          <b style:color={COULEURS_GENERATION[plan.generation + r.saut]}>{nomObjet(plan.sortie)}</b>
        </div>
        {#if fois >= 1}
          <Lot max={fois} depart={1} libelle={t.fusionner} onvalide={fusionner} />
        {:else}
          <p class="note">{remplir(t.manque_nom, { n: nombre - dedans, nom: nomObjet(plan.entree) })}</p>
        {/if}
      </div>
      <FlecheFlux col={4} />

      <ColonneTete titre={textes.jeu.stockage.sortie} couleur="#b48cff" col={5} />
      <BoiteStockage {vue} batiment="fusionneur" partie="sortie" col={5} />
    </Circuit>
  {/if}
</Panneau>

<style>
  .cases {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    align-content: start;
    gap: 6px;
  }
  .case {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.35);
    background: rgba(4, 10, 22, 0.4);
  }
  .case :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .plus {
    grid-column: 1 / -1;
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .plan {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: rgba(4, 10, 22, 0.7);
  }
  .familles,
  .gens {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .familles button,
  .gens button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 10px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.7);
    color: #c9dbef;
    font: 13px var(--corps);
    cursor: pointer;
  }
  .gens button {
    font: 12px var(--mono);
  }
  .familles .autres {
    border-style: dashed;
    color: #8fb0d3;
  }
  :global(.fd.etroit) .familles button,
  :global(.fd.etroit) .gens button {
    min-height: 44px;
  }
  .familles button[aria-pressed='true'],
  .gens button[aria-checked='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
    color: #e8f3ff;
  }
  .gens small {
    padding: 0 5px;
    background: rgba(67, 209, 255, 0.2);
    color: #e8f3ff;
  }
  .recette {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
    padding-top: 4px;
    color: #8fb0d3;
  }
  .bout {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .img {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    overflow: hidden;
  }
  .img :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .bout small {
    font: 12px var(--mono);
    color: #e8f3ff;
  }
  .recette b {
    font: 600 14px var(--corps);
  }
  .note {
    font-size: 14px;
    color: #c9dbef;
  }
</style>
