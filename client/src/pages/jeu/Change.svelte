<script lang="ts">
  // Le bureau de change (D987 ; Jonathan, R10 : « la monnaie fixe de référence est le Px, les monnaies de chaque
  // planète fluctuent ») : à la Capitale, ou dans la Bourse d'un Trader, moins cher. Les TX du colon sont ceux de sa
  // planète ; il peut tenir à part des TX d'autres planètes et des Px.
  import { untrack } from 'svelte';
  import { agir, jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue, bourse = false }: { vue: VueBase; bourse?: boolean } = $props();

  const t = textes.jeu.change;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const c = $derived(vue.change);
  const frais = $derived(bourse ? (c.frais_bourse_pct ?? c.frais_pct) : c.frais_pct);

  /** Le nom d'une monnaie : « TX » pour celle du colon, « TX d’Aliare » pour une autre, « Px ». */
  function nomMonnaie(m: string): string {
    if (m === 'px') return t.px;
    if (m === vue.etat.planete) return t.tx;
    const nom = planetes[m] ?? m;
    return remplir(/^[aeiouyéèh]/i.test(nom) ? t.tx_d : t.tx_de, { planete: nom });
  }
  function solde(m: string): number {
    return m === vue.etat.planete ? vue.etat.tx : (vue.etat.devises[m] ?? 0);
  }
  // Les taux bougent de quelques millièmes : quatre décimales, et deux pour l'écart du jour.
  const quatre = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 4, maximumFractionDigits: 4 });
  const deux = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2, signDisplay: 'always' });
  const signe = (pct: number) => `${deux.format(pct)} %`;

  let de = $state(untrack(() => vue.etat.planete));
  let vers = $state('px');
  const source = $derived(c.monnaies.includes(de) ? de : c.monnaies[0]);
  const cible = $derived(c.monnaies.includes(vers) && vers !== source ? vers : (c.monnaies.find((m) => m !== source) ?? 'px'));
  let montant = $state(1000);
  const somme = $derived(Math.max(0, Math.floor(montant || 0)));
  const recu = $derived(Math.floor(((somme * (c.taux[source] ?? 1)) / (c.taux[cible] ?? 1)) * (1 - frais / 100) + 1e-9));
</script>

<Panneau titre={bourse ? t.titre_bourse : t.titre} badge={remplir(t.frais, { pct: nombre(frais, 1) })} droite={t.aide}>
  <table>
    <thead><tr><th>{t.monnaie}</th><th>{t.vaut}</th><th>{t.jour}</th><th>{t.tu_as}</th></tr></thead>
    <tbody>
      {#each c.monnaies as m (m)}
        {@const v = c.variations[m] ?? 0}
        <tr>
          <td><b>{nomMonnaie(m)}</b></td>
          <td class="nb">{m === 'px' ? t.fixe : `${quatre.format(c.taux[m] ?? 1)} Px`}</td>
          <td class="nb" class:hausse={v > 0} class:baisse={v < 0}>{m === 'px' ? '—' : signe(v)}</td>
          <td class="nb">{nombre(solde(m))}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <div class="ordre">
    <label>
      {t.donner}
      <input type="number" min="1" step="100" bind:value={montant} />
      <select bind:value={de} aria-label={t.de}>
        {#each c.monnaies as m (m)}<option value={m} selected={m === source}>{nomMonnaie(m)}</option>{/each}
      </select>
    </label>
    <span class="fleche">→</span>
    <label>
      <b class="nb">{nombre(Math.max(0, recu))}</b>
      <select bind:value={vers} aria-label={t.vers}>
        {#each c.monnaies.filter((m) => m !== source) as m (m)}<option value={m} selected={m === cible}>{nomMonnaie(m)}</option>{/each}
      </select>
    </label>
    <button
      class="btn plein"
      disabled={jeu.occupe || somme <= 0 || recu <= 0 || solde(source) < somme}
      onclick={() => void agir({ type: 'changer', de: source, vers: cible, montant: somme, bourse }, t.change)}
    >
      {t.changer}
    </button>
  </div>
  <p class="note">{t.note}</p>
</Panneau>

<style>
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  th {
    text-align: left;
    font: 600 11px var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    opacity: 0.7;
    padding: 6px 8px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }
  td {
    padding: 6px 8px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }
  .nb {
    font-family: var(--mono);
    white-space: nowrap;
  }
  .hausse {
    color: #5be49b;
  }
  .baisse {
    color: #ff6b6b;
  }
  .ordre {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: center;
    margin-top: 14px;
    font-size: 13px;
  }
  .ordre label {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .fleche {
    font: 18px var(--mono);
    opacity: 0.7;
  }
  input,
  select {
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
  }
  input {
    width: 100px;
  }
  .note {
    margin-top: 10px;
    font-size: 12px;
    opacity: 0.75;
  }
</style>
