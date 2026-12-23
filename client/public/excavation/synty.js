// D1651 : les modèles du mécha viennent du pack Synty de Preda. Sa licence permet de s'en servir dans le jeu, pas d'en donner
// les fichiers, et le dépôt est public : ils n'y sont pas. Le serveur les lit dans son dossier (`modeles.rs`), préparés par
// `outils/modeles-excavation.mjs`. Sans eux, `absent` : le mécha ne descend pas, le chantier se fait tout seul.
const VIDE = { nv: 0, ni: 0, tete: {}, os: {}, chassis: {}, images: [], absent: true };
async function lire() {
  if (typeof document === 'undefined') return VIDE; // hors du navigateur : seule la mine sert
  try {
    const r = await fetch('/modeles/excavation.json');
    return r.ok ? await r.json() : VIDE;
  } catch {
    return VIDE;
  }
}
export const SYNTY = await lire();
/** Les points et les triangles, compressés. */
export async function brut() {
  const r = await fetch(`/modeles/excavation.bin?v=${SYNTY.version}`);
  if (!r.ok) throw new Error('modèles du mécha introuvables');
  return new Uint8Array(await new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
}
