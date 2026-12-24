<script lang="ts">
  import { nomMonnaie } from '../../lib/monnaie.svelte';
  // Le saut vers une autre planète (BIBLE §3.3, D598), sur la page d'une flotte. Au repos sur Teide :
  // les Métropoles d'Aliare et de Celean, la durée du saut (elle suit les orbites) et le carburant.
  // En vol : l'arrivée. En escale : vendre la soute au Sellr de la ville, puis rentrer. Avec de
  // l'exotique d'ailleurs, le risque d'interception par les bots à l'approche (D599). Depuis l'escale, la
  // flotte peut raider une colonie de la planète (D685) : on la choisit sur la carte de surface.
  import { agir, contenuCargo, jeu, marcheVille, nomObjet } from '../../lib/base.svelte';
  import {
    carburantAllerRetour,
    carburantSaut,
    donneLAlerte,
    facteurReperage,
    dureeSaut,
    fenetreSaut,
    planetesASauter,
    escale,
    raidDe,
    exotiqueEtrangerKg,
    risqueInterception,
    soute,
    souteMax,
    vole,
  } from '../../lib/flottes';
  import { de, duree, nombre, rebours, remplir, tauxFixe } from '../../lib/format';
  import { api } from '../../lib/api';
  import { coutAchat, cours, rachat } from '../../lib/ventes.svelte';
  import { nomVille } from '../../lib/villes';
  import { cheminRapport, cheminSurface } from '../../lib/ecrans';
  import { lire } from '../../lib/journal';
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
    planetesASauter().flatMap((id) => {
      const p = marche.planete.find((x) => x.id === id);
      if (!p || !flotte) return [];
      const besoin = carburantAllerRetour(flotte, p.id, maintenant);
      return [
        {
          planete: p,
          duree: dureeSaut(p.id, maintenant) ?? 0,
          fenetre: fenetreSaut(p.id, maintenant),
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
  // D1432 : le nom d'une ville la choisit ; le saut part de son propre bouton, sous sa durée, son carburant et son risque.
  let choix = $state<string | null>(null);
  $effect(() => {
    void numero;
    choix = null;
  });
  const { charge_s, approche_s } = catalogue.flottes.saut;
  /** L'absence la plus courte : l'aller, l'approche, et le retour s'il repartait dès l'arrivée. */
  function absence(planete: string, aller: number): number {
    const la = charge_s + aller + approche_s;
    return la + charge_s + (dureeSaut(planete, maintenant + la) ?? 0);
  }

  // D1432 : en escale, les colonies qu'on peut raider ici, comptées avant d'ouvrir la carte (null : pas encore lues).
  const planeteIci = $derived(ici ? (planeteDe(ici)?.id ?? null) : null);
  let cibles = $state<number | null>(null);
  $effect(() => {
    const planete = planeteIci;
    cibles = null;
    if (planete === null || planete === chezSoi.id) return;
    let abandon = false;
    void api
      .colonies(planete)
      .then((r) => {
        if (!abandon) cibles = r.colonies.filter((c) => !c.abri).length;
      })
      .catch(() => {});
    return () => (abandon = true);
  });
  /** D1452 : ce que le Sellr d'ici prend dans la soute, et ce qu'il en donne (avant la taxe) ; le reste reste à bord. */
  const ventes = $derived.by(() => {
    if (!ici) return [];
    return Object.entries(flotte?.soute ?? {}).flatMap(([objet, q]) => {
      if (objet === 'carburant' || (q ?? 0) <= 1e-6) return [];
      const exotique = marche.planete.some((p) => p.exotique === objet);
      const prix = exotique ? rachatExotique(ici, objet) : (rachat(catalogue, objet, 'sellr') ?? 0) * cours(vue, ici, objet);
      return prix > 0 ? [{ objet, quantite: q ?? 0, tx: (q ?? 0) * prix }] : [];
    });
  });
  const vendable = $derived(ventes.length > 0);
  const valeurVente = $derived.by(() => {
    const brut = Math.floor(ventes.reduce((s, v) => s + v.tx, 0) + 1e-9);
    return brut - Math.floor((brut * marche.regles.taxe_pct) / 100);
  });
  /** D1452 : ce qu'a donné le dernier raid parti de cette escale. */
  const dernierRaid = $derived.by(() => {
    if (!ici || !flotte?.saut) return null;
    const depuis = flotte.saut.arrivee;
    const m = [...vue.etat.journal].reverse().find((x) => x.quoi.type === 'raid_mene' && x.quoi.flotte === numero && x.instant >= depuis);
    return m ? { texte: lire(vue, m).texte, vers: cheminRapport(m.instant) } : null;
  });

  /** La dernière interception, tant que la flotte n'est pas repartie. */
  const interception = $derived.by(() => {
    const i = flotte?.interception;
    if (!i || (flotte?.saut && !flotte.saut.retour)) return null;
    const perte = contenuCargo(
      Object.entries(i.perte)
        .filter(([, q]) => (q ?? 0) > 1e-6)
        .map(([objet, q]) => ({ objet, quantite: q ?? 0 })),
    );
    const valeurs = { planete: planetes[planeteDe(i.ville)?.id ?? ''] ?? '', ville: nomVille(i.ville), perte };
    return remplir(perte ? t.interceptee : t.interceptee_rien, valeurs);
  });
</script>

{#if flotte}
  <section class="saut">
    <header>
      <h3>{t.titre}</h3>
      {#if raid}<span class="badge rouge">{raid.charge ? t.retour_charge : raid.eclaireur ? t.en_eclaireur : raid.demi_tour != null ? t.en_demi_tour : t.en_raid}</span>
      {:else if flotte.saut && !ici}<span class="badge">{flotte.saut.iris ? t.dans_iris : t.en_vol}</span>{/if}
      {#if ici}<span class="badge vert">{t.en_escale}</span>{/if}
    </header>

    {#if interception}<p class="alerte rouge">{interception}</p>{/if}

    {#if raid}
      <!-- Le raid (D685) : il se joue à l'arrivée ; la flotte revient ensuite à son escale. -->
      {#if raid.demi_tour == null}
        <p>
          {raid.arrivee > maintenant
            ? remplir(raid.eclaireur ? t.eclaireur_vers : t.raid_vers, { nom: raid.nom, temps: rebours(raid.arrivee - maintenant) })
            : remplir(raid.eclaireur ? t.eclaireur_la : t.raid_combat, { nom: raid.nom })}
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
        <p>{remplir(t.zone_vol, { ville: nomVille(s.ville), planete: planetes[planeteDe(s.ville)?.id ?? ''] ?? '' })}{#if !s.alerte}{' '}{t.zone_vol_calme}{/if}</p>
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
      {#if dernierRaid}
        <p class="bilan">{dernierRaid.texte} <Lien vers={dernierRaid.vers}>{t.rapport} ›</Lien></p>
      {/if}
      <!-- D1432 : trois groupes : ce qu'on vend et charge ici, le raid, le retour. -->
      {#if vendable || achats.length > 0 || exotiqueIci}
      <h4>{t.groupe_ravitailler}</h4>
      {#if vendable}<p class="note">{remplir(t.part, { quoi: contenuCargo(ventes) })}{#if vue.etat.prets.length > 0}{' '}{t.part_pret}{/if}</p>{/if}
      <div class="boutons">
        <!-- Le carburant reste à bord : rien à vendre s'il n'y a que lui. -->
        {#if vendable}
        <button
          class="btn plein"
          disabled={jeu.occupe}
          onclick={() => void agir({ type: 'vendre_escale', flotte: numero }, remplir(t.vendu, { ville: nomVille(ici) }))}
        >
          {remplir(t.vendre, { ville: nomVille(ici), tx: nombre(valeurVente) })}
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
      </div>
      {/if}
      {#if planeteIci && planeteIci !== chezSoi.id}
        <h4>{t.groupe_raider}</h4>
        <div class="boutons">
          {#if cibles === 0}
            <p class="note">{remplir(t.raider_aucune, { de_planete: de(planetes[planeteIci] ?? '') })}</p>
          {:else}
            <Lien vers={cheminSurface(planeteIci)} classe="btn ghost rouge">
              {remplir(t.raider_ici, { de_planete: de(planetes[planeteIci] ?? '') })}{cibles ? ` · ${remplir(cibles > 1 ? t.cibles_n : t.cible_1, { n: cibles })}` : ''}
            </Lien>
          {/if}
        </div>
      {/if}
      <h4>{t.groupe_rentrer}</h4>
      <div class="boutons">
        {#if peage !== null}
          <button
            class="btn ghost"
            disabled={jeu.occupe || peage.solde < peage.tx}
            onclick={() => void agir({ type: 'rentrer_iris', flotte: numero }, t.parti_iris)}
          >
            {remplir(t.rentrer_iris, { tx: nombre(peage.tx), monnaie: nomMonnaie(peage.planete), temps: duree(catalogue.capitale.iris.duree_s) })}
          </button>
          {#if peage.solde < peage.tx}
            <!-- D993 : le péage se paie dans la monnaie de la planète de l'escale : le bureau de change de la Capitale. -->
            <p class="note manque">
              {remplir(t.iris_change, { monnaie: nomMonnaie(peage.planete) })}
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
            <span class:vert={d.fenetre?.ouverte}>{remplir(t.duree, { temps: duree(d.duree) })}</span>
            <!-- D1563 : la fenêtre de saut court, une par jour environ : maintenant, ou dans combien de temps. -->
            {#if d.fenetre?.ouverte}
              <span class="court">{remplir(t.court, { reste: duree(d.fenetre.ferme) })}</span>
            {:else if d.fenetre}
              <span>{remplir(t.court_dans, { mini: duree(d.fenetre.mini), temps: duree(d.fenetre.dans) })}</span>
            {/if}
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
              <button class="btn sm" class:choisie={choix === ville} aria-pressed={choix === ville} disabled={jeu.occupe || !d.assez} onclick={() => (choix = choix === ville ? null : ville)}>
                {nomVille(ville)}
              </button>
            {/each}
          </div>
          {#if choix !== null && d.assez && d.planete.villes.includes(choix)}
            {@const ville = choix}
            <div class="depart">
              <p>
                {remplir(t.depart, {
                  ville: nomVille(ville),
                  temps: duree(charge_s + d.duree + approche_s),
                  absence: duree(absence(d.planete.id, d.duree)),
                  kg: nombre(carburantSaut(flotte, d.duree + approche_s)),
                  risque: nombre(d.risque),
                })}
              </p>
              <button
                class="btn plein"
                disabled={jeu.occupe}
                onclick={() => {
                  // D1452 : la ville se lit avant d'effacer le choix : « ville » le suit, et partait vide.
                  const vers = ville;
                  choix = null;
                  void agir({ type: 'sauter', flotte: numero, ville: vers }, remplir(t.parti, { ville: nomVille(vers) }));
                }}
              >
                {remplir(t.sauter, { ville: nomVille(ville) })}
              </button>
            </div>
          {/if}
          {#if !d.assez}<p class="note manque">{t.manque}</p>{/if}
        </article>
      {/each}
    {/if}
  </section>
{/if}

<style>
  /* D1452 : au téléphone, un bouton long passe à la ligne au lieu de sortir du cadre. */
  :global(.fd.etroit) .saut :global(.btn) {
    height: auto;
    min-height: 44px;
    max-width: 100%;
    padding-block: 8px;
    white-space: normal;
    text-align: left;
  }
  .bilan {
    padding: 8px 10px;
    border-left: 2px solid #5fe0a0;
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
  h4 {
    margin: 4px 0 0;
    font: 700 12px var(--titre);
    letter-spacing: 1.5px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .btn.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.18);
    color: #fff;
  }
  .depart {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
    padding: 10px 12px;
    border-left: 2px solid #43d1ff;
    background: rgba(67, 209, 255, 0.06);
  }
  .depart p {
    flex: 1 1 260px;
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
  .court {
    padding: 2px 8px;
    border: 1px solid rgba(95, 224, 160, 0.55);
    background: rgba(95, 224, 160, 0.1);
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
