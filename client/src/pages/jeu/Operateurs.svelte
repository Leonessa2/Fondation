<script lang="ts">
  // Les opérateurs du Commandement (D572), au dessin de la maquette v4 (D591) : l'IA et les places
  // d'opérateurs → « calcul » → le CPU de toute la base. Un clic sur un opérateur ouvre sa fiche.
  import { nombre } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Cases from './Cases.svelte';
  import Circuit from './circuit/Circuit.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.operateurs;
  const p = textes.jeu.production;
  const b = $derived(vue.bilan);
  const ia = $derived(vue.etat.commandement.ia ? 1 : 0);
  const occupes = $derived(vue.etat.commandement.personnel.length + ia);
  const places = $derived(vue.places.personnel + ia);
  const part = $derived(b.cpu_total > 0 ? (b.cpu_utilise / b.cpu_total) * 100 : 0);
  const robots = $derived(vue.etat.foreuse.robots.length);
</script>

<Panneau titre={p.personnel} badge="{occupes} / {places}" droite={p.cpu_aide}>
  <Circuit colonnes="minmax(0, 460px) 88px minmax(240px, 280px) minmax(0, 1fr)">
    <ColonneTete titre="{p.personnel} · {occupes}" valeur={String(b.cpu_total)} unite="CPU" col={1} />
    <div style:--col={1}><Cases {vue} batiment="commandement" titre={false} /></div>
    <FlecheFlux valeur="+{b.cpu_total} CPU" texte={t.calcul} haut={40} col={2} />

    <ColonneTete titre={t.cpu_base} couleur="#43d1ff" col={3} />
    <div class="boite" class:trop={b.cpu_utilise > b.cpu_total} style:--col={3}>
      <span class="gros">{b.cpu_utilise} / {b.cpu_total}</span>
      <span class="k">{t.cpu_utilise}</span>
      <ul>
        <li><span>{t.utilise}</span><span class="m">{nombre(part)} %</span></li>
        <li class:wa={b.robots_actifs < robots}><span>{t.robots_actifs}</span><span class="m">{b.robots_actifs} / {robots}</span></li>
      </ul>
    </div>
  </Circuit>
</Panneau>

<style>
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
  li.wa {
    color: #ffcf7a;
  }
  .m {
    font-family: var(--mono);
  }
</style>
