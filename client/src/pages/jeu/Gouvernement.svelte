<script lang="ts">
  // D1405 (Preda, 20/12, après l'audit du Gouvernement : « oui, commence ») : la page de qui mène le Gouvernement d'une
  // planète (COMPTES_GOUVERNEMENT). Le rapport du Gouvernement (D1177) à l'écran : les alertes d'abord (bastions à sec
  // sous 12 h, tombés, structures prises ou menacées), puis ses ordres (priorités, bulletin, durée : les mêmes bornes
  // que le SDK, D1179), les bastions, les hordes vues, la Capitale et les lois. Les règles jouent sans lui. D1406 : ses
  // réglages (seuil des Réparateurs, réserve de la Capitale), toute la flotte des trains d'État, et l'alerte quand une
  // structure tenue à la main reste sans geste. D1412 : la planète se choisit parmi celles qu'il mène, gestes compris.
  import { api } from '../../lib/api';
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { session } from '../../lib/etat.svelte';
  import { cheminBastion } from '../../lib/ecrans';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { OrdresPoses } from '../../types/OrdresPoses';
  import type { RapportGouvernement } from '../../types/RapportGouvernement';
  import type { VueBase } from '../../types/VueBase';
  import GererEtat from './GererEtat.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.gouvernement;
  /** Au plus cinq bastions servis d'abord (`ordres::borner_gouvernement`). */
  const PRIORITES_MAX = 5;
  const DUREES_H = [6, 12, 24, 48, 72];
  const A_SEC_ALERTE_H = 12;
  /** D1406 : au-delà, une structure tenue à la main sans geste est signalée. */
  const SANS_GESTE_ALERTE_H = 8;
  // D1406 : les bornes des réglages (`ordres::SEUIL_REPARATEURS_PCT`, `RESERVE_CAPITALE_H`) et leurs valeurs des données.
  const SEUIL_MIN = 50;
  const SEUIL_MAX = 95;
  const RESERVE_MIN = 12;
  const RESERVE_MAX = 96;
  const seuilDonnees = jeu.catalogue?.capitale.ateliers_capitale.reparateurs.seuil_pct ?? 80;
  const reserveDonnees = jeu.catalogue?.capitale.ateliers_capitale.reserve_h ?? 48;

  // D1412 : les planètes qu'il mène ; d'abord celle de sa base.
  const planetes = $derived(session.moi?.gouvernement ?? []);
  let choisie = $state<string | null>(null);
  const planete = $derived(choisie !== null && planetes.includes(choisie) ? choisie : planetes.includes(jeu.planete) ? jeu.planete : (planetes[0] ?? jeu.planete));
  const nomsPlanetes: Record<string, string> = textes.jeu.planetes;
  function changer(p: string) {
    if (p === planete) return;
    choisie = p;
    rapport = null;
    erreur = false;
    pose = null;
    refus = '';
    bulletin = '';
    reprise = false;
  }

  let rapport = $state<RapportGouvernement | null>(null);
  let erreur = $state(false);
  async function lire(p: string) {
    try {
      const r = await api.rapportGouvernement(p);
      if (p !== planete) return;
      rapport = r;
      erreur = false;
    } catch {
      if (p === planete) erreur = true;
    }
  }
  $effect(() => {
    const p = planete;
    void lire(p);
    const minuteur = setInterval(() => void lire(p), 60_000);
    return () => clearInterval(minuteur);
  });

  // Les ordres à poser : partis de ceux en vigueur.
  let choisis = $state<number[]>([]);
  let bulletin = $state('');
  let motif = $state('');
  let dureeH = $state(24);
  let seuil = $state(seuilDonnees);
  let reserve = $state(reserveDonnees);
  let envoi = $state(false);
  let pose = $state<OrdresPoses | null>(null);
  let refus = $state('');
  let reprise = $state(false);
  $effect(() => {
    if (rapport && !reprise) {
      choisis = [...(rapport.ordres?.priorites ?? [])];
      motif = rapport.ordres?.motif ?? '';
      seuil = rapport.ordres?.seuil_reparateurs_pct ?? seuilDonnees;
      reserve = rapport.ordres?.reserve_capitale_h ?? reserveDonnees;
      reprise = true;
    }
  });

  const actifs = $derived((rapport?.bastions ?? []).filter((b) => b.en_service && !b.tombe));
  const parUrgence = $derived(
    (rapport?.bastions ?? []).slice().sort((a, b) => Number(b.tombe) - Number(a.tombe) || (a.a_sec_h ?? 1e9) - (b.a_sec_h ?? 1e9) || a.etat_pct - b.etat_pct),
  );
  const aSec = $derived(actifs.filter((b) => b.a_sec_h !== null && b.a_sec_h < A_SEC_ALERTE_H));
  /** D1411 : ce que disent les ordres en vigueur, réglages compris. */
  const enVigueur = $derived.by(() => {
    const o = rapport?.ordres;
    if (!o) return [];
    const l: string[] = [];
    if (o.priorites.length) l.push(remplir(t.ordres.servir, { bastions: o.priorites.map(nomBastion).join(', ') }));
    if (o.seuil_reparateurs_pct != null) l.push(remplir(t.ordres.seuil_vigueur, { pct: o.seuil_reparateurs_pct }));
    if (o.reserve_capitale_h != null) l.push(remplir(t.ordres.reserve_vigueur, { h: o.reserve_capitale_h }));
    return l;
  });
  const tombes = $derived((rapport?.bastions ?? []).filter((b) => b.tombe));
  const enDanger = $derived((rapport?.structures ?? []).filter((s) => s.prise || s.menacee || s.hors_service));
  const oubliees = $derived((rapport?.gerees ?? []).filter((g) => g.sans_geste_h >= SANS_GESTE_ALERTE_H));
  const nomLieu = (id: string) =>
    id.startsWith('bastion:') ? nomBastion(Number(id.slice(8))) : id.startsWith('gare:') ? nomStructure(`superviseur:${id.slice(5)}`) : nomStructure(id);
  const flotte = $derived((rapport?.flotte ?? []).slice().sort((a, b) => (a.arrivee_min ?? 1e9) - (b.arrivee_min ?? 1e9)));
  const nomBastion = (rang: number) => rapport?.bastions.find((b) => b.rang === rang)?.nom ?? `${rang + 1}`;
  const stockCapitale = $derived(
    Object.entries(rapport?.capitale ?? {})
      .filter(([, q]) => q > 0.5)
      .sort((a, b) => b[1] - a[1])
      .slice(0, 10),
  );
  const ateliers = t.lois.ateliers as string[];
  const secteurs = t.lois.secteurs as string[];

  function basculer(rang: number) {
    choisis = choisis.includes(rang) ? choisis.filter((r) => r !== rang) : choisis.length < PRIORITES_MAX ? [...choisis, rang] : choisis;
  }

  async function poser() {
    if (envoi) return;
    envoi = true;
    refus = '';
    pose = null;
    const p = planete;
    try {
      const garde = await api.poserOrdresGouvernement(p, {
        priorites: choisis,
        bulletin: bulletin.trim() ? bulletin.trim() : null,
        motif: motif.trim(),
        duree_s: dureeH * 3600,
        seuil_reparateurs_pct: seuil === seuilDonnees ? null : seuil,
        reserve_capitale_h: reserve === reserveDonnees ? null : reserve,
      });
      if (p !== planete) return;
      pose = garde;
      if (garde.bulletin_publie) bulletin = '';
      // D1411 : le formulaire repart des ordres gardés, une fois le nouveau rapport lu (jamais de l'ancien).
      const frais = await api.rapportGouvernement(p).catch(() => null);
      if (frais && p === planete) {
        rapport = frais;
        reprise = false;
      }
    } catch {
      refus = t.ordres.refus;
    } finally {
      envoi = false;
    }
  }
  const aSecTexte = (h: number | null) => (h === null ? '—' : h < 1 ? t.moins_1h : remplir(t.dans_h, { h: nombre(h, h < 10 ? 1 : 0) }));
