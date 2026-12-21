<script lang="ts">
  // D943 (Preda, Q-K145 : « il doit être posé dans une ligne de l'Excavation, il utilise 2 CPU, il vide quand le stockage
  // de l'Excavation atteint 85 % » ; Q-K139 : « le module de ravitaillement est par ligne, on peut lui donner un seuil ou
  // une quantité définie, il utilise 2 CPU ») : la fiche du module d'une ligne, dans le visiophone. Poser depuis l'Entrepôt,
  // régler (ravitaillement), ranger dans l'Entrepôt (D575 : rien ne se retire depuis sa case).
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Curseur from './Curseur.svelte';

  let { vue, batiment, ligne }: { vue: VueBase; batiment: 'foreuse' | 'centrale'; ligne: number } = $props();

  const t = textes.jeu.modules_ligne;
  const r = jeu.catalogue!.production.modules_ligne;
  const objet = $derived(batiment === 'foreuse' ? r.vidage : r.ravitaillement);
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const reglage = $derived(batiment === 'centrale' ? (vue.etat.centrale.lignes[ligne]?.ravitaillement ?? null) : null);
  const pose = $derived(batiment === 'foreuse' ? (vue.etat.foreuse.vidages ?? []).includes(ligne) : reglage !== null);
  const enStock = $derived(Math.floor((vue.etat.entrepot[objet] ?? 0) + 1e-9));
  const cpuLibres = $derived(Math.max(0, vue.bilan.cpu_total - vue.bilan.cpu_utilise + vue.bilan.robots_actifs));
  const aide = $derived(
    batiment === 'foreuse'
      ? remplir(t.aide_vidage, { pct: nombre(r.vidage_pct), cpu: r.cpu })
      : remplir(t.aide_ravitaillement, { cpu: r.cpu }),
  );
  /** Le combustible que ravitaille la ligne : le premier de son ordre que l'Entrepôt a. */
  const combustible = $derived.by(() => {
    const l = vue.etat.centrale.lignes[ligne];
    const ordre = l?.priorites ?? vue.etat.centrale.priorites;
    return ordre.find((c) => (vue.etat.entrepot[c] ?? 0) > 1e-9) ?? null;
  });

  // Le réglage en cours d'édition (ravitaillement).
  let seuil = $state<number | null>(null);
  let fixe = $state<boolean | null>(null);
  let quantite = $state<number | null>(null);
  $effect(() => {
    void ligne;
    seuil = null;
    fixe = null;
    quantite = null;
  });
  const vSeuil = $derived(seuil ?? reglage?.seuil_pct ?? r.seuil_pct);
  const vFixe = $derived(fixe ?? reglage?.quantite_kg != null);
  const vQuantite = $derived(quantite ?? reglage?.quantite_kg ?? 200);
  const change = $derived(seuil !== null || fixe !== null || quantite !== null);

  function poser() {
    void agir({ type: 'poser_module_ligne', batiment, ligne }, remplir(t.pose_fait, { n: ligne + 1 }));
  }
  function ranger() {
    void agir({ type: 'retirer_module_ligne', batiment, ligne }, remplir(t.retire_fait, { n: ligne + 1 }));
  }
  function valider() {
    const action = { type: 'regler_ravitaillement' as const, ligne, seuil_pct: vSeuil, quantite_kg: vFixe ? vQuantite : undefined };
    seuil = null;
    fixe = null;
    quantite = null;
    void agir(action, remplir(t.regle_fait, { n: ligne + 1 }));
  }
</script>

<div class="zone">
  <p class="note">{aide}</p>
  <p class="note">{t.origine}</p>
</div>

{#if !pose}
  <div class="zone actions">
    <button class="btn plein bloc" disabled={jeu.occupe || !libre || enStock < 1 || cpuLibres < r.cpu} onclick={poser}>
      {remplir(t.poser, { n: enStock })}
    </button>
    {#if enStock < 1}
      <p class="note wa">{t.aucun_stock}</p>
    {:else if cpuLibres < r.cpu}
      <p class="note wa">{remplir(t.cpu_manque, { cpu: r.cpu, libres: cpuLibres })}</p>
    {/if}
  </div>
{:else}
  {#if batiment === 'centrale' && reglage}
    <div class="zone">
      <p class="note">{combustible ? remplir(t.combustible, { nom: nomObjet(combustible) }) : t.aucun_combustible}</p>
      <div class="curseur">
        <span class="lab">{remplir(t.seuil, { pct: nombre(vSeuil) })}</span>
        <Curseur nom={remplir(t.seuil, { pct: nombre(vSeuil) })} valeur={vSeuil} max={95} pas={5} disabled={jeu.occupe} onglisse={(n) => (seuil = n)} />
      </div>
      <p class="lab">{t.quantite}</p>
      <div class="choix" role="group" aria-label={t.quantite}>
        <button class:pris={!vFixe} aria-pressed={!vFixe} disabled={jeu.occupe} onclick={() => (fixe = false)}>{t.plein}</button>
        <button class:pris={vFixe} aria-pressed={vFixe} disabled={jeu.occupe} onclick={() => (fixe = true)}>{t.fixe}</button>
      </div>
      {#if vFixe}
        <input
          class="kg"
          type="number"
          min="10"
          step="10"
          value={vQuantite}
          disabled={jeu.occupe}
          oninput={(ev) => (quantite = Math.max(10, Number(ev.currentTarget.value) || 10))}
        />
      {/if}
      {#if change}
        <button class="btn plein bloc" disabled={jeu.occupe} onclick={valider}>{t.valider}</button>
      {/if}
    </div>
  {/if}
  <div class="zone actions">
    <button class="btn bloc" disabled={jeu.occupe} onclick={ranger}>{t.ranger}</button>
  </div>
{/if}

<style>
  .zone {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-bottom: 10px;
  }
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
  }
  .choix {
    display: flex;
    gap: 6px;
  }
  .choix button {
    flex: 1;
    padding: 6px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.75);
    color: #a9bfd8;
    font: 12px var(--mono);
    cursor: pointer;
  }
  .choix button.pris {
    border-color: #43d1ff;
    color: #e8f3ff;
  }
  .kg {
    width: 100%;
    padding: 6px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.75);
    color: #e8f3ff;
    font: 13px var(--mono);
  }
  :global(.fd.etroit) .choix button {
    min-height: 44px;
  }
  :global(.fd.etroit) .kg {
    min-height: 44px;
    font-size: 16px;
  }
</style>
