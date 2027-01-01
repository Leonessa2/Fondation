// La vue que le joueur préfère, en 3D ou en 2D, et ce que son appareil peut porter. Tout le monde doit pouvoir descendre : un appareil qui peine passe seul en 2D, et le joueur garde le dernier mot (D2087).
const CLE = 'fondation-descente-plat', EN = 'fondation-descente-essai';
const lis = (k) => { try { return localStorage.getItem(k); } catch { return null; } }, ecris = (k, v) => { try { v === null ? localStorage.removeItem(k) : localStorage.setItem(k, v); } catch { /* pas de mémoire ici */ } };
/** Un appareil qu'on tient en main : sa mémoire est comptée. */
const MOBILE = navigator.maxTouchPoints > 0 && matchMedia('(pointer:coarse)').matches;
/** '2d' ou '3d' : choisi par le joueur ; 'auto' : la 3D a peiné ici ; rien : on essaie. */
export const vue = () => lis(CLE), garde = (v) => ecris(CLE, v);
/** La 3D a fermé la page en pleine descente la dernière fois : la marque est restée, l'appareil manque de mémoire. */
export const tombee = () => { const v = lis(EN); ecris(EN, null); return !!(MOBILE && v && Date.now() - +v < 864e5); };
let suivi = false;
/** en3d : la 3D est ouverte ; si la page disparaît sans prévenir, la marque reste. */
export function essaie(en3d) { if (!MOBILE) return; const la = () => ecris(EN, String(Date.now())), plus = () => ecris(EN, null); suivi = en3d; if (en3d) la(); else plus(); if (essaie.pose) return; essaie.pose = true; addEventListener('pagehide', plus); document.addEventListener('visibilitychange', () => (document.hidden || !suivi ? plus() : la())); }
