<script lang="ts">
  // La Capitale impériale : pour l'instant, le classement des colons (points = ce qui a été
  // construit). Le Parlement et le reste arriveront plus tard.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { CHEMIN_RESUME } from '../../lib/ecrans';
  import { nombre } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { LigneClassement } from '../../types/LigneClassement';

  const t = textes.jeu.capitale;

  let lignes = $state<LigneClassement[] | null>(null);
  let panne = $state(false);
  let lecture = $state(false);

  async function lire() {
    lecture = true;
    panne = false;
    try {
      lignes = (await api.classement()).lignes;
    } catch (erreur) {
      console.error('Lecture du classement impossible', erreur);
      panne = true;
    } finally {
      lecture = false;
    }
  }

  onMount(() => {
    void lire();
  });

  const moi = $derived(lignes?.find((ligne) => ligne.moi) ?? null);
</script>

<div class="capitale">
  <header class="hero">
    <img src={IMAGES.capitale} alt="" />
    <div class="ombre"></div>
    <div class="dessus">
      <Lien vers={CHEMIN_RESUME} classe="retour">
        <Icone trace={SIGNES.gauche} taille={14} />
        {t.retour_base}
      </Lien>
      <p class="surtitre">{t.surtitre}</p>
      <h1>{t.nom}</h1>
      {#if moi}
        <dl class="chiffres">
          <div>
            <dt>{t.ton_rang}</dt>
            <dd>{moi.rang}<small> / {lignes?.length ?? 0}</small></dd>
          </div>
          <div>
            <dt>{t.tes_points}</dt>
            <dd>{nombre(moi.points)}</dd>
          </div>
        </dl>
      {/if}
    </div>
  </header>

  <section class="classement">
    <header>
      <h2>{t.classement}</h2>
      <button class="btn sm ghost" disabled={lecture} onclick={() => void lire()}>{t.actualiser}</button>
    </header>
    <p class="note">{t.intro}</p>

    {#if panne}
      <p class="note ba">{t.panne}</p>
    {:else if lignes === null}
      <p class="lab" role="status">{t.charge}</p>
    {:else}
      <table>
        <thead>
          <tr>
            <th scope="col" class="rang">{t.rang}</th>
            <th scope="col">{t.colon}</th>
            <th scope="col" class="points">{t.points}</th>
          </tr>
        </thead>
        <tbody>
          {#each lignes as ligne (ligne.rang + ligne.pseudo)}
            <tr class:moi={ligne.moi}>
              <td class="rang">{ligne.rang}</td>
              <td class="pseudo">
                {ligne.pseudo}
                {#if ligne.moi}<span class="toi">{t.toi}</span>{/if}
              </td>
              <td class="points">{nombre(ligne.points)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </section>
</div>

<style>
  .capitale {
    --or: #f0b429;
    min-height: 100%;
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 16px 18px 28px;
  }
  .hero {
    position: relative;
    min-height: 260px;
    display: flex;
    overflow: hidden;
    clip-path: polygon(0 0, calc(100% - 36px) 0, 100% 36px, 100% 100%, 36px 100%, 0 calc(100% - 36px));
    border: 1px solid rgba(240, 180, 41, 0.3);
  }
  .hero img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .ombre {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.92), rgba(2, 6, 14, 0.5) 55%, rgba(2, 6, 14, 0.2)),
      linear-gradient(0deg, rgba(2, 6, 14, 0.9), transparent 55%);
  }
  .dessus {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: flex-end;
    gap: 8px;
    width: 100%;
    padding: 18px 28px 24px 44px;
  }
  .dessus :global(.retour) {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    margin: 0 0 auto -26px;
    padding: 0 12px 0 8px;
    background: rgba(0, 0, 0, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.25);
    color: #e8f3ff;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .surtitre {
    font: 600 12px var(--titre);
    letter-spacing: 4px;
    color: var(--or);
    text-transform: uppercase;
  }
  h1 {
    font-size: clamp(30px, 5.4vw, 60px);
    line-height: 1;
    letter-spacing: clamp(4px, 0.9vw, 10px);
  }
  .chiffres {
    display: flex;
    gap: 32px;
    margin: 8px 0 0;
  }
  .chiffres dt {
    font: 600 10px var(--titre);
    letter-spacing: 2.5px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .chiffres dd {
    margin: 0;
    font: 22px var(--mono);
    color: var(--or);
  }
  .chiffres small {
    font-size: 12px;
    color: #8fb0d3;
  }

  .classement {
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: 100%;
    max-width: 720px;
    padding: 14px 16px 16px;
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(12px);
  }
  .classement header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  h2 {
    font-size: 16px;
    letter-spacing: 4px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    padding: 8px 10px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.25);
    font: 600 10px var(--titre);
    letter-spacing: 2.5px;
    color: #8fb0d3;
    text-align: left;
    text-transform: uppercase;
  }
  td {
    padding: 9px 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    color: #e8f3ff;
  }
  .rang {
    width: 64px;
    font-family: var(--mono);
    color: #8fb0d3;
  }
  .points {
    font-family: var(--mono);
    text-align: right;
  }
  .pseudo {
    overflow-wrap: anywhere;
  }
  .toi {
    margin-left: 8px;
    padding: 1px 6px;
    border: 1px solid var(--or);
    color: var(--or);
    font: 700 10px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  tr.moi td {
    background: rgba(240, 180, 41, 0.08);
  }
  tr.moi .rang {
    color: var(--or);
  }

  @media (max-width: 900px) {
    .capitale {
      padding: 10px 10px 24px;
    }
    .hero {
      min-height: 200px;
    }
    .dessus {
      padding: 12px 16px 18px 22px;
    }
    .dessus :global(.retour) {
      margin-left: -10px;
    }
  }
</style>
