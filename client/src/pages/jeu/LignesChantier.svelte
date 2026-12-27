<script lang="ts">
  // Les lignes du Chantier (D627) : le Chantier ne fabrique pas lui-même. Chaque emplacement est une
  // ligne qui reçoit un équipement, et c'est l'équipement qui travaille : la presse fabrique les
  // pièces de la Centrale, avec le circuit de l'atelier (ce qui est chargé → le plan → son stockage).
  // Un équipement se pose depuis l'inventaire ; un clic dessus ouvre sa fiche, qui le retire (D575).
  // PROVISOIRE : le moteur ne tient qu'un plan pour le Chantier, donc une seule presse travaille.
  // D2001 (Preda, 27/12 : « la ligne maintenance est indépendante de la ligne 1 ») : l'équipe de ROBX, qui répare la base
  // toute seule, a son panneau à elle, au-dessus ; toutes les lignes prennent un équipement.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { lignesChantier, placesMaintenance } from '../../lib/batiments';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Atelier from './Atelier.svelte';
  import Panneau from './circuit/Panneau.svelte';
  import Maintenance from './Maintenance.svelte';

  // D917 : `seule` : la sous-page d'une ligne n'en montre qu'une.
  let { vue, seule = null }: { vue: VueBase; seule?: number | 'maintenance' | null } = $props();

  const t = textes.jeu.lignes_chantier;
  const aides: Record<string, string> = textes.jeu.modules.aides;
  const c = jeu.catalogue!.production.chantier;

  const places = $derived(lignesChantier(jeu.catalogue!, vue));
  const equipe = $derived(vue.etat.commandement.maintenance.length);
  const repare = $derived(equipe > 0 && (vue.etat.degats_pct > 1e-6 || vue.batiments.some((b) => b.corrompu)));
  const poses = $derived(vue.etat.modules?.chantier ?? []);
  const niveau = $derived(vue.etat.batiments.chantier?.niveau ?? 0);
  /** Niveau du bâtiment qui ouvre la ligne suivante : un emplacement de plus tous les n niveaux. */
  const prochainNiveau = $derived((places + 1 - c.places_base) * Math.max(1, c.places_tous_les));
  /** La ligne dont la presse travaille : la première qui en a une. */
  const presse = $derived(poses.indexOf('presse'));
  const enMarche = $derived((vue.bilan.machines.chantier?.debit_h ?? 0) > 1e-6);
</script>

{#if seule === null || seule === 'maintenance'}
  <Panneau
    titre={t.maintenance}
    badge={repare ? t.repare : equipe > 0 ? t.prete : t.vide}
    ton={repare ? 'vert' : 'neutre'}
    droite={remplir(textes.jeu.resume_lignes.robots, { n: equipe, total: placesMaintenance(jeu.catalogue!, vue) })}
  >
    <Maintenance {vue} titre={false} />
  </Panneau>
{/if}
{#each { length: places }, i (i)}
  {#if seule === null || seule === i}
  {@const objet = poses[i] ?? null}
  {@const travaille = objet === 'presse' && i === presse}
  <Panneau
    titre={objet ? remplir(t.ligne_de, { n: i + 1, nom: nomObjet(objet) }) : remplir(t.ligne, { n: i + 1 })}
    badge={objet === null ? t.vide : travaille && enMarche ? t.en_production : t.a_l_arret}
    ton={travaille && enMarche ? 'vert' : objet === null ? 'neutre' : 'orange'}
  >
    <div class="equipement">
      {#if objet}
        {@const dessin = dessinObjet(objet, 'module')}
        {@const choisie = estSelection({ genre: 'module', batiment: 'chantier', objet })}
        <button
          class="item"
          class:choisie
          aria-pressed={choisie}
          title={nomObjet(objet)}
          onclick={() => basculer({ genre: 'module', batiment: 'chantier', objet })}
        >
          <span class="photo">
            {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone trace={dessin.trace} couleur="#43d1ff" taille={30} />{/if}
          </span>
          <span class="nom">{nomObjet(objet)}</span>
          <span class="k">{t.equipement}</span>
        </button>
        <p class="note">
          {#if objet !== 'presse'}
            {aides.chantier}
          {:else if !travaille}
            {remplir(t.une_presse, { n: presse + 1 })}
          {/if}
        </p>
      {:else}
        <!-- D1551 : pas de place libre dessinée. -->
        <p class="note">{t.installer_aide}</p>
      {/if}
    </div>
    {#if travaille}<Atelier {vue} batiment="chantier" entete={false} />{/if}
  </Panneau>
  {/if}
{/each}
{#if seule === null || (seule === places - 1 && seule > 0)}
<p class="fermee"><Icone trace={SIGNES.cadenas} taille={14} />{remplir(t.fermee, { n: places + 1, niveau: Math.max(prochainNiveau, niveau + 1) })}</p>
{/if}

<style>
  .equipement {
    display: flex;
    align-items: center;
    gap: 16px;
  }
  .item {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: 3px;
    width: var(--item-largeur);
    height: var(--item-hauteur);
    padding: 6px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    background: rgba(67, 209, 255, 0.06);
    color: #e8f3ff;
    font: inherit;
    text-align: left;
  }
  button.item {
    cursor: pointer;
  }
  button.item:hover,
  .item.choisie {
    border-color: #43d1ff;
  }
  .item.choisie {
    box-shadow: 0 0 16px rgba(67, 209, 255, 0.4);
  }
  .photo {
    display: grid;
    flex: none;
    place-items: center;
    height: var(--item-photo);
    overflow: hidden;
    background: radial-gradient(circle at 50% 45%, rgba(67, 209, 255, 0.12), rgba(4, 10, 22, 0.95) 70%);
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    overflow: hidden;
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .k {
    font: 600 10px var(--titre);
    letter-spacing: 0.12em;
    color: #43d1ff;
    text-transform: uppercase;
  }
  .note {
    max-width: 60ch;
    font-size: 14px;
    color: #c9dbef;
  }
  .fermee {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 16px;
    border: 1px dashed rgba(120, 190, 255, 0.2);
    font-size: 14px;
    color: #8fb0d3;
  }
</style>
