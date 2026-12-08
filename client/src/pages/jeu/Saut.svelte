<script lang="ts">
  // Le saut vers une autre planète (BIBLE §3.3, D598), sur la page d'une flotte. Au repos sur Teide :
  // les Métropoles d'Aliare et de Celean, la durée du saut (elle suit les orbites) et le carburant.
  // En vol : l'arrivée. En escale : vendre la soute au Sellr de la ville, puis rentrer. Avec de
  // l'exotique d'ailleurs, le risque d'interception par les bots à l'approche (D599). Depuis l'escale, la
  // flotte peut raider une colonie de la planète (D685) : on la choisit sur la carte de surface.
  import { agir, jeu, libelleQuantite, marcheVille, nomObjet, zonesEnVue } from '../../lib/base.svelte';
  import {
    carburantAllerRetour,
    carburantSaut,
    donneLAlerte,
    dureeSaut,
    escale,
    raidDe,
    exotiqueEtrangerKg,
    risqueInterception,
    soute,
    souteMax,
    vole,
  } from '../../lib/flottes';
  import { de, duree, nombre, poids, rebours, remplir, tauxFixe } from '../../lib/format';
  import { coutAchat } from '../../lib/ventes.svelte';
  import { nomVille } from '../../lib/villes';
  import { cheminSurface } from '../../lib/ecrans';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import DemiTour from './DemiTour.svelte';

  let { vue, numero }: { vue: VueBase; numero: number } = $props();

  const t = textes.jeu.saut;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const catalogue = jeu.catalogue!;
  const marche = catalogue.metropole;
  const flotte = $derived(vue.etat.flottes[numero]);
  const maintenant = $derived(vue.maintenant);
  const ici = $derived(flotte ? escale(flotte, maintenant) : null);
  const raid = $derived(flotte ? raidDe(flotte) : null);
  const planeteDe = (ville: string) => marche.planete.find((p) => p.villes.includes(ville));
  /** La planète du joueur : Teide pour l'instant. */
  const chezSoi = $derived(marche.planete.find((p) => p.villes.includes(vue.etat.metropole)) ?? marche.planete[0]);
  const aBord = $derived(flotte?.soute['carburant'] ?? 0);

  /** Ce que le Sellr de cette ville donne d'un kilo de cet exotique, au stock de la Métropole (D283, D287). */
  function rachatExotique(ville: string, exotique: string): number {
    const fixe = planeteDe(ville)?.exotique === exotique ? marche.exotique.chez_soi_tx : marche.exotique.ailleurs_tx;
    return marcheVille(ville).find((p) => p.objet === exotique)?.rachat ?? fixe;
  }
  /** La zone des étrangers où se poser (D288) : aucune, au hasard. */
  let zone = $state<number | null>(null);
  const exotiques = $derived(
    flotte ? Object.keys(flotte.soute).filter((o) => marche.planete.some((p) => p.exotique === o)) : [],
  );
  const destinations = $derived(
    catalogue.flottes.saut.destination.flatMap((d) => {
      const p = marche.planete.find((x) => x.id === d.planete);
      if (!p || !flotte) return [];
      const besoin = carburantAllerRetour(flotte, p.id, maintenant);
      return [
        {
          planete: p,
          duree: dureeSaut(p.id, maintenant) ?? 0,
          besoin,
          assez: aBord + 1e-6 >= besoin,
          exotique: exotiqueEtrangerKg(flotte, p.id) > 1e-6,
          alerte: donneLAlerte(flotte, p.id),
          risque: risqueInterception(flotte, p.id),
        },
      ];
    }),
  );
  const retour = $derived.by(() => {
    if (!flotte || !ici) return null;
    const p = planeteDe(ici);
    const d = p ? dureeSaut(p.id, maintenant) : null;
    return d === null ? null : { duree: d, kg: carburantSaut(flotte, d) };
  });
  /** En escale : les combustibles qu'on peut charger ici, 100 kg d'un coup (ce qui rentre dans la
   *  soute), au cours de la ville (D600). */
  const LOT_KG = 100;
  const charge = $derived(flotte ? Math.min(LOT_KG, Math.floor(souteMax(flotte) - soute(flotte) + 1e-6)) : 0);
  const achats = $derived(
    ici && charge >= 1
      ? ['carburant', 'charbon'].flatMap((objet) => {
          const article = marche.article.find((a) => a.objet === objet && (a.achat ?? 0) > 0);
          return article ? [{ objet, tx: coutAchat(vue, catalogue, article, ici, charge) }] : [];
        })
      : [],
  );
  /** En escale : l'exotique de cette planète, à rapporter en contrebande (D601). */
  const exotiqueIci = $derived.by(() => {
    const p = ici ? planeteDe(ici) : undefined;
    if (!p || p.id === chezSoi.id || charge < 1) return null;
    return { objet: p.exotique, tx: Math.max(1, Math.ceil(charge * marche.exotique.achat_chez_soi_tx - 1e-9)) };
  });
  /** Au retour, ce que risque l'exotique d'ailleurs à bord : l'Avis de Recherche (BIBLE §11.4, D601). */
  const contrebande = $derived(flotte && ici && donneLAlerte(flotte, chezSoi.id));
  const avis = $derived.by(() => {
    const a = flotte?.recherchee;
    return a && a.fin > maintenant ? remplir(t.recherchee, { temps: rebours(a.fin - maintenant), kg: poids(a.kg) }) : null;
  });
  /** La dernière interception, tant que la flotte n'est pas repartie. */
  const interception = $derived.by(() => {
    const i = flotte?.interception;
    if (!i || (flotte?.saut && !flotte.saut.retour)) return null;
    const perte = Object.entries(i.perte)
      .filter(([, q]) => (q ?? 0) > 1e-6)
      .map(([o, q]) => libelleQuantite(o, q ?? 0))
      .join(', ');
    const valeurs = { planete: planetes[planeteDe(i.ville)?.id ?? ''] ?? '', ville: nomVille(i.ville), perte };
    return remplir(perte ? t.interceptee : t.interceptee_rien, valeurs);
  });
