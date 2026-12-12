<script lang="ts">
  // La bourse de fret et le train de la ligue Logistic, au Quai (D945). Les Superviseurs sont des gares : un colon
  // dépose un envoi pour un autre colon (la marchandise quitte l'Entrepôt, le prix offert est payé d'avance) ; un
  // Logistic le prend avec son train et touche le prix ; personne ne l'a pris dans le délai : les Superviseurs le
  // finissent. Arrivé, l'envoi attend à la gare du destinataire, qui le fait chercher (un cargo, un Quai).
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { agir, demander, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { bastions, etatBastion, place, prime } from '../../lib/front';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { EnvoiFret } from '../../types/EnvoiFret';
  import type { Fret } from '../../types/Fret';
  import type { VueBase } from '../../types/VueBase';
  import ColisQuai from './Colis.svelte';
  import ImageObjet from './ImageObjet.svelte';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.fret;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.ligues.train;

  let bourse = $state<Fret | null>(null);
  function charger() {
    api
      .fret()
      .then((r) => (bourse = r))
      .catch(() => (bourse = null));
  }
  onMount(charger);

  const logistic = $derived(vue.etat.ligue === 'logistic');
  const train = $derived(vue.etat.train ?? null);
  const maintenant = $derived(vue.maintenant);
  const capacite = $derived(train ? train.wagons * regles.wagon_kg : 0);
  const enStockN = (o: string) => (vue.etat.entrepot as Record<string, number>)[o] ?? 0;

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

  let objet = $state('');
  let quantite = $state(1);
  let destinataire = $state('');
  let prix = $state(100);
  let delai = $state(regles.delais_h[0] ?? 2);
  let moiMeme = $state(false);
  let wagons = $state(1);
  const choisi = $derived(aEnvoyer.includes(objet) ? objet : (aEnvoyer[0] ?? ''));
  $effect(() => {
    if (objet !== choisi) objet = choisi;
  });
  const fiches = $derived(bastions());
  /** La place libre de chaque dépôt (munitions et carburant, kg) : le nom de la liste la dit. */
  const libres = $derived(fiches.map((_, rang) => place(etatBastion(vue, rang, maintenant), rang)));
  // D947 : munitions, carburant et plaques peuvent partir pour un bastion (« bastion:N » dans la liste).
  const FRONT = ['munitions', 'carburant', 'plaque'];
  const pourFront = $derived(FRONT.includes(choisi));
  const versBastion = $derived(
    pourFront && destinataire.startsWith('bastion:') ? Number(destinataire.slice(8)) : null,
  );
  $effect(() => {
    if (!pourFront && destinataire.startsWith('bastion:')) destinataire = '';
  });
  /** Ce que le dépôt du bastion choisi peut encore prendre de cet objet. */
  const placeFront = $derived(versBastion === null ? Infinity : (libres[versBastion]?.[FRONT.indexOf(choisi)] ?? 0));
  const nomPour = (e: EnvoiFret) =>
    e.bastion != null ? remplir(t.pour_bastion, { nom: fiches[e.bastion]?.nom ?? '' }) : e.destinataire;
  const max = $derived(Math.floor(Math.min(enStockN(choisi), placeFront)));
  const poidsEnvoi = $derived((fiche(choisi)?.poids_kg ?? 0) * quantite);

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

  async function envoyer() {
    const ok = await demander(
      () =>
        api.envoyerFret({
          objet: choisi,
          quantite,
          destinataire: versBastion === null ? destinataire : '',
          bastion: versBastion ?? undefined,
          prix_tx: moiMeme ? 0 : prix,
          delai_h: delai,
          moi_meme: moiMeme,
        }),
      remplir(t.envoye, {
        quoi: libelleQuantite(choisi, quantite),
        qui: versBastion === null ? destinataire : remplir(t.pour_bastion, { nom: fiches[versBastion]?.nom ?? '' }),
      }),
    );
    if (ok) charger();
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
  <header>
    <h3>{t.titre}</h3>
    <p>{bourse?.gare ? remplir(t.gare, { gare: nomStructure(bourse.gare) }) : t.intro}</p>
  </header>

  {#if logistic}
    <div class="bloc train">
      <h4>{t.train}</h4>
      {#if train === null}
        <p>{remplir(t.sans_train, { loco: nombre(enStockN(regles.locomotive)), wagons: nombre(enStockN(regles.wagon)) })}</p>
        <div class="rangee">
          <label>{t.wagons} <input type="number" min="1" max={regles.wagons_max} bind:value={wagons} /></label>
          <button
            class="btn plein"
            disabled={jeu.occupe || enStockN(regles.locomotive) < 1 || enStockN(regles.wagon) < wagons}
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
        </p>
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

  <ColisQuai {vue} objets={aEnvoyer} />

  <div class="bloc">
    <h4>{t.nouvel_envoi}</h4>
    <p class="note">{t.aide}</p>
    {#if aEnvoyer.length === 0}
      <p class="note">{t.entrepot_vide}</p>
    {:else}
      <div class="formulaire">
        <label>
          {t.objet}
          <select bind:value={objet}>
            {#each aEnvoyer as o (o)}<option value={o}>{nomObjet(o)} · {quantiteCourte(o, enStockN(o))}</option>{/each}
          </select>
        </label>
        <label>
          {t.quantite}
          <input type="number" min="1" max={max} bind:value={quantite} />
        </label>
        <label>
          {t.destinataire}
          <select bind:value={destinataire}>
            <option value="" disabled>{t.choisir}</option>
            {#each bourse?.colons ?? [] as c (c)}<option value={c}>{c}</option>{/each}
            {#if pourFront}
              <optgroup label={t.bastions}>
                {#each fiches as f, rang (rang)}
                  {@const p = libres[rang]?.[FRONT.indexOf(choisi)] ?? 0}
                  <option value={`bastion:${rang}`} disabled={p < 1}>
                    {f.nom} · {p < 1 ? t.plein : choisi === 'plaque' ? remplir(t.libres_n, { n: nombre(Math.floor(p)) }) : remplir(t.libre, { kg: poids(p) })}
                  </option>
                {/each}
              </optgroup>
            {/if}
          </select>
        </label>
        {#if !moiMeme}
          <label>
            {t.prix}
            <input type="number" min="0" step="10" bind:value={prix} />
          </label>
          <div class="delais" role="group" aria-label={t.delai}>
            <span>{t.delai}</span>
            {#each regles.delais_h as h (h)}
              <button class="btn sm" aria-pressed={delai === h} onclick={() => (delai = h)}>{remplir(t.heures, { n: h })}</button>
            {/each}
          </div>
        {/if}
        {#if logistic && train !== null}
          <label class="case"><input type="checkbox" bind:checked={moiMeme} /> {t.moi_meme}</label>
        {/if}
      </div>
      <p class="note">{remplir(t.resume, { kg: poids(poidsEnvoi) })}</p>
      {#if versBastion !== null}<p class="note">{t.aide_bastion}</p>{/if}
      <button
        class="btn plein"
        disabled={jeu.occupe ||
          destinataire === '' ||
          quantite < 1 ||
          quantite > max ||
          (!moiMeme && (prix < 0 || prix > vue.etat.tx))}
        onclick={() => void envoyer()}
      >
        {moiMeme ? t.envoyer_moi : remplir(t.envoyer, { tx: nombre(prix) })}
      </button>
    {/if}
  </div>
</section>

<style>
  .fret {
    display: grid;
    gap: 12px;
    padding: 12px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.15);
  }
  header h3,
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
  header p,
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
  .rangee,
  .delais {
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
  .formulaire .delais,
  label.case {
    grid-column: 1 / -1;
  }
  label.case {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  input,
  select {
    padding: 6px 8px;
    color: #e6f0ff;
    background: rgba(4, 10, 20, 0.8);
    border: 1px solid rgba(120, 190, 255, 0.25);
    font: inherit;
  }
  .rangee input {
    width: 64px;
  }
</style>
