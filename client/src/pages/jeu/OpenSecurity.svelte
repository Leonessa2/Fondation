<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Open Security (BIBLE §9.2, D647) : des contrats de défense temporaire. Les gardes tiennent le
  // Périmètre avec les tourelles quand une vague de l'Essaim arrive, jusqu'à la fin du contrat.
  import { pasEncoreRenouvelable } from '../../lib/renouvellement';
  import { agir, jeu, resumeStructure } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { vagueReperee } from '../../lib/combat.svelte';
  import { cleVague, estimerVague } from '../../lib/estimation';
  import { echeance } from './institutions';
  import textes from '../../textes/fr.json';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';
  import VersSellr from './VersSellr.svelte';

  let { vue, ville }: { vue: VueBase; ville: Ville } = $props();
  const tv = textes.jeu.ville_v5;

  const t = textes.jeu.open_security;
  const noms: Record<string, { nom: string; texte: string }> = t.contrats;
  const contrats = jeu.catalogue!.securite.contrat;
  const enPoste = $derived(
    vue.etat.securite && vue.etat.securite.fin > vue.maintenant ? vue.etat.securite : null,
  );
  const vague = $derived(vue.etat.vague);
  // D1432 (Z17) : ce qu'un contrat ajoute à la puissance de la défense : les tourelles du Périmètre, celles qu'on loue
  // et les gardes, en points de puissance du moteur.
  const parGarde = jeu.catalogue!.securite.garde.puissance;
  const tourelles = $derived([
    ...vue.etat.tourelles,
    ...vue.etat.locations.flatMap((l) =>
      l.loue.genre === 'tourelle' && l.fin > vue.maintenant ? Array<string>(l.nombre).fill(l.loue.objet) : [],
    ),
  ]);
  const puissance = $derived(tourelles.length === 0 ? 0 : (resumeStructure('colonie', 1, tourelles, 100)?.puissance ?? 0));
  const avec = (gardes: number) => nombre(Math.round(puissance + Math.max(gardes, enPoste?.gardes ?? 0) * parGarde));
  // D1437 (Z17) : contre la vague annoncée, ce que chaque contrat change aux chances (joué à blanc par le moteur).
  const cle = $derived(vagueReperee(vue) ? cleVague(vue) : '');
  let sans = $state.raw<number | null>(null);
  let chances = $state.raw<Record<string, number>>({});
  $effect(() => {
    sans = null;
    chances = {};
    if (cle === '') return;
    let fini = false;
    void (async () => {
      const nue = await estimerVague(vue);
      if (fini) return;
      sans = nue?.repoussee_pct ?? null;
      for (const c of contrats) {
        const e = await estimerVague(vue, (etat) => {
          const s = etat.securite && etat.securite.fin > vue.maintenant ? etat.securite : null;
          etat.securite = { gardes: Math.max(s?.gardes ?? 0, c.gardes), fin: (s?.fin ?? vue.maintenant) + c.duree_h * 3600 };
        });
        if (fini) return;
        if (e) chances = { ...chances, [c.id]: e.repoussee_pct };
      }
    })();
    return () => (fini = true);
  });
  /** D746 (41) : ce qui manque pour chaque contrat trop cher ; la sortie vers l'acheteur est juste dessous. */
  const manques = $derived(
    contrats
      .filter((c) => c.prix_tx > vue.etat.tx)
      .map((c): [string, number] => [noms[c.id]?.nom ?? c.id, c.prix_tx - vue.etat.tx]),
  );
</script>

