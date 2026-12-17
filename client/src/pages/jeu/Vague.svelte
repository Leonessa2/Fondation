<script lang="ts">
  // Les vagues de l'Essaim contre la base (D607), sous les tourelles du Périmètre : la vague que le
  // Superviseur a repérée (d'où elle part, ce qu'elle amène, quand elle arrive), puis la dernière, à revoir.
  import { hordeEnMots, niveauCouvee, ouvrirReplay, superviseurDe, vagueReperee } from '../../lib/combat.svelte';
  import { cheminRapport, cheminVue, SUJET_BASE } from '../../lib/ecrans';
  import Lien from '../../lib/Lien.svelte';
  import { aller } from '../../lib/etat.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.combat.vague;
  const vague = $derived(vagueReperee(vue));
  /** La carte, ouverte sur la ruche d'où part la vague : « Attaquer la ruche » y est à un clic (D606). */
  function voirRuche(ruche: number): void {
    ui.ouvrirLieu = `essaim${ruche}`;
    aller(cheminVue('planete', SUJET_BASE));
  }
  const derniere = $derived([...(vue.etat.combats ?? [])].reverse().find((c) => c.defense) ?? null);
</script>

<Panneau titre={t.titre} badge={vague ? duree(vague.arrivee - vue.maintenant) : ''} ton={vague ? 'orange' : 'neutre'}>
  {#if vague}
    <p class="alerte">
      {remplir(t.reperee, {
        superviseur: superviseurDe(vague.ruche),
        horde: hordeEnMots(vague.ruche, vague.unites),
        temps: duree(vague.arrivee - vue.maintenant),
      })}
    </p>
    <p>{remplir(t.depart, { n: niveauCouvee(vague.ruche) })}</p>
    <p class="note">{remplir(t.tourelles, { n: vue.etat.tourelles.length })}</p>
    <div><button class="btn sm ghost" onclick={() => voirRuche(vague.ruche)}>{t.carte}</button></div>
  {:else}
    <p class="note">{t.calme}</p>
  {/if}
  {#if derniere?.defense}
    <p class="note">
      {remplir(t.derniere, {
        issue: derniere.defense.repoussee
          ? t.repoussee_court
          : remplir(t.passee_court, { pct: nombre(derniere.defense.degats_pct, 1) }),
      })}
    </p>
    <div class="boutons">
      <button class="btn sm ghost" onclick={() => ouvrirReplay(vue, derniere)}>{t.revoir}</button>
      <Lien vers={cheminRapport(derniere.instant)} classe="btn sm ghost">{textes.jeu.combat.rapport}</Lien>
    </div>
  {/if}
</Panneau>

<style>
  p {
    margin: 0 0 8px;
    font-size: 14px;
    color: #e8f3ff;
  }
  .alerte {
    color: #ffb547;
  }
  .note {
    font-size: 13px;
    color: #6f88ad;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
