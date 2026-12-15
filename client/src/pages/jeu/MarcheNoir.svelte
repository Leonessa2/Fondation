<script lang="ts">
  // D897 (essai seulement) : le camp de marché noir de la planète (D638), découvert ou non, ce qu'il vend, et la place
  // de ses bâtiments, que Jonathan donnera. Les camps viennent du panneau d'essai.
  import { api } from '../../lib/api';
  import { heure, jeu, nomObjet, resumeStructure } from '../../lib/base.svelte';
  import { tourellesStructure } from '../../lib/batimentsEtat';
  import ResumeCombat from './ResumeCombat.svelte';
  import { coordonnees, ecart } from '../../lib/carte';
  import { dureeJeuReel as duree, nombre, remplir } from '../../lib/format';
  import { IMAGES } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { CampNoir } from '../../types/CampNoir';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.marche_noir_essai;
  const mn = jeu.catalogue!.marche_noir;

  let instant = $state(Math.floor(heure()));
  let camps = $state<CampNoir[] | null>(null);
  $effect(() => {
    let fini = false;
    const lire = async () => {
      try {
        const p = await api.admin();
        if (!fini) camps = p.camps;
      } catch {
        if (!fini) camps = [];
      }
    };
    void lire();
    const lecture = setInterval(lire, 30_000);
    const minuteur = setInterval(() => (instant = Math.floor(heure())), 5000);
    return () => {
      fini = true;
      clearInterval(lecture);
      clearInterval(minuteur);
    };
  });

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
      <!-- D1112 (Jonathan : « juste une fiche ») : son résumé de combat, comme un véhicule ; un camp ne se combat pas encore. -->
      <ResumeCombat resume={resumeStructure('marche_noir', 1)} tourelles={tourellesStructure('marche_noir').map(nomObjet)} />
    </div>
  </section>

  <section class="bloc attente">
    <h3>{t.batiments}</h3>
    <p class="note">{t.batiments_attente}</p>
  </section>

  <section class="bloc">
    <h3>{t.camps}</h3>
    {#if camps !== null && camps.length === 0}
      <p class="note">{t.aucun}</p>
    {/if}
    {#each camps ?? [] as c (c.id)}
      {@const installe = c.debut <= instant}
      <article>
        <b>{installe ? t.installe : remplir(t.a_venir, { temps: duree(c.debut - instant) })}</b>
        <span>{coordonnees(c.point, 1)}</span>
        <span>{remplir(t.distance, { km: km(c) })}</span>
        <span>{installe ? remplir(t.part, { temps: duree(c.fin - instant) }) : remplir(t.duree, { temps: duree(c.fin - c.debut) })}</span>
        <span class:vert={connu(c)}>{denonce(c) ? t.denonce : connu(c) ? t.connu : t.inconnu}</span>
      </article>
    {/each}
  </section>

  <section class="bloc">
    <h3>{t.articles}</h3>
    <ul class="articles">
      {#each mn.article as a (a.objet)}
        <li><span>{nomObjet(a.objet)}{#if a.prohibe}<em>{t.prohibe}</em>{/if}</span><b>{nombre(a.prix_tx)} TX</b></li>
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
  .attente {
    border-style: dashed;
  }
  article {
    display: grid;
    grid-template-columns: 140px 110px 150px 1fr 130px;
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
