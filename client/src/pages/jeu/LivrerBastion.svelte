<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Livrer à un bastion du front (D861, D862), maquette « Front de l'Essaim », planche Livrer : 1 · que livrer (pris
  // dans l'Entrepôt si la flotte est à la base, sinon ce qu'elle porte), 2 · comment, deux voies côte à côte. La
  // prime vaut la moitié de la valeur des ressources (D862). La marge : la flotte va elle-même au bastion. Le
  // confort : elle dépose au Superviseur le plus proche, un convoi l'emporte à heure fixe, et le colon paie
  // l'acheminement.
  import { voitEtat } from '../../lib/acces';
  import { agir, apercuTrajet, jeu, enStock, fiche as ficheObjet, heure, lot } from '../../lib/base.svelte';
  import type { Point } from '../../lib/carte';
  import { estA, flottesFormees, liquides, nomFlotte, placeDe, reservoirMax, soute, souteMax } from '../../lib/flottes';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import {
    acheminement,
    partColon,
    etatBastion,
    nomBastion,
    bastions,
    place,
    prime,
    ravitaillement,
    regles,
    reserveRetour,
    dureeLot,
    routeLot,
    superviseurProche,
  } from '../../lib/front';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { VueBase } from '../../types/VueBase';
  import imageSup from '../../images/s_radars_sup.webp';

  let { vue, numero, fermer }: { vue: VueBase; numero: number; fermer: () => void } = $props();

  const t = textes.jeu.front;
  /** D1767 : ce qu'il a déjà ne regarde que la ligue Logistic, et qui le gère. */
  const vu = $derived(voitEtat(vue));
  const r = $derived(regles(numero));
  const instant = Math.floor(heure());
  const fiche = $derived(bastions()[numero]);
  const nom = $derived(nomBastion(numero));
  const b = $derived(etatBastion(vue, numero, instant));
  const [placeM, placeC, placeP] = $derived(place(b, numero));

  /** Les flottes qui peuvent partir : formées, arrêtées. */
  const flottes = $derived(flottesFormees(vue).filter((f) => !f.flotte.saut && !f.flotte.trajet));
  const choisie = $derived(flottes.find((f) => f.numero === ui.flotte) ?? flottes[0] ?? null);
  const aLaBase = $derived(choisie !== null && estA(choisie.flotte, vue.base));
  // D976 : le carburant va au Réservoir, le reste en soute ; chacun a sa place.
  const libre = $derived(choisie ? Math.max(0, souteMax(choisie.flotte) - soute(choisie.flotte)) : 0);
  const reservoirLibre = $derived(choisie ? Math.max(0, reservoirMax(choisie.flotte) - liquides(choisie.flotte)) : 0);

  type Ligne = { objet: 'munitions_normale' | 'carburant' | 'plaque'; titre: string; pas: number; place: number };
  const lignes = $derived<Ligne[]>([
    { objet: 'munitions_normale', titre: t.munitions, pas: 100, place: placeM },
    { objet: 'carburant', titre: t.carburant, pas: 100, place: placeC },
    { objet: 'plaque', titre: t.plaques, pas: 10, place: placeP },
  ]);
  const enSoute = (objet: string) => choisie?.flotte.soute[objet] ?? 0;
  /** À la base : ce qu'on charge en plus de l'Entrepôt. Ailleurs : rien, on livre ce que la soute porte. */
  let charge = $state<Record<string, number>>({});
  const unite = (objet: string) => ficheObjet(objet)?.poids_kg ?? 1;
  const poidsCharge = $derived(Object.entries(charge).reduce((s, [o, n]) => s + (o === 'carburant' ? 0 : n * unite(o)), 0));
  const pointBastion = $derived(fiche.point as Point);
  /** Ce que brûle l'aller (D671). */
  const brule = $derived.by(() => {
    if (choisie === null || estA(choisie.flotte, pointBastion)) return 0;
    const plein = apercuTrajet(choisie.numero, pointBastion)?.carburant;
    return plein?.objet === 'carburant' ? plein.kg : 0;
  });
  /** D1436 : le carburant que la flotte garde : l'aller, et de quoi rentrer. */
  const garde = $derived(choisie ? reserveRetour(choisie.flotte, numero) + brule : 0);
  function maxDe(l: Ligne): number {
    if (l.objet === 'carburant')
      return Math.max(0, Math.floor(Math.min(enStock(l.objet), l.place + garde - enSoute(l.objet), reservoirLibre / unite(l.objet))));
    const autres = poidsCharge - (charge[l.objet] ?? 0) * unite(l.objet);
    const reste = Math.max(0, libre - autres) / unite(l.objet);
    return Math.max(0, Math.floor(Math.min(enStock(l.objet), Math.max(0, l.place - enSoute(l.objet)), reste)));
  }
  function regler(l: Ligne, delta: number) {
    const n = Math.max(0, Math.min(maxDe(l), (charge[l.objet] ?? 0) + delta * l.pas));
    charge[l.objet] = Math.round(n);
  }
  /** Ce qui sera livré : la soute (plus le chargement), dans la limite de la place au dépôt. */
  const livre = $derived(
    Object.fromEntries(lignes.map((l) => {
        const porte = enSoute(l.objet) + (aLaBase ? (charge[l.objet] ?? 0) : 0);
        return [l.objet, Math.min(l.place, l.objet === 'carburant' ? Math.max(0, porte - garde) : porte)];
      }),
    ),
  );
  const total = $derived(livre.munitions + livre.carburant + livre.plaque);
  const depuis = $derived<Point>(choisie ? placeDe(choisie.flotte, instant) : (vue.base as Point));
  const sup = $derived(superviseurProche(depuis));

  function dureeVers(point: Point): number | null {
    if (choisie === null) return null;
    if (estA(choisie.flotte, point)) return 0;
    const trajet = apercuTrajet(choisie.numero, point);
    return trajet ? trajet.arrivee - trajet.depart : null;
  }
  const versBastion = $derived(dureeVers(pointBastion));
  const versSup = $derived(sup ? dureeVers(sup.point) : null);
  const distanceU = $derived(Math.round(Math.hypot(depuis[0] - pointBastion[0], depuis[1] - pointBastion[1])));
  const distanceSupU = $derived(sup ? Math.round(Math.hypot(depuis[0] - sup.point[0], depuis[1] - sup.point[1])) : 0);
  const primeMoi = $derived(prime(livre.munitions, livre.carburant, livre.plaque));
  const cout = $derived(sup ? acheminement(sup.point, pointBastion, livre.munitions, livre.carburant, livre.plaque) : 0);
  // D1173 (Q-K215) : la Capitale subventionne la course ; le colon n'en paie que le reste (rien d'office).
  const aPayer = $derived(sup ? partColon(cout, sup.point) : 0);
  const assezTx = $derived(vue.etat.tx >= aPayer);
  // D864, D1155 : par un train d'État de gare en gare, sans panne ni attente.
  const routeSup = $derived(sup ? routeLot(`superviseur:${sup.numero}`, pointBastion) : []);
  const dureeSup = $derived(sup ? dureeLot(`superviseur:${sup.numero}`, pointBastion) : 0);

  async function partir(voie: 'moi' | 'superviseur') {
    if (choisie === null || total <= 0) return;
    const actions: Action[] = [];
    if (aLaBase) {
      for (const l of lignes) {
        const n = charge[l.objet] ?? 0;
        if (n > 0) actions.push({ type: 'charger_soute', flotte: choisie.numero, objet: l.objet, quantite: n });
      }
    }
    const ici = voie === 'moi' ? pointBastion : sup?.point;
    if (ici && estA(choisie.flotte, ici)) {
      actions.push(
        voie === 'moi'
          ? { type: 'ravitailler_bastion', flotte: choisie.numero, bastion: numero }
          : { type: 'deposer_bastion', flotte: choisie.numero, bastion: numero },
      );
    } else {
      actions.push({ type: 'aller_ravitailler', flotte: choisie.numero, bastion: numero, voie });
    }
    if (await agir(lot(actions), remplir(t.dirige, { nom }))) fermer();
  }
  /** D1432 : les distances en km, comme partout ailleurs. */
  const km = (u: number) => nombre(u * (jeu.catalogue?.flottes.regles.km_par_u ?? 1));
  /** D1432 : un départ éteint dit pourquoi, sous le bouton (« rien à livrer » est déjà dit en bas). */
  const refusMoi = $derived(total > 0 && versBastion === null ? t.sans_route : '');
  const refusSup = $derived(
    total <= 0 ? '' : versSup === null ? t.sans_route : !assezTx ? remplir(t.manque_tx, { tx: nombre(Math.ceil(aPayer - vue.etat.tx)) }) : '',
  );
  const photoFlotte = $derived(choisie ? photoObjet(choisie.flotte.vaisseaux[0]?.modele ?? '') : undefined);
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && fermer()} />

