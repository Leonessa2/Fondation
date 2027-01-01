// L'appareil du joueur : ce qu'il peut porter, et la vue qu'il préfère, en 3D ou en 2D. Tout le monde doit pouvoir jouer : un appareil qui peine passe seul en 2D, et le joueur garde le dernier mot (D2086).
const CLE = 'fondation-defense-vue', EN = 'fondation-defense-essai', SUITE = 'fondation-defense-suite', P = matchMedia('(max-width:700px),(max-height:500px)');
const lis = (k) => { try { return localStorage.getItem(k); } catch { return null; } }, ecris = (k, v) => { try { v === null ? localStorage.removeItem(k) : localStorage.setItem(k, v); } catch { /* pas de mémoire ici */ } };
/** Un téléphone, debout ou couché : un seul panneau ouvert à la fois. */
export const petit = () => P.matches, surPetit = (f) => P.addEventListener('change', f);
/** Un appareil qu'on tient en main : sa mémoire est comptée. */
export const MOBILE = navigator.maxTouchPoints > 0 && matchMedia('(pointer:coarse)').matches;
/** Une vraie carte graphique répond-elle ? Sinon le processeur dessine tout : la 2D s'ouvre dans sa version sobre. */
export const carte = () => { try { const g = document.createElement('canvas').getContext('webgl2', { failIfMajorPerformanceCaveat: true }); g?.getExtension('WEBGL_lose_context')?.loseContext(); return !!g; } catch { return false; } };
/** '2d' ou '3d' : choisi par le joueur ; 'auto' : la 3D a peiné ici ; rien : on essaie. */
export const vue = () => lis(CLE), garde = (v) => ecris(CLE, v);
/** La 3D a fermé la page en plein jeu la dernière fois : la marque est restée, l'appareil manque de mémoire. */
export const tombee = () => { const v = lis(EN); ecris(EN, null); return MOBILE && v && Date.now() - +v < 864e5; };
export function essaie() { if (!MOBILE) return; const la = () => ecris(EN, String(Date.now())), plus = () => ecris(EN, null); la(); addEventListener('pagehide', plus); document.addEventListener('visibilitychange', () => (document.hidden ? plus() : la())); }
/** Ce que l'on retrouve en changeant de vue : le même endroit, le même panneau. */
export const suite = { pose(v) { try { sessionStorage.setItem(SUITE, JSON.stringify(v)); } catch { /* on repart du début */ } }, prend() { try { const v = JSON.parse(sessionStorage.getItem(SUITE)); sessionStorage.removeItem(SUITE); return v; } catch { return null; } } };
