<script lang="ts">
  // D881 : d'où la Centrale tire son eau et ce que brûlent ses chaudières. Les pompes prennent l'eau de la
  // Capitale (si le réseau d'eau dessert la base : abonnement ou programme d'aide) ou forent elles-mêmes ; les
  // chaudières brûlent le gaz de la Capitale (si l'abonnement au gaz court) ou le combustible de l'Entrepôt.
  import { agir, jeu } from '../../lib/base.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.centrale.sources;
  const abonne = (id: string) => vue.reseaux.some((r) => r.id === id && r.fin != null && r.fin > vue.maintenant);
  const aide = $derived(
    vue.etat.tutoriel > TUTO.ALLUMER_CENTRALE && (vue.etat.sortie_aide == null || vue.maintenant < vue.etat.sortie_aide),
  );
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const eauCapitale = $derived(abonne('eau') || aide);
  const gazCapitale = $derived(abonne('gaz'));

  const lignes = $derived([
    {
      cle: 'eau',
      titre: t.pompes,
      choix: vue.etat.centrale.eau as string,
      capitale: eauCapitale,
      options: [
        { id: 'capitale', nom: t.capitale, action: { type: 'choisir_eau', source: 'capitale' } as Action },
        { id: 'forage', nom: t.forage, action: { type: 'choisir_eau', source: 'forage' } as Action },
      ],
      effet:
        vue.etat.centrale.eau === 'capitale' && eauCapitale ? t.pompes_capitale : vue.etat.centrale.eau === 'capitale' ? t.pompes_sans : t.pompes_forage,
    },
    {
      cle: 'gaz',
      titre: t.chaudieres,
      choix: vue.etat.centrale.chaudieres as string,
      capitale: gazCapitale,
      options: [
        { id: 'capitale', nom: t.capitale, action: { type: 'choisir_chaudieres', source: 'capitale' } as Action },
        { id: 'entrepot', nom: t.entrepot, action: { type: 'choisir_chaudieres', source: 'entrepot' } as Action },
      ],
      effet:
        vue.etat.centrale.chaudieres === 'capitale' && gazCapitale
          ? t.chaudieres_capitale
          : vue.etat.centrale.chaudieres === 'capitale'
            ? t.chaudieres_sans
            : t.chaudieres_entrepot,
    },
  ]);
</script>

<div class="sources">
  {#each lignes as ligne (ligne.cle)}
    <div class="source">
      <span class="lab">{ligne.titre}</span>
      <div class="choix" role="group" aria-label={ligne.titre}>
        {#each ligne.options as option (option.id)}
          {@const pris = ligne.choix === option.id}
          <button
            class:pris
            aria-pressed={pris}
            disabled={jeu.occupe || pris || !libre || (option.id === 'capitale' && !ligne.capitale)}
            title={option.id === 'capitale' && !ligne.capitale ? (ligne.cle === 'eau' ? t.abonnement_eau : t.abonnement_gaz) : undefined}
            onclick={() => void agir(option.action)}
          >
            {option.nom}
          </button>
        {/each}
      </div>
      <span class="effet">{ligne.effet}</span>
    </div>
  {/each}
</div>

<style>
  .sources {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 16px 14px;
  }
  .source {
    display: grid;
    grid-template-columns: 110px auto 1fr;
    align-items: center;
    gap: 12px;
  }
  .lab {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .choix {
    display: inline-flex;
    border: 1px solid rgba(120, 190, 255, 0.25);
  }
  .choix button {
    padding: 5px 12px;
    font: 600 12px var(--titre);
    letter-spacing: 0.06em;
    color: #c9dbef;
    background: rgba(4, 10, 22, 0.6);
  }
  .choix button + button {
    border-left: 1px solid rgba(120, 190, 255, 0.25);
  }
  .choix button.pris {
    color: #04101c;
    background: #43d1ff;
  }
  .choix button:disabled:not(.pris) {
    color: #5d7590;
    cursor: not-allowed;
  }
  .effet {
    font-size: 13px;
    color: #9fb6cf;
  }
  @media (max-width: 900px) {
    .source {
      grid-template-columns: 1fr;
      gap: 4px;
    }
  }
</style>
