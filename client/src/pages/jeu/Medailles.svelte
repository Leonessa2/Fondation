<script lang="ts">
  // D1525 : les trois médailles d'une épreuve de montage : rapide, sans perte, compacte. En petit, trois pastilles ; en
  // grand, chacune avec son nom, sa cible et la meilleure valeur du colon.
  import { remplir } from '../../lib/format';
  import { dire, type Medailles, MESURES, tenants } from '../../lib/epreuves';
  import textes from '../../textes/fr.json';
  import type { FicheEpreuve } from '../../types/FicheEpreuve';
  import type { RecordsEpreuve } from '../../types/RecordsEpreuve';

  type Valeurs = { cycles: number; perte: number; cases: number };
  let { gagnees, fiche, valeurs = null, records = null, neuves = [false, false, false], petit = false }: { gagnees: Medailles; fiche: FicheEpreuve; valeurs?: Valeurs | null; records?: RecordsEpreuve | null; neuves?: Medailles; petit?: boolean } = $props();

  const t = textes.jeu.epreuves;
  const TRACES = [
    'M12 6a7.5 7.5 0 1 0 0 15 7.5 7.5 0 0 0 0-15M12 9.5v4l3 2M9.5 2.8h5',
    'M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9',
    'M9 9h6v6H9zM3 8V3h5M21 8V3h-5M3 16v5h5M21 16v5h-5',
  ];
  const lignes = $derived(
    MESURES.map((cle, i) => ({
      cle,
      nom: [t.editeur.rapide, t.editeur.sans_perte, t.editeur.compacte][i],
      cible: remplir(fiche[cle] === 0 ? t.editeur.zero : t.editeur.au_plus, { v: dire(cle, fiche[cle]) }),
      valeur: valeurs ? dire(cle, valeurs[cle]) : null,
      // D1529 : le record de tous les colons.
      record: records ? { dit: records[cle].moi ? t.records.toi : dire(cle, records[cle].valeur), moi: records[cle].moi, qui: tenants(records[cle]) } : null,
    })),
  );
</script>

<ul class:petit>
  {#each lignes as l, i (l.cle)}
    <li class:gagnee={gagnees[i]} class:neuve={neuves[i]} title={petit ? `${l.nom} : ${l.cible}` : undefined}>
      <span class="rond"><svg viewBox="0 0 24 24" aria-hidden="true"><path d={TRACES[i]} /></svg></span>
      {#if !petit}
        <b>{l.nom}</b>
        <span class="cible">{l.cible}</span>
        {#if l.valeur}<span class="valeur">{l.valeur}</span>{/if}
        {#if l.record}<span class="record" class:moi={l.record.moi} title={l.record.qui}>{remplir(t.records.record, { v: l.record.dit })}</span>{/if}
      {:else}
        <span class="lu">{l.nom} : {gagnees[i] ? t.editeur.gagnee : l.cible}</span>
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    text-align: center;
    font-size: 14px;
    line-height: 1.3;
    color: #b9cbe0;
  }
  b {
    font: 600 16px/1.2 var(--titre);
    color: #e8f3ff;
  }
  .rond {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    margin-bottom: 4px;
    border: 1px solid rgba(120, 190, 255, 0.35);
    border-radius: 50%;
    color: #7f9cbd;
  }
  svg {
    width: 55%;
    height: 55%;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .gagnee .rond {
    border-color: #ffdf94;
    background: radial-gradient(circle at 35% 30%, #ffe9b3, #e0a93f 70%);
    color: #1b1303;
  }
  .valeur {
    font-weight: 600;
    color: #e8f3ff;
  }
  .gagnee .valeur {
    color: #ffd98a;
  }
  .record {
    font-size: 13px;
    color: #9db9d8;
  }
  .record.moi {
    color: #ffd98a;
  }
  .neuve .rond {
    animation: poser 0.5s cubic-bezier(0.2, 1.4, 0.4, 1) both;
    box-shadow: 0 0 22px rgba(255, 211, 107, 0.65);
  }
  @keyframes poser {
    from {
      transform: scale(2.2);
      opacity: 0;
    }
  }
  .petit {
    display: flex;
    gap: 6px;
  }
  .petit .rond {
    width: 26px;
    height: 26px;
    margin: 0;
  }
  .lu {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .petit li {
    position: relative;
  }
  @media (prefers-reduced-motion: reduce) {
    .neuve .rond {
      animation: none;
    }
  }
</style>
