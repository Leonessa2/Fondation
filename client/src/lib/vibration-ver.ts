// Les vibrations d'un ver des sables sous terre (D820) : dessinées comme les zones de danger de la maquette v4
// (case de 262 × 150 px, le ver au point (131, 75), 2 px par unité), avec leurs animations (dangers-dessins.css).

/** Un sillon sinueux sous le sable, de -50 à 50. */
const SILLON = Array.from({ length: 51 }, (_, i) => {
  const x = -50 + i * 2;
  return `${x.toFixed(1)},${(5.5 * Math.sin(x / 13) + 0.06 * x).toFixed(1)}`;
}).join(' ');

/** Les grains de sable qui sautent : x, y, rayon, hauteur du saut, durée, retard. */
const GRAINS: [number, number, number, number, number, number][] = [
  [-14, 6, 1.5, -3.2, 0.9, 0],
  [9, -7, 1.2, -2.6, 0.8, 0.25],
  [17, 5, 1.3, -3.6, 1.1, 0.5],
  [-5, -10, 1, -2.2, 0.7, 0.1],
  [-24, -3, 1.1, -2.8, 1, 0.65],
  [26, -4, 1, -2.4, 0.85, 0.35],
  [3, 11, 1.4, -3, 0.95, 0.8],
  [-31, 9, 0.9, -2, 0.75, 0.45],
];

/** Le dessin, avec des noms de filtres propres à ce ver (`p`). */
export function dessinVibration(p: string): string {
  const ondes = [0, 0.8, 1.6, 2.4]
    .map(
      (retard) =>
        `<ellipse rx="56" ry="37" fill="url(#${p}o)" style="--o:.85;animation:zOndeC 3.2s ease-out ${retard}s infinite both"/>`,
    )
    .join('');
  const grains = GRAINS.map(
    ([x, y, r, h, d, retard], i) =>
      `<circle cx="${x}" cy="${y}" r="${r}" fill="${i % 2 ? '#c9a66b' : '#efd7a4'}" style="--h:${h}px;animation:zHop ${d}s ease-in-out ${retard}s infinite"/>`,
  ).join('');
  return (
    `<svg class="zz" aria-hidden="true" width="146" height="146" viewBox="-65 -65 130 130" style="position:absolute;left:58px;top:2px;z-index:2;overflow:visible;pointer-events:none">` +
    `<defs>` +
    `<filter id="${p}f" x="-40%" y="-40%" width="180%" height="180%"><feTurbulence type="fractalNoise" baseFrequency="0.16" numOctaves="3" seed="23"/><feDisplacementMap in="SourceGraphic" scale="4.5" xChannelSelector="R" yChannelSelector="G"/><feGaussianBlur stdDeviation="0.35"/></filter>` +
    `<filter id="${p}b" x="-30%" y="-60%" width="160%" height="220%"><feGaussianBlur stdDeviation="2.4"/></filter>` +
    `<radialGradient id="${p}g"><stop offset="0" stop-color="#3a220e" stop-opacity=".4"/><stop offset=".6" stop-color="#3a220e" stop-opacity=".14"/><stop offset="1" stop-color="#3a220e" stop-opacity="0"/></radialGradient>` +
    `<radialGradient id="${p}o"><stop offset=".68" stop-color="#fff0d2" stop-opacity="0"/><stop offset=".8" stop-color="#fff0d2" stop-opacity=".55"/><stop offset=".88" stop-color="#2a1808" stop-opacity=".45"/><stop offset="1" stop-color="#2a1808" stop-opacity="0"/></radialGradient>` +
    `</defs>` +
    `<ellipse rx="58" ry="38" fill="url(#${p}g)" style="--o0:.55;--o1:1;animation:zPulse 2.6s ease-in-out infinite"/>` +
    `<g style="animation:zTrem .9s linear infinite">` +
    `<g filter="url(#${p}f)">${ondes}</g>` +
    // Le sillon du ver, qui file sous le sable.
    `<polyline points="${SILLON}" fill="none" stroke="#2a1206" stroke-opacity=".38" stroke-width="7" stroke-linecap="round" filter="url(#${p}b)" stroke-dasharray="44 230" style="--d:-274px;animation:zFlow 5s linear infinite"/>` +
    // La bosse de sable que le ver soulève en passant, en tête du sillon.
    `<polyline points="${SILLON}" transform="translate(1 2.6)" fill="none" stroke="#1a0b03" stroke-opacity=".45" stroke-width="9" stroke-linecap="round" filter="url(#${p}b)" stroke-dasharray="12 262" stroke-dashoffset="-34" style="--d:-308px;animation:zFlow 5s linear infinite"/>` +
    `<polyline points="${SILLON}" fill="none" stroke="#d9b77a" stroke-width="7" stroke-linecap="round" stroke-dasharray="12 262" stroke-dashoffset="-34" style="--d:-308px;animation:zFlow 5s linear infinite"/>` +
    `<polyline points="${SILLON}" transform="translate(-.8 -1.6)" fill="none" stroke="#fbe7bd" stroke-opacity=".85" stroke-width="2.4" stroke-linecap="round" stroke-dasharray="9 265" stroke-dashoffset="-35.5" style="--d:-309.5px;animation:zFlow 5s linear infinite"/>` +
    `<g filter="url(#${p}f)">` +
    `<polyline points="${SILLON}" fill="none" stroke="#1e0c04" stroke-opacity=".55" stroke-width="2.2" stroke-linecap="round" stroke-dasharray="30 244" style="--d:-274px;animation:zFlow 5s linear infinite"/>` +
    `<polyline points="${SILLON}" transform="translate(-1.2 -1.5)" fill="none" stroke="#f8dcaa" stroke-opacity=".7" stroke-width="1.1" stroke-linecap="round" stroke-dasharray="30 244" style="--d:-274px;animation:zFlow 5s linear infinite"/>` +
    `<path d="M-10 -2 L-5 1 L-1 -1.5 L3 2 L8 0.5 M-1 -1.5 L0 -6 M3 2 L4.5 6" fill="none" stroke="#140a04" stroke-opacity=".75" stroke-width="1" stroke-linecap="round" style="--o0:.35;--o1:.9;animation:zPulse 1.3s ease-in-out infinite"/>` +
    `</g>` +
    grains +
    `</g></svg>`
  );
}
