<script lang="ts">
  // D1112 (Jonathan, 15/12 : « comme pour les véhicules, je dois voir sur les fiches […] le niveau, la puissance, le
  // blindage, le type de défense, le type d'attaque, l'état ») : le résumé de combat, le même sur toutes les fiches
  // (véhicule, colonie, couvée, bastion, Superviseur, Métropole, Capitale, camp du marché noir). Les chiffres viennent du
  // moteur (structures.rs) : ceux qui servent au combat.
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { ResumeCombat } from '../../types/ResumeCombat';

  // forme : en liste (les fiches en colonne, comme celle d'un véhicule) ou en bandeau (l'en-tête de la Capitale, d'une Métropole).
  let {
    resume,
    tourelles = [],
    forme = 'liste',
  }: { resume: ResumeCombat | null; tourelles?: string[]; forme?: 'liste' | 'bandeau' } = $props();

  const t = textes.jeu.resume_combat;
  const attaquesNoms: Record<string, string> = textes.jeu.armes.attaques;
  const armuresNoms: Record<string, string> = textes.jeu.armes.armures;

  // Les tourelles identiques regroupées : « T-Normal contre sol Gen II ×8 ».
  const groupees = $derived.by(() => {
    const n = new Map<string, number>();
    for (const x of tourelles) n.set(x, (n.get(x) ?? 0) + 1);
    return [...n].map(([nom, k]) => (k > 1 ? `${nom} ×${k}` : nom));
  });

  function couleurEtat(pct: number): string {
    return pct >= 70 ? '#5fe0a0' : pct >= 35 ? '#ffb547' : '#ff6b6b';
  }
</script>

{#if resume}
  <dl class="resume" class:bandeau={forme === 'bandeau'}>
    <div title={t.niveau_aide}><dt>{t.niveau}</dt><dd>{resume.niveau}</dd></div>
    <div title={t.puissance_aide}><dt>{t.puissance}</dt><dd class="vert">{nombre(resume.puissance)}</dd></div>
    <div title={t.blindage_aide}>
      <dt>{t.blindage}</dt>
      <dd class="vert">{remplir(t.blindage_valeur, { points: nombre(resume.blindage), pct: nombre(resume.blindage_pct) })}</dd>
    </div>
    <div>
      <dt>{t.defense}</dt>
      <dd>{remplir(t.defense_valeur, { armure: armuresNoms[resume.armure] ?? resume.armure, points: nombre(resume.defense_points) })}</dd>
    </div>
    <div>
      <dt>{t.attaque}</dt>
      <dd>{resume.attaques.length > 0 ? resume.attaques.map((a) => attaquesNoms[a] ?? a).join(', ') : t.ne_tire_pas}</dd>
    </div>
    {#if tourelles.length > 0}
      <div class="large"><dt>{t.tourelles}</dt><dd>{groupees.join(', ')}</dd></div>
    {/if}
    <div><dt>{t.pv}</dt><dd>{nombre(resume.pv)}</dd></div>
    <div><dt>{t.etat}</dt><dd style:color={couleurEtat(resume.etat_pct)}>{nombre(resume.etat_pct)} %</dd></div>
  </dl>
{/if}

<style>
  .resume {
    margin: 8px 0 0;
    padding-top: 4px;
    border-top: 1px solid rgba(120, 190, 255, 0.25);
  }
  .resume div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 4px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
  }
  .resume div.large {
    flex-direction: column;
    gap: 2px;
  }
  .resume div.large dd {
    text-align: left;
    font-weight: 500;
  }
  dt {
    color: #9db6d8;
  }
  dd {
    margin: 0;
    color: #e8f3ff;
    font-weight: 600;
    text-align: right;
  }
  dd.vert {
    color: #5fe0a0;
  }
  /* En bandeau : les chiffres côte à côte, comme ceux de l'en-tête (Capitale, Métropole). */
  .resume.bandeau {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 0;
    margin: 14px 0 0;
    padding-top: 12px;
  }
  .resume.bandeau div,
  .resume.bandeau div.large {
    display: block;
    padding: 0 18px;
    border-bottom: 0;
    border-left: 1px solid rgba(201, 219, 239, 0.25);
  }
  .resume.bandeau dt {
    font: 600 10px var(--titre);
    letter-spacing: 2px;
    color: #b4c6dc;
    text-transform: uppercase;
  }
  .resume.bandeau dd {
    margin: 6px 0 0;
    font: 18px var(--mono);
    text-align: left;
    white-space: nowrap;
  }
  .resume.bandeau div.large dd {
    font: 13px var(--texte, inherit);
    white-space: normal;
    max-width: 420px;
  }
</style>
