<script lang="ts">
  // La bourse de fret et le train de la ligue Logistic, au Quai (D945). Les Superviseurs sont des gares : un colon
  // dépose un envoi pour un autre colon (la marchandise quitte l'Entrepôt, le prix offert est payé d'avance) ; un
  // Logistic le prend avec son train et touche le prix ; personne ne l'a pris dans le délai : les Superviseurs le
  // finissent. Arrivé, l'envoi attend à la gare du destinataire, qui le fait chercher (un cargo, un Quai).
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { agir, demander, fiche, jeu, libelleQuantite, nomObjet } from '../../lib/base.svelte';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { bastions, etatBastion, place, prime } from '../../lib/front';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { EnvoiFret } from '../../types/EnvoiFret';
  import type { Fret } from '../../types/Fret';
  import type { Lignes } from '../../types/Lignes';
  import type { VueBase } from '../../types/VueBase';
  import ColisQuai from './Colis.svelte';
  import CoursesQuai from './Courses.svelte';
  import ImageObjet from './ImageObjet.svelte';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.fret;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.ligues.train;

  let bourse = $state<Fret | null>(null);
  // D950 : colis et courses se rechargent ensemble.
  let tic = $state(0);
  function charger() {
    api
      .fret()
      .then((r) => (bourse = r))
      .catch(() => (bourse = null));
  }
  onMount(charger);

  // D953 : les lignes des Superviseurs de la planète (coupées par les sabotages) et l'abonnement du Logistic.
  const rl = catalogue.ligues.lignes;
  let lignes = $state<Lignes | null>(null);
  function chargerLignes() {
    api
      .lignes()
      .then((r) => (lignes = r))
      .catch(() => (lignes = null));
  }
  onMount(() => {
    if (vue.etat.ligue === 'logistic') chargerLignes();
  });
  const etatLignes = $derived.by(() => {
    const s = lignes?.superviseurs ?? [];
    return {
      total: s.length,
      ouverts: s.filter((x) => x.ouvertes > 0).length,
      coupes: s.filter((x) => x.ouvertes === 0).length,
      abimes: s.filter((x) => x.ouvertes > 0 && x.ouvertes < x.totales).length,
      capitale: s.reduce((n, x) => n + x.capitale, 0),
    };
  });
  const abonneJusqu = $derived(vue.etat.abonnement_lignes ?? 0);
  async function abonner() {
    if (await demander(() => api.abonnerLignes(), t.abonne)) chargerLignes();
  }

  const logistic = $derived(vue.etat.ligue === 'logistic');
  const train = $derived(vue.etat.train ?? null);
  const maintenant = $derived(vue.maintenant);
  const capacite = $derived(train ? train.wagons * regles.wagon_kg : 0);
  const enStockN = (o: string) => (vue.etat.entrepot as Record<string, number>)[o] ?? 0;
  // D951 : le train est fait d'un châssis train et d'un moteur rail (ou d'une ancienne locomotive).
  const pieces = $derived(
    (enStockN(regles.chassis) >= 1 && enStockN(regles.moteur) >= 1) || enStockN(regles.locomotive) >= 1,
  );
  // D951 : sa vitesse selon sa charge (ses tourelles comptent).
  // D952 : ses munitions à bord comptent aussi.
  const poidsTourelles = $derived(
    (train?.tourelles ?? []).reduce((s, o) => s + (fiche(o)?.poids_kg ?? 0), 0) +
      Object.entries(train?.munitions ?? {}).reduce((s, [o, kg]) => s + (kg as number) * (fiche(o)?.poids_kg ?? 1), 0),
  );
  const vitesse = (kg: number) =>
    regles.vitesse_kmh * (1 - (regles.charge_pct / 100) * Math.min(1, (kg + poidsTourelles) / Math.max(1, capacite)));
  const tourellesStock = $derived(
    Object.entries(vue.etat.entrepot as Record<string, number>)
      .filter(([o, n]) => o.startsWith('tourelle_') && n >= 1)
      .map(([o]) => o)
      .sort((a, b) => nomObjet(a).localeCompare(nomObjet(b))),
  );
  let tourelle = $state('');
  // D952 : les munitions à bord, pour les tourelles du train.
  const sortesMunitions = catalogue.flottes.tourelles.famille.map((f) => `munitions_${f.id}`);
  let munition = $state(sortesMunitions[0] ?? '');
  let kgMunition = $state(0);
  const aBord = $derived(Object.entries(train?.munitions ?? {}) as [string, number][]);
  const totalABord = $derived(aBord.reduce((s, [, kg]) => s + kg, 0));
  /** Le champ prend ce qui est à bord quand on choisit une munition, pas à chaque rafraîchissement de la base. */
  function choisirMunition(o: string) {
    munition = o;
    kgMunition = (train?.munitions as Record<string, number> | undefined)?.[o] ?? 0;
  }
  $effect(() => {
    if (!tourellesStock.includes(tourelle)) tourelle = tourellesStock[0] ?? '';
  });

  const envois = $derived(bourse?.envois ?? []);
  const ouverts = $derived(envois.filter((e) => e.arrivee === null && !e.de_moi && e.limite > maintenant));
  const pourMoi = $derived(envois.filter((e) => e.pour_moi));
  const miens = $derived(envois.filter((e) => e.de_moi && !e.pour_moi));
  const courses = $derived(envois.filter((e) => e.par_moi && !e.de_moi && (e.arrivee ?? 0) > maintenant));

  /** Un marché surveillé comme le Comptoir : ni humains, ni équipage, ni contrebande. */
  const interdit = (o: string) =>
    !fiche(o) ||
    o === 'humain' ||
    o === 'survivant' ||
    fiche(o)?.categorie === 'equipage' ||
    catalogue.marche_noir.article.some((a) => a.prohibe && a.objet === o);
  const aEnvoyer = $derived(
    Object.entries(vue.etat.entrepot as Record<string, number>)
      .filter(([o, q]) => q > 0 && !interdit(o))
      .map(([o]) => o)
      .sort((a, b) => nomObjet(a).localeCompare(nomObjet(b))),
  );

  let wagons = $state(1);
  const fiches = $derived(bastions());
  /** La place libre de chaque dépôt (munitions et carburant, kg) : le nom de la liste la dit. */
  const libres = $derived(fiches.map((_, rang) => place(etatBastion(vue, rang, maintenant), rang)));
  // D947 (retiré par D950) : les envois déjà faits pour un bastion s'affichent encore à son nom.
  const nomPour = (e: EnvoiFret) =>
    e.bastion != null ? remplir(t.pour_bastion, { nom: fiches[e.bastion]?.nom ?? '' }) : e.destinataire;

  // D946 : le train ravitaille un bastion depuis l'Entrepôt.
  let bastion = $state(0);
  let munitions = $state(0);
  let carburant = $state(0);
  let plaques = $state(0);
  const placeLibre = $derived(libres[bastion] ?? [0, 0, 0]);
  // Au départ, le bastion qui a le plus de place.
  let choisiBastion = false;
  $effect(() => {
    if (choisiBastion || libres.length === 0) return;
    choisiBastion = true;
    let mieux = 0;
    libres.forEach((p, rang) => {
      if (p[0] + p[1] > libres[mieux][0] + libres[mieux][1]) mieux = rang;
    });
    bastion = mieux;
  });
  const poidsBastion = $derived(munitions + carburant + plaques * (fiche('plaque')?.poids_kg ?? 0));
  const primeBastion = $derived(prime(munitions, carburant, plaques).tx);
  const bastionOk = $derived(
    train !== null &&
      munitions + carburant + plaques > 0 &&
      munitions <= Math.min(enStockN('munitions'), placeLibre[0]) + 1e-6 &&
      carburant <= Math.min(enStockN('carburant'), placeLibre[1]) + 1e-6 &&
      plaques <= Math.min(enStockN('plaque'), placeLibre[2]) + 1e-6 &&
      Number.isInteger(plaques) &&
      poidsBastion <= capacite + 1e-6,
  );
  /** Remplit chaque case de ce qui tient : le stock, la place au dépôt et celle du train. */
  function remplirBastion() {
    let reste = capacite;
    munitions = Math.max(0, Math.floor(Math.min(enStockN('munitions'), placeLibre[0], reste)));
    reste -= munitions;
    carburant = Math.max(0, Math.floor(Math.min(enStockN('carburant'), placeLibre[1], reste)));
    reste -= carburant;
    const pp = fiche('plaque')?.poids_kg ?? 1;
    plaques = Math.max(0, Math.floor(Math.min(enStockN('plaque'), placeLibre[2], reste / pp)));
  }
  async function ravitailler() {
    const ok = await agir(
      { type: 'ravitailler_bastion_train', bastion, munitions_kg: munitions, carburant_kg: carburant, plaques },
      remplir(t.bastion_parti, { nom: fiches[bastion]?.nom ?? '' }),
    );
    if (ok) {
      munitions = 0;
      carburant = 0;
      plaques = 0;
    }
  }

  function etat(e: EnvoiFret): string {
    if (e.arrivee === null) return remplir(t.a_la_bourse, { temps: duree(Math.max(0, e.limite - maintenant)) });
    const qui = e.par_etat ? t.superviseurs : (e.transporteur ?? '');
    if (e.arrivee > maintenant) return remplir(t.en_route, { qui, temps: duree(e.arrivee - maintenant) });
    return remplir(t.en_gare, { gare: nomStructure(e.gare_arrivee) });
  }

  async function annuler(e: EnvoiFret) {
    if (await demander(() => api.annulerFret({ envoi: e.id }), t.annule)) charger();
  }
  async function prendre(e: EnvoiFret) {
    const ok = await demander(
      () => api.prendreFret({ envoi: e.id }),
      remplir(t.pris, { quoi: libelleQuantite(e.objet, e.quantite), tx: nombre(e.prix_tx) }),
    );
    if (ok) charger();
  }
  async function retirer(e: EnvoiFret) {
    const ok = await demander(
      () => api.retirerFret({ envoi: e.id }),
      remplir(t.retire, { quoi: libelleQuantite(e.objet, e.quantite) }),
    );
    if (ok) charger();
  }
