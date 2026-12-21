<script lang="ts">
  // D917 (Preda : « un réglage pour choisir la quantité voulue qui simule le résultat, avec, comme pour la nappe, un bouton
  // qui s'ouvre dans le panneau pour confirmer ; un délai de changement sera présent ») : la part de l'abonnement eau réservée
  // à une ligne de la Centrale. Le curseur simule ; « Confirmer » envoie ; ensuite, le réglage attend un moment.
  import { agir, apercu, jeu } from '../../lib/base.svelte';
  import { duree, dureeJeuReel, nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Curseur from './Curseur.svelte';

  let { vue, ligne }: { vue: VueBase; ligne: number } = $props();

  const t = textes.jeu.centrale.reglage_abo;
  const regles = jeu.catalogue!.centrale;
  const l = $derived(vue.etat.centrale.lignes[ligne]);
  const capacite = $derived(vue.reseaux.find((r) => r.id === 'eau')?.m3h ?? 0);
  const autres = $derived(vue.etat.centrale.lignes.reduce((s, x, k) => (k === ligne ? s : s + x.abo_eau_m3h), 0));
  const max = $derived(Math.max(0, capacite - autres));
  const attente = $derived(Math.max(0, (l?.abo_eau_fin ?? 0) - vue.maintenant));

  let voulu = $state<number | null>(null);
  $effect(() => {
    void ligne;
    voulu = null;
  });
  const valeur = $derived(voulu ?? l?.abo_eau_m3h ?? 0);

  /** Ce que la ligne recevrait de l'abonnement et ses MW nets avec cette part. */
  function resultat(part: number) {
    const bilan = apercu((etat) => {
      etat.centrale.lignes[ligne].abo_eau_m3h = part;
    });
    const c = bilan?.centrale.lignes[ligne];
    return { eau: c?.eau_reseau_m3h ?? 0, mw: (c?.mw ?? 0) - (c?.pompe_mw ?? 0) };
  }
  const avant = $derived(l ? resultat(l.abo_eau_m3h) : null);
  const apres = $derived(voulu === null ? null : resultat(voulu));
  const change = $derived(voulu !== null && l !== undefined && Math.abs(voulu - l.abo_eau_m3h) > 1e-9);

  function confirmer() {
    if (voulu === null) return;
    const quantite = voulu;
    voulu = null;
    void agir({ type: 'allouer_abonnement', ligne, reseau: 'eau', quantite }, remplir(t.fait, { n: ligne + 1, q: nombre(quantite) }));
  }
</script>

{#if l}
  {#if l.abo_eau_coupe}<p class="note wa">{t.desactive}</p>{/if}
  <div class="curseur">
    <span class="lab">{t.part}</span>
    <Curseur nom={t.part} {valeur} max={Math.max(max, valeur)} disabled={jeu.occupe || attente > 0} onglisse={(n) => (voulu = n)} />
    <span class="valeur"><b>{nombre(valeur)}</b> / {nombre(max)} m³/h</span>
  </div>

  {#if change && avant && apres}
    <div class="valider" role="alertdialog" aria-label={t.part}>
      <dl class="simu">
        <dt>{t.recu}</dt>
        <dd>{nombre(avant.eau, 1)} → <b>{nombre(apres.eau, 1)}</b> m³/h</dd>
        <dt>{t.mw_nets}</dt>
        <dd>{nombre(avant.mw, 1)} → <b>{nombre(apres.mw, 1)}</b> MW</dd>
      </dl>
      <!-- D1432 (K2) : le verrou est dit dans le bouton ; ensuite, le temps restant s'affiche à sa place. -->
      <button class="btn plein bloc" disabled={jeu.occupe} onclick={confirmer}>{remplir(textes.jeu.centrale.verrou_bouton, { temps: duree(regles.delai_abonnement_s) })}</button>
      <button class="btn sm ghost bloc" onclick={() => (voulu = null)}>{t.annuler}</button>
    </div>
  {:else if attente > 0}
    <p class="note wa"><Icone trace={SIGNES.cadenas} taille={12} /> {remplir(t.attente, { temps: dureeJeuReel(attente) })}</p>
  {:else}
    <p class="note">{t.aide}</p>
  {/if}
{/if}

<style>
  .lab {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .curseur {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 10px;
  }
  .valeur {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .valeur b {
    font-weight: 400;
    color: #e8f3ff;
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
