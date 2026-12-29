<script lang="ts">
  // Le signe d'un lieu sur la carte, le même dans la légende (maquette v4 PC, planches « Repères de la
  // carte » et « Couleurs et tailles des repères »). Une couleur, un rôle (D701) : cyan = toi, gris = les
  // autres colons, blanc, or et noir = les lieux du monde, orange = ce qui se ramasse, vert = où livrer,
  // rose = l'Essaim, rouge = le danger. La taille suit le zoom (D702).
  import { COULEURS_CRISTAUX, COULEURS_ESSAIM, COULEURS_LIGUE, CRISTAUX, TAILLES, TAILLE_HORDE, TAILLES_INFRA, type Couche } from './carte';
  import { IMAGES } from './images';
  import { SYMBOLES_POINTS } from './symboles-points';

  // `horde` : une horde sauvage de l'Essaim en marche (D548), une bête et non un lieu.
  // `livraison` : là où livrer la marchandise d'une mission (vert, D701).
  // `ligue` : la ligue du joueur, pour l'anneau d'une base de sa ligue (D700).
  // `cap` : vers où va la horde, en degrés (0 = vers le haut) ; la pointe de l'anneau le montre (D703).
  let {
    couche,
    niveau = 1,
    petit = false,
    horde = false,
    livraison = false,
    ligue = null,
    cap = null,
    planete = 'teide',
    picto = '',
    roche = '',
    photo = '',
    couvee = 0,
    front = '#f4f8fc',
    prise = null,
    infra = '',
    sorte = '',
    abimee = false,
    interet = '',
    quete = false,
  }: {
    couche: Couche;
    niveau?: number;
    petit?: boolean;
    horde?: boolean;
    livraison?: boolean;
    ligue?: string | null;
    cap?: number | null;
    planete?: string;
    /** Le pictogramme blanc d'un danger (tracé SVG 24 × 24, D596). */
    picto?: string;
    /** La sorte d'un point d'intérêt : un cristal la montre (D635). */
    roche?: string;
    /** Une illustration dans un médaillon (le camp de marché noir, D656). */
    photo?: string;
    /** Le niveau d'une couvée de l'Essaim (D654, D674) : son symbole. */
    couvee?: number;
    /** La couleur d'un bastion du front (D861) : tenu, faible, à sec, ruine, en réserve. */
    front?: string;
    /** D847 : une structure d'État prise par l'Essaim (la planète d'où il vient) : un anneau à ses couleurs. */
    prise?: string | null;
    /** D989 : l'Iris ou une mine industrielle de la Capitale. */
    infra?: '' | 'iris' | 'mine' | 'ferme' | 'barrage' | 'plateforme' | 'station';
    /** D1556 : la sorte d'une infrastructure de l'État, pour son symbole (mine, raffinerie, usine de munitions…). */
    sorte?: string;
    /** D1165 : une infrastructure de l'État abîmée (son liseré passe au rouge). */
    abimee?: boolean;
    /** D2031 : la sorte d'un point d'intérêt, pour son pictogramme. */
    interet?: string;
    /** D2031 : le but de la quête en cours : anneau plein et une étoile. */
    quete?: boolean;
  } = $props();
  /** D1556 (Preda, 23/12 : « les infrastructures d'État doivent avoir leur symbole en noir et blanc ») : fond noir, liseré et
   *  symbole blancs ; un symbole par sorte. Seul un dégât met de la couleur, au liseré. */
  const BLANC = '#f4f8fc';
  const SYMBOLES: Record<string, string> = {
    mine: 'M3.5 15L6.5 6.5 12.5 3.5 19 6l1.8 7.5-4 6.5-8.3.6z M6.5 6.5l6 4 6.5-4.5 M12.5 10.5v9.6 M12.5 10.5L3.5 15 M12.500 10.500l8.300 3',
    raffinerie: 'M3 20.5h18 M5 20.5V9.500h4.500v11 M12.500 20.500V5.500h4v15 M5 13h4.500 M12.500 9.500h4 M12.500 13.500h4 M9.500 16.500h3 M19.500 20.500v-9 M19.500 8.500c-1.200-1.300-.6-2.600 0-4 .6 1.400 1.200 2.700 0 4z',
    usine_munitions: 'M4 20.500V11c0-3 1.300-5.300 3-7.500 1.700 2.200 3 4.500 3 7.500v9.500z M14 20.500V11c0-3 1.300-5.300 3-7.500 1.700 2.200 3 4.500 3 7.500v9.500z M4 16.500h6 M14 16.500h6',
    habitation: 'M3 20.500h18 M5.500 20.500V8.500h6v12 M11.500 20.500V4h7v16.500 M8.500 12v.1 M8.500 16v.1 M15 8v.1 M15 12v.1 M15 16v.1',
    arsenal: 'M3.500 9.500h17v10.500h-17z M3.500 13.500h17 M8.500 9.500V6h7v3.500 M12 12v3.200',
  };
  /** Une étoile à n branches, centrée, dans un carré de 100 (D654). */
  function etoile(n: number, grand: number, petit: number): string {
    return Array.from({ length: n * 2 }, (_, i) => {
      const a = (Math.PI * i) / n - Math.PI / 2;
      const r = i % 2 === 0 ? grand : petit;
      return `${(Math.cos(a) * r).toFixed(1)},${(Math.sin(a) * r).toFixed(1)}`;
    }).join(' ');
  }
  /** Le cristal (D635, D1467) : sa couleur. */
  const cristal = $derived(roche in CRISTAUX ? COULEURS_CRISTAUX[CRISTAUX[roche]] : null);
  /** Les ruches et nids prennent la couleur de l'Essaim de leur planète ; la horde reste rouge, c'est un danger (D614). */
  const essaim = $derived(COULEURS_ESSAIM[planete] ?? COULEURS_ESSAIM.teide);

  // Le disque à pointes de la horde, tel que la maquette (planche « Dangers de la carte », D720).
  const POINTES =
    '0,-49 7.3,-41.4 16.8,-46 21,-36.4 31.5,-37.5 32.2,-27 42.4,-24.5 39.5,-14.4 48.3,-8.5 42,0 48.3,8.5 39.5,14.4 ' +
    '42.4,24.5 32.2,27 31.5,37.5 21,36.4 16.8,46 7.3,41.4 0,49 -7.3,41.4 -16.8,46 -21,36.4 -31.5,37.5 -32.2,27 ' +
    '-42.4,24.5 -39.5,14.4 -48.3,8.5 -42,0 -48.3,-8.5 -39.5,-14.4 -42.4,-24.5 -32.2,-27 -31.5,-37.5 -21,-36.4 -16.8,-46 -7.3,-41.4';
  /** La tête regarde à gauche ; retournée quand la horde part vers la droite (D720). */
  const versDroite = $derived(cap !== null && Math.sin((cap * Math.PI) / 180) > 0.01);

  const taille = $derived.by(() => {
    if (petit) return 18;
    const t = (infra ? TAILLES_INFRA[infra] : horde ? TAILLE_HORDE : TAILLES[couche])[niveau] ?? 24;
    // Montré quand même (choisi, présenté par l'IA) à un zoom où il serait caché.
    return t > 0 ? t : 22;
  });
  /** Assez grand pour un pictogramme ; sinon le triangle seul. */
  const point = $derived(taille < 16);
  const anneau = $derived(couche === 'ligue' ? (COULEURS_LIGUE[ligue ?? ''] ?? '#8b9bb0') : '#8b9bb0');
