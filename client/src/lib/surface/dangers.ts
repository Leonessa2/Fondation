// D1750 (vue Surface vivante) : les dangers de la carte, un programme par sorte, dessinés avec le terrain qu'ils recouvrent.
// Vus d'en haut, comme la carte : la lumière vient du nord-ouest, les ombres tombent au sud-est, le vent souffle vers l'est.
// Un danger ne se déplace pas (règle du jeu) : il bout, tourne, brûle ou tremble sur place. `p` va de -1,6 à 1,6 (1 = le rayon).

import { HASARD_GLSL } from './commun';
import { OMBRE_GLSL } from './eclipse-gl';

const TETE = `#version 300 es
precision highp float;
precision highp int;
in vec2 vUv;
out vec4 sortie;
uniform sampler2D uTerrain;
uniform sampler2D uMatiere;
uniform sampler2D uBruit;
uniform sampler2D uVagues;
uniform vec4 uCarre;
uniform vec3 uCentre;
uniform vec2 uPixel;
uniform vec3 uVue;
uniform float uTemps;
uniform float uGraine;
uniform int uMer;
uniform float uMarge;
uniform vec4 uLueur;
${OMBRE_GLSL}
const vec2 VENT = vec2(0.90, 0.43);
const vec2 JOUR = vec2(-0.60, -0.80);
float R = 1.0;
vec2 ecran = vec2(0.0);
${HASARD_GLSL}
vec3 alea(float n) { return vec3(hasard2(vec2(n, floor(uGraine * 9973.0))), hasard(vec2(n + 71.0, floor(uGraine * 9973.0)))); }
float niveau(float s) { return max(0.0, log2(512.0 * s / R)); }
vec4 B(vec2 p, float s, vec2 o) { return textureLod(uBruit, p * s + o, niveau(s)); }
/** Le même bruit, adouci : sans ses grains les plus fins (flammes, fumées). */
vec4 D(vec2 p, float s, vec2 o, float flou) { return textureLod(uBruit, p * s + o, niveau(s) + flou); }
vec4 V(vec2 p, float s, vec2 o) { return textureLod(uVagues, p * s + o, niveau(s)); }
vec3 sol(vec2 d) { vec2 uv = (ecran + d * R) * uPixel; return textureLod(uTerrain, vec2(uv.x, 1.0 - uv.y), 0.0).rgb; }
float liquide(vec2 p) { return textureLod(uMatiere, (uVue.xy + (uCentre.xy + p * R) / uVue.z) / vec2(4800.0, 3000.0), 0.0).r; }
void sur(inout vec4 c, vec3 rgb, float a) { a = clamp(a, 0.0, 1.0); c = vec4(rgb * a, a) + c * (1.0 - a); }
float carre(float x) { return x * x; }
mat2 tour(float a) { float s = sin(a), k = cos(a); return mat2(k, s, -s, k); }
/** La couleur d'une flamme, du rouge sombre au blanc. */
vec3 feu(float x) {
  x = clamp(x, 0.0, 1.0);
  return vec3(smoothstep(0.0, 0.42, x), smoothstep(0.22, 0.86, x) * 0.92, smoothstep(0.66, 1.10, x) * 0.85) * (0.55 + 0.75 * x);
}
/** Un panache couché par le vent : des volutes étirées dans son sens, qui avancent. */
float panache(vec2 p, vec2 dir, float t, float g) {
  vec2 q = vec2(dot(p, dir) * 0.80 - t * 0.060, dot(p, vec2(-dir.y, dir.x)));
  vec2 w = (D(q, 0.30, vec2(g, g * 3.0), 0.5).ra - 0.5) * 0.34;
  return D(q + w, 0.40, vec2(g * 2.0, g), 0.6).g * 0.60 + D(q - w * 0.7, 0.95, vec2(g, g * 5.0) - vec2(t * 0.006, 0.0), 0.6).g * 0.40;
}
/** La matière d'un nuage : boursouflures qui se défont et se refont. */
float nues(vec2 p, float t, float g) {
  vec2 w = (B(p, 0.19, vec2(g, g * 5.3) + vec2(0.004, -0.003) * t).ra - 0.5) * 0.42;
  return B(p + w, 0.36, vec2(g * 3.1, g) + vec2(0.0075, 0.0035) * t).g * 0.62 + B(p - w * 0.6, 0.85, vec2(g, g * 7.7) - vec2(0.006, -0.011) * t).g * 0.38;
}
`;

const PIED = `
void main() {
  ecran = uCarre.xy + vUv * uCarre.zw;
  R = uCentre.z;
  vec2 p = (ecran - uCentre.xy) / R;
  float r = length(p);
  if (r > uMarge) discard;
  vec4 c = effet(p, r, uTemps + uGraine * 91.0, uGraine);
  // Pendant une éclipse : la fumée et les nuages s'assombrissent ; ce qui brûle, luit ou foudroie garde son éclat.
  float nuit = nuitA(hauteur((uVue.xy + ecran / uVue.z) / vec2(4800.0, 3000.0)));
  if (nuit > 0.0) {
    float haut = max(c.r, max(c.g, c.b));
    float eclat = clamp(max(max((c.r - c.b * 1.25) * 2.2 - 0.25, (c.g - max(c.r, c.b)) * 3.0), (haut - c.a) * 3.0), 0.0, 1.0) * smoothstep(0.12, 0.45, haut);
    c.rgb = mix(c.rgb, mix(dansLOmbre(c.rgb), c.rgb, eclat), nuit);
    // Le feu éclaire le terrain qui l'entoure, en tremblant un peu.
    if (uLueur.a > 0.0) {
      float tremble = 0.86 + 0.14 * sin(uTemps * 5.3 + uGraine * 40.0) * sin(uTemps * 3.1 + uGraine * 9.0);
      c.rgb += sol(p) * uLueur.rgb * (exp(-r * r * uLueur.a) * tremble * nuit * (1.0 - c.a));
    }
  }
  sortie = c * smoothstep(uMarge - 0.01, uMarge - 0.30, r);
}`;

const programme = (corps: string) => TETE + corps + PIED;

/** Un éclair : une lueur dans le nuage, et sa branche, visible un instant. Au plus un par seconde et demie. */
const ECLAIR = `
vec4 eclair(vec2 p, float t, float periode, float decale) {
  float n = floor(t / periode + decale), f = fract(t / periode + decale) * periode;
  vec3 h = alea(n + decale * 131.0);
  if (h.z > 0.78) return vec4(0.0);
  vec2 lieu = (h.xy - 0.5) * vec2(1.0, 0.8);
  float i = exp(-f * 10.0) + 0.75 * exp(-max(f - 0.17, 0.0) * 9.0) * step(0.17, f);
  vec2 e = p - lieu;
  float lueur = exp(-dot(e, e) * 5.5) * i;
  vec2 q = tour(h.z * 8.0 + 0.6) * e;
  float long_ = 0.45 + h.x * 0.35;
  float x = q.x / long_;
  float ecart = ((B(vec2(q.x, n * 0.7), 0.42, vec2(h.x, h.y)).r - 0.5) * 0.60 + (B(vec2(q.x, n * 0.3), 0.62, h.yx).a - 0.5) * 0.13) * smoothstep(0.0, 0.25, x);
  float d = abs(q.y - ecart) * R;
  float trait = (exp(-d * 1.15) + 0.30 * exp(-d * 0.22)) * step(0.0, x) * smoothstep(1.0, 0.55, x) * smoothstep(0.34, 0.05, f);
  return vec4(vec3(0.62, 0.74, 1.0) * lueur, trait);
}
`;

const TEMPETE = ECLAIR + `
float masse(vec2 p, float t, float g) {
  float b = B(p, 0.20, vec2(g, g * 3.7) + vec2(0.003, 0.002) * t).r;
  return (1.10 - length(p * vec2(1.0, 1.08)) - (b - 0.5) * 1.0) * 1.15 + (nues(p, t, g) - 0.5) * 1.05;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  sur(c, vec3(0.01, 0.02, 0.05), smoothstep(-0.15, 0.55, masse(p - vec2(0.17, 0.23), t, g)) * 0.62);
  // La pluie tombe sous la cellule et déborde au sud-est.
  float d = masse(p, t, g);
  float a = smoothstep(-0.04, 0.34, d);
  vec4 e1 = eclair(p, t, 1.9, 0.0), e2 = eclair(p, t, 3.1, 0.43);
  float n = nues(p, t, g);
  if (a > 0.0) {
    // Deux reliefs : la masse du nuage, puis ses boursouflures.
    float dl = masse(p + JOUR * 0.055, t, g);
    float gros = B(p, 0.30, vec2(g * 2.0, g) + 0.004 * t).r - B(p + JOUR * 0.22, 0.30, vec2(g * 2.0, g) + 0.004 * t).r;
    float jour = clamp(0.40 + (d - dl) * 1.7 + gros * 1.1, 0.0, 1.0);
    float enclume = smoothstep(0.55, 0.05, length(p + vec2(0.16, 0.20)));
    vec3 nu = mix(vec3(0.085, 0.105, 0.150), vec3(0.60, 0.66, 0.76), jour * jour * 0.75 + jour * 0.25);
    nu = mix(nu, vec3(0.80, 0.84, 0.90) * (0.45 + 0.65 * jour), enclume * 0.42);
    sur(c, nu, a * 0.97);
  }
  c.rgb += (e1.rgb + e2.rgb) * (0.25 + 1.1 * n) * a * 1.25 + vec3(0.88, 0.94, 1.0) * (e1.a + e2.a) * a * 1.2;
  return c;
}`;

