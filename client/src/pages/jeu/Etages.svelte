<script lang="ts">
  // D1651 : le sous-sol de la colonie. L'étage en chantier et ce qu'il contient, le mécha et son équipement. Demandes de
  // Preda (23/12) : ni image animée ni 3D dans la page, aucun étage injouable affiché, aucun bouton vers une boutique.
  import type { ComponentProps } from 'svelte';
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { aMonter, autresChassis, bilan, court, degats, emplacements, MATIERES, nomChassis, nomFamille, nomMecha, phrase, phraseChassis, phraseObjet, prixNiveau, reserve, ROCHE } from '../../lib/excavation';
  import { nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { sceneEnAvance } from '../../lib/scene-avance';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import Descente, { type Bilan } from './Descente.svelte';
  import { echeance } from './institutions';

  let { vue, ouvrir }: { vue: VueBase; ouvrir: (o: string) => void } = $props();

  const t = textes.jeu.excavation;
  const c = jeu.catalogue!.excavation;
  const TRACES: Record<string, string> = {
    chassis: 'M8 4h8v7H8z M10 7h4 M8 6H5v7 M16 6h3v7 M10 11l-2 5v4H6 M14 11l2 5v4h2',
    navigation: 'M2 12c3-5 6-7 10-7s7 2 10 7c-3 5-6 7-10 7s-7-2-10-7z M12 9a3 3 0 100 6 3 3 0 000-6z',
    generateur: 'M13 2L4 14h7l-1 8 9-12h-7z',
    propulseur: 'M12 2c4 3 5 8 4 13H8C7 10 8 5 12 2z M10 18v4 M14 18v4',
    foreuse: 'M9 2h6v5H9z M8 7h8l-2 6h-4z M10 13l2 9 2-9',
    stockage: 'M3 9l9-5 9 5v11H3z M7 20v-7h10v7',
    combat: 'M12 5a7 7 0 100 14 7 7 0 000-14z M12 2v5 M12 17v5 M2 12h5 M17 12h5',
    structure: 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z',
    atelier: 'M14 4a4 4 0 0 0-3.8 5.2L4 15.4V20h4.6l6.2-6.2A4 4 0 0 0 20 10l-2.5 2.5-3-3L17 7a4 4 0 0 0-3-3z',
  };

  const exc = $derived(vue.etat.excavation ?? null);
  const etage = $derived(exc?.etage ?? null);
  const mecha = $derived(exc?.mecha ?? null);
  const fiche = $derived(etage ? (c.etage.find((e) => e.m === etage.m) ?? null) : null);
  const recherche = $derived(vue.etat.recherche ?? null);
  const robots = $derived(jeu.catalogue!.production.recherche.find((r) => r.id === recherche?.id)?.robots ?? 0);
  const part = $derived(etage && recherche ? Math.max(0, Math.min(1, (vue.maintenant - etage.debut) / Math.max(1, recherche.fin - etage.debut))) : 0);

  /** Le contenu de l'étage, matière par matière : remonté par le mécha, et ce qui sera donné à la fin. */
  const lignes = $derived.by(() => {
    if (!fiche) return [];
    const minerais = Object.values(fiche.minerais).reduce<number>((n, q) => n + (q ?? 0), 0);
    return MATIERES.map(([id, teinte]) => {
      const total = id === ROCHE ? fiche.cubes - minerais : (fiche.minerais[id] ?? 0);
      const kg = id === ROCHE ? fiche.kg_cube : (c.kg_minerai[id] ?? 0);
      const pris = vue.remonte[id] ?? 0;
      return { id, teinte, total, pris, remonte: pris * kg, reste: (total - pris) * kg };
    }).filter((l) => l.total > 0);
  });
  const attente = $derived(Object.entries(exc?.attente ?? {}).filter(([, q]) => (q ?? 0) >= 0.5));
  const dernier = $derived(exc?.dernier ?? null);
  const kilos = (lot: Record<string, number | undefined>): string =>
    MATIERES.filter(([id]) => (lot[id] ?? 0) >= 0.5).map(([id]) => `${poids(lot[id] ?? 0)} ${nomObjet(id)}`).join(' · ');

  const abime = $derived(mecha ? degats(c, mecha, vue.maintenant) : 0);
  const panne = $derived(!!mecha?.panne && abime > 0);
  const b = $derived(mecha ? bilan(c, mecha) : null);
  const places = $derived(mecha ? emplacements(c, mecha) : []);
  let choisi = $state<string | null>(null);
  const place = $derived(places.find((p) => p.cle === choisi) ?? null);
  /** Sur téléphone, les cases remplissent l'écran : la fiche vient sous les yeux. */
  let cadreFiche = $state<HTMLElement>();
  $effect(() => {
    if (choisi) cadreFiche?.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  });
  const tire = $derived(Math.min(b?.coups ?? 0, Math.floor((vue.etat.entrepot[c.munition] ?? 0) / c.kg_coup)));

  /** La descente en cours. Elle garde son étage : le chantier peut finir pendant qu'on est en bas, et l'étage s'ouvre alors sous nos yeux. */
  let descente = $state<Omit<ComponentProps<typeof Descente>, 'fermer'> | null>(null);
  let rapporte = $state<Bilan | null>(null);
  const peut = $derived(!!fiche?.creuse && !!mecha && !panne && !jeu.occupe);
  $effect(() => {
    if (peut) sceneEnAvance('/excavation/index.html');
  });
  function prendre() {
    if (!peut || descente || !etage || !mecha || !recherche) return;
    rapporte = null;
    descente = { etage: $state.snapshot(etage), mecha: $state.snapshot(mecha), fin: recherche.fin, robots };
  }
  function touche(e: KeyboardEvent) {
    if (e.key !== 'Enter' || e.repeat || descente || (e.target as HTMLElement | null)?.closest?.('button, input, textarea, select, a')) return;
    e.preventDefault();
    prendre();
  }
</script>

<svelte:window onkeydown={touche} />

{#if descente}
  <Descente
    {...descente}
    fermer={(r) => {
      descente = null;
      rapporte = r.cubes > 0 ? r : null;
    }}
  />
{/if}

{#if rapporte}
  <p class="retour" role="status">
    <b>{remplir(rapporte.cubes > 1 ? t.retour : t.retour_un, { n: nombre(rapporte.cubes) })}</b>
    <span>{[rapporte.roche > 0 ? `${poids(rapporte.roche)} ${nomObjet(ROCHE)}` : '', rapporte.minerai > 0 ? remplir(t.de_minerai, { kg: poids(rapporte.minerai) }) : ''].filter(Boolean).join(' · ')}</span>
  </p>
{/if}

{#if etage && fiche}
  <Panneau titre={remplir(t.palier, { m: etage.m })} badge={t.en_travaux} ton="vert" droite={recherche ? remplir(t.fin_dans, { temps: echeance(recherche.fin - vue.maintenant) }) : ''}>
    <div class="avance">
      <div class="barre"><i style:width="{part * 100}%"></i></div>
      <span>{Math.floor(part * 100)} % · {remplir(t.robots, { n: robots })}</span>
    </div>
    <table>
      <thead>
        <tr><th>{t.contenu}</th>{#if fiche.creuse}<th>{t.cubes}</th><th>{t.remonte}</th>{/if}<th>{t.a_la_fin}</th></tr>
      </thead>
      <tbody>
        {#each lignes as l (l.id)}
          <tr>
            <th><i class="pt" style:background={l.teinte}></i>{nomObjet(l.id)}</th>
            {#if fiche.creuse}<td>{nombre(l.pris)} / {nombre(l.total)}</td><td class:ok={l.pris > 0}>{poids(l.remonte)}</td>{/if}
            <td>{poids(l.reste)}</td>
          </tr>
        {/each}
        {#if fiche.caisses.length > 0}
          <tr>
            <th><i class="pt" style:background="#ffc247"></i>{fiche.caisses.length > 1 ? t.caisses : t.caisse}</th>
            {#if fiche.creuse}<td>{etage.caisses.length} / {fiche.caisses.length}</td><td class:ok={etage.caisses.length > 0}>{etage.caisses.length}</td>{/if}
            <td>{fiche.caisses.length - etage.caisses.length}</td>
          </tr>
        {/if}
      </tbody>
    </table>
    {#if fiche.creuse && mecha}
      <div class="depart">
        <button class="cta" disabled={!peut} onclick={prendre}>{t.prendre} <span class="touche">[Entrée]</span></button>
        {#if panne}<em>{remplir(t.panne, { temps: echeance((abime / 100) * c.reparation_s) })}</em>{/if}
      </div>
    {/if}
  </Panneau>
{:else}
  <Panneau titre={t.sans_chantier}>
    <div class="depart"><button class="btn" onclick={() => ouvrir('niveau')}>{t.voir_profondeurs}</button></div>
  </Panneau>
{/if}

{#if attente.length > 0}
  <Panneau titre={t.au_pied} badge={t.entrepot_plein} ton="orange" droite={poids(attente.reduce((n, [, q]) => n + (q ?? 0), 0))}>
    <p class="lot">{kilos(exc?.attente ?? {})}</p>
  </Panneau>
{/if}

{#if dernier}
  <Panneau titre={remplir(t.etage_ouvert, { m: dernier.m })}>
    <dl class="recu">
      {#if kilos(dernier.mecha)}<dt>{t.par_mecha}</dt><dd>{kilos(dernier.mecha)}</dd>{/if}
      {#if kilos(dernier.reste)}<dt>{t.par_equipe}</dt><dd>{kilos(dernier.reste)}</dd>{/if}
    </dl>
  </Panneau>
{/if}

{#if mecha && b}
  <Panneau titre={remplir(t.mecha, { chassis: nomChassis(mecha.chassis) })} badge={panne ? t.en_reparation : t.pret} ton={panne ? 'orange' : 'vert'} droite={abime >= 0.5 ? remplir(t.repare_dans, { temps: echeance((abime / 100) * c.reparation_s) }) : ''}>
    <div class="avance">
      <div class="barre" class:use={abime >= 40} class:mal={abime >= 75}><i style:width="{100 - abime}%"></i></div>
      <span>{remplir(t.etat, { pct: nombre(100 - abime) })}</span>
    </div>
    <dl class="mesures">
      <div><dt>{t.energie}</dt><dd>{nombre(b.mw, 1)} / {nombre(b.mwMax, 1)} MW</dd></div>
      <div><dt>{t.forage}</dt><dd>× {nombre(b.forage, 1)}</dd></div>
      <div><dt>{t.benne}</dt><dd>{remplir(t.n_cubes, { n: nombre(b.benne) })}</dd></div>
      <div><dt>{t.soute}</dt><dd>{b.soute}</dd></div>
      <div><dt>{t.arme}</dt><dd>{b.coups > 0 ? remplir(t.coups, { n: nombre(tire) }) : t.arme_foreuse}</dd></div>
    </dl>
    <div class="places">
      <button class="place" aria-pressed={choisi === 'chassis'} onclick={() => (choisi = choisi === 'chassis' ? null : 'chassis')}>
        <Icone trace={TRACES.chassis} taille={20} />
        <span><b>{nomChassis(mecha.chassis)}</b><small>{t.le_chassis}</small></span>
      </button>
      {#each places as p (p.cle)}
        {@const famille = p.famille ?? (p.monte ? (c.equipement.find((e) => e.id === p.monte!.objet)?.famille ?? '') : '')}
        <button class="place" class:vide={!p.monte} aria-pressed={choisi === p.cle} onclick={() => (choisi = choisi === p.cle ? null : p.cle)}>
          <Icone trace={TRACES[famille] ?? 'M12 5v14 M5 12h14'} taille={20} />
          <span><b>{p.monte ? nomMecha(p.monte.objet) : t.a_equiper}</b><small>{famille ? nomFamille(famille) : t.au_choix}</small></span>
          {#if p.monte}<em>{remplir(t.niveau, { n: p.monte.niveau })}</em>{/if}
        </button>
      {/each}
    </div>
    {#if choisi === 'chassis'}
      {@const autres = autresChassis(c, mecha, vue.etat.entrepot)}
      <div class="fiche" bind:this={cadreFiche}>
        <p><b>{nomChassis(mecha.chassis)}</b> <span>{phraseChassis(c, mecha.chassis)}</span></p>
        {#if autres.length > 0}
          <h4>{t.entrepot}</h4>
          <div class="gestes">
            {#each autres as o (o)}
              <button class="objet" disabled={jeu.occupe} title={t.changer_chassis} onclick={() => void agir({ type: 'changer_chassis', objet: o }, remplir(t.change_chassis, { nom: nomObjet(o) }))}>
                <b>{nomChassis(court(o))}</b><span>{phraseObjet(c, o)}</span>
              </button>
            {/each}
          </div>
        {:else}
          <p class="note">{t.chassis_vide}</p>
        {/if}
      </div>
    {:else if place}
      {@const m = place.monte}
      {@const remplace = m && !place.famille ? { remplace: m.id } : {}}
      {@const stock = aMonter(c, mecha, place, vue.etat.entrepot)}
      {@const prix = m ? prixNiveau(c, m.niveau) : null}
      {@const dispo = reserve(c, mecha, place)}
      <div class="fiche" bind:this={cadreFiche}>
        {#if m}
          <p><b>{nomMecha(m.objet)}</b> <span>{phrase(c, m.objet, m.niveau)}</span></p>
          <div class="gestes">
            {#if prix !== null}
              <button class="btn sm" disabled={jeu.occupe || vue.etat.tx < prix} title={phrase(c, m.objet, m.niveau + 1)} onclick={() => void agir({ type: 'ameliorer_mecha', equipement: m.id }, remplir(t.ameliore, { nom: nomMecha(m.objet), n: m.niveau + 1 }))}>
                {remplir(t.monter_niveau, { n: m.niveau + 1, tx: nombre(prix), sigle: monnaie.sigle })}
              </button>
              <small>{phrase(c, m.objet, m.niveau + 1)}</small>
            {/if}
            {#if !place.famille}
              <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => void agir({ type: 'monter_mecha', equipement: m.id, monte: false }, remplir(t.retire, { nom: nomMecha(m.objet) }))}>{t.retirer}</button>
            {/if}
          </div>
        {/if}
        {#if dispo.length > 0}
          <h4>{t.reserve}</h4>
          <div class="gestes">
            {#each dispo as e (e.id)}
              <button
                class="objet"
                disabled={jeu.occupe}
                onclick={() => void agir({ type: 'monter_mecha', equipement: e.id, monte: true, ...remplace }, remplir(t.monte, { nom: nomMecha(e.objet) }))}
              >
                <b>{nomMecha(e.objet)}</b><em>{remplir(t.niveau, { n: e.niveau })}</em><span>{phrase(c, e.objet, e.niveau)}</span>
              </button>
            {/each}
          </div>
        {/if}
        {#if stock.length > 0}
          <h4>{t.entrepot}</h4>
          <div class="gestes">
            {#each stock as o (o)}
              <button class="objet" disabled={jeu.occupe} onclick={() => void agir({ type: 'equiper_mecha', objet: o, ...remplace }, remplir(t.monte, { nom: nomMecha(court(o)) }))}>
                <b>{nomMecha(court(o))}</b><em>{remplir(t.niveau, { n: 1 })}</em><span>{phraseObjet(c, o)}</span>
              </button>
            {/each}
          </div>
        {:else if !m && dispo.length === 0}
          <p class="note">{t.reserve_vide}</p>
        {/if}
      </div>
    {/if}
  </Panneau>
{/if}

<style>
  .retour {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 14px;
    margin: 0;
    padding: 10px 14px;
    border-left: 3px solid #5fe0a0;
    background: rgba(95, 224, 160, 0.08);
    font-size: 14px;
    color: #c9dbef;
  }
  .retour b {
    color: #e8f3ff;
  }
  .avance {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 6px 16px;
    max-width: 760px;
    font: 13px var(--mono);
    color: #8fb0d3;
  }
  .barre {
    height: 8px;
    background: rgba(120, 190, 255, 0.14);
    overflow: hidden;
  }
  .barre i {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .barre.use i {
    background: #ffb547;
  }
  .barre.mal i {
    background: #ff5f5f;
  }
  table {
    width: 100%;
    max-width: 760px;
    border-collapse: collapse;
    font-size: 14px;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    padding: 7px 10px;
    text-align: right;
    font-weight: 400;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
  }
  tbody th,
  td {
    white-space: nowrap;
  }
  tbody th,
  th:first-child {
    text-align: left;
    color: #e8f3ff;
  }
  thead th,
  thead th:first-child {
    font: 600 12px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #8fa6c2;
  }
  td {
    color: #c9dbef;
  }
  td.ok {
    color: #5fe0a0;
  }
  .pt {
    display: inline-block;
    width: 9px;
    height: 9px;
    margin-right: 10px;
    transform: rotate(45deg);
  }
  .depart {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
  }
  .depart em {
    font-style: normal;
    font-size: 14px;
    color: #ffb547;
  }
  .cta {
    min-height: 52px;
    padding: 12px 30px;
    border: 1px solid #43d1ff;
    background: rgba(67, 209, 255, 0.16);
    color: #e8f3ff;
    font: 700 17px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta:hover:not(:disabled) {
    background: rgba(67, 209, 255, 0.3);
  }
  .cta:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .touche {
    margin-left: 8px;
    font: 400 14px var(--mono);
    letter-spacing: 0;
    text-transform: none;
    color: #8fd8f2;
  }
  .lot {
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
  .recu {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 4px 16px;
    margin: 0;
    font-size: 14px;
  }
  .recu dt {
    color: #8fa6c2;
  }
  .recu dd {
    margin: 0;
    color: #c9dbef;
  }
  .mesures {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 28px;
    margin: 0;
  }
  .mesures dt {
    font: 600 12px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #8fa6c2;
  }
  .mesures dd {
    margin: 2px 0 0;
    font: 15px var(--mono);
    color: #e8f3ff;
  }
  .places {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
    gap: 8px;
    max-width: 960px;
  }
  .place {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 54px;
    padding: 8px 12px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(4, 10, 22, 0.6);
    color: #43d1ff;
    text-align: left;
    cursor: pointer;
  }
  .place:hover,
  .place[aria-pressed='true'] {
    border-color: #43d1ff;
  }
  .place.vide {
    border-style: dashed;
    color: #5c7a9c;
  }
  .place span {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }
  .place b {
    font-size: 14px;
    font-weight: 600;
    color: #e8f3ff;
  }
  .place small {
    font-size: 12px;
    color: #8fa6c2;
  }
  .place em {
    font: 400 12px var(--mono);
    white-space: nowrap;
    color: #8fb0d3;
  }
  .fiche {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 960px;
    padding: 14px 16px;
    border-left: 3px solid #43d1ff;
    background: rgba(67, 209, 255, 0.05);
  }
  .fiche p {
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
  .fiche h4 {
    margin: 4px 0 0;
    font: 600 12px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8fa6c2;
  }
  .fiche .note {
    color: #8fa6c2;
  }
  .gestes {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
  }
  .gestes small {
    font-size: 13px;
    color: #8fb0d3;
  }
  .objet {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 2px 14px;
    min-width: 240px;
    min-height: 44px;
    padding: 8px 12px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.7);
    color: #e8f3ff;
    font-size: 14px;
    text-align: left;
    cursor: pointer;
  }
  .objet:hover:not(:disabled) {
    border-color: #43d1ff;
  }
  .objet em {
    font: 400 12px var(--mono);
    color: #8fb0d3;
  }
  .objet span {
    grid-column: 1 / -1;
    font-size: 13px;
    color: #8fb0d3;
  }
  :global(.fd.etroit) th,
  :global(.fd.etroit) td {
    padding: 7px 5px;
    font-size: 13px;
  }
  :global(.fd.etroit) .cta {
    width: 100%;
  }
  :global(.fd.etroit) .touche {
    display: none;
  }
  :global(.fd.etroit) .objet {
    width: 100%;
  }
  /* Au téléphone, le tableau tient sans couper ses lignes. */
  @media (max-width: 700px) {
    th,
    td {
      padding: 7px 4px;
    }
    thead th,
    thead th:first-child {
      letter-spacing: 0.02em;
    }
    .pt {
      margin-right: 7px;
    }
  }
</style>
