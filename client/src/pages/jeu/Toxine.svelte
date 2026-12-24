<script lang="ts">
  // D1588 (Preda, 23/12) : la quête de la toxine, chez Preum's. Une dose à la fois : où la charger, où la verser, ce qui en
  // sortira et ce que vaut la base contre. Le bouton la marque sur la carte ; le reste se fait avec une flotte, et le nid ne
  // se réveille que sous la toxine. Rien n'est payé.
  import { agir, jeu } from '../../lib/base.svelte';
  import { nomPoint } from '../../lib/carte';
  import { hordeEnMots } from '../../lib/combat.svelte';
  import { duree, nombre, points, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
  import { CHEMIN_PLANETE } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { cleToxine, lireToxine, toxine } from '../../lib/toxine.svelte';
  import { titreStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.toxine;
  const annonces: Record<string, { titre: string; texte: string }> = textes.jeu.missions;
  const etapes = jeu.catalogue!.missions.mission.filter((m) => m.toxine && !m.toxine.repete);

  const vague = $derived(vue.etat.vague);
  const enCours = $derived(vague?.toxine ? vague : null);
  const m = $derived(vue.missions.find((x) => x.toxine) ?? null);
  const rang = $derived(etapes.findIndex((e) => e.id === m?.id));
  const faite = (id: string): boolean => vue.etat.missions_faites.includes(id);
  const marquee = $derived(m !== null && vue.etat.mission === m.id);
  const aBord = $derived(m !== null && vue.etat.flottes.some((f) => f.mission === m.id));
  const a = $derived(toxine.vue?.apercu ?? null);
  const attente = $derived(
    toxine.vue?.empeche === 'repos' && toxine.vue.libre_le !== undefined ? remplir(t.repos, { temps: duree(Math.max(60, toxine.vue.libre_le - vue.maintenant)) }) : '',
  );

  const cle = $derived(cleToxine(vue));
  $effect(() => {
    void cle;
    void lireToxine();
  });

  function voir(): void {
    ui.ouvrirLieu = 'mission';
    aller(CHEMIN_PLANETE);
  }
  async function marquer(): Promise<void> {
    if (marquee || (m && (await agir({ type: 'suivre_mission', mission: m.id })))) voir();
  }
</script>

{#if m || enCours}
  <section class="front">
    <h2>{t.titre}</h2>
    <p class="aide">{t.aide}</p>
    <ol class="etapes">
      {#each etapes as e, i (e.id)}
        <li class:faite={faite(e.id)} class:ici={i === rang}>
          <span class="n" aria-hidden="true">{#if faite(e.id)}<Icone trace={SIGNES.coche} taille={12} />{:else}{i + 1}{/if}</span>
          {annonces[e.id].titre}
        </li>
      {/each}
    </ol>
    <article>
      {#if enCours}
        <div>
          <h3>{annonces[enCours.toxine!.mission].titre}</h3>
          <p class="texte" role="status">{remplir(t.en_cours, { temps: duree(enCours.arrivee - vue.maintenant) })}</p>
        </div>
        <dl>
          <div><dt>{t.horde}</dt><dd>{hordeEnMots(enCours.ruche, enCours.unites)}</dd></div>
          {#if enCours.toxine!.bastion !== undefined}<div><dt>{t.soulage}</dt><dd>{titreStructure(`bastion:${enCours.toxine!.bastion}`, jeu.planete)}</dd></div>{/if}
        </dl>
      {:else if m}
        <div>
          <h3>{annonces[m.id].titre}</h3>
          <p class="texte">{annonces[m.id].texte}</p>
        </div>
        <dl>
          <div><dt>{t.charger}</dt><dd>{aBord ? t.a_bord : remplir(t.charger_valeur, { lieu: nomPoint(m.retrait), kg: nombre(m.poids_kg) })}</dd></div>
          <div><dt>{t.verser}</dt><dd>{a ? remplir(t.nid, { lieu: nomPoint(m.livraison), n: a.niveau }) : nomPoint(m.livraison)}</dd></div>
          {#if a}
            {#if a.bastion}<div><dt>{t.soulage}</dt><dd>{remplir(t.soulage_valeur, { nom: titreStructure(`bastion:${a.bastion[0]}`, jeu.planete), pct: nombre(a.bastion[1]) })}</dd></div>{/if}
            <div><dt>{t.horde}</dt><dd>{hordeEnMots(a.ruche, a.unites)}</dd></div>
            <div><dt>{t.arrivee}</dt><dd>{remplir(a.aerienne ? t.airs : t.sol, { temps: duree(a.delai_s) })}</dd></div>
            <div><dt>{t.chances}</dt><dd class:faible={a.chances.repoussee_pct < 50}>{remplir(t.chances_valeur, { pct: nombre(a.chances.repoussee_pct) })}</dd></div>
            <div><dt>{t.degats}</dt><dd>{a.chances.degats_pct >= 0.5 ? remplir(t.degats_valeur, { pct: points(a.chances.degats_pct) }) : a.chances.repoussee_pct < 99 && vue.etat.bouclier ? t.degats_bouclier : t.degats_nuls}</dd></div>
          {/if}
        </dl>
        {#if attente}<p class="empeche" role="status">{attente}</p>{/if}
        <button disabled={jeu.occupe} onclick={() => void marquer()}>{marquee ? textes.jeu.annonces.carte : textes.jeu.annonces.marquer}</button>
      {/if}
    </article>
  </section>
  <h2>{t.missions}</h2>
{/if}

<style>
  h2 {
    margin: 0;
    font: 600 22px/1.1 var(--titre);
    color: #f2f6fc;
  }
  .front {
    --clair: #b48cff;
    display: grid;
    gap: 10px;
    margin-bottom: 8px;
  }
  .aide,
  .empeche {
    margin: 0;
    max-width: 80ch;
    font-size: 14px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .empeche {
    color: #ffc46b;
  }
  .etapes {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 18px;
    margin: 0;
    padding: 0;
    list-style: none;
    font: 600 13px/1.2 var(--corps);
    color: #8ea6c6;
  }
  .etapes li {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .etapes .n {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border: 1px solid currentColor;
    border-radius: 50%;
    font-size: 12px;
  }
  .etapes .ici {
    color: #f2f6fc;
  }
  .etapes .ici .n {
    border-color: var(--clair);
    background: var(--clair);
    color: #150a26;
  }
  .etapes .faite {
    color: #5fe0a0;
  }
  article {
    max-width: 560px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-top: 2px solid var(--clair);
    backdrop-filter: blur(12px);
  }
  h3 {
    margin: 0 0 4px;
    font: 700 15px/1.2 var(--corps);
    color: #f2f6fc;
  }
  .texte {
    margin: 0;
    font: 400 13px/1.4 var(--corps);
    color: #c9d6ea;
  }
  dl {
    display: grid;
    gap: 5px;
    margin: 0;
    font-size: 13px;
  }
  dl div {
    display: grid;
    grid-template-columns: 76px minmax(0, 1fr);
    gap: 8px;
  }
  dt {
    color: #8ea6c6;
  }
  dd {
    margin: 0;
    color: #e8f3ff;
  }
  dd.faible {
    color: #ff8a95;
  }
  button {
    margin-top: auto;
    min-height: 40px;
    padding: 8px 14px;
    border: 1px solid var(--clair);
    background: transparent;
    color: var(--clair);
    font: 700 13px/1.2 var(--corps);
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: color-mix(in srgb, var(--clair) 14%, transparent);
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  @media (max-width: 900px) {
    article {
      max-width: none;
    }
    button {
      min-height: 44px;
    }
  }
</style>
