<script lang="ts">
  // Le saut vers une autre planète (BIBLE §3.3, D598), sur la page d'une flotte. Au repos sur Teide :
  // les Métropoles d'Aliare et de Celean, la durée du saut (elle suit les orbites) et le carburant.
  // En vol : l'arrivée. En escale : vendre la soute au Sellr de la ville, puis rentrer. Avec de
  // l'exotique d'ailleurs, le risque d'interception par les bots à l'approche (D599). Depuis l'escale, la
  // flotte peut raider une colonie de la planète (D685) : on la choisit sur la carte de surface.
  import { agir, jeu, libelleQuantite, marcheVille, nomObjet } from '../../lib/base.svelte';
  import {
    carburantAllerRetour,
    carburantSaut,
    donneLAlerte,
    facteurReperage,
    dureeSaut,
    escale,
    raidDe,
    exotiqueEtrangerKg,
    risqueInterception,
    soute,
    souteMax,
    vole,
  } from '../../lib/flottes';
  import { de, duree, nombre, rebours, remplir, tauxFixe } from '../../lib/format';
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
  /** D993 : une flotte qui compte un Logistique ne saute pas dans l'hyperespace. */
  const sansHyperespace = $derived(
    !!flotte && flotte.vaisseaux.some((v) => catalogue.capitale.iris.vehicules.includes(v.modele)),
  );
  const aBord = $derived(flotte?.soute['carburant'] ?? 0);

  /** Ce que le Sellr de cette ville donne d'un kilo de cet exotique, au stock de la Métropole (D283, D287). */
  function rachatExotique(ville: string, exotique: string): number {
    const fixe = planeteDe(ville)?.exotique === exotique ? marche.exotique.chez_soi_tx : marche.exotique.ailleurs_tx;
    return marcheVille(ville).find((p) => p.objet === exotique)?.rachat ?? fixe;
  }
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
    if (!flotte || !ici || !vole(flotte) || sansHyperespace) return null;
    const p = planeteDe(ici);
    const d = p ? dureeSaut(p.id, maintenant) : null;
    return d === null ? null : { duree: d, kg: carburantSaut(flotte, d) };
  });
  /** D989 : le retour par l'Iris, payé dans la monnaie de la planète de l'escale (D987). */
  const peage = $derived.by(() => {
    const p = ici ? planeteDe(ici) : null;
    if (!p) return null;
    const solde = p.id === vue.etat.planete ? vue.etat.tx : (vue.etat.devises[p.id] ?? 0);
    return { planete: p.id, tx: catalogue.capitale.iris.peage_tx, solde };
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
  // D1174 (Q-K84) : tout en Furtif aussi, mais les Superviseurs la repèrent bien moins souvent.
  const contrebande = $derived(flotte && ici && exotiqueEtrangerKg(flotte, chezSoi.id) > 1e-6);
  const moinsVueFurtif = $derived(Math.round(100 / Math.max(0.01, catalogue.flottes.saut.furtif_reperage_pct)));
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
      {#if raid}<span class="badge rouge">{raid.charge ? t.retour_charge : raid.demi_tour != null ? t.en_demi_tour : t.en_raid}</span>
      {:else if flotte.saut && !ici}<span class="badge">{flotte.saut.iris ? t.dans_iris : t.en_vol}</span>{/if}
      {#if ici}<span class="badge vert">{t.en_escale}</span>{/if}
    </header>

    {#if interception}<p class="alerte rouge">{interception}</p>{/if}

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
          ? remplir(s.iris ? t.retour_iris : t.retour, { temps: reste })
          : remplir(t.vers, { ville: nomVille(s.ville), planete: planetes[planeteDe(s.ville)?.id ?? ''] ?? '', temps: reste })}
      </p>
      {#if s.iris}
        <p>{s.retour ? t.iris_retour : remplir(t.iris_aller, { ville: nomVille(s.ville) })}</p>
      {:else if !s.retour}
        <p>{remplir(t.zone_vol, { ville: nomVille(s.ville), planete: planetes[planeteDe(s.ville)?.id ?? ''] ?? '' })}</p>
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
            pct: nombre(catalogue.flottes.saut.detection_pct * facteurReperage(flotte), 2),
            n: moinsVueFurtif,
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
        {#if peage !== null}
          <button
            class="btn ghost"
            disabled={jeu.occupe || peage.solde < peage.tx}
            onclick={() => void agir({ type: 'rentrer_iris', flotte: numero }, t.parti_iris)}
          >
            {remplir(t.rentrer_iris, { tx: nombre(peage.tx), de_planete: de(planetes[peage.planete] ?? ''), temps: duree(catalogue.capitale.iris.duree_s) })}
          </button>
          {#if peage.solde < peage.tx}
            <!-- D993 : le péage se paie dans la monnaie de la planète de l'escale : le bureau de change de la Capitale. -->
            <p class="note manque">
              {remplir(t.iris_change, { de_planete: de(planetes[peage.planete] ?? '') })}
              <Lien vers="/capitale/change">{t.bureau_change}</Lien>
            </p>
          {/if}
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
    {:else if sansHyperespace}
      <!-- D993 : un Logistique ne saute pas ; il passe l'Iris, près de la Capitale. -->
      <p class="note">{t.sans_hyperespace}</p>
    {:else if !vole(flotte)}
      <p class="note">{t.ne_vole_pas}</p>
    {:else}
      <p class="note">
        {t.intro}
        {remplir(t.approche, { pct: nombre(jeu.catalogue?.flottes.combat.sabotage.reperage_pct ?? 0) })}
      </p>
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
              <span class="vert">{remplir(t.furtif, { n: moinsVueFurtif })}</span>
            {/if}
          </div>
          <div class="boutons">
            {#each d.planete.villes as ville (ville)}
              <button
                class="btn sm"
                disabled={jeu.occupe || !d.assez}
                onclick={() => void agir({ type: 'sauter', flotte: numero, ville }, remplir(t.parti, { ville: nomVille(ville) }))}
              >
                {nomVille(ville)}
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
