<script lang="ts">
  // Le contenu de l'Entrepôt en jeu libre (maquette v4, planche « Entrepôt · Contenu », D577) : un
  // tableau trié par valeur, des filtres par famille, une case à cocher par objet que l'acheteur de
  // la Métropole favorite rachète. Les objets cochés se vendent en un lot, un seul cargo (D571).
  // Un clic sur un nom ouvre sa fiche dans le visiophone, comme une tuile de l'inventaire.
  import { jeu, nomObjet, quantiteCourte, unites } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { cocher, coches, compteLot, lot, valeur } from '../../lib/ventes.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.ventes;
  const categories: Record<string, string> = textes.jeu.categories;
  const filtres: Record<string, string> = textes.jeu.inventaire.filtres;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const catalogue = jeu.catalogue!;
  /** Les familles toujours proposées en filtre, dans cet ordre (maquette) ; les autres s'ajoutent si présentes. */
  const FAMILLES = ['ressource', 'roche', 'piece', 'combustible', 'robot'];
  /** Lignes montrées avant « + n autres objets ». */
  const VISIBLES = 11;

  /** L'acheteur de la Métropole favorite : c'est lui qui chiffre et rachète (D539, D571). */
  const acheteur = $derived(
    catalogue.metropole.ville.find((v) => v.id === vue.etat.metropole)?.acheteur ?? catalogue.metropole.ville[0].acheteur,
  );
  const nomAcheteur = $derived(compagnies[acheteur]?.nom ?? acheteur);

  const objets = $derived(
    catalogue.objets.objet
      .filter((f) => f.id !== 'hexatag')
      .map((f) => {
        const quantite = unites(f.id, vue.etat.entrepot[f.id] ?? 0);
        return { fiche: f, quantite, valeur: valeur(vue, catalogue, f.id, acheteur, quantite) };
      })
      // Un reste de moins d'une unité ne se voit pas (D538).
      .filter((o) => o.quantite >= 1 - 1e-9)
      .sort((a, b) => (b.valeur ?? -1) - (a.valeur ?? -1) || a.fiche.id.localeCompare(b.fiche.id)),
  );
  const familles = $derived([
    ...FAMILLES,
    ...[...new Set(objets.map((o) => o.fiche.categorie))].filter((c) => !FAMILLES.includes(c)),
  ]);
  let filtre = $state<string | null>(null);
  let tout = $state(false);
  const liste = $derived(filtre === null ? objets : objets.filter((o) => o.fiche.categorie === filtre));
  const montres = $derived(tout ? liste : liste.slice(0, VISIBLES));
  const reste = $derived(liste.slice(montres.length));

  const choisis = $derived(coches(acheteur));
  const compte = $derived(choisis.length > 0 ? compteLot(vue, catalogue, acheteur, choisis) : null);
  function vendreSelection() {
    lot.ouvert = true;
  }
</script>

