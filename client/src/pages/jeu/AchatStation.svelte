<script lang="ts">
  // D1461 : ce que vend la station marchande d'un autre colon : sur place avec une flotte (rien de plus à payer), ou par
  // cargo (la course en plus).
  import { api } from '../../lib/api';
  import { demander, fiche, jeu, libelleQuantite, nomObjet, publics, quantiteCourte } from '../../lib/base.svelte';
  import { estA, nomFlotte } from '../../lib/flottes';
  import { nombre, remplir, taux } from '../../lib/format';
  import { nomMonnaie } from '../../lib/monnaie.svelte';
  import { fraisPort } from '../../lib/ventes.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import textes from '../../textes/fr.json';
  import type { OffreStation } from '../../types/OffreStation';
  import type { StationVoisine } from '../../types/StationVoisine';
  import type { VueBase } from '../../types/VueBase';

  let { vue, station: s }: { vue: VueBase; station: StationVoisine } = $props();
  const t = textes.jeu.etal;
  const ville = $derived(jeu.catalogue!.metropole.ville.find((v) => v.id === vue.etat.metropole) ?? jeu.catalogue!.metropole.ville[0]);
  const course = $derived(fraisPort(vue, jeu.catalogue!, ville.course_tx));
  const surPlace = $derived(vue.etat.flottes.flatMap((f, i) => (f.vaisseaux.length > 0 && estA(f, s.point as [number, number]) ? [i] : [])));
  let quantites = $state<Record<string, number>>({});
  const q = (o: OffreStation) => Math.min(o.quantite, Math.max(1, Math.floor(quantites[o.objet] ?? 1)));
  const du = (o: OffreStation) => Math.max(1, Math.ceil(q(o) * o.prix - 1e-9));
  const solde = (m: string) => (m === vue.etat.planete ? vue.etat.tx : (vue.etat.devises[m] ?? 0));
  async function acheter(o: OffreStation, avec?: number) {
    const quantite = q(o);
    const ok = await demander(
      () => api.acheterStation({ base: s.base, flotte: s.flotte, objet: o.objet, prix: o.prix, monnaie: o.monnaie, quantite, avec }),
      remplir(avec === undefined ? t.achete_cargo : t.achete_soute, { quoi: libelleQuantite(o.objet, quantite) }),
    );
    if (!ok) return;
    publics.stations = await api.voisins().then((r) => r.stations).catch(() => publics.stations);
  }
</script>

<ul>
  {#each s.offres as o (o.objet)}
    {@const court = solde(o.monnaie) < du(o)}
    <li>
      <div class="tete">
        <ImageObjet objet={o.objet} taille={34} />
        <span><b>{nomObjet(o.objet)}</b><small>{quantiteCourte(o.objet, o.quantite)} · {taux(o.prix)} {nomMonnaie(o.monnaie)}{fiche(o.objet)?.vrac ? t.par_kg : ''}</small></span>
        <input type="number" min="1" max={o.quantite} step="1" value={q(o)} aria-label={t.quantite} onchange={(e) => (quantites[o.objet] = e.currentTarget.valueAsNumber || 1)} />
      </div>
      {#each surPlace as n (n)}
        <button class="btn sm plein" disabled={jeu.occupe || court} onclick={() => void acheter(o, n)}>
          {remplir(t.acheter_soute, { nom: nomFlotte(vue, n), prix: nombre(du(o)), monnaie: nomMonnaie(o.monnaie) })}
        </button>
      {/each}
      <button class="btn sm" disabled={jeu.occupe || court || vue.etat.tx < course + (o.monnaie === vue.etat.planete ? du(o) : 0)} onclick={() => void acheter(o)}>
        {remplir(t.acheter_cargo, { prix: nombre(du(o)), monnaie: nomMonnaie(o.monnaie), course: nombre(course) })}
      </button>
      {#if court}<small class="mal">{remplir(t.manque, { n: nombre(du(o) - solde(o.monnaie)), monnaie: nomMonnaie(o.monnaie) })}</small>{/if}
    </li>
  {/each}
</ul>
{#if surPlace.length === 0}<p class="note">{t.sur_place}</p>{/if}

<style>
  ul {
    display: grid;
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    gap: 6px;
  }
  .tete {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .tete span {
    display: grid;
    flex: 1;
    min-width: 0;
    font-size: 14px;
    color: #e8f3ff;
  }
  small {
    font-size: 13px;
    color: #8fb0d3;
  }
  .mal {
    color: #ff8a8a;
  }
  input {
    width: 76px;
    min-height: 36px;
    padding: 4px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.74);
    color: #e8f3ff;
    font: 14px var(--mono);
  }
  .note {
    margin: 0;
    font-size: 13px;
    color: #8fb0d3;
  }
</style>
