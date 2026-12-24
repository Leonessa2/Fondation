// D1750 (vue Surface vivante) : ce que partagent les programmes de la carte graphique de la vue Surface.
// Deux textures de bruit, fabriquées une fois par la carte graphique (rien à télécharger), servent à tout : l'eau, la forêt,
// les nuages et les dangers. Elles se répètent sans couture, et leurs versions réduites évitent tout scintillement de loin.

export const COTE_BRUIT = 512;

export const SOMMETS_PLEIN = `#version 300 es
in vec2 aCoin;
out vec2 vUv;
void main() {
  gl_Position = vec4(aCoin.x * 2.0 - 1.0, 1.0 - aCoin.y * 2.0, 0.0, 1.0);
  vUv = aCoin;
}`;

const HASARD = `
uvec2 melange(uvec2 v) {
  v = v * 1664525u + 1013904223u;
  v.x += v.y * 1664525u; v.y += v.x * 1664525u;
  v ^= v >> 16u;
  v.x += v.y * 1664525u; v.y += v.x * 1664525u;
  v ^= v >> 16u;
  return v;
}
vec2 hasard2(vec2 p) { return vec2(melange(uvec2(ivec2(floor(p)) + 65536))) / 4294967295.0; }
float hasard(vec2 p) { return hasard2(p).x; }
`;

/** Rouge : volutes douces ; vert : boursouflures de nuage ; bleu : crêtes et filaments ; alpha : détail fin. */
export const BRUIT = `#version 300 es
precision highp float;
precision highp int;
in vec2 vUv;
out vec4 sortie;
${HASARD}
float gradient(vec2 p, float periode, float graine) {
  vec2 i = floor(p), f = p - i;
  vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  float v[4];
  for (int k = 0; k < 4; k++) {
    vec2 c = vec2(k & 1, k >> 1);
    float a = hasard(mod(i + c, periode) + graine) * 6.2831853;
    v[k] = dot(vec2(cos(a), sin(a)), f - c);
  }
  return mix(mix(v[0], v[1], u.x), mix(v[2], v[3], u.x), u.y);
}
float cellules(vec2 p, float periode, float graine) {
  vec2 i = floor(p), f = p - i;
  float d = 2.0;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 c = vec2(x, y);
    vec2 h = hasard2(mod(i + c, periode) + graine);
    vec2 e = c + h - f;
    d = min(d, dot(e, e));
  }
  return sqrt(d);
}
float volutes(vec2 uv, float base, int octaves, float graine) {
  float s = 0.0, a = 0.5, t = 0.0;
  float f = base;
  for (int o = 0; o < octaves; o++) { s += a * gradient(uv * f, f, graine + float(o) * 37.0); t += a; a *= 0.5; f *= 2.0; }
  return s / t;
}
void main() {
  vec2 uv = vUv;
  float r = volutes(uv, 4.0, 6, 11.0) * 1.35 + 0.5;
  float g = 0.0, a = 0.55, f = 5.0;
  for (int o = 0; o < 4; o++) { g += a * (1.0 - cellules(uv * f, f, 200.0 + float(o) * 51.0)); a *= 0.5; f *= 2.0; }
  g = g / 1.03 * 1.45 - 0.32;
  float b = 0.0; a = 0.5; f = 4.0;
  for (int o = 0; o < 5; o++) { float n = 1.0 - abs(gradient(uv * f, f, 400.0 + float(o) * 23.0)) * 2.0; b += a * n * n; a *= 0.5; f *= 2.0; }
  b = clamp(b / 0.97 * 1.5 - 0.36, 0.0, 1.0);
  float d = volutes(uv, 16.0, 4, 700.0) * 1.4 + 0.5;
  sortie = clamp(vec4(r, g, b, d), 0.0, 1.0);
}`;

/** Rouge et vert : la pente de la houle ; bleu : sa hauteur ; alpha : les reflets du fond (caustiques). */
export const VAGUES = `#version 300 es
precision highp float;
precision highp int;
in vec2 vUv;
out vec4 sortie;
${HASARD}
float bords(vec2 p, float periode, float graine) {
  vec2 i = floor(p), f = p - i;
  float d1 = 9.0, d2 = 9.0;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 c = vec2(x, y);
    vec2 e = c + hasard2(mod(i + c, periode) + graine) - f;
    float d = length(e);
    if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) d2 = d;
  }
  return d2 - d1;
}
void main() {
  float h = 0.0;
  vec2 pente = vec2(0.0);
  for (int k = 0; k < 56; k++) {
    vec2 u = hasard2(vec2(float(k), 7.0)), w = hasard2(vec2(float(k), 19.0));
    float rang = 3.0 + 25.0 * pow(float(k) / 55.0, 1.35);
    // Un vent dominant, avec assez d'écart pour que la mer ne fasse pas de rayures.
    float angle = 0.55 + (u.x - 0.5) * 2.7;
    vec2 onde = floor(vec2(cos(angle), sin(angle)) * rang + 0.5);
    float force = 1.0 / (rang * 0.62 + 2.0);
    float ph = 6.2831853 * (dot(onde, vUv) + w.x);
    h += sin(ph) * force;
    pente += cos(ph) * force * onde;
  }
  float c = pow(clamp(1.0 - bords(vUv * 7.0, 7.0, 90.0) * 1.35, 0.0, 1.0), 5.0) * 0.7
          + pow(clamp(1.0 - bords(vUv * 13.0, 13.0, 190.0) * 1.35, 0.0, 1.0), 5.0) * 0.4;
  sortie = vec4(clamp(pente * 0.078 + 0.5, 0.0, 1.0), clamp(h * 0.30 + 0.5, 0.0, 1.0), clamp(c, 0.0, 1.0));
}`;

export const HASARD_GLSL = HASARD;
