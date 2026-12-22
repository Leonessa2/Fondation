// Ouvre le replay 3D sans construire le client : node outils/modeles3d/voir.mjs [port], puis http://localhost:4188/combat/cinema.html
import { createServer } from 'node:http'; import { readFileSync } from 'node:fs'; import { extname, normalize, sep } from 'node:path'; import { fileURLToPath } from 'node:url';
const RAC = fileURLToPath(new URL('../../client/public/', import.meta.url)), port = +(process.argv[2] || 4188), T = { '.html': 'text/html;charset=utf-8', '.js': 'text/javascript;charset=utf-8', '.webp': 'image/webp', '.woff2': 'font/woff2', '.css': 'text/css' };
createServer((q, s) => {
  const u = decodeURIComponent(new URL(q.url, 'http://x').pathname); if (u === '/') { s.writeHead(302, { location: '/combat/cinema.html' }); s.end(); return; }
  const f = normalize(RAC + u); if (!f.startsWith(normalize(RAC)) || f.includes('..' + sep)) { s.writeHead(403); s.end(); return; }
  try { const b = readFileSync(f); s.writeHead(200, { 'content-type': T[extname(f)] || 'application/octet-stream', 'cache-control': 'no-store' }); s.end(b); } catch { s.writeHead(404); s.end(); }
}).listen(port, '127.0.0.1', () => console.log(`http://localhost:${port}/combat/cinema.html`));