</script>

{#snippet ligne(e: EnvoiFret, bouton: import('svelte').Snippet | null)}
  <li class:mien={e.de_moi} class:pour={e.pour_moi}>
    <ImageObjet objet={e.objet} />
    <div class="quoi">
      <b>{libelleQuantite(e.objet, e.quantite)} · {poids(e.poids_kg)}</b>
      <span>{nomStructure(e.gare_depart)} → {nomStructure(e.gare_arrivee)}</span>
      <span>{remplir(t.de_a, { de: e.expediteur, a: nomPour(e) })}{e.prix_tx > 0 ? ` · ${nombre(e.prix_tx)} TX` : ''}</span>
      <span class="etat">{etat(e)}</span>
    </div>
    {#if bouton}{@render bouton()}{/if}
  </li>
{/snippet}

<section class="fret" aria-label={t.titre}>
  <!-- D965 : plus de titre « Fret · gares des Superviseurs » au Quai (demande de Jonathan) ; les blocs restent. -->

  {#if logistic}
    <div class="bloc train">
      <h4>{t.train}</h4>
      {#if train === null}
        <p>
          {remplir(t.sans_train, {
            chassis: nombre(enStockN(regles.chassis)),
            moteur: nombre(enStockN(regles.moteur)),
            wagons: nombre(enStockN(regles.wagon)),
          })}
          {#if enStockN(regles.locomotive) >= 1}{remplir(t.ancienne_locomotive, { n: nombre(enStockN(regles.locomotive)) })}{/if}
        </p>
        <p class="note">{t.emplacement}</p>
        <div class="rangee">
          <label>{t.wagons} <input type="number" min="1" max={regles.wagons_max} bind:value={wagons} /></label>
          <button
            class="btn plein"
            disabled={jeu.occupe || !pieces || enStockN(regles.wagon) < wagons}
            onclick={() => void agir({ type: 'mettre_train_en_service', wagons }, t.en_service)}
          >
            {t.mettre_en_service}
          </button>
        </div>
      {:else}
        <p>
          {remplir(train.libre_a > maintenant ? t.train_route : t.train_gare, {
            gare: nomStructure(train.gare),
            temps: duree(Math.max(0, train.libre_a - maintenant)),
          })}
          · {remplir(t.capacite, { wagons: train.wagons, kg: poids(capacite) })}
          <!-- D1172 : son réservoir, rempli à chaque Métropole où il s'arrête. -->
          · {remplir(t.reservoir, { kg: poids(train.carburant_kg ?? regles.reservoir_kg), max: poids(regles.reservoir_kg) })}
        </p>
        <p class="note">
          {remplir(t.vitesse, { vide: nombre(Math.round(vitesse(0))), plein: nombre(Math.round(vitesse(capacite))) })}
          · {t.emplacement_pris}
        </p>
        <h4>{t.lignes}</h4>
        {#if lignes}
          <p class="note">
            {remplir(t.lignes_etat, {
              ouverts: etatLignes.ouverts,
              total: etatLignes.total,
              coupes: etatLignes.coupes,
              abimes: etatLignes.abimes,
              peage: nombre(rl.peage_tx),
            })}
            {#if etatLignes.capitale > 0}{remplir(t.lignes_capitale, { n: etatLignes.capitale })}{/if}
          </p>
        {/if}
        <div class="rangee">
          {#if abonneJusqu > maintenant}<span>{remplir(t.abonne_jusqu, { temps: duree(abonneJusqu - maintenant) })}</span>{/if}
          <button class="btn sm" disabled={jeu.occupe || vue.etat.tx < rl.abonnement_tx} onclick={() => void abonner()}>
            {remplir(abonneJusqu > maintenant ? t.prolonger : t.abonner, { tx: nombre(rl.abonnement_tx), jours: nombre(rl.abonnement_jours) })}
          </button>
        </div>
        <div class="rangee">
          <button
            class="btn sm"
            disabled={jeu.occupe || train.libre_a > maintenant || train.wagons <= 1}
            onclick={() => void agir({ type: 'atteler_wagons', wagons: train.wagons - 1 }, t.attele)}>{t.deteler}</button
          >
          <button
            class="btn sm"
            disabled={jeu.occupe ||
              train.libre_a > maintenant ||
              train.wagons >= regles.wagons_max ||
              enStockN(regles.wagon) < 1}
            onclick={() => void agir({ type: 'atteler_wagons', wagons: train.wagons + 1 }, t.attele)}>{t.atteler}</button
          >
          <button
            class="btn sm"
            disabled={jeu.occupe || train.libre_a > maintenant}
            onclick={() => void agir({ type: 'ranger_train' }, t.range)}>{t.ranger}</button
          >
        </div>
        <h4>{remplir(t.tourelles, { n: train.tourelles.length, max: regles.tourelles_max })}</h4>
        {#if train.tourelles.length > 0}
          <ul class="tourelles">
            {#each train.tourelles as o, i (i)}
              <li>
                <span>{nomObjet(o)}</span>
                <button
                  class="btn sm"
                  disabled={jeu.occupe || train.libre_a > maintenant}
                  onclick={() => void agir({ type: 'demonter_tourelle_train', position: i }, t.tourelle_demontee)}
                  >{t.demonter}</button
                >
              </li>
            {/each}
          </ul>
        {/if}
        {#if train.tourelles.length > 0}
          <h4>{remplir(t.munitions_bord, { kg: poids(totalABord), max: poids(regles.munitions_max_kg) })}</h4>
          {#if aBord.length > 0}
            <p class="note">{aBord.map(([o, kg]) => `${nomObjet(o)} : ${poids(kg)}`).join(' · ')}</p>
          {/if}
          <div class="rangee">
            <select value={munition} onchange={(e) => choisirMunition(e.currentTarget.value)} aria-label={t.munition}>
              {#each sortesMunitions as o (o)}<option value={o}>{nomObjet(o)} · {poids(enStockN(o))}</option>{/each}
            </select>
            <label>{t.kg_bord} <input type="number" min="0" step="10" bind:value={kgMunition} /></label>
            <button
              class="btn sm"
              disabled={jeu.occupe || train.libre_a > maintenant}
              onclick={() => void agir({ type: 'munitions_train', objet: munition, kg: Number(kgMunition) || 0 }, t.munitions_reglees)}
              >{t.regler}</button
            >
          </div>
        {/if}
        {#if train.tourelles.length < regles.tourelles_max}
          {#if tourellesStock.length === 0}
            <p class="note">{t.sans_tourelle}</p>
          {:else}
            <div class="rangee">
              <select bind:value={tourelle} aria-label={t.tourelle}>
                {#each tourellesStock as o (o)}<option value={o}>{nomObjet(o)} · {nombre(enStockN(o))}</option>{/each}
              </select>
              <button
                class="btn sm"
                disabled={jeu.occupe || train.libre_a > maintenant || tourelle === ''}
                onclick={() => void agir({ type: 'monter_tourelle_train', objet: tourelle }, t.tourelle_montee)}
                >{t.monter}</button
              >
            </div>
          {/if}
        {/if}
        {#if fiches.length > 0}
          <h4>{t.bastion_titre}</h4>
          <p class="note">{t.bastion_aide}</p>
          <div class="formulaire">
            <label>
              {t.bastion}
              <select bind:value={bastion} onchange={remplirBastion}>
                {#each fiches as f, rang (rang)}
                  {@const p = libres[rang]}
                  <option value={rang}>
                    {f.nom} · {p[0] + p[1] < 1 && p[2] < 1 ? t.plein : remplir(t.libre, { kg: poids(p[0] + p[1]) })}
                  </option>
                {/each}
              </select>
            </label>
            <label>{t.munitions} <input type="number" min="0" step="100" bind:value={munitions} /></label>
            <label>{t.carburant} <input type="number" min="0" step="100" bind:value={carburant} /></label>
            <label>{t.plaques} <input type="number" min="0" step="1" bind:value={plaques} /></label>
          </div>
          <p class="note">
            {remplir(t.place, { m: poids(placeLibre[0]), c: poids(placeLibre[1]), p: nombre(Math.floor(placeLibre[2])) })}
            · {remplir(t.resume, { kg: poids(poidsBastion) })}
          </p>
          <div class="rangee">
            <button class="btn sm" disabled={jeu.occupe} onclick={remplirBastion}>{t.tout}</button>
            <button class="btn plein" disabled={jeu.occupe || !bastionOk} onclick={() => void ravitailler()}>
              {remplir(t.charger_bastion, { nom: fiches[bastion]?.nom ?? '', tx: nombre(primeBastion) })}
            </button>
          </div>
        {/if}
      {/if}
    </div>

    <div class="bloc">
      <h4>{t.bourse} · {ouverts.length}</h4>
      {#if ouverts.length === 0}
        <p class="note">{t.bourse_vide}</p>
      {:else}
        <ul>
          {#each ouverts as e (e.id)}
            {#snippet prendreBouton()}
              <button class="btn plein" disabled={jeu.occupe || train === null || e.poids_kg > capacite} onclick={() => void prendre(e)}>
                {train === null ? t.sans_train_court : e.poids_kg > capacite ? t.trop_lourd : remplir(t.prendre, { tx: nombre(e.prix_tx) })}
              </button>
            {/snippet}
            {@render ligne(e, prendreBouton)}
          {/each}
        </ul>
      {/if}
      {#if courses.length > 0}
        <h4>{t.courses} · {courses.length}</h4>
        <ul>
          {#each courses as e (e.id)}{@render ligne(e, null)}{/each}
        </ul>
      {/if}
    </div>
  {/if}

  {#if pourMoi.length > 0}
    <div class="bloc">
      <h4>{t.pour_toi} · {pourMoi.length}</h4>
      <ul>
        {#each pourMoi as e (e.id)}
          {#snippet retirerBouton()}
            {#if e.arrivee !== null && e.arrivee <= maintenant}
              <button class="btn plein" disabled={jeu.occupe} onclick={() => void retirer(e)}>{t.faire_chercher}</button>
            {/if}
          {/snippet}
          {@render ligne(e, retirerBouton)}
        {/each}
      </ul>
    </div>
  {/if}

  {#if miens.length > 0}
    <div class="bloc">
      <h4>{t.tes_envois} · {miens.length}</h4>
      <ul>
        {#each miens as e (e.id)}
          {#snippet annulerBouton()}
            {#if e.arrivee === null}
              <button class="btn sm" disabled={jeu.occupe} onclick={() => void annuler(e)}>{t.annuler}</button>
            {/if}
          {/snippet}
          {@render ligne(e, annulerBouton)}
        {/each}
      </ul>
    </div>
  {/if}

  <!-- D950 : les colis et les courses remplacent le dépôt d'envois à la bourse (D945) ; les envois déjà faits
       finissent leur route ci-dessus. -->
  <ColisQuai {vue} objets={aEnvoyer} {tic} changer={() => tic++} />
  <CoursesQuai {vue} {tic} changer={() => tic++} />

</section>

<style>
  .fret {
    display: grid;
    gap: 12px;
    padding: 12px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.15);
  }
  h4 {
    margin: 0;
    color: #7fe8dc;
    font: 700 15px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  h4 {
    font-size: 13px;
    color: #8fb0d3;
  }
  .bloc p {
    margin: 4px 0 0;
    color: #c9d8ea;
    font-size: 13px;
    line-height: 1.45;
  }
  .note {
    color: #8fb0d3 !important;
  }
  .bloc {
    display: grid;
    gap: 8px;
    padding: 10px 12px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.15);
  }
  .bloc.train {
    border-left: 3px solid #9d6bff;
  }
  .rangee {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: #c9d8ea;
  }
  ul {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 48px 1fr auto;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    border-top: 2px solid #9d6bff;
  }
  li.mien {
    border-top-color: #f0b429;
  }
  li.pour {
    border-top-color: #5fe0a0;
  }
  .quoi {
    display: grid;
    gap: 2px;
    font-size: 12px;
    color: #8fb0d3;
  }
  .quoi b {
    color: #e6f0ff;
    font-size: 13px;
  }
  .etat {
    color: #7fe8dc;
  }
  ul.tourelles li {
    grid-template-columns: 1fr auto;
    border-top-color: rgba(157, 107, 255, 0.6);
    font-size: 13px;
    color: #c9d8ea;
  }
  .formulaire {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: 8px;
  }
  label {
    display: grid;
    gap: 4px;
    font-size: 12px;
    color: #8fb0d3;
  }
  input,
  select {
    padding: 6px 8px;
    color: #e6f0ff;
    background: rgba(4, 10, 20, 0.8);
    border: 1px solid rgba(120, 190, 255, 0.25);
    font: inherit;
  }
</style>
