<script lang="ts">
  // La Raffinerie (D544, D549) : plusieurs lignes ; chacune traite une roche brute de l'Entrepôt, ou
  // le minerai brut que le joueur a chargé (D545). Il en sort des minerais, des scories et des pertes.
  import { agir, enStock, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { poids, pourcent, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { PartSortie } from '../../types/PartSortie';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.raffinage;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.production.raffinerie;
  const roches = catalogue.roches.roche;
  const simples = roches.filter((r) => r.sorte === 'mono');
  const mixtes = roches.filter((r) => r.sorte === 'poly');

  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const niveau = $derived(vue.etat.batiments.raffinerie?.niveau ?? 0);
  const nombre = $derived(1 + Math.floor(niveau / Math.max(1, regles.lignes_tous_les)));
  const charge = $derived(enStock(regles.charge));
  const brut = $derived(Math.floor(enStock(regles.entree) + 1e-9));
  /** Ce que traite chaque ligne : une ligne jamais réglée garde son choix par défaut. */
  const lignes = $derived(
    Array.from({ length: nombre }, (_, i) => {
      const choix = vue.etat.raffinerie?.lignes ?? [];
      return i < choix.length ? (choix[i] ?? null) : i === 0 ? regles.entree : null;
    }),
  );

  function sorties(entree: string): PartSortie[] {
    if (entree === regles.entree) return regles.sortie;
    return roches.find((r) => r.id === entree)?.sortie ?? [];
  }
  function choisir(ligne: number, valeur: string) {
    const entree = valeur === '' ? undefined : valeur;
    const nom = entree === undefined ? t.arret : entree === regles.entree ? t.minerai_charge : nomObjet(entree);
    void agir({ type: 'choisir_entree_raffinerie', ligne, entree }, remplir(t.choisie, { n: ligne + 1, nom }));
  }
</script>

{#snippet objet(id: string, detail: string)}
  {@const dessin = dessinObjet(id, 'ressource')}
  <span class="objet">
    {#if photoObjet(id)}<img src={photoObjet(id)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={28} />{/if}
    <b>{nomObjet(id)}</b>
    <span>{detail}</span>
  </span>
{/snippet}

<section class="raffinage">
  <p class="tete">
    <span class="titre">{t.titre}</span>
    <span class="compte">{nombre}</span>
    <span class="note">{t.aide}</span>
  </p>

  {#each lignes as entree, i (i)}
    <article class="ligne">
      <header>
        <span class="nom-ligne">{remplir(t.ligne, { n: i + 1 })}</span>
        <label class="choix">
          <span class="lab">{t.entree}</span>
          <select value={entree ?? ''} disabled={!libre || jeu.occupe} onchange={(e) => choisir(i, e.currentTarget.value)}>
            <option value="">{t.arret}</option>
            <option value={regles.entree}>{t.minerai_charge}</option>
            <optgroup label={t.simples}>
              {#each simples as r (r.id)}
                <option value={r.id}>{r.code} · {nomObjet(r.id)} ({quantiteCourte(r.id, enStock(r.id))})</option>
              {/each}
            </optgroup>
            <optgroup label={t.mixtes}>
              {#each mixtes as r (r.id)}
                <option value={r.id}>{r.code} · {nomObjet(r.id)} ({quantiteCourte(r.id, enStock(r.id))})</option>
              {/each}
            </optgroup>
          </select>
        </label>
      </header>
      {#if entree}
        {@const parts = sorties(entree)}
        {@const pertes = Math.max(0, 1 - parts.reduce((s, p) => s + p.part, 0))}
        <div class="flux">
          {@render objet(entree, entree === regles.entree ? poids(brut) : quantiteCourte(entree, enStock(entree)))}
          <Icone trace={SIGNES.fleche} taille={20} />
          {#each parts as sortie (sortie.objet)}
            {@render objet(sortie.objet, pourcent(sortie.part * 100))}
          {/each}
          {#if pertes > 0.001}<span class="pertes">{t.pertes} · {pourcent(pertes * 100)}</span>{/if}
        </div>
        {#if entree === regles.entree}
          {#if charge > 0.05}<p class="note"><b>{t.charge} · {poids(charge)}</b></p>{/if}
          <p class="note">{brut >= 1 ? t.aide_charge : libre ? t.vide_libre : t.vide}</p>
        {/if}
      {/if}
    </article>
  {/each}

  <p class="verrou">
    <Icone trace={SIGNES.cadenas} taille={14} />
    {remplir(t.ligne, { n: nombre + 1 })} · {remplir(t.verrou, { n: nombre * Math.max(1, regles.lignes_tous_les) })}
  </p>
</section>

<style>
  .raffinage {
    align-self: stretch;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .tete {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 4px 12px;
  }
  .titre {
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .compte {
    font: 13px var(--mono);
    color: #9fdcff;
  }
  .ligne {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px 12px 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-left: 2px solid rgba(67, 209, 255, 0.6);
    background: rgba(4, 10, 22, 0.6);
  }
  header {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 8px 14px;
  }
  .nom-ligne {
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .choix {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1 1 220px;
    justify-content: flex-end;
    min-width: 0;
  }
  .lab {
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #6f88ad;
    text-transform: uppercase;
  }
  select {
    flex: 0 1 auto;
    min-width: 0;
    min-height: 32px;
    max-width: 100%;
    padding: 0 8px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: #07111f;
    color: #e8f3ff;
    font: 13px var(--corps);
  }
  .flux {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    color: #43d1ff;
  }
  .objet {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    gap: 3px;
    min-width: 80px;
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #c9dbef;
    font: 12px var(--mono);
    text-align: center;
  }
  .objet img {
    width: var(--vignette);
    height: var(--vignette);
    object-fit: cover;
  }
  .objet b {
    font: 600 12px var(--corps);
    color: #e8f3ff;
  }
  .pertes {
    padding: 6px 8px;
    border: 1px dashed rgba(255, 181, 71, 0.4);
    color: #ffcf7a;
    font: 12px var(--mono);
  }
  .verrou {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border: 1px dashed rgba(120, 190, 255, 0.2);
    font: 12px var(--mono);
    color: #6f88ad;
  }
</style>
