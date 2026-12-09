<script lang="ts">
  // La compagnie Avis de Recherche (BIBLE §9.2, §11.4, D602), au dessin de la maquette « Compagnie » :
  // « Avis en cours », papier clair et encre rouge. D673 : les avis mettent une prime sur la tête des
  // pillards d'autres planètes. D685 : chaque raid contre une colonie de la planète en pose une ; raider
  // la colonie du pillard en rapporte une part (on y va depuis une escale sur sa planète). Les anciens
  // avis des flottes (d'avant D673) restent jusqu'à leur fin.
  import { api } from '../../lib/api';
  import { cheminSurface } from '../../lib/ecrans';
  import { nomFlotte } from '../../lib/flottes';
  import { nombre, poids, rebours, remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import aliare from '../../images/planetes/aliare.webp';
  import celean from '../../images/planetes/celean.webp';
  import teide from '../../images/planetes/teide.webp';
  import type { Pillard } from '../../types/Pillard';
  import type { VueBase } from '../../types/VueBase';

  // D746 (44) : le nombre de primes ouvertes, pour l'encadré de la page.
  let { vue, primes = $bindable(0) }: { vue: VueBase; primes?: number } = $props();
  const tv = textes.jeu.ville_v5.avis;

  const t = textes.jeu.avis_recherche;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const IMAGES: Record<string, string> = { teide, aliare, celean };
  const avis = $derived(
    vue.etat.flottes.flatMap((f, numero) =>
      f.recherchee && f.recherchee.fin > vue.maintenant ? [{ numero, ...f.recherchee }] : [],
    ),
  );
  let pillards = $state<Pillard[]>([]);
  $effect(() => {
    void api
      .pillards()
      .then((r) => (pillards = r.pillards))
      .catch(() => (pillards = []));
  });
  const actifs = $derived(pillards.filter((p) => p.fin > vue.maintenant));
  $effect(() => {
    primes = actifs.length;
  });
</script>

<section class="avis">
  <h2>{t.pillards}</h2>
  <!-- D748 : un seul paragraphe, et pas de « Aucun pillard recherché » en double. -->
  <p class="fine">{tv.texte}</p>
  {#if actifs.length > 0}
    <div class="cartes">
      {#each actifs as p (p.nom)}
        <article class="pillard">
          {#if IMAGES[p.planete]}<img src={IMAGES[p.planete]} alt="" />{/if}
          <span class="tampon">{t.titre}</span>
          <b>{remplir(t.pillard, { nom: p.nom, planete: planetes[p.planete] ?? p.planete })}</b>
          <span class="prime">{remplir(t.prime, { tx: nombre(p.prime_tx) })}</span>
          <span class="reste">{remplir(t.reste, { temps: rebours(p.fin - vue.maintenant) })}</span>
          <Lien vers={cheminSurface(p.planete)} classe="voir">{planetes[p.planete] ?? p.planete}</Lien>
        </article>
      {/each}
    </div>
  {/if}

  {#if avis.length > 0}
    <h2>{t.flottes}</h2>
    <div class="cartes">
      {#each avis as a (a.numero)}
        <article>
          <b>{nomFlotte(vue, a.numero)}</b>
          <small>{t.ancien}</small>
          <p>{remplir(t.carte, { kg: poids(a.kg) })}</p>
          <span class="reste">{remplir(t.reste, { temps: rebours(a.fin - vue.maintenant) })}</span>
          <a class="voir" href="/flotte/{a.numero + 1}">{t.voir}</a>
        </article>
      {/each}
    </div>
  {/if}
</section>

<!-- D750 (Q22) : une ligne pour les contrebandiers. PROVISOIRE : le serveur n'en recherche pas encore. -->
<section class="avis contrebande">
  <h2>{tv.contrebandiers}</h2>
  <p class="fine">{tv.contrebandiers_vide}</p>
</section>

<style>
  .avis {
    display: flex;
    flex-direction: column;
    gap: 14px;
    margin: 18px 18px 0;
    padding: 18px 20px;
    background: rgba(4, 10, 22, 0.82);
    color: #dfe8f5;
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-top: 2px solid var(--b-clair, #e9e2d0);
    backdrop-filter: blur(12px);
  }
  .avis h2 {
    margin: 0;
    color: #f2f6fc;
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
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px;
    border: 1px solid rgba(26, 18, 16, 0.3);
    background: #f5efe0;
    clip-path: polygon(0 0, calc(100% - 16px) 0, 100% 16px, 100% 100%, 0 100%);
  }
  /* Le pillard : sa planète en vignette, le tampon rouge de l'avis. */
  .pillard img {
    width: 100%;
    height: 110px;
    object-fit: cover;
    filter: sepia(0.45) contrast(1.1);
    border: 1px solid rgba(26, 18, 16, 0.4);
  }
  .tampon {
    position: absolute;
    top: 22px;
    right: 24px;
    padding: 3px 10px;
    border: 2px solid #c4161c;
    color: #c4161c;
    background: rgba(245, 239, 224, 0.85);
    font: 700 11px var(--mono);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    transform: rotate(-6deg);
  }
  article b {
    font: 700 15px var(--corps);
  }
  .prime {
    font: 700 20px var(--mono);
    color: #1a1210;
  }
  article p {
    margin: 0;
    font-size: 14px;
  }
  .reste {
    font: 700 13px var(--mono);
    color: #c4161c;
  }
  .voir,
  article :global(.voir) {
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
    max-width: 90ch;
    font-size: 14px;
    line-height: 1.45;
    color: #c9d6ea;
  }
</style>
