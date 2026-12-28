<script lang="ts">
  import { activerChronos, cause as causeImage, pris as causesPrises, suivre as suivreImagesLentes } from '../../lib/diagnostic-carte';
  import { session } from '../../lib/etat.svelte';
  import { remplir } from '../../lib/format';
  import type { Terrain } from '../../lib/planete/terrain.svelte';
  import type { Choix } from '../../lib/qualite-carte';
  import textes from '../../textes/fr.json';

  let { terrain }: { terrain: Terrain } = $props();
  const t = textes.jeu.planete;
  const QUALITES: Choix[] = ['auto', 'haute', 'moyenne', 'basse', '2d'];

  // D1311 (plan WebGL, lot W0) : le compteur d'images, pour mesurer sur son propre écran. [F3] l'ouvre et le ferme ; réservé
  // au développement et au compte admin (COMPTES_ADMIN, ignoré en production). Il permet aussi d'imposer une qualité.
  const compteurPermis = $derived(import.meta.env.DEV || session.moi?.admin === true);
  let compteur = $state(false);
  let mesure = $state({ ips: 0, pire: 0, memoire: 0, cause: '', detail: '', envois: '', anime: '' });
  $effect(() => {
    const touche = (e: KeyboardEvent) => {
      if (e.key !== 'F3' || !compteurPermis) return;
      e.preventDefault();
      compteur = !compteur;
    };
    window.addEventListener('keydown', touche);
    return () => window.removeEventListener('keydown', touche);
  });
  $effect(() => {
    if (!compteur) return;
    let image = 0;
    let avant = 0;
    let dernier = performance.now();
    const ecarts: { t: number; d: number }[] = [];
    // D1312 : la cause de la pire image (script, rendu, style, ou hors du fil du jeu).
    const arreterSuivi = suivreImagesLentes();
    activerChronos(true);
    const pas = (t: number) => {
      if (avant > 0) ecarts.push({ t, d: t - avant });
      avant = t;
      while (ecarts.length > 0 && ecarts[0].t < t - 5000) ecarts.shift();
      if (t - dernier >= 250) {
        dernier = t;
        const seconde = ecarts.filter((x) => x.t >= t - 1000);
        const pire = ecarts.reduce((a, x) => (x.d > a.d ? x : a), { t: 0, d: 0 });
        const c = causeImage(pire.t, pire.d);
        mesure = {
          ips: seconde.length,
          pire: Math.round(pire.d),
          memoire: terrain.moteur?.memoireMo ?? 0,
          cause:
            pire.d < 50
              ? ''
              : !causesPrises
                ? textes.jeu.planete.compteur_cause_inconnue
                : c === null || c.horsFil
                  ? textes.jeu.planete.compteur_cause_hors
                  : remplir(textes.jeu.planete.compteur_cause, { script: c.script, rendu: c.rendu, style: c.style, ou: c.ou ? ` (${c.ou})` : '' }),
          detail:
            c !== null && c.detail.length > 0 && pire.d >= 50
              ? remplir(textes.jeu.planete.compteur_detail, {
                  parts: c.detail
                    .slice(0, 4)
                    .map(([n, ms, k]) => (k > 1 ? `${n} ${ms} ms (${k} fois)` : `${n} ${ms} ms`))
                    .join(', '),
                })
              : '',
          anime: terrain.moteur && terrain.moteur.coutMs > 0 ? remplir(textes.jeu.planete.compteur_anime, { ms: terrain.moteur.coutMs.toFixed(2).replace('.', ','), p: terrain.moteur.palier > 0 ? remplir(textes.jeu.planete.compteur_palier, { n: terrain.moteur.palier }) : '' }) : '',
          envois: terrain.moteur ? remplir(textes.jeu.planete.compteur_envois, { m: terrain.moteur.envoisEnMouvement, a: terrain.moteur.envoisDAvance }) : '',
        };
      }
      image = requestAnimationFrame(pas);
    };
    image = requestAnimationFrame(pas);
    return () => {
      cancelAnimationFrame(image);
      arreterSuivi();
      activerChronos(false);
    };
  });
</script>

{#if compteur}
  <div class="compteur" role="status">
    <b>{t.compteur_titre}</b>
    <span>{remplir(t.compteur_ips, { n: mesure.ips })}</span>
    <span>{remplir(t.compteur_pire, { n: mesure.pire })}</span>
    {#if mesure.cause}<span>{mesure.cause}</span>{/if}
    {#if mesure.detail}<span>{mesure.detail}</span>{/if}
    {#if mesure.envois}<span>{mesure.envois}</span>{/if}
    {#if mesure.anime}<span>{mesure.anime}</span>{/if}
    <span>{terrain.actif ? remplir(t.compteur_webgl, { q: t.qualites[terrain.qualite], n: mesure.memoire }) : t.compteur_2d}</span>
    <label>
      {t.compteur_qualite}
      <select value={terrain.choix} onchange={(e) => terrain.imposer((e.currentTarget as HTMLSelectElement).value as Choix)}>
        {#each QUALITES as q (q)}
          <option value={q}>{q === 'auto' ? remplir(t.qualite_auto, { q: t.qualites[terrain.qualite] }) : t.qualites[q]}</option>
        {/each}
      </select>
    </label>
  </div>
{/if}

<style>
  .compteur {
    position: absolute;
    left: 12px;
    bottom: 64px;
    z-index: 6;
    display: grid;
    gap: 3px;
    padding: 8px 10px;
    font: 12px/1.35 'Share Tech Mono', monospace;
    color: #cfe8ff;
    background: rgba(4, 10, 22, 0.9);
    border: 1px solid rgba(120, 190, 255, 0.25);
    border-radius: 4px;
  }
  .compteur select {
    margin-left: 6px;
    font: inherit;
    color: inherit;
    background: #08142a;
    border: 1px solid rgba(120, 190, 255, 0.3);
  }
</style>
