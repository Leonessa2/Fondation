<script lang="ts">
  // La partie « État » d'une page de bâtiment (D550, D551) : une rangée de jauges (état, activité,
  // énergie) et ce qui le freine. Le statut est écrit dans le titre de la partie.
  import { couleurEtat, type Portrait, TEINTES, texteFrein } from '../../lib/batiments';
  import { mw, nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { jeu } from '../../lib/base.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  // `avertissements` : sans les jauges (l'Aperçu des pages à onglets les montre autrement, D558).
  let { vue, portrait, avertissements = false }: { vue: VueBase; portrait: Portrait; avertissements?: boolean } = $props();

  const t = textes.jeu.reglage;
  const seuil = jeu.catalogue!.batiments.regles.etat_min_ameliorations_pct;

  const machine = $derived(vue.bilan.machines[portrait.id]);
  const frein = $derived(machine?.frein ?? null);
  // D1414 : ce bâtiment est poussé au-delà de ses capacités : pourquoi, et ce que ça coûte.
  const perte = $derived(vue.bilan.surcharges[portrait.id] ?? 0);
  const causes = $derived.by(() => {
    const b = vue.bilan;
    const liste: string[] = [];
    if (portrait.id === 'centrale' && b.demande_mw > b.centrale.net_mw + b.reseau_mw + 1e-9)
      liste.push(remplir(t.trop_courant, { demande: mw(b.demande_mw), net: mw(b.centrale.net_mw + b.reseau_mw) }));
    if (portrait.id === 'commandement' && b.cpu_utilise > b.cpu_total) liste.push(remplir(t.trop_cpu, { n: b.cpu_utilise, max: b.cpu_total }));
    const s = portrait.fiche.stockage;
    if (s && s.poids_kg > s.capacite_kg)
      liste.push(remplir(t.trop_stock, { n: nombre(s.poids_kg / 1000, 1), max: nombre(s.capacite_kg / 1000, 1) }));
    return liste;
  });
  const activite = $derived(portrait.usage !== null && portrait.id !== 'entrepot' ? portrait.usage : null);
</script>

{#if !avertissements}
<div class="jauges">
  <div class="jauge">
    <p class="lab">{t.etat_batiment}</p>
    <p class="valeur" style:color={couleurEtat(portrait.etat)}>{nombre(portrait.etat)} %</p>
    <span class="fil"><span style:width="{Math.min(100, portrait.etat)}%" style:background={couleurEtat(portrait.etat)}></span></span>
  </div>
  {#if activite !== null}
    <div class="jauge">
      <p class="lab">{portrait.libelleUsage}</p>
      <p class="valeur" style:color={activite > 100 ? '#ff6b6b' : '#e8f3ff'}>{nombre(activite)} %</p>
      <span class="fil">
        <span
          style:width="{Math.min(100, activite)}%"
          style:background={activite > 100 ? '#ff6b6b' : TEINTES[portrait.statut === 'ok' ? 'travail' : portrait.statut].point}
        ></span>
      </span>
    </div>
  {/if}
  <div class="jauge">
    <p class="lab">{t.energie}</p>
    <p class="valeur energie">{mw(portrait.fiche.consommation_mw)}</p>
  </div>
</div>
{/if}

{#if frein !== null && frein !== 'sans_recette' && !portrait.texte.includes(texteFrein(vue, jeu.catalogue!, portrait.id, frein))}
  <p class="avertissement">
    <Icone trace={SIGNES.alerte} taille={16} couleur="#ffb547" />
    {texteFrein(vue, jeu.catalogue!, portrait.id, frein)}
  </p>
{/if}
{#if perte > 0 && causes.length > 0}
  <p class="avertissement">
    <Icone trace={SIGNES.alerte} taille={16} couleur="#ffb547" />
    {remplir(t.trop_effet, { causes: causes.join(' '), n: nombre(perte) })}
  </p>
{/if}
{#if vue.bilan.etat_base_pct < seuil}
  <p class="avertissement">
    <Icone trace={SIGNES.alerte} taille={16} couleur="#ffb547" />
    {remplir(t.etat_note, { n: seuil })}
  </p>
{/if}

<style>
  .jauges {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(96px, 1fr));
    gap: 8px;
  }
  .jauge {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    padding: 8px 10px;
    border: 1px solid rgba(120, 190, 255, 0.12);
    background: rgba(2, 6, 14, 0.5);
  }
  .lab {
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    color: #6f88ad;
    text-transform: uppercase;
    overflow-wrap: anywhere;
  }
  .valeur {
    font: 700 20px var(--mono);
    line-height: 1.1;
  }
  .valeur.energie {
    color: #ffcf7a;
  }
  .fil {
    display: block;
    height: 4px;
    background: rgba(120, 190, 255, 0.12);
  }
  .fil > span {
    display: block;
    height: 100%;
  }
  .avertissement {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border: 1px solid rgba(255, 181, 71, 0.4);
    background: rgba(255, 181, 71, 0.08);
    color: #ffcf7a;
    font-size: 13px;
  }
</style>
