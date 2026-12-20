<script lang="ts">
  // Le combat sur la page d'une flotte (D603, D604) : arrêtée sur une ruche de l'Essaim, sa horde et
  // « Attaquer la ruche » (le replay s'ouvre aussitôt) ; les véhicules abîmés, à réparer à la base ;
  // le dernier combat de la flotte, à revoir.
  import { agir, jeu } from '../../lib/base.svelte';
  import { combattants as armes, horde, niveauCouvee, nomGenre, ouvrirReplay, quandRepousse, repousse, rucheIci, santeRuche } from '../../lib/combat.svelte';
  import { cheminRapport } from '../../lib/ecrans';
  import { estA } from '../../lib/flottes';
  import Lien from '../../lib/Lien.svelte';
  import { dureeJeuReel, nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, numero }: { vue: VueBase; numero: number } = $props();

  const t = textes.jeu.combat;
  const regles = jeu.catalogue!.flottes.combat;
  const flotte = $derived(vue.etat.flottes[numero]);
  const ruche = $derived(flotte && !flotte.trajet && !flotte.saut ? rucheIci(flotte) : null);
  const enRoute = $derived(flotte?.trajet?.attaque !== undefined && flotte?.trajet?.attaque !== null);
  const reste = $derived(ruche === null ? null : repousse(vue, ruche));
  const combattants = $derived(flotte ? armes(flotte) : 0);
  const degats = $derived(flotte?.vaisseaux.reduce((s, v) => s + v.degats_pct, 0) ?? 0);
  const aLaBase = $derived(flotte ? estA(flotte, vue.base) : false);
  const cout = $derived(Math.ceil(degats * regles.reparation_tx_par_point - 1e-9));
  const dernier = $derived([...(vue.etat.combats ?? [])].reverse().find((c) => !c.defense && c.flotte === numero) ?? null);
  // D810 : une tempête sur la ruche gêne les tirs des deux camps ; on peut attendre qu'elle passe.
  const nomsDangers: Record<string, { nom: string }> = textes.jeu.planete.dangers;
  const orage = $derived.by(() => {
    if (!flotte) return null;
    let pire: { nom: string; pct: number; fin: number } | null = null;
    for (const g of vue.dangers ?? []) {
      const s = jeu.catalogue!.dangers.sorte.find((x) => x.id === g.sorte);
      if (!s || s.tirs_pct <= 0) continue;
      if (Math.hypot(g.point[0] - flotte.position[0], g.point[1] - flotte.position[1]) > s.rayon_u) continue;
      if (!pire || s.tirs_pct > pire.pct) pire = { nom: nomsDangers[s.id]?.nom ?? s.id, pct: s.tirs_pct, fin: g.fin };
    }
    return pire;
  });

  async function attaquer(): Promise<void> {
    if (ruche === null) return;
    if (await agir({ type: 'attaquer', flotte: numero, ruche })) {
      const c = jeu.vue?.etat.combats?.at(-1);
      if (c) ouvrirReplay(jeu.vue!, c);
    }
  }
</script>

{#if flotte && (ruche !== null || degats > 0 || dernier || enRoute)}
  <section class="attaque">
    <h3>{t.titre}</h3>
    {#if enRoute}<p class="note">{t.en_route}</p>{/if}
    {#if ruche !== null}
      {#if reste !== null}
        <p class="note">{remplir(t.detruite_ici, { duree: quandRepousse(reste) })}</p>
      {:else}
        <p>
          <b>{remplir(t.ruche_niveau, { n: niveauCouvee(ruche) })}</b> ·
          {horde(ruche)
            .map(([g, n]) => (g === 'ruche' ? nomGenre(g, 1) : `${n} ${nomGenre(g, n)}`))
            .join(' · ')}
        </p>
        {#if santeRuche(ruche) < 1}
          <p class="note">{remplir(t.entamee, { pct: Math.round(santeRuche(ruche) * 100) })}</p>
        {/if}
        {#if orage}
          <p class="note manque">
            {remplir(t.orage, { danger: orage.nom, pct: nombre(orage.pct), duree: dureeJeuReel(Math.max(0, orage.fin - vue.maintenant)) })}
          </p>
        {/if}
        {#if combattants === 0}
          <p class="note manque">{t.sans_arme}</p>
        {:else}
          <p class="note">{remplir(t.combattants, { n: combattants })}</p>
        {/if}
        <div class="boutons">
          <button class="btn plein rouge" disabled={jeu.occupe || combattants === 0} onclick={() => void attaquer()}>
            {t.attaquer}
          </button>
        </div>
      {/if}
    {/if}
    {#if degats > 0}
      <p class="note manque">{remplir(t.abimes, { points: nombre(degats) })}</p>
      {#if aLaBase}
        <div class="boutons">
          <button
            class="btn ghost"
            disabled={jeu.occupe || vue.etat.tx < cout}
            onclick={() => void agir({ type: 'reparer_vehicules', flotte: numero }, t.repares)}
          >
            {remplir(t.reparer, { tx: nombre(cout) })}
          </button>
        </div>
      {:else}
        <p class="note">{t.reparer_base}</p>
      {/if}
    {/if}
    {#if dernier}
      <div class="boutons">
        <button class="btn sm ghost" onclick={() => ouvrirReplay(vue, dernier)}>{t.revoir}</button>
        <Lien vers={cheminRapport(dernier.instant)} classe="btn sm ghost">{t.rapport}</Lien>
      </div>
    {/if}
  </section>
{/if}

<style>
  .attaque {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 14px;
    border: 1px solid rgba(255, 82, 99, 0.3);
    background: rgba(4, 10, 22, 0.8);
  }
  h3 {
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  p {
    font-size: 14px;
    color: #c9dbef;
  }
  p b {
    color: #ff8a95;
  }
  .note {
    font-size: 13px;
    color: #8fb0d3;
  }
  .manque {
    color: #ffb547;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .rouge {
    background: #c42a3a;
    border-color: #ff5263;
  }
</style>