const CYCLONE = `
float bras(vec2 p, float t, float g) {
  float r = max(length(p), 0.015);
  vec2 q = tour(-2.4 * log(r) + t * 0.16) * p;
  float deux = (q.x * q.x - q.y * q.y) / (r * r);
  vec2 q2 = tour(-1.5 * log(r) + t * 0.21) * p;
  vec2 q3 = tour(t * 0.12) * p;
  float n = B(q, 0.40, vec2(g, g * 4.1)).g * 0.40 + B(q2, 0.95, vec2(g * 2.0, g)).g * 0.34 + B(q3, 0.75, vec2(g, g * 6.0)).r * 0.26;
  float bande = 0.5 + 0.5 * deux;
  float corps = (1.12 - r) * 1.05 + (bande - 0.45) * 0.62 * smoothstep(0.18, 0.62, r) + (n - 0.5) * 1.35;
  float oeil = smoothstep(0.070, 0.150, r + (n - 0.5) * 0.04);
  return corps * oeil - (1.0 - oeil) * 0.35 - smoothstep(0.95, 1.45, r) * 0.95;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  sur(c, vec3(0.01, 0.02, 0.05), smoothstep(-0.05, 0.55, bras(p - vec2(0.12, 0.16), t, g)) * 0.55);
  float d = bras(p, t, g);
  float a = smoothstep(-0.02, 0.52, d);
  float dl = bras(p + JOUR * 0.045, t, g);
  float jour = clamp(0.56 + (d - dl) * 1.25, 0.0, 1.0);
  vec3 nu = mix(vec3(0.30, 0.35, 0.44), vec3(0.93, 0.955, 0.98), jour);
  float mur = smoothstep(0.34, 0.15, r);
  nu *= mix(1.0, 0.80 + 0.40 * dot(p / max(r, 1e-3), -JOUR), mur);
  nu *= 0.86 + 0.14 * smoothstep(0.0, 0.7, d);
  sur(c, nu, a * 0.97);
  sur(c, vec3(0.02, 0.03, 0.06), smoothstep(0.135, 0.05, r) * 0.60);
  return c;
}`;

const NUAGE_MAGNETIQUE = ECLAIR + `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  vec2 w = (B(p, 0.24, vec2(g, g * 2.3) + vec2(0.006, 0.004) * t).ra - 0.5);
  float bord = 1.0 - smoothstep(0.40, 1.22, r + w.x * 0.55);
  float n = nues(p, t * 1.4, g), nl = nues(p + JOUR * 0.06, t * 1.4, g);
  sur(c, vec3(0.012, 0.010, 0.050), bord * 0.50);
  float a = smoothstep(0.34, 0.88, n * 0.75 + bord * 0.45);
  sur(c, mix(vec3(0.10, 0.075, 0.22), vec3(0.46, 0.41, 0.70), clamp(0.40 + (n - nl) * 2.2, 0.0, 1.0)), a * bord * 0.78);
  // Les lignes du champ, d'un pôle à l'autre ; des charges y courent.
  vec2 q = tour(g * 6.283) * (p + w * 0.13);
  float rq = max(length(q), 0.02);
  float s2 = max(q.x * q.x / (rq * rq), 1e-3);
  float k = log(rq / s2) * 1.55;
  float i = floor(k + 0.5);
  float d = abs(k - i) * rq * R / (1.55 * (0.35 + 2.0 * abs(q.y) / rq));
  float champ = (exp(-d * 1.05) + 0.42 * exp(-d * 0.20)) * smoothstep(1.7, -0.4, k) * smoothstep(0.02, 0.16, s2);
  float lat = atan(q.y, abs(q.x));
  float court = pow(0.5 + 0.5 * sin(lat * 5.0 - t * (1.1 + 0.35 * hasard(vec2(i, 3.0))) * sign(q.x) + i * 2.1), 7.0);
  vec3 teinte = mix(vec3(0.34, 0.55, 1.0), vec3(0.82, 0.42, 1.0), smoothstep(-0.8, 0.8, q.y + w.y));
  c.rgb += teinte * champ * bord * (0.26 + 1.35 * court) * (0.65 + 0.7 * n);
  // Les deux pôles crépitent.
  for (int s = -1; s <= 1; s += 2) {
    vec2 e = q - vec2(0.0, float(s) * 0.10);
    float re = length(e);
    c.rgb += teinte * exp(-re * 9.0) * (0.34 + 0.10 * sin(t * 7.0 + float(s))) + vec3(0.9, 0.95, 1.0) * exp(-re * 30.0) * 0.5;
  }
  vec4 e = eclair(p, t, 2.3, 0.2);
  c.rgb += vec3(0.80, 0.72, 1.0) * e.a * bord * 1.1 + vec3(0.42, 0.30, 0.85) * e.b * bord * 0.45;
  return c;
}`;

const BROUILLARD = `
float banc(vec2 p, float f, float t, float g) {
  vec2 o = vec2(g + f * 0.31, g * 2.0 + f * 0.17) + VENT * t * (0.0035 + f * 0.0030);
  vec2 w = (D(p, 0.24, vec2(g * 3.0, g) + 0.005 * t, 2.0).ra - 0.5) * 0.30;
  return D(p * vec2(0.80, 1.20) + w, 0.24 + f * 0.10, o, 2.0).r * 0.72 + D(p + w, 0.62 + f * 0.12, o * 1.7, 1.6).g * 0.28;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float bord = 1.0 - smoothstep(0.42, 1.46, r + (B(p, 0.20, vec2(g, g * 2.9) + vec2(0.003, 0.0015) * t).r - 0.5) * 0.85);
  // Des bancs couchés les uns sur les autres, qui glissent à des vitesses différentes : le sol affleure entre eux.
  sur(c, vec3(0.42, 0.47, 0.53), bord * 0.30);
  for (int k = 0; k < 4; k++) {
    float f = float(k);
    float n = banc(p, f, t, g), nl = banc(p + JOUR * 0.12, f, t, g);
    float a = smoothstep(0.38, 0.70, n + (bord - 0.60) * 0.40) * smoothstep(0.0, 0.45, bord);
    sur(c, mix(vec3(0.46, 0.51, 0.57), vec3(0.93, 0.95, 0.965), clamp(0.55 + (n - nl) * 2.6 + f * 0.05, 0.0, 1.0)), a * (0.56 - f * 0.05));
  }
  return c;
}`;

const FUMEES = `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float bord = 1.0 - smoothstep(0.55, 1.30, r + (B(p, 0.24, vec2(g, g * 2.0)).r - 0.5) * 0.6);
  // Le voile : le sol jaunit et se ternit.
  vec3 s = sol(vec2(0.0));
  float gris = dot(s, vec3(0.3, 0.59, 0.11));
  sur(c, mix(s, vec3(gris) * vec3(1.06, 0.95, 0.60), 0.82) * 0.80 + vec3(0.050, 0.042, 0.018), bord * 0.88);
  // Six cheminées : chaque panache part serré, s'ouvre et retombe sous le vent.
  vec2 dir = normalize(VENT);
  for (int k = 0; k < 6; k++) {
    vec3 h = alea(float(k) + 3.0);
    vec2 s0 = vec2(-0.55 + h.x * 0.85, -0.72 + (float(k) + h.y) * 0.24);
    vec2 e = p - s0;
    float le = dot(e, dir), tr = dot(e, vec2(-dir.y, dir.x));
    if (le < -0.08 || le > 1.45) continue;
    float file = le - t * (0.070 + h.z * 0.025);
    tr += (B(vec2(file, h.y), 0.35, h.xy).r - 0.5) * 0.30 * smoothstep(0.02, 0.7, le);
    float large = 0.060 + max(le, 0.0) * 0.25;
    vec2 q = vec2(file * 0.85, tr);
    float n = D(q, 0.62, h.yx, 0.6).g * 0.62 + D(q, 1.45, h.xy, 0.6).g * 0.38;
    float nl = D(q + JOUR * 0.055, 0.62, h.yx, 0.6).g * 0.62 + D(q + JOUR * 0.055, 1.45, h.xy, 0.6).g * 0.38;
    float corps = 1.30 - abs(tr) / large + (n - 0.5) * 2.1;
    float a = smoothstep(0.05, 0.85, corps) * smoothstep(-0.05, 0.02, le) * smoothstep(1.35, 0.25, le);
    float jour = clamp(0.46 + (n - nl) * 3.0 - tr / large * 0.26, 0.0, 1.0);
    vec3 suie = mix(vec3(0.075, 0.060, 0.040), vec3(0.80, 0.70, 0.47), jour);
    sur(c, vec3(0.02, 0.018, 0.010), a * 0.30);
    sur(c, mix(suie, vec3(0.58, 0.52, 0.31) * (0.45 + 0.95 * jour), smoothstep(0.1, 1.0, le) * 0.6), a * 0.94);
    c.rgb += vec3(1.0, 0.46, 0.12) * (exp(-dot(e, e) * 1400.0) * 0.9 + exp(-dot(e, e) * 160.0) * 0.22) * (0.8 + 0.2 * sin(t * 6.0 + h.x * 30.0));
  }
  return c;
}`;

