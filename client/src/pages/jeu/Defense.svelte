<script lang="ts">
  // Les tourelles du Périmètre (BIBLE §5.4.3, D544) : posées depuis l'Entrepôt, elles gardent la base.
  // D575 : une tourelle se clique ; c'est la fiche (panneau d'interaction) qui propose de la retirer.
  // Dessin de la maquette v4 (D591) : un panneau « Tourelles · n / m », une carte par emplacement.
  // D627 : deux lignes, les tourelles puis le bouclier dôme, qui s'allume et s'éteint et consomme
  // énormément ; allumé, la base ne prend plus qu'une part des dégâts d'une vague (PROVISOIRE).
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { mw, nombre, pourcent, remplir } from '../../lib/format';
  import { TUTO } from '../../lib/visio.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { generationTourelle } from '../../lib/tourelles';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.defense;
  const consommation = jeu.catalogue!.production.perimetre.tourelle_mw;
  const posees = $derived(vue.etat.tourelles);
  const libres = $derived(Math.max(0, vue.places.tourelles - posees.length));

  const regles = jeu.catalogue!.production.perimetre;
  const allume = $derived(vue.etat.bouclier ?? false);
  const b = $derived(vue.bilan);
  /** Allumer le bouclier ferait dépasser ce que la Centrale fournit. */
  const tropMw = $derived(!allume && b.demande_mw + regles.bouclier_mw > b.centrale.net_mw + b.reseau_mw + 1e-9);
  function basculerBouclier() {
    void agir({ type: 'bouclier', actif: !allume }, allume ? t.bouclier_eteint : t.bouclier_allume);
  }
</script>

<Panneau
  titre={remplir(t.ligne, { n: 1, nom: t.titre })}
  badge="{posees.length} / {vue.places.tourelles}"
  droite={t.poser}
  aide={t.protege}
>
  <ul>
    {#each posees as objet, position (position)}
      {@const choisie = estSelection({ genre: 'tourelle', position })}
      <li>
        <button class="place" class:choisie aria-pressed={choisie} title={nomObjet(objet)} onclick={() => basculer({ genre: 'tourelle', position })}>
          <span class="photo"><img src={photoObjet(objet)} alt="" /></span>
          <span class="nom">
            <b>{nomObjet(objet)}</b>
            <span class="v">{nombre(consommation[generationTourelle(objet)] ?? 0, 1)}<small> MW</small></span>
          </span>
          <span class="sous">{t.posee}</span>
        </button>
      </li>
    {/each}
    {#each { length: libres }, i (i)}
      <li class="place libre">
        <Icone trace={SIGNES.plus} taille={16} couleur="#6f88ad" />
        <span>{t.libre}</span>
        <small>{t.libre_sous}</small>
      </li>
    {/each}
  </ul>
</Panneau>

{#if vue.etat.tutoriel >= TUTO.LIBRE}
  <Panneau
    titre={remplir(t.ligne, { n: 2, nom: t.bouclier })}
    badge={allume ? t.allume : t.eteint}
    ton={allume ? 'vert' : 'neutre'}
    aide={t.bouclier_aide}
  >
    <div class="bouclier" class:allume>
      <button class="interrupteur-btn" aria-pressed={allume} disabled={jeu.occupe} onclick={basculerBouclier}>
        <span class="interrupteur"><span></span></span>
        <b>{allume ? t.eteindre : t.allumer}</b>
      </button>
      <div class="conso">
        <span class="gros">{mw(regles.bouclier_mw)}</span>
        <span class="k">{t.bouclier_conso}</span>
      </div>
      <p class="effet">{remplir(t.bouclier_effet, { part: pourcent(regles.bouclier_degats * 100) })}</p>
      {#if tropMw}<p class="wa">{remplir(t.bouclier_trop, { mw: nombre(b.centrale.net_mw + b.reseau_mw) })}</p>{/if}
    </div>
  </Panneau>
{/if}

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, var(--item-largeur));
    gap: 8px;
  }
  .place {
    display: flex;
    flex-direction: column;
    width: var(--item-largeur);
    min-height: var(--item-hauteur);
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: inherit;
    text-align: left;
  }
  button.place {
    cursor: pointer;
  }
  button.place:hover,
  .place.choisie {
    border-color: #43d1ff;
  }
  .photo {
    display: block;
    flex: none;
    height: var(--item-photo);
    overflow: hidden;
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* V5 (9) : le nom en entier (deux lignes au plus), la puissance dessous. */
  .nom {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    min-width: 0;
    padding: 4px 0 0;
  }
  .nom b {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    font: 400 13px/1.2 var(--corps);
  }
  .v {
    font: 12px var(--mono);
    white-space: nowrap;
  }
  .v small {
    font-size: 11px;
    color: #6f88ad;
  }
  .sous {
    padding: 0;
    font-size: 12px;
    color: #6f88ad;
  }
  .place.libre {
    align-items: center;
    justify-content: center;
    gap: 5px;
    padding: 10px;
    border: 1px dashed rgba(120, 190, 255, 0.35);
    background: rgba(4, 10, 22, 0.4);
    color: #c9dbef;
    font-size: 13px;
    text-align: center;
  }
  .place.libre small {
    font-size: 12px;
    color: #6f88ad;
  }
  .bouclier {
    display: grid;
    grid-template-columns: auto auto minmax(0, 1fr);
    align-items: center;
    gap: 12px 28px;
    padding: 16px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.7);
  }
  .bouclier.allume {
    border-color: rgba(95, 224, 160, 0.5);
    background: radial-gradient(ellipse at 20% 0%, rgba(95, 224, 160, 0.12), rgba(4, 10, 22, 0.8) 70%);
  }
  .interrupteur-btn {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0;
    border: 0;
    background: none;
    color: #e8f3ff;
    cursor: pointer;
  }
  .interrupteur-btn:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .interrupteur-btn b {
    font: 700 12px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .interrupteur {
    flex: none;
    position: relative;
    width: 40px;
    height: 22px;
    border-radius: 11px;
    background: rgba(120, 190, 255, 0.15);
  }
  .interrupteur span {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #6f88ad;
    transition: left 0.15s;
  }
  [aria-pressed='true'] .interrupteur {
    background: rgba(95, 224, 160, 0.3);
  }
  [aria-pressed='true'] .interrupteur span {
    left: 21px;
    background: #5fe0a0;
  }
  .conso {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .gros {
    font: 28px/1 var(--mono);
    color: #ffb547;
  }
  .k {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    color: #ffb547;
    text-transform: uppercase;
  }
  .effet {
    font-size: 14px;
    color: #c9dbef;
  }
  .wa {
    grid-column: 1 / -1;
    font-size: 14px;
    color: #ffcf7a;
  }
  @container (max-width: 619.98px) {
    .bouclier {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
