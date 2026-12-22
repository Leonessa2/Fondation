<script lang="ts">
  // D1613 : ce qui reste à préparer pour une commande, atelier par atelier, et un seul bouton pour tout lancer.
  import { agir, chaineAtelier, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { AVEC_SORTIE, sources, type AvecFile } from '../../lib/ateliers';
  import { aller } from '../../lib/etat.svelte';
  import { CHEMIN_METROPOLE } from '../../lib/ecrans';
  import { nombre, poids, remplir } from '../../lib/format';
  import { allerAcheter } from '../../lib/ventes.svelte';
  import { viser } from '../../lib/viser.svelte';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { EtapeChaine } from '../../types/EtapeChaine';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  let { vue, batiment, recette, sortie, quantite, affichee = $bindable(false), lancee }: { vue: VueBase; batiment: AvecFile; recette: string; sortie: string; quantite: number; affichee?: boolean; lancee: () => void } = $props();

  const t = textes.jeu.atelier;
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
  const chaine = $derived(chaineAtelier(vue, batiment, recette, quantite));
  /** Les commandes des autres ateliers, et celles d'ici avant celle qu'on a demandée. */
  const avant = $derived(chaine?.etapes.filter((e) => e.recette !== recette || e.batiment !== batiment) ?? []);
  const groupes = $derived([...new Set(avant.map((e) => e.batiment))].map((b) => ({ b, etapes: avant.filter((e) => e.batiment === b) })));
  $effect(() => {
    affichee = !!chaine && (avant.length > 0 || chaine.a_monter.length > 0);
    return () => (affichee = false);
  });
  /** Le métal que perd le plan d'une pièce, quand c'est la moitié ou plus. */
  const perdu = (e: EtapeChaine) => {
    const perte = e.batiment === 'faconneuse' ? (vue.etat.plans_faconneuse?.[e.sortie]?.mesures.perte ?? 0) : 0;
    return perte >= 0.5 ? perte : 0;
  };
  const nomsDe = (liste: IdBatiment[]) => liste.map((b) => noms[b].nom).join(', ');

  function ouvrir(b: IdBatiment, objet: string, n: number) {
    if (b !== 'fonderie') viser(b, objet, n);
    aller(`/b/${b}`);
  }
  async function lancer() {
    const pleines = AVEC_SORTIE.filter((b) => Object.values(vue.batiments.find((x) => x.id === b)?.stockage?.sortie?.contenu ?? {}).some((q) => (q ?? 0) > 1e-6));
    const actions: Action[] = [...pleines.map((b): Action => ({ type: 'vider', batiment: b, partie: 'sortie' })), { type: 'lancer_chaine', batiment, recette, quantite }];
    const ok = await agir(actions.length > 1 ? { type: 'lot', actions } : actions[0], remplir(t.chaine_lancee, { n: chaine!.etapes.length, nom: nomObjet(sortie) }));
    if (ok) lancee();
  }
  /** Ce que pèseront les pièces de la chaîne, en attendant la dernière étape, contre la place qui reste à l'Entrepôt. */
  const poidsDe = (o: string) => jeu.catalogue!.objets.objet.find((x) => x.id === o)?.poids_kg ?? 0;
  const pese = $derived(avant.filter((e) => e.batiment !== 'fonderie').reduce((s, e) => s + e.quantite * poidsDe(e.sortie), 0));
  const place = $derived(Math.max(0, vue.bilan.entrepot_capacite_kg - vue.bilan.entrepot_kg));
  /** Là où se trouve une matière que la base ne fabrique pas. */
  const ou = (objet: string) => sources(jeu.catalogue!, 'constructeur', objet)[0]?.chemin;
  /** Y aller ; chez une compagnie, la quantité est déjà au panier. */
  function chercher(objet: string, q: number) {
    if (ou(objet) !== CHEMIN_METROPOLE || !allerAcheter(jeu.catalogue!, objet, q)) aller(ou(objet)!);
  }
</script>

{#if chaine && (avant.length > 0 || chaine.a_monter.length > 0)}
  <section class="chaine" aria-label={t.chaine}>
    <h4>{t.chaine}</h4>
    <ol>
      {#each groupes as g (g.b)}
        <li>
          <span class="ou">{noms[g.b].nom}</span>
          <span class="quoi">
            {#each g.etapes as e (e.recette)}
              <button onclick={() => ouvrir(e.batiment, e.sortie, e.quantite)}><b>{nombre(e.quantite)}</b> {nomObjet(e.sortie)}{#if perdu(e)}<small class="wa">{remplir(t.plan_perd, { p: nombre(perdu(e) * 100) })}</small>{/if}</button>
            {/each}
          </span>
        </li>
      {/each}
    </ol>
    {#if chaine.a_monter.length > 0}
      <p class="wa">
        {t.chaine_monter}
        {#each chaine.a_monter as p (p)}<button onclick={() => ouvrir('faconneuse', p, 1)}>{nomObjet(p)}</button>{/each}
      </p>
    {/if}
    {#if chaine.a_acheter.length > 0}
      <p class="wa">
        {t.chaine_acheter}
        {#each chaine.a_acheter as m (m.objet)}<button onclick={() => allerAcheter(jeu.catalogue!, m.objet, m.quantite)}>{quantiteCourte(m.objet, m.quantite)} {nomObjet(m.objet)}</button>{/each}
      </p>
    {/if}
    {#if chaine.matieres.length > 0}
      <p class="wa">
        {t.chaine_manque}
        {#each chaine.matieres as m (m.objet)}<button disabled={!ou(m.objet)} onclick={() => chercher(m.objet, m.quantite)}>{nomObjet(m.objet)} {quantiteCourte(m.objet, m.quantite)}</button>{/each}
      </p>
    {/if}
    {#if chaine.files_pleines.length > 0}<p class="wa">{remplir(t.chaine_pleine, { liste: nomsDe(chaine.files_pleines) })}</p>{/if}
    {#if pese > place}<p class="wa">{remplir(t.chaine_poids, { kg: poids(pese), place: poids(place) })}</p>{/if}
    {#if chaine.sans_bras.length > 0}<p>{remplir(t.chaine_bras, { liste: nomsDe(chaine.sans_bras) })}</p>{/if}
    <button class="btn plein" disabled={jeu.occupe || chaine.a_monter.length > 0 || chaine.files_pleines.length > 0} onclick={lancer}>
      {remplir(t.chaine_lancer, { n: chaine.etapes.length })}
    </button>
  </section>
{/if}

<style>
  .chaine {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
    border: 1px solid rgba(67, 209, 255, 0.28);
    background: rgba(10, 30, 48, 0.5);
  }
  h4 {
    margin: 0;
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  li {
    display: grid;
    grid-template-columns: 120px minmax(0, 1fr);
    gap: 4px 12px;
    align-items: baseline;
  }
  .ou {
    font-size: 14px;
    color: #8fb0d3;
  }
  .quoi {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
  }
  .chaine button:not(.btn) {
    padding: 0;
    border: 0;
    background: none;
    color: #c9dbef;
    font: 15px var(--corps);
    cursor: pointer;
  }
  .chaine button:not(.btn):hover {
    color: #43d1ff;
  }
  .quoi small {
    margin-left: 6px;
    font-size: 12px;
  }
  .quoi b {
    font-family: var(--mono);
    color: #e8f3ff;
  }
  p {
    margin: 0;
    font-size: 14px;
    color: #8fb0d3;
  }
  .wa,
  .wa button:not(.btn) {
    color: #ffcf7a !important;
  }
  .wa button {
    margin-right: 8px;
    text-decoration: underline;
  }
  :global(.fd.etroit) .chaine li {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(.fd.etroit) .chaine button {
    min-height: 44px;
  }
</style>