const INCENDIE = `
float front(vec2 p, float g) {
  return length(p) - 0.66 + (B(p, 0.30, vec2(g, g * 3.0)).r - 0.5) * 0.95 + (D(p, 0.70, vec2(g * 2.0, g), 1.0).a - 0.5) * 0.22;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float terre = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  float d = front(p, g);
  vec2 dir = normalize(VENT);
  vec2 w = VENT * t;
  // Ce qui a déjà brûlé : charbon et cendre, avec des braises qui couvent.
  float brule = smoothstep(0.08, -0.12, d) * terre;
  float fin = B(p, 1.7, vec2(g, 0.3)).a;
  sur(c, mix(vec3(0.030, 0.026, 0.024), vec3(0.23, 0.215, 0.20), smoothstep(0.52, 0.90, fin) * 0.8), brule * 0.86);
  float couve = pow(B(p, 1.05, vec2(g, g * 6.0)).b, 4.0) * (0.55 + 0.45 * sin(t * 1.3 + fin * 30.0));
  c.rgb += feu(0.28 + couve * 0.6) * couve * brule * smoothstep(-0.62, -0.04, d) * 1.5;
  // Le front : une bande de flammes, plus large du côté où le vent la pousse, et des foyers détachés devant elle.
  float vent = 0.70 + 0.42 * dot(p / max(r, 1e-3), dir);
  float l1 = D(p, 0.80, vec2(g, g) - w * 0.100 + vec2(0.0, t * 0.045), 1.2).g;
  float l2 = D(p, 1.70, vec2(g * 5.0, g) - w * 0.19 - vec2(0.0, t * 0.03), 1.0).g;
  float langue = l1 * 0.60 + l2 * 0.48;
  float bande = exp(-carre((d + 0.02) / (0.085 + 0.075 * vent)));
  float foyer = smoothstep(0.66, 0.86, D(p, 0.70, vec2(g * 7.0, g), 1.5).g) * smoothstep(0.42, 0.10, abs(d - 0.18));
  bande *= 0.45 + 0.75 * smoothstep(0.32, 0.62, D(p, 0.55, vec2(g * 3.0, g) + vec2(0.006, -0.004) * t, 1.0).r);
  bande = max(bande, foyer * 0.85);
  float f = smoothstep(0.30, 1.02, bande * (0.22 + langue * 1.20) * (0.62 + 0.55 * vent) + bande * 0.14) * terre;
  float palpite = 0.88 + 0.12 * sin(t * 9.0 + l2 * 14.0);
  // La fumée d'abord sous les flammes : elle part avec le vent et porte son ombre.
  float source = 0.0;
  for (int k = 0; k < 6; k++) {
    float x = 0.08 + float(k) * 0.32;
    vec2 a = p - dir * x;
    // La fumée part de ce qui brûle : rien ne monte de l'eau.
    source += exp(-carre((front(a, g) - 0.03) / (0.18 + x * 0.24))) * (1.0 - x * 0.44) * (0.35 + 0.65 * smoothstep(-0.45, 0.35, dot(a, dir))) * (1.0 - smoothstep(0.35, 0.75, liquide(a)));
  }
  source *= 0.74;
  float n = panache(p, dir, t, g), nl = panache(p + JOUR * 0.075, dir, t, g);
  float fume = (1.0 - exp(-max(0.0, source * (n * 2.6 - 0.35) - 0.16) * 2.0)) * smoothstep(2.65, 0.9, r);
  float jour = clamp(0.46 + (n - nl) * 2.9, 0.0, 1.0);
  vec3 gris = mix(vec3(0.10, 0.09, 0.085), vec3(0.72, 0.68, 0.64), jour) * (0.75 + 0.35 * smoothstep(0.6, 2.0, r));
  gris += vec3(0.85, 0.27, 0.05) * exp(-abs(d) * 7.0) * (0.22 + 0.25 * n) * terre;
  sur(c, vec3(0.0), (1.0 - exp(-max(0.0, source - 0.35))) * 0.22);
  sur(c, gris, fume * 0.88);
  vec3 flamme = feu(f * 0.90 * palpite);
  // Un peu de fumée passe devant les flammes.
  float voile = 1.0 - fume * smoothstep(0.45, 0.80, n) * 0.65;
  sur(c, flamme, smoothstep(0.02, 0.24, f) * voile);
  c.rgb += flamme * f * 0.40 * voile;
  c.rgb += vec3(1.0, 0.36, 0.06) * exp(-abs(d) * 5.5) * terre * (0.20 + 0.05 * sin(t * 5.0 + g * 40.0));
  // Des flammèches s'envolent.
  vec2 cellule = (p * R - w * 34.0) / 13.0;
  vec3 h = vec3(hasard2(cellule), hasard(cellule + 91.0));
  float grain = smoothstep(1.5, 0.3, length((fract(cellule) - 0.2 - h.xy * 0.6) * 13.0)) * step(0.72, h.z) * smoothstep(0.35, 1.0, source);
  c.rgb += vec3(1.0, 0.62, 0.20) * grain * (0.5 + 0.5 * sin(t * 11.0 + h.x * 40.0));
  return c;
}`;

const CRATERE = `
/** Un cratère : lèvre éclairée au sud-est à l'intérieur, au nord-ouest à l'extérieur ; fond noirci. */
void cratere(inout vec4 c, vec2 e, float rayon, float g, float noir) {
  float r = length(e) / rayon;
  if (r > 3.2) return;
  float irr = (B(e, 0.9, vec2(g, g * 3.0)).a - 0.5) * 0.55;
  float rr = r + irr * 0.6;
  float suie = smoothstep(2.9, 0.5, r + irr * 3.2);
  sur(c, vec3(0.035, 0.030, 0.027), suie * noir);
  vec2 dir = e / max(length(e), 1e-4);
  float face = dot(dir, -JOUR);
  float levre = exp(-carre((rr - 1.0) / 0.20));
  float dedans = smoothstep(1.0, 0.6, rr);
  sur(c, vec3(0.055, 0.045, 0.040) * (1.0 + 0.8 * face * smoothstep(0.2, 0.9, rr)), dedans * 0.92);
  float cote = rr < 1.0 ? face : -face;
  sur(c, cote > 0.0 ? vec3(0.62, 0.53, 0.43) : vec3(0.02), levre * abs(cote) * 0.75);
}
`;

const EXPLOSION = CRATERE + `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float terre = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  // Le sol labouré, noirci, criblé de cratères.
  float suie = smoothstep(1.10, 0.35, r + (B(p, 0.55, vec2(g, g * 2.0)).r - 0.5) * 1.1);
  sur(c, vec3(0.045, 0.038, 0.032), suie * (0.30 + 0.45 * B(p, 1.4, vec2(g)).a) * terre);
  for (int k = 0; k < 8; k++) {
    vec3 h = alea(float(k) + 11.0);
    float a = (float(k) + h.x) * 2.4;
    cratere(c, p - vec2(cos(a), sin(a)) * sqrt((float(k) + 0.4) / 8.0) * 0.82, 0.065 + h.z * h.z * 0.11, h.x, 0.55 * terre);
  }
  // Six foyers explosent à tour de rôle, jamais deux fois au même endroit.
  for (int k = 0; k < 6; k++) {
    float per = 4.6 + float(k) * 0.7;
    float tt = t / per + float(k) * 0.19;
    float n = floor(tt), age = fract(tt) * per;
    vec3 h = alea(n * 7.0 + float(k) + 31.0);
    float ang = h.x * 6.283;
    vec2 e = p - vec2(cos(ang), sin(ang)) * sqrt(h.y) * 0.72;
    float taille = 0.20 + h.z * 0.17;
    float d = length(e) / taille;
    if (d > 5.0) continue;
    float onde = exp(-carre((d - age * 3.6) * 4.2)) * smoothstep(1.0, 0.1, age);
    // La fumée monte, s'élargit et part au vent.
    float vie = clamp(age / 4.2, 0.0, 1.0);
    vec2 ef = e - VENT * age * 0.050;
    float rf = taille * (0.60 + 1.30 * sqrt(vie));
    float nf = D(ef - vec2(0.0, age * 0.01), 0.80, h.xy, 0.8).g * 0.66 + D(ef, 1.7, h.yx + age * 0.01, 0.8).g * 0.34;
    float nfl = D(ef + JOUR * 0.05 - vec2(0.0, age * 0.01), 0.80, h.xy, 0.8).g * 0.66 + D(ef + JOUR * 0.05, 1.7, h.yx + age * 0.01, 0.8).g * 0.34;
    float corps = 1.45 - length(ef) / rf + (nf - 0.5) * 1.7;
    float af = smoothstep(0.05, 0.70, corps) * smoothstep(0.02, 0.16, age) * pow(max(0.0, 1.0 - vie), 0.9);
    float jour = clamp(0.44 + (nf - nfl) * 3.0 + dot(ef / rf, JOUR) * 0.22, 0.0, 1.0);
    sur(c, vec3(0.0), smoothstep(0.1, 0.9, 1.25 - length(ef - vec2(0.08, 0.11)) / rf) * af * 0.45);
    vec3 fu = mix(vec3(0.070, 0.060, 0.055), vec3(0.62, 0.57, 0.52), jour) + vec3(1.0, 0.35, 0.06) * exp(-age * 1.6) * 0.45;
    sur(c, fu, af * 0.93);
    // La boule de feu.
    float rb = taille * (0.40 + 0.80 * (1.0 - exp(-age * 9.0)));
    float nb = D(e, 0.75, h.yx - age * 0.05, 2.1).g * 0.65 + D(e, 1.6, h.xy + age * 0.05, 1.8).g * 0.35;
    float boule = smoothstep(0.0, 0.70, 1.10 - length(e) / rb + (nb - 0.5) * 1.3) * smoothstep(0.0, 0.03, age);
    float tb = clamp(boule * (0.42 + 0.85 * exp(-age * 2.6)) + (nb - 0.5) * 0.45, 0.0, 1.0) * smoothstep(1.25, 0.35, age) * step(0.001, boule);
    sur(c, feu(tb), smoothstep(0.04, 0.34, tb));
    c.rgb += feu(tb) * tb * 0.40;
    c.rgb += vec3(1.0, 0.72, 0.38) * exp(-d * d * 0.50) * exp(-age * 9.0) * 1.1;
    sur(c, vec3(0.93, 0.89, 0.82), onde * 0.42);
  }
  return c;
}`;

