<script lang="ts">
  // D1529 : le registre des épreuves : les records de tous les colons, pour les épreuves que le joueur a réussies, et ce qu'il
  // a fait lui. Un clic sur une ligne rouvre l'épreuve pour faire mieux.
  import { compte, dire, type Epreuve, MESURES, tenants } from '../../lib/epreuves';
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { RecordsEpreuve } from '../../types/RecordsEpreuve';
  import ImageObjet from './ImageObjet.svelte';

  let { liste, records, ouvrir }: { liste: Epreuve[]; records: Record<string, RecordsEpreuve>; ouvrir: (piece: string) => void } = $props();

  const t = textes.jeu.epreuves;
  const NOMS = { cycles: t.editeur.rapide, perte: t.editeur.sans_perte, cases: t.editeur.compacte };
  const lignes = $derived(liste.flatMap((e) => (e.etat && records[e.fiche.piece] ? [{ e, etat: e.etat, r: records[e.fiche.piece] }] : [])));
</script>

{#if lignes.length > 0}
  <section class="records">
    <h3>{t.records.titre}</h3>
    <ol>
      {#each lignes as { e, etat, r } (e.fiche.piece)}
        <li>
          <button onclick={() => ouvrir(e.fiche.piece)}>
            <span class="piece">
              <ImageObjet objet={e.fiche.piece} taille={44} />
              <span><b>{e.nom}</b><small>{remplir(compte(r.reussites, t.records.reussie_1, t.records.reussie_n), { n: r.reussites })}</small></span>
            </span>
            {#each MESURES as m (m)}
              <span class="mesure" class:moi={r[m].moi}>
                <i>{NOMS[m]}</i>
                <b>{dire(m, r[m].valeur)}</b>
                <small class="qui">{tenants(r[m])}</small>
                {#if !r[m].moi}<small class="toi">{remplir(t.records.ta_valeur, { v: dire(m, etat[m]) })}</small>{/if}
              </span>
            {/each}
          </button>
        </li>
      {/each}
    </ol>
  </section>
{/if}

<style>
  .records {
    margin-top: 28px;
  }
  h3 {
    margin: 0 0 12px;
    font: 700 22px/1.1 var(--titre);
    color: #fff;
  }
  ol {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    display: grid;
    grid-template-columns: minmax(0, 1.3fr) repeat(3, minmax(0, 1fr));
    gap: 6px 16px;
    align-items: start;
    width: 100%;
    padding: 12px 14px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(4, 10, 22, 0.66);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    border-color: #43d1ff;
    background: rgba(12, 30, 52, 0.8);
  }
  .piece {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  .piece b {
    display: block;
    font: 600 17px/1.2 var(--titre);
  }
  small {
    font-size: 13px;
    line-height: 1.35;
    color: #9db9d8;
  }
  .mesure {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }
  i {
    font-size: 13px;
    font-style: normal;
    color: #9db9d8;
  }
  .mesure b {
    font: 600 17px/1.2 var(--titre);
  }
  .qui {
    overflow: hidden;
    text-overflow: ellipsis;
    color: #c9dbef;
  }
  .moi b,
  .moi .qui {
    color: #ffd98a;
  }
  @media (max-width: 700px) {
    button {
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 10px 8px;
      padding: 12px 10px;
    }
    .piece {
      grid-column: 1 / -1;
    }
    .mesure b {
      font-size: 16px;
    }
  }
</style>