<div class="voile" role="presentation" onclick={fermer}></div>
<div class="fenetre" role="dialog" aria-label={`${t.livrer_titre} · ${nom}`}>
  <div class="tete">
    <div>
      <span class="k">{vu ? remplir(t.livrer_tete, { nom, pct: Math.round(ravitaillement(b, numero)) }) : nom}</span>
      <h1>{t.livrer_titre}</h1>
    </div>
    <button class="fermer" aria-label={t.fermer} onclick={fermer}><Icone trace={SIGNES.croix} taille={16} /></button>
  </div>

  {#if choisie === null}
    <p class="vide">{t.sans_flotte}</p>
  {:else}
    {#if flottes.length > 1}
      <div class="flottes" role="group" aria-label={t.flotte}>
        {#each flottes as f (f.numero)}
          <button class:choisie={f.numero === choisie.numero} onclick={() => ((ui.flotte = f.numero), (charge = {}))}>{nomFlotte(vue, f.numero)}</button>
        {/each}
      </div>
    {/if}
    <div class="etape">
      <div class="gauche">
        <span class="k">{t.que_livrer}</span>
        <span class="aide">
          {remplir(aLaBase ? t.que_livrer_base : t.que_livrer_soute, { flotte: nomFlotte(vue, choisie.numero), max: poids(souteMax(choisie.flotte)) })}
        </span>
        <span class="note">{t.soute}</span>
        <span class="m gros">{poids(soute(choisie.flotte) + (aLaBase ? poidsCharge : 0))} / {poids(souteMax(choisie.flotte))}</span>
        <span class="note">{t.reservoir}</span>
        <span class="m gros">{poids(liquides(choisie.flotte) + (aLaBase ? (charge.carburant ?? 0) : 0))} / {poids(reservoirMax(choisie.flotte))}</span>
      </div>
      <div class="objets">
        {#each lignes as l (l.objet)}
          {@const n = livre[l.objet]}
          <div class="objet" class:pris={n > 0}>
            <img src={photoObjet(l.objet)} alt="" />
            <div class="corps">
              <span class="ligne"><b>{l.titre}</b><span class="note">{remplir(t.tu_as, { q: l.objet === 'plaque' ? nombre(enStock(l.objet) + enSoute(l.objet)) : poids(enStock(l.objet) + enSoute(l.objet)) })}</span></span>
              {#if aLaBase}
                <div class="reglage">
                  <button class="btn2" aria-label={t.moins} onclick={() => regler(l, -1)}>−</button>
                  <span class="m">{l.objet === 'plaque' ? nombre(n) : poids(n)}</span>
                  <button class="btn2" aria-label={t.plus} onclick={() => regler(l, 1)}>+</button>
                </div>
              {:else}
                <span class="m seul">{l.objet === 'plaque' ? nombre(n) : poids(n)}</span>
              {/if}
              {#if vu}<span class="note">{remplir(t.place, { q: l.objet === 'plaque' ? nombre(l.place) : poids(l.place) })}</span>{/if}
              {#if l.objet === 'carburant' && garde > 0}<span class="note">{remplir(t.garde_retour, { q: poids(Math.ceil(garde)) })}</span>{/if}
            </div>
          </div>
        {/each}
      </div>
    </div>

    <div class="etape">
      <div class="gauche">
        <span class="k">{t.comment}</span>
      </div>
      <div class="voies">
        <section class="voie marge">
          <div class="photo">
            {#if photoFlotte}<img src={photoFlotte} alt="" />{/if}
            <span class="badge">{t.marge}</span>
            <h2>{t.moi_titre}</h2>
          </div>
          <div class="lignes">
            <div><span>{t.trajet}</span><span class="m">{km(distanceU)} km · {versBastion === null ? '—' : duree(versBastion)}</span></div>
            <div><span>{t.prime}</span><span class="m">{nombre(primeMoi.tx)} {monnaie.sigle}</span></div>
            <div><span>{t.civisme}</span><span class="m vert">+{primeMoi.civisme}</span></div>
            <div><span>{t.risque}</span><span class="m orange">{t.risque_val}</span></div>
            <p>{t.moi_texte}</p>
            <button class="btn" disabled={total <= 0 || versBastion === null} onclick={() => partir('moi')}>
              {remplir(t.partir, { flotte: nomFlotte(vue, choisie.numero) })}
            </button>
            {#if refusMoi}<p class="refus">{refusMoi}</p>{/if}
          </div>
        </section>
        <section class="voie">
          <div class="photo">
            <img src={imageSup} alt="" />
            <span class="badge confort">{t.confort}</span>
            <h2>{remplir(t.sup_titre, { n: (sup?.numero ?? 0) + 1 })}</h2>
          </div>
          <div class="lignes">
            <div><span>{t.jusqu_sup}</span><span class="m">{km(distanceSupU)} km · {versSup === null ? '—' : duree(versSup)}</span></div>
            <div>
              <span>{t.convoi_lib}</span>
              <span class="m">{versSup === null ? '—' : remplir(routeSup.length > 1 ? t.convoi_val : t.convoi_val_direct, { arrivee: duree(dureeSup), relais: routeSup.length - 1 })}</span>
            </div>
            <div><span>{t.prime}</span><span class="m">{nombre(primeMoi.tx)} {monnaie.sigle}</span></div>
            <div><span>{t.acheminement}</span><span class="m" class:vert={aPayer === 0} class:orange={aPayer > 0 && assezTx} class:rouge={!assezTx}>{aPayer === 0 ? remplir(t.acheminement_capitale, { tx: nombre(cout) }) : remplir(t.acheminement_val, { tx: nombre(aPayer) })}</span></div>
            <div><span>{t.civisme}</span><span class="m vert">+{primeMoi.civisme}</span></div>
            <p>{remplir(t.sup_texte, { chargement: duree(r.logistique.trains.chargement_s), livraison: duree(r.logistique.livraison_s) })}</p>
            <button class="btn2" disabled={total <= 0 || versSup === null || !assezTx} onclick={() => partir('superviseur')}>{t.deposer_btn}</button>
            {#if refusSup}<p class="refus">{refusSup}</p>{/if}
          </div>
        </section>
      </div>
    </div>
    {#if total <= 0}<p class="vide">{t.rien}</p>{/if}
  {/if}
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgba(1, 4, 10, 0.55);
  }
  .fenetre {
    position: fixed;
    z-index: 41;
    top: 50%;
    left: 50%;
    width: min(1120px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    overflow-y: auto;
    transform: translate(-50%, -50%);
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding: 24px 28px;
    background: rgba(3, 9, 18, 0.96);
    border: 1px solid rgba(67, 209, 255, 0.45);
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.6);
  }
  .tete {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
  }
  .tete > div {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  h1 {
    margin: 0;
    font: 700 34px/1.05 var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .k {
    font: 600 13px/1.2 var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .m {
    font-family: var(--mono, 'Share Tech Mono', monospace);
    font-variant-numeric: tabular-nums;
  }
  .fermer {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: none;
    color: #c9dbef;
    cursor: pointer;
  }
  .flottes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .flottes button {
    height: 34px;
    padding: 0 14px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(120, 190, 255, 0.06);
    color: #c9dbef;
    cursor: pointer;
  }
  .flottes button.choisie {
    border-color: #43d1ff;
    color: #fff;
    background: rgba(67, 209, 255, 0.12);
  }
  .etape {
    display: grid;
    grid-template-columns: 200px minmax(0, 1fr);
    gap: 20px;
    align-items: start;
  }
  .gauche {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .aide {
    font-size: 14px;
    color: #c9dbef;
  }
  .gros {
    margin-top: 8px;
    font-size: 22px;
  }
  .objets {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 14px;
  }
  .objet {
    display: flex;
    flex-direction: column;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(6, 14, 28, 0.8);
  }
  .objet img {
    width: 100%;
    height: 110px;
    object-fit: cover;
    filter: saturate(0.5) brightness(0.6);
  }
  .objet.pris {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.08);
  }
  .objet.pris img {
    filter: none;
  }
  .corps {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
  }
  .ligne {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .ligne b {
    font-weight: 600;
  }
  .note {
    font-size: 12px;
    color: #8fb0d3;
  }
  .reglage {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .reglage .m,
  .seul {
    flex: 1;
    text-align: center;
    font-size: 20px;
    color: #fff;
  }
  .btn2 {
    height: 40px;
    min-width: 40px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0 16px;
    background: rgba(120, 190, 255, 0.06);
    color: #e8f3ff;
    border: 1px solid rgba(120, 190, 255, 0.3);
    font: 600 13px var(--texte, inherit);
    cursor: pointer;
    white-space: nowrap;
  }
  .reglage .btn2 {
    width: 40px;
    padding: 0;
  }
  .btn {
    height: 44px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0 20px;
    background: #43d1ff;
    color: #03101c;
    border: 0;
    font: 700 14px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    cursor: pointer;
    white-space: nowrap;
  }
  .btn:disabled,
  .btn2:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .voies {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px;
  }
  .voie {
    display: flex;
    flex-direction: column;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(6, 14, 28, 0.9);
  }
  .voie.marge {
    border-color: #43d1ff;
  }
  .photo {
    position: relative;
    height: 130px;
    overflow: hidden;
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.8) brightness(0.75);
  }
  .photo::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, transparent 35%, rgba(2, 6, 14, 0.95));
  }
  .badge {
    position: absolute;
    z-index: 1;
    left: 16px;
    top: 14px;
    padding: 2px 10px;
    background: #43d1ff;
    color: #03101c;
    font: 700 12px var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
  }
  .badge.confort {
    background: #ffb547;
  }
  .photo h2 {
    position: absolute;
    z-index: 1;
    left: 16px;
    bottom: 10px;
    margin: 0;
    font: 700 24px var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .lignes {
    display: flex;
    flex-direction: column;
    gap: 0;
    padding: 8px 16px 14px;
  }
  .lignes > div {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
    padding: 8px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
    color: #c9dbef;
  }
  .lignes .m {
    color: #e8f3ff;
    font-size: 15px;
    text-align: right;
  }
  .lignes p {
    margin: 6px 0 12px;
    font-size: 13px;
    color: #8fb0d3;
  }
  .vert {
    color: #5fe0a0 !important;
  }
  .orange {
    color: #ffb547 !important;
  }
  .rouge {
    color: #ff6b78 !important;
  }
  .vide {
    margin: 0;
    color: #ffb547;
  }
  .lignes .refus {
    margin: 8px 0 0;
    color: #ffb547;
  }
  @media (max-width: 900px) {
    .fenetre {
      width: calc(100vw - 16px);
      max-height: calc(100dvh - 16px);
      padding: 16px 14px;
    }
    h1 {
      font-size: 26px;
    }
    .fermer {
      width: 44px;
      height: 44px;
      flex: none;
    }
    .flottes button,
    .btn,
    .btn2 {
      height: auto;
      min-height: 44px;
      white-space: normal;
    }
    .reglage .btn2 {
      width: 44px;
      min-width: 44px;
    }
    .objet {
      flex-direction: row;
    }
    .objet img {
      width: 84px;
      height: auto;
      flex: none;
    }
    .corps {
      flex: 1;
      min-width: 0;
    }
    .ligne {
      flex-wrap: wrap;
    }
    .etape,
    .voies,
    .objets {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
