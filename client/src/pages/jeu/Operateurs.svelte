<script lang="ts">
  // Les opérateurs du Commandement (D572), au dessin de la maquette v4 (D591) : le module Aide de camp (l'IA,
  // D875) et les places d'opérateurs → « calcul » → le CPU de toute la base. Un clic sur un opérateur ouvre sa fiche.
  import { cheminCompagnie } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { cherche } from '../../lib/ventes.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Cases from './Cases.svelte';
  import Circuit from './circuit/Circuit.svelte';
  import Operateur from './Operateur.svelte';
  import { jeu } from '../../lib/base.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.operateurs;
  const p = textes.jeu.production;
  const b = $derived(vue.bilan);
  // D875 : l'IA n'est plus un opérateur mais un module du Commandement, l'Aide de camp ; elle ne prend pas de place.
  // D1475 : une baie de calcul prend une place, comme un opérateur.
  const occupes = $derived(vue.etat.commandement.personnel.length + vue.etat.commandement.baies.length);
  const places = $derived(vue.places.personnel);
  const part = $derived(b.cpu_total > 0 ? (b.cpu_utilise / b.cpu_total) * 100 : 0);
  /** L'enseigne qui vend l'opérateur, lue au catalogue. */
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const recrue = jeu.catalogue!.metropole.article.find((a) => /^androide_\d+$/.test(a.objet) && a.achat != null) ?? null;
  function recruter() {
    if (!recrue) return;
    cherche.objet = recrue.objet;
    aller(cheminCompagnie(recrue.compagnie));
  }
  // D881 : la colonne des opérateurs ne compte que leur CPU ; celui de l'Aide de camp est dans les modules.
  const cpuOperateurs = $derived(Math.max(0, b.cpu_total - (vue.etat.commandement.ia ? jeu.catalogue!.production.commandement.ia_cpu : 0)));
</script>

<!-- D881 : le Commandement n'a pas de stockage, mais deux emplacements : les modules (l'Aide de camp) et les
     opérateurs (humains, androïdes).
     D965 : les opérateurs d’abord, les modules dessous. -->
<Panneau titre={p.personnel} badge="{occupes} / {places}" droite={p.cpu_aide}>
  <Circuit colonnes="minmax(0, 460px) var(--fleche, 88px) minmax(240px, 280px) minmax(0, 1fr)">
    <ColonneTete titre="{p.personnel} · {occupes}" valeur={String(cpuOperateurs)} unite="CPU" col={1} />
    <div class="equipe" style:--col={1}>
      <Cases {vue} batiment="commandement" titre={false} cartes />
      {#if places > occupes && recrue && vue.etat.tutoriel >= TUTO.LIBRE}
        <!-- B-COM (D1432) : où trouver un opérateur ; la case libre, elle, ne se clique pas (D1151). -->
        <button class="btn sm ghost recruter" onclick={recruter}>{remplir(t.recruter, { nom: compagnies[recrue.compagnie]?.nom ?? recrue.compagnie })}</button>
      {/if}
    </div>
    <FlecheFlux haut={40} col={2} />

    <ColonneTete titre={t.cpu_base} couleur="#43d1ff" col={3} />
    <div class="boite" class:trop={b.cpu_utilise > b.cpu_total} style:--col={3}>
      <span class="gros">{b.cpu_utilise} / {b.cpu_total}</span>
      <span class="k">{t.cpu_utilise}</span>
      <ul>
        <li><span>{t.utilise}</span><span class="m">{nombre(part)} %</span></li>
        <li><span>{t.robots_actifs}</span><span class="m">{b.robots_actifs}</span></li>
      </ul>
      {#if b.cpu_utilise > b.cpu_total}<p class="depasse">{t.depasse}</p>{/if}
    </div>
  </Circuit>
</Panneau>

<!-- D965 : les modules sous les opérateurs (demande de Preda). -->
<Panneau titre={t.modules} badge="{vue.etat.commandement.ia ? 1 : 0} / 1" droite={t.modules_aide}>
  {#if vue.etat.commandement.ia}<Operateur {vue} titre={false} />{:else}<p class="vide">{t.modules_vide}</p>{/if}
</Panneau>

<style>
  .recruter {
    margin-top: 8px;
  }
  :global(.fd.etroit) .recruter {
    min-height: 44px;
  }
  .vide {
    font-size: 13px;
    color: #8fa6c0;
  }
  .equipe {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .boite {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 14px 12px;
    border: 1px solid rgba(67, 209, 255, 0.4);
    background: linear-gradient(180deg, rgba(67, 209, 255, 0.1), rgba(4, 10, 22, 0.8) 60%);
  }
  .boite.trop {
    border-color: rgba(255, 107, 107, 0.6);
  }
  .gros {
    font: 32px/0.95 var(--mono);
    color: #e8f3ff;
  }
  .k {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    color: #43d1ff;
    text-transform: uppercase;
  }
  ul {
    display: flex;
    flex-direction: column;
  }
  li {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 4px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 13px;
    color: #c9dbef;
  }
  .m {
    font-family: var(--mono);
  }
  .depasse {
    margin-top: 8px;
    font-size: 13px;
    line-height: 1.4;
    color: #ff9a8a;
  }
</style>
