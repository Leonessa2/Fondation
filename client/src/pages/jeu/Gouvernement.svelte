<script lang="ts">
  import { nomMonnaie } from '../../lib/monnaie.svelte';
  // D1405 (Preda, 20/12, après l'audit du Gouvernement : « oui, commence ») : la page de qui mène le Gouvernement d'une
  // planète (COMPTES_GOUVERNEMENT). Le rapport du Gouvernement (D1177) à l'écran : les alertes d'abord (bastions à sec
  // sous 12 h, tombés, structures prises ou menacées), puis ses ordres (priorités, bulletin, durée : les mêmes bornes
  // que le SDK, D1179), les bastions, les hordes vues, la Capitale et les lois. Les règles jouent sans lui. D1406 : ses
  // réglages (seuil des Réparateurs, réserve de la Capitale), toute la flotte des trains d'État, et l'alerte quand une
  // structure tenue à la main reste sans geste. D1412 : la planète se choisit parmi celles qu'il mène, gestes compris.
  import { api } from '../../lib/api';
  import { jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { session } from '../../lib/etat.svelte';
  import { cheminBastion } from '../../lib/ecrans';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import { ui } from '../../lib/interface.svelte';
  import { voirStructureSurCarte } from '../../lib/lieu-carte';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import type { GestionStructure } from '../../types/GestionStructure';
  import type { OrdresGouvernement } from '../../types/OrdresGouvernement';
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
    choix = '';
    chantiers = [];
    toutes = false;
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

  // D1432 (audit, O5) : les Chantiers de ses structures ; « Gérer » ouvre le lieu sur sa ligne.
  let chantiers = $state<ChantierEtat[]>([]);
  let chantiersEnPanne = $state(false);
  let lus = $state(0);
  $effect(() => {
    const p = planete;
    void lus;
    api.chantiersEtat(p).then(
      (l) => {
        if (p !== planete) return;
        chantiers = l;
        chantiersEnPanne = false;
      },
      () => {
        if (p === planete) chantiersEnPanne = true;
      },
    );
  });
  /** Le lieu ouvert : `bastion:<rang>` ou l'id d'une structure ; vide, aucun. */
  let choix = $state('');
  const gerer = (id: string) => (choix = choix === id ? '' : id);
  function rendu(r: { gestion: GestionStructure; robots: number }) {
    chantiers = chantiers.map((c) => (c.id === choix ? { ...c, ...r } : c));
  }
  /** Depuis « À décider » : ouvre le lieu et y mène. */
  function allerGerer(id: string) {
    choix = id;
    requestAnimationFrame(() => document.getElementById(`lieu-${id}`)?.scrollIntoView({ block: 'center' }));
  }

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
  // D1432 (audit, O4) : ceux qu'on peut encore sauver d'abord ; les tombés à part, repliés.
  const parUrgence = $derived(
    (rapport?.bastions ?? []).slice().sort((a, b) => Number(a.tombe) - Number(b.tombe) || Number(b.en_service) - Number(a.en_service) || (a.a_sec_h ?? 1e9) - (b.a_sec_h ?? 1e9) || a.etat_pct - b.etat_pct),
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
  const tenus = $derived(new Set((rapport?.gerees ?? []).map((g) => g.id)));
  let voirTombes = $state(false);

  /** Les structures à Chantier : en danger, puis abîmées, puis les autres (repliées). */
  const structures = $derived(
    chantiers
      .filter((c) => !c.id.startsWith('bastion:'))
      .map((c) => {
        const s = rapport?.structures.find((x) => x.id === c.id);
        return { id: c.id, pct: s?.etat_pct ?? c.etat_pct, danger: s?.prise ? t.prise : s?.hors_service ? t.hors_service : s?.menacee ? t.menacee : '' };
      })
      .sort((a, b) => Number(b.danger !== '') - Number(a.danger !== '') || a.pct - b.pct),
  );
  let toutes = $state(false);
  const calmes = $derived(structures.filter((s) => s.danger === '' && s.pct >= 99.95 && !tenus.has(s.id) && s.id !== choix));
  const structuresVues = $derived(toutes ? structures : structures.filter((s) => !calmes.includes(s)));

  // D1432 (audit, O3) : « À décider », les plus urgents d'abord, chacun avec son geste s'il en a un : d'abord ce qu'on
  // peut encore sauver, les bastions déjà tombés en dernier.
  type Decision = { cle: string; id: string; rang: number | null; nom: string; texte: string; grave: boolean; geste: 'servir' | 'gerer' | null };
  const decisions = $derived.by((): Decision[] => {
    const servis = rapport?.ordres?.priorites ?? [];
    const gerable = (id: string) => chantiers.some((c) => c.id === id);
    return [
      ...aSec
        .slice()
        .sort((a, b) => (a.a_sec_h ?? 0) - (b.a_sec_h ?? 0))
        .map((b): Decision => ({
          cle: `sec:${b.rang}`,
          id: `bastion:${b.rang}`,
          rang: b.rang,
          nom: b.nom,
          texte: remplir(t.a_sec, { quand: aSecTexte(b.a_sec_h) }) + (servis.includes(b.rang) ? ` · ${t.deja_servi}` : ''),
          grave: true,
          geste: servis.includes(b.rang) ? 'gerer' : 'servir',
        })),
      // Menacée, elle se défend encore ; prise, elle est déjà perdue.
      ...enDanger.slice().sort((a, b) => Number(a.prise) - Number(b.prise) || Number(b.menacee) - Number(a.menacee)).map((s): Decision => ({
        cle: `danger:${s.id}`,
        id: s.id,
        rang: null,
        nom: nomStructure(s.id, jeu.planete),
        texte: `${s.prise ? t.prise : s.hors_service ? t.hors_service : t.menacee} · ${nombre(s.etat_pct)} %`,
        grave: false,
        geste: gerable(s.id) ? 'gerer' : null,
      })),
      ...oubliees.map((g): Decision => ({
        cle: `oubli:${g.id}`,
        id: g.id,
        rang: null,
        nom: nomLieu(g.id),
        texte: remplir(t.oubliee, { gerant: g.gerant, h: nombre(g.sans_geste_h), reprise: nombre(g.reprise_h) }),
        grave: false,
        geste: 'gerer',
      })),
      ...tombes.map((b): Decision => ({ cle: `tombe:${b.rang}`, id: `bastion:${b.rang}`, rang: b.rang, nom: b.nom, texte: b.infecte ? t.infecte : t.tombe, grave: true, geste: null })),
    ];
  });
  // D1441 (audit, O3) : qui mène le Gouvernement a aussi ses flottes : un lieu abîmé de sa planète, une de ses flottes de
  // Réparateurs libre, et la carte s'ouvre sur ce lieu pour l'y envoyer.
  const reparateur = jeu.catalogue?.capitale.ateliers_capitale.reparateurs.vaisseau;
  const reparatrice = $derived(
    planete === jeu.planete ? vue.etat.flottes.findIndex((f) => !f.chantier && !f.trajet && f.vaisseaux.some((v) => v.modele === reparateur)) : -1,
  );
  const abimes = $derived(
    new Set([
      ...(rapport?.structures ?? []).filter((s) => !s.prise && s.etat_pct < 99.95).map((s) => s.id),
      ...(rapport?.bastions ?? []).filter((b) => !b.tombe && b.etat_pct < 99.95).map((b) => `bastion:${b.rang}`),
    ]),
  );
  /** Combien de décisions se montrent d'abord. */
  const DECISIONS_VUES = 3;
  let toutDecider = $state(false);

  /** Ce que porte un train : « Munitions 2 t, Plaque 40 ». */
  const cargaison = (c: Record<string, number> | undefined) =>
    Object.entries(c ?? {})
      .filter(([, q]) => q > 0.5)
      .map(([o, q]) => `${nomObjet(o)} ${quantiteCourte(o, q)}`)
      .join(', ');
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

  function poser() {
    return envoyer({
      priorites: choisis,
      bulletin: bulletin.trim() ? bulletin.trim() : null,
      motif: motif.trim(),
      duree_s: dureeH * 3600,
      seuil_reparateurs_pct: seuil === seuilDonnees ? null : seuil,
      reserve_capitale_h: reserve === reserveDonnees ? null : reserve,
    });
  }
  /** D1432 (audit, O3) : d'un clic, ce bastion passe en tête de ceux que la Capitale sert ; le reste des ordres en
   *  vigueur ne change pas, et ils repartent pour la durée choisie. */
  function servirDabord(rang: number) {
    const o: Partial<OrdresGouvernement> = rapport?.ordres ?? {};
    return envoyer({
      priorites: [rang, ...(o.priorites ?? []).filter((r) => r !== rang)],
      bulletin: null,
      motif: o.motif ?? '',
      duree_s: dureeH * 3600,
      seuil_reparateurs_pct: o.seuil_reparateurs_pct ?? null,
      reserve_capitale_h: o.reserve_capitale_h ?? null,
    });
  }
  const plein = $derived((rapport?.ordres?.priorites ?? []).length >= PRIORITES_MAX);

  async function envoyer(ordres: Parameters<typeof api.poserOrdresGouvernement>[1]) {
    if (envoi) return;
    envoi = true;
    refus = '';
    pose = null;
    const p = planete;
    try {
      const garde = await api.poserOrdresGouvernement(p, ordres);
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

{#snippet gestion(r: RapportGouvernement)}
  <GererEtat {vue} {planete} rapport={r} {choix} {chantiers} onrendu={rendu} onfait={() => void lire(planete)} onstock={() => (lus += 1)} />
{/snippet}

{#snippet boutonGerer(id: string)}
  <button type="button" class="puce" class:choisi={choix === id} aria-expanded={choix === id} onclick={() => gerer(id)}>{choix === id ? t.main.fermer : t.main.gerer}</button>
{/snippet}

{#snippet ligneBastion(r: RapportGouvernement, b: RapportGouvernement['bastions'][number])}
  {@const id = `bastion:${b.rang}`}
  <tr id="lieu-{id}" class:tombe={b.tombe} class:urgent={!b.tombe && b.a_sec_h !== null && b.a_sec_h < A_SEC_ALERTE_H} class:repos={!b.en_service}>
    <td class="titre">{@render bastion(b.rang, b.nom)}{#if choisis.includes(b.rang)}<small>{' · '}{t.prioritaire}</small>{/if}{#if tenus.has(id)}<small>{' · '}{t.main.tenu}</small>{/if}</td>
    <td class="n" data-nom={t.cols.etat}>{b.tombe ? (b.infecte ? t.infecte : t.tombe) : `${nombre(b.etat_pct)} %`}</td>
    {#if !b.tombe}
      <td class="n" data-nom={t.cols.a_sec}>{b.en_service ? aSecTexte(b.a_sec_h) : t.hors_front}</td>
      <td class="n" data-nom={t.cols.munitions}>{poids(b.munitions_kg)}</td>
      <td class="n" data-nom={t.cols.carburant}>{poids(b.carburant_kg)}</td>
      <td class="n" data-nom={t.cols.plaques}>{nombre(b.plaques)}</td>
      <td class="n" data-nom={t.cols.tourelles}>{nombre(b.tourelles)}</td>
      <td class="n" data-nom={t.cols.livre}>{poids(b.livre_24h_kg)}{#if b.livreurs_24h}<small> · {b.livreurs_24h}</small>{/if}</td>
      <td class="n geste">{@render boutonGerer(id)}</td>
    {:else}
      <td colspan="5"></td>
      <td class="n" data-nom={t.cols.livre}>{poids(b.livre_24h_kg)}{#if b.livreurs_24h}<small> · {b.livreurs_24h}</small>{/if}</td>
      <td></td>
    {/if}
  </tr>
  {#if choix === id && !b.tombe}<tr class="ouvert"><td colspan="9">{@render gestion(r)}</td></tr>{/if}
{/snippet}

<section class="gouv" class:etroit={ui.etroit}>
  {#if planetes.length > 1}
    <div class="planetes" role="group" aria-label={t.planetes}>
      {#each planetes as p (p)}
        <button type="button" class="puce" class:choisi={p === planete} aria-pressed={p === planete} disabled={envoi} onclick={() => changer(p)}>{nomsPlanetes[p] ?? p}</button>
      {/each}
    </div>
  {/if}
  <p class="aide">{t.aide}</p>
  {#if erreur && !rapport}
    <p class="note" role="alert">{t.erreur}</p>
    <button type="button" class="poser seul" onclick={() => void lire(planete)}>{textes.jeu.reessayer}</button>
  {:else if !rapport}
    <p class="note">{t.charge}</p>
  {:else}
    {@const r = rapport}
    <div class="chiffres">
      <div><span>{t.tresor}</span><b>{nombre(r.tresor_tx)} <small>{nomMonnaie(planete)}</small></b></div>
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
          {#each toutDecider ? decisions : decisions.slice(0, DECISIONS_VUES) as d (d.cle)}
            <li class:grave={d.grave}>
              <b>{#if d.rang !== null}{@render bastion(d.rang, d.nom)}{:else}{d.nom}{/if}</b>
              <span>{d.texte}</span>
              <span class="gestes">
              {#if d.geste === 'servir' && d.rang !== null}
                {@const rang = d.rang}
                <button type="button" class="puce" disabled={envoi || plein} onclick={() => servirDabord(rang)}>{plein ? remplir(t.servis_plein, { max: PRIORITES_MAX }) : t.servir}</button>
              {:else if d.geste === 'gerer'}
                <button type="button" class="puce" onclick={() => allerGerer(d.id)}>{t.main.gerer}</button>
              {/if}
              {#if reparatrice >= 0 && abimes.has(d.id)}
                <button type="button" class="puce" onclick={() => voirStructureSurCarte(d.id, reparatrice)}>{t.envoyer_reparateurs}</button>
              {/if}
              </span>
            </li>
          {/each}
        </ul>
        {#if decisions.length > DECISIONS_VUES}
          <button type="button" class="puce plus" aria-expanded={toutDecider} onclick={() => (toutDecider = !toutDecider)}>
            {toutDecider ? t.replier : remplir(t.voir_autres, { n: decisions.length - DECISIONS_VUES })}
          </button>
        {/if}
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

    <article class="cadre large">
      <h3>{t.bastions}</h3>
      <p class="note">{t.main.aide}</p>
      <table>
        <thead>
          <tr>
            <th>{t.cols.bastion}</th>
            <th>{t.cols.etat}</th>
            <th>{t.cols.a_sec}</th>
            <th>{t.cols.munitions}</th>
            <th>{t.cols.carburant}</th>
            <th>{t.cols.plaques}</th>
            <th>{t.cols.tourelles}</th>
            <th>{t.cols.livre}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each parUrgence.filter((b) => !b.tombe) as b (b.rang)}{@render ligneBastion(r, b)}{/each}
          {#if voirTombes}{#each tombes as b (b.rang)}{@render ligneBastion(r, b)}{/each}{/if}
        </tbody>
      </table>
      {#if tombes.length > 0}
        <button type="button" class="puce plus" aria-expanded={voirTombes} onclick={() => (voirTombes = !voirTombes)}>
          {voirTombes ? t.replier : remplir(t.voir_tombes, { n: tombes.length })}
        </button>
      {/if}
    </article>

    <article class="cadre">
      <h3>{t.main.structures}</h3>
      {#if chantiersEnPanne && structures.length === 0}
        <p class="note" role="alert">{t.main.structures_erreur}</p>
        <button type="button" class="puce plus" onclick={() => (lus += 1)}>{textes.jeu.reessayer}</button>
      {:else}
        <ul class="structures">
          {#each structuresVues as s (s.id)}
            <li id="lieu-{s.id}">
              <b>{nomStructure(s.id, jeu.planete)}{#if tenus.has(s.id)}<small>{' · '}{t.main.tenu}</small>{/if}</b>
              <span class="danger">{s.danger}</span>
              <span class="n">{nombre(s.pct)} %</span>
              {@render boutonGerer(s.id)}
              {#if choix === s.id}<div class="ouvert">{@render gestion(r)}</div>{/if}
            </li>
          {/each}
        </ul>
        {#if calmes.length > 0}
          <button type="button" class="puce plus" aria-expanded={toutes} onclick={() => (toutes = !toutes)}>
            {toutes ? t.replier : remplir(t.main.structures_calmes, { n: calmes.length })}
          </button>
        {/if}
      {/if}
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
                <span>{h.cible.startsWith('base:') || h.cible === 'colonie' ? t.une_colonie : nomStructure(h.cible, jeu.planete)}</span>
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
                  {#if tr.vers && tr.arrivee_min !== null}{remplir(tr.vide ? t.train_vide : t.train_roule, { de: nomLieu(tr.lieu), vers: nomLieu(tr.vers), temps: duree(tr.arrivee_min * 60) })}{:else}{remplir(t.train_gare, { lieu: nomLieu(tr.lieu) })}{/if}
                  {#if cargaison(tr.contenu)}<small>{cargaison(tr.contenu)}</small>{/if}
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
  .alertes li {
    display: grid;
    grid-template-columns: minmax(130px, 1fr) minmax(0, 2fr) minmax(270px, auto);
    align-items: center;
    gap: 4px 12px;
    min-height: 34px;
    font-size: 13px;
    color: #e8f3ff;
  }
  .alertes .gestes {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .alertes li b {
    font-weight: 600;
  }
  .plus {
    align-self: flex-start;
  }
  .poser.seul {
    align-self: flex-start;
  }
  .structures {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .structures li {
    display: grid;
    grid-template-columns: minmax(150px, 1fr) minmax(0, 2fr) 70px auto;
    align-items: center;
    gap: 4px 12px;
    padding: 4px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 13px;
    color: #e8f3ff;
  }
  .structures b {
    font-weight: 600;
  }
  .structures small {
    color: #8fb0d3;
  }
  .structures .danger {
    color: #ff8b8b;
  }
  .structures .ouvert {
    grid-column: 1 / -1;
  }
  .rangs .n small {
    display: block;
    color: #8fb0d3;
  }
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
  td.n {
    white-space: nowrap;
  }
  .alertes li .puce {
    justify-content: center;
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
  /* --- Téléphone (audit, O6) : une carte par bastion, ses cases à deux par ligne --- */
  .etroit.gouv {
    padding: 8px 10px 18px;
  }
  .etroit .chiffres {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .etroit .grille,
  .etroit .reglages {
    grid-template-columns: minmax(0, 1fr);
  }
  .etroit .cadre {
    padding: 12px;
  }
  .etroit .ligne-form {
    flex-direction: column;
    align-items: stretch;
  }
  .etroit .puce,
  .etroit .poser {
    min-height: 44px;
    justify-content: center;
  }
  .etroit input,
  .etroit select,
  .etroit textarea {
    min-height: 44px;
    font-size: 16px;
  }
  .etroit .champ,
  .etroit .lab,
  .etroit .chiffres span {
    font-size: 12px;
  }
  .etroit .alertes li {
    grid-template-columns: minmax(0, 1fr);
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .etroit .alertes li :global(a),
  .etroit td.titre :global(a) {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
  }
  .etroit .structures li {
    grid-template-columns: minmax(0, 1fr) auto auto;
  }
  .etroit .structures .danger {
    grid-column: 1 / -1;
    order: 1;
  }
  .etroit .structures .danger:empty {
    display: none;
  }
  .etroit .structures .ouvert {
    order: 2;
  }
  .etroit table,
  .etroit tbody {
    display: block;
  }
  .etroit thead {
    display: none;
  }
  .etroit tr {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px 14px;
    padding: 8px 0 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.22);
  }
  .etroit tr.ouvert {
    display: block;
    border-top: 0;
    padding-top: 0;
  }
  .etroit td {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 2px 0;
    border-top: 0;
  }
  .etroit tr.ouvert td {
    display: block;
  }
  .etroit td:empty {
    display: none;
  }
  .etroit td[data-nom]::before {
    content: attr(data-nom);
    color: #8fb0d3;
  }
  .etroit td.titre,
  .etroit td.geste {
    grid-column: 1 / -1;
    justify-content: flex-start;
    align-items: center;
    font-size: 15px;
  }
  .etroit td.geste .puce {
    flex: 1;
  }
  .bilan {
    margin: 0;
    font-size: 13px;
    color: #c9dbef;
  }
  @media (max-width: 900px) {
    td small,
    .chiffres b small {
      font-size: 12px;
    }
  }
</style>
