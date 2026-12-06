<script lang="ts">
  // Le Fusionneur (D572) : on charge des équipements identiques depuis la barre rapide ; « nombre »
  // objets de génération n en donnent un de génération n + « saut », sans les monter à la main petit à
  // petit. Le résultat reste dans son stockage jusqu'à ce qu'on le vide. Dessin de la maquette v4
  // (D590) : les cases à remplir → « fusion » → ce qui en sort.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { generationDe, LIGUE_WORKER } from '../../lib/batiments';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_GENERATION, dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Circuit from './circuit/Circuit.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import Panneau from './circuit/Panneau.svelte';
  import Lot from './Lot.svelte';
  import Vider from './Vider.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.fusion;
  const catalogue = jeu.catalogue!;
  const r = catalogue.production.fusionneur;

  type Charge = { objet: string; quantite: number; generation: number; resultat: string | null };
  /** Ce qui est chargé, avec ce que donnerait sa fusion. */
  const charges = $derived(
    Object.entries(vue.etat.entrepot)
      .filter(([cle, q]) => cle.startsWith('fusionneur:') && (q ?? 0) >= 1 - 1e-9)
      .map(([cle, q]): Charge => {
        const objet = cle.slice('fusionneur:'.length);
        const g = generationDe(objet);
        const vers = g ? g.generation + r.saut : null;
        const resultat = g && vers !== null && vers <= r.generation_max ? `${g.racine}_${vers}` : null;
        const existe = resultat !== null && catalogue.objets.objet.some((o) => o.id === resultat);
        return { objet, quantite: Math.floor((q ?? 0) + 1e-9), generation: g?.generation ?? 0, resultat: existe ? resultat : null };
      }),
  );
  /** Sans rien de chargé, une rangée vide montre les cases à remplir. */
  const rangees = $derived<(Charge | null)[]>(charges.length > 0 ? charges : [null]);

  function fusionner(objet: string, fois: number) {
    void agir({ type: 'fusionner', objet, fois }, remplir(t.fait, { n: fois, nom: nomObjet(objet) }));
  }
</script>

{#snippet image(id: string, generation: number, taille: number)}
  {@const dessin = dessinObjet(id, catalogue.objets.objet.find((o) => o.id === id)?.categorie ?? 'piece')}
  {#if photoObjet(id)}<img src={photoObjet(id)} alt="" />{:else}<Icone trace={dessin.trace} couleur={COULEURS_GENERATION[generation]} taille={taille} />{/if}
{/snippet}

<Panneau
  titre={t.titre}
  ligue={LIGUE_WORKER.includes('fusionneur') ? textes.jeu.atelier.ligue_worker : ''}
  aide={remplir(t.aide, { n: r.nombre, saut: r.saut })}
>
  {#each rangees as c, i (c?.objet ?? i)}
    {@const fois = c ? Math.floor(c.quantite / r.nombre) : 0}
    <Circuit colonnes="minmax(300px, 420px) 88px minmax(240px, 280px) minmax(0, 1fr)">
      <ColonneTete titre={c ? nomObjet(c.objet) : t.a_fusionner} valeur="{c?.quantite ?? 0} / {r.nombre}" col={1} />
      <div class="cases" style:--col={1}>
        {#each Array(r.nombre) as _, k (k)}
          <span class="case" class:pleine={c !== null && k < c.quantite}>
            {#if c !== null && k < c.quantite}
              {@render image(c.objet, c.generation, 26)}
            {:else}
              <Icone trace={SIGNES.plus} taille={16} couleur="#6f88ad" />
            {/if}
          </span>
        {/each}
      </div>
      <div class="fleche" style:--col={2}>
        <span class="fois">×{r.nombre}</span>
        <FlecheFlux texte={t.fusion} haut={0} col={2} />
      </div>

      <ColonneTete titre={t.sort} couleur="#5fe0a0" col={3} />
      <div class="sort" style:--col={3}>
        {#if c === null}
          <b class="gen">{remplir(t.gen_plus, { n: r.saut })}</b>
          <p>{remplir(t.gen_desc, { n: r.saut })}</p>
        {:else if c.resultat}
          <span class="resultat">
            <span class="img">{@render image(c.resultat, c.generation + r.saut, 30)}</span>
            <b style:color={COULEURS_GENERATION[c.generation + r.saut]}>{nomObjet(c.resultat)}</b>
            <small>×1</small>
          </span>
          {#if fois >= 1}
            <Lot max={fois} depart={1} libelle={t.fusionner} onvalide={(n) => fusionner(c.objet, n)} />
          {:else}
            <p>{remplir(t.manque, { n: r.nombre - c.quantite })}</p>
          {/if}
        {:else}
          <p class="wa">{t.trop_haut}</p>
        {/if}
      </div>
    </Circuit>
  {/each}
  <Vider {vue} batiment="fusionneur" />
</Panneau>

<style>
  .cases {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 8px;
    max-width: 420px;
  }
  .case {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    overflow: hidden;
    border: 1px dashed rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.4);
  }
  .case.pleine {
    border-style: solid;
    border-color: rgba(120, 190, 255, 0.35);
  }
  .case :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .fleche {
    display: none;
  }
  .fois {
    font: 13px var(--mono);
    color: #c9dbef;
  }
  @container (min-width: 900px) {
    .fleche {
      display: flex;
      flex-direction: column;
      align-items: center;
      align-self: center;
      gap: 4px;
    }
  }
  .sort {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    min-height: 140px;
    padding: 16px;
    border: 1px solid rgba(95, 224, 160, 0.4);
    background: rgba(95, 224, 160, 0.05);
    text-align: center;
  }
  .gen {
    font: 26px var(--mono);
    color: #e8f3ff;
  }
  .sort p {
    font-size: 14px;
    color: #c9dbef;
  }
  .sort p.wa {
    color: #ffcf7a;
  }
  .resultat {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }
  .resultat .img {
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
    overflow: hidden;
  }
  .resultat .img :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .resultat b {
    font: 600 15px var(--corps);
  }
  .resultat small {
    font: 12px var(--mono);
    color: #c9dbef;
  }
</style>
