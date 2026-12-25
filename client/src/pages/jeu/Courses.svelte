<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Les courses (D950, cadre D948). D1864 : côté colon au Chantier (PageColis), côté Logistic à la Gare, sous ses tournées. L'expéditeur porte un colis prêt à la gare la plus proche (un cargo de
  // son Quai) et paie selon l'urgence ; il choisit la gare d'arrivée, qui peut retirer (modifiable jusqu'au bout) et à
  // qui la confier. Un Logistic la prend si son train la livre dans le délai ; sinon le service public. Arrivé, le
  // colis attend en gare qu'un ayant droit le fasse chercher ; au bout du délai, il part à la seconde main.
  import { api } from '../../lib/api';
  import { estA, nomFlotte } from '../../lib/flottes';
  import { demander, jeu } from '../../lib/base.svelte';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { Colis } from '../../types/Colis';
  import type { Courses } from '../../types/Courses';
  import type { CourseVue } from '../../types/CourseVue';
  import type { ReponseBase } from '../../types/ReponseBase';
  import type { VueBase } from '../../types/VueBase';

  let { vue, tic = 0, changer = () => {}, cote }: { vue: VueBase; tic?: number; changer?: () => void; cote: 'colon' | 'logistic' } = $props();
  const t = textes.jeu.courses;
  const ligues = textes.jeu.ligues.liste as Record<string, { nom: string }>;
  const regles = jeu.catalogue!.ligues.courses;

  let donnees = $state<Courses | null>(null);
  let prets = $state<Colis[]>([]);
  function charger() {
    api
      .courses()
      .then((r) => (donnees = r))
      .catch(() => (donnees = null));
    api
      .colis()
      .then((r) => (prets = r.colis.filter((c) => c.etat === 'pret' && c.lieu === 'base')))
      .catch(() => (prets = []));
  }
  $effect(() => {
    void tic;
    charger();
  });
  async function faire(appel: () => Promise<ReponseBase>, message: string) {
    if (await demander(appel, message)) {
      charger();
      changer();
    }
  }

  const maintenant = $derived(vue.maintenant);
  const train = $derived(vue.etat.train ?? null);
  const toutes = $derived(donnees?.courses ?? []);
  const miennes = $derived(toutes.filter((c) => c.de_moi));
  const aPrendre = $derived(toutes.filter((c) => c.etat === 'ouverte' && !c.de_moi && !c.par_moi));
  const livraisons = $derived(toutes.filter((c) => c.par_moi && !c.de_moi));
  const aRetirer = $derived(toutes.filter((c) => c.pour_moi && !c.de_moi));
  const gares = $derived(
    (donnees?.gares ?? []).filter((g) => g !== donnees?.gare).sort((a, b) => nomStructure(a).localeCompare(nomStructure(b), 'fr', { numeric: true })),
  );

  // Le formulaire d'expédition.
  let colis = $state('');
  let vers = $state('');
  let urgence = $state(regles.urgences[1]?.id ?? regles.urgences[0]?.id ?? '');
  let retrait = $state('moi');
  let colon = $state('');
  let ligue = $state('logistic');
  let confier = $state<'tous' | 'un' | 'public'>('tous');
  let logisticien = $state('');
  // D959 : une flotte de la base, libre, porte le colis à la gare.
  const flottesLibres = $derived(
    vue.etat.flottes
      .map((f, numero) => ({ f, numero }))
      .filter(({ f }) => estA(f, vue.base) && !f.colis),
  );
  let flotte = $state(-1);
  $effect(() => {
    if (!flottesLibres.some((x) => x.numero === flotte)) flotte = flottesLibres[0]?.numero ?? -1;
  });
  $effect(() => {
    if (!prets.some((c) => c.id === colis)) colis = prets[0]?.id ?? '';
  });
  $effect(() => {
    if (vers === '' || !gares.includes(vers)) vers = gares[0] ?? '';
  });
  const choisie = $derived(regles.urgences.find((u) => u.id === urgence));
  const pretExpedier = $derived(
    colis !== '' &&
      vers !== '' &&
      choisie !== undefined &&
      flotte >= 0 &&
      vue.etat.tx >= choisie.prix_tx &&
      (retrait !== 'colon' || colon !== '') &&
      (confier !== 'un' || logisticien !== ''),
  );
  function expedier() {
    void faire(
      () =>
        api.expedierCourse({
          colis,
          urgence,
          gare_arrivee: vers,
          retrait,
          retrait_colon: retrait === 'colon' ? colon : undefined,
          retrait_ligue: retrait === 'ligue' ? ligue : undefined,
          reserve_a: confier === 'un' ? logisticien : undefined,
          service_public: confier === 'public',
          flotte,
        }),
      remplir(t.expedie, { gare: nomStructure(vers) }),
    );
  }

  // Changer qui peut retirer, sur une de ses courses.
  let enCours = $state<string | null>(null);
  let nouveau = $state('moi');
  let nouveauColon = $state('');
  let nouvelleLigue = $state('logistic');
  function changerRetrait(c: CourseVue) {
    void faire(
      () =>
        api.retraitCourse({
          course: c.id,
          retrait: nouveau,
          retrait_colon: nouveau === 'colon' ? nouveauColon : undefined,
          retrait_ligue: nouveau === 'ligue' ? nouvelleLigue : undefined,
        }),
      t.retrait_change,
    ).then(() => (enCours = null));
  }

  const reste = (fin: number | null) => duree(Math.max(0, (fin ?? maintenant) - maintenant));
  const nomUrgence = (id: string) => (t.urgences as Record<string, string>)[id] ?? id;
  function quiRetire(c: CourseVue): string {
    if (c.retrait === 'colon') return c.retrait_colon ?? '';
    if (c.retrait === 'ligue') return remplir(t.qui.ligue_de, { ligue: ligues[c.retrait_ligue ?? '']?.nom ?? '' });
    return (t.qui as Record<string, string>)[c.retrait] ?? c.retrait;
  }
  function etatDe(c: CourseVue): string {
    switch (c.etat) {
      case 'depot':
        // D959 : sa flotte la porte ; l'heure n'est connue qu'au dépôt.
        return c.depose_le > maintenant + 365 * 86_400 ? t.etats.depot_flotte : remplir(t.etats.depot, { temps: reste(c.depose_le) });
      case 'ouverte':
        return remplir(c.reserve_a ? t.etats.ouverte_reservee : t.etats.ouverte, {
          temps: reste(c.limite_prise),
          qui: c.reserve_a ?? '',
        });
      case 'prise':
        return remplir(t.etats.prise, { qui: c.transporteur ?? '', temps: reste(c.arrivee) });
      case 'public':
        return remplir(t.etats.public, { temps: reste(c.arrivee) });
      case 'arrivee':
        return remplir(t.etats.arrivee, { gare: nomStructure(c.gare_arrivee), temps: reste(c.limite_retrait) });
      case 'annulee':
        return remplir(t.etats.annulee, { gare: nomStructure(c.gare_depart), temps: reste(c.limite_retrait) });
      default:
        return (t.etats as Record<string, string>)[c.etat] ?? c.etat;
    }
  }
