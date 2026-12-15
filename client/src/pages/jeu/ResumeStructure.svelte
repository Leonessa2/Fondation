<script lang="ts">
  // D1112 : le résumé de combat d'une structure d'État (Métropole, Capitale) dont l'état vient du serveur : relu chaque
  // minute (comme la fiche d'un Superviseur), puis montré par ResumeCombat.
  import { api } from '../../lib/api';
  import { jeu, nomObjet, resumeStructure } from '../../lib/base.svelte';
  import { tourellesStructure } from '../../lib/batimentsEtat';
  import ResumeCombat from './ResumeCombat.svelte';

  let {
    sorte,
    niveau,
    cible,
    forme = 'liste',
  }: { sorte: string; niveau: number; cible: string; forme?: 'liste' | 'bandeau' } = $props();

  let pct = $state(100);
  $effect(() => {
    const planete = jeu.planete;
    const id = cible;
    const lire = () => {
      void api
        .superviseurs(planete)
        .then((r) => {
          const rang = r.structures.indexOf(id);
          pct = r.prises.includes(id) ? 0 : (r.etats[rang]?.pct ?? 100);
        })
        .catch(() => {});
    };
    lire();
    const minuteur = setInterval(lire, 60_000);
    return () => clearInterval(minuteur);
  });
</script>

<ResumeCombat resume={resumeStructure(sorte, niveau, [], pct)} tourelles={tourellesStructure(sorte).map(nomObjet)}
  {forme}
/>