const COULEE = `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  vec2 dir = vec2(cos(g * 6.283), sin(g * 6.283));
  vec2 q = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x)));
  // Une bouche en amont, et des langues qui s'ouvrent en aval.
  float m1 = B(p, 0.34, vec2(g, g * 2.0)).r - 0.5, m2 = B(p, 0.95, vec2(g * 4.0, g)).a - 0.5;
  float large = 0.22 + 0.55 * smoothstep(-0.8, 0.6, q.x);
  float lit = 1.0 - abs(q.y + m1 * 0.75) / large;
  float bout = smoothstep(1.12, 0.78, q.x + m1 * 0.9 + abs(q.y) * 0.25) * smoothstep(-0.95, -0.74, q.x);
  float forme = min(lit, bout * 1.2 - 0.2) + m2 * 0.40;
  float a = smoothstep(0.0, 0.09, forme);
  // Autour, le sol roussit et rougeoie.
  float pres_ = smoothstep(-0.42, 0.02, forme);
  sur(c, vec3(0.045, 0.030, 0.025), pres_ * 0.70);
  c.rgb += vec3(1.0, 0.30, 0.04) * pow(pres_, 4.0) * (1.0 - a) * 0.34 * (0.9 + 0.1 * sin(t * 1.9));
  // La croûte dérive, plus vite au milieu ; deux copies se relaient.
  float vit = smoothstep(0.0, 0.7, forme) * 0.34 + 0.05;
  float ph = t / 9.0 + m1;
  float p1 = fract(ph), p2 = fract(ph + 0.5);
  vec2 q1 = p - dir * vit * (p1 - 0.5) * 1.9, q2 = p - dir * vit * (p2 - 0.5) * 1.9;
  float me = abs(1.0 - 2.0 * p1);
  vec4 k1 = mix(B(q1, 0.55, vec2(g, 0.1)), B(q2, 0.55, vec2(g, 0.1)), me);
  vec4 k2 = mix(B(q1, 1.35, vec2(0.4, g)), B(q2, 1.35, vec2(0.4, g)), me);
  // Le relais des deux copies adoucit les fentes : on les reprend un peu plus tôt au milieu du passage.
  float fente = k1.b * 0.62 + k2.b * 0.46 + (0.5 - abs(me - 0.5)) * 0.14;
  float chaleur = smoothstep(1.0, -0.85, q.x) * 0.30 + smoothstep(0.05, 0.8, forme) * 0.16;
  float lave = smoothstep(0.76 - chaleur, 1.12 - chaleur * 0.8, fente);
  float pouls = 0.86 + 0.14 * sin(t * 0.9 + k1.r * 12.0);
  float jour = B(q1 + JOUR * 0.03, 1.35, vec2(0.4, g)).g - B(q1, 1.35, vec2(0.4, g)).g;
  vec3 croute = vec3(0.115, 0.090, 0.085) * (0.45 + 1.1 * k2.g - jour * 3.0);
  vec3 coul = mix(max(croute, vec3(0.02)), feu(0.32 + lave * 0.66 * pouls), smoothstep(0.02, 0.40, lave));
  sur(c, coul, a);
  c.rgb += vec3(1.0, 0.36, 0.06) * lave * a * 0.34 * pouls;
  // La bouche.
  vec2 eb = q - vec2(-0.72, -m1 * 0.3);
  c.rgb += feu(0.95) * exp(-dot(eb, eb) * 60.0) * (0.85 + 0.15 * sin(t * 2.3)) + vec3(1.0, 0.4, 0.08) * exp(-dot(eb, eb) * 9.0) * 0.30;
  float va = B(p, 0.5, vec2(g) - VENT * t * 0.022).g;
  sur(c, vec3(0.34, 0.29, 0.27), smoothstep(0.50, 0.95, va) * smoothstep(1.25, 0.4, r) * 0.36);
  return c;
}`;

const INONDATION = `
float niveauEau(vec2 p, float t, float g) {
  return 1.08 + 0.025 * sin(t * 0.35) - length(p) - (B(p, 0.28, vec2(g, g * 3.0)).r - 0.5) * 1.15 - (D(p, 0.7, vec2(g * 2.0, g), 1.8).a - 0.5) * 0.24;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float terre = 1.0 - smoothstep(0.30, 0.70, liquide(p));
  // Le relief du sol perce : l'eau monte d'abord dans les creux sombres.
  float lum = dot((sol(vec2(2.0, 2.0) / R) + sol(vec2(-2.0, 2.0) / R) + sol(vec2(2.0, -2.0) / R) + sol(vec2(-2.0, -2.0) / R)) * 0.25, vec3(0.3, 0.59, 0.11));
  float f = niveauEau(p, t, g) - smoothstep(0.42, 0.75, lum) * 0.20;
  vec4 v = textureLod(uVagues, p * 0.24 + vec2(g, 0.0) + vec2(0.010, 0.005) * t, niveau(0.24) + 0.8) * 0.60
         + textureLod(uVagues, p * 0.50 + vec2(0.3, g) + vec2(-0.008, 0.012) * t, niveau(0.50) + 0.8) * 0.40;
  vec2 n = (v.xy - 0.5) * 1.7;
  sur(c, sol(vec2(0.0)) * vec3(0.50, 0.47, 0.45), smoothstep(-0.22, 0.02, f) * terre * 0.85);
  float a = smoothstep(0.0, 0.045, f) * terre;
  float fond = smoothstep(0.0, 0.50, f);
  // L'eau porte la boue par longues traînées ; dessous, les cimes affleurent.
  vec2 cours = p - vec2(0.6, 0.35) * t * 0.022;
  float limon = B(cours * vec2(0.6, 1.3) + n * 0.02, 0.36, vec2(g)).r * 0.75 + D(cours + n * 0.02, 0.8, vec2(g, 0.6), 1.0).a * 0.25;
  vec3 dessous = sol(n * 0.030) * vec3(0.50, 0.64, 0.66);
  vec3 eau = mix(vec3(0.185, 0.300, 0.325), vec3(0.58, 0.485, 0.335), smoothstep(0.34, 0.70, limon));
  vec3 coul = mix(dessous, eau, 0.45 + 0.50 * fond);
  coul *= 1.0 + dot(n, JOUR) * 0.38;
  coul += vec3(0.80, 0.90, 0.95) * pow(max(0.0, dot(normalize(vec3(n * 1.6, 1.0)), normalize(vec3(-0.42, -0.56, 1.0)))), 60.0) * 0.40;
  sur(c, coul, a * 0.97);
  // L'écume avance et recule sur le bord ; des troncs flottent.
  float cr = fract(f * 5.0 + t * 0.16);
  float mousse = smoothstep(0.0, 0.12, cr) * exp(-cr * 4.0) * exp(-max(f, 0.0) * 7.0) * a;
  sur(c, vec3(0.88, 0.87, 0.80), mousse * smoothstep(0.30, 0.62, D(p, 0.8, vec2(g) + 0.006 * t, 1.5).a) * 0.70 + exp(-carre((f - 0.018) / 0.018)) * 0.42 * terre);
  vec2 ce = (cours + n * 0.012) * 6.0;
  vec3 h = vec3(hasard2(ce), hasard(ce + 50.0));
  vec2 ec = tour(h.x * 6.0 + sin(t * 0.3 + h.y * 9.0) * 0.4) * (fract(ce) - 0.25 - h.xy * 0.5);
  float ecr = max(abs(ec.y) / 0.035, abs(ec.x) / (0.10 + h.x * 0.10));
  sur(c, mix(vec3(0.12, 0.085, 0.05), vec3(0.36, 0.27, 0.17), smoothstep(0.02, -0.03, ec.y)), smoothstep(1.2, 0.8, ecr) * step(0.76, h.z) * a * fond * smoothstep(28.0, 60.0, R));
  return c;
}`;

