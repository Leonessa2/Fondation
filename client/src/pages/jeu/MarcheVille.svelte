<script lang="ts">
  // Les prix du jour d'une Métropole, sur sa fiche de la carte (D585), à côté de ceux de la Métropole
  // favorite du joueur : ce que le Sellr de la ville donne du minerai exotique (celui de sa planète, la
  // téidite pour Teide, et le sien ailleurs, D283, D684), puis ce que coûtent les combustibles du début (BIBLE §8.7). Calculés par
  // le moteur à l'heure du jeu ; l'écart est vert quand il joue pour le joueur.
  import { jeu, marcheVille, nomObjet } from '../../lib/base.svelte';
  import { nombre, remplir, tauxFixe } from '../../lib/format';
  import { nomVille } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { PrixMarche } from '../../types/PrixMarche';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ville }: { vue: VueBase; ville: string } = $props();

  const t = textes.jeu.planete.marche;
  /** Les combustibles qu'on va chercher soi-même au début (BIBLE §8.7). */
  const COMBUSTIBLES = ['charbon', 'carburant'];
  const planetes = jeu.catalogue!.metropole.planete;
  const chezSoi = planetes.find((p) => p.id === jeu.planete) ?? planetes[0];

  type Sens = 'achat' | 'rachat';
  type Ligne = { objet: string; sens: Sens; ici: number; chez: number | null };

  const ici = $derived(planetes.find((p) => p.villes.includes(ville)) ?? chezSoi);
  const favorite = $derived(vue.etat.metropole);
  const compare = $derived(favorite !== ville);

  const lignes = $derived.by((): Ligne[] => {
    void vue.maintenant; // les cours glissent avec l'heure du jeu
    const la = marcheVille(ville);
    const chez = compare ? marcheVille(favorite) : [];
    const prix = (liste: PrixMarche[], objet: string, sens: Sens) => liste.find((p) => p.objet === objet)?.[sens] ?? null;
    const exotiques = ici.id === chezSoi.id ? [chezSoi.exotique] : [chezSoi.exotique, ici.exotique];
    const voulues: [string, Sens][] = [
      ...exotiques.map((o): [string, Sens] => [o, 'rachat']),
      ...COMBUSTIBLES.map((o): [string, Sens] => [o, 'achat']),
    ];
    return voulues.flatMap(([objet, sens]) => {
      const p = prix(la, objet, sens);
      return p === null ? [] : [{ objet, sens, ici: p, chez: compare ? prix(chez, objet, sens) : null }];
    });
  });

  /** L'écart d'ici à la favorite, en % (rien sous 1 %). */
  function ecart(l: Ligne): number | null {
    if (l.chez === null || l.chez <= 0) return null;
    const e = (l.ici / l.chez - 1) * 100;
    return Math.abs(e) < 1 ? null : e;
  }
  /** Rachat plus cher ou achat moins cher : l'écart joue pour le joueur. */
  function favorable(l: Ligne, e: number): boolean {
    return l.sens === 'rachat' ? e > 0 : e < 0;
  }
</script>

<div class="marche">
  <p class="titre">{t.titre} <span>{t.unite}</span></p>
  <table>
    <thead>
      <tr>
        <th></th>
        <th scope="col">{t.ici}</th>
        {#if compare}<th scope="col">{nomVille(favorite)}</th>{/if}
      </tr>
    </thead>
    <tbody>
      {#each lignes as l (l.objet + l.sens)}
        {@const e = ecart(l)}
        <tr>
          <th scope="row">{nomObjet(l.objet)} <small>{l.sens === 'rachat' ? t.rachat : t.achat}</small></th>
          <td>
            {tauxFixe(l.ici)}
            {#if e !== null}
              {@const bon = favorable(l, e)}
              <span
                class="ecart"
                class:bon
                title={remplir(bon ? t.favorable : t.defavorable, { ville: nomVille(favorite) })}
              >
                {e > 0 ? '+' : '−'}{nombre(Math.abs(e))} %
              </span>
            {/if}
          </td>
          {#if compare}<td class="chez">{l.chez === null ? '—' : tauxFixe(l.chez)}</td>{/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .marche {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .titre {
    display: flex;
    justify-content: space-between;
    color: #9fdcff;
    font: 600 11px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .titre span {
    color: #7d95b8;
    letter-spacing: 0;
    text-transform: none;
    font: 400 11px var(--corps);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }
  th,
  td {
    padding: 4px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    text-align: right;
    font-weight: 400;
    white-space: nowrap;
  }
  thead th {
    color: #7d95b8;
    font-size: 11px;
  }
  tbody th {
    text-align: left;
    color: #e8f3ff;
  }
  small {
    color: #7d95b8;
    font-size: 11px;
  }
  td {
    padding-left: 8px;
    font-family: var(--mono);
    color: #e8f3ff;
  }
  td.chez {
    color: #8fb0d3;
  }
  .ecart {
    margin-left: 4px;
    font-size: 11px;
    color: #ff8a8d;
  }
  .ecart.bon {
    color: #5fe0a0;
  }
</style>