<section class="securite">
  <!-- D748 : « Aucun garde en poste » est dans l'encadré de la page ; ici, l'état et la prochaine vague. -->
  {#if enPoste || vague}
    <div class="etat" class:actif={enPoste}>
      {#if enPoste}
        <b>{remplir(t.en_poste, { n: enPoste.gardes })}</b>
        <span>{remplir(t.reste, { temps: echeance(enPoste.fin - vue.maintenant) })}</span>
      {/if}
      {#if vague}
        <span class="vague">{remplir(t.vague, { temps: echeance(Math.max(0, vague.arrivee - vue.maintenant)) })}</span>
      {/if}
    </div>
  {/if}
  <h2>{t.titre}</h2>
  <ul class="contrats">
    {#each contrats as c (c.id)}
      <li>
        <h3>{noms[c.id]?.nom ?? c.id}</h3>
        <p>{noms[c.id]?.texte ?? ''}</p>
        <dl>
          <dt>{t.gardes}</dt>
          <dd>{c.gardes}</dd>
          <dt>{t.duree}</dt>
          <dd>{echeance(c.duree_h * 3600)}</dd>
          <dt>{t.defense}</dt>
          <dd>{avec(0)} → <b class="apres">{avec(c.gardes)}</b></dd>
          {#if sans !== null && chances[c.id] !== undefined}
            <dt>{t.contre_vague}</dt>
            <!-- D1541 : « 100 → 100 % » ne disait pas que le contrat ne sert à rien contre elle. -->
            <dd>{#if nombre(chances[c.id]) === nombre(sans)}{remplir(t.sans_effet, { pct: nombre(sans) })}{:else}{nombre(sans)} → <b class="apres">{nombre(chances[c.id])} %</b>{/if}</dd>
          {/if}
        </dl>
        <!-- D746 : le prix écrit au-dessus du bouton ; « Il te manque » quand le solde ne suffit pas. -->
        <p class="prix"><b>{nombre(c.prix_tx)}</b> {monnaie.sigle}</p>
        <button
          class="cta"
          class:manque={vue.etat.tx < c.prix_tx}
          disabled={jeu.occupe || vue.etat.tx < c.prix_tx || pasEncoreRenouvelable(vue, enPoste?.fin ?? 0) !== null}
          onclick={() =>
            void agir({ type: 'contrat_securite', contrat: c.id }, remplir(t.signe, { nom: noms[c.id]?.nom ?? c.id }))}
        >
          {pasEncoreRenouvelable(vue, enPoste?.fin ?? 0) ??
            (vue.etat.tx < c.prix_tx
              ? remplir(tv.manque, { tx: nombre(c.prix_tx - vue.etat.tx) })
              : remplir(enPoste ? t.prolonger : t.signer, { tx: nombre(c.prix_tx) }))}
        </button>
      </li>
    {/each}
  </ul>
  {#if manques.length > 0}
    <div class="sortie"><VersSellr {vue} {ville} {manques} /></div>
  {/if}
  <p class="note">{t.note}</p>
</section>

<style>
  .securite {
    display: grid;
    gap: 12px;
    padding: 18px;
  }
  .etat {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px 16px;
    padding: 10px 14px;
    background: rgba(6, 13, 26, 0.7);
    border-left: 3px solid #6f88ad;
    color: #c9d8ea;
    font-size: 14px;
  }
  .etat.actif {
    border-left-color: var(--vif);
  }
  .etat b {
    color: #e8f3ff;
    font: 700 16px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.04em;
  }
  .vague {
    color: #ff9a6b;
  }
  h2 {
    margin: 6px 0 0;
    color: var(--vif);
    font: 700 18px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .contrats {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .contrats li {
    display: grid;
    gap: 8px;
    align-content: start;
    padding: 14px;
    background: rgba(6, 13, 26, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.2);
    border-top: 2px solid var(--vif);
  }
  h3 {
    margin: 0;
    color: #e8f3ff;
    font: 700 17px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .contrats p,
  .note {
    margin: 0;
    color: #c9d8ea;
    font-size: 13px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 12px;
    margin: 0;
    font-size: 13px;
  }
  dt {
    color: #8fb0d3;
  }
  dd {
    margin: 0;
    color: #e8f3ff;
  }
  .cta {
    justify-self: start;
    padding: 7px 14px;
    background: var(--vif);
    border: 0;
    color: #04101c;
    font: 700 13px/1 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .cta.manque:disabled {
    opacity: 1;
  }
  .contrats .prix {
    margin-top: 4px;
    color: #a9bfdc;
    font-size: 13px;
  }
  .prix b {
    font: 700 24px/1 var(--b-police, var(--titre));
    color: var(--vif);
  }
  .sortie {
    max-width: 440px;
  }
  .apres {
    color: #7ce0a8;
  }
  @media (max-width: 900px) {
    .securite {
      padding: 14px 12px;
    }
    .contrats {
      grid-template-columns: minmax(0, 1fr);
    }
    .cta {
      justify-self: stretch;
      min-height: 44px;
    }
  }
</style>
