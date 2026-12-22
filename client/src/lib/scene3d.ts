// D1501 : la scène 3D des combats (public/combat/cinema.html, D1463) montrée par le jeu. La page est de la même
// origine : on cache son tableau de bord pour mettre le nôtre, et on peut prendre son horloge (`__pas`). Sans 3D sur
// l'appareil, elle passe d'elle-même à l'ancien replay : `prendre` rend alors null, et le jeu montre autre chose.

import textes from '../textes/fr.json';

type Vecteur = [number, number, number];

export interface Scene {
  B: { t: number; n: number; fin: number; INTRO: number; SAL: number; s?: { x: number; y: number; z: number; r: number; h: number } };
  M: { niveau: number };
  cam: { oeil: Vecteur; vise: Vecteur; fov: number; map: number; sujet: Vecteur; ouv: number };
  avance(dt: number): void;
  camera(dt: number): void;
  dessine(): void;
  lance(combat: unknown): Promise<void>;
  saut(t: number): void;
}
type Fenetre = Window & { __cine?: Scene; __pas?: number; __fixe?: number };

/** Ce que le jeu dessine lui-même par-dessus : le tableau de bord du replay ne se montre pas. */
const HABILLAGE = '.side,.mid,.logo,.ctl,.tabs,.res,.fx,.voile{display:none!important}';

/** Attend que la scène soit prête et cache son tableau de bord. `horloge` : le jeu décide de l'instant montré. Rend null si
 *  l'appareil ne peut pas la montrer. */
export async function prendre(cadre: HTMLIFrameElement, horloge = false, delai_ms = 25_000): Promise<Scene | null> {
  const debut = performance.now();
  let habillee = false;
  while (performance.now() - debut < delai_ms) {
    if (!cadre.isConnected) return null;
    const f = cadre.contentWindow as Fenetre | null;
    const doc = cadre.contentDocument;
    if (f && doc?.body && f.location.pathname.endsWith('/replay.html')) return null;
    if (f && doc?.head && f.location.pathname.endsWith('/cinema.html')) {
      // `__fixe` : la page ne juge plus elle-même sa vitesse ; c'est le jeu qui règle la qualité.
      if (horloge) f.__pas = f.__fixe = 1;
      if (!habillee) {
        const style = doc.createElement('style');
        style.textContent = HABILLAGE;
        doc.head.append(style);
        habillee = true;
      }
      if (doc.body?.dataset.erreur) return null;
      if (doc.body?.dataset.pret && f.__cine?.B) return f.__cine;
    }
    await new Promise((r) => setTimeout(r, 60));
  }
  return null;
}

/** D1512 : dans tout replay, le bleu est au joueur et le rouge à l'adversaire, même quand c'est lui qui se défend ; et le
 *  bilan parle clair (« état restant » plutôt que « conservé »). */
export function auxCouleursDuJoueur(cadre: HTMLIFrameElement, subi: boolean): void {
  const doc = cadre.contentDocument;
  if (!doc?.head || !cadre.contentWindow?.location.pathname.endsWith('/cinema.html')) return;
  if (subi) {
    const style = doc.createElement('style');
    style.textContent = INVERSE;
    doc.head.append(style);
  }
  const carte = doc.getElementById('card');
  if (!carte) return;
  const observateur = new MutationObserver(() => {
    for (const h of carte.querySelectorAll('.cmp h4')) {
      if (h.textContent?.endsWith(' · conservé')) h.textContent = h.textContent.replace(' · conservé', ` · ${textes.jeu.combat.etat_restant}`);
    }
  });
  observateur.observe(carte, { childList: true, subtree: true });
}
const INVERSE = `
.A .who,.A .lab,.cmp .a h4{color:var(--red)}.D .who,.D .lab,.cmp .d h4{color:var(--blue)}
.A .lab{border-left-color:var(--dl)}.D .lab{border-right-color:rgba(86,189,255,.6)}
.A .val i{background:linear-gradient(90deg,var(--d1),var(--d2))}
.D .val i{background:linear-gradient(270deg,rgba(25,105,185,.95),rgba(40,140,230,.72))}
.A .tac{color:#ffd0d5}.A .tac em{background:var(--d1)}.D .tac{color:#bfe5ff}.D .tac em{background:rgba(40,130,220,.55)}`;
