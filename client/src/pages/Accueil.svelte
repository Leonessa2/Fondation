<script lang="ts">
  import Lien from '../lib/Lien.svelte';
  import textes from '../textes/fr.json';
  // D1351 : l’accueil montre le jeu (audit de la prise en main : rien ne donnait envie avant l’inscription).
  // Trois images déjà dans le jeu, chargées sans retarder la page (loading=lazy, D573).
  import base from '../images/base.webp';
  import teide from '../images/planetes/teide.webp';
  import cargo from '../images/nef_cargo.webp';

  const t = textes.accueil;
  const images = [base, teide, cargo];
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
    <p class="guide secondaire">{t.guide}</p>
  </div>

  <section class="vitrine" aria-labelledby="vitrine-titre">
    <h2 id="vitrine-titre" class="etiquette">{t.vitrine_titre}</h2>
    <ul>
      {#each t.vitrine as v, i (v.titre)}
        <li style:--retard={`${0.15 + i * 0.12}s`}>
          <img src={images[i]} alt="" loading="lazy" decoding="async" />
          <div class="carton">
            <h3>{v.titre}</h3>
            <p>{v.texte}</p>
          </div>
        </li>
      {/each}
    </ul>
  </section>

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
    max-width: 1180px;
    display: flex;
    flex-direction: column;
    gap: clamp(2rem, 6vw, 3.5rem);
  }
  .heros {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: center;
    gap: 1.1rem;
    /* D1511 : la bataille a la place de se voir ; la suite de la page dépasse juste, pour qu'on descende. */
    min-height: calc(100dvh - 250px);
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
    text-shadow: 0 2px 30px rgba(2, 6, 14, 0.9);
  }
  .accroche {
    max-width: 34rem;
    font-size: clamp(1.05rem, 2.6vw, 1.3rem);
    color: var(--texte);
    text-shadow: 0 1px 14px rgba(2, 6, 14, 0.9);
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
  .guide {
    max-width: 34rem;
    font-size: 0.95rem;
  }
  .vitrine {
    display: flex;
    flex-direction: column;
    gap: 0.9rem;
  }
  .vitrine ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 0.8rem;
  }
  .vitrine li {
    position: relative;
    aspect-ratio: 4 / 3;
    overflow: hidden;
    border: 1px solid var(--lisere);
    background: #02060e;
    animation: apparition 0.6s ease-out var(--retard) both;
  }
  .vitrine img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    transition: transform 0.8s ease;
  }
  .vitrine li:hover img {
    transform: scale(1.06);
  }
  .carton {
    position: absolute;
    inset: auto 0 0 0;
    padding: 2.4rem 1rem 0.9rem;
    background: linear-gradient(to top, rgba(2, 6, 14, 0.95) 20%, transparent);
  }
  .carton h3 {
    margin: 0 0 0.25rem;
    font-size: 1rem;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--texte);
  }
  .carton p {
    margin: 0;
    font-size: 0.9rem;
    line-height: 1.4;
    color: var(--secondaire, #b5c6d8);
  }
  @media (prefers-reduced-motion: reduce) {
    .vitrine li {
      animation: none;
    }
    .vitrine img {
      transition: none;
    }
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
  .heros .etiquette {
    text-shadow: 0 0 12px rgba(2, 6, 14, 0.95), 0 0 3px rgba(2, 6, 14, 0.9);
  }
  /* Téléphone couché : le titre et les deux boutons tiennent sans défiler. */
  @media (max-height: 480px) {
    .heros {
      min-height: 0;
      gap: 0.6rem;
    }
    h1 {
      font-size: 3.2rem;
    }
    .accroche {
      font-size: 1.05rem;
    }
  }
  /* Au téléphone, la base se voit au-dessus du titre. */
  @media (max-width: 700px) {
    .heros {
      justify-content: flex-end;
      min-height: calc(100dvh - 190px);
    }
  }
  @media (max-width: 480px) {
    .actions {
      width: 100%;
      flex-direction: column;
    }
  }
</style>