</script>

<span class="signe" style:width="{taille}px" style:height="{taille}px" aria-hidden="true">
  <!-- D847 : derrière le repère, l'anneau d'une structure prise par l'Essaim. -->
  {#if prise}
    <span class="prise" style:color={(COULEURS_ESSAIM[prise] ?? COULEURS_ESSAIM.teide).bord} style:width="{Math.round(taille * 1.8)}px" style:height="{Math.round(taille * 1.8)}px"></span>
  {/if}
  {#if infra === 'iris'}
    <!-- D989 : l'Iris, porte de la Capitale : lames fermées en spirale. D1556 : en noir et blanc. -->
    <svg width={taille} height={taille} viewBox="-12 -12 24 24" class="ombre">
      <circle r="10.5" fill="#0b0f16" stroke={BLANC} stroke-width="1.8" />
      {#each [0, 60, 120, 180, 240, 300] as a (a)}
        <path d="M0 0L7.5 -4.3A8.6 8.6 0 0 0 0 -8.6z" fill={BLANC} opacity="0.9" transform="rotate({a})" stroke="#0b0f16" stroke-width="0.7" />
      {/each}
    </svg>
  {:else if infra === 'mine'}
    <!-- D993 (Preda : « comme celle des Superviseurs : une forme, un fond noir et un symbole ») : octogone noir, liseré
         blanc ; plus petit qu'un Superviseur. D1556 : le symbole de sa sorte (un bloc de minerai pour une mine). -->
    <svg width={taille} height={taille} viewBox="0 0 24 24" class="ombre fond">
      <polygon points="7.6,1.4 16.4,1.4 22.6,7.6 22.6,16.4 16.4,22.6 7.6,22.6 1.4,16.4 1.4,7.6" fill="#0b0f16" stroke={abimee ? '#ff5f5f' : '#f4f8fc'} stroke-width={abimee ? 2.2 : 1.5} />
    </svg>
    <svg width={taille * 0.66} height={taille * 0.66} viewBox="0 0 24 24" class="dessus" fill="none" stroke="#fff" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
      <path d={SYMBOLES[sorte] ?? SYMBOLES.mine} />
    </svg>
  {:else if infra === 'ferme'}
    <!-- D1104 : une ferme hydroponique, sur le modèle de la mine (une forme, un fond noir, un symbole) : hexagone noir à liseré
         blanc (D1556), une pousse à deux feuilles. -->
    <svg width={taille} height={taille} viewBox="0 0 24 24" class="ombre fond">
      <polygon points="12,1.2 21.6,6.6 21.6,17.4 12,22.8 2.4,17.4 2.4,6.6" fill="#0b0f16" stroke={abimee ? '#ff5f5f' : BLANC} stroke-width={abimee ? 2.2 : 1.5} />
    </svg>
    <svg width={taille * 0.62} height={taille * 0.62} viewBox="0 0 24 24" class="dessus" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
      <path d="M12 21v-9 M12 12C12 7 8.5 4.5 4 4.5 4 9 7 12 12 12z M12 14.5c0-4 3-6.5 8-6.5 0 4-3 6.5-8 6.5z M7 21h10" />
    </svg>
  {:else if infra === 'plateforme'}
    <!-- D1812 : une plateforme de surveillance du joueur : un radar, au liseré cyan de ce qui est à lui. -->
    <svg width={taille} height={taille} viewBox="0 0 24 24" class="ombre fond">
      <circle cx="12" cy="12" r="10.6" fill="#0b0f16" stroke="#43d1ff" stroke-width="1.8" />
    </svg>
    <svg width={taille * 0.66} height={taille * 0.66} viewBox="0 0 24 24" class="dessus" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
      <path d="M12 13.500v7 M8.500 20.500h7 M8 9.500a5 5 0 0 0 0 6 M16 9.500a5 5 0 0 1 0 6 M5 6.500a9.500 9.500 0 0 0 0 12 M19 6.500a9.500 9.500 0 0 1 0 12" />
      <circle cx="12" cy="12.500" r="1.600" fill="#fff" />
    </svg>
  {:else if infra === 'barrage'}
    <!-- D1458, D1556 (Preda, 23/12 : « le barrage doit avoir une forme hexagonale ») : hexagone noir à liseré blanc (rouge
         s'il est abîmé), son mur et l'eau qu'il retient. -->
    <svg width={taille} height={taille} viewBox="0 0 24 24" class="ombre fond">
      <polygon points="12,1 21.6,6.5 21.6,17.5 12,23 2.4,17.5 2.4,6.5" fill="#0b0f16" stroke={abimee ? '#ff5f5f' : BLANC} stroke-width={abimee ? 2.2 : 1.5} stroke-linejoin="round" />
    </svg>
    <svg width={taille * 0.68} height={taille * 0.68} viewBox="0 0 24 24" class="dessus" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
      <path d="M4 5h4l4.500 14H4z" fill="#fff" />
      <path d="M12.500 11.500c1.300-1.300 2.700-1.300 4 0s2.700 1.300 4 0 M14 15.500c1.100-1.300 2.200-1.300 3.300 0s2.200 1.300 3.300 0 M15 19.500h5.500" />
    </svg>
  {:else if infra === 'station'}
    <!-- D1461 : la station marchande déployée d'un colon : rond noir à liseré doré, un étal. -->
    <svg width={taille} height={taille} viewBox="0 0 24 24" class="ombre fond">
      <circle cx="12" cy="12" r="10.6" fill="#0b0f16" stroke="#e8c15a" stroke-width="1.7" />
    </svg>
    <svg width={taille * 0.64} height={taille * 0.64} viewBox="0 0 24 24" class="dessus" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
      <path d="M4 10v10h16V10 M9 20v-6h6v6" />
      <path d="M3 9l2-5h14l2 5c0 1.7-3 1.7-4.500 0-1.500 1.700-3 1.700-4.500 0-1.500 1.700-3 1.700-4.500 0C6 10.700 3 10.700 3 9z" stroke="#e8c15a" />
    </svg>
  {:else if horde}
    <!-- Tête de bête de profil, toujours droite, dans un disque presque noir à pointes et liseré rouge ;
         la pointe de l'anneau donne le sens de marche ; elle « respire » (D703, D706, D720). -->
    <span class="horde-signe">
      <svg width={taille} height={taille} viewBox="-56 -56 112 112" class="disque">
        <polygon points={POINTES} fill="rgba(8,5,7,.96)" stroke="#ff4d5e" stroke-width="3.2" />
        <circle r="36" fill="none" stroke="#ff4d5e" stroke-opacity=".35" stroke-width="1.2" />
        {#if cap !== null}
          <path d="M0 -64l10 15H-10z" transform="rotate({cap})" fill="#ff4d5e" stroke="#1a0005" stroke-width="1.5" />
        {/if}
      </svg>
      <img src={IMAGES.hordeTete} alt="" class="tete" class:droite={versDroite} style:width="{Math.round(taille * 0.92)}px" />
    </span>
  {:else if couche === 'danger'}
    <!-- Triangle = danger ; un seul liseré rouge pour tous, la famille se lit dans le pictogramme (D596, D701). -->
    <svg width={taille} height={taille} viewBox="0 0 24 24" class="triangle">
      <path
        d="M12 1.8c.7 0 1.3.4 1.6.9l9.2 16c.7 1.2-.2 2.7-1.6 2.7H2.8c-1.4 0-2.3-1.5-1.6-2.7l9.2-16c.3-.5.9-.9 1.6-.9z"
        fill="#1a0509"
        stroke="#ff4d5e"
        stroke-width="2"
      />
    </svg>
    {#if picto && !point}
      <svg
        width={Math.round(taille * 0.46)}
        height={Math.round(taille * 0.46)}
        viewBox="0 0 24 24"
        class="dessus"
        style:margin-top="{Math.round(taille * 0.19)}px"
        fill="none"
        stroke="#fff"
        stroke-width="2.1"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path d={picto} />
      </svg>
    {/if}
  {:else if couche === 'base'}
    <!-- D1199 (Preda, 18/12 : « représente ma base par le même symbole que sur l'image ») : le rond cyan à étoile,
         liseré blanc, de la maquette Planète (avant : la station, D635). -->
    <span class="ma-base" style:width="{Math.round(taille * (petit ? 0.8 : 0.75))}px" style:height="{Math.round(taille * (petit ? 0.8 : 0.75))}px" style:font-size="{Math.round(taille * (petit ? 0.8 : 0.75) * 0.6)}px">★</span>
  {:else if couche === 'colon' || couche === 'ligue'}
    <!-- Une autre base : le rond gris ; l'anneau prend la couleur de ta ligue si elle en est (D700). -->
    <svg width={taille} height={taille} viewBox="0 0 24 24" class="ombre">
      <circle cx="12" cy="12" r="10" fill="#1b2a40" stroke={anneau} stroke-width={couche === 'ligue' ? 2.8 : 2} />
      <path d="M7 16.5v-5l5-3.5 5 3.5v5z" fill="#c9dbef" />
    </svg>
  {:else if couche === 'metropole'}
    <!-- Carré blanc « M » (D118). -->
    <span class="metropole" style:font-size="{Math.round(taille * 0.7)}px">M</span>
  {:else if couche === 'capitale'}
    <!-- Losange à étoile (D194), en noir et blanc comme tout ce qui est à l'État (D1556). -->
    <span class="losange" style:width="{taille * 0.65}px" style:height="{taille * 0.65}px"></span>
    <svg width={taille * 0.46} height={taille * 0.46} viewBox="0 0 24 24" class="dessus">
      <path d="M12 1.5l2.4 8.1 8.1 2.4-8.1 2.4-2.4 8.1-2.4-8.1L1.5 12l8.1-2.4z" fill="#fff" />
    </svg>
  {:else if couche === 'front'}
    <!-- Un bastion du front (D861, maquette « Front de l'Essaim ») : contour de la couleur de son état, petite tour.
         D1315 (Preda, 19/12 : « les icônes de bastion doivent plutôt être hexagonales ») : un hexagone à plat (celui des
         Superviseurs est pointu en haut). D1556 : sa tour est blanche ; le liseré ne prend une couleur que s'il va mal. -->
    <svg width={taille} height={taille} viewBox="-12 -12 24 24" class="ombre">
      <polygon points="-10.8,0 -5.4,-9.35 5.4,-9.35 10.8,0 5.4,9.35 -5.4,9.35" fill="#0b0f16" stroke={front} stroke-width="2.4" stroke-linejoin="round" />
      <path d="M-5 5.5V-1.2l2.5-1.5V0h1.8v-3.7l.7-.6.7.6V0h1.8v-2.7L5-1.2v6.7z" fill={BLANC} />
    </svg>
  {:else if couche === 'superviseur'}
    <!-- Hexagone noir, petite tour blanche, liseré blanc (D198). -->
    <svg width={taille} height={taille} viewBox="0 0 24 24" class="ombre fond">
      <polygon points="12,1 21.6,6.5 21.6,17.5 12,23 2.4,17.5 2.4,6.5" fill="#0b0f16" stroke="#f4f8fc" stroke-width="1.5" />
    </svg>
    <svg width={taille * 0.68} height={taille * 0.68} viewBox="0 0 24 24" class="dessus" fill="none" stroke="#fff" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
      <path d="M12 4.2l1.7 2.3h-3.4z M10.8 7.4h2.4l1.3 9.4h-5z M8.4 19h7.2 M9.3 12.2h5.4" />
    </svg>
  {:else if photo}
    <!-- Une illustration en médaillon (camp de marché noir, D656), en attendant le modèle de Preda. -->
    <span class="medaillon" style:width="{Math.round(taille * 1.3)}px" style:height="{Math.round(taille * 1.3)}px">
      <img src={photo} alt="" />
    </span>
  {:else if cristal !== null}
    <!-- D1467 (Preda, 21/12 : « mets plutôt une signalisation à toi ») : un gisement : le rond noir en pointillés orange de ce qui se
         ramasse (D701), et trois cristaux taillés, de la couleur de la roche. -->
    <svg width={taille} height={taille} viewBox="0 0 24 24" class="ombre">
      <circle cx="12" cy="12" r="10.8" fill="#0b0f16" stroke="#ffb547" stroke-width="1.6" stroke-dasharray="3.4 2.25" />
      <g stroke="#0b0f16" stroke-width="0.6" stroke-linejoin="round" transform="translate(12 18.6)">
        {#each [[-38, 0.72], [38, 0.72], [0, 1.08]] as [angle, k] (angle)}
          <g transform="rotate({angle}) scale({k})">
            <path d="M-1.7 0L-3 -8.2 0 -12.4 0 0z" fill={angle > 0 ? cristal.fonce : cristal.clair} />
            <path d="M0 0L0 -12.4 3 -8.2 1.7 0z" fill={angle === 0 ? cristal.fonce : cristal.ombre} />
          </g>
        {/each}
      </g>
    </svg>
  {:else if couche === 'essaim' && couvee > 0}
    <!-- Une couvée de l'Essaim (D654, D674) : son symbole suit son niveau, triangle, étoiles à 4, 5 et 6
         branches, puis tête de mort ; aux couleurs de l'Essaim de la planète (D614). -->
    <svg class="couvee" width={taille * 0.95} height={taille * 0.95} viewBox="-60 -60 120 120" aria-hidden="true">
      <!-- Un médaillon sombre : le symbole se lit même sur l'infestation. -->
      <circle r="56" fill="rgba(10, 4, 12, 0.82)" stroke={essaim.bord} stroke-width="4" />
      {#if couvee <= 1}
        <polygon points="0,-36 33,26 -33,26" fill={essaim.bord} stroke="#14060f" stroke-width="5" stroke-linejoin="round" />
      {:else if couvee <= 4}
        <polygon points={etoile(couvee + 2, 40, couvee === 2 ? 14 : 18)} fill={essaim.bord} stroke="#14060f" stroke-width="4" stroke-linejoin="round" />
      {:else}
        <path
          d="M-27,-6 A27,29 0 1,1 27,-6 L27,8 L16,14 L16,30 L-16,30 L-16,14 L-27,8 Z"
          fill={essaim.bord}
          stroke="#14060f"
          stroke-width="4"
          stroke-linejoin="round"
        />
        <circle cx="-11" cy="-4" r="8" fill="#14060f" />
        <circle cx="11" cy="-4" r="8" fill="#14060f" />
        <polygon points="0,4 -4,12 4,12" fill="#14060f" />
        <path d="M-7,19 V30 M0,19 V30 M7,19 V30" stroke="#14060f" stroke-width="3" />
      {/if}
    </svg>
  {:else if couche === 'essaim' || roche === 'nid'}
    <!-- Une ruche de l'Essaim : losange aux couleurs de l'Essaim de la planète (D569, D161, D614). -->
    <span
      class="ruche"
      style:width="{taille * 0.54}px"
      style:height="{taille * 0.54}px"
      style:background={essaim.fond}
      style:border-color={essaim.bord}
    ></span>
  {:else if livraison}
    <!-- Où livrer une mission : vert (D701). -->
    <span class="rond livraison">
      <svg width={taille / 2} height={taille / 2} viewBox="0 0 24 24" fill="none" stroke="#5fe0a0" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
        <path d="M4 12l5 5L20 6" />
      </svg>
    </span>
  {:else}
    <!-- Caisses d'une mission, épave, conteneur… : ce qui se ramasse, en pointillés orange (D701). D2031 : un pictogramme par
         sorte ; le but d'une quête a l'anneau plein et une étoile. -->
    <span class="rond caisses" class:quete>
      <svg width={taille * (interet ? 0.6 : 0.5)} height={taille * (interet ? 0.6 : 0.5)} viewBox="0 0 24 24" fill="none" stroke="#ffb547" stroke-width={interet ? 2 : 1.7} stroke-linecap="round" stroke-linejoin="round">
        <path d={SYMBOLES_POINTS[interet] ?? 'M3 7l9-4 9 4v10l-9 4-9-4z M3 7l9 4 9-4 M12 11v10'} />
      </svg>
    </span>
  {/if}
  {#if quete}
    <svg class="etoile" width={taille * 0.46} height={taille * 0.46} viewBox="0 0 24 24" style:transform="translate({taille * 0.42}px, {-taille * 0.42}px)">
      <path d="M12 1.500l3.200 6.900 7.500.9-5.500 5.100 1.500 7.400L12 18.100l-6.700 3.700 1.500-7.400L1.300 9.300l7.500-.9z" fill="#ffd77a" stroke="#1e1204" stroke-width="1.800" stroke-linejoin="round" />
    </svg>
  {/if}
</span>

<style>
  .signe {
    position: relative;
    display: grid;
    place-items: center;
  }
  .signe > :global(*) {
    grid-area: 1 / 1;
  }
  /* D847 : prise par l'Essaim, un anneau pointillé à ses couleurs qui bat lentement. */
  .prise {
    border: 3.5px dashed currentColor;
    border-radius: 50%;
    background: color-mix(in srgb, currentColor 22%, transparent);
    box-shadow: 0 0 10px currentColor;
    pointer-events: none;
    animation: prise 2.4s ease-in-out infinite;
  }
  @keyframes prise {
    50% {
      opacity: 0.45;
      transform: rotate(20deg) scale(1.08);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .prise {
      animation: none;
    }
  }
  svg {
    display: block;
    overflow: visible;
  }
  .triangle {
    filter: drop-shadow(0 2px 3px rgba(0, 0, 0, 0.75));
  }
  .ombre {
    filter: drop-shadow(0 2px 3px rgba(0, 0, 0, 0.7));
  }
  .dessus {
    position: relative;
  }
  .rond {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    box-sizing: border-box;
    border-radius: 50%;
    box-shadow: 0 2px 10px rgba(0, 0, 0, 0.55);
  }
  .ma-base {
    display: grid;
    place-items: center;
    border: 2px solid #ffffff;
    border-radius: 50%;
    background: #43d1ff;
    color: #03101c;
    font-family: Rajdhani, sans-serif;
    font-weight: 700;
    line-height: 1;
    box-shadow: 0 0 10px rgba(67, 209, 255, 0.55);
  }
  .metropole {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    box-sizing: border-box;
    background: linear-gradient(180deg, #fff, #d9e3ee);
    border: 1.5px solid #fff;
    box-shadow:
      0 0 0 2px rgba(2, 6, 14, 0.85),
      0 3px 10px rgba(0, 0, 0, 0.6);
    color: #0a1626;
    font-family: Rajdhani, sans-serif;
    font-weight: 700;
    line-height: 1;
  }
  .losange {
    transform: rotate(45deg);
    background: #0b0f16;
    border: 1.5px solid #f4f8fc;
    box-shadow:
      0 0 0 2px rgba(2, 6, 14, 0.7),
      0 3px 10px rgba(0, 0, 0, 0.6);
  }
  .caisses {
    border: 2px dashed #ffb547;
    background: rgba(30, 18, 4, 0.85);
  }
  .caisses.quete {
    border-style: solid;
    border-color: #ffd77a;
  }
  .livraison {
    border: 1.5px solid #5fe0a0;
    background: rgba(4, 30, 18, 0.88);
  }
  .horde-signe {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    animation: respire 1.9s ease-in-out infinite;
  }
  .horde-signe > * {
    grid-area: 1 / 1;
  }
  .disque {
    filter: drop-shadow(0 0 7px rgba(255, 77, 94, 0.7)) drop-shadow(0 2px 3px #000);
  }
  .tete {
    position: relative;
    height: auto;
    filter: brightness(1.3) saturate(1.1) drop-shadow(0 0 1px rgba(255, 214, 196, 0.95))
      drop-shadow(0 2px 2px rgba(0, 0, 0, 0.9));
  }
  .tete.droite {
    transform: scaleX(-1);
  }
  @keyframes respire {
    0%,
    100% {
      transform: scale(1);
    }
    50% {
      transform: scale(1.09);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .horde-signe {
      animation: none;
    }
  }
  .couvee {
    overflow: visible;
    filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.7));
  }
  .ruche {
    transform: rotate(45deg);
    box-sizing: border-box;
    border: 2px solid;
    box-shadow: 0 2px 6px rgba(0, 0, 0, 0.6);
  }
  .medaillon {
    display: block;
    overflow: hidden;
    border: 2px solid #f0b429;
    border-radius: 50%;
    box-shadow: 0 0 0 2px #0b0f16, 0 2px 6px rgba(0, 0, 0, 0.6);
  }
  .medaillon img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
