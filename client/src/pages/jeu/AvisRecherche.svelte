<script lang="ts">
  // La compagnie Avis de Recherche (BIBLE §9.2, §11.4, D601, D602), au dessin de la maquette
  // « Compagnie » : « Avis en cours », une carte par vaisseau repéré par les Superviseurs, papier
  // clair et encre rouge. PROVISOIRE : on ne voit que ses propres flottes (pas encore d'autres joueurs),
  // et pas de prime (Q-K42).
  import { nomFlotte } from '../../lib/flottes';
  import { nombre, poids, rebours, remplir } from '../../lib/format';
  import { jeu } from '../../lib/base.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.avis_recherche;
  const regles = jeu.catalogue!.flottes.saut;
  const avis = $derived(
    vue.etat.flottes.flatMap((f, numero) =>
      f.recherchee && f.recherchee.fin > vue.maintenant ? [{ numero, ...f.recherchee }] : [],
    ),
  );
</script>

<section class="avis">
  <h2>{t.titre}</h2>
  {#if avis.length === 0}
    <p class="vide">{t.vide}</p>
  {:else}
    <div class="cartes">
      {#each avis as a (a.numero)}
        <article>
          <b>{nomFlotte(vue, a.numero)}</b>
          <p>{remplir(t.carte, { kg: poids(a.kg) })}</p>
          <span class="reste">{remplir(t.reste, { temps: rebours(a.fin - vue.maintenant) })}</span>
          <a class="voir" href="/flotte/{a.numero + 1}">{t.voir}</a>
        </article>
      {/each}
    </div>
  {/if}
  <p class="fine">{remplir(t.note, { heures: nombre(regles.avis_recherche_s / 3600) })}</p>
</section>

<style>
  .avis {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 20px 24px;
    background: #e9e2d0;
    color: #1a1210;
  }
  .avis h2 {
    margin: 0;
    color: #1a1210;
    font: 700 18px var(--titre);
    letter-spacing: 3px;
    text-transform: uppercase;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 12px;
  }
  article {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px;
    border: 1px solid rgba(26, 18, 16, 0.3);
    background: #f5efe0;
    clip-path: polygon(0 0, calc(100% - 16px) 0, 100% 16px, 100% 100%, 0 100%);
  }
  article b {
    font: 700 15px var(--corps);
  }
  article p,
  .vide {
    margin: 0;
    font-size: 14px;
  }
  .reste {
    font: 700 13px var(--mono);
    color: #c4161c;
  }
  .voir {
    align-self: flex-start;
    padding: 6px 12px;
    background: #c4161c;
    color: #f5efe0;
    font: 700 11px var(--mono);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    text-decoration: none;
  }
  .fine {
    margin: 0;
    font-size: 12px;
    color: rgba(26, 18, 16, 0.7);
  }
</style>
