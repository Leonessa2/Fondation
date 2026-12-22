// D1457 : écrit client/public/combat/effet_{boum,acide,fumee,noire}.webp (outils/effets-replay.html, Edge sans fenêtre).
import { execFile } from 'node:child_process';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
const ICI = dirname(fileURLToPath(import.meta.url)), profil = mkdtempSync(join(tmpdir(), 'effets-'));
execFile('C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', ['--headless=new', '--ignore-gpu-blocklist', '--use-angle=vulkan', `--user-data-dir=${profil}`, '--virtual-time-budget=400000', '--dump-dom', pathToFileURL(join(ICI, 'effets-replay.html')).href],
  { encoding: 'utf8', maxBuffer: 1 << 28, timeout: 300000 }, (e, html) => { try { rmSync(profil, { recursive: true, force: true }); } catch {}
    if (e) throw e; const m = html.replace(/<script[\s\S]*?<\/script>/g, '').match(/(RESULTAT|ERREUR)([\s\S]*?)#FIN#/); if (!m || m[1] === 'ERREUR') throw Error(m ? m[2] : 'aucun résultat');
    for (const [k, v] of Object.entries(JSON.parse(m[2].replace(/&quot;/g, '"').replace(/&amp;/g, '&')))) { const b = Buffer.from(v.split(',')[1], 'base64'); writeFileSync(join(ICI, `../client/public/combat/effet_${k}.webp`), b); console.log(k, (b.length / 1024).toFixed(0) + ' Ko'); } });
