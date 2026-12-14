<script lang="ts">
  // Le chargement d'une flotte au Quai (D545), de gauche à droite (D619, D626) : à gauche, l'Entrepôt en
  // cartes avec ses filtres ; un clic coche ce qu'on veut transférer ; à droite, la soute et la sélection,
  // chaque objet avec sa quantité, puis un seul bouton « Transférer ». Il faut que la flotte soit posée à
  // la base, et la place dans la soute dépend du niveau de soute de ses véhicules.
  // Pendant la prise en main, on n'y voit que les pièces du véhicule à remonter.
  import { agir, enStock, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { estA, flottesFormees, liquides, nomFlotte, reservoirMax, soute, souteMax } from '../../lib/flottes';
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
  const tf = textes.jeu.flotte;
  const tl = textes.jeu.lot;
  const categories: Record<string, string> = textes.jeu.categories;
  const filtres: Record<string, string> = textes.jeu.inventaire.filtres;
  const etape = $derived(vue.etat.tutoriel);
  const debut = $derived(etape < TUTO.LIBRE);
  const flottes = $derived(flottesFormees(vue).filter((f) => estA(f.flotte, vue.base)));
  const choisie = $derived(flottes.find((f) => f.numero === ui.flotte) ?? flottes[0] ?? null);
  const place = $derived(choisie ? souteMax(choisie.flotte) - soute(choisie.flotte) : 0);

  /** Ce qui se charge : tout, sauf les véhicules, l'IA et ce qui est déjà dans une machine. */
  const objets = $derived(
    jeu.catalogue!.objets.objet.filter(
      (o) =>
        !['vaisseau', 'ia', 'machine'].includes(o.categorie) &&
        (!debut || (o.categorie === 'vehicule' && etape === TUTO.CHARGER_PIECES)) &&
        (vue.etat.entrepot[o.id] ?? 0) >= 1 - 1e-9,
    ),
  );
  const familles = $derived([...new Set(objets.map((o) => o.categorie))]);
  let filtre = $state<string | null>(null);
  const liste = $derived(filtre === null ? objets : objets.filter((o) => o.categorie === filtre));

  /** La sélection : objet → quantité voulue. */
  let selection = $state<Record<string, number>>({});
  const pas = (id: string) => (fiche(id)?.vrac ? 100 : 1);
  function fiche(id: string) {
    return jeu.catalogue!.objets.objet.find((o) => o.id === id);
  }
  const choisis = $derived(Object.entries(selection).filter(([id]) => enStock(id) >= 1 - 1e-9));
  const poidsChoisi = $derived(choisis.reduce((s, [id, n]) => s + n * (fiche(id)?.poids_kg ?? 1), 0));
  const trop = $derived(poidsChoisi > place + 1e-6);

  function cocher(id: string) {
    if (selection[id] !== undefined) {
      delete selection[id];
      return;
    }
    // Par défaut : tout ce qui tient dans la place restante.
    const unite = fiche(id)?.poids_kg ?? 1;
    const reste = Math.max(0, place - poidsChoisi);
    const n = Math.min(enStock(id), Math.floor(reste / unite + 1e-6));
    selection[id] = Math.max(1, Math.floor(n));
  }
  function regler(id: string, delta: number) {
    const n = (selection[id] ?? 0) + delta;
    selection[id] = Math.max(1, Math.min(Math.floor(enStock(id)), n));
  }
  async function transferer() {
    if (choisie === null) return;
    for (const [objet, quantite] of choisis) {
      const ok = await agir(
        { type: 'charger_soute', flotte: choisie.numero, objet, quantite },
        remplir(t.charge, { nom: nomObjet(objet) }),
      );
      if (!ok) break;
      delete selection[objet];
    }
  }
</script>

{#snippet vignette(objet: string, categorie: string)}
  {@const dessin = dessinObjet(objet, categorie)}
  <span class="image">
    {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={26} />{/if}
  </span>
{/snippet}

<Panneau titre={t.titre} badge={String(flottes.length)}>
  {#if choisie === null}
    <div class="aucune">
      <Icone trace={BATIMENTS.quai.trace} couleur="#8fb0d3" taille={34} />
      <b>{t.aucune}</b>
    </div>
  {:else}
    {#if flottes.length > 1}
      <div class="flottes">
        {#each flottes as f (f.numero)}
          <button class="btn sm" aria-pressed={f.numero === choisie.numero} onclick={() => (ui.flotte = f.numero)}>
            {nomFlotte(vue, f.numero)}
          </button>
        {/each}
      </div>
    {/if}
    <Circuit colonnes="minmax(0, 1fr) var(--fleche, 88px) minmax(260px, 300px)" serre="minmax(0, 1fr) var(--fleche) minmax(210px, 240px)">
      <ColonneTete titre={t.entrepot} valeur={String(objets.length)} col={1} />
      <div class="gauche" style:--col={1}>
        {#if familles.length > 1}
          <div class="filtres" role="group" aria-label={t.entrepot}>
            <button aria-pressed={filtre === null} onclick={() => (filtre = null)}>{textes.jeu.ventes.tout} · {objets.length}</button>
            {#each familles as famille (famille)}
              <button aria-pressed={filtre === famille} onclick={() => (filtre = filtre === famille ? null : famille)}>
                {filtres[famille] ?? categories[famille] ?? famille} · {objets.filter((o) => o.categorie === famille).length}
              </button>
            {/each}
          </div>
        {/if}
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
            <li class="note">{t.rien}</li>
          {/each}
        </ul>
      </div>
      <FlecheFlux haut={40} col={2} />

      <ColonneTete
        titre={remplir(t.soute, { nom: nomFlotte(vue, choisie.numero) })}
        valeur="{nombre(soute(choisie.flotte))} / {poids(souteMax(choisie.flotte))}"
        couleur="#43d1ff"
        col={3}
      />
      <div class="soute" style:--col={3}>
        <ul class="lignes">
          {#each Object.entries(choisie.flotte.soute) as [objet, quantite] (objet)}
            <li>
              <span class="nom">{nomObjet(objet)}</span>
              <span class="mono">{quantiteCourte(objet, quantite ?? 0)}</span>
            </li>
          {:else}
            <li class="note">{textes.jeu.vehicule.vide}</li>
          {/each}
        </ul>
        {#if !debut && Object.keys(choisie.flotte.soute).some((o) => !fiche(o)?.liquide)}
          <button
            class="btn sm ghost"
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'decharger', flotte: choisie.numero }, tf.decharge)}
          >
            {t.vider}
          </button>
        {/if}
        {#if !debut}
          <!-- D976 : le Réservoir de la flotte (ses liquides) se remplit à la Cuve et s'y vide ; décharger le laisse à bord. -->
          <p class="k">{tf.reservoir} · {nombre(liquides(choisie.flotte))} / {poids(reservoirMax(choisie.flotte))}</p>
          <div class="reservoir-btns">
            <button
              class="btn sm"
              disabled={jeu.occupe || enStock('carburant') < 1 || liquides(choisie.flotte) >= reservoirMax(choisie.flotte) - 1}
              onclick={() => void agir({ type: 'remplir_reservoir', flotte: choisie.numero }, tf.reservoir_rempli)}
            >
              {tf.remplir_reservoir}
            </button>
            <button
              class="btn sm ghost"
              disabled={jeu.occupe || liquides(choisie.flotte) < 1e-9}
              onclick={() => void agir({ type: 'vider_reservoir', flotte: choisie.numero }, tf.reservoir_vide_fait)}
            >
              {tf.vider_reservoir}
            </button>
          </div>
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
          <p class="mono" class:ba={trop}>{remplir(t.poids_choisi, { kg: poids(poidsChoisi), place: poids(Math.max(0, place)) })}</p>
          <button
            class="btn plein"
            class:clignote={etape === TUTO.CHARGER_PIECES && pret()}
            disabled={jeu.occupe || trop}
            onclick={() => void transferer()}
          >
            {t.transferer}
          </button>
        {:else}
          <p class="note">{t.choisir}</p>
        {/if}
      </div>
    </Circuit>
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
  .flottes,
  .filtres {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .gauche {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .filtres button {
    height: 30px;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: transparent;
    color: #8fb0d3;
    font: 500 12px var(--corps);
    cursor: pointer;
  }
  .filtres button[aria-pressed='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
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
  .reservoir-btns {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
</style>