const EBOULEMENT = `
/** Des blocs : chaque cellule porte une pierre taillée, éclairée du nord-ouest, avec son ombre. */
vec4 blocs(vec2 p, float n, float plein, float g, vec3 teinte) {
  vec2 q = p * n, i = floor(q);
  vec4 s = vec4(0.0);
  float flou = max(0.03, 1.1 * n / R);
  for (int passe = 0; passe < 2; passe++) for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 k = i + vec2(x, y);
    vec3 h = vec3(hasard2(k + floor(g * 300.0)), hasard(k + 77.0));
    if (h.z > plein) continue;
    float t = 0.11 + 0.52 * h.x * h.x * h.x;
    vec2 e = q - k - 0.5 - (h.xy - 0.5) * (1.0 - t);
    if (passe == 0) { sur(s, vec3(0.0), smoothstep(t * 1.15, t * 0.55, length(e - vec2(0.34, 0.45) * t)) * 0.60); continue; }
    mat2 m = tour(h.y * 6.283);
    e = m * e * vec2(1.0, 1.0 + h.z * 0.7);
    float d = -9.0;
    vec2 face = vec2(0.0);
    for (int j = 0; j < 6; j++) {
      float a = (float(j) + 0.75 * fract(h.y * (13.0 + float(j) * 7.0))) * 1.0472;
      vec2 dn = vec2(cos(a), sin(a));
      float v = dot(e, dn) - t * (0.62 + 0.38 * fract(h.x * (17.0 + float(j) * 5.0)));
      if (v > d) { d = v; face = dn; }
    }
    float pl = smoothstep(flou, -flou, d);
    if (pl <= 0.0) continue;
    float haut = smoothstep(-t * 0.16, -t * 0.42, d);
    float jour = 0.5 + 0.62 * dot(face * m, JOUR) * (1.0 - haut) + 0.12 * haut;
    sur(s, teinte * (0.35 + 1.05 * clamp(jour, 0.0, 1.0)) * (0.78 + 0.44 * fract(h.y * 9.0)), pl);
  }
  return s;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float terre = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  vec2 dir = normalize(vec2(cos(g * 6.283) * 0.8, 0.75));
  vec2 w = (D(p, 0.42, vec2(g * 2.0, g), 1.5).ra - 0.5) * 0.75 + (D(p, 1.1, vec2(g, g * 3.0), 1.0).ra - 0.5) * 0.26;
  vec2 q = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x))) + w;
  float m1 = B(p, 0.32, vec2(g, g * 2.0)).r - 0.5, m2 = B(p, 1.0, vec2(g * 3.0, g)).a - 0.5;
  // Un cône d'éboulis : une niche d'arrachement en haut, un pied large en bas.
  float large = 0.26 + 0.86 * smoothstep(-0.95, 0.70, q.x);
  float lateral = 1.0 - abs(q.y + m1 * 0.45) / large;
  float pied = smoothstep(1.28, 0.72, q.x - m1 * 0.8 + q.y * q.y * 0.42) * smoothstep(-1.05, -0.70, q.x);
  float f = min(lateral, pied * 1.4 - 0.4) + m2 * 0.75 + m1 * 0.35;
  float a = smoothstep(0.0, 0.34, f) * terre;
  sur(c, vec3(0.02), smoothstep(-0.16, 0.25, f) * terre * 0.40);
  // La pierre a la couleur du pays, plus claire et plus sèche.
  vec3 pays = vec3(0.60, 0.485, 0.365);
  float strie = B(vec2(q.x * 0.22, q.y * 1.25 + m1 * 0.25), 1.0, vec2(g)).a;
  float bosse = D(p, 0.9, vec2(g * 2.0, g), 0.8).a - D(p + JOUR * 0.04, 0.9, vec2(g * 2.0, g), 0.8).a;
  sur(c, pays * (0.50 + 0.52 * strie + bosse * 0.7 + (B(p, 2.4, vec2(g)).a - 0.5) * 0.50), a * 0.95);
  // Des pierres isolées roulent au-delà du bord.
  float dedans = smoothstep(-0.02, 0.22, f + (hasard(floor(p * 6.1)) - 0.62) * 0.35) * terre;
  float bas = smoothstep(-0.8, 0.8, q.x);
  vec4 b1 = blocs(p + m1 * 0.2, 13.0, 0.62, g, pays * 1.05);
  vec4 b2 = blocs(p + 0.31 + m2 * 0.1, 6.1, 0.18 + 0.55 * bas, g + 0.4, pays * vec3(1.16, 1.10, 1.06));
  vec4 b3 = blocs(p + 0.77, 2.9, 0.08 + 0.50 * bas, g + 0.9, pays * vec3(1.22, 1.17, 1.12));
  c = b1 * dedans + c * (1.0 - b1.a * dedans);
  c = b2 * dedans + c * (1.0 - b2.a * dedans);
  c = b3 * dedans + c * (1.0 - b3.a * dedans);
  // L'arrachement : une falaise fraîche, ombrée.
  float niche = smoothstep(0.10, -0.02, abs(length(vec2(q.x + 0.52, q.y * 0.9)) - 0.42 + m2 * 0.10)) * smoothstep(-0.45, -0.72, q.x) * terre;
  sur(c, vec3(0.055, 0.042, 0.034), niche * 0.80);
  // Toutes les six secondes, une nouvelle coulée dévale la pente dans sa poussière.
  float n = floor(t / 6.0), age = fract(t / 6.0) * 6.0;
  float tete = -0.85 + age * 0.72;
  float couloir = exp(-carre((q.y - (hasard(vec2(n, 5.0)) - 0.5) * 0.5) / 0.24));
  float passe = smoothstep(tete + 0.02, tete - 0.10, q.x) * smoothstep(tete - 1.0, tete - 0.25, q.x) * couloir * smoothstep(3.2, 1.8, age);
  if (passe > 0.01) {
    vec4 roule = blocs(p - dir * age * 0.60, 10.0, 0.85, g + 0.7, pays * 1.25);
    float ro = smoothstep(0.10, 0.45, passe) * a;
    c = roule * ro + c * (1.0 - roule.a * ro);
  }
  float po = panache(p, dir, t, g), pol = panache(p + JOUR * 0.06, dir, t, g);
  float reste = exp(-carre((q.x - min(tete, 0.80) + 0.16) / 0.42)) * couloir * smoothstep(0.0, 0.6, age) * smoothstep(5.9, 2.0, age);
  sur(c, mix(pays * 0.62, pays * 0.7 + 0.42, clamp(0.45 + (po - pol) * 2.6, 0.0, 1.0)), (1.0 - exp(-max(0.0, reste * (po * 2.4 - 0.2)) * 1.8)) * 0.90);
  return c;
}`;

const SEISME = `
/** Des plaques brisées : la distance à la cassure la plus proche, et une seconde maille plus fine. */
float cassures(vec2 p, float g, float n) {
  vec2 q = p * n + (B(p, 0.40, vec2(g, g * 2.0)).ra - 0.5) * 0.70 + (B(p, 1.5, vec2(g * 3.0, g)).ra - 0.5) * 0.20;
  vec2 i = floor(q), f = q - i;
  float d1 = 9.0, d2 = 9.0;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 k = vec2(x, y);
    vec2 e = k + hasard2(i + k + floor(g * 500.0)) - f;
    float d = length(e);
    if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) d2 = d;
  }
  return (d2 - d1) / n;
}
vec4 effet(vec2 p, float r, float t, float g) {
  float zone = smoothstep(1.16, 0.70, r + (B(p, 0.4, vec2(g)).r - 0.5) * 0.45);
  float terre = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  // Une secousse toutes les cinq secondes : le sol saute, une onde part du centre.
  float age = fract(t / 5.0) * 5.0;
  float force = smoothstep(0.0, 0.08, age) * exp(-age * 1.35);
  float ro = age * 0.62;
  float onde = exp(-carre((r - ro) / 0.10)) * smoothstep(1.9, 0.2, age);
  vec2 dir = p / max(r, 1e-3);
  vec2 saut = vec2(sin(t * 47.0), cos(t * 39.0)) * force * 1.8 / R + dir * onde * sin((r - ro) * 34.0) * 0.040;
  vec2 pp = p + saut;
  float l = min(cassures(pp, g, 1.7), cassures(pp + 3.7, g + 0.31, 3.9) + 0.018 + 0.02 * r);
  float ll = min(cassures(pp + JOUR * 0.030, g, 1.7), cassures(pp + JOUR * 0.030 + 3.7, g + 0.31, 3.9) + 0.018 + 0.02 * r);
  // Chaque plaque s'est un peu soulevée ou affaissée.
  float ouvre = (0.046 + 0.016 * force) * smoothstep(1.20, 0.10, r) + 0.008;
  vec3 s = sol(saut * zone);
  s *= 1.0 + onde * cos((r - ro) * 34.0) * 0.60 * dot(dir, JOUR);
  float gris = dot(s, vec3(0.3, 0.59, 0.11));
  s = mix(s, vec3(gris) * vec3(1.10, 0.98, 0.84), 0.30) * 0.92;
  vec4 c = vec4(0.0);
  sur(c, s, zone);
  float z = zone * terre;
  sur(c, s * 0.30, smoothstep(ouvre * 3.2 + 0.02, ouvre * 0.8, l) * z * 0.72);
  float trou = smoothstep(ouvre + 0.8 / R, ouvre * 0.45, l) * z;
  float levre = smoothstep(ouvre + 2.2 / R, ouvre, ll) * z * (1.0 - trou);
  sur(c, s * 1.35 + vec3(0.20, 0.17, 0.12), levre * 0.62);
  sur(c, vec3(0.020, 0.014, 0.012), trou * 0.98);
  // La poussière jaillit des failles à chaque secousse.
  float po = panache(p, normalize(VENT), t, g + floor(t / 5.0) * 0.13);
  float nuage = smoothstep(0.17, 0.0, l) * smoothstep(0.02, 0.5, age) * smoothstep(4.2, 0.8, age) * z;
  sur(c, mix(vec3(0.48, 0.41, 0.32), vec3(0.88, 0.81, 0.70), po), (1.0 - exp(-nuage * max(0.0, po * 2.6 - 0.9) * 1.3)) * 0.74);
  return c;
}`;

const VER = `
/** Une gueule de ver vue d'en haut : anneaux de cuir, lèvres plissées, dents fines en couronnes, gorge noire qui bat. */
vec4 gueule(vec2 e, float taille, float t, float ouvre, float g) {
  vec4 s = vec4(0.0);
  float r = length(e) / taille;
  if (r > 1.7) return s;
  vec2 dir = e / max(length(e), 1e-4);
  float a = atan(e.y, e.x);
  float jour = dot(dir, JOUR);
  // Rien n'est rond : la peau ondule, chaque dent a sa longueur.
  float irr = (D(dir * 0.5, 0.45, vec2(g, g * 3.0) + t * 0.004, 1.5).r - 0.5);
  float rr = r * (1.0 + irr * 0.22);
  float cuir = D(e / taille, 0.55, vec2(g, 0.3), 0.8).a;
  sur(s, vec3(0.0), smoothstep(1.60, 0.90, length(e - vec2(0.18, 0.24) * taille) / taille) * 0.62);
  float pli = 0.5 + 0.5 * sin(rr * 21.0 - t * 1.0 + irr * 7.0);
  float bombe = clamp(0.40 + jour * 0.52 * smoothstep(0.70, 1.0, rr) - jour * 0.25 * smoothstep(0.86, 0.72, rr) + (pli - 0.5) * 0.30 + (cuir - 0.5) * 0.55, 0.0, 1.0);
  sur(s, mix(vec3(0.115, 0.080, 0.062), vec3(0.60, 0.455, 0.335), bombe), smoothstep(1.05, 0.97, rr));
  float bord = 0.70 * ouvre;
  float strie = 0.5 + 0.5 * sin(a * 34.0 + irr * 30.0);
  sur(s, mix(vec3(0.15, 0.030, 0.026), vec3(0.50, 0.150, 0.110), clamp(0.40 - jour * 0.45 + strie * 0.30, 0.0, 1.0)), smoothstep(bord + 0.06, bord - 0.02, rr));
  for (int k = 0; k < 3; k++) {
    float f = float(k), nb = 38.0 - f * 9.0;
    float base = bord * (1.0 - f * 0.24);
    float an = (a + f * 0.21) * nb / 6.28318;
    float no = floor(an);
    float h = hasard(vec2(mod(no, nb), f + 5.0));
    float long_ = bord * (0.24 - f * 0.02) * (0.55 + 0.75 * h);
    float dent = abs(fract(an) - 0.5) * 2.0;
    float prof = (base - rr) / long_;
    float d = smoothstep(0.0, 0.08, prof) * smoothstep(0.10, -0.08, dent - (1.0 - prof) * 0.72) * step(prof, 1.0);
    float ombre = 1.0 - f * 0.30;
    sur(s, vec3(0.05, 0.010, 0.010), smoothstep(base - long_ * 0.5, base - bord * 0.26, rr) * 0.55);
    sur(s, mix(vec3(0.38, 0.29, 0.21), vec3(0.93, 0.86, 0.72), clamp(0.50 - jour * 0.45 + prof * 0.30, 0.0, 1.0)) * ombre, d);
  }
  sur(s, vec3(0.014, 0.004, 0.006), smoothstep(bord * 0.44, bord * 0.24, rr));
  return s;
}
`;


