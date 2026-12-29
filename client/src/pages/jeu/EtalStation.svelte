<script lang="ts">
  // D1461 (Preda, 16/12 : « un véhicule dans une flotte qui permet de vendre du stock au prix et dans la devise que son
  // propriétaire souhaite ») : l'étal de ma station marchande : ce qu'elle a en soute, et le prix de chaque objet.
  import { agir, bornesEtal, fiche, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre, remplir, taux } from '../../lib/format';
  import { nomMonnaie } from '../../lib/monnaie.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, numero }: { vue: VueBase; numero: number } = $props();
  const t = textes.jeu.etal;
  const flotte = $derived(vue.etat.flottes[numero]);
  const taxe = jeu.catalogue!.metropole.regles.taxe_pct;
  /** Ce que le Comptoir refuse ne se vend pas ici non plus : les humains et la contrebande. */
  const interdit = (o: string) => {
    const f = fiche(o);
    return f?.categorie === 'equipier' || jeu.catalogue!.marche_noir.article.some((a) => a.objet === o && a.prohibe);
  };
  const objets = $derived(Object.entries(flotte?.soute ?? {}).filter(([o, q]) => (q ?? 0) >= 1 && !interdit(o)) as [string, number][]);
  const monnaies = $derived([vue.etat.planete, 'px', ...vue.change.monnaies.filter((m) => m !== 'px' && m !== vue.etat.planete)]);
  // Ce que le Trader tape, tant qu'il n'a pas validé.
  let prix = $state<Record<string, number | null>>({});
  let monnaie = $state<Record<string, string>>({});
  const prixDe = (o: string) => (o in prix ? prix[o] : (flotte?.etal?.[o]?.prix ?? null));
  const monnaieDe = (o: string) => monnaie[o] ?? flotte?.etal?.[o]?.monnaie ?? vue.etat.planete;
  const change = (o: string) => {
    const e = flotte?.etal?.[o];
    return !e || e.prix !== prixDe(o) || e.monnaie !== monnaieDe(o);
  };
  async function fixer(objet: string, p: number | null) {
    const ok = await agir(
      { type: 'fixer_prix', flotte: numero, objet, prix: p, monnaie: monnaieDe(objet) },
      remplir(p === null ? t.retire : t.mis, { nom: nomObjet(objet) }),
    );
    if (ok) {
      delete prix[objet];
      delete monnaie[objet];
    }
  }
</script>

<section class="etal">
  <h3>{t.titre}</h3>
  <p class="note">{remplir(flotte?.deployee ? t.aide_ouvert : t.aide_ferme, { taxe: nombre(taxe) })}</p>
  {#if objets.length === 0}
    <p class="note">{t.vide}</p>
  {:else}
    <ul>
      {#each objets as [o, q] (o)}
        {@const e = flotte?.etal?.[o]}
        {@const p = prixDe(o)}
        {@const b = change(o) ? bornesEtal(o, monnaieDe(o)) : null}
        <li class:vend={e !== undefined}>
          <span class="image"><ImageObjet objet={o} taille={36} /></span>
          <span class="nom"><b>{nomObjet(o)}</b><small>{quantiteCourte(o, q)}{e ? ` · ${remplir(t.a_ce_prix, { p: taux(e.prix), monnaie: nomMonnaie(e.monnaie) })}` : ''}</small></span>
          <span class="prix">
            <input
              type="number"
              min={b?.[0] ?? 0.01}
              max={b?.[1]}
              step="any"
              value={p}
              aria-label={remplir(fiche(o)?.vrac ? t.prix_kg : t.prix_unite, { nom: nomObjet(o) })}
              placeholder={fiche(o)?.vrac ? t.le_kg : t.l_unite}
              oninput={(ev) => (prix[o] = Number.isFinite(ev.currentTarget.valueAsNumber) ? ev.currentTarget.valueAsNumber : null)}
            />
            <select aria-label={t.monnaie} value={monnaieDe(o)} onchange={(ev) => (monnaie[o] = ev.currentTarget.value)}>
              {#each monnaies as m (m)}<option value={m}>{nomMonnaie(m)}</option>{/each}
            </select>
          </span>
          {#if b}<small class="note">{remplir(textes.jeu.ville_v5.comptoir.de_a, { min: taux(b[0]), max: taux(b[1]) })}</small>{/if}
          {#if e && !change(o)}
            <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => void fixer(o, null)}>{t.retirer}</button>
          {:else}
            <button class="btn sm plein" disabled={jeu.occupe || p === null || b === null || p < b[0] || p > b[1]} onclick={() => void fixer(o, p)}>{e ? t.changer : t.mettre}</button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .etal {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 14px;
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  h3 {
    margin: 0;
    font: 600 16px/1.2 var(--corps);
    color: #fff;
  }
  .note {
    margin: 0;
    font-size: 13px;
    color: #8fb0d3;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
    padding: 8px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  .image {
    flex: none;
  }
  .nom {
    display: grid;
    flex: 1 1 150px;
    min-width: 0;
    font-size: 14px;
    color: #e8f3ff;
  }
  .nom small {
    font-size: 13px;
    color: #8fb0d3;
  }
  .vend .nom small {
    color: #5fe0a0;
  }
  .prix {
    display: flex;
    gap: 6px;
  }
  input,
  select {
    min-height: 36px;
    padding: 4px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.74);
    color: #e8f3ff;
    font: 14px var(--mono);
  }
  input {
    width: 96px;
  }
  li .btn {
    min-width: 116px;
  }
</style>
