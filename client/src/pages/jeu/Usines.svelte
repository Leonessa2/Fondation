<script lang="ts">
  // Les usines de la Capitale (D864, Jonathan, 09/12) : les bâtiments qui produisent l'électricité, l'eau et le gaz
  // de ville, les munitions et le carburant du front. La Capitale sert d'abord ses bastions en service (l'Arsenal et
  // la Raffinerie prennent leur courant et leur gaz avant tout le monde), puis les abonnés de la Régie ; quand il n'en
  // reste pas assez, elle déleste. Une carte par bâtiment : ce qu'il peut produire, ce qui part au front, ce qui part
  // aux abonnés. Le serveur fait le partage au passage des colons ; la page lit le dernier.
  import { api } from '../../lib/api';
  import { niveauEtat, niveauMaxEtat, PREFIXE_USINE, REMPART, reparationVilles } from '../../lib/batimentsEtat';
  import { nombre, remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import { BANNIERES } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { Production } from '../../types/Production';
  import type { VueBase } from '../../types/VueBase';
  import imagePompe from '../../images/cen_pompe.webp';
  import imageGaz from '../../images/obj_gaz.jpg';
  import imageMunitions from '../../images/obj_munitions.jpg';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.usines;
  const fiches: Record<string, { nom: string; texte: string }> = t.fiches;
  const unites: Record<string, string> = t.unites;
  const IMAGES_USINES: Record<string, string | undefined> = {
    centrale: BANNIERES.centrale,
    eaux: imagePompe,
    usine_gaz: imageGaz,
    arsenal: imageMunitions,
    raffinerie: BANNIERES.raffinerie,
  };

  let production = $state<Production | null>(null);
  let erreur = $state(false);
  $effect(() => {
    void vue.maintenant;
    api
      .usines()
      .then((p) => {
        production = p;
        erreur = false;
      })
      .catch(() => (erreur = true));
  });

  const pct = (x: number) => Math.round(x * 100);
  const RESEAU: Record<string, string> = { electricite: 'electricite', eau: 'eau', gaz: 'gaz' };
</script>

<section class="usines">
  <p class="aide">{t.aide}</p>
  {#if erreur}
    <p class="note">{t.erreur}</p>
  {:else if production === null}
    <p class="note">{t.charge}</p>
  {:else}
    {@const p = production}
    <dl class="resume">
      <div class:alerte={p.etat_pct < 100}><dt>{t.etat}</dt><dd>{nombre(p.etat_pct)} %</dd></div>
      <div><dt>{t.bastions}</dt><dd>{remplir(t.bastions_val, { n: p.en_service, m: pct(p.part_munitions), c: pct(p.part_carburant) })}</dd></div>
      <div><dt>{t.abonnes}</dt><dd>{nombre(p.abonnes)}</dd></div>
      <div><dt>{remplir(t.remparts, { n: niveauEtat(REMPART) })} / {niveauMaxEtat(REMPART)}</dt><dd>{remplir(t.reparation, { v: nombre(reparationVilles(), 1) })}</dd></div>
    </dl>
    <p class="note-niv">{t.niveaux} <Lien vers="/capitale/chantiers">{textes.jeu.front.ameliorer_lien}</Lien></p>
    <div class="cartes">
      {#each p.usines as u (u.id)}
        {@const reseau = RESEAU[u.produit]}
        {@const part = reseau ? (p.parts[reseau] ?? 1) : 1}
        {@const unite = unites[u.produit] ?? ''}
        <article class="carte" class:deleste={part < 0.999}>
          <div class="image">{#if IMAGES_USINES[u.id]}<img src={IMAGES_USINES[u.id]} alt="" />{/if}</div>
          <div class="corps">
            <h3>{fiches[u.id]?.nom ?? u.id} <span class="niv">{remplir(textes.jeu.front.niv, { n: niveauEtat(PREFIXE_USINE + u.id) })}</span></h3>
            <p class="texte">{fiches[u.id]?.texte ?? ''}</p>
            <dl class="chiffres">
              <div><dt>{t.capacite}</dt><dd>{nombre(u.capacite_h)} {unite}</dd></div>
              {#if u.produit !== 'eau'}
                <div><dt>{reseau ? t.vers_usines : t.vers_bastions}</dt><dd>{nombre(u.bastions_h)} {unite}</dd></div>
              {/if}
              {#if reseau}
                <div><dt>{t.vers_abonnes}</dt><dd>{remplir(t.sur_demande, { q: nombre(u.abonnes_h), d: nombre(u.demande_h), unite })}</dd></div>
              {/if}
            </dl>
            {#if part < 0.999}
              <p class="etat rouge">{remplir(t.delestage, { pct: pct(part) })}</p>
            {:else if reseau}
              <p class="etat vert">{t.servis}</p>
            {/if}
          </div>
        </article>
      {/each}
    </div>
  {/if}
  <p class="note">{t.note}</p>
</section>

<style>
  .usines {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 0 14px 18px 18px;
  }
  .aide,
  .note {
    max-width: 820px;
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
  .note {
    color: #8fb0d3;
  }
  .resume {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 28px;
    margin: 0;
  }
  .resume div {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .resume dt {
    font-size: 12px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .resume dd {
    margin: 0;
    font-family: var(--mono, 'Share Tech Mono', monospace);
    font-size: 16px;
    color: #e8f3ff;
  }
  .resume .alerte dd {
    color: #ffb547;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 14px;
  }
  .carte {
    display: flex;
    flex-direction: column;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(8, 18, 32, 0.72);
  }
  .carte.deleste {
    border-color: rgba(255, 107, 120, 0.55);
  }
  .image {
    height: 120px;
    overflow: hidden;
    background: rgba(120, 190, 255, 0.06);
  }
  .image img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.75) brightness(0.85);
  }
  .corps {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 14px 14px;
  }
  h3 {
    margin: 0;
    font: 600 16px/1.2 var(--corps);
    color: #fff;
  }
  .texte {
    margin: 0;
    font-size: 13px;
    color: #b4cde6;
  }
  .chiffres {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 0;
  }
  .chiffres div {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
  }
  .chiffres dt {
    color: #8fb0d3;
  }
  .chiffres dd {
    margin: 0;
    font-family: var(--mono, 'Share Tech Mono', monospace);
    color: #e8f3ff;
    text-align: right;
  }
  .etat {
    margin: 0;
    font-size: 13px;
  }
  .rouge {
    color: #ff6b78;
  }
  .vert {
    color: #5fe0a0;
  }
  .niv {
    margin-left: 6px;
    padding: 1px 5px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    font: 600 10px var(--mono);
    letter-spacing: 0.06em;
    color: #7fe8ff;
    vertical-align: middle;
  }
  .note-niv {
    margin: 0;
    font-size: 12px;
    color: #9db6d8;
  }
</style>
