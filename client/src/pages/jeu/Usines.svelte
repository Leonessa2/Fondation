<script lang="ts">
  // Les usines de la Capitale (D864, Preda, 09/12) : les bâtiments qui produisent l'électricité, l'eau et le gaz
  // de ville. La Capitale sert d'abord ses bastions en service, puis les abonnés de la Régie ; quand il n'en reste pas
  // assez, elle déleste. Une carte par bâtiment : ce qu'il peut produire, ce qui part au front, ce qui part aux abonnés.
  // D1156 (lot T3) : ses ateliers (les bâtiments d'une colonie, à très haut niveau) font munitions, carburant et
  // plaques avec la roche et le charbon de ses mines ; leurs niveaux, leur débit et son stock. Le serveur fait le
  // partage au passage des colons ; la page lit le dernier.
  // D1157 : sa Foreuse tire la roche profonde ; elle part sous son besoin et prend un niveau toutes les 6 heures ; les
  // infrastructures de la carte règlent la productivité de ses ateliers.
  import Panne from './Panne.svelte';
  import { api } from '../../lib/api';
  import { niveauEtat, niveauMaxEtat, PREFIXE_USINE, REMPART, reparationVilles } from '../../lib/batimentsEtat';
  import { nombre, poids, remplir } from '../../lib/format';
  import { jeu, libelleQuantite } from '../../lib/base.svelte';
  import { CHEMIN_INFRASTRUCTURES } from '../../lib/ecrans';
  import { duree } from '../../lib/format';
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
  };
  const IMAGES_ATELIERS: Record<string, string | undefined> = {
    foreuse: BANNIERES.foreuse,
    raffinerie: BANNIERES.raffinerie,
    fonderie: BANNIERES.fonderie,
    faconneuse: BANNIERES.faconneuse,
    assembleuse: imageMunitions,
  };
  const ateliers: Record<string, { nom: string; texte: string }> = t.ateliers;
  const rc = jeu.catalogue!.capitale.ateliers_capitale.constructeur;
  const rrep = jeu.catalogue!.capitale.ateliers_capitale.reparateurs;
  const unitesChaine: Record<string, string> = t.unites_chaine;
  // Le stock, dans l'ordre de la chaîne (les sous-produits ensuite).
  const ORDRE = ['roche_profonde', 'petrole', 'charbon', 'ferrite', 'lingot_fer', 'plaque', 'vis', 'tourelle_garnison', 'robot_ouvrier', 'reparateur', 'habitant', 'escouade', 'munitions', 'carburant'];
  const rang = (o: string) => (ORDRE.indexOf(o) < 0 ? ORDRE.length : ORDRE.indexOf(o));
  const stockTrie = (p: Production) =>
    Object.entries(p.stock ?? {})
      .filter(([, q]) => q > 1e-6)
      .sort((a, b) => rang(a[0]) - rang(b[0]));

  let production = $state<Production | null>(null);
  let erreur = $state(false);
  const lire = () =>
    api
      .usines()
      .then((p) => {
        production = p;
        erreur = false;
      })
      .catch(() => (erreur = true));
  $effect(() => {
    void vue.maintenant;
    void lire();
  });

  const pct = (x: number) => Math.round(x * 100);
  // D1432 (A12) : ce que ces usines changent pour ce colon : ses abonnements, servis ou non, et ce qu'il peut livrer.
  const abonnements = $derived(vue.reseaux.filter((r) => r.fin != null));
  const servi = $derived(Math.min(1, ...abonnements.map((r) => vue.etat.parts_reseaux?.[r.id] ?? 1)));
  const besoins = $derived((vue.etat.besoins_capitale ?? []).filter((b) => b.debut <= vue.maintenant && vue.maintenant < b.fin).length);
  const RESEAU: Record<string, string> = { electricite: 'electricite', eau: 'eau', gaz: 'gaz' };
</script>

