<script lang="ts">
  // D917 (Jonathan : « l'Excavation et les autres bâtiments doivent s'organiser comme la Centrale : une sous-page
  // Fonctionnement qui résume tout et des sous-pages pour leurs lignes ; le niveau de stockage sur la page de
  // fonctionnement de l'Excavation ») : une rangée par ligne (ce qu'elle traite, son débit, son état), un clic ouvre
  // sa sous-page ; dessous, le stockage du bâtiment et « Vider vers l'Entrepôt ».
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { nombreLignes, placesModules } from '../../lib/batiments';
  import { nombre, remplir } from '../../lib/format';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import BoiteStockage from './circuit/BoiteStockage.svelte';
  import Panneau from './circuit/Panneau.svelte';

  let { vue, batiment, ouvrir }: { vue: VueBase; batiment: IdBatiment; ouvrir: (o: string) => void } = $props();

  const t = textes.jeu.resume_lignes;
  const catalogue = jeu.catalogue!;
  type Rangee = { i: number; quoi: string; detail: string; kg: number; ton: 'vert' | 'orange' | 'neutre'; etat: string };

  const n = $derived(nombreLignes(catalogue, vue, batiment));
  const debit = $derived(vue.bilan.machines[batiment]?.debit_h ?? 0);

  const rangees = $derived.by((): Rangee[] => {
    if (batiment === 'foreuse') {
      const r = catalogue.production.foreuse;
      const niveau = vue.etat.batiments.foreuse?.niveau ?? 0;
      const parLigne = niveau === 0 ? r.places_niveau_0 : r.robots_par_case;
      const kgRobot = (g: number) => (g === 0 ? r.entretien.kg_h : (r.robx[g - 1]?.kg_h ?? 0));
      const actifs = vue.bilan.robots_actifs;
      const nominal = vue.etat.foreuse.robots.slice(0, actifs).reduce((s, g) => s + kgRobot(g), 0);
      const libre = vue.etat.tutoriel >= TUTO.LIBRE;
      return Array.from({ length: n }, (_, i) => {
        const robots = vue.etat.foreuse.robots.slice(i * parLigne, (i + 1) * parLigne);
        const kgNominal = robots.slice(0, Math.max(0, actifs - i * parLigne)).reduce((s, g) => s + kgRobot(g), 0);
        const kg = nominal > 0 ? (debit * kgNominal) / nominal : 0;
        const source = vue.etat.foreuse.sources[i] ?? 'sous_sol';
        return {
          i,
          quoi: source === 'sous_sol' ? (libre ? textes.jeu.mine.sources.sous_sol : nomObjet(catalogue.production.foreuse.objet)) : nomObjet(source),
          detail: remplir(t.robots, { n: robots.length, total: parLigne }),
          kg,
          ton: kg > 1e-6 ? 'vert' : robots.length > 0 ? 'orange' : 'neutre',
          etat: kg > 1e-6 ? t.en_production : robots.length > 0 ? t.a_l_arret : t.en_attente,
        };
      });
    }
    if (batiment === 'raffinerie') {
      const regles = catalogue.production.raffinerie;
      const chargees: string[] = [];
      if ((vue.etat.entrepot[regles.charge] ?? 0) > 1e-9) chargees.push(regles.entree);
      for (const [cle, q] of Object.entries(vue.etat.entrepot)) {
        if (!cle.startsWith('raffinerie:') || (q ?? 0) <= 1e-9) continue;
        const objet = cle.slice('raffinerie:'.length);
        if (objet === regles.entree || catalogue.roches.roche.some((r) => r.id === objet)) chargees.push(objet);
      }
      const parLigne = debit / Math.max(1, Math.min(n, chargees.length));
      return Array.from({ length: n }, (_, i) => {
        const objet = chargees.length > 0 ? chargees[i % chargees.length] : null;
        const kg = objet && debit > 1e-6 ? parLigne : 0;
        return {
          i,
          quoi: objet ? nomObjet(objet) : t.rien_charge,
          detail: objet ? t.raffine : t.charge_aide,
          kg,
          ton: kg > 1e-6 ? 'vert' : objet ? 'orange' : 'neutre',
          etat: kg > 1e-6 ? t.en_production : objet ? t.a_l_arret : t.en_attente,
        };
      });
    }
    // Le Chantier : un équipement par ligne ; seule la première presse travaille (PROVISOIRE, LignesChantier).
    const poses = vue.etat.modules?.chantier ?? [];
    const presse = poses.indexOf('presse');
    const places = placesModules(catalogue, vue, 'chantier');
    return Array.from({ length: places }, (_, i) => {
      const objet = poses[i] ?? null;
      const marche = objet === 'presse' && i === presse && debit > 1e-6;
      return {
        i,
        quoi: objet ? nomObjet(objet) : t.vide,
        detail: objet ? t.equipement : t.installer,
        kg: marche ? debit : 0,
        ton: marche ? 'vert' : objet ? 'orange' : 'neutre',
        etat: marche ? t.en_production : objet ? t.a_l_arret : t.vide,
      };
    });
  });
  const total = $derived(rangees.reduce((s, r) => s + r.kg, 0));
  const aStockage = $derived(vue.batiments.some((b) => b.id === batiment && b.stockage));