</script>

<!-- La page d'un bastion n'existe que pour la planète de la base. -->
{#snippet bastion(rang: number, nom: string)}
  {#if planete === jeu.planete}<Lien vers={cheminBastion(rang)}>{nom}</Lien>{:else}<span>{nom}</span>{/if}
{/snippet}

<section class="gouv">
  {#if planetes.length > 1}
    <div class="planetes" role="group" aria-label={t.planetes}>
      {#each planetes as p (p)}
        <button type="button" class="puce" class:choisi={p === planete} aria-pressed={p === planete} disabled={envoi} onclick={() => changer(p)}>{nomsPlanetes[p] ?? p}</button>
      {/each}
    </div>
  {/if}
  <p class="aide">{t.aide}</p>
  {#if erreur && !rapport}
    <p class="note">{t.erreur}</p>
  {:else if !rapport}
    <p class="note">{t.charge}</p>
  {:else}
    {@const r = rapport}
    <div class="chiffres">
      <div><span>{t.tresor}</span><b>{nombre(r.tresor_tx)} <small>TX</small></b></div>
      <div><span>{t.bastions_tenus}</span><b>{r.bastions.length - tombes.length} <small>/ {r.bastions.length}</small></b><small>{remplir(t.bastions_service, { n: actifs.length })}</small></div>
      <div><span>{t.trains}</span><b>{r.trains}</b><small>{remplir(t.envois, { n: r.envois_en_route })}</small></div>
      <div><span>{t.hordes}</span><b>{r.hordes_vues.length}</b><small>{remplir(t.couvees, { n: r.couvees_vues.length })}</small></div>
      <div><span>{t.livre_24h}</span><b>{poids(r.bilan.livre_front_kg)}</b></div>
    </div>

    <!-- Les alertes d'abord : ce qui demande une décision. -->
    <article class="cadre alertes" class:calme={aSec.length + tombes.length + enDanger.length + oubliees.length === 0}>
      <h3>{t.alertes}</h3>
      {#if aSec.length + tombes.length + enDanger.length + oubliees.length === 0}
        <p class="ok">{t.rien}</p>
      {:else}
        <ul>
          {#each aSec as b (b.rang)}
            <li class="grave">
              {@render bastion(b.rang, b.nom)}
              <span>{remplir(t.a_sec, { quand: aSecTexte(b.a_sec_h) })}</span>
            </li>
          {/each}
          {#each tombes as b (b.rang)}
            <li class="grave">{@render bastion(b.rang, b.nom)}<span>{b.infecte ? t.infecte : t.tombe}</span></li>
          {/each}
          {#each oubliees as g (g.id)}
            <li>
              <span>{nomLieu(g.id)}</span>
              <span>{remplir(t.oubliee, { gerant: g.gerant, h: nombre(g.sans_geste_h), reprise: nombre(g.reprise_h) })}</span>
            </li>
          {/each}
          {#each enDanger as s (s.id)}
            <li>
              <span>{nomStructure(s.id)}</span>
              <span>{s.prise ? t.prise : s.hors_service ? t.hors_service : t.menacee} · {nombre(s.etat_pct)} %</span>
            </li>
          {/each}
        </ul>
      {/if}
    </article>

    <!-- Ses ordres : les règles jouent sans eux ; ils passent après les lois du Parlement. -->
    <article class="cadre ordres">
      <h3>{t.ordres.titre}</h3>
      {#if enVigueur.length || r.ordres?.motif}
        <p class="vigueur">
          {#if enVigueur.length}{remplir(t.ordres.en_vigueur, { liste: enVigueur.join(' · ') })}{/if}
          {#if r.ordres?.motif}<em>« {r.ordres.motif} »</em>{/if}
        </p>
      {:else}
        <p class="note">{t.ordres.sans}</p>
      {/if}
      <p class="lab">{remplir(t.ordres.priorites, { n: choisis.length, max: PRIORITES_MAX })}</p>
      <div class="puces">
        <!-- D1411 : un bastion choisi puis tombé ou au repos reste là, pour pouvoir le retirer. -->
        {#each parUrgence.filter((b) => (b.en_service && !b.tombe) || choisis.includes(b.rang)) as b (b.rang)}
          <button
            type="button"
            class="puce"
            class:choisi={choisis.includes(b.rang)}
            class:urgent={b.a_sec_h !== null && b.a_sec_h < A_SEC_ALERTE_H}
            disabled={!choisis.includes(b.rang) && choisis.length >= PRIORITES_MAX}
            onclick={() => basculer(b.rang)}
          >
            {#if choisis.includes(b.rang)}<b>{choisis.indexOf(b.rang) + 1}</b>{/if}{b.nom}
          </button>
        {:else}
          <p class="note">{t.priorites_vide}</p>
        {/each}
      </div>
      <label class="champ">
        <span>{t.ordres.bulletin}</span>
        <textarea rows="2" maxlength="400" bind:value={bulletin} placeholder={t.ordres.bulletin_aide}></textarea>
      </label>
      <!-- D1406 : ses réglages de haut niveau, plutôt que des gestes un par un. -->
      <div class="reglages">
        <label class="champ">
          <span>{remplir(t.ordres.seuil, { pct: seuil })}</span>
          <input type="range" min={SEUIL_MIN} max={SEUIL_MAX} step="5" bind:value={seuil} />
          <small>{remplir(t.ordres.seuil_aide, { defaut: seuilDonnees })}</small>
        </label>
        <label class="champ">
          <span>{remplir(t.ordres.reserve, { h: reserve })}</span>
          <input type="range" min={RESERVE_MIN} max={RESERVE_MAX} step="6" bind:value={reserve} />
          <small>{remplir(t.ordres.reserve_aide, { defaut: reserveDonnees })}</small>
        </label>
      </div>
      <div class="ligne-form">
        <label class="champ motif">
          <span>{t.ordres.motif}</span>
          <input type="text" maxlength="200" bind:value={motif} />
        </label>
        <label class="champ">
          <span>{t.ordres.duree}</span>
          <select bind:value={dureeH}>
            {#each DUREES_H as h (h)}<option value={h}>{remplir(t.ordres.heures, { h })}</option>{/each}
          </select>
        </label>
        <button type="button" class="poser" disabled={envoi} onclick={poser}>{t.ordres.poser}</button>
      </div>
      {#if refus}<p class="refus">{refus}</p>{/if}
      {#if pose}
        <p class="ok">
          {remplir(t.ordres.poses, { temps: duree(pose.expire_le - Math.floor(Date.now() / 1000)) })}{#if pose.bulletin_publie}
            {t.ordres.bulletin_publie}{/if}
        </p>
        {#each pose.corrections as c, i (i)}<p class="correction">{c}</p>{/each}
      {/if}
    </article>

    <GererEtat {vue} {planete} rapport={r} onfait={() => void lire(planete)} />

    <article class="cadre large">
      <h3>{t.bastions}</h3>
      <table>
        <thead>
          <tr>
            <th>{t.cols.bastion}</th>
            <th>{t.cols.etat}</th>
            <th>{t.cols.munitions}</th>
            <th>{t.cols.carburant}</th>
            <th>{t.cols.plaques}</th>
            <th>{t.cols.tourelles}</th>
            <th>{t.cols.a_sec}</th>
            <th>{t.cols.livre}</th>
          </tr>
        </thead>
        <tbody>
          {#each parUrgence as b (b.rang)}
            <tr class:tombe={b.tombe} class:urgent={!b.tombe && b.a_sec_h !== null && b.a_sec_h < A_SEC_ALERTE_H} class:repos={!b.en_service}>
              <td>{@render bastion(b.rang, b.nom)}{#if choisis.includes(b.rang)}<small>{' · '}{t.prioritaire}</small>{/if}</td>
              <td class="n">{b.tombe ? (b.infecte ? t.infecte : t.tombe) : `${nombre(b.etat_pct)} %`}</td>
              <td class="n">{poids(b.munitions_kg)}</td>
              <td class="n">{poids(b.carburant_kg)}</td>
              <td class="n">{nombre(b.plaques)}</td>
              <td class="n">{nombre(b.tourelles)}</td>
              <td class="n">{b.en_service ? aSecTexte(b.a_sec_h) : t.hors_front}</td>
              <td class="n">{poids(b.livre_24h_kg)}{#if b.livreurs_24h}<small> · {b.livreurs_24h}</small>{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </article>

    <div class="grille">
      <article class="cadre">
        <h3>{t.hordes_titre}</h3>
        {#if r.hordes_vues.length === 0}
          <p class="note">{t.aucune_horde}</p>
        {:else}
          <ul class="rangs">
            {#each r.hordes_vues.slice().sort((a, b) => a.arrivee_min - b.arrivee_min) as h, i (i)}
              <li>
                <span>{h.cible.startsWith('base:') || h.cible === 'colonie' ? t.une_colonie : nomStructure(h.cible)}</span>
                <span class="n">{remplir(t.horde_ligne, { n: h.unites, temps: duree(h.arrivee_min * 60) })}{h.aerienne ? ` · ${t.aerienne}` : ''}</span>
              </li>
            {/each}
          </ul>
        {/if}
        <p class="lab">{t.bilan}</p>
        <p class="bilan">
          {remplir(t.bilan_val, {
            hordes: r.bilan.hordes_arrivees,
            victoires: r.bilan.hordes_victorieuses,
            couvees: r.bilan.couvees_detruites,
            tombes: r.bilan.bastions_tombes,
            sabotages: r.bilan.sabotages,
          })}
        </p>
      </article>
      <article class="cadre">
        <h3>{remplir(t.flotte, { n: flotte.length })}</h3>
        {#if flotte.length === 0}
          <p class="note">{t.flotte_vide}</p>
        {:else}
          <ul class="rangs">
            {#each flotte as tr (tr.id)}
              <li>
                <span>{remplir(t.train, { n: tr.id })}</span>
                <span class="n">
                  {#if tr.vers && tr.arrivee_min !== null}{remplir(tr.vide ? t.train_vide : t.train_roule, { vers: nomLieu(tr.vers), temps: duree(tr.arrivee_min * 60) })}{:else}{remplir(t.train_gare, { lieu: nomLieu(tr.lieu) })}{/if}
                </span>
              </li>
            {/each}
          </ul>
        {/if}
      </article>
      <article class="cadre">
        <h3>{t.capitale}</h3>
        <ul class="rangs">
          {#each stockCapitale as [objet, q] (objet)}<li><span>{nomObjet(objet)}</span><span class="n">{nombre(q)}</span></li>{:else}<li class="note">{t.capitale_vide}</li>{/each}
        </ul>
      </article>
      <article class="cadre">
        <h3>{t.lois.titre}</h3>
        <ul class="rangs">
          <li><span>{t.lois.capitale}</span><span>{ateliers[r.lois.priorite_capitale] ?? '—'}</span></li>
          <li><span>{t.lois.front}</span><span>{secteurs[r.lois.front_prioritaire] ?? '—'}</span></li>
          <li><span>{t.lois.budget}</span><span>{nombre(r.lois.budget_front_pct)} %</span></li>
          <li><span>{t.lois.mobilisation}</span><span>{r.lois.mobilisation ? t.oui : t.non}</span></li>
        </ul>
        <p class="note">{t.lois.note}</p>
      </article>
    </div>
  {/if}
</section>

<style>
  .gouv {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 14px 14px 18px 18px;
  }
  .aide,
  .note {
    max-width: 860px;
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
  .note {
    color: #8fb0d3;
  }
  .planetes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .chiffres {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 10px;
  }
  .chiffres div {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 10px 14px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(8, 18, 32, 0.72);
  }
  .chiffres span,
  .lab,
  th {
    font-size: 11px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .chiffres b {
    font: 600 22px/1.1 var(--corps);
    color: #fff;
    font-variant-numeric: tabular-nums;
  }
  .chiffres small {
    font-size: 12px;
    font-weight: 400;
    color: #8fb0d3;
  }
  .cadre {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 16px 14px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(8, 18, 32, 0.72);
  }
  h3 {
    margin: 0;
    font: 600 15px/1.2 var(--corps);
    color: #fff;
  }
  .alertes {
    border-color: rgba(255, 107, 107, 0.5);
  }
  .alertes.calme {
    border-color: rgba(120, 190, 255, 0.18);
  }
  .alertes ul,
  .rangs {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .alertes li,
  .rangs li {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
    color: #e8f3ff;
  }
  .alertes li.grave span {
    color: #ff8b8b;
  }
  .ok {
    margin: 0;
    font-size: 13px;
    color: #7ee0a1;
  }
  .lab {
    margin: 4px 0 0;
  }
  .vigueur {
    margin: 0;
    font-size: 13px;
    color: #e8f3ff;
  }
  .vigueur em {
    color: #8fb0d3;
  }
  .puces {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .puce {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: transparent;
    color: #c9dbef;
    font: 13px var(--corps);
    cursor: pointer;
  }
  .puce.urgent {
    border-color: rgba(255, 107, 107, 0.55);
  }
  .puce.choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.14);
    color: #fff;
  }
  .puce b {
    min-width: 16px;
    text-align: center;
    color: #43d1ff;
  }
  .puce:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .champ {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 11px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  textarea,
  input,
  select {
    padding: 6px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 20, 0.8);
    color: #e8f3ff;
    font: 14px var(--corps);
    letter-spacing: 0;
    text-transform: none;
  }
  .ligne-form {
    display: flex;
    align-items: flex-end;
    gap: 10px;
  }
  .motif {
    flex: 1;
  }
  .poser {
    padding: 8px 18px;
    border: 1px solid #43d1ff;
    background: rgba(67, 209, 255, 0.16);
    color: #fff;
    font: 600 14px var(--corps);
    cursor: pointer;
  }
  .poser:disabled {
    opacity: 0.5;
  }
  .refus,
  .correction {
    margin: 0;
    font-size: 13px;
    color: #ffb547;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  th {
    padding: 4px 8px;
    text-align: right;
    font-weight: 400;
  }
  th:first-child,
  td:first-child {
    text-align: left;
  }
  td {
    padding: 5px 8px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    color: #e8f3ff;
  }
  td small {
    color: #8fb0d3;
  }
  .n {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  tr.urgent td {
    color: #ff8b8b;
  }
  tr.tombe td,
  tr.repos td {
    color: #6f8aa8;
  }
  .grille {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
  }
  .reglages {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
  }
  .reglages small {
    font-size: 12px;
    letter-spacing: 0;
    text-transform: none;
    color: #6f8aa8;
  }
  input[type='range'] {
    padding: 0;
    accent-color: #43d1ff;
  }
  .bilan {
    margin: 0;
    font-size: 13px;
    color: #c9dbef;
  }
</style>
