// Les vibrations d'un ver des sables sous terre (D820, D823) : dessinées comme les zones de danger de la maquette v4
// (case de 262 × 150 px, le ver au point (131, 75), 2 px par unité), avec leurs animations (dangers-dessins.css).
// Seulement des ondes dans le sable : ni le ver, ni son sillon, ni fissure, ni point lumineux (Jonathan, 07/12).

/** Le dessin, avec des noms de filtres propres à ce ver (`p`). */
export function dessinVibration(p: string): string {
  const ondes = [0, 0.8, 1.6, 2.4]
    .map(
      (retard) =>
        `<ellipse rx="56" ry="37" fill="url(#${p}o)" style="--o:.85;animation:zOndeC 3.2s ease-out ${retard}s infinite both"/>`,
    )
    .join('');
  return (
    `<svg class="zz" aria-hidden="true" width="146" height="146" viewBox="-65 -65 130 130" style="position:absolute;left:58px;top:2px;z-index:2;overflow:visible;pointer-events:none">` +
    `<defs>` +
    `<filter id="${p}f" x="-40%" y="-40%" width="180%" height="180%"><feTurbulence type="fractalNoise" baseFrequency="0.16" numOctaves="3" seed="23"/><feDisplacementMap in="SourceGraphic" scale="4.5" xChannelSelector="R" yChannelSelector="G"/><feGaussianBlur stdDeviation="0.35"/></filter>` +
    `<radialGradient id="${p}g"><stop offset="0" stop-color="#3a220e" stop-opacity=".32"/><stop offset=".6" stop-color="#3a220e" stop-opacity=".12"/><stop offset="1" stop-color="#3a220e" stop-opacity="0"/></radialGradient>` +
    `<radialGradient id="${p}o"><stop offset=".68" stop-color="#e9d3a8" stop-opacity="0"/><stop offset=".8" stop-color="#e9d3a8" stop-opacity=".45"/><stop offset=".88" stop-color="#2a1808" stop-opacity=".45"/><stop offset="1" stop-color="#2a1808" stop-opacity="0"/></radialGradient>` +
    `</defs>` +
    `<ellipse rx="58" ry="38" fill="url(#${p}g)" style="--o0:.5;--o1:1;animation:zPulse 2.6s ease-in-out infinite"/>` +
    `<g style="animation:zTrem .9s linear infinite"><g filter="url(#${p}f)">${ondes}</g></g>` +
    `</svg>`
  );
}
