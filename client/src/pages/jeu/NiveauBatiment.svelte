<script lang="ts">
  // L'onglet Niveau d'un bâtiment, comme la maquette v4 (D577, D579) : aujourd'hui → au niveau
  // suivant → sur la base. La colonne « Sur la base » calcule l'effet du niveau suivant sur
  // l'énergie et le CPU de toute la base, le reste de la base ne changeant pas. Le prix et la durée
  // s'affichent dans le visiophone avant de valider (D548).
  import { jeu } from '../../lib/base.svelte';
  import { type Portrait } from '../../lib/batiments';
  import { mw, nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Travaux from './Travaux.svelte';

  let { vue, portrait }: { vue: VueBase; portrait: Portrait } = $props();

  const t = textes.jeu.page_batiment.niveau;
  type Rang = { nom: string; valeur: string; ton?: 'ok' | 'wa' | 'ba' };

  const fiche = $derived(portrait.fiche);
  const b = $derived(vue.bilan);
  const machine = $derived(b.machines[portrait.id]);
  const suivant = $derived(fiche.amelioration ? fiche.niveau + 1 : null);

  const aujourdhui = $derived.by((): Rang[] => {
    const rangs: Rang[] = [
      { nom: t.etat, valeur: `${nombre(portrait.etat)} %`, ton: portrait.etat >= 90 ? 'ok' : portrait.etat >= 60 ? 'wa' : 'ba' },
    ];
    if (portrait.id === 'centrale') {
      rangs.push({ nom: t.production, valeur: mw(b.centrale.net_mw) });
    } else if (machine) {
      const unite = portrait.id === 'faconneuse' ? textes.jeu.reglage.unite_pieces : 'kg/h';
      rangs.push(
        { nom: t.utilisation, valeur: `${nombre(machine.capacite_h > 0 ? (machine.debit_h / machine.capacite_h) * 100 : 0)} %` },
        { nom: t.capacite, valeur: `${nombre(machine.capacite_h)} ${unite}` },
      );
      // D977 : la chauffe de la Façonneuse (son rendement).
      if (portrait.id === 'faconneuse') {
        const r = jeu.catalogue!.production.faconneuse;
        const paliers = 4;
        const part = r.chauffe_h > 0 ? Math.floor(Math.min(1, vue.etat.faconneuse.chauffe_h / r.chauffe_h) * paliers + 1e-9) / paliers : 1;
        rangs.push({ nom: t.chauffe, valeur: `${nombre((r.chauffe_min + (1 - r.chauffe_min) * part) * 100)} %` });
      }
    }
    rangs.push({ nom: t.energie, valeur: mw(b.consommation_mw[portrait.id] ?? fiche.consommation_mw) });
    return rangs;
  });

  /** Ce que le niveau suivant ajoute à la demande de la base, en MW et en CPU. */
  const deltaMw = $derived((fiche.consommation_suivante_mw ?? fiche.consommation_mw) - fiche.consommation_mw);
  const deltaCpu = $derived(fiche.cpu_suivant - fiche.cpu);
  const demandeApres = $derived(b.demande_mw + deltaMw);
  const cpuApres = $derived(b.cpu_utilise + deltaCpu);
  const tropMw = $derived(demandeApres > b.centrale.net_mw + b.reseau_mw + 1e-9);
  const tropCpu = $derived(cpuApres > b.cpu_total);

  const fleche = (a: string, c: string) => (a === c ? a : `${a} → ${c}`);
  /** Une décimale seulement quand elle compte. */
  const court = (n: number) => nombre(n, Math.abs(n % 1) >= 0.05 ? 1 : 0);
</script>

{#if suivant === null}
  <p class="max">{t.max}</p>
{:else}
  <section class="niveau">
    <h3>{remplir(t.titre, { a: fiche.niveau, b: suivant })}</h3>
    <div class="grille">
      <p class="k" style:--col={1}>{remplir(t.aujourd_hui, { n: fiche.niveau })}</p>
      <p class="k bleu" style:--col={3}>{remplir(t.au_niveau, { n: suivant })}</p>
      <p class="k orange" style:--col={5}>{t.sur_la_base}</p>

      <dl class="carte" style:--col={1}>
        {#each aujourdhui as r (r.nom)}
          <dt>{r.nom}</dt>
          <dd class={r.ton ?? ''}>{r.valeur}</dd>
        {/each}
      </dl>
      <div class="fleche" style:--col={2} aria-hidden="true">
        <svg width="26" height="12" viewBox="0 0 72 12" preserveAspectRatio="none">
          <path d="M2 6h64" stroke="rgba(143,176,211,.55)" stroke-width="1.5" stroke-dasharray="4 4" />
          <path d="M62 1l6 5-6 5" fill="none" stroke="rgba(143,176,211,.8)" stroke-width="1.5" />
        </svg>
      </div>
      <dl class="carte bleu" style:--col={3}>
        <dt>{t.energie_seul}</dt>
        <dd class="wa">{fleche(court(fiche.consommation_mw), court(fiche.consommation_suivante_mw ?? 0))} MW</dd>
        <dt>{t.cpu}</dt>
        <dd>{fleche(String(fiche.cpu), String(fiche.cpu_suivant))}</dd>
      </dl>
      <div class="fleche" style:--col={4} aria-hidden="true">
        <svg width="26" height="12" viewBox="0 0 72 12" preserveAspectRatio="none">
          <path d="M2 6h64" stroke="rgba(143,176,211,.55)" stroke-width="1.5" stroke-dasharray="4 4" />
          <path d="M62 1l6 5-6 5" fill="none" stroke="rgba(143,176,211,.8)" stroke-width="1.5" />
        </svg>
      </div>
      <div class="carte orange" style:--col={5}>
        <dl>
          <dt>{t.energie_base}</dt>
          <dd class={tropMw ? 'ba' : 'wa'}>
            {fleche(court(b.demande_mw), court(demandeApres))} / {nombre(b.centrale.net_mw + b.reseau_mw)} MW
          </dd>
          <dt>{t.cpu_base}</dt>
          <dd class={tropCpu ? 'ba' : ''}>{fleche(String(b.cpu_utilise), String(cpuApres))} / {b.cpu_total}</dd>
        </dl>
        {#if tropMw}<p class="alerte">{remplir(t.trop_energie, { mw: nombre(b.centrale.net_mw + b.reseau_mw) })}</p>{/if}
        {#if tropCpu}<p class="alerte">{remplir(t.trop_cpu, { n: b.cpu_total })}</p>{/if}
      </div>
    </div>
  </section>
{/if}
<div class="bas"><Travaux {fiche} /></div>

<style>
  .niveau {
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding: 20px 24px 24px;
    background: rgba(4, 10, 22, 0.8);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  h3 {
    font: 700 18px var(--titre);
    letter-spacing: 0.14em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .k {
    padding-bottom: 8px;
    border-bottom: 3px solid rgba(143, 176, 211, 0.7);
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .k.bleu {
    color: #43d1ff;
    border-bottom-color: rgba(67, 209, 255, 0.7);
  }
  .k.orange {
    color: #ffb547;
    border-bottom-color: rgba(255, 181, 71, 0.7);
  }
  .grille {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
  }
  .carte {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-content: start;
    padding: 6px 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.02);
    font-size: 13px;
    color: #c9dbef;
  }
  .carte.bleu {
    border-color: rgba(67, 209, 255, 0.45);
  }
  div.carte {
    display: block;
    border-color: rgba(255, 181, 71, 0.45);
  }
  .carte dl {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
  }
  dt,
  dd {
    padding: 9px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
  }
  dd {
    padding-left: 12px;
    font-family: var(--mono);
    color: #e8f3ff;
    text-align: right;
    white-space: nowrap;
  }
  dd.ok {
    color: #5fe0a0;
  }
  dd.wa {
    color: #ffb547;
  }
  dd.ba {
    color: #ff6b6b;
  }
  .alerte {
    padding: 8px 0 4px;
    font-size: 13px;
    color: #ffb547;
  }
  .fleche {
    display: none;
  }
  .max {
    font-size: 15px;
    color: #c9dbef;
  }
  .bas {
    display: flex;
    justify-content: flex-end;
  }
  /* Entre 620 et 900 px, les flèches se resserrent : tout reste sur une ligne (D620). */
  @container (max-width: 899.98px) {
    .grille {
      --fleche: 32px;
    }
    /* Cartes étroites : le libellé au-dessus, le chiffre dessous à droite, sans couper les mots. */
    .carte {
      padding: 6px 12px;
    }
    .carte,
    .carte dl {
      grid-template-columns: minmax(0, 1fr);
    }
    dt {
      padding-bottom: 2px;
      border-bottom: 0;
    }
    dd {
      padding: 0 0 9px;
      white-space: normal;
    }
  }
  @container (min-width: 620px) {
    .grille {
      /* V5 (10) : des flèches étroites, les cartes gardent leurs libellés entiers. */
      grid-template-columns: minmax(0, 1fr) var(--fleche, 32px) minmax(0, 1fr) var(--fleche, 32px) minmax(0, 1fr);
      grid-template-rows: auto auto;
      column-gap: 0;
      row-gap: 14px;
    }
    .k {
      grid-row: 1;
      grid-column: var(--col);
    }
    .carte,
    .fleche {
      grid-row: 2;
      grid-column: var(--col);
    }
    .fleche {
      display: flex;
      flex-direction: column;
      align-items: center;
      align-self: start;
      gap: 6px;
      margin-top: 34px;
    }
  }
</style>
