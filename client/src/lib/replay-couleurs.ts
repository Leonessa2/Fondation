import textes from '../textes/fr.json';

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