<section class="contenu" aria-label={textes.jeu.inventaire.titre}>
  <div class="tete">
    <div class="filtres" role="group" aria-label={textes.jeu.inventaire.titre}>
      <button aria-pressed={filtre === null} onclick={() => (filtre = null)}>{t.tout} · {objets.length}</button>
      {#each familles as famille (famille)}
        <button aria-pressed={filtre === famille} onclick={() => (filtre = filtre === famille ? null : famille)}>
          {filtres[famille] ?? categories[famille] ?? famille} · {objets.filter((o) => o.fiche.categorie === famille).length}
        </button>
      {/each}
    </div>
    <span class="chez">{remplir(t.valeur_chez, { compagnie: nomAcheteur })}</span>
  </div>

  <table>
    <thead>
      <tr>
        <th scope="col" class="choix">{t.colonnes.choix}</th>
        <th scope="col">{t.colonnes.objet}</th>
        <th scope="col" class="categorie">{t.colonnes.categorie}</th>
        <th scope="col" class="nombre">{t.colonnes.quantite}</th>
        <th scope="col" class="nombre">{t.colonnes.valeur}</th>
      </tr>
    </thead>
    <tbody>
      {#each montres as o (o.fiche.id)}
        {@const photo = photoObjet(o.fiche.id)}
        {@const dessin = dessinObjet(o.fiche.id, o.fiche.categorie)}
        {@const coche = choisis.includes(o.fiche.id)}
        <tr class:coche>
          <td class="choix">
            <input
              type="checkbox"
              checked={coche}
              disabled={o.valeur === undefined}
              title={o.valeur === undefined ? remplir(t.pas_rachete, { compagnie: nomAcheteur }) : undefined}
              aria-label={nomObjet(o.fiche.id)}
              onchange={() => cocher(acheteur, o.fiche.id)}
            />
          </td>
          <td>
            <button
              class="nom"
              class:ouvert={estSelection({ genre: 'objet', objet: o.fiche.id })}
              onclick={() => basculer({ genre: 'objet', objet: o.fiche.id })}
            >
              <span class="vignette" style:--teinte={dessin.couleur ?? '#e0803a'}>
                {#if photo}<img src={photo} alt="" loading="lazy" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={16} />{/if}
              </span>
              {nomObjet(o.fiche.id)}
            </button>
          </td>
          <td class="categorie">{categories[o.fiche.categorie] ?? o.fiche.categorie}</td>
          <td class="nombre mono">{quantiteCourte(o.fiche.id, o.quantite)}</td>
          <td class="nombre mono valeur">{o.valeur === undefined ? '—' : `${nombre(o.valeur)} TX`}</td>
        </tr>
      {/each}
      {#if reste.length > 0}
        <tr class="reste">
          <td></td>
          <td colspan="2">
            <button class="plus" onclick={() => (tout = true)}>{remplir(t.autres_objets, { n: reste.length })}</button>
          </td>
          <td class="nombre mono"></td>
          <td class="nombre mono">{nombre(reste.reduce((s, o) => s + (o.valeur ?? 0), 0))} TX</td>
        </tr>
      {/if}
    </tbody>
  </table>

  {#if compte !== null}
    <div class="pied">
      <span>
        <b>{choisis.length === 1 ? t.choisis_un : remplir(t.choisis_n, { n: choisis.length })}</b>
        · {remplir(t.estimation, { tx: nombre(compte.net), compagnie: nomAcheteur })}
      </span>
      <button class="btn plein" disabled={jeu.occupe || (lot.ouvert && lot.compagnie === acheteur)} onclick={vendreSelection}>
        {t.vendre_selection}
        <Icone trace={SIGNES.droite} taille={14} />
      </button>
    </div>
  {/if}
</section>

<style>
  .contenu {
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(10px);
  }
  .tete {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 8px 12px;
    padding: 10px 12px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.16);
  }
  .filtres {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .filtres button {
    height: 32px;
    padding: 0 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: transparent;
    color: #8fb0d3;
    font: 500 13px var(--corps);
    cursor: pointer;
  }
  .filtres button[aria-pressed='true'] {
    border-color: rgba(67, 209, 255, 0.6);
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
  .chez {
    font-size: 13px;
    color: #8fb0d3;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 14px;
  }
  th {
    padding: 8px 12px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.16);
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-align: left;
    text-transform: uppercase;
  }
  td {
    padding: 4px 12px;
    color: #e8f3ff;
  }
  tbody tr:hover {
    background: rgba(67, 209, 255, 0.04);
  }
  tr.coche {
    background: rgba(67, 209, 255, 0.06);
  }
  .choix {
    width: 56px;
  }
  input[type='checkbox'] {
    width: 16px;
    height: 16px;
    accent-color: #43d1ff;
    cursor: pointer;
  }
  input[type='checkbox']:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .nom {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .nom:hover,
  .nom.ouvert {
    color: #43d1ff;
  }
  .vignette {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 28px;
    overflow: hidden;
    background: color-mix(in srgb, var(--teinte) 12%, transparent);
  }
  .vignette img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .categorie {
    color: #8fb0d3;
  }
  th.categorie {
    color: #8fb0d3;
  }
  .nombre {
    text-align: right;
  }
  .mono {
    font-family: var(--mono);
  }
  .valeur {
    color: #c9dbef;
  }
  .reste td {
    padding: 8px 12px;
    color: #8fb0d3;
  }
  .plus {
    padding: 0;
    border: 0;
    background: none;
    color: #8fb0d3;
    font: inherit;
    cursor: pointer;
  }
  .plus:hover {
    color: #43d1ff;
  }
  .pied {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 10px 16px;
    padding: 10px 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(67, 209, 255, 0.05);
    font-size: 14px;
    color: #c9dbef;
  }
  .pied b {
    color: #e8f3ff;
  }
  .pied .btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  @media (max-width: 900px) {
    .categorie {
      display: none;
    }
    td,
    th {
      padding-inline: 8px;
    }
    .choix {
      width: 36px;
    }
  }
</style>
