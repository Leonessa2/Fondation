<script lang="ts">
  // Le chargement au Quai (D545, D619, D626). D1196 (Preda, 18/12 : « je dois d'abord sélectionner le véhicule que je
  // souhaite transférer, puis je charge ou décharge dans son stockage ») : 1. on choisit le véhicule posé à la base ;
  // 2. son stockage s'ouvre : à gauche la base, à droite le véhicule, chacun en deux catégories, l'Entrepôt (les objets
  // physiques) et la Cuve (les liquides : eau, carburant), l'une sous l'autre (D1561, Preda, 23/12 : « à la base, je veux
  // voir Entrepôt et en dessous Cuve »), avec leur jauge. Un clic coche ce qu'on charge ; chaque ligne à bord se décharge
  // à la quantité voulue (un liquide de la Cuve du véhicule à celle de la base). D1424 (Preda, 21/12 : « chaque véhicule a
  // son stockage ») : on charge et on décharge le stockage de ce véhicule-là.
  // D1197 (Preda, 18/12) : trois niveaux, un dossier par flotte, puis ses véhicules, puis le stockage du véhicule. La
  // soute se surcharge (jusqu'à une limite) : la flotte va moins vite tant qu'on ne l'a pas allégée (D1438).
  // Pendant la prise en main, on n'y voit que les pièces du véhicule à remonter.
  import { agir, enStock, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { passager } from '../../lib/depots';
  import { tick, untrack } from 'svelte';
  import { aCharger } from '../../lib/a-charger.svelte';
  import { cuveMax } from '../../lib/batiments';
  import { cheminFlotte } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { deborde, destination, estA, estMunition, flottesFormees, liquides, munitionsAuPoste, munitionsMax, nomFlotte, partager, nomLieu, nomNumerote, placeDe, porteVehicule, surchargePct, reservoirMax, reservoirVehicule, soute, souteMax, souteVehicule, tempsQuai } from '../../lib/flottes';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import MarqueBatiment from '../../lib/MarqueBatiment.svelte';
  import { teinteCategorie } from '../../lib/couleurs-categories';
  import { BATIMENTS, dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Circuit from './circuit/Circuit.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import JaugeStockage from './circuit/JaugeStockage.svelte';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.chargement;
  const tl = textes.jeu.lot;
  const etape = $derived(vue.etat.tutoriel);
  const debut = $derived(etape < TUTO.LIBRE);
  const flottes = $derived(flottesFormees(vue).filter((f) => estA(f.flotte, vue.base)));
  /** B-QUA (D1432) : les flottes qui ne sont pas à la base ; le Quai dit où elles sont. */
  const ailleurs = $derived(debut ? [] : flottesFormees(vue).filter((f) => !estA(f.flotte, vue.base)));

  /** Le dossier ouvert (une flotte), puis le véhicule choisi dans ce dossier. */
  let dossier = $state<number | null>(null);
  const ouverte = $derived(flottes.find((f) => f.numero === dossier) ?? null);
  /** Les véhicules de la flotte ouverte. */
  const vehicules = $derived(
    ouverte ? ouverte.flotte.vaisseaux.map((v, i) => ({ cle: `${ouverte.numero}:${i}`, position: i, numero: ouverte.numero, flotte: ouverte.flotte, v, nom: nomNumerote(v, i) })) : [],
  );
  let choix = $state<string | null>(null);
  const choisi = $derived(vehicules.find((x) => x.cle === choix) ?? null);
  function ouvrir(numero: number) {
    dossier = numero;
    const f = flottes.find((x) => x.numero === numero);
    // D1514 : un seul véhicule : rien à choisir, son stockage s'ouvre.
    choix = !debut && f?.flotte.vaisseaux.length === 1 ? `${numero}:0` : null;
    ui.flotte = numero;
  }
  // D1514 : une seule flotte à quai : elle s'ouvre d'elle-même (« ← Flottes » y ramène). Pas pendant la prise en main, qui
  // montre les deux gestes.
  untrack(() => {
    if (!debut && flottes.length === 1) ouvrir(flottes[0].numero);
  });
  function choisir(cle: string) {
    choix = cle;
  }
  const surcharge = jeu.catalogue!.flottes.regles.surcharge_soute_pct ?? 0;

  function fiche(id: string) {
    return jeu.catalogue!.objets.objet.find((o) => o.id === id);
  }
  const liquide = (id: string) => fiche(id)?.liquide ?? false;
  const pas = (id: string) => (fiche(id)?.vrac ? 100 : 1);

  /** Ce qui se charge : tout, sauf les véhicules, l'IA et ce qui est déjà dans une machine. */
  const objets = $derived(
    jeu.catalogue!.objets.objet.filter(
      (o) =>
        !['vaisseau', 'ia', 'machine'].includes(o.categorie) &&
        (!debut || (o.categorie === 'vehicule' && etape === TUTO.CHARGER_PIECES)) &&
        (vue.etat.entrepot[o.id] ?? 0) >= 1 - 1e-9,
    ),
  );
  const solides = $derived(objets.filter((o) => !o.liquide));
  const cuveBase = $derived(jeu.catalogue!.objets.objet.reduce((s, o) => s + (o.liquide ? (vue.etat.entrepot[o.id] ?? 0) * o.poids_kg : 0), 0));
  const fluides = $derived(objets.filter((o) => o.liquide));

  const placeSoute = $derived(choisi ? souteVehicule(choisi.v) - porteVehicule(choisi.v) : 0);
  /** D2018 : la place qui reste aux munitions dans son Poste de combat. */
  const placePoste = $derived(choisi ? munitionsMax(choisi.v) - munitionsAuPoste(choisi.v) : 0);
  const placeCuve = $derived(choisi ? reservoirVehicule(choisi.v) - porteVehicule(choisi.v, true) : 0);

  /** La sélection à charger : objet → quantité voulue. */
  let selection = $state<Record<string, number>>({});
  const choisis = $derived(Object.entries(selection).filter(([id]) => enStock(id) >= 1 - 1e-9));
  const poidsDe = (lignes: [string, number][]) => lignes.reduce((s, [id, n]) => s + n * (fiche(id)?.poids_kg ?? 1), 0);
  const poidsTout = $derived(poidsDe(choisis.filter(([id]) => !liquide(id))));
  const poidsMunitions = $derived(Math.min(Math.max(0, placePoste), poidsDe(choisis.filter(([id]) => estMunition(id)))));
  const poidsSolide = $derived(poidsTout - poidsMunitions);
  const poidsLiquide = $derived(poidsDe(choisis.filter(([id]) => liquide(id))));
  /** D1197 : au-delà de la contenance, la soute se surcharge jusqu'à une limite ; le Réservoir, jamais. */
  const limiteSoute = $derived(choisi ? souteVehicule(choisi.v) * (1 + surcharge / 100) - porteVehicule(choisi.v) : 0);
  const trop = $derived(poidsSolide > limiteSoute + 1e-6 || poidsLiquide > placeCuve + 1e-6);
  const surchargera = $derived(poidsSolide > placeSoute + 1e-6 && !trop);

  function cocher(id: string) {
    if (selection[id] !== undefined) {
      delete selection[id];
      return;
    }
    // Par défaut : tout ce qui tient dans la place restante (la soute, ou la Cuve du véhicule pour un liquide).
    const unite = fiche(id)?.poids_kg ?? 1;
    const poste = estMunition(id) ? Math.max(0, placePoste - poidsMunitions) : 0;
    const reste = liquide(id) ? Math.max(0, placeCuve - poidsLiquide) : poste >= 1 ? poste : Math.max(0, placeSoute - poidsSolide);
    const n = Math.min(enStock(id), Math.floor(reste / unite + 1e-6));
    selection[id] = Math.max(1, Math.floor(n));
  }
  function regler(id: string, delta: number) {
    const n = (selection[id] ?? 0) + delta;
    selection[id] = Math.max(1, Math.min(Math.floor(enStock(id)), n));
  }
  // D1432 (B-ENT3) : ce que le joueur a choisi à l'Entrepôt arrive coché ; une seule flotte, un seul véhicule : ouverts.
  $effect(() => {
    if (debut || aCharger.objets.length === 0) return;
    if (dossier === null && flottes.length === 1) ouvrir(flottes[0].numero);
    if (choix === null && vehicules.length === 1) choisir(vehicules[0].cle);
    if (choisi === null) return;
    const recus = [...aCharger.objets];
    aCharger.objets = [];
    untrack(() => {
      for (const id of recus) if (selection[id] === undefined && objets.some((o) => o.id === id)) cocher(id);
    });
    void montrerCharger();
  });
  /** D1746 : sur téléphone, ce qui arrive coché est loin sous la liste : on amène « Charger à bord » à l'écran. */
  let boutonCharger = $state<HTMLButtonElement | null>(null);
  async function montrerCharger() {
    await tick();
    // Après la page, qui se place elle-même à l'ouverture.
    requestAnimationFrame(() =>
      requestAnimationFrame(() => {
        const cadre = boutonCharger?.getBoundingClientRect();
        if (cadre && (cadre.top < 0 || cadre.bottom > innerHeight - 80)) boutonCharger?.scrollIntoView({ block: 'center' });
      }),
    );
  }
  // D1356 : pendant la prise en main, le Fox est déjà choisi et ses pièces cochées : un clic les charge toutes.
  let precoche = false;
  $effect(() => {
    if (etape !== TUTO.CHARGER_PIECES) return;
    if (dossier === null && flottes.length === 1) ouvrir(flottes[0].numero);
    if (choix === null && vehicules.length === 1) choisir(vehicules[0].cle);
    if (choisi && !precoche && solides.length > 0) {
      precoche = true;
      for (const o of solides) if (selection[o.id] === undefined) cocher(o.id);
    }
  });
  async function charger() {
    if (choisi === null) return;
    for (const [objet, quantite] of choisis) {
      const ok = await agir({ type: 'charger_soute', flotte: choisi.numero, objet, quantite, position: choisi.position }, remplir(t.charge, { nom: nomObjet(objet) }));
      if (!ok) break;
      delete selection[objet];
    }
  }

  /** Ce qui est à bord, en deux catégories. */
  const aBord = $derived(choisi ? Object.entries(choisi.v.soute ?? {}).map(([o, q]) => [o, q ?? 0] as [string, number]) : []);
  const partage = $derived(partager(choisi?.v.soute ?? {}, choisi ? munitionsAuPoste(choisi.v) : 0));
  const aBordSolides = $derived(partage.stockage.filter(([o]) => !liquide(o)));
  const aBordLiquides = $derived(aBord.filter(([o]) => liquide(o)));
  /** La quantité à décharger, par objet (tout, par défaut). */
  let sortie = $state<Record<string, number>>({});
  const aSortir = (objet: string, max: number) => Math.min(max, sortie[objet] ?? max);
  function reglerSortie(objet: string, max: number, delta: number) {
    const n = aSortir(objet, max) + delta;
    sortie[objet] = Math.max(1, Math.min(Math.floor(max), n));
  }
  async function decharger(objet: string, max: number) {
    if (choisi === null) return;
    const quantite = fiche(objet)?.vrac ? aSortir(objet, max) : Math.floor(aSortir(objet, max));
    const ok = await agir({ type: 'decharger_objet', flotte: choisi.numero, objet, quantite, position: choisi.position }, remplir(t.decharge, { nom: nomObjet(objet) }));
    if (ok) delete sortie[objet];
  }
</script>

{#snippet vignette(objet: string, categorie: string, combien: number)}
  {@const dessin = dessinObjet(objet, categorie)}
  <span class="image">
    {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={26} />{/if}
    <!-- D2023 (Preda, 28/12 : « dans la vue Quai je dois voir aussi les icônes comme dans l'Entrepôt »). -->
    <span class="combien">{quantiteCourte(objet, combien)}</span>
    {#if !debut}<MarqueBatiment {objet} coin />{/if}
  </span>
{/snippet}

<!-- D2023 : la même image, en petit, devant chaque ligne à bord ou à transférer. -->
{#snippet mini(objet: string)}
  {@const dessin = dessinObjet(objet, fiche(objet)?.categorie ?? '')}
  <span class="mini" style:--groupe={teinteCategorie(fiche(objet)?.categorie ?? '')}>
    {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={20} />{/if}
  </span>
{/snippet}

{#snippet tuiles(liste: typeof objets, vide: string)}
  <ul class="tuiles">
    {#each liste as o (o.id)}
      {@const coche = selection[o.id] !== undefined}
      <li>
        <button
          class="tuile"
          class:coche
          class:clignote={etape === TUTO.CHARGER_PIECES && pret() && !coche && o.id === objets[0].id}
          aria-pressed={coche}
          style:--groupe={teinteCategorie(o.categorie)}
          onclick={() => cocher(o.id)}
        >
          <span class="case" aria-hidden="true">{#if coche}<Icone trace={SIGNES.coche} taille={12} />{/if}</span>
          {@render vignette(o.id, o.categorie, enStock(o.id))}
          <span class="nom">{nomObjet(o.id)}</span>
          {#if !o.vrac && o.poids_kg > 0}<span class="mono">{poids(o.poids_kg)}</span>{/if}
        </button>
      </li>
    {:else}
      <li class="note">{vide}</li>
    {/each}
  </ul>
{/snippet}

{#snippet lignesABord(liste: [string, number][], vide: string)}
  <ul class="lignes">
    {#each liste as [objet, q] (objet)}
      {@const n = aSortir(objet, q)}
      <li>
        {@render mini(objet)}
        <span class="nom">{nomObjet(objet)} <small class="mono">{quantiteCourte(objet, q)}</small></span>
        {#if !passager(objet)}
          <span class="sortir">
            <span class="nombre" role="group" aria-label={t.quantite_decharger}>
              <button aria-label={tl.moins} disabled={n <= 1} onclick={() => reglerSortie(objet, q, -pas(objet))}>−</button>
              <output>{quantiteCourte(objet, n)}</output>
              <button aria-label={tl.plus} disabled={n >= q - 1e-9} onclick={() => reglerSortie(objet, q, pas(objet))}>+</button>
            </span>
            <button class="btn sm ghost" disabled={jeu.occupe || debut} onclick={() => void decharger(objet, q)}>{t.decharger}</button>
          </span>
        {/if}
      </li>
    {:else}
      <li class="note">{vide}</li>
    {/each}
  </ul>
{/snippet}

<Panneau titre={t.titre} badge={String(flottes.length)}>
  {#if flottes.length === 0 && ailleurs.length === 0}
    <div class="aucune">
      <Icone trace={BATIMENTS.quai.trace} couleur="#8fb0d3" taille={34} />
      <b>{t.aucune}</b>
    </div>
  {:else if flottes.length === 0}
    <p class="note">{t.aucune}</p>
  {:else if ouverte === null}
    <p class="etape"><span>1</span>{t.choisir_flotte}</p>
    <div class="vehicules" role="group" aria-label={t.choisir_flotte}>
      {#each flottes as f (f.numero)}
        <button class="vehicule dossier" class:clignote={etape === TUTO.CHARGER_PIECES && pret()} onclick={() => ouvrir(f.numero)}>
          <span class="photo">{#if photoObjet(f.flotte.vaisseaux[0]?.modele ?? '')}<img src={photoObjet(f.flotte.vaisseaux[0].modele)} alt="" />{/if}</span>
          <span class="texte">
            <b>{nomFlotte(vue, f.numero)}</b>
            <small>{remplir(t.n_vehicules, { n: f.flotte.vaisseaux.length })}</small>
            <small class="mono">{t.entrepot} {nombre(soute(f.flotte))} / {poids(souteMax(f.flotte))}</small>
            <small class="mono">{t.cuve} {nombre(liquides(f.flotte))} / {poids(reservoirMax(f.flotte))}</small>
            {#if deborde(f.flotte)}<small class="alerte">{t.surchargee}</small>{/if}
          </span>
        </button>
      {/each}
    </div>
  {:else}
    <!-- D1416 : pas la classe « fil » : c'est la barre fine de 6 px de styles.css, elle écrasait ce menu. -->
    <nav class="chemin">
      <button class="btn sm ghost" onclick={() => (dossier = null)}>← {t.flottes}</button>
      <span>{nomFlotte(vue, ouverte.numero)}</span>
      {#if choisi}<span>›</span><button class="btn sm ghost" onclick={() => (choix = null)}>{t.vehicules}</button><span>{choisi.nom}</span>{/if}
    </nav>
    {#if choisi === null}
      <p class="etape"><span>2</span>{t.choisir_vehicule}</p>
      <div class="vehicules" role="group" aria-label={t.choisir_vehicule}>
        {#each vehicules as x (x.cle)}
          <button class="vehicule" class:clignote={etape === TUTO.CHARGER_PIECES && pret()} onclick={() => choisir(x.cle)}>
            <span class="photo">{#if photoObjet(x.v.modele)}<img src={photoObjet(x.v.modele)} alt="" />{/if}</span>
            <span class="texte">
              <b>{x.nom}</b>
              <small>{remplir(t.de_flotte, { nom: nomFlotte(vue, x.numero) })}</small>
              <small class="mono">{t.entrepot} {nombre(porteVehicule(x.v))} / {poids(souteVehicule(x.v))}</small>
              <small class="mono">{t.cuve} {nombre(porteVehicule(x.v, true))} / {poids(reservoirVehicule(x.v))}</small>
            </span>
          </button>
        {/each}
      </div>
    {:else}
      <p class="etape">{#if debut || flottes.length > 1 || vehicules.length > 1}<span>3</span>{/if}{remplir(t.stockage_de, { nom: choisi.nom })}</p>
      {#if deborde(choisi.flotte)}<p class="alerte">{remplir(t.surchargee_texte, { n: nombre(surchargePct(choisi.flotte)) })}</p>{/if}
      <Circuit colonnes="minmax(0, 1fr) var(--fleche, 88px) minmax(280px, 340px)" serre="minmax(0, 1fr) var(--fleche) minmax(230px, 270px)">
        <ColonneTete titre={t.a_la_base} valeur={String(objets.length)} col={1} />
        <div class="gauche" style:--col={1}>
          <section class="part">
            {#if debut}<p class="k">{t.entrepot} · {solides.length}</p>{:else}<JaugeStockage nom={t.entrepot} kg={vue.bilan.entrepot_kg} max={vue.bilan.entrepot_capacite_kg} couleur="#43d1ff" />{/if}
            {@render tuiles(solides, t.rien)}
          </section>
          {#if !debut}
            <section class="part">
              <JaugeStockage nom={t.cuve} kg={cuveBase} max={cuveMax(jeu.catalogue!, vue)} couleur="#43d1ff" />
              {@render tuiles(fluides, t.rien_cuve)}
            </section>
          {/if}
        </div>
        <FlecheFlux haut={40} col={2} />

        <ColonneTete titre={remplir(t.a_bord, { nom: choisi.nom })} valeur={nomFlotte(vue, choisi.numero)} couleur="#43d1ff" col={3} />
        <div class="soute" style:--col={3}>
          <JaugeStockage nom={t.entrepot} kg={porteVehicule(choisi.v)} max={souteVehicule(choisi.v)} couleur="#43d1ff" />
          {@render lignesABord(aBordSolides, textes.jeu.vehicule.vide)}
          {#if !debut && munitionsMax(choisi.v) > 0}
            <JaugeStockage nom={textes.jeu.stockage.munitions} kg={munitionsAuPoste(choisi.v)} max={munitionsMax(choisi.v)} couleur="#43d1ff" />
            {@render lignesABord(partage.poste, textes.jeu.stockage.vide)}
          {/if}
          {#if !debut}
            <JaugeStockage nom={t.cuve} kg={porteVehicule(choisi.v, true)} max={reservoirVehicule(choisi.v)} couleur="#43d1ff" />
            {@render lignesABord(aBordLiquides, t.rien_cuve)}
          {/if}

          {#if choisis.length > 0}
            <p class="k">{t.a_transferer}</p>
            <ul class="lignes">
              {#each choisis as [objet, n] (objet)}
                <li>
                  {@render mini(objet)}
                  <span class="nom">{nomObjet(objet)}</span>
                  <span class="nombre" role="group" aria-label={tl.quantite}>
                    <button aria-label={tl.moins} disabled={n <= 1} onclick={() => regler(objet, -pas(objet))}>−</button>
                    <output>{quantiteCourte(objet, n)}</output>
                    <button aria-label={tl.plus} disabled={n >= Math.floor(enStock(objet))} onclick={() => regler(objet, pas(objet))}>+</button>
                  </span>
                </li>
              {/each}
            </ul>
            {#if poidsSolide > 0}
              <p class="mono" class:ba={trop} class:jaune={surchargera}>{remplir(t.poids_choisi, { kg: poids(poidsSolide), place: poids(Math.max(0, placeSoute)) })}</p>
            {/if}
            {#if poidsMunitions > 0}
              <p class="mono">{remplir(t.poids_poste, { kg: poids(poidsMunitions), place: poids(Math.max(0, placePoste)) })}</p>
            {/if}
            {#if poidsLiquide > 0}
              <p class="mono" class:ba={poidsLiquide > placeCuve + 1e-6}>{remplir(t.poids_cuve, { kg: poids(poidsLiquide), place: poids(Math.max(0, placeCuve)) })}</p>
            {/if}
            {#if !debut && poidsTout > 0}<p class="mono">{textes.jeu.vehicule.au_quai} · {duree(tempsQuai(choisi.v, poidsTout))}</p>{/if}
            {#if surchargera}<p class="alerte">{t.surcharge_avertit}</p>{/if}
            <button bind:this={boutonCharger} class="btn plein" class:clignote={etape === TUTO.CHARGER_PIECES && pret()} disabled={jeu.occupe || trop} onclick={() => void charger()}>
              {t.transferer}
            </button>
          {:else}
            <p class="note">{t.choisir}</p>
          {/if}
        </div>
      </Circuit>
    {/if}
  {/if}
  {#if ailleurs.length > 0 && ouverte === null}
    <ul class="ailleurs">
      {#each ailleurs as f (f.numero)}
        {@const vers = destination(f.flotte)}
        <li>
          <span><b>{nomFlotte(vue, f.numero)}</b> <small>{vers ? remplir(t.vers, { lieu: nomLieu(vue, vers) }) : nomLieu(vue, placeDe(f.flotte, vue.maintenant))}</small></span>
          <button class="btn sm ghost" onclick={() => aller(cheminFlotte(f.numero))}>{t.voir}</button>
        </li>
      {/each}
    </ul>
  {/if}
</Panneau>

<style>
  .aucune {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    min-height: 200px;
    border: 1px dashed rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.4);
    text-align: center;
  }
  .aucune b {
    font: 600 20px var(--corps);
    color: #e8f3ff;
  }
  .ailleurs {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 620px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .ailleurs li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
  }
  .ailleurs b {
    font: 700 14px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .ailleurs small {
    font-size: 13px;
    color: #8fb0d3;
  }
  :global(.fd.etroit) .ailleurs .btn {
    min-height: 44px;
  }
  .etape {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 4px 0 8px;
    font: 700 13px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  .etape span {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border: 1px solid #43d1ff;
    font: 700 12px var(--mono);
    color: #43d1ff;
  }
  .vehicules {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 14px;
  }
  .vehicule {
    display: flex;
    align-items: stretch;
    gap: 10px;
    width: 300px;
    padding: 0 10px 0 0;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.7);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
  }
  .vehicule:hover {
    border-color: rgba(67, 209, 255, 0.6);
  }

  .photo {
    flex: none;
    width: 86px;
    height: 86px;
    overflow: hidden;
    background: #02060e;
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .texte {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 2px;
    min-width: 0;
  }
  .texte b {
    font: 700 15px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .texte small {
    font-size: 12px;
    color: #8fb0d3;
  }
  .part {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .part + .part {
    margin-top: 12px;
    padding-top: 16px;
    border-top: 1px solid rgba(120, 190, 255, 0.16);
  }
  .chemin {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-bottom: 10px;
    font: 600 13px var(--corps);
    color: #8fb0d3;
  }
  .alerte {
    color: #ffb347;
    font-size: 13px;
  }
  .mono.jaune {
    color: #ffb347;
  }
  .gauche {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  /* Les cartes ont toutes la même taille (D626). */
  .tuiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, var(--item-largeur));
    gap: 8px;
  }
  .tuile {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 3px;
    width: var(--item-largeur);
    height: var(--item-hauteur);
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-top: 2px solid color-mix(in srgb, var(--groupe, #8a96a6) 70%, transparent);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
  }
  .tuile:hover {
    border-color: rgba(67, 209, 255, 0.6);
  }
  .tuile.coche {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .case {
    position: absolute;
    top: 10px;
    left: 10px;
    z-index: 1;
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    border: 1px solid rgba(143, 176, 211, 0.7);
    background: rgba(2, 6, 14, 0.85);
    color: #43d1ff;
  }
  .combien {
    position: absolute;
    right: 4px;
    bottom: 4px;
    padding: 2px 6px;
    border: 1px solid rgba(120, 190, 255, 0.35);
    background: rgba(2, 6, 14, 0.85);
    color: #7fe8ff;
    font: 700 12px/1.2 var(--mono);
  }
  .mini {
    flex: none;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    overflow: hidden;
    border-left: 2px solid color-mix(in srgb, var(--groupe, #8a96a6) 70%, transparent);
    background: rgba(2, 6, 14, 0.8);
  }
  .mini img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .image {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
    height: var(--item-photo);
    overflow: hidden;
    background: rgba(2, 6, 14, 0.8);
  }
  .image img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    min-width: 0;
    font-size: 13px;
    color: #e8f3ff;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .mono {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .mono.ba {
    color: #ff6b6b;
  }
  .soute {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 8px;
    padding: 10px;
    border: 1px solid rgba(67, 209, 255, 0.4);
    background: linear-gradient(180deg, rgba(67, 209, 255, 0.08), rgba(4, 10, 22, 0.8) 60%);
  }
  .soute > .btn {
    width: 100%;
  }
  .k {
    margin-top: 4px;
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    color: #43d1ff;
    text-transform: uppercase;
  }
  .lignes {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .lignes li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 28px;
    font-size: 13px;
  }
  .lignes .nom {
    flex: 1 1 120px;
  }
  .sortir {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .nombre {
    flex: none;
    display: flex;
    align-items: stretch;
    border: 1px solid rgba(120, 190, 255, 0.3);
  }
  .nombre button {
    width: 24px;
    border: 0;
    background: transparent;
    color: #9fdcff;
    font: 700 15px var(--mono);
    cursor: pointer;
  }
  .nombre button:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
  output {
    display: grid;
    place-items: center;
    min-width: 54px;
    padding: 0 4px;
    font: 700 12px var(--mono);
    color: #e8f3ff;
  }
</style>
