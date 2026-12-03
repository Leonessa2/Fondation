<script lang="ts">
  // Page ouverte par le lien du mail de confirmation.
  // La validation est une demande POST faite par ce script : un robot de messagerie qui
  // « visite » le lien pour le vérifier ne consomme donc pas le jeton à la place du joueur.
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import { prendreJeton, session } from '../lib/etat.svelte';
  import Lien from '../lib/Lien.svelte';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';

  const t = textes.confirmer;

  let etape = $state<'en_cours' | 'fait' | 'echec' | 'sans_jeton'>('en_cours');
  let pseudo = $state('');

  onMount(async () => {
    const jeton = prendreJeton();
    if (!jeton) {
      etape = 'sans_jeton';
      return;
    }
    try {
      const moi = await api.confirmation({ jeton });
      session.moi = moi;
      pseudo = moi.pseudo;
      etape = 'fait';
    } catch {
      etape = 'echec';
    }
  });
</script>

{#if etape === 'en_cours'}
  <Panneau titre={t.titre}>
    <p class="secondaire" role="status">{t.en_cours}</p>
  </Panneau>
{:else if etape === 'fait'}
  <Panneau titre={t.fait_titre}>
    <p class="message succes" role="status">{t.fait_texte.replace('{pseudo}', pseudo)}</p>
    <Lien vers="/" classe="bouton large">{t.entrer}</Lien>
  </Panneau>
{:else if etape === 'echec'}
  <Panneau titre={t.echec_titre}>
    <p class="message erreur" role="alert">{t.echec_texte}</p>
    <Lien vers="/connexion" classe="bouton large">{textes.connexion.valider}</Lien>
  </Panneau>
{:else}
  <Panneau titre={t.titre}>
    <p class="secondaire">{t.sans_jeton}</p>
    <Lien vers="/">{textes.commun.retour_accueil}</Lien>
  </Panneau>
{/if}