const VERS = VER + `
vec2 route(float t, float g) {
  return vec2(sin(t * 0.31 + g * 6.0) * 0.66 + sin(t * 0.13) * 0.14, cos(t * 0.23 + g * 9.0) * 0.58 + sin(t * 0.41) * 0.16);
}
/** La bosse du dos sous le sol, et la distance au sillon ; un second ver croise le premier. */
vec3 dos(vec2 p, float tr, float g) {
  float h = 0.0, pres_ = 9.0, age = 1.0;
  for (int v = 0; v < 2; v++) for (int k = 0; k < 13; k++) {
    float f = float(k) / 12.0;
    vec2 e = p - (v == 0 ? route(tr - f * 5.4, g) : route(-tr * 0.83 + 40.0 + f * 4.6, g + 0.37));
    float l = (v == 0 ? 0.130 : 0.100) * (1.0 - f * 0.45);
    h = max(h, exp(-dot(e, e) / (l * l)) * exp(-f * 2.6));
    float d = length(e) / (v == 0 ? 1.0 : 0.76);
    if (d < pres_) { pres_ = d; age = f; }
  }
  return vec3(h, pres_, age);
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float zone = smoothstep(1.30, 0.90, r);
  float terre = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  // Les vers labourent le sol : une bosse mobile, et derrière elle un sillon de terre retournée.
  float n = floor(t / 11.0), age = fract(t / 11.0) * 11.0;
  float sort = smoothstep(7.4, 8.0, age) * smoothstep(10.8, 10.2, age);
  float tr = n * 11.0 + min(age, 7.6 + max(0.0, age - 10.3));
  float mottes = (B(p, 1.5, vec2(g, g * 2.0)).a - 0.5);
  vec3 d0 = dos(p + mottes * 0.035, tr, g), d1 = dos(p + mottes * 0.035 + JOUR * 0.045, tr, g);
  float jour = clamp(1.0 + (d0.x - d1.x) * 2.3 + mottes * 0.9, 0.18, 2.0);
  vec3 s = sol(vec2(0.0));
  vec3 terreau = mix(s * 0.8, vec3(0.46, 0.355, 0.245), 0.74);
  float trace = smoothstep(0.155, 0.075, d0.y) * smoothstep(1.02, 0.35, d0.z);
  sur(c, vec3(0.0), smoothstep(0.25, 0.10, d0.y) * smoothstep(1.0, 0.2, d0.z) * 0.35 * zone * terre);
  sur(c, terreau * jour, max(trace * 0.94, smoothstep(0.10, 0.35, d0.x)) * zone * terre);
  // Le sol vibre en cercles autour de la tête.
  vec2 tete = route(tr, g);
  float dt = length(p - tete);
  float rond = pow(0.5 + 0.5 * sin(dt * 40.0 - t * 8.0), 4.0) * smoothstep(0.80, 0.14, dt) * smoothstep(0.10, 0.18, dt);
  sur(c, vec3(0.92, 0.85, 0.72), rond * 0.42 * zone * terre * (1.0 - sort));
  // Il surgit, gueule ouverte, dans une gerbe de terre.
  if (sort > 0.0) {
    float po = nues((p - tete) * 1.6, t, g + n * 0.3), pol = nues((p - tete + JOUR * 0.05) * 1.6, t, g + n * 0.3);
    float gerbe = smoothstep(0.58, 0.20, dt + (po - 0.5) * 0.55) * sort;
    sur(c, mix(vec3(0.24, 0.185, 0.125), vec3(0.78, 0.66, 0.50), clamp(0.42 + (po - pol) * 2.2, 0.0, 1.0)), gerbe * 0.94 * terre);
    vec4 gu = gueule(p - tete, 0.27 * sort, t, 0.55 + 0.45 * smoothstep(7.8, 8.6, age), g);
    c = gu * terre + c * (1.0 - gu.a * terre);
  }
  return c;
}`;

const VER_SURGI = VER + `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float n = B(p, 0.55, vec2(g) + 0.004 * t).g * 0.6 + B(p, 1.4, vec2(0.3, g) - 0.006 * t).g * 0.4;
  float nl = B(p + JOUR * 0.05, 0.55, vec2(g) + 0.004 * t).g * 0.6 + B(p + JOUR * 0.05, 1.4, vec2(0.3, g) - 0.006 * t).g * 0.4;
  // Le sol défoncé, ses fissures en étoile, la couronne de terre rejetée.
  float a = atan(p.y, p.x);
  float f = B(vec2(cos(a), sin(a)) * 0.9, 1.0, vec2(g, r * 0.10)).a;
  float fissure = smoothstep(0.10, 0.02, abs(f - 0.5)) * smoothstep(1.05, 0.45, r);
  sur(c, vec3(0.035, 0.025, 0.020), fissure * 0.72);
  float secousse = pow(0.5 + 0.5 * sin(r * 21.0 - t * 5.0), 6.0) * smoothstep(1.15, 0.5, r) * smoothstep(0.3, 0.5, r);
  sur(c, vec3(0.86, 0.78, 0.63), secousse * 0.26);
  float cour = smoothstep(0.92, 0.50, r + (n - 0.5) * 0.75);
  float jour = clamp(0.45 + (n - nl) * 2.1 + dot(p / max(r, 1e-3), JOUR) * 0.22, 0.0, 1.0);
  sur(c, vec3(0.0), smoothstep(0.98, 0.55, length(p - vec2(0.07, 0.10)) + (n - 0.5) * 0.7) * 0.45);
  sur(c, mix(vec3(0.17, 0.125, 0.085), vec3(0.78, 0.65, 0.48), jour), cour * 0.97);
  float bat = 0.90 + 0.10 * sin(t * 1.6);
  vec2 balance = vec2(sin(t * 0.7), cos(t * 0.9)) * 0.035;
  vec4 gu = gueule(p - balance, 0.50, t, bat, g);
  c = gu + c * (1.0 - gu.a);
  // La terre retombe en pluie.
  float gr = pow(B(p - p / max(r, 1e-3) * t * 0.05, 2.2, vec2(g)).a, 6.0) * smoothstep(1.2, 0.6, r) * smoothstep(0.40, 0.55, r);
  sur(c, vec3(0.56, 0.45, 0.32), gr * 3.0);
  return c;
}`;

const AURORE = `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float zone = smoothstep(1.35, 0.55, r);
  sur(c, vec3(0.008, 0.020, 0.055), zone * 0.42);
  vec2 q = tour(0.35 + (g - 0.5) * 0.7) * p;
  // Trois rideaux : un pied net et lumineux, des rayons qui montent et se fondent, du vert au violet.
  for (int k = 0; k < 3; k++) {
    float f = float(k);
    float x = q.x;
    float pli = (B(vec2(x, f * 0.8), 0.34, vec2(g + f * 0.27, 0.0) + vec2(0.0075, 0.004) * t).r - 0.5) * 1.15
              + (B(vec2(x, f * 0.5), 1.0, vec2(g * 2.0, f * 0.3) + vec2(-0.012, 0.006) * t).r - 0.5) * 0.30;
    float pied = 0.52 - f * 0.46 + pli;
    float h = pied - q.y;
    float rayon = B(vec2(x + pli * 0.25, 0.0), 1.9, vec2(f * 0.37 + t * 0.012, g + t * 0.004)).a;
    float fin = B(vec2(x + pli * 0.25, 0.0), 5.0, vec2(f * 0.11 - t * 0.016, g)).a;
    float haut = 0.30 + 0.62 * smoothstep(0.25, 0.80, rayon);
    float i = smoothstep(-0.035, 0.012, h) * exp(-max(h, 0.0) / haut * 2.6);
    i *= (0.30 + 1.15 * smoothstep(0.28, 0.78, rayon)) * (0.70 + 0.6 * fin);
    vec3 teinte = mix(vec3(0.14, 1.0, 0.52), vec3(0.18, 0.66, 1.0), smoothstep(0.04, 0.30, h));
    teinte = mix(teinte, vec3(0.74, 0.30, 1.0), smoothstep(0.20, 0.62, h));
    c.rgb += teinte * i * zone * (0.86 - f * 0.14);
    c.rgb += vec3(0.70, 1.0, 0.84) * exp(-carre(h / 0.022)) * zone * (0.20 + 0.45 * rayon);
  }
  return c;
}`;

