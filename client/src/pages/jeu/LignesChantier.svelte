<script lang="ts">
  // Les lignes du Chantier (D627) : le Chantier ne fabrique pas lui-même. Chaque emplacement est une
  // ligne qui reçoit un équipement, et c'est l'équipement qui travaille : la presse fabrique les
  // pièces de la Centrale, avec le circuit de l'atelier (ce qui est chargé → le plan → son stockage).
  // Un équipement se pose depuis l'inventaire ; un clic dessus ouvre sa fiche, qui le retire (D575).
  // PROVISOIRE : le moteur ne tient qu'un plan pour le Chantier, donc une seule presse travaille.
  // D1558 (Preda, 23/12 : « la ligne 1 doit pouvoir être attribuée à une tâche, de base à la maintenance, et pouvoir mettre
  // des ROBX pour réparer ») : la ligne 1 a sa tâche en tête, deux boutons : la maintenance (l'équipe de ROBX, qui répare la
  // base toute seule) ou la fabrication (un équipement, comme les autres lignes).
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { enMaintenance, lignesChantier, placesMaintenance } from '../../lib/batiments';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { CATEGORIES, dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { TacheChantier } from '../../types/TacheChantier';
  import type { VueBase } from '../../types/VueBase';
  import Atelier from './Atelier.svelte';
  import Panneau from './circuit/Panneau.svelte';
  import Maintenance from './Maintenance.svelte';

  // D917 : `seule` : la sous-page d'une ligne n'en montre qu'une.
  let { vue, seule = null }: { vue: VueBase; seule?: number | null } = $props();

  const t = textes.jeu.lignes_chantier;
  const aides: Record<string, string> = textes.jeu.modules.aides;
  const c = jeu.catalogue!.production.chantier;

  const places = $derived(lignesChantier(jeu.catalogue!, vue));
  const maintenance = $derived(enMaintenance(vue));
  /** En maintenance, la ligne 1 n'a pas d'équipement : le premier est sur la ligne 2. */
  const decalage = $derived(maintenance ? 1 : 0);
  const equipe = $derived(vue.etat.commandement.maintenance.length);
  const repare = $derived(equipe > 0 && (vue.etat.degats_pct > 1e-6 || vue.batiments.some((b) => b.corrompu)));
  const TACHES: { id: TacheChantier; nom: string; dit: string; trace: string }[] = [
    { id: 'maintenance', nom: t.maintenance, dit: t.maintenance_dit, trace: CATEGORIES.robot.trace },
    { id: 'fabrication', nom: t.fabrication, dit: t.fabrication_dit, trace: CATEGORIES.module.trace },
  ];
  function choisir(tache: TacheChantier) {
    if ((tache === 'maintenance') === maintenance) return;
    void agir({ type: 'choisir_tache_chantier', tache }, tache === 'maintenance' ? t.passee_maintenance : t.passee_fabrication);
  }
  const poses = $derived(vue.etat.modules?.chantier ?? []);
  const niveau = $derived(vue.etat.batiments.chantier?.niveau ?? 0);
  /** Niveau du bâtiment qui ouvre la ligne suivante : un emplacement de plus tous les n niveaux. */
  const prochainNiveau = $derived((places + 1 - c.places_base) * Math.max(1, c.places_tous_les));
  /** La ligne dont la presse travaille : la première qui en a une. */
  const presse = $derived(poses.indexOf('presse') < 0 ? -1 : poses.indexOf('presse') + decalage);
  const enMarche = $derived((vue.bilan.machines.chantier?.debit_h ?? 0) > 1e-6);
</script>

{#snippet taches()}
  <div class="taches" role="radiogroup" aria-label={t.tache}>
    {#each TACHES as x (x.id)}
      {@const prise = (x.id === 'maintenance') === maintenance}
      <button class="tache" class:prise role="radio" aria-checked={prise} disabled={jeu.occupe} onclick={() => choisir(x.id)}>
        <Icone trace={x.trace} taille={22} couleur={prise ? '#43d1ff' : '#6f88ad'} />
        <span><b>{x.nom}</b><small>{x.dit}</small></span>
      </button>
    {/each}
  </div>
{/snippet}

{#each { length: places }, i (i)}
  {#if i === 0 && maintenance && (seule === null || seule === 0)}
  <Panneau
    titre={remplir(t.ligne_de, { n: 1, nom: t.maintenance })}
    badge={repare ? t.repare : equipe > 0 ? t.prete : t.vide}
    ton={repare ? 'vert' : 'neutre'}
    droite={remplir(textes.jeu.resume_lignes.robots, { n: equipe, total: placesMaintenance(jeu.catalogue!, vue) })}
  >
    {@render taches()}
    <Maintenance {vue} titre={false} />
  </Panneau>
  {:else if seule === null || seule === i}
  {@const objet = poses[i - decalage] ?? null}
  {@const travaille = objet === 'presse' && i === presse}
  <Panneau
    titre={objet ? remplir(t.ligne_de, { n: i + 1, nom: nomObjet(objet) }) : remplir(t.ligne, { n: i + 1 })}
    badge={objet === null ? t.vide : travaille && enMarche ? t.en_production : t.a_l_arret}
    ton={travaille && enMarche ? 'vert' : objet === null ? 'neutre' : 'orange'}
    aide={i === places - 1 ? t.aide : ''}
  >
    {#if i === 0}{@render taches()}{/if}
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
          {#if objet === 'presse'}
            {travaille ? t.presse_aide : remplir(t.une_presse, { n: presse + 1 })}
          {:else}
            {aides.chantier}
          {/if}
        </p>
      {:else}
        <div class="item libre">
          <Icone trace={SIGNES.plus} taille={18} couleur="#6f88ad" />
          <span>{t.installer}</span>
        </div>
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
  .taches {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 280px));
    gap: 8px;
  }
  .tache {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 52px;
    padding: 8px 14px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.6);
    color: #9fb6d1;
    text-align: left;
    cursor: pointer;
  }
  .tache:hover {
    border-color: rgba(67, 209, 255, 0.6);
  }
  .tache.prise {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    box-shadow: inset 3px 0 0 #43d1ff;
    color: #e8f3ff;
  }
  .tache span {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .tache b {
    font: 700 13px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  .tache small {
    font-size: 12px;
    color: #9fb6d1;
  }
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
  .item.libre {
    align-items: center;
    justify-content: center;
    gap: 8px;
    border: 1px dashed rgba(120, 190, 255, 0.35);
    background: rgba(4, 10, 22, 0.4);
    color: #c9dbef;
    font-size: 13px;
    text-align: center;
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
