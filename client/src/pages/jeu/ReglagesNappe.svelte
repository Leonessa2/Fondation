<script lang="ts">
  // D917 (Preda : « le choix de la nappe phréatique doit être fait depuis un bouton Réglages qui s'ouvre dans un panneau,
  // et un délai avant de pouvoir en changer ») : la nappe où aspirent les pompes d'une ligne de la Centrale. On vise, on voit
  // ce que la ligne donnerait, on confirme ; ensuite, le réglage attend un moment.
  import { agir, apercu, jeu, lot } from '../../lib/base.svelte';
  import { duree, dureeJeuReel, nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ligne }: { vue: VueBase; ligne: number } = $props();

  const t = textes.jeu.centrale.reglage_nappe;
  const noms: Record<string, string> = textes.jeu.centrale.abos.nappes;
  const regles = jeu.catalogue!.centrale;
  const l = $derived(vue.etat.centrale.lignes[ligne]);
  /** D988 : une nappe profonde reste fermée tant que sa recherche n'est pas finie (Centrale, encadré Recherches). */
  const fermee = (r: string | null | undefined) => !!r && !vue.etat.recherches.includes(r);
  const attente = $derived(Math.max(0, (l?.nappe_fin ?? 0) - vue.maintenant));

  let visee = $state<number | null>(null);
  $effect(() => {
    void ligne;
    visee = null;
  });

  /** Ce que la ligne donnerait avec cette nappe : l'eau des pompes et les MW nets. */
  function resultat(nappe: number) {
    const bilan = apercu((etat) => {
      etat.centrale.lignes[ligne].nappe = nappe;
    });
    const c = bilan?.centrale.lignes[ligne];
    return { eau: c?.eau_pompes_m3h ?? 0, mw: (c?.mw ?? 0) - (c?.pompe_mw ?? 0) };
  }
  const avant = $derived(l ? resultat(l.nappe) : null);
  const apres = $derived(visee === null ? null : resultat(visee));

  /** Les lignes qui peuvent passer sur la nappe visée : pas déjà dessus, pas verrouillées. */
  const ensemble = $derived(
    vue.etat.centrale.lignes.flatMap((x, i) => (visee !== null && x.nappe !== visee && x.nappe_fin <= vue.maintenant ? [i] : [])),
  );
  function confirmer(lignes: number[]) {
    if (visee === null) return;
    const nappe = visee;
    const nom = noms[regles.nappe[nappe].id];
    visee = null;
    void agir(
      lot(lignes.map((i) => ({ type: 'choisir_nappe', ligne: i, nappe }))),
      lignes.length === 1 ? remplir(t.fait, { n: ligne + 1, nom }) : textes.jeu.centrale.marche.toutes_fait,
    );
  }
</script>

{#if l}
  <p class="lab">{t.choisir}</p>
  <ul class="choix">
    {#each regles.nappe as n, k (n.id)}
      {@const prise = l.nappe === k}
      <li>
        <button
          class="nappe"
          class:prise
          class:visee={visee === k}
          aria-pressed={prise}
          disabled={jeu.occupe || prise || fermee(n.recherche) || attente > 0}
          onclick={() => (visee = visee === k ? null : k)}
        >
          <span class="texte">
            <b>{noms[n.id] ?? n.id}</b>
            <span>{remplir(t.debit, { n: nombre(n.debit_m3h) })}{fermee(n.recherche) ? ` · ${t.recherche}` : ''}</span>
          </span>
          {#if prise}<span class="etat">{t.en_cours}</span>{/if}
        </button>
      </li>
    {/each}
  </ul>

  {#if visee !== null && avant && apres}
    <div class="valider" role="alertdialog" aria-label={t.choisir}>
      <p><b>{remplir(t.changer_vers, { n: ligne + 1, nom: noms[regles.nappe[visee].id] })}</b></p>
      <dl class="simu">
        <dt>{t.eau_pompes}</dt>
        <dd>{nombre(avant.eau, 1)} → <b>{nombre(apres.eau, 1)}</b> m³/h</dd>
        <dt>{t.mw_nets}</dt>
        <dd>{nombre(avant.mw, 1)} → <b>{nombre(apres.mw, 1)}</b> MW</dd>
      </dl>
      <!-- D1432 (K2, K5) : le verrou est dit dans le bouton ; le même choix peut valoir pour toutes les lignes libres. -->
      <button class="btn plein bloc" disabled={jeu.occupe} onclick={() => confirmer([ligne])}>{remplir(textes.jeu.centrale.verrou_bouton, { temps: duree(regles.delai_nappe_s) })}</button>
      {#if ensemble.length > 1}
        <button class="btn sm ghost bloc" disabled={jeu.occupe} onclick={() => confirmer(ensemble)}>{remplir(textes.jeu.centrale.marche.n_lignes, { n: ensemble.length })}</button>
      {/if}
      <button class="btn sm ghost bloc" onclick={() => (visee = null)}>{t.annuler}</button>
    </div>
  {:else if attente > 0}
    <p class="note wa"><Icone trace={SIGNES.cadenas} taille={12} /> {remplir(t.attente, { temps: dureeJeuReel(attente) })}</p>
  {/if}
{/if}

<style>
  .lab {
    margin: 0 0 8px;
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .choix {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0 0 10px;
    padding: 0;
    list-style: none;
  }
  .nappe {
    position: relative;
    width: 100%;
    padding: 8px 10px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.7);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .texte {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12px;
    color: #9fb6cf;
  }
  .texte b {
    font: 600 14px var(--corps);
    color: #e8f3ff;
  }
  .nappe:hover:not(:disabled),
  .nappe.visee {
    border-color: #43d1ff;
  }
  .nappe.prise {
    border-color: #3fd6c6;
    cursor: default;
  }
  .nappe:disabled:not(.prise) {
    opacity: 0.55;
    cursor: not-allowed;
  }
  .etat {
    position: absolute;
    top: 8px;
    right: 10px;
    font: 600 10px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #3fd6c6;
  }
  .valider {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border: 1px solid rgba(67, 209, 255, 0.4);
    background: rgba(67, 209, 255, 0.06);
    font-size: 12.5px;
    color: #c9dbef;
  }
  .valider p {
    margin: 0;
  }
  .simu {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 10px;
    margin: 0;
  }
  .simu dt {
    color: #8fb0d3;
  }
  .simu dd {
    margin: 0;
    font-family: var(--mono);
    text-align: right;
  }
  .simu b {
    color: #43d1ff;
    font-weight: 400;
  }
</style>
