<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // D897 (essai seulement) : le camp de marché noir de la planète (D638), découvert ou non, et ce qu'il vend. Les camps
  // viennent du panneau d'essai. D1432 (audit, O16, O17) : le camp installé et les trois suivants ; ses bâtiments se
  // montreront ici quand Preda en aura donné la liste.
  import { api } from '../../lib/api';
  import { heure, jeu, nomObjet, resumeStructure } from '../../lib/base.svelte';
  import ResumeCombat from './ResumeCombat.svelte';
  import { coordonnees, ecart } from '../../lib/carte';
  import { dureeJeuReel as duree, nombre, remplir } from '../../lib/format';
  import { IMAGES } from '../../lib/images';
  import { suivreLien, ui } from '../../lib/interface.svelte';
  import { cheminVue } from '../../lib/ecrans';
  import { enRonde } from '../../lib/ronde';
  import textes from '../../textes/fr.json';
  import type { CampNoir } from '../../types/CampNoir';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.marche_noir_essai;
  const mn = jeu.catalogue!.marche_noir;

  let instant = $state(Math.floor(heure()));
  let camps = $state<CampNoir[] | null>(null);
  let erreur = $state(false);
  let essai = $state(0);
  $effect(() => {
    void essai;
    let fini = false;
    const lire = async () => {
      try {
        const p = await api.admin();
        if (fini) return;
        camps = p.camps;
        erreur = false;
      } catch {
        if (!fini) erreur = true;
      }
    };
    void lire();
    const arreter = enRonde(lire, 30_000);
    const minuteur = setInterval(() => (instant = Math.floor(heure())), 5000);
    return () => {
      fini = true;
      arreter();
      clearInterval(minuteur);
    };
  });

  /** Combien de camps à venir se montrent après celui qui est installé. */
  const SUIVANTS = 3;
  const vus = $derived.by(() => {
    const tries = (camps ?? []).filter((c) => c.fin > instant).sort((a, b) => a.debut - b.debut);
    return [...tries.filter((c) => c.debut <= instant), ...tries.filter((c) => c.debut > instant).slice(0, SUIVANTS)];
  });
  const voir = (c: CampNoir) => suivreLien({ chemin: cheminVue('planete', { genre: 'base' }), point: c.point });
  const km = (c: CampNoir) => nombre(Math.hypot(...ecart(vue.base, c.point)) / 10, 1);
  const connu = (c: CampNoir) => (vue.camps ?? []).some((k) => k.id === c.id);
  const denonce = (c: CampNoir) => vue.etat.camps_denonces.includes(c.id);
</script>

<div class="page-camp" class:etroit={ui.etroit}>
  <section class="hero">
    <div class="photo"><img src={IMAGES.campNoir} alt="" /></div>
    <div class="identite">
      <h1>{t.titre}</h1>
      <p class="essai">{t.essai}</p>
      <p class="texte">{t.role}</p>
      <!-- D1112 (Preda : « juste une fiche ») : son résumé de combat, comme un véhicule ; un camp ne se combat pas encore. -->
      <ResumeCombat resume={resumeStructure('marche_noir', 1)} />
    </div>
  </section>

  <section class="bloc">
    <h3>{t.camps}</h3>
    {#if erreur && camps === null}
      <p class="note" role="alert">{t.erreur}</p>
      <button class="btn relire" onclick={() => (essai += 1)}>{textes.jeu.reessayer}</button>
    {:else if camps === null}
      <p class="note" role="status">{textes.jeu.reseau.charge}</p>
    {:else if vus.length === 0}
      <p class="note">{t.aucun}</p>
    {/if}
    {#each vus as c (c.id)}
      {@const installe = c.debut <= instant}
      <article class:installe>
        <b>{installe ? t.installe : remplir(t.a_venir, { temps: duree(c.debut - instant) })}</b>
        <span>{coordonnees(c.point, 1)}</span>
        <span>{remplir(t.distance, { km: km(c) })}</span>
        <span>{installe ? remplir(t.part, { temps: duree(c.fin - instant) }) : remplir(t.duree, { temps: duree(c.fin - c.debut) })}</span>
        <!-- « Pas découvert » ne s'écrit plus à chaque ligne : seul ce qui l'est se dit. -->
        <span class="vert">{denonce(c) ? t.denonce : connu(c) ? t.connu : ''}</span>
        <button class="btn sm" onclick={() => voir(c)}>{t.voir_carte}</button>
      </article>
    {/each}
  </section>

  <section class="bloc">
    <h3>{t.articles}</h3>
    <ul class="articles">
      {#each mn.article as a (a.objet)}
        <li><span>{nomObjet(a.objet)}{#if a.prohibe}<em>{t.prohibe}</em>{/if}</span><b>{nombre(a.prix_tx)} {monnaie.sigle}</b></li>
      {/each}
    </ul>
  </section>
</div>

<style>
  .page-camp {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 22px 18px 28px;
  }
  .page-camp.etroit {
    padding: 8px 10px 16px;
    gap: 10px;
  }
  .hero {
    display: grid;
    grid-template-columns: minmax(220px, 1fr) minmax(260px, 2fr);
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(255, 181, 71, 0.25);
  }
  .photo {
    position: relative;
    min-height: 190px;
    overflow: hidden;
    background: #02060e;
  }
  .photo img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .identite {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
  }
  h1 {
    margin: 0;
    font-size: clamp(22px, 3vw, 30px);
    line-height: 1.1;
    letter-spacing: 4px;
  }
  h3 {
    margin: 0;
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .essai {
    margin: 0;
    font: 12px var(--mono);
    color: #ffb547;
  }
  .texte {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: #b4cde6;
  }
  .bloc {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(255, 181, 71, 0.2);
  }
  .relire {
    align-self: flex-start;
  }
  article {
    display: grid;
    grid-template-columns: 140px 110px 150px 1fr 90px auto;
    gap: 10px;
    align-items: center;
    padding: 6px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 13px;
    color: #c9dbef;
  }
  article b {
    color: #e8f3ff;
  }
  article.installe b {
    color: #9be05f;
  }
  .etroit .hero {
    grid-template-columns: minmax(0, 1fr);
  }
  .etroit h1 {
    letter-spacing: 2px;
  }
  .etroit article {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 2px 12px;
    padding: 10px 0;
  }
  .etroit article .vert:empty {
    display: none;
  }
  .etroit article .btn {
    grid-column: 1 / -1;
    height: 44px;
    margin-top: 6px;
  }
  .etroit .articles em {
    font-size: 12px;
  }
  .vert {
    color: #9be05f;
  }
  .articles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 4px 18px;
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 13px;
    color: #c9dbef;
  }
  .articles li {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
  }
  .articles em {
    margin-left: 6px;
    font: 10px var(--mono);
    font-style: normal;
    color: #ff8a94;
  }
  .note {
    margin: 0;
    font-size: 12px;
    color: #9db6d8;
  }
</style>