const IMPACT = CRATERE + `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float terre = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  // L'étoile des débris, puis le grand cratère au cœur encore rouge.
  float a = atan(p.y, p.x);
  float rai = D(vec2(cos(a), sin(a)), 0.55, vec2(g, g * 2.0), 2.2).a * 0.65 + D(vec2(cos(a), sin(a)), 1.1, vec2(g * 3.0, g), 2.4).a * 0.35;
  float lon = 0.42 + smoothstep(0.36, 0.68, rai) * 0.85;
  float sou = 1.0 - smoothstep(0.10, 1.0, r / lon + (B(p, 1.6, vec2(g)).a - 0.5) * 0.35);
  sur(c, vec3(0.075, 0.060, 0.048), sou * 0.86 * terre);
  // Un voile de terre claire jeté plus loin que la suie.
  sur(c, vec3(0.56, 0.47, 0.36), smoothstep(0.55, 0.80, B(p, 2.2, vec2(g * 2.0, g)).a + rai * 0.35 - r * 0.22) * smoothstep(1.15, 0.45, r) * 0.55 * terre);
  cratere(c, p, 0.27, g, 0.8 * terre);
  float coeur = B(p, 1.3, vec2(g)).b;
  c.rgb += feu(0.35 + 0.5 * coeur) * pow(coeur, 3.0) * smoothstep(0.24, 0.05, r) * (0.85 + 0.15 * sin(t * 1.7)) * terre;
  for (int k = 0; k < 3; k++) {
    vec3 h = alea(float(k) + 4.0);
    float an = h.x * 6.283;
    cratere(c, p - vec2(cos(an), sin(an)) * (0.48 + h.y * 0.28), 0.045 + h.z * 0.05, h.y, 0.6 * terre);
  }
  // Un bloc tombe toutes les sept secondes : une traîne, un éclair, une onde, une gerbe.
  float n = floor(t / 7.0), age = fract(t / 7.0) * 7.0;
  vec3 h = alea(n + 40.0);
  vec2 cible = (h.xy - 0.5) * 0.95;
  vec2 venue = normalize(vec2(-0.72, -0.69));
  float chute = age / 0.75;
  if (chute < 1.0) {
    vec2 tete = cible + venue * (1.0 - chute) * 2.1;
    vec2 e = p - tete;
    float le = dot(e, venue), tr = dot(e, vec2(-venue.y, venue.x));
    float lu = exp(-abs(tr) * R / (1.2 + max(le, 0.0) * 5.0)) * smoothstep(-0.03, 0.0, le) * exp(-max(le, 0.0) * 2.4);
    c.rgb += feu(0.55 + lu * 0.5) * lu * 1.2 + vec3(1.0, 0.9, 0.7) * exp(-dot(e, e) * R * R * 0.05);
    sur(c, vec3(0.0), exp(-dot(p - cible, p - cible) * 90.0) * chute * 0.5);
  }
  float ap = age - 0.75;
  if (ap > 0.0) {
    vec2 e = p - cible;
    float d = length(e);
    float nb = B(e, 1.4, h.yz - ap * 0.05).g, nl = B(e + JOUR * 0.04, 1.4, h.yz - ap * 0.05).g;
    float vie = clamp(ap / 4.2, 0.0, 1.0);
    float rf = 0.10 + 0.30 * sqrt(vie);
    float corps = smoothstep(0.10, 0.65, 1.2 - length(e - VENT * ap * 0.04) / rf + (nb - 0.5) * 1.4) * pow(1.0 - vie, 1.2);
    sur(c, mix(vec3(0.16, 0.135, 0.115), vec3(0.66, 0.59, 0.50), clamp(0.42 + (nb - nl) * 2.0, 0.0, 1.0)), corps * 0.90);
    float bo = smoothstep(0.0, 0.5, 1.0 - d / 0.17 + (nb - 0.5)) * exp(-ap * 3.6);
    sur(c, feu(bo * 1.25), smoothstep(0.03, 0.25, bo));
    float ro = ap * 0.95;
    sur(c, vec3(0.95, 0.90, 0.80), exp(-carre((d - ro) / 0.022)) * smoothstep(1.05, 0.1, ap) * 0.65);
    c.rgb += vec3(1.0, 0.86, 0.60) * exp(-d * d * 7.0) * exp(-ap * 8.0) * 1.2;
    float an2 = atan(e.y, e.x);
    float jet = pow(B(vec2(cos(an2), sin(an2)), 2.2, h.xy).a, 4.0) * 3.0;
    sur(c, vec3(0.20, 0.16, 0.13), jet * exp(-carre((d - ap * 0.55) / 0.09)) * smoothstep(1.3, 0.2, ap) * 0.85);
  }
  return c;
}`;

const RADIATION = `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float m1 = B(p, 0.32, vec2(g, g * 2.0)).r - 0.5, m2 = B(p, 1.0, vec2(g * 3.0, g)).a - 0.5;
  float zone = smoothstep(1.22, 0.40, r + m1 * 0.75);
  float terre = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  // Le sol mort : décoloré, jauni, avec des plaques brûlées ; l'air y tremble.
  vec3 s = sol((D(p, 1.0, vec2(g) + 0.02 * t, 0.8).ra - 0.5) * 0.030 * zone);
  float gris = dot(s, vec3(0.3, 0.59, 0.11));
  vec3 mort = mix(vec3(gris), s, 0.15) * vec3(1.08, 1.06, 0.60);
  mort = mix(mort, vec3(0.10, 0.10, 0.062), smoothstep(0.02, 0.26, m1 + m2 * 0.5) * 0.66);
  sur(c, mort, zone * 0.94);
  // Des mares toxiques dans les creux : bord croûté, eau sombre, lumière verte qui monte du fond.
  float h = -m1 - m2 * 0.28 - r * 0.06;
  float mare = smoothstep(0.070, 0.105, h) * terre * zone;
  float bord = smoothstep(0.035, 0.075, h) * (1.0 - smoothstep(0.085, 0.115, h)) * terre * zone;
  vec4 v = V(p, 0.42, vec2(0.010, 0.006) * t) * 0.6 + V(p, 0.85, vec2(0.4, 0.2) - vec2(0.007, 0.011) * t) * 0.4;
  vec2 n = (v.xy - 0.5) * 2.0;
  float pouls = 0.78 + 0.22 * sin(t * 1.1 + g * 20.0 + m1 * 9.0);
  float fond = smoothstep(0.10, 0.26, h);
  sur(c, vec3(0.44, 0.42, 0.20), bord * 0.62);
  vec3 poison = mix(vec3(0.055, 0.115, 0.022), vec3(0.29, 0.50, 0.07), fond * (0.35 + 0.75 * v.z) * pouls);
  poison *= 1.0 + dot(n, JOUR) * 0.40;
  poison += vec3(0.75, 1.0, 0.45) * pow(max(0.0, dot(normalize(vec3(n * 1.6, 1.0)), normalize(vec3(-0.42, -0.56, 1.0)))), 50.0) * 0.50;
  sur(c, poison, mare * 0.97);
  c.rgb += vec3(0.30, 0.72, 0.05) * smoothstep(-0.08, 0.12, h) * zone * terre * 0.20 * pouls;
  // Des vapeurs lourdes, et des particules qui crépitent.
  float va = nues(p, t * 1.2, g), val = nues(p + JOUR * 0.06, t * 1.2, g);
  sur(c, mix(vec3(0.27, 0.36, 0.11), vec3(0.72, 0.84, 0.36), clamp(0.45 + (va - val) * 2.0, 0.0, 1.0)), smoothstep(0.50, 0.85, va) * zone * 0.40);
  for (int k = 0; k < 2; k++) {
    float pas = 15.0 + float(k) * 6.0;
    vec2 ce = (p * R + vec2(sin(t * 0.7 + float(k)) * 3.0, t * (3.0 + float(k) * 2.0))) / pas + float(k) * 9.3;
    vec3 a = vec3(hasard2(ce), hasard(ce + 33.0));
    float vie = fract(t * (0.35 + a.x * 0.4) + a.z);
    float d = length((fract(ce) - 0.2 - a.xy * 0.6) * pas);
    float pt = (smoothstep(1.25, 0.35, d) + 0.24 * exp(-d * 0.50)) * step(0.50, a.z) * smoothstep(0.0, 0.15, vie) * smoothstep(1.0, 0.45, vie);
    c.rgb += vec3(0.74, 1.0, 0.26) * pt * zone;
  }
  return c;
}`;

const PLUIE = `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float b = B(p, 0.22, vec2(g, g * 2.0) + vec2(0.003, 0.002) * t).r - 0.5;
  float zone = smoothstep(1.18, 0.62, r + b * 0.75);
  // Le sol trempé fonce et brille.
  vec3 s = sol(vec2(0.0));
  sur(c, s * vec3(0.52, 0.59, 0.68), zone * 0.82);
  // Des ronds dans les flaques.
  for (int k = 0; k < 2; k++) {
    float f = float(k), pas = 13.0 + f * 5.0;
    vec2 ce = p * R / pas + f * 7.7;
    float tt = t * 1.25 + hasard(ce) * 7.0;
    vec3 h = vec3(hasard2(ce + floor(tt) * 13.0), hasard(ce + 21.0));
    float vie = fract(tt);
    float d = length((fract(ce) - 0.3 - h.xy * 0.4) * pas);
    c.rgb += vec3(0.72, 0.84, 0.95) * smoothstep(1.1, 0.0, abs(d - vie * 4.8)) * (1.0 - vie) * step(h.z, 0.7) * zone * 0.42 * smoothstep(18.0, 40.0, R);
  }
  // Les nuées passent : des trouées, une ombre froide.
  float n = nues(p, t * 1.6, g), nl = nues(p + JOUR * 0.07, t * 1.6, g);
  float a = smoothstep(0.40, 0.86, n + (zone - 0.5) * 0.30) * zone;
  sur(c, mix(vec3(0.26, 0.31, 0.38), vec3(0.68, 0.73, 0.79), clamp(0.45 + (n - nl) * 1.9, 0.0, 1.0)), a * 0.66);
  // Trois rideaux de gouttes, obliques, à des hauteurs différentes.
  vec2 q = tour(-0.30) * p * R;
  for (int k = 0; k < 3; k++) {
    float f = float(k);
    vec2 taille = vec2(5.5 + f * 2.5, 30.0 + f * 12.0);
    vec2 ce = (q - vec2(0.0, t * (260.0 + f * 90.0))) / taille;
    ce.y += hasard(vec2(floor(ce.x), f + 3.0));
    float h = hasard(ce + f * 40.0);
    vec2 e = fract(ce);
    float x = abs(e.x - 0.5) * taille.x;
    float goutte = smoothstep(0.95, 0.15, x) * smoothstep(0.0, 0.35, e.y) * smoothstep(0.52, 0.42, e.y) * step(h, 0.55);
    c.rgb += vec3(0.76, 0.86, 0.97) * goutte * zone * (0.26 + 0.11 * f);
  }
  return c;
}`;

