<script lang="ts">
  // Le hangar du Spatioport (D536, D537) : les vaisseaux actifs, les seuls à pouvoir former une
  // flotte. Un clic sur un emplacement ouvre sa fiche dans le visiophone (activer, désactiver).
  // Les emplacements et les flottes viennent avec le niveau du bâtiment. D627 : deux hangars, un pour
  // les véhicules qui volent, un pour ceux qui roulent. PROVISOIRE : ils se partagent les places.
  import { jeu } from '../../lib/base.svelte';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { domaineVaisseau, manquants, nomVaisseau } from '../../lib/flottes';
  import { attente } from '../../lib/visio.svelte';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import Panneau from './circuit/Panneau.svelte';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.hangar;
  const vaisseaux = $derived(vue.etat.hangar);
  const libres = $derived(Math.max(0, vue.places.vaisseaux - vaisseaux.length));
  const pas = jeu.catalogue!.production.spatioport.places_tous_les;
  /** Les vaisseaux de chaque hangar, avec leur rang dans le Spatioport (pour la fiche). */
  const groupes = $derived(
    (['air', 'terre'] as const).map((domaine) => ({
      domaine,
      liste: vaisseaux
        .map((v, i) => ({ v, i }))
        .filter(({ v }) => (domaineVaisseau(v) === 'air' ? 'air' : 'terre') === domaine),
    })),
  );
  const prochain = $derived((Math.floor((vue.etat.batiments.spatioport?.niveau ?? 0) / pas) + 1) * pas);
</script>

<Panneau
  titre={t.titre}
  badge="{vaisseaux.length} / {vue.places.vaisseaux}"
  droite={remplir(t.flottes, { n: vue.places.flottes })}
>
  <div class="hangars">
    {#each groupes as g (g.domaine)}
      <section class="hangar">
        <h4>{g.domaine === 'air' ? t.air : t.sol} <span>{g.liste.length}</span></h4>
        <ul>
          {#each g.liste as { v: vaisseau, i } (i)}
            <li>
              <button
                class="place"
                class:carcasse={manquants(vaisseau).length > 0}
                class:clignote={attente() === 'carcasse'}
                class:choisie={estSelection({ genre: 'vaisseau', position: i })}
                onclick={() => basculer({ genre: 'vaisseau', position: i })}
              >
                {#if photoObjet(vaisseau.modele)}
                  <img src={photoObjet(vaisseau.modele)} alt="" />
                {:else}
                  {@const dessin = dessinObjet(vaisseau.modele, 'vaisseau')}
                  <Icone trace={dessin.trace} couleur={dessin.couleur} taille={46} />
                {/if}
                <span class="nom">{nomVaisseau(vaisseau)}</span>
                {#if manquants(vaisseau).length > 0}<span class="nom petit">{t.carcasse}</span>{/if}
              </button>
            </li>
          {/each}
          {#if libres > 0}
            <li>
              <!-- D1151 : la place libre ne se clique pas ; un véhicule s'active depuis l'inventaire. -->
              <span class="place libre">
                <span>{t.libre}</span>
                <small>{g.domaine === 'air' ? t.libre_air : t.libre_sol}</small>
                <!-- B-SPA (D1432) : ce que change un véhicule rangé ici, dit dans la case et non plus en bas de page. -->
                <small>{t.libre_actif}</small>
              </span>
            </li>
          {/if}
        </ul>
      </section>
    {/each}
  </div>
  <p class="partage">
    {remplir(t.partage, { n: libres })}
    {#if prochain <= jeu.catalogue!.batiments.regles.niveau_max}
      <span class="ferme"><Icone trace={SIGNES.cadenas} taille={14} />{remplir(t.prochain_plus, { n: prochain })}</span>
    {/if}
  </p>
</Panneau>

<style>
  .hangars {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr));
    gap: 12px;
  }
  .hangar {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.5);
  }
  h4 {
    display: flex;
    align-items: baseline;
    gap: 10px;
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  h4 span {
    font: 13px var(--mono);
    color: #9fdcff;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, var(--item-largeur));
    gap: 8px;
  }
  .partage {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 18px;
    font-size: 14px;
    color: #c9dbef;
  }
  .place {
    position: relative;
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: var(--item-hauteur);
    padding: 8px;
    overflow: hidden;
    border: 1px solid rgba(95, 224, 160, 0.4);
    background: rgba(95, 224, 160, 0.06);
    color: #c9dbef;
    font-size: 12px;
    text-align: center;
  }
  button {
    cursor: pointer;
  }
  .place img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.75;
  }
  .carcasse {
    border-color: #ffb547;
  }
  .carcasse img {
    filter: grayscale(0.8) brightness(0.6);
  }
  .nom.petit {
    color: #ffb547;
    font-size: 11px;
  }
  .nom {
    position: relative;
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .libre {
    height: auto;
    min-height: var(--item-hauteur);
    gap: 5px;
    border: 1px dashed rgba(120, 190, 255, 0.35);
    background: rgba(4, 10, 22, 0.4);
    color: #c9dbef;
    font-size: 13px;
  }
  .libre small {
    font-size: 12px;
    color: #6f88ad;
  }
  button:hover,
  .choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .ferme {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: #8fb0d3;
  }
</style>
