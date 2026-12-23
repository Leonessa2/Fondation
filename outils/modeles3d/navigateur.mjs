// D1487 : ouvrir un navigateur sans fenêtre et le refermer pour de bon. Edge rend la main tout de suite et continue dans un autre
// processus : arrêter celui qu'on a lancé ne ferme rien. On lui demande donc de se fermer lui-même. Le profil est gardé d'une fois
// sur l'autre (un par navigateur ouvert) : les programmes de la carte graphique n'y sont compilés qu'une fois.
import { mkdirSync, readFileSync, rmSync, rmdirSync, statSync } from 'node:fs'; import { spawn } from 'node:child_process'; import { join } from 'node:path'; import { tmpdir } from 'node:os';
const EDGE = 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', dort = (ms) => new Promise((r) => setTimeout(r, ms));

/** Rend de quoi refermer le navigateur (à attendre avant de quitter). */
export function ouvre(url, { W = 800, H = 600, angle = 'd3d11' } = {}) {
  let d, v; for (let i = 0; !v; i++) { const q = join(tmpdir(), 'fondation-photo', angle + i), n = q + '.pris'; mkdirSync(q, { recursive: true }); try { if (Date.now() - statSync(n).mtimeMs > 300000) rmdirSync(n); } catch { /* libre */ } try { mkdirSync(n); d = q; v = n; } catch { /* pris par un autre */ } }
  const port = join(d, 'DevToolsActivePort'); rmSync(port, { force: true });
  const p = spawn(EDGE, ['--headless=new', '--inprivate', '--disable-sync', '--disable-features=msImplicitSignin', '--no-first-run', '--ignore-gpu-blocklist', '--use-angle=' + angle, '--remote-debugging-port=0', '--user-data-dir=' + d, `--window-size=${W},${H}`, url], { stdio: 'ignore' });
  return async () => {
    try {
      const [n, chemin] = readFileSync(port, 'utf8').trim().split('\n'), w = new WebSocket(`ws://127.0.0.1:${n}${chemin}`);
      let ouvert = 0; await Promise.race([new Promise((r, x) => { w.onopen = () => { ouvert = 1; w.send('{"id":1,"method":"Browser.close"}'); }; w.onclose = r; w.onerror = (e) => (ouvert ? r() : x(e)); }), dort(4000)]);
    } catch { p.kill(); console.error('navigateur : fermeture propre impossible, profil ' + d); }
    try { rmdirSync(v); } catch { /* */ }
  };
}