<section class="usines">
  <p class="pour-toi">
    {abonnements.length === 0 ? t.pour_toi_aucun : servi > 0.999 ? t.pour_toi_servi : remplir(t.pour_toi_deleste, { pct: pct(servi) })}
    {#if besoins > 0}
      <Lien vers="/capitale/commandes">{besoins === 1 ? t.pour_toi_besoin : remplir(t.pour_toi_besoins, { n: besoins })} →</Lien>
    {/if}
  </p>
  <p class="aide">{t.aide}</p>
  {#if erreur}
    <Panne texte={t.erreur} relire={lire} />
  {:else if production === null}
    <p class="note">{t.charge}</p>
  {:else}
    {@const p = production}
    <dl class="resume">
      <div class:alerte={p.etat_pct < 100}><dt>{t.etat}</dt><dd>{nombre(p.etat_pct)} %</dd></div>
      <div><dt>{t.bastions}</dt><dd>{remplir(t.bastions_val, { n: p.en_service, m: pct(p.part_munitions), c: pct(p.part_carburant) })}</dd></div>
      <!-- D1331 : la part de leur courant que reçoivent les Relais énergétiques des structures. -->
      <div class:alerte={p.part_relais < 1}><dt>{t.relais}</dt><dd>{pct(p.part_relais)} %</dd></div>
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
              {#if u.produit === 'electricite'}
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
    <h3 class="titre">{t.chaine_titre}</h3>
    <p class="aide">{t.chaine_aide}</p>
    <dl class="resume">
      <div><dt>{t.chaine_brut}</dt><dd>{remplir(t.chaine_brut_val, { r: poids(p.capitale.besoins.roche_kg_h), p: poids(p.capitale.besoins.petrole_kg_h), c: poids(p.capitale.besoins.charbon_kg_h) })}</dd></div>
      <div><dt>{t.reserve}</dt><dd>{remplir(t.reserve_val, { h: nombre(p.capitale.reserve_h) })}</dd></div>
      <div><dt>{t.prochain}</dt><dd>{#if p.capitale.prochain}{remplir(t.prochain_val, { atelier: ateliers[p.capitale.prochain]?.nom ?? p.capitale.prochain, temps: duree(Math.max(0, p.capitale.prochain_le - vue.maintenant)) })}{:else}{t.prochain_aucun}{/if}</dd></div>
    </dl>
    <p class="note-niv"><Lien vers={CHEMIN_INFRASTRUCTURES}>{t.infra_lien}</Lien></p>
    <div class="cartes">
      {#each p.capitale.batiments as b (b.id)}
        {@const unite = unitesChaine[b.unite] ?? ''}
        <article class="carte" class:deleste={b.niveau > 0 && b.capacite_h + 1e-6 < b.besoin_h}>
          <div class="image">{#if IMAGES_ATELIERS[b.id]}<img src={IMAGES_ATELIERS[b.id]} alt="" />{/if}</div>
          <div class="corps">
            <h3>{ateliers[b.id]?.nom ?? b.id} <span class="niv">{remplir(t.niveau_lignes, { n: b.niveau, l: b.lignes })}</span></h3>
            <p class="texte">{ateliers[b.id]?.texte ?? ''}</p>
            <dl class="chiffres">
              <div><dt>{t.debit}</dt><dd>{nombre(b.capacite_h)} {unite}</dd></div>
              <div><dt>{t.besoin}</dt><dd>{nombre(b.besoin_h)} {unite}</dd></div>
              {#if b.niveau_voulu > b.niveau}
                <div><dt></dt><dd>{remplir(t.niveau_voulu, { n: b.niveau_voulu })}</dd></div>
              {/if}
              {#if b.productivite < 0.999}
                <div><dt>{t.productivite}</dt><dd>{remplir(t.productivite_val, { p: nombre(b.productivite * 100) })}</dd></div>
              {/if}
              <div><dt>{t.conso}</dt><dd>{nombre(b.mw)} MW</dd></div>
            </dl>
          </div>
        </article>
      {/each}
    </div>
    <!-- D1159 : sa Résidence (habitants) et sa Caserne (escouades). -->
    <h3 class="titre">{t.population_titre}</h3>
    <dl class="resume">
      <div><dt>{t.residence}</dt><dd>{remplir(t.residence_val, { n: nombre(p.capitale.population.residence), max: nombre(p.capitale.population.habitants_max) })}</dd></div>
      <div class:alerte={p.capitale.population.productivite < 0.999}><dt>{t.naissances}</dt><dd>{remplir(t.naissances_val, { q: nombre(p.capitale.population.naissances_h, 1), p: nombre(p.capitale.population.productivite * 100) })}</dd></div>
      <div><dt>{t.caserne}</dt><dd>{remplir(t.caserne_val, { q: nombre(p.capitale.population.caserne_h, 2), b: nombre(p.capitale.population.escouades_h, 2) })}</dd></div>
      <!-- D1168 : son Constructeur, les robots ouvriers des Chantiers de l'État. -->
      <div><dt>{t.constructeur_reparateurs}</dt><dd>{remplir(t.constructeur_reparateurs_val, { q: nombre(rrep.vaisseaux_h, 2), p: nombre(rrep.vaisseau_plaques), v: nombre(rrep.vaisseau_vis), r: nombre(rrep.reserve) })}</dd></div>
      <div><dt>{t.constructeur}</dt><dd>{remplir(t.constructeur_val, { q: nombre(rc.robots_h, 2), p: nombre(rc.robot_plaques), v: nombre(rc.robot_vis), r: nombre(rc.reserve), m: rc.robots_max })}</dd></div>
    </dl>
    <h3 class="titre">{t.stock_titre}</h3>
    {#if stockTrie(p).length === 0}
      <p class="note">{t.stock_vide}</p>
    {:else}
      <ul class="stock">
        {#each stockTrie(p) as [objet, q] (objet)}
          <li>{libelleQuantite(objet, q)}</li>
        {/each}
      </ul>
    {/if}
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
  .pour-toi {
    max-width: 820px;
    margin: 0;
    padding: 12px 16px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(67, 209, 255, 0.4);
    font-size: 15px;
    line-height: 1.4;
    color: #e8f3ff;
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
  .titre {
    margin: 8px 0 0;
    font: 600 15px/1.2 var(--corps);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #7fe8ff;
  }
  .stock {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 22px;
    margin: 0;
    padding: 0;
    list-style: none;
    font-family: var(--mono, 'Share Tech Mono', monospace);
    font-size: 14px;
    color: #e8f3ff;
  }
  .note-niv {
    margin: 0;
    font-size: 12px;
    color: #9db6d8;
  }
  @media (max-width: 900px) {
    .usines {
      padding: 0 12px 18px;
    }
    .cartes {
      grid-template-columns: minmax(0, 1fr);
    }
    .niv {
      font-size: 12px;
    }
    .note-niv :global(a) {
      display: inline-block;
      padding: 14px 0;
    }
  }
</style>