</script>

{#if flotte}
  <section class="saut">
    <header>
      <h3>{t.titre}</h3>
      {#if raid}<span class="badge rouge">{raid.demi_tour != null ? t.en_demi_tour : t.en_raid}</span>
      {:else if flotte.saut && !ici}<span class="badge">{t.en_vol}</span>{/if}
      {#if ici}<span class="badge vert">{t.en_escale}</span>{/if}
    </header>

    {#if interception}<p class="alerte rouge">{interception}</p>{/if}
    {#if avis}<p class="alerte rouge">{avis}</p>{/if}

    {#if raid}
      <!-- Le raid (D685) : il se joue à l'arrivée ; la flotte revient ensuite à son escale. -->
      {#if raid.demi_tour == null}
        <p>
          {raid.arrivee > maintenant
            ? remplir(t.raid_vers, { nom: raid.nom, temps: rebours(raid.arrivee - maintenant) })
            : remplir(t.raid_combat, { nom: raid.nom })}
        </p>
      {/if}
      <!-- Le demi-tour (D693), avec ce qu'en dit le radar de bord (D692). -->
      <DemiTour {vue} {numero} instant={maintenant} />
    {:else if flotte.saut && !ici}
      {@const s = flotte.saut}
      {@const reste = rebours(Math.max(0, s.arrivee - maintenant))}
      <p>
        {s.retour
          ? remplir(t.retour, { temps: reste })
          : remplir(t.vers, { ville: nomVille(s.ville), planete: planetes[planeteDe(s.ville)?.id ?? ''] ?? '', temps: reste })}
      </p>
      {#if !s.retour && s.zone != null}
        <p>{remplir(t.zone_vol, { n: s.zone + 1, ville: nomVille(s.ville), planete: planetes[planeteDe(s.ville)?.id ?? ''] ?? '' })}</p>
      {/if}
      {#if s.alerte && !s.retour}
        <p class="alerte">
          {remplir(t.alerte, { planete: planetes[planeteDe(s.ville)?.id ?? ''] ?? '', risque: nombre(s.risque_pct) })}
        </p>
      {/if}
    {:else if ici}
      {#if exotiques.length > 0}
        <ul class="prix">
          {#each exotiques as e (e)}
            <li>{remplir(t.prix_ici, { nom: nomObjet(e), prix: tauxFixe(rachatExotique(ici, e)) })}</li>
          {/each}
        </ul>
      {/if}
      {#if contrebande}
        <p class="alerte">
          {remplir(t.contrebande, {
            planete: planetes[chezSoi.id] ?? '',
            pct: nombre(catalogue.flottes.saut.detection_pct),
            duree: duree(catalogue.flottes.saut.avis_recherche_s),
          })}
        </p>
      {/if}
      <div class="boutons">
        <!-- Le carburant reste à bord : rien à vendre s'il n'y a que lui. -->
        {#if Object.keys(flotte.soute).some((o) => o !== 'carburant')}
        <button
          class="btn plein"
          disabled={jeu.occupe}
          onclick={() => void agir({ type: 'vendre_escale', flotte: numero }, remplir(t.vendu, { ville: nomVille(ici) }))}
        >
          {remplir(t.vendre, { ville: nomVille(ici) })}
        </button>
        {/if}
        {#each achats as a (a.objet)}
          <button
            class="btn ghost"
            disabled={jeu.occupe || vue.etat.tx < a.tx}
            onclick={() =>
              void agir(
                { type: 'acheter_sur_place', flotte: numero, objet: a.objet, quantite: charge },
                remplir(t.achete, { nom: nomObjet(a.objet).toLowerCase(), kg: nombre(charge) }),
              )}
          >
            {remplir(t.acheter, { kg: nombre(charge), nom: nomObjet(a.objet).toLowerCase(), tx: nombre(a.tx) })}
          </button>
        {/each}
        {#if exotiqueIci}
          {@const e = exotiqueIci}
          <button
            class="btn ghost"
            disabled={jeu.occupe || vue.etat.tx < e.tx}
            onclick={() =>
              void agir(
                { type: 'acheter_sur_place', flotte: numero, objet: e.objet, quantite: charge },
                remplir(t.achete, { nom: nomObjet(e.objet).toLowerCase(), kg: nombre(charge) }),
              )}
          >
            {remplir(t.acheter_exotique, { kg: nombre(charge), nom: nomObjet(e.objet).toLowerCase(), tx: nombre(e.tx) })}
          </button>
        {/if}
        {#if planeteDe(ici) && planeteDe(ici)?.id !== chezSoi.id}
          <Lien vers={cheminSurface(planeteDe(ici)!.id)} classe="btn ghost rouge">
            {remplir(t.raider_ici, { de_planete: de(planetes[planeteDe(ici)!.id] ?? '') })}
          </Lien>
        {/if}
        {#if retour}
          <button
            class="btn ghost"
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'rentrer_saut', flotte: numero }, t.parti_retour)}
          >
            {remplir(t.rentrer, { temps: duree(retour.duree), kg: nombre(retour.kg) })}
          </button>
        {/if}
      </div>
    {:else if !vole(flotte)}
      <p class="note">{t.ne_vole_pas}</p>
    {:else}
      <p class="note">
        {t.intro}
        {remplir(t.approche, { pct: nombre(jeu.catalogue?.flottes.combat.sabotage.reperage_pct ?? 0) })}
      </p>
      <div class="zones" role="radiogroup" aria-label={t.zone}>
        <span>{t.zone}</span>
        {#each [null, 0, 1, 2] as z (z)}
          <button class="btn sm" class:choisie={zone === z} role="radio" aria-checked={zone === z} onclick={() => (zone = z)}>
            {z === null ? t.zone_hasard : remplir(t.zone_n, { n: z + 1 })}
          </button>
        {/each}
      </div>
      {#each destinations as d (d.planete.id)}
        <article>
          <div class="tete">
            <b>{planetes[d.planete.id]}</b>
            <span>{remplir(t.duree, { temps: duree(d.duree) })}</span>
            <span class:manque={!d.assez}>{remplir(t.carburant, { kg: nombre(d.besoin), bord: nombre(aBord) })}</span>
            <span class="vert">
              {remplir(t.rachat, {
                nom: nomObjet(chezSoi.exotique),
                prix: tauxFixe(rachatExotique(d.planete.villes[0], chezSoi.exotique)),
              })}
            </span>
            {#if d.alerte}
              <span class="manque">{remplir(t.risque, { risque: nombre(d.risque) })}</span>
            {:else if d.exotique}
              <span class="vert">{t.furtif}</span>
            {/if}
          </div>
          <div class="boutons">
            {#each d.planete.villes as ville (ville)}
              <button
                class="btn sm"
                disabled={jeu.occupe || !d.assez}
                onclick={() => void agir({ type: 'sauter', flotte: numero, ville, zone: zone ?? undefined }, remplir(t.parti, { ville: nomVille(ville) }))}
              >
                {nomVille(ville)}
                {#if zone !== null && zonesEnVue(ville)[zone] !== undefined}
                  {@const n = zonesEnVue(ville)[zone]}
                  <small>· {n === 0 ? t.vue_0 : n === 1 ? t.vue_1 : remplir(t.vue_n, { n })}</small>
                {/if}
              </button>
            {/each}
          </div>
          {#if !d.assez}<p class="note manque">{t.manque}</p>{/if}
        </article>
      {/each}
    {/if}
  </section>
{/if}

<style>
  .zones {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .zones span {
    font-size: 12px;
    color: #9fb4cc;
  }
  .zones .choisie {
    border-color: #6fd3ff;
    color: #e8f3ff;
  }
  .saut {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.8);
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  h3 {
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .badge {
    padding: 2px 8px;
    border: 1px solid rgba(143, 176, 211, 0.5);
    font: 700 10px var(--mono);
    letter-spacing: 0.12em;
    color: #c9dbef;
    text-transform: uppercase;
  }
  .badge.vert {
    border-color: rgba(95, 224, 160, 0.6);
    color: #5fe0a0;
  }
  /* Le raid (D685), du rouge de « Attaquer la ruche ». */
  .badge.rouge {
    border-color: rgba(255, 82, 99, 0.7);
    color: #ff8a96;
  }
  .boutons :global(.rouge) {
    border-color: #ff5263;
    color: #ffb3bb;
  }
  p {
    font-size: 14px;
    color: #c9dbef;
  }
  .note {
    font-size: 13px;
    color: #8fb0d3;
  }
  .alerte {
    padding: 8px 10px;
    border-left: 2px solid #ffb547;
    color: #ffcf7a;
  }
  .alerte.rouge {
    border-color: #ff6b6b;
    color: #ff9a9a;
  }
  .prix {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    font: 13px var(--mono);
    color: #5fe0a0;
  }
  article {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  .tete {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 14px;
    font-size: 13px;
    color: #8fb0d3;
  }
  .tete b {
    font: 600 15px var(--corps);
    color: #e8f3ff;
  }
  .vert {
    color: #5fe0a0;
  }
  .manque {
    color: #ffb547;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
