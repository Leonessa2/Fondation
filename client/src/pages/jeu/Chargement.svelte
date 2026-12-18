<script lang="ts">
  // Le chargement au Quai (D545, D619, D626). D1196 (Jonathan, 18/12 : « je dois d'abord sélectionner le véhicule que je
  // souhaite transférer, puis je charge ou décharge dans son stockage ») : 1. on choisit le véhicule posé à la base ;
  // 2. son stockage s'ouvre : à gauche la base, à droite le véhicule, chacun en deux catégories, l'Entrepôt (les objets
  // physiques) et la Cuve (les liquides : eau, carburant). Un clic coche ce qu'on charge ; chaque ligne à bord se décharge
  // à la quantité voulue (un liquide de la Cuve du véhicule à celle de la base). La soute reste celle de sa flotte.
  // Pendant la prise en main, on n'y voit que les pièces du véhicule à remonter.
  import { agir, enStock, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { estA, flottesFormees, liquides, nomFlotte, nomVaisseau, reservoirMax, soute, souteMax } from '../../lib/flottes';
  import { nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Circuit from './circuit/Circuit.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.chargement;
  const tl = textes.jeu.lot;
  const etape = $derived(vue.etat.tutoriel);
  const debut = $derived(etape < TUTO.LIBRE);
  const flottes = $derived(flottesFormees(vue).filter((f) => estA(f.flotte, vue.base)));

  /** Les véhicules posés à la base, chacun avec sa flotte. */
  const vehicules = $derived(
    flottes.flatMap((f) =>
      f.flotte.vaisseaux.map((v, i) => ({ cle: `${f.numero}:${i}`, numero: f.numero, flotte: f.flotte, v, nom: `${nomVaisseau(v)} ${i + 1}` })),
    ),
  );
  let choix = $state<string | null>(null);
  const choisi = $derived(vehicules.find((x) => x.cle === choix) ?? null);
  function choisir(cle: string, numero: number) {
    choix = choix === cle ? null : cle;
    ui.flotte = numero;
  }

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
  const fluides = $derived(objets.filter((o) => o.liquide));

  const placeSoute = $derived(choisi ? souteMax(choisi.flotte) - soute(choisi.flotte) : 0);
  const placeCuve = $derived(choisi ? reservoirMax(choisi.flotte) - liquides(choisi.flotte) : 0);

  /** La sélection à charger : objet → quantité voulue. */
  let selection = $state<Record<string, number>>({});
  const choisis = $derived(Object.entries(selection).filter(([id]) => enStock(id) >= 1 - 1e-9));
  const poidsDe = (lignes: [string, number][]) => lignes.reduce((s, [id, n]) => s + n * (fiche(id)?.poids_kg ?? 1), 0);
  const poidsSolide = $derived(poidsDe(choisis.filter(([id]) => !liquide(id))));
  const poidsLiquide = $derived(poidsDe(choisis.filter(([id]) => liquide(id))));
  const trop = $derived(poidsSolide > placeSoute + 1e-6 || poidsLiquide > placeCuve + 1e-6);

  function cocher(id: string) {
    if (selection[id] !== undefined) {
      delete selection[id];
      return;
    }
    // Par défaut : tout ce qui tient dans la place restante (la soute, ou la Cuve du véhicule pour un liquide).
    const unite = fiche(id)?.poids_kg ?? 1;
    const reste = liquide(id) ? Math.max(0, placeCuve - poidsLiquide) : Math.max(0, placeSoute - poidsSolide);
    const n = Math.min(enStock(id), Math.floor(reste / unite + 1e-6));
    selection[id] = Math.max(1, Math.floor(n));
  }
  function regler(id: string, delta: number) {
    const n = (selection[id] ?? 0) + delta;
    selection[id] = Math.max(1, Math.min(Math.floor(enStock(id)), n));
  }
  async function charger() {
    if (choisi === null) return;
    for (const [objet, quantite] of choisis) {
      const ok = await agir({ type: 'charger_soute', flotte: choisi.numero, objet, quantite }, remplir(t.charge, { nom: nomObjet(objet) }));
      if (!ok) break;
      delete selection[objet];
    }
  }

  /** Ce qui est à bord, en deux catégories. */
  const aBord = $derived(choisi ? Object.entries(choisi.flotte.soute).map(([o, q]) => [o, q ?? 0] as [string, number]) : []);
  const aBordSolides = $derived(aBord.filter(([o]) => !liquide(o)));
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
    const ok = await agir({ type: 'decharger_objet', flotte: choisi.numero, objet, quantite }, remplir(t.decharge, { nom: nomObjet(objet) }));
    if (ok) delete sortie[objet];
  }
</script>

{#snippet vignette(objet: string, categorie: string)}
  {@const dessin = dessinObjet(objet, categorie)}
  <span class="image">
    {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={26} />{/if}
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
          onclick={() => cocher(o.id)}
        >
          <span class="case" aria-hidden="true">{#if coche}<Icone trace={SIGNES.coche} taille={12} />{/if}</span>
          {@render vignette(o.id, o.categorie)}
          <span class="nom">{nomObjet(o.id)}</span>
          <span class="mono">{quantiteCourte(o.id, enStock(o.id))}{o.vrac ? '' : ` · ${poids(o.poids_kg)}`}</span>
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
        <span class="nom">{nomObjet(objet)} <small class="mono">{quantiteCourte(objet, q)}</small></span>
        {#if objet !== 'survivant'}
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

<Panneau titre={t.titre} badge={String(vehicules.length)}>
  {#if vehicules.length === 0}
    <div class="aucune">
      <Icone trace={BATIMENTS.quai.trace} couleur="#8fb0d3" taille={34} />
      <b>{t.aucune}</b>
    </div>
  {:else}
    <p class="etape"><span>1</span>{t.choisir_vehicule}</p>
    <div class="vehicules" role="group" aria-label={t.choisir_vehicule}>
      {#each vehicules as x (x.cle)}
        {@const ici = x.cle === choix}
        <button
          class="vehicule"
          class:ici
          class:clignote={etape === TUTO.CHARGER_PIECES && pret() && choix === null}
          aria-pressed={ici}
          onclick={() => choisir(x.cle, x.numero)}
        >
          <span class="photo">{#if photoObjet(x.v.modele)}<img src={photoObjet(x.v.modele)} alt="" />{/if}</span>
          <span class="texte">
            <b>{x.nom}</b>
            <small>{remplir(t.de_flotte, { nom: nomFlotte(vue, x.numero) })}</small>
            <small class="mono">{t.entrepot} {nombre(soute(x.flotte))} / {poids(souteMax(x.flotte))}</small>
            <small class="mono">{t.cuve} {nombre(liquides(x.flotte))} / {poids(reservoirMax(x.flotte))}</small>
          </span>
        </button>
      {/each}
    </div>

    {#if choisi === null}
      <p class="note">{t.d_abord}</p>
    {:else}
      <p class="etape"><span>2</span>{remplir(t.stockage_de, { nom: choisi.nom })}</p>
      <Circuit colonnes="minmax(0, 1fr) var(--fleche, 88px) minmax(280px, 340px)" serre="minmax(0, 1fr) var(--fleche) minmax(230px, 270px)">
        <ColonneTete titre={t.a_la_base} valeur={String(objets.length)} col={1} />
        <div class="gauche" style:--col={1}>
          <p class="k">{t.entrepot} · {solides.length}</p>
          {@render tuiles(solides, t.rien)}
          {#if !debut}
            <p class="k">{t.cuve} · {fluides.length}</p>
            {@render tuiles(fluides, t.rien_cuve)}
          {/if}
        </div>
        <FlecheFlux haut={40} col={2} />

        <ColonneTete titre={remplir(t.a_bord, { nom: choisi.nom })} valeur={nomFlotte(vue, choisi.numero)} couleur="#43d1ff" col={3} />
        <div class="soute" style:--col={3}>
          <p class="k">{t.entrepot} · {nombre(soute(choisi.flotte))} / {poids(souteMax(choisi.flotte))}</p>
          {@render lignesABord(aBordSolides, textes.jeu.vehicule.vide)}
          {#if !debut}
            <p class="k">{t.cuve} · {nombre(liquides(choisi.flotte))} / {poids(reservoirMax(choisi.flotte))}</p>
            {@render lignesABord(aBordLiquides, t.rien_cuve)}
          {/if}

          {#if choisis.length > 0}
            <p class="k">{t.a_transferer}</p>
            <ul class="lignes">
              {#each choisis as [objet, n] (objet)}
                <li>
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
              <p class="mono" class:ba={poidsSolide > placeSoute + 1e-6}>{remplir(t.poids_choisi, { kg: poids(poidsSolide), place: poids(Math.max(0, placeSoute)) })}</p>
            {/if}
            {#if poidsLiquide > 0}
              <p class="mono" class:ba={poidsLiquide > placeCuve + 1e-6}>{remplir(t.poids_cuve, { kg: poids(poidsLiquide), place: poids(Math.max(0, placeCuve)) })}</p>
            {/if}
            <button class="btn plein" class:clignote={etape === TUTO.CHARGER_PIECES && pret()} disabled={jeu.occupe || trop} onclick={() => void charger()}>
              {t.transferer}
            </button>
          {:else}
            <p class="note">{t.choisir}</p>
          {/if}
        </div>
      </Circuit>
    {/if}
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
  .vehicule.ici {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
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
  .image {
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
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 28px;
    font-size: 13px;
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
