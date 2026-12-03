<script lang="ts">
  import Lien from '../lib/Lien.svelte';
  import textes from '../textes/fr.json';

  const t = textes.accueil;
</script>

<div class="accueil">
  <div class="heros">
    <p class="etiquette">{t.surtitre}</p>
    <h1>{t.titre}</h1>
    <p class="accroche">{t.accroche}</p>
    <div class="actions">
      <Lien vers="/inscription" classe="bouton">{t.inscription}</Lien>
      <Lien vers="/connexion" classe="bouton fantome">{t.connexion}</Lien>
    </div>
  </div>

  <ul class="points">
    {#each t.points as point (point.titre)}
      <li>
        <h2>{point.titre}</h2>
        <p class="secondaire">{point.texte}</p>
      </li>
    {/each}
  </ul>

  <p class="discret etat">{t.etat}</p>
</div>

<style>
  .accueil {
    width: 100%;
    max-width: 980px;
    display: flex;
    flex-direction: column;
    gap: clamp(2rem, 6vw, 3.5rem);
  }
  .heros {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 1.1rem;
    animation: apparition 0.5s ease-out both;
  }
  h1 {
    font-size: clamp(3rem, 13vw, 7rem);
    font-weight: 700;
    letter-spacing: 0.12em;
    line-height: 0.95;
    /* Compense l'espacement après la dernière lettre. */
    margin-right: -0.12em;
    color: var(--texte);
    text-shadow: 0 0 42px rgba(67, 209, 255, 0.35);
  }
  .accroche {
    max-width: 34rem;
    font-size: clamp(1.05rem, 2.6vw, 1.3rem);
    color: var(--texte);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.8rem;
    margin-top: 0.5rem;
  }
  .points {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: 1px;
    background: var(--lisere);
    border: 1px solid var(--lisere);
  }
  .points li {
    padding: 1.2rem 1.25rem;
    background: var(--verre);
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }
  .points h2 {
    font-size: 1.05rem;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--accent);
  }
  .points p {
    font-size: 0.95rem;
  }
  .etat {
    border-left: 2px solid var(--planete);
    padding-left: 0.8rem;
  }
  @keyframes apparition {
    /* Seulement un glissement : le contenu reste lisible même si l'animation ne démarre pas. */
    from {
      transform: translateY(10px);
    }
  }
  @media (max-width: 480px) {
    .actions {
      width: 100%;
      flex-direction: column;
    }
  }
</style>
