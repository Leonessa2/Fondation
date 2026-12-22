<script lang="ts">
  // D1545 (Preda, 22/12) : les missions de l'Appeau, chez Preum's : les bastions les plus abîmés, et pour chacun le nid à
  // réveiller. Sa horde vient sur la base, et le bastion souffle. Tout ce qu'on risque et ce qu'on gagne est sur la carte
  // de la mission ; le bouton se confirme sur place, comme une attaque.
  import { api } from '../../lib/api';
  import { demander, jeu } from '../../lib/base.svelte';
  import { hordeEnMots } from '../../lib/combat.svelte';
  import { duree, nombre, points, remplir } from '../../lib/format';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { titreStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { MissionAppeau } from '../../types/MissionAppeau';
  import type { MissionsAppeau } from '../../types/MissionsAppeau';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.front_appeau;
  const regles = jeu.catalogue!.front.appeau;
  let lues = $state.raw<MissionsAppeau | null>(null);
  /** Le nid dont le bouton attend sa confirmation. */
  let sur = $state<number | null>(null);

  const vague = $derived(vue.etat.vague);
  const enCours = $derived(vague?.appeau === undefined ? null : vague);
  const nomBastion = (n: number) => titreStructure(`bastion:${n}`);

  // Relues quand une horde part ou arrive, quand la défense change, et toutes les deux minutes.
  const cle = $derived(JSON.stringify([vague?.arrivee, vue.etat.combats.length, vue.etat.tourelles, Math.floor(vue.maintenant / 120)]));
  $effect(() => {
    void cle;
    let fini = false;
    api.missionsAppeau().then(
      (m) => {
        if (!fini) lues = m;
      },
      () => {},
    );
    return () => (fini = true);
  });

  const empeche = $derived(
    lues?.empeche === undefined ? '' : remplir(t.empeche[lues.empeche], { n: jeu.catalogue!.front.appeau.tourelles_min, temps: duree(Math.max(60, (lues.libre_le ?? 0) - vue.maintenant)) }),
  );

  async function reveiller(m: MissionAppeau): Promise<void> {
    if (sur !== m.ruche) {
      sur = m.ruche;
      return;
    }
    sur = null;
    await demander(() => api.reveillerNid({ bastion: m.bastion, ruche: m.ruche }), remplir(t.reveille, { temps: duree(m.arrivee - vue.maintenant) }));
  }
</script>

{#if lues && lues.empeche !== 'pas_encore'}
  <section class="front">
    <h2>{t.titre}</h2>
    <p class="aide">{remplir(t.aide, { h: nombre(regles.repit_h) })}</p>
    {#if enCours}
      <div class="encours" role="status">
        <h3>{t.en_cours} · {nomBastion(enCours.appeau!)}</h3>
        <p>{remplir(t.en_cours_texte, { temps: duree(enCours.arrivee - vue.maintenant) })}</p>
      </div>
    {:else if lues.missions.length === 0}
      <p class="aide">{t.calme}</p>
    {:else}
      {#if empeche}<p class="empeche" role="status">{empeche}</p>{/if}
      <ul>
        {#each lues.missions as m (m.ruche)}
          <li>
            <p class="surtitre"><span>{remplir(t.niveau, { n: m.niveau })}</span><span class:bas={m.etat_pct < 50}>{remplir(t.etat, { pct: nombre(m.etat_pct) })}</span></p>
            <div>
              <h3>{nomBastion(m.bastion)}</h3>
              <p class="texte">{t.textes[m.bastion % t.textes.length]}</p>
            </div>
            <dl>
              <div><dt>{t.horde}</dt><dd>{hordeEnMots(m.ruche, m.unites)}</dd></div>
              <div><dt>{t.trajet}</dt><dd>{remplir(m.aerienne ? t.airs : t.sol, { temps: duree(m.arrivee - vue.maintenant) })}</dd></div>
              <div><dt>{t.chances}</dt><dd class:faible={m.chances.repoussee_pct < 50}>{remplir(t.chances_valeur, { pct: nombre(m.chances.repoussee_pct) })}</dd></div>
              <div><dt>{t.degats}</dt><dd>{m.chances.degats_pct >= 0.5 ? remplir(t.degats_valeur, { pct: points(m.chances.degats_pct) }) : t.degats_nuls}</dd></div>
            </dl>
            <p class="prix">{textes.jeu.annonces.prime} <b>{nombre(m.prime_tx)}</b> {monnaie.sigle} <small>{remplir(t.reputation, { n: regles.reputation })}. {t.moitie}</small></p>
            <button class:sur={sur === m.ruche} disabled={jeu.occupe || empeche !== ''} onclick={() => void reveiller(m)} onblur={() => (sur = null)}>{sur === m.ruche ? t.sur : t.reveiller}</button>
          </li>
        {/each}
      </ul>
    {/if}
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
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li,
  .encours {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-top: 2px solid var(--clair);
    backdrop-filter: blur(12px);
  }
  .encours {
    gap: 4px;
  }
  .surtitre {
    display: flex;
    justify-content: space-between;
    margin: 0;
    font: 600 13px/1 var(--corps);
    color: #a9bfdc;
  }
  .surtitre .bas {
    color: #ff8a95;
  }
  h3 {
    margin: 0 0 4px;
    font: 700 15px/1.2 var(--corps);
    color: #f2f6fc;
  }
  .texte,
  .encours p,
  .prix {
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
  .prix b {
    font: 800 26px/1 'Barlow Condensed', sans-serif;
    color: var(--clair);
  }
  .prix small {
    display: block;
    margin-top: 4px;
    font-size: 12px;
    color: #a9bfdc;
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
  button.sur,
  button.sur:hover:not(:disabled) {
    border-color: #ff5263;
    background: #c42a3a;
    color: #fff;
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  @media (max-width: 900px) {
    ul {
      grid-template-columns: minmax(0, 1fr);
    }
    button {
      min-height: 44px;
    }
  }
</style>
