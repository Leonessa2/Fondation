<script lang="ts">
  // La Raffinerie (D544) : du minerai brut entre, trois minerais et des déchets en sortent.
  // Le joueur la charge depuis l’Entrepôt (D545).
  import { enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { poids, pourcent } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';

  const t = textes.jeu.raffinage;
  const regles = jeu.catalogue!.production.raffinerie;
  const stock = $derived(Math.floor(enStock(regles.entree) + 1e-9));
  const charge = $derived(enStock(regles.charge));
</script>

{#snippet objet(id: string, detail: string)}
  {@const dessin = dessinObjet(id, 'ressource')}
  <span class="objet">
    {#if photoObjet(id)}<img src={photoObjet(id)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={34} />{/if}
    <b>{nomObjet(id)}</b>
    <span>{detail}</span>
  </span>
{/snippet}

<section class="raffinage">
  <p class="lab">{t.titre}</p>
  <div class="flux">
    {@render objet(regles.entree, poids(stock))}
    <Icone trace={SIGNES.fleche} taille={22} />
    {#each regles.sortie as sortie (sortie.objet)}
      {@render objet(sortie.objet, pourcent(sortie.part * 100))}
    {/each}
  </div>
  {#if charge > 0.05}<p class="note"><b>{t.charge} · {poids(charge)}</b></p>{/if}
  <p class="note">{stock >= 1 ? t.aide : t.vide}</p>
</section>

<style>
  .raffinage {
    align-self: stretch;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
    padding: 12px;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .flux {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    color: #43d1ff;
  }
  .objet {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    gap: 3px;
    min-width: 84px;
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #c9dbef;
    font: 12px var(--mono);
  }
  .objet img {
    width: 56px;
    height: 42px;
    object-fit: cover;
  }
  .objet b {
    font: 600 13px var(--corps);
    color: #e8f3ff;
  }
</style>
