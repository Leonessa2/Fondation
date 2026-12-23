// Fabrique les aperçus embarqués des cartes (D1567) : les quatre calques du fond (mi-marée) fusionnés, 1 600 × 1 000, en WebP.
// À relancer quand une carte change, avec un navigateur ouvert sans fenêtre et son port de contrôle :
//   node outils/apercus-cartes.mjs PORT ADRESSE_DU_JEU client/src/images/carte/apercu teide aliare celean …
// (l'adresse du jeu sert /cartes : par exemple http://localhost:8191)
import fs from 'fs';
const [port, jeu, sortie, ...planetes] = process.argv.slice(2);
const page = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: 'PUT' })).json();
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let n = 0; const att = new Map();
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (att.has(d.id)) { att.get(d.id)(d.result); att.delete(d.id); } };
const cdp = (method, params = {}) => new Promise((r) => { n += 1; att.set(n, r); ws.send(JSON.stringify({ id: n, method, params })); });
await cdp('Page.enable');
await cdp('Page.navigate', { url: `${jeu}/api/sante` });
await new Promise((r) => setTimeout(r, 800));
for (const p of planetes) for (const s of ['ete', 'automne', 'hiver', 'printemps']) {
  const r = await cdp('Runtime.evaluate', { awaitPromise: true, returnByValue: true, expression: `(async()=>{
    const m = await (await fetch('/cartes/manifeste.json')).json(); const f = m.planetes['${p}'].fonds;
    const c = document.createElement('canvas'); c.width = 1600; c.height = 1000; const x = c.getContext('2d'); x.imageSmoothingQuality = 'high';
    let n = 0;
    for (const [k, e] of [['sol','${s}'],['foret','${s}'],['mucus','${s}'],['eau','${s}_mi']]) {
      if (!f.includes(k + '/' + e)) continue;
      const i = new Image(); i.src = '/cartes/${p}/fond/' + k + '/${p}_' + e + '.webp'; await i.decode(); x.drawImage(i, 0, 0, 1600, 1000); n++; }
    return n + '|' + c.toDataURL('image/webp', 0.82); })()` });
  const v = r.result?.value; if (!v) { console.log('ÉCHEC', p, s, JSON.stringify(r).slice(0, 300)); continue; }
  const b = Buffer.from(v.split(',')[1], 'base64');
  fs.writeFileSync(`${sortie}/${p}_${s}.webp`, b); console.log(p, s, v[0] + ' calques', Math.round(b.length / 1024) + ' Ko');
}
await fetch(`http://127.0.0.1:${port}/json/close/${page.id}`); ws.close();