</script>

{#snippet entete(c: CourseVue)}
  <div class="quoi">
    <b>{remplir(t.nom, { code: c.colis })} · {poids(c.poids_kg)} · {nomUrgence(c.urgence)} · {nombre(c.prix_tx)} {monnaie.sigle}</b>
    <span>{nomStructure(c.gare_depart)} → {nomStructure(c.gare_arrivee)}{c.expediteur && !c.de_moi ? ` · ${remplir(t.de, { qui: c.expediteur })}` : ''}</span>
    <span>{remplir(t.retire_par, { qui: quiRetire(c) })}</span>
    <span class="etat">{etatDe(c)}</span>
  </div>
{/snippet}

{#snippet choixRetrait(valeur: string, poser: (v: string) => void, valColon: string, poserColon: (v: string) => void, valLigue: string, poserLigue: (v: string) => void)}
  <label>
    {t.retrait}
    <select value={valeur} onchange={(e) => poser(e.currentTarget.value)}>
      {#each ['moi', 'colon', 'planete', 'ligue'] as r (r)}<option value={r}>{(t.qui as Record<string, string>)[r]}</option>{/each}
    </select>
  </label>
  {#if valeur === 'colon'}
    <label>
      {t.colon}
      <select value={valColon} onchange={(e) => poserColon(e.currentTarget.value)}>
        <option value="" disabled>{t.choisir}</option>
        {#each donnees?.colons ?? [] as c (c)}<option value={c}>{c}</option>{/each}
      </select>
    </label>
  {:else if valeur === 'ligue'}
    <label>
      {t.ligue}
      <select value={valLigue} onchange={(e) => poserLigue(e.currentTarget.value)}>
        {#each Object.entries(ligues) as [id, l] (id)}<option value={id}>{l.nom}</option>{/each}
      </select>
    </label>
  {/if}
{/snippet}

{#if cote === 'colon' && (prets.length > 0 || miennes.length > 0 || aRetirer.length > 0)}
<div class="bloc courses">
  <h4>{t.titre}</h4>
  {#if prets.length > 0}
    <div class="formulaire">
      <label>
        {t.colis}
        <select bind:value={colis}>
          {#each prets as c (c.id)}<option value={c.id}>{remplir(t.nom, { code: c.id.slice(0, 6).toUpperCase() })} · {poids(c.poids_kg)}</option>{/each}
        </select>
      </label>
      <label>
        {t.flotte}
        <select bind:value={flotte}>
          {#if flottesLibres.length === 0}<option value={-1} disabled>{t.sans_flotte}</option>{/if}
          {#each flottesLibres as x (x.numero)}<option value={x.numero}>{nomFlotte(vue, x.numero)}</option>{/each}
        </select>
      </label>
      <label>
        {t.vers}
        <select bind:value={vers}>
          {#each gares as g (g)}<option value={g}>{nomStructure(g)}</option>{/each}
        </select>
      </label>
      {@render choixRetrait(retrait, (v) => (retrait = v), colon, (v) => (colon = v), ligue, (v) => (ligue = v))}
      <label>
        {t.confier}
        <select bind:value={confier}>
          <option value="tous">{t.confier_tous}</option>
          <option value="un" disabled={(donnees?.logisticiens.length ?? 0) === 0}>{t.confier_un}</option>
          <option value="public">{t.confier_public}</option>
        </select>
      </label>
      {#if confier === 'un'}
        <label>
          {t.logisticien}
          <select bind:value={logisticien}>
            <option value="" disabled>{t.choisir}</option>
            {#each donnees?.logisticiens ?? [] as l (l)}<option value={l}>{l}</option>{/each}
          </select>
        </label>
      {/if}
    </div>
    <div class="urgences" role="group" aria-label={t.urgence}>
      {#each regles.urgences as u (u.id)}
        <button class="btn sm" aria-pressed={urgence === u.id} onclick={() => (urgence = u.id)}>
          {nomUrgence(u.id)} · {nombre(u.prix_tx)} {monnaie.sigle}
        </button>
      {/each}
    </div>
    {#if choisie}
      <p class="note">
        {remplir(confier === 'public' ? t.delais_public : t.delais, {
          prise: duree(choisie.prise_h * 3600),
          livraison: duree(choisie.livraison_h * 3600),
          retrait: duree(regles.retrait_h * 3600),
        })}
      </p>
    {/if}
    <button class="btn plein" disabled={jeu.occupe || !pretExpedier} onclick={expedier}>
      {remplir(t.expedier, { tx: nombre(choisie?.prix_tx ?? 0) })}
    </button>
  {/if}

  {#if miennes.length > 0}
    <h5>{remplir(t.miennes, { n: miennes.length })}</h5>
    <ul>
      {#each miennes as c (c.id)}
        <li>
          {@render entete(c)}
          <div class="boutons">
            {#if c.etat === 'ouverte'}
              <button class="btn sm" disabled={jeu.occupe} onclick={() => void faire(() => api.annulerCourse({ course: c.id }), t.annulee)}>{t.annuler}</button>
            {/if}
            {#if c.pour_moi}
              <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void faire(() => api.retirerCourse({ course: c.id }), t.retiree)}>{t.faire_chercher}</button>
            {/if}
            {#if ['depot', 'ouverte', 'prise', 'public', 'arrivee'].includes(c.etat)}
              <button class="btn sm" aria-expanded={enCours === c.id} onclick={() => {
                enCours = enCours === c.id ? null : c.id;
                nouveau = c.retrait;
              }}>{t.changer}</button>
            {/if}
          </div>
          {#if enCours === c.id}
            <div class="formulaire large">
              {@render choixRetrait(nouveau, (v) => (nouveau = v), nouveauColon, (v) => (nouveauColon = v), nouvelleLigue, (v) => (nouvelleLigue = v))}
              <button class="btn sm plein" disabled={jeu.occupe || (nouveau === 'colon' && nouveauColon === '')} onclick={() => changerRetrait(c)}>{t.valider}</button>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if aRetirer.length > 0}
    <h5>{remplir(t.a_retirer, { n: aRetirer.length })}</h5>
    <ul>
      {#each aRetirer as c (c.id)}
        <li>
          {@render entete(c)}
          <div class="boutons">
            <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void faire(() => api.retirerCourse({ course: c.id }), t.retiree)}>{t.faire_chercher}</button>
          </div>
        </li>
      {/each}
    </ul>
  {/if}

</div>
{:else if cote === 'logistic' && (aPrendre.length > 0 || livraisons.length > 0)}
<div class="bloc courses">
    {#if aPrendre.length > 0}
      <h4>{remplir(t.a_prendre, { n: aPrendre.length })}</h4>
      <ul>
        {#each aPrendre as c (c.id)}
          <li>
            {@render entete(c)}
            <div class="boutons">
              {#if c.peage_estime === null}
                <!-- D953 : aucune route de lignes ouvertes (Superviseurs trop abîmés). -->
                <span class="paye">{t.ligne_coupee}</span>
              {:else}
                <span class="paye">{c.peage_estime > 0 ? remplir(t.peage, { tx: nombre(c.peage_estime) }) : t.sans_peage}</span>
                <button class="btn sm plein" disabled={jeu.occupe || train === null} onclick={() => void faire(() => api.prendreCourse({ course: c.id }), remplir(t.prise, { tx: nombre(c.prix_tx) }))}>
                  {remplir(t.prendre, { tx: nombre(c.prix_tx) })}
                </button>
              {/if}
            </div>
          </li>
        {/each}
      </ul>
      {#if train === null}<p class="note">{t.sans_train}</p>{/if}
    {/if}
    {#if livraisons.length > 0}
      <h5>{remplir(t.livraisons, { n: livraisons.length })}</h5>
      <ul>
        {#each livraisons as c (c.id)}
          <li>
            {@render entete(c)}
            <span class="paye">
              {c.paye ? t.paye : c.etat === 'prise' ? t.a_livrer : t.paye_bientot}{c.peage_tx > 0 ? ` · ${remplir(t.peage_paye, { tx: nombre(c.peage_tx) })}` : ''}
            </span>
          </li>
        {/each}
      </ul>
    {/if}
</div>
{/if}

<style>
  .bloc {
    display: grid;
    gap: 8px;
    padding: 10px 12px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.15);
    border-left: 3px solid #9d6bff;
  }
  h4,
  h5 {
    margin: 0;
    font: 700 13px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  h5 {
    margin-top: 6px;
    color: #c4a6ff;
  }
  .note {
    margin: 0;
    color: #8fb0d3;
    font-size: 13px;
    line-height: 1.45;
  }
  .formulaire {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 8px;
  }
  .formulaire.large {
    grid-column: 1 / -1;
    align-items: end;
  }
  label {
    display: grid;
    gap: 3px;
    font-size: 12px;
    color: #8fb0d3;
  }
  select {
    padding: 6px 8px;
    color: #e6f0ff;
    background: rgba(4, 10, 20, 0.8);
    border: 1px solid rgba(120, 190, 255, 0.25);
    font: inherit;
  }
  @media (max-width: 900px) {
    select,
    .boutons .btn,
    .urgences .btn {
      min-height: 44px;
    }
    select {
      font-size: 16px;
    }
  }
  .urgences {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .urgences .btn[aria-pressed='true'] {
    color: #04101e;
    background: #43d1ff;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 6px 10px;
    padding: 8px 0;
    border-top: 1px solid rgba(157, 107, 255, 0.25);
  }
  .quoi {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .quoi span {
    font-size: 12px;
    opacity: 0.85;
  }
  .etat,
  .paye {
    color: #c4a6ff;
  }
  .boutons {
    display: flex;
    gap: 6px;
    align-items: start;
    flex-wrap: wrap;
    justify-content: end;
  }
</style>
