<script lang="ts">
  // D1864 : la sous-page Colis du Chantier, où se pose le Packageur (D978) : emballer, faire porter à la gare, faire chercher
  // ce qui est arrivé. Le Quai n'en montre rien (D1196).
  import { fiche, jeu } from '../../lib/base.svelte';
  import { passager } from '../../lib/depots';
  import type { VueBase } from '../../types/VueBase';
  import Colis from './Colis.svelte';
  import Courses from './Courses.svelte';

  let { vue }: { vue: VueBase } = $props();
  // Les deux listes se rechargent ensemble.
  let tic = $state(0);
  const changer = () => void tic++;
  const catalogue = jeu.catalogue!;
  const interdit = (o: string) =>
    !fiche(o) || o === 'humain' || passager(o) || fiche(o)?.categorie === 'equipage' || catalogue.marche_noir.article.some((a) => a.prohibe && a.objet === o);
  const objets = $derived(
    Object.entries(vue.etat.entrepot as Record<string, number>)
      .filter(([o, q]) => q >= 1 - 1e-9 && !interdit(o))
      .map(([o]) => o),
  );
</script>

<Colis {vue} {objets} {tic} {changer} />
<Courses {vue} {tic} {changer} cote="colon" />