</script>

<Panneau titre={t.lignes} droite={remplir(t.total, { n, kg: nombre(total, total < 10 && total % 1 >= 0.05 ? 1 : 0) })}>
  <div class="table">
    {#each rangees as r (r.i)}
      <button class="rangee" onclick={() => ouvrir(`ligne_${r.i}`)}>
        <span class="nom">{remplir(t.ligne, { n: r.i + 1 })}</span>
        <span class="quoi"><b>{r.quoi}</b><small>{r.detail}</small></span>
        <span class="kg"><b>{nombre(r.kg, r.kg < 10 && r.kg % 1 >= 0.05 ? 1 : 0)}</b> kg/h</span>
        <span class="badge {r.ton}">{r.etat}</span>
        <span class="ouvrir">{t.ouvrir} ›</span>
      </button>
    {/each}
  </div>
</Panneau>

{#if aStockage}
  <Panneau titre={t.stockage}>
    <div class="stock">
      <BoiteStockage {vue} {batiment} col={1} />
      <button class="lien" onclick={() => ouvrir('stockage')}>{t.voir_stockage} ›</button>
    </div>
  </Panneau>
{/if}

<style>
  /* À 1366, le visiophone passe par-dessus la droite de la page : la table reste à gauche. */
  .table {
    max-width: 760px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .rangee {
    display: grid;
    grid-template-columns: 80px minmax(0, 1fr) 110px 120px 70px;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .rangee:hover {
    border-color: #43d1ff;
  }
  .nom {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .quoi {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .quoi b {
    font-weight: 600;
    font-size: 14px;
  }
  .quoi small {
    font-size: 12px;
    color: #8fa6c2;
  }
  .kg {
    font: 12px var(--mono);
    color: #8fb0d3;
    text-align: right;
  }
  .kg b {
    font-size: 15px;
    font-weight: 400;
    color: #e8f3ff;
  }
  .badge {
    justify-self: start;
    padding: 3px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    font: 600 10px var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .badge.vert {
    border-color: rgba(95, 224, 160, 0.5);
    color: #5fe0a0;
  }
  .badge.orange {
    border-color: rgba(255, 181, 71, 0.5);
    color: #ffb547;
  }
  .ouvrir {
    font-size: 12px;
    color: #43d1ff;
    text-align: right;
  }
  .stock {
    display: grid;
    grid-template-columns: minmax(220px, 360px);
    max-height: 420px;
    overflow: auto;
    gap: 8px;
  }
  .lien {
    justify-self: start;
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
</style>
