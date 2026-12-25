// D1755 : l'ombre d'une éclipse sur la vue Surface, partagée par le décor et les dangers, et les lumières des villes.

/** À mettre dans un programme : où est l'ombre, et la couleur des choses dedans. */
export const OMBRE_GLSL = `
/** x : la longitude du milieu de l'ombre (0 à 1) ; y : la part de la planète qu'elle couvre ; z : son arrivée en fondu. */
uniform vec3 uOmbre;
/** La hauteur au-dessus de l'ombre : positive en plein jour, négative dedans. Son bord est courbe, comme celui d'un astre. */
float hauteur(vec2 mu) { return 1.15 - 2.30 * uOmbre.y - 0.66 * cos(6.2831853 * (mu.x - uOmbre.x)) - 0.13 * cos(6.2831853 * (mu.y - 0.5)); }
float nuitA(float h) { return (1.0 - smoothstep(-0.34, 0.30, h)) * uOmbre.z; }
/** La pénombre : un liseré d'or pâle, la couronne de l'astre caché. */
float couronne(float h) { float x = (h - 0.24) / 0.15; return exp(-x * x) * uOmbre.z; }
/** Dans l'ombre : une lumière d'acier, presque sans couleur, mais le relief se lit toujours. */
vec3 dansLOmbre(vec3 c) {
  float l = dot(c, vec3(0.299, 0.587, 0.114));
  // La neige et les glaciers restent pâles : au-dessus d'une certaine clarté, le bleu cède.
  vec3 teinte = mix(vec3(0.33, 0.41, 0.64), vec3(0.38, 0.43, 0.55), smoothstep(0.35, 0.85, l));
  return mix(vec3(l), c, 0.38) * teinte * (1.0 - 0.22 * smoothstep(0.55, 1.0, l));
}
`;

/** Une instance par lieu habité : un carré autour de lui. */
export const SOMMETS_LUMIERES = `#version 300 es
precision highp float;
const int LIEUX = 96;
in vec2 aCoin;
uniform vec4 uLieux[LIEUX];
uniform vec2 uToile;
uniform vec3 uVue;
uniform float uFin;
${OMBRE_GLSL}
out vec2 vP;
out vec2 vMu;
flat out vec3 vLieu;
void main() {
  vec4 l = uLieux[gl_InstanceID];
  // De haut, un lieu garde une taille lisible autour de son symbole.
  float sorte = floor(l.w), R = max(l.z, (sorte < 0.5 ? 17.0 + l.z * 0.18 : 11.0) * uFin / uVue.z);
  vec2 e = (aCoin * 2.0 - 1.0) * R * 1.7;
  vec2 px = l.xy + e * uVue.z;
  gl_Position = vec4(px.x / uToile.x * 2.0 - 1.0, 1.0 - px.y / uToile.y * 2.0, 0.0, 1.0);
  vec2 monde = uVue.xy + l.xy / uVue.z;
  vP = e;
  vMu = (monde + e) / vec2(4800.0, 3000.0);
  vLieu = vec3(R, l.w, nuitA(hauteur(monde / vec2(4800.0, 3000.0)) - 0.10));
}`;

export const LUMIERES = (hasard: string) => `#version 300 es
precision highp float;
precision highp int;
in vec2 vP;
in vec2 vMu;
flat in vec3 vLieu;
out vec4 sortie;
uniform sampler2D uMatiere;
uniform sampler2D uBruit;
uniform vec3 uVue;
${hasard}
void main() {
  float R = vLieu.x, sorte = floor(vLieu.y), g = fract(vLieu.y), n = vLieu.z;
  if (n <= 0.004) discard;
  float r = length(vP) / R;
  if (r > 1.7) discard;
  float angle = g * 6.2831853;
  mat2 tour = mat2(cos(angle), sin(angle), -sin(angle), cos(angle));
  vec2 q = tour * vP;
  float ville = sorte < 0.5 ? 1.0 : 0.0;
  // Le bord est irrégulier, et la ville se partage en quartiers denses et en vides (parcs, toits éteints).
  float forme = 1.0 - r + (textureLod(uBruit, vP / (R * 5.0) + g, 3.0).r - 0.5) * mix(0.7, 1.7, ville);
  float dense = smoothstep(0.0, 0.95, forme);
  float quartier = smoothstep(0.34, 0.66, textureLod(uBruit, vP / (R * 1.9) + g * 3.0, 2.5).r + (dense - 0.5) * 0.22);
  // De haut, on ne voit plus que la clarté d'ensemble : elle compte davantage.
  float haut = 1.0 - smoothstep(26.0, 80.0, R * uVue.z);
  // Une fenêtre par case ; de loin, les cases grossissent pour ne jamais scintiller.
  float pas = max(mix(1.2, 1.35, ville), 2.4 / uVue.z);
  vec2 c = q / pas, i = floor(c), f = c - i - 0.5;
  vec2 h = hasard2(i + floor(g * 4000.0)), k = hasard2(i + 517.0);
  float grain = smoothstep(0.44, 0.06, length(f - (h - 0.5) * 0.30)) * step(1.0 - dense * mix(0.70, 0.12 + 0.62 * quartier, ville), k.x);
  // Chaque quartier s'allume à son heure.
  float allume = smoothstep(h.y * 0.62, h.y * 0.62 + 0.30, n);
  // Les rues : des avenues qui partent du centre, coupées par des boulevards en anneau. Elles s'effacent de haut.
  float rues = 0.0;
  float loin = R * uVue.z;
  if (ville > 0.5 && loin > 26.0) {
    float tors = (textureLod(uBruit, vP / (R * 3.2) + g * 7.0, 3.0).a - 0.5);
    float an = (atan(q.y, q.x) + tors * 0.42) / 6.2831853, rr = r + tors * 0.09;
    float nb = 7.0 + floor(g * 4.0);
    float da = abs(fract(an * nb) - 0.5) / nb * 6.2831853 * r * loin;
    float db = abs(fract(rr * 4.2) - 0.5) / 4.2 * loin;
    float bouts = smoothstep(0.02, 0.30, forme);
    rues = max(smoothstep(1.7, 0.2, da) * bouts * smoothstep(0.03, 0.10, r), smoothstep(1.5, 0.2, db) * 0.7 * smoothstep(0.18, 0.5, forme)) * smoothstep(26.0, 70.0, loin);
  }
  vec3 chaud = mix(vec3(1.0, 0.55, 0.20), vec3(1.0, 0.88, 0.66), k.y);
  vec3 froid = mix(vec3(0.62, 0.86, 1.0), vec3(1.0, 0.92, 0.78), step(0.55, k.y));
  float terre = 1.0 - smoothstep(0.3, 0.7, textureLod(uMatiere, vMu, 0.0).r);
  vec3 l = (mix(froid, chaud, ville) * grain * (0.45 + 0.85 * h.x) * mix(1.0 - 0.45 * haut, 1.0 + 0.5 * haut, ville) * allume + vec3(1.0, 0.66, 0.30) * rues * 0.62 * smoothstep(0.1, 0.5, n)) * terre;
  // La lueur sur les toits et le sol alentour, plus forte au cœur.
  l += mix(vec3(0.55, 0.72, 0.95) * (0.34 - 0.14 * haut) * exp(-r * r * 3.4), vec3(1.0, 0.54, 0.20) * (0.26 * exp(-r * r * 2.6) + 0.30 * exp(-r * r * 14.0)) * (0.7 + 0.5 * quartier) * (1.0 + 1.1 * haut), ville) * n;
  sortie = vec4(l * smoothstep(1.7, 1.2, r), 0.0);
}`;
