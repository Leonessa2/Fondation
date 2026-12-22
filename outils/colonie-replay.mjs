// D1455 : la colonie de la vue Surface (maquettes/audit-ui/v4/sources/colonie_rendu.html, v17 validée), rendue sous l'angle du
// replay de combat : la même base, vue d'un peu plus bas (27° au lieu de 45°). Écrit client/public/combat/colonie_<état>.webp.
// usage : node outils/colonie-replay.mjs [k=4] [el=27]
import { execFile } from 'node:child_process';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
const ICI = dirname(fileURLToPath(import.meta.url));
const arg = (k, d) => (process.argv.find((x) => x.startsWith(k + '=')) || '').slice(k.length + 1) || d;
const EDGE = 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
const PAGE = pathToFileURL(join(ICI, '../../maquettes/audit-ui/v4/sources/colonie_rendu.html')).href;
const K = arg('k', '4'), EL = arg('el', '27'), S = 240 * K;
const edge = (url) => new Promise((ok, non) => {
  const profil = mkdtempSync(join(tmpdir(), 'colonie-'));
  execFile(EDGE, ['--headless=new', '--hide-scrollbars', '--allow-file-access-from-files', '--ignore-gpu-blocklist', '--use-angle=vulkan', `--user-data-dir=${profil}`, '--virtual-time-budget=800000', '--dump-dom', url],
    { encoding: 'utf8', maxBuffer: 1 << 29, timeout: 600000 }, (e, html) => { try { rmSync(profil, { recursive: true, force: true }); } catch {} ; e ? non(e) : ok(html); });
});
const lire = (html) => { const m = html.replace(/<script[\s\S]*?<\/script>/g, '').match(/(RESULTAT|ERREUR)([\s\S]*?)#FIN#/); if (!m || m[1] === 'ERREUR') throw new Error(m ? m[2] : 'aucun résultat');
  return JSON.parse(m[2].replace(/&quot;/g, '"').replace(/&amp;/g, '&')); };
const images = {};
await Promise.all(['neuve', 'attaquee', 'detruite'].map(async (etat) => {
  const r = lire(await edge(`${PAGE}#k=${K}&az=0&el=${EL}&seul=${etat}_ete`));
  images[etat] = r[`${etat}_ete_${S}`]; if (etat === 'neuve') images.signal = r[`signal_${S}`];
}));
// en WebP, par le même navigateur
const page = join(mkdtempSync(join(tmpdir(), 'webp-')), 'p.html');
writeFileSync(page, `<pre id=o></pre>${Object.entries(images).map(([k, v]) => `<img id="i_${k}" src="${v}">`).join('')}<script>onload=()=>{const R={};for(const i of document.images){const c=document.createElement('canvas');c.width=i.naturalWidth;c.height=i.naturalHeight;c.getContext('2d').drawImage(i,0,0);R[i.id.slice(2)]=c.toDataURL('image/webp',.86);}for(const i of [...document.images])i.remove();document.getElementById('o').textContent='RESULTAT'+JSON.stringify(R)+'#FIN#';}</script>`);
const w = lire(await edge(pathToFileURL(page).href));
for (const k in w) { const f = join(ICI, `../client/public/combat/colonie_${k}.webp`), b = Buffer.from(w[k].split(',')[1], 'base64'); writeFileSync(f, b); console.log(f, (b.length / 1024).toFixed(0) + ' Ko'); }
