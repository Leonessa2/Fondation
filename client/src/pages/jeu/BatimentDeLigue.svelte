<script lang="ts">
  // D1432 (B-CAS, G7) : le Fonctionnement de la Caserne, du Radar et de la Gare, qui n'ont rien à régler : ce que le
  // bâtiment donne à cet instant, et la ligue qu'il demande. Tout vient des règles et de l'état de la base.
  import { jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: 'caserne' | 'radar' | 'gare' } = $props();

  const t = textes.jeu.page_batiment.sans_reglage;
  const ligues: Record<string, { nom: string }> = textes.jeu.ligues.liste;
  const r = jeu.catalogue!.batiments.regles;
  const niveau = $derived(vue.etat.batiments[batiment]?.niveau ?? 0);
  const ligue = $derived(jeu.catalogue!.metropole.article.find((a) => a.objet === `kit_${batiment}`)?.ligue ?? null);

  const lignes = $derived.by((): { cle: string; valeur: string }[] => {
    if (batiment === 'caserne') {
      return [
        {
          cle: t.recrues,
          valeur: `${nombre(Math.floor(vue.etat.entrepot['caserne:recrue'] ?? 0))} / ${nombre(r.caserne_recrues_max + r.caserne_recrues_max_par_niveau * niveau)}`,
        },
        { cle: t.formation, valeur: remplir(t.par_jour, { n: nombre(r.caserne_recrues_h * (1 + r.caserne_recrues_par_niveau * niveau) * 24, 1) }) },
        { cle: t.marine, valeur: nombre(r.caserne_recrues_par_unite) },
      ];
    }
    if (batiment === 'radar') return [{ cle: t.vue, valeur: `× ${nombre(1 + r.radar_vue_base + r.radar_vue_par_niveau * niveau, 2)}` }];
    return [{ cle: t.train, valeur: vue.etat.train ? t.train_service : t.train_aucun }];
  });
</script>

<Panneau titre={textes.jeu.batiments[batiment].nom} aide={batiment === 'radar' ? t.radar_aide : ''}>
  <dl class="kvl">
    {#each lignes as l (l.cle)}
      <dt>{l.cle}</dt>
      <dd>{l.valeur}</dd>
    {/each}
    <dt>{t.ligue}</dt>
    <dd>{ligue ? (ligues[ligue]?.nom ?? ligue) : t.toutes}</dd>
  </dl>
</Panneau>

<style>
  .kvl {
    max-width: 520px;
  }
</style>