const NEIGE = `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float b = B(p, 0.22, vec2(g, g * 2.0)).r - 0.5;
  float zone = smoothstep(1.24, 0.46, r + b * 0.42 + (B(p, 0.7, vec2(g * 3.0, g)).a - 0.5) * 0.30);
  // Le manteau : il s'accroche aux faces éclairées et aux creux, le relief et les arbres percent encore.
  vec3 s = sol(vec2(0.0));
  const vec3 L = vec3(0.3, 0.59, 0.11);
  float lum = dot(s, L);
  float relief = dot(sol(vec2(1.4) / R), L) - dot(sol(vec2(-1.4) / R), L);
  float n = B(p, 0.60, vec2(g * 2.0, g)).r * 0.60 + B(p, 1.7, vec2(g)).a * 0.40;
  float prise = smoothstep(0.44, 0.86, n * 0.62 + zone * 0.46 - relief * 1.5 + (lum - 0.25) * 0.55);
  float sec = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  vec3 neige = mix(vec3(0.52, 0.62, 0.78), vec3(0.95, 0.97, 1.0), clamp(0.70 - relief * 3.6 + (lum - 0.25) * 0.7, 0.0, 1.0));
  sur(c, s * vec3(0.80, 0.88, 1.0), zone * 0.55);
  sur(c, neige, prise * zone * 0.84 * mix(0.22, 1.0, sec));
  // Le blizzard : des voiles de neige qui filent au ras du sol, avec leur ombre.
  vec2 dir = normalize(VENT);
  vec2 q = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x)));
  float w = (B(p, 0.35, vec2(g) + 0.008 * t).r - 0.5) * 0.30;
  float voile = textureLod(uBruit, vec2(q.x * 0.24 - t * 0.075, (q.y + w) * 0.70 + g), niveau(0.6)).r * 0.6
              + textureLod(uBruit, vec2(q.x * 0.48 - t * 0.16, (q.y + w) * 1.5 + g * 3.0), niveau(1.2)).r * 0.4;
  sur(c, vec3(0.93, 0.96, 1.0), smoothstep(0.46, 0.80, voile) * zone * 0.72);
  // Les flocons : trois hauteurs, chacun avec son balancement et son ombre.
  for (int k = 0; k < 3; k++) {
    float f = float(k), pas = 10.0 + f * 7.0;
    vec2 v = dir * t * (26.0 + f * 24.0) + vec2(sin(t * (0.9 + f * 0.3)), cos(t * 0.7 + f)) * 3.0;
    vec2 ce = (p * R - v) / pas + f * 5.1;
    vec3 h = vec3(hasard2(ce), hasard(ce + 17.0));
    vec2 e = (fract(ce) - 0.2 - h.xy * 0.6) * pas;
    float gr = 0.55 + f * 0.42 + h.x * 0.35;
    sur(c, vec3(0.22, 0.30, 0.44), smoothstep(gr + 0.7, gr * 0.3, length(e - vec2(1.6 + f, 2.2 + f))) * step(h.z, 0.52) * zone * 0.34);
    sur(c, vec3(1.0), smoothstep(gr + 0.55, gr * 0.4, length(e)) * step(h.z, 0.52) * zone * 0.92);
  }
  return c;
}`;

const VENT_FORT = `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float zone = smoothstep(1.34, 0.50, r + (B(p, 0.3, vec2(g)).r - 0.5) * 0.5);
  vec2 dir = normalize(VENT);
  vec2 q = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x)));
  // De grands fronts de rafale passent, courbés ; entre eux l'air se calme.
  float cour = (D(vec2(q.x * 0.5, q.y), 0.22, vec2(g, g * 2.0) - vec2(t * 0.020, 0.0), 1.5).r - 0.5) * 0.42;
  q.y += cour;
  float front = q.x + 0.35 * q.y * q.y - t * 0.62;
  float n0 = floor(front / 1.7), x0 = fract(front / 1.7);
  float rafale = smoothstep(1.0, 0.93, x0) * smoothstep(0.05, 0.93, x0) * (0.55 + 0.45 * hasard(vec2(n0, 4.0))) + 0.22;
  // Le sol tremble sous le souffle, la poussière se lève et file en nappes.
  vec3 s = sol(-dir * rafale * 0.022 * (0.5 + 0.5 * sin(t * 8.0 + q.y * 14.0 + q.x * 5.0)));
  vec3 poudre = s * 0.55 + vec3(0.40, 0.36, 0.28);
  sur(c, s * (0.90 + 0.12 * rafale), zone * 0.85);
  float nappe = textureLod(uBruit, vec2(q.x * 0.20 - t * 0.125, q.y * 0.62 + g), niveau(0.45)).r * 0.62
              + textureLod(uBruit, vec2(q.x * 0.42 - t * 0.260, q.y * 1.45 + g * 2.0), niveau(0.9)).g * 0.38;
  float nappel = textureLod(uBruit, vec2(q.x * 0.20 - t * 0.125, (q.y - 0.10) * 0.62 + g), niveau(0.45)).r * 0.62
              + textureLod(uBruit, vec2(q.x * 0.42 - t * 0.260, (q.y - 0.10) * 1.45 + g * 2.0), niveau(0.9)).g * 0.38;
  sur(c, vec3(0.02), smoothstep(0.42, 0.80, nappe) * rafale * zone * 0.30);
  sur(c, poudre * (0.86 + clamp((nappe - nappel) * 2.4, -0.35, 0.45)), smoothstep(0.40, 0.80, nappe) * rafale * zone * 0.90);
  // Des filets clairs, longs et droits, là où ça souffle le plus fort.
  for (int k = 0; k < 2; k++) {
    float f = float(k), ec = 9.0 + f * 5.0;
    float rang = floor(q.y * R / ec);
    vec3 h = vec3(hasard2(vec2(rang, f + 2.0)), hasard(vec2(rang, f + 9.0)));
    float long_ = 0.9 + h.x * 0.8;
    float x = fract((q.x - t * (1.25 + h.y * 0.9)) / long_ + h.z);
    float y = (fract(q.y * R / ec) - 0.25 - h.y * 0.5) * ec;
    float trait = smoothstep(1.0, 0.1, abs(y)) * smoothstep(0.30, 0.86, x) * smoothstep(1.0, 0.93, x);
    sur(c, vec3(0.97, 0.96, 0.91), trait * step(0.35, h.z) * (0.15 + 0.85 * rafale) * zone * (0.42 - f * 0.10));
  }
  // Feuilles et débris arrachés.
  for (int k = 0; k < 2; k++) {
    float f = float(k), pas = 23.0 + f * 9.0;
    vec2 ce = vec2(q.x * R - t * (130.0 + f * 60.0), q.y * R + sin(t * 3.0 + q.x * 5.0) * 3.0) / pas + f * 3.7;
    vec3 h = vec3(hasard2(ce), hasard(ce + 8.0));
    vec2 e = tour(t * (5.0 + h.x * 6.0) + h.y * 6.0) * ((fract(ce) - 0.25 - h.xy * 0.5) * pas);
    float d = max(abs(e.x) / 1.9, abs(e.y) / 0.9);
    sur(c, mix(vec3(0.16, 0.12, 0.06), vec3(0.40, 0.42, 0.14), h.x), smoothstep(1.25, 0.7, d) * step(h.z, 0.26) * zone * 0.9 * smoothstep(20.0, 45.0, R));
  }
  return c;
}`;

/** Jusqu'où le dessin déborde de son rayon : ombres et lueurs partout, et la fumée d'un incendie loin sous le vent. */
export const MARGES: Record<string, number> = { incendie: 2.7 };
export const MARGE = 1.6;
/** Dans l'ombre, la lumière que donnent ces dangers sur le sol, et sa portée (plus grand : plus court). */
export const LUEURS: Record<string, [number, number, number, number]> = {
  incendie: [1.5, 0.62, 0.18, 0.75],
  coulee: [1.5, 0.45, 0.1, 1.3],
  explosion: [1.4, 0.75, 0.3, 1.4],
  impact: [1.2, 0.5, 0.16, 1.6],
  radiation: [0.35, 0.95, 0.25, 1.6],
  aurore: [0.18, 0.6, 0.45, 1.2],
};

export const DANGERS: Record<string, string> = {
  tempete: programme(TEMPETE),
  cyclone: programme(CYCLONE),
  nuage_magnetique: programme(NUAGE_MAGNETIQUE),
  brouillard: programme(BROUILLARD),
  fumees: programme(FUMEES),
  incendie: programme(INCENDIE),
  explosion: programme(EXPLOSION),
  coulee: programme(COULEE),
  inondation: programme(INONDATION),
  eboulement: programme(EBOULEMENT),
  seisme: programme(SEISME),
  vers: programme(VERS),
  ver_surgi: programme(VER_SURGI),
  aurore: programme(AURORE),
  impact: programme(IMPACT),
  radiation: programme(RADIATION),
  pluie: programme(PLUIE),
  neige: programme(NEIGE),
  vent: programme(VENT_FORT),
};
