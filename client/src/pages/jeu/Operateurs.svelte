<script lang="ts">
  // Les opérateurs du Commandement (D572), au dessin de la maquette v4 (D591) : le module Aide de camp (l'IA,
  // D875) et les places d'opérateurs → « calcul » → le CPU de toute la base. Un clic sur un opérateur ouvre sa fiche.
  // D1560 (Preda, 23/12 : « je ne veux pas de bouton qui incite à aller aux boutiques de la Métropole ou de la Capitale »).
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Cases from './Cases.svelte';
  import Circuit from './circuit/Circuit.svelte';
  import Operateur from './Operateur.svelte';
  import { jeu } from '../../lib/base.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import Panneau from './circuit/Panneau.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import RadarColonie from './RadarColonie.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.operateurs;
  const p = textes.jeu.production;
  const b = $derived(vue.bilan);
  // D875 : l'IA n'est plus un opérateur mais un module du Commandement, l'Aide de camp ; elle ne prend pas de place.
  // D1475 : une baie de calcul prend une place, comme un opérateur.
  const occupes = $derived(vue.etat.commandement.personnel.length + vue.etat.commandement.baies.length);
  const places = $derived(vue.places.personnel);
  const part = $derived(b.cpu_total > 0 ? (b.cpu_utilise / b.cpu_total) * 100 : 0);
  /** D2079 (Preda, 01/01) : les baies de calcul dont on pourrait se passer, et le courant qu'elles tirent pour rien. */
  const regles = jeu.catalogue!.production.commandement;
  const enTrop = $derived(Math.max(0, b.cpu_total - b.cpu_utilise));
  const inutiles = $derived.by(() => {
    let reste = enTrop;
    return vue.etat.commandement.baies
      .map((g) => regles.baie_cpu[g - 1] ?? 0)
      .sort((x, y) => x - y)
      .filter((cpu) => cpu > 0 && cpu <= reste && ((reste -= cpu), true)).length;
  });
  const mwPerdus = $derived(nombre(inutiles * regles.baie_mw));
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
    </div>
    <FlecheFlux haut={40} col={2} />

    <ColonneTete titre={t.cpu_base} couleur="#43d1ff" col={3} />
    <div class="boite" class:trop={b.cpu_utilise > b.cpu_total} class:surplus={inutiles > 0} style:--col={3}>
      <span class="gros">{b.cpu_utilise} / {b.cpu_total}</span>
      <span class="k">{t.cpu_utilise}</span>
      <ul>
        <li><span>{t.utilise}</span><span class="m">{nombre(part)} %</span></li>
        <li><span>{t.robots_actifs}</span><span class="m">{b.robots_actifs}</span></li>
      </ul>
      {#if b.cpu_utilise > b.cpu_total}<p class="depasse">{remplir(t.depasse, { n: b.cpu_utilise - b.cpu_total })}</p>{/if}
      {#if inutiles > 0}
        <p class="perdu">
          <b>{remplir(t.en_trop, { n: enTrop })}</b>
          <span>{inutiles > 1 ? remplir(t.pour_rien, { n: inutiles, mw: mwPerdus }) : remplir(t.pour_rien_une, { mw: mwPerdus })}</span>
        </p>
      {/if}
    </div>
  </Circuit>
</Panneau>

<!-- D965 : les modules sous les opérateurs (demande de Preda). -->
<Panneau titre={t.modules} badge="{vue.etat.commandement.ia ? 1 : 0} / 1">
  {#if vue.etat.commandement.ia}<Operateur {vue} titre={false} />{:else}<p class="vide">{t.modules_vide}</p>{/if}
</Panneau>

<!-- D2083 (Preda, 01/01) : le radar de la colonie, venu du Périmètre. -->
{#if vue.etat.tutoriel >= TUTO.LIBRE}<RadarColonie {vue} />{/if}

<style>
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
  .boite.surplus {
    border-color: rgba(255, 181, 71, 0.6);
  }
  .perdu {
    display: grid;
    gap: 2px;
    margin-top: 8px;
    font-size: 13px;
    line-height: 1.4;
    color: #ffc978;
  }
  .perdu b {
    font: 16px var(--mono);
    color: #ffb547;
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
