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
  return D(q + w, 0.38, vec2(g * 2.0, g), 1.5).g * 0.62 + D(q - w * 0.7, 0.90, vec2(g, g * 5.0) - vec2(t * 0.006, 0.0), 1.3).g * 0.38;
}
/** La matière d'un nuage : boursouflures qui se défont et se refont. */
float nues(vec2 p, float t, float g) {
  vec2 w = (B(p, 0.19, vec2(g, g * 5.3) + vec2(0.004, -0.003) * t).ra - 0.5) * 0.42;
  return B(p + w, 0.36, vec2(g * 3.1, g) + vec2(0.0075, 0.0035) * t).g * 0.62 + B(p - w * 0.6, 0.85, vec2(g, g * 7.7) - vec2(0.006, -0.011) * t).g * 0.38;
}const vec3 LUM = vec3(0.30, 0.59, 0.11);
/** Le pays autour d'un point : sa teinte moyenne et, en alpha, combien il est accidenté. La portée est en points d'écran. */
vec4 terroir(vec2 d, float portee) {
  vec3 m = vec3(0.0);
  float q = 0.0;
  for (int k = 0; k < 8; k++) {
    float a = float(k) * 2.3999632;
    vec3 s = sol(d + vec2(cos(a), sin(a)) * portee * sqrt((float(k) + 0.6) / 8.0) / R);
    float l = dot(s, LUM);
    m += s;
    q += l * l;
  }
  m *= 0.125;
  float v = dot(m, LUM);
  return vec4(m, sqrt(max(0.0, q * 0.125 - v * v)));
}
/** La matière des brumes : des volutes tordues, larges et fines à la fois, sans grain. */
float volute(vec2 p, vec2 o, float g) {
  vec2 w = (D(p, 0.15, vec2(g, g * 2.3) - o * 0.5, 2.6).rb - vec2(0.5, 0.4)) * 0.42;
  vec2 q = p + w;
  return D(q, 0.19, vec2(g * 3.0, g) - o, 2.4).r * 0.52 + D(q + w * 0.4, 0.42, vec2(g, g * 4.0) - o * 1.8, 1.5).r * 0.30 + D(q, 0.95, vec2(g * 6.0, g) - o * 3.0, 0.9).r * 0.18;
}
/** 1 quand le danger est au large, 0 à terre (une rivière ou un lac étroit ne compte pas). */
float auLarge() { return smoothstep(0.55, 0.92, textureLod(uMatiere, (uVue.xy + uCentre.xy / uVue.z) / vec2(4800.0, 3000.0), 4.6).r); }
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

const GOUTTES = `
/** La pluie vue d'en haut : trois profondeurs de traits fins, par rideaux que le vent pousse. */
float gouttes(vec2 p, float t, float g) {
  float e = clamp(R / 60.0, 0.8, 2.4), s = 0.0;
  vec2 q = tour(-0.30) * p * R / e;
  float rideau = 0.35 + 0.95 * smoothstep(0.35, 0.70, D(p + vec2(-0.20, 0.10) * t * 0.6, 0.30, vec2(g), 2.5).r);
  for (int k = 0; k < 3; k++) {
    float f = float(k);
    vec2 taille = vec2(2.6 + f * 1.1, 15.0 + f * 7.0);
    vec2 ce = (q - vec2(0.0, t * (230.0 + f * 90.0))) / taille;
    ce.y += hasard(vec2(floor(ce.x), f + 3.0));
    vec2 x = fract(ce);
    s += smoothstep(0.75, 0.05, abs(x.x - 0.5) * taille.x * e) * smoothstep(0.02, 0.50, x.y) * smoothstep(0.80, 0.70, x.y) * step(hasard(ce + f * 40.0), 0.62) * (0.15 + f * 0.08);
  }
  return s * rideau;
}
`;

const TEMPETE = ECLAIR + GOUTTES + `
float masse(vec2 p, float t, float g) {
  vec2 q = p - VENT * t * 0.010;
  vec2 w = (D(q, 0.22, vec2(g, g * 2.3), 2.0).ra - 0.5) * 0.30;
  float tours = D(q + w * 0.6, 0.23, vec2(g * 2.0, g) + vec2(0.0, 0.0012) * t, 1.2).g * 0.60 + D(tour(0.8) * q, 0.55, vec2(g, g * 5.0) - vec2(0.0, 0.0030) * t, 1.0).g * 0.40;
  return (volute(p * 0.75, VENT * t * 0.0048, g) - 0.5) * 0.95 + (tours - 0.5) * 1.60 + 1.40 - length(p * vec2(1.0, 1.06)) * 0.98;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float d = masse(p, t, g);
  // L'ombre de la cellule, le sol noyé, puis la pluie qui déborde sous elle.
  sur(c, vec3(0.01, 0.02, 0.06), smoothstep(-0.15, 0.85, masse(p - vec2(0.20, 0.28), t, g)) * 0.56);
  float dessous = smoothstep(-0.42, 0.20, d);
  vec3 s = sol(vec2(0.0));
  sur(c, mix(vec3(dot(s, LUM)), s, 1.2) * vec3(0.38, 0.45, 0.55), dessous * 0.80);
  sur(c, vec3(0.84, 0.91, 0.98), gouttes(p, t, g) * dessous * 1.15);
  vec4 e1 = eclair(p, t, 1.9, 0.0), e2 = eclair(p, t, 3.1, 0.43);
  float a = 1.0 - exp(-max(0.0, d - 0.04) * 3.4);
  if (a > 0.0) {
    // Des tours qui montent : trois lectures de la lumière, de la boursouflure à la masse entière.
    float l1 = masse(p + JOUR * 0.045, t, g), l2 = masse(p + JOUR * 0.13, t, g), l3 = masse(p + JOUR * 0.34, t, g);
    float jour = clamp(0.38 + (d - l1) * 0.80 + (d - l2) * 0.78 + (d - l3) * 0.30, 0.0, 1.0);
    vec3 nu = mix(vec3(0.050, 0.064, 0.100), vec3(0.74, 0.79, 0.87), jour * jour * 0.62 + jour * 0.38);
    // Le sommet perce au-dessus de tout le reste : il prend le soleil.
    nu = mix(nu, vec3(0.93, 0.95, 0.98) * (0.42 + 0.66 * jour), smoothstep(0.85, 1.55, d) * 0.55);
    sur(c, nu, a * 0.97);
  }
  float dedans = smoothstep(-0.1, 0.5, d);
  c.rgb += (e1.rgb + e2.rgb) * (0.30 + 1.0 * smoothstep(0.1, 1.2, d)) * dedans * 1.35 + vec3(0.88, 0.94, 1.0) * (e1.a + e2.a) * dedans * 1.25;
  return c;
}`;

const CYCLONE = GOUTTES + `
float bras(vec2 p, float t, float g) {
  float r = max(length(p), 0.015);
  vec2 q = tour(-2.4 * log(r) + t * 0.16) * p;
  float deux = (q.x * q.x - q.y * q.y) / (r * r);
  vec2 q2 = tour(-1.5 * log(r) + t * 0.21) * p;
  vec2 q3 = tour(-0.7 * log(r) + t * 0.12) * p;
  float n = D(q, 0.36, vec2(g, g * 4.1), 1.3).g * 0.34 + D(q2, 0.80, vec2(g * 2.0, g), 1.3).g * 0.28 + D(q3, 0.55, vec2(g, g * 6.0), 1.1).g * 0.26 + D(q3, 1.20, vec2(g * 3.0, g), 1.0).g * 0.12;
  float bande = 0.5 + 0.5 * deux;
  // Le corps est plein ; au-delà, deux bras s'ouvrent et se défont.
  float corps = 1.04 - r * 0.86 + (bande - 0.5) * 0.92 * smoothstep(0.22, 0.85, r) + (n - 0.5) * 1.75;
  float oeil = smoothstep(0.075, 0.150, r + (n - 0.5) * 0.04);
  return corps * oeil - (1.0 - oeil) * 0.35 - smoothstep(1.25, 1.90, r) * 0.95;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  sur(c, vec3(0.01, 0.02, 0.06), smoothstep(-0.10, 0.75, bras(p - vec2(0.14, 0.19), t, g)) * 0.50);
  float d = bras(p, t, g);
  // Sous les bras, il pleut : le sol est noyé.
  float dessous = smoothstep(-0.45, 0.15, d) * smoothstep(0.10, 0.30, r);
  vec3 s = sol(vec2(0.0));
  sur(c, s * vec3(0.46, 0.53, 0.62), dessous * 0.66);
  sur(c, vec3(0.84, 0.91, 0.98), gouttes(p, t, g) * dessous * 0.80);
  float a = 1.0 - exp(-max(0.0, d) * 3.6);
  float l1 = bras(p + JOUR * 0.040, t, g), l2 = bras(p + JOUR * 0.120, t, g);
  float jour = clamp(0.58 + (d - l1) * 0.95 + (d - l2) * 0.42, 0.0, 1.0);
  vec3 nu = mix(vec3(0.27, 0.325, 0.42), vec3(0.955, 0.97, 0.985), jour);
  // La paroi de l'œil : un puits, éclairé d'un seul côté.
  float mur = smoothstep(0.36, 0.14, r);
  nu *= mix(1.0, 0.80 + 0.44 * dot(p / max(r, 1e-3), -JOUR), mur);
  sur(c, nu, a * 0.97);
  sur(c, vec3(0.02, 0.03, 0.06), smoothstep(0.135, 0.05, r) * 0.60);
  return c;
}`;

const NUAGE_MAGNETIQUE = ECLAIR + `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  vec2 w = (B(p, 0.24, vec2(g, g * 2.3) + vec2(0.006, 0.004) * t).ra - 0.5);
  float pouls = 0.86 + 0.14 * sin(t * 1.3 + g * 30.0);
  float n = volute(p, vec2(0.008, 0.005) * t, g);
  float d = (n - 0.5) * 2.1 + (nues(p, t * 1.4, g) - 0.5) * 0.65 + 0.90 - r * 0.74;
  float bord = smoothstep(0.0, 0.70, d + 0.25);
  // Le sol prend la teinte du champ avant que le nuage ne le couvre.
  vec3 s = sol(vec2(0.0));
  sur(c, mix(vec3(dot(s, LUM)), s, 0.35) * vec3(0.62, 0.55, 0.96), smoothstep(1.75, 0.35, r + w.x * 0.6) * 0.74);
  vec2 l1 = p + JOUR * 0.07;
  float dl = (volute(l1, vec2(0.008, 0.005) * t, g) - 0.5) * 2.1 + (nues(l1, t * 1.4, g) - 0.5) * 0.65 + 0.90 - length(l1) * 0.74;
  sur(c, mix(vec3(0.060, 0.042, 0.155), vec3(0.58, 0.51, 0.84), clamp(0.40 + (d - dl) * 1.35, 0.0, 1.0)), (1.0 - exp(-max(0.0, d) * 1.9)) * 0.88);
  // Les lignes du champ, d'un pôle à l'autre ; des charges y courent.
  vec2 q = tour(g * 6.283) * (p + w * 0.15);
  float rq = max(length(q), 0.02);
  float s2 = max(q.x * q.x / (rq * rq), 1e-3);
  float k = log(rq / s2) * 1.55;
  float i = floor(k + 0.5);
  float x = abs(k - i) * rq * R / (1.55 * (0.35 + 2.0 * abs(q.y) / rq));
  float champ = (exp(-x * 1.05) * 0.85 + 0.40 * exp(-x * 0.17)) * smoothstep(2.0, -0.4, k) * smoothstep(0.02, 0.16, s2);
  float lat = atan(q.y, abs(q.x));
  float court = pow(0.5 + 0.5 * sin(lat * 5.0 - t * (1.1 + 0.35 * hasard(vec2(i, 3.0))) * sign(q.x) + i * 2.1), 7.0);
  vec3 teinte = mix(vec3(0.34, 0.55, 1.0), vec3(0.82, 0.42, 1.0), smoothstep(-0.8, 0.8, q.y + w.y));
  c.rgb += teinte * champ * bord * (0.20 + 1.25 * court) * (0.55 + 0.9 * n);
  // Le cœur luit à travers la matière, et ses deux pôles crépitent.
  c.rgb += vec3(0.42, 0.30, 0.95) * exp(-r * r * 3.2) * (0.10 + 0.42 * smoothstep(0.40, 0.75, n)) * pouls;
  for (int m = -1; m <= 1; m += 2) {
    vec2 e = q - vec2(0.0, float(m) * 0.10);
    float re = length(e);
    c.rgb += teinte * exp(-re * 9.0) * (0.34 + 0.10 * sin(t * 7.0 + float(m))) + vec3(0.9, 0.95, 1.0) * exp(-re * 30.0) * 0.5;
  }
  vec4 e = eclair(p, t, 2.3, 0.2);
  c.rgb += vec3(0.80, 0.72, 1.0) * e.a * bord * 1.1 + vec3(0.42, 0.30, 0.85) * e.b * bord * 0.55;
  return c;
}`;

const BROUILLARD = `
float nappe(vec2 p, float r, float t, float g) {
  return (volute(p * vec2(0.86, 1.16), VENT * t * 0.0042, g) - 0.5) * 2.5 + 1.00 - r * 0.66;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  // Le brouillard coule dans ce qui est plat ; les crêtes en sortent.
  vec4 pa = terroir(vec2(0.0), 10.0);
  float crete = smoothstep(0.050, 0.150, pa.a) * 0.34;
  float d = nappe(p, r, t, g) - crete;
  vec2 o = p - vec2(0.09, 0.13);
  sur(c, vec3(0.03, 0.05, 0.09), (1.0 - exp(-max(0.0, nappe(o, length(o), t, g)) * 1.7)) * 0.30);
  if (d > 0.0) {
    vec2 l1 = p + JOUR * 0.060, l2 = p + JOUR * 0.170;
    float jour = clamp(0.62 + (d - nappe(l1, length(l1), t, g) + crete) * 1.25 + (d - nappe(l2, length(l2), t, g) + crete) * 0.42, 0.0, 1.0);
    vec3 brume = mix(vec3(0.47, 0.53, 0.61), vec3(0.95, 0.965, 0.98), jour);
    float a = 1.0 - exp(-d * 2.7);
    sur(c, mix(brume, pa.rgb * 1.35 + 0.10, 0.22 * (1.0 - a)), a * 0.97);
  }
  // Plus haut, des écharpes plus rapides passent par-dessus.
  float e = volute(p * vec2(1.25, 1.9) + 3.0, VENT * t * 0.0095, g + 0.31);
  sur(c, vec3(0.93, 0.95, 0.97), smoothstep(0.44, 0.82, e) * smoothstep(1.85, 0.30, r) * 0.40);
  return c;
}`;

const BOUFFEE = `
/** Une bouffée ronde qui roule sur elle-même. u : la place dans la bouffée (1 = son bord) ; rayon : sa taille. */
float bouffee(vec2 u, float rayon, vec2 o) {
  float flou = 0.7 + max(0.0, log2(1.0 / rayon));
  float n = D(u, 0.19, o, flou).g * 0.60 + D(u, 0.45, o.yx + 0.3, flou).g * 0.40;
  return 1.16 - length(u) + (n - 0.5) * 1.55;
}
/** Une bouffée posée : son ombre au sol, son volume éclairé du nord-ouest, le feu qui la rougit du dedans. */
void rouler(inout vec4 c, vec2 e, float rayon, float force, vec2 o, vec3 sombre, vec3 clair, float chaud) {
  vec2 u = e / rayon;
  if (dot(u, u) > 6.0 || force <= 0.0) return;
  sur(c, vec3(0.0), (1.0 - exp(-max(0.0, 1.10 - length(u - vec2(0.26, 0.34))) * 1.6)) * force * 0.24);
  float d = bouffee(u, rayon, o);
  if (d <= 0.0) return;
  float jour = clamp(0.42 + (d - bouffee(u + JOUR * 0.13, rayon, o)) * 1.35 + dot(u, JOUR) * 0.20, 0.0, 1.0);
  sur(c, mix(sombre, clair, jour) + vec3(1.0, 0.34, 0.06) * chaud * (0.30 + 0.75 * smoothstep(0.55, 0.05, d)), (1.0 - exp(-d * 3.4)) * force);
}
`;

const LOIN = `
uniform float uFinesse;
/** 1 quand le danger est petit à l'écran, 0 de près : de loin, ses grandes formes grossissent et se détachent. */
float loin() { return smoothstep(64.0, 24.0, R / max(uFinesse, 0.5)); }
`;

const FUMEES = LOIN + BOUFFEE + `
/** Un panache : sa densité, et la place du point en travers. Il sort serré, s'ouvre et s'effiloche sous le vent. */
vec3 file(vec2 e, vec2 dir, float t, vec3 h, float gros) {
  float le = dot(e, dir), tr = dot(e, vec2(-dir.y, dir.x));
  if (le < -0.03) return vec3(0.0);
  float l = max(le, 0.0);
  tr += (D(vec2(l * 0.55 - t * 0.050, h.y), 0.35, h.xy, 1.0).r - 0.5) * 0.70 * l;
  float la = (0.040 + 0.185 * pow(l, 0.80)) * gros;
  float v = tr / la;
  vec2 q = vec2(pow(l + 0.02, 0.62) * 3.3 - t * 0.215, v * 0.27 + h.y * 7.0);
  float flou = 1.25 + max(0.0, log2(0.27 / la));
  float n = D(q, 0.62, h.yx, flou).g * 0.62 + D(q, 1.50, h.xy, flou).g * 0.38;
  float d = max(0.0, 1.0 - v * v * 0.62 + (n - 0.5) * 2.7) * smoothstep(-0.03, 0.015, le) * exp(-l * 0.72) * smoothstep(0.95, 0.30, l);
  return vec3(d, v, l);
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  vec2 dir = normalize(VENT);
  float lo = loin();
  // L'air vicié : le pays se ternit et jaunit, sans bord, plus loin sous le vent.
  vec2 pv = p - dir * 0.38;
  float n0 = volute(pv, VENT * t * 0.0060, g);
  float smog = (n0 - 0.5) * 1.7 + 0.96 - length(pv * vec2(0.82, 1.0)) * 0.56;
  float na = (volute(pv + JOUR * 0.10, VENT * t * 0.0060, g) - 0.5) * 1.7 + 0.96 - length((pv + JOUR * 0.10) * vec2(0.82, 1.0)) * 0.56;
  vec3 s = sol(vec2(0.0));
  float ma = smoothstep(0.0, 0.55, smog);
  // Sur l'eau, la brume reste légère : épaisse, on la prendrait pour un banc de sable.
  float voile = mix(0.34, 1.0, 1.0 - smoothstep(0.35, 0.75, liquide(p))) * mix(1.0, 0.62, smoothstep(0.50, 0.80, dot(s, LUM)));
  sur(c, mix(vec3(dot(s, LUM)), s, 0.20) * vec3(0.93, 0.86, 0.66) + vec3(0.030, 0.025, 0.005), ma * 0.80 * voile);
  sur(c, mix(vec3(0.25, 0.235, 0.165), vec3(0.78, 0.725, 0.545), clamp(0.50 + (smog - na) * 1.50, 0.0, 1.0)), (1.0 - exp(-max(0.0, smog - 0.06) * (1.45 + 0.45 * lo))) * 0.84 * voile);
  // Quatre cheminées ; chaque panache porte son ombre sur le sol.
  for (int k = 0; k < 4; k++) {
    vec3 h = alea(float(k) + 3.0);
    // Une grande cheminée, trois plus petites autour : leurs panaches se rejoignent.
    float gros = (k == 1 ? 1.95 : 0.95 + h.z * 0.50) * (1.0 + 0.16 * lo);
    float an = float(k) * 2.2 + g * 6.0;
    vec2 s0 = vec2(-0.52, 0.0) + (k == 1 ? vec2(0.0) : vec2(cos(an), sin(an)) * vec2(0.34, 0.46)) + (h.xy - 0.5) * 0.16;
    vec2 e = p - s0;
    // Au pied, le sol est noir de suie.
    sur(c, vec3(0.030, 0.026, 0.022), exp(-dot(e, e) / carre(0.085 * gros)) * 0.80);
    vec3 om = file(e - vec2(0.05, 0.13), dir, t, h, gros);
    sur(c, vec3(0.03, 0.025, 0.015), (1.0 - exp(-om.x * 1.4)) * 0.56 * smoothstep(0.0, 0.25, om.z));
    vec3 f = file(e, dir, t, h, gros);
    if (f.x > 0.0) {
      float dl = file(e + JOUR * (0.030 + 0.045 * f.z), dir, t, h, gros).x;
      float jour = clamp(0.44 - f.y * 0.24 + (f.x - dl) * 0.75, 0.0, 1.0);
      float vieux = smoothstep(0.02, 1.05, f.z);
      vec3 suie = mix(mix(vec3(0.035, 0.034, 0.036), vec3(0.40, 0.385, 0.37), jour), mix(vec3(0.21, 0.20, 0.175), vec3(0.80, 0.765, 0.66), jour), vieux);
      sur(c, suie, (1.0 - exp(-f.x * 3.4)) * 0.96);
    }
    // Plus loin, le panache se défait en grosses bouffées qui roulent, pâlissent et se perdent.
    vec2 cote = vec2(-dir.y, dir.x);
    for (int j = 0; j < 5; j++) {
      float tt = t / 10.5 + float(j) * 0.2 + h.y;
      float vie = fract(tt);
      vec2 hj = hasard2(vec2(float(j) + 9.0 * float(k), floor(tt) + floor(g * 900.0)));
      vec2 ej = e - dir * (0.10 + vie * 2.05) - cote * (hj.x - 0.5) * 0.62 * vie;
      rouler(c, ej, (0.085 + 0.225 * pow(vie, 0.75)) * gros, smoothstep(0.0, 0.10, vie) * smoothstep(1.0, 0.36, vie) * 0.95, hj + vec2(0.0, vie * 0.05), mix(vec3(0.022, 0.021, 0.024), vec3(0.260, 0.238, 0.190), vie), mix(vec3(0.38, 0.365, 0.36), vec3(0.86, 0.790, 0.630), vie), 0.0);
    }
  }
  return c;
}`;

const INCENDIE = BOUFFEE + `
float front(vec2 p, float g) {
  return length(p) - 0.66 + (B(p, 0.30, vec2(g, g * 3.0)).r - 0.5) * 0.95 + (D(p, 0.70, vec2(g * 2.0, g), 1.0).a - 0.5) * 0.22;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  // Au large, c'est une nappe en feu qui brûle sur l'eau, par plaques.
  float nappe = auLarge();
  float terre = max(1.0 - smoothstep(0.35, 0.75, liquide(p)), nappe * smoothstep(0.40, 0.56, D(p, 0.42, vec2(g * 5.0, g) + vec2(0.003, 0.002) * t, 1.4).r));
  float d = front(p, g);
  vec2 dir = normalize(VENT);
  vec2 w = VENT * t;
  // Ce qui a déjà brûlé : charbon et cendre, avec des braises qui couvent.
  float brule = smoothstep(0.08, -0.12, d) * terre;
  float fin = B(p, 1.7, vec2(g, 0.3)).a;
  vec3 avant = sol(vec2(0.0));
  float reste = dot(avant, LUM);
  // La chaleur roussit la végétation bien avant les flammes.
  sur(c, mix(avant, vec3(reste) * vec3(1.15, 0.86, 0.55), 0.75) * 0.72, smoothstep(0.62, 0.02, d) * terre * 0.72);
  sur(c, vec3(reste) * vec3(0.24, 0.22, 0.21) + mix(vec3(0.006), vec3(0.135, 0.128, 0.120), smoothstep(0.42, 0.72, D(tour(0.7) * p, 1.05, vec2(g, 0.3), 1.3).r)), brule * 0.95);
  float couve = pow(B(p, 1.05, vec2(g, g * 6.0)).b, 4.0) * (0.55 + 0.45 * sin(t * 1.3 + fin * 30.0));
  c.rgb += feu(0.28 + couve * 0.6) * couve * brule * smoothstep(-0.42, -0.04, d) * 0.80;
  // Le front : une bande de flammes, plus large du côté où le vent la pousse, et des foyers détachés devant elle.
  float vent = 0.70 + 0.42 * dot(p / max(r, 1e-3), dir);
  float l1 = D(p, 0.80, vec2(g, g) - w * 0.100 + vec2(0.0, t * 0.045), 1.2).g;
  float l2 = D(p, 1.70, vec2(g * 5.0, g) - w * 0.19 - vec2(0.0, t * 0.03), 1.0).g;
  float langue = l1 * 0.60 + l2 * 0.48;
  float bande = exp(-carre((d + 0.03) / (0.105 + 0.105 * vent)));
  float foyer = smoothstep(0.66, 0.86, D(p, 0.70, vec2(g * 7.0, g), 1.5).g) * smoothstep(0.42, 0.10, abs(d - 0.18));
  bande *= 0.45 + 0.75 * smoothstep(0.32, 0.62, D(p, 0.55, vec2(g * 3.0, g) + vec2(0.006, -0.004) * t, 1.0).r);
  bande = max(bande, foyer * 0.85);
  // Dans le brûlé, des troncs et des taillis finissent de se consumer.
  float reprise = smoothstep(0.60, 0.80, D(p, 0.85, vec2(g * 4.0, g * 2.0), 1.3).g) * smoothstep(-0.02, -0.16, d) * smoothstep(-0.60, -0.20, d);
  bande = max(bande, reprise * 0.72);
  float f = smoothstep(0.24, 1.26, bande * (0.16 + langue * 1.32) * (0.62 + 0.55 * vent) + bande * 0.14) * terre;
  float palpite = 0.88 + 0.12 * sin(t * 9.0 + l2 * 14.0);
  // La fumée monte du front par grosses bouffées, s'enfle, pâlit et part au vent ; les flammes la rougissent à sa base.
  for (int k = 0; k < 9; k++) {
    float per = 6.4, tt = t / per + float(k) / 9.0;
    float cycle = floor(tt), vie = fract(tt);
    vec3 h = vec3(hasard2(vec2(float(k) + 5.0, cycle + floor(g * 900.0))), hasard(vec2(float(k) + 60.0, cycle)));
    float an = atan(dir.y, dir.x) + (h.x - 0.5) * 3.3;
    vec2 u0 = vec2(cos(an), sin(an)), a0 = u0 * 0.62;
    a0 -= u0 * front(a0, g) * 0.8;
    // Rien ne monte de l'eau, sauf d'une nappe en feu.
    float sec = max(nappe, 1.0 - smoothstep(0.35, 0.75, liquide(a0)));
    vec2 e = p - a0 - dir * (0.05 + vie * (0.95 + 0.35 * h.y));
    vec3 sombre = mix(vec3(0.050, 0.045, 0.045), vec3(0.24, 0.225, 0.21), vie), clair = mix(vec3(0.46, 0.42, 0.39), vec3(0.76, 0.725, 0.68), vie);
    rouler(c, e, 0.15 + 0.46 * pow(vie, 0.65), smoothstep(0.0, 0.10, vie) * smoothstep(1.0, 0.42, vie) * sec * 0.93, h.xy + vec2(0.0, vie * 0.06), sombre, clair, exp(-vie * 9.0) * 0.8);
  }
  float source = exp(-carre(d / 0.35));
  vec3 flamme = feu(f * 1.02 * palpite);
  // Un peu de fumée passe devant les flammes.
  float voile = 1.0 - smoothstep(0.50, 0.72, volute(p * 1.4, VENT * t * 0.05, g)) * 0.45;
  sur(c, flamme, smoothstep(0.03, 0.40, f) * voile);
  c.rgb += flamme * f * 0.50 * voile;
  // Le feu éclaire le relief autour de lui, de jour aussi.
  c.rgb += avant * vec3(1.0, 0.46, 0.12) * exp(-carre(max(d, 0.0) / 0.26)) * terre * (0.24 + 0.05 * sin(t * 5.7 + g * 30.0));
  c.rgb += vec3(1.0, 0.36, 0.06) * exp(-abs(d) * mix(5.5, 11.0, brule)) * terre * (0.20 + 0.05 * sin(t * 5.0 + g * 40.0)) * (1.0 - brule * 0.35);
  // Des flammèches s'envolent.
  vec2 cellule = (p * R - w * 34.0) / 13.0;
  vec3 h = vec3(hasard2(cellule), hasard(cellule + 91.0));
  float grain = smoothstep(1.5, 0.3, length((fract(cellule) - 0.2 - h.xy * 0.6) * 13.0)) * step(0.72, h.z) * smoothstep(0.35, 1.0, source);
  c.rgb += vec3(1.0, 0.62, 0.20) * grain * (0.5 + 0.5 * sin(t * 11.0 + h.x * 40.0));
  return c;
}`;

const CRATERE = `
/** La forme d'un cratère : sa cuvette, sa lèvre relevée, la terre rejetée autour. x : la distance au centre, en rayons. */
float cuvette(vec2 e, float rayon, float g) {
  float a = length(e) / rayon + (D(e, 0.75, vec2(g, g * 3.0), 1.0).r - 0.5) * 0.55 + (B(e, 1.9, vec2(g * 2.0, g)).a - 0.5) * 0.14;
  float dedans = min(1.0, a * a * 1.05) - 1.0;
  return a < 1.0 ? dedans * 0.95 + 0.42 * smoothstep(0.62, 1.0, a) : 0.42 * exp(-(a - 1.0) * 2.6);
}
/** Le même, posé : ombre et lumière du nord-ouest sur ses parois, suie autour. noir va de 0 (terre) à 1 (brûlé). */
void cratere(inout vec4 c, vec2 e, float rayon, float g, float noir, float terre) {
  float x = length(e) / rayon;
  if (x > 3.4) return;
  float pas = max(0.10 * rayon, 1.2 / R);
  float h = cuvette(e, rayon, g), hl = cuvette(e + JOUR * pas, rayon, g);
  float pente = clamp((h - hl) * (rayon / pas) * 0.115, -1.0, 1.0);
  float irr = (D(e, 0.62, vec2(g * 5.0, g), 1.2).r - 0.5) * 1.6;
  sur(c, vec3(0.040, 0.034, 0.030), smoothstep(3.0, 0.7, x + irr) * noir * terre);
  float corps = smoothstep(1.75, 1.05, x + irr * 0.35);
  vec3 s = sol(vec2(0.0));
  vec3 sable = mix(s * 0.9 + vec3(0.05, 0.035, 0.02), vec3(0.30, 0.25, 0.205), 0.62) * mix(1.0, 0.55, noir);
  sable *= mix(1.0, 0.42, smoothstep(0.25, -0.75, h));
  sur(c, pente > 0.0 ? mix(sable, vec3(0.86, 0.76, 0.62), pente * 0.85) : sable * (1.0 + pente * 0.88), corps * terre * 0.96);
}
`;

const EXPLOSION = CRATERE + BOUFFEE + `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float terre = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  // Le terrain déjà frappé : brûlé sans bord net, criblé de cratères, des braises au fond.
  float n0 = D(p, 0.34, vec2(g, g * 2.0), 0.8).r;
  float brule = smoothstep(1.62, 0.25, r + (n0 - 0.5) * 1.5);
  vec3 s = sol(vec2(0.0));
  sur(c, mix(s, vec3(dot(s, LUM)), 0.55) * vec3(0.40, 0.355, 0.335), brule * terre * 0.90);
  for (int k = 0; k < 6; k++) {
    vec3 h = alea(float(k) + 11.0);
    float a = (float(k) + h.x) * 2.4;
    cratere(c, p - vec2(cos(a), sin(a)) * sqrt((float(k) + 0.5) / 6.0) * 0.86, 0.085 + h.z * h.z * 0.10, h.x, 0.55, terre);
  }
  float braise = pow(B(p, 1.25, vec2(g, g * 6.0)).b, 5.0) * smoothstep(0.35, 0.95, brule) * terre;
  c.rgb += feu(0.30 + braise * 0.5) * braise * (0.75 + 0.45 * sin(t * 1.7 + n0 * 40.0));
  // Trois frappes à tour de rôle, jamais deux fois au même endroit : d'abord les trous, puis le feu et la fumée par-dessus.
  for (int k = 0; k < 6; k++) {
    bool trous = k < 3;
    int j = trous ? k : k - 3;
    float per = 5.4 + float(j) * 0.9;
    float tt = t / per + float(j) * 0.36;
    float n = floor(tt), age = fract(tt) * per;
    vec3 h = alea(n * 7.0 + float(j) + 31.0);
    float ang = h.x * 6.283;
    vec2 e = p - vec2(cos(ang), sin(ang)) * sqrt(h.y) * 0.62;
    float taille = 0.36 + h.z * 0.20, d = length(e);
    if (d > taille * 5.0) continue;
    vec2 dir = e / max(d, 1e-4);
    if (trous) {
      cratere(c, e, taille * 0.40, h.y, 0.85, terre * smoothstep(0.05, 0.4, age) * smoothstep(per, per - 1.2, age));
      continue;
    }
    // L'onde de choc : l'air pousse l'image du sol devant lui.
    float ro = taille * (0.5 + 3.4 * (1.0 - exp(-age * 1.9)));
    float onde = exp(-carre((d - ro) / (0.050 + age * 0.05))) * smoothstep(1.25, 0.05, age);
    if (onde > 0.01) sur(c, mix(sol(-dir * onde * 0.085) * 1.12, vec3(0.88, 0.82, 0.73), 0.50), onde * 0.62);
    // Les débris partent en étoile, d'abord brûlants, puis noirs.
    float an = (atan(e.y, e.x) / 6.28318 + 0.5) * 26.0;
    vec3 hd = vec3(hasard2(vec2(floor(an), n + 9.0)), hasard(vec2(floor(an), n + 60.0)));
    float loin = taille * (1.1 + 2.3 * hd.x) * (1.0 - exp(-age * 2.6)), pres_ = loin * (0.70 + 0.3 * smoothstep(0.0, 1.0, age));
    float jet = smoothstep(1.1, 0.35, abs(fract(an) - 0.3 - hd.y * 0.4) * 6.283 / 26.0 * d * R) * smoothstep(pres_ - 0.02, pres_ + 0.02, d) * smoothstep(loin + 0.012, loin - 0.012, d) * step(0.42, hd.z) * smoothstep(1.7, 0.7, age);
    sur(c, mix(vec3(0.07, 0.055, 0.045), feu(0.80), exp(-age * 2.4)), jet * 0.95);
    // La fumée roule, monte, s'étire et part au vent ; le feu l'éclaire du dedans.
    float vie = clamp(age / (per - 0.5), 0.0, 1.0);
    float rf = taille * (0.62 + 1.25 * pow(vie, 0.55));
    vec2 vf = normalize(VENT), ef = e - vf * age * age * 0.022 - vf * age * 0.030;
    vec2 u = ef / rf;
    u -= vf * dot(u, vf) * 0.12 * vie;
    vec2 o = h.xy + vec2(0.0, age * 0.012);
    float df = bouffee(u, rf, o);
    float af = (1.0 - exp(-max(0.0, df) * 5.2)) * smoothstep(0.03, 0.22, age) * smoothstep(1.0, 0.55, vie);
    sur(c, vec3(0.0), (1.0 - exp(-max(0.0, 1.20 - length(u - vec2(0.24, 0.32))) * 2.2)) * smoothstep(0.03, 0.22, age) * (1.0 - vie) * 0.50);
    if (af > 0.0) {
      float jour = clamp(0.42 + (df - bouffee(u + JOUR * 0.13, rf, o)) * 1.35 + dot(u, JOUR) * 0.20, 0.0, 1.0);
      vec3 fu = mix(mix(vec3(0.040, 0.036, 0.035), vec3(0.52, 0.47, 0.42), jour), mix(vec3(0.20, 0.185, 0.17), vec3(0.74, 0.70, 0.65), jour), vie);
      fu += vec3(1.0, 0.34, 0.06) * exp(-age * 1.5) * (0.30 + 0.75 * smoothstep(0.55, 0.05, df));
      sur(c, fu, af * 0.95);
    }
    // La boule de feu.
    float rb = taille * (0.42 + 0.78 * (1.0 - exp(-age * 8.0)));
    float db = bouffee(e / rb, rb, h.yx - vec2(0.0, age * 0.05));
    float tb = clamp(db * 0.95 * exp(-age * 1.35) + 0.34 * exp(-age * 5.0), 0.0, 1.0) * smoothstep(1.7, 0.6, age) * step(0.0, db);
    sur(c, feu(tb), smoothstep(0.05, 0.34, tb));
    c.rgb += feu(tb) * tb * 0.45;
    // L'éclat éclaire le terrain alentour.
    c.rgb += (s * 1.2 + 0.05) * vec3(1.0, 0.62, 0.27) * exp(-carre(d / (taille * 2.0))) * exp(-age * 3.2) * 1.25 + vec3(1.0, 0.86, 0.62) * exp(-carre(d / (taille * 0.55))) * exp(-age * 11.0) * 1.2;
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
  float m3 = D(p, 0.95, vec2(g * 4.0, g), 1.6).r - 0.5;
  float axe = q.y + m1 * 0.75;
  // En amont, tout sort d'une bouche ronde ; en aval, la coulée s'étale.
  float lit = 1.0 - length(vec2(min(q.x + 0.70, 0.0) * 1.1, axe)) / large;
  float bout = smoothstep(1.16, 0.70, q.x + m1 * 0.9 + abs(q.y) * 0.25);
  float large_ = min(lit, bout * 1.2 - 0.2) + m3 * 0.50;
  float forme = large_ + m2 * 0.16;
  float chenal = exp(-carre((axe + m3 * 0.22) / (large * 0.26))) * smoothstep(0.95, -0.55, q.x);
  float a = smoothstep(0.0, 0.09, forme);
  // Autour, le sol roussit et rougeoie.
  float pres_ = smoothstep(-0.55, 0.02, large_);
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
  float chaleur = smoothstep(1.0, -0.85, q.x) * 0.30 + smoothstep(0.05, 0.8, forme) * 0.14 + chenal * 0.17 + 0.05;
  float lave = smoothstep(0.76 - chaleur, 1.12 - chaleur * 0.8, fente);
  float pouls = 0.86 + 0.14 * sin(t * 0.9 + k1.r * 12.0);
  float jour = B(q1 + JOUR * 0.03, 1.35, vec2(0.4, g)).g - B(q1, 1.35, vec2(0.4, g)).g;
  vec3 croute = vec3(0.115, 0.090, 0.085) * (0.45 + 1.1 * k2.g - jour * 3.0);
  vec3 coul = mix(max(croute, vec3(0.02)), feu(0.32 + lave * 0.66 * pouls), smoothstep(0.02, 0.40, lave));
  // La coulée est épaisse : bourrelet éclairé au nord-ouest, front sombre au sud-est, et le feu au ras du sol.
  float bourre = smoothstep(0.34, 0.02, forme) * a;
  vec2 nb = normalize(vec2(B(p + vec2(0.03, 0.0), 0.34, vec2(g, g * 2.0)).r - B(p - vec2(0.03, 0.0), 0.34, vec2(g, g * 2.0)).r, B(p + vec2(0.0, 0.03), 0.34, vec2(g, g * 2.0)).r - B(p - vec2(0.0, 0.03), 0.34, vec2(g, g * 2.0)).r) + vec2(-dir.y, dir.x) * sign(q.y) * 0.05 + 1e-4);
  coul *= 1.0 + bourre * (0.55 * dot(nb, JOUR) - 0.10);
  sur(c, coul, a);
  c.rgb += vec3(1.0, 0.36, 0.06) * lave * a * 0.34 * pouls;
  float lisere = exp(-carre((forme - 0.035) / 0.040)) * smoothstep(0.40, 0.72, k1.a);
  c.rgb += feu(0.62) * lisere * 0.62 * pouls;
  c.rgb += sol(vec2(0.0)) * vec3(1.0, 0.42, 0.10) * carre(smoothstep(-0.80, 0.0, large_)) * (1.0 - a) * 0.24 * pouls;
  // La bouche.
  vec2 eb = vec2(q.x + 0.70, axe);
  float re = length(eb) + m3 * 0.10;
  float levre = exp(-carre((re - 0.185) / 0.040));
  sur(c, vec3(0.075, 0.055, 0.050) * (1.0 + 2.6 * max(0.0, dot(normalize(eb.x * dir + eb.y * vec2(-dir.y, dir.x) + 1e-4), JOUR))), levre * 0.86 * smoothstep(0.16, -0.10, eb.x));
  float puits = smoothstep(0.165, 0.105, re);
  sur(c, feu(0.50 + 0.46 * smoothstep(0.20, 0.75, k2.b * 0.6 + k1.b * 0.4) + 0.05 * sin(t * 2.3)), puits);
  c.rgb += vec3(1.0, 0.42, 0.09) * exp(-re * re * 11.0) * 0.36 * (0.88 + 0.12 * sin(t * 2.3));
  float va = B(p, 0.5, vec2(g) - VENT * t * 0.022).g;
  sur(c, vec3(0.34, 0.29, 0.27), smoothstep(0.50, 0.95, va) * smoothstep(1.25, 0.4, r) * 0.26);
  // Où elle touche l'eau, la mer bout : une vapeur blanche monte et part au vent.
  float bout_ = 0.0;
  for (int k = 0; k < 4; k++) { vec2 a4 = p - normalize(VENT) * float(k) * 0.16; bout_ += smoothstep(0.30, 0.75, liquide(a4)) * smoothstep(1.15, 0.45, length(a4)) * (1.0 - float(k) * 0.22); }
  float ve = volute(p * 1.6, VENT * t * 0.020, g), vel = volute(p * 1.6 + JOUR * 0.11, VENT * t * 0.020, g);
  sur(c, mix(vec3(0.58, 0.60, 0.62), vec3(0.97, 0.97, 0.96), clamp(0.5 + (ve - vel) * 2.6, 0.0, 1.0)), (1.0 - exp(-max(0.0, bout_ * (ve * 2.6 - 0.95)) * 0.95)) * 0.86);
  return c;
}`;

const INONDATION = `
/** La crue : la hauteur d'eau. Elle vient des rivières voisines, prend les creux et contourne ce qui est accidenté. */
float crue(vec2 p, float t, float g, float rude) {
  float voisin = textureLod(uMatiere, (uVue.xy + (uCentre.xy + p * R) / uVue.z) / vec2(4800.0, 3000.0), 4.6).r;
  float b = (D(p, 0.17, vec2(g, g * 3.0), 3.0).r - 0.5) * 1.70 + (D(p, 0.52, vec2(g * 2.0, g), 2.0).r - 0.5) * 0.30;
  return 0.80 + 0.018 * sin(t * 0.35) - length(p) * (0.80 - 0.60 * smoothstep(0.02, 0.30, voisin)) + b + smoothstep(0.02, 0.45, voisin) * 0.55 - rude;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float terre = 1.0 - smoothstep(0.30, 0.70, liquide(p));
  vec4 pa = terroir(vec2(0.0), 24.0);
  float rude = smoothstep(0.080, 0.200, pa.a) * 0.24;
  float f = crue(p, t, g, rude);
  vec3 s = sol(vec2(0.0));
  // La terre détrempée borde l'eau, plus sombre à mesure qu'on approche.
  sur(c, s * vec3(0.52, 0.50, 0.48), smoothstep(-0.34, 0.0, f) * terre * 0.80);
  float a = (0.42 * smoothstep(-0.010, 0.022, f) + 0.58 * smoothstep(0.0, 0.17, f)) * terre;
  if (a > 0.0) {
    float fond = smoothstep(0.05, 0.75, f);
    vec4 v1 = textureLod(uVagues, p * 0.30 + vec2(g, 0.0) + vec2(0.010, 0.005) * t, niveau(0.30) + 1.3), v2 = textureLod(uVagues, p * 0.72 + vec2(0.3, g) + vec2(-0.010, 0.014) * t, niveau(0.72) + 1.6);
    vec2 n = (v1.xy * 0.60 + v2.xy * 0.40 - 0.5) * 2.0;
    // La boue suit le courant en longues traînées ; au bord, on voit encore l'herbe et les arbres noyés.
    vec2 dir = tour(g * 6.283) * vec2(1.0, 0.0);
    vec2 q = vec2(dot(p, dir) * 0.45 - t * 0.016, dot(p, vec2(-dir.y, dir.x)));
    float limon = volute(q * 1.5 + n * 0.02, vec2(0.0), g) * 0.72 + D(q + n * 0.03, 1.10, vec2(g * 4.0, g), 1.4).r * 0.28;
    vec3 eau = mix(mix(vec3(0.480, 0.545, 0.480), vec3(0.300, 0.420, 0.405), fond), vec3(0.545, 0.480, 0.350), smoothstep(0.40, 0.68, limon) * (0.72 - fond * 0.30));
    // La boue a la couleur du pays : brune ici, rouge ou grise ailleurs.
    vec3 pays = vec3(pa.r, min(pa.g, pa.r * 0.90), min(pa.b, pa.r * 0.86 + 0.05));
    pays *= 0.40 / max(dot(pays, LUM), 0.08);
    eau = mix(eau, min(pays, vec3(0.62)) * mix(1.18, 0.92, fond), 0.28);
    vec3 noye = sol(n * 0.022) * vec3(0.66, 0.74, 0.66) + vec3(0.035, 0.050, 0.040);
    vec3 coul = mix(noye, eau, 0.52 + 0.44 * smoothstep(0.02, 0.34, f));
    coul *= 1.0 + dot(n, JOUR) * 0.12;
    coul += vec3(0.75, 0.88, 0.92) * pow(max(0.0, dot(normalize(vec3(n * 1.5, 1.0)), normalize(vec3(-0.42, -0.56, 1.0)))), 70.0) * 0.13;
    // La cime des plus grands arbres dépasse encore.
    float cime = smoothstep(0.02, 0.10, s.g - max(s.r, s.b)) * smoothstep(0.24, 0.12, dot(s, LUM)) * smoothstep(0.42, 0.10, f);
    coul = mix(coul, s * 0.9, cime * 0.80);
    sur(c, coul, a * 0.98);
  }
  // Au large ou dans le lit, la crue se voit à la boue qu'elle charrie.
  float bou = volute(p * 1.1, normalize(VENT) * t * 0.004, g);
  sur(c, mix(vec3(0.300, 0.330, 0.255), vec3(0.500, 0.445, 0.320), smoothstep(0.40, 0.68, bou)), (1.0 - terre) * smoothstep(1.55, 0.35, r + (0.5 - bou) * 1.6) * 0.72);
  // L'écume : un liseré irrégulier au bord, puis une vague qui avance et recule derrière lui.
  float dentelle = D(p, 1.25, vec2(g, 0.4) + vec2(0.006, 0.004) * t, 0.8).a;
  float bord = exp(-carre((f - 0.018) / 0.016)) * smoothstep(0.46, 0.72, dentelle);
  float cr = 0.105 + 0.035 * sin(t * 0.8 + D(p, 0.5, vec2(g), 2.0).r * 14.0);
  float vague = exp(-carre((f - cr) / 0.016)) * smoothstep(0.46, 0.70, dentelle);
  sur(c, vec3(0.90, 0.94, 0.92), (bord * 0.66 + vague * 0.36) * terre);
  // Des troncs et des débris descendent le courant.
  float e = clamp(R / 60.0, 0.8, 2.4);
  vec2 dir2 = tour(g * 6.283) * vec2(1.0, 0.0);
  vec2 ce = (p * R - dir2 * t * 3.2 * e) / (17.0 * e);
  vec3 h = vec3(hasard2(ce), hasard(ce + 50.0));
  vec2 x = tour(h.x * 6.0 + sin(t * 0.3 + h.y * 9.0) * 0.4) * ((fract(ce) - 0.25 - h.xy * 0.5) * 17.0);
  float tronc = smoothstep(1.3, 0.7, max(abs(x.y) / 0.62, abs(x.x) / (1.8 + h.x * 1.6)));
  sur(c, mix(vec3(0.085, 0.060, 0.038), vec3(0.42, 0.33, 0.22), smoothstep(0.3, -0.5, x.y)), tronc * step(0.72, h.z) * smoothstep(0.08, 0.20, f) * terre * 0.92);
  return c;
}`;

const EBOULEMENT = LOIN + BOUFFEE + `
/** Des blocs : chaque cellule porte une pierre taillée, éclairée du nord-ouest, avec son ombre. */
vec4 blocs(vec2 p, float n, float plein, float g, vec3 teinte) {
  vec2 q = p * n, i = floor(q);
  vec4 s = vec4(0.0);
  float flou = max(0.03, 1.1 * n / R);
  for (int passe = 0; passe < 2; passe++) for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 k = i + vec2(x, y);
    vec3 h = vec3(hasard2(k + floor(g * 300.0)), hasard(k + 77.0));
    if (h.z > plein) continue;
    float t = 0.13 + 0.50 * h.x * h.x;
    vec2 e = q - k - 0.5 - (h.xy - 0.5) * (1.0 - t);
    if (passe == 0) { sur(s, vec3(0.0), smoothstep(t * 1.25, t * 0.55, length(e - vec2(0.42, 0.56) * t)) * 0.74); continue; }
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
    float jour = 0.46 + 0.74 * dot(face * m, JOUR) * (1.0 - haut) + 0.16 * haut;
    sur(s, min(teinte * (0.26 + 1.18 * clamp(jour, 0.0, 1.0)) * (0.80 + 0.40 * fract(h.y * 9.0)), vec3(0.96)), pl);
  }
  return s;
}
/** Le relief : la niche et son couloir creusés en haut, puis la coulée qui s'étale en lobes. f : l'étendue du dépôt (0 au bord). */
float relief(vec2 p, vec2 dir, float g, out float f, out float nu) {
  vec2 w = D(p, 0.26, vec2(g * 2.0, g), 2.6).ra - vec2(0.5, 0.4);
  vec2 v = D(p, 0.90, vec2(g, g * 3.0), 1.2).ra - vec2(0.5, 0.4);
  vec2 q = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x))) + w * vec2(0.45, 0.60) + v * vec2(0.06, 0.09);
  // La niche : une cuillère mordue dans la pente, suivie d'un couloir.
  float bol = 1.0 - length((q - vec2(-0.92, 0.0)) * vec2(1.70, 1.45));
  float couloir = 0.24 - abs(q.y) - 0.8 * max(q.x + 0.05, 0.0) - 0.8 * max(-0.95 - q.x, 0.0);
  nu = max(bol * 0.62, couloir);
  float creux = smoothstep(0.0, 0.075, nu) * 0.125 + clamp(nu, 0.0, 0.45) * 0.20 + sin(nu * 30.0 + v.x * 5.0) * 0.010 * smoothstep(0.05, 0.12, nu);
  // Le dépôt : serré à la sortie du couloir, large au pied, son front avance par lobes.
  float large = 0.20 + 0.86 * smoothstep(-0.55, 0.70, q.x);
  float front = 1.10 + 0.15 * sin(q.y * 6.5 + g * 30.0) + 0.09 * sin(q.y * 13.0 + g * 70.0);
  float fl = 1.0 - carre(q.y / large), fa = min((q.x + 0.66) / 0.55, (front - q.x - q.y * q.y * 0.34) / 0.46);
  float mi = clamp(0.5 + (fa - fl) / 0.50, 0.0, 1.0);
  f = min(mix(fa, fl, mi) - 0.25 * mi * (1.0 - mi), 1.0);
  float sil = D(vec2(q.x * 0.40, q.y * 1.35), 0.75, vec2(g), 1.1).r - 0.5;
  float ride = sin((q.x + q.y * q.y * 0.55) * 16.0 + v.x * 7.0) * smoothstep(-0.1, 0.6, q.x);
  float sus = smoothstep(0.0, 0.20, f);
  return sus * (0.085 + 0.080 * clamp(f, 0.0, 1.0) + sil * 0.110 + ride * 0.016 + v.y * 0.045) - creux * (1.0 - sus);
}
/** Des troncs arrachés, couchés pêle-mêle dans la coulée. */
vec4 troncs(vec2 p, float n, float plein, float g) {
  vec2 q = p * n, i = floor(q);
  vec4 s = vec4(0.0);
  int un = int(min(uMarge * 100.0, 1.0));
  for (int y = -1; y <= un; y++) for (int x = -1; x <= un; x++) {
    vec2 k = i + vec2(x, y);
    vec3 h = vec3(hasard2(k + floor(g * 500.0) + 40.0), hasard(k + 13.0));
    if (h.z > plein) continue;
    vec2 e = tour(h.x * 6.283) * (q - k - 0.5 - (h.xy - 0.5) * 0.5);
    float lo_ = 0.34 + 0.30 * h.y, ep = 0.045 + 0.030 * h.x;
    vec2 eo = tour(h.x * 6.283) * (q - k - 0.5 - (h.xy - 0.5) * 0.5 - vec2(0.05, 0.07));
    sur(s, vec3(0.0), smoothstep(ep * 1.8, ep * 0.6, length(vec2(max(abs(eo.x) - lo_, 0.0), eo.y))) * 0.55);
    float d = length(vec2(max(abs(e.x) - lo_, 0.0), e.y)) - ep * (1.0 - 0.45 * (e.x / lo_));
    vec2 nj = tour(h.x * 6.283) * JOUR;
    sur(s, mix(vec3(0.115, 0.080, 0.052), vec3(0.62, 0.50, 0.36), smoothstep(-ep, ep, e.y * sign(nj.y))), smoothstep(0.02, -0.02, d));
  }
  return s;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float lo = loin(), mer = auLarge();
  float eau = max(smoothstep(0.35, 0.75, liquide(p)), mer * smoothstep(0.25, 0.45, textureLod(uMatiere, (uVue.xy + (uCentre.xy + p * R) / uVue.z) / vec2(4800.0, 3000.0), 4.0).r)), terre = 1.0 - eau;
  vec2 dir = normalize(vec2(cos(g * 6.283) * 0.8, 0.75));
  vec2 q = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x)));
  vec3 s = sol(vec2(0.0));
  vec4 pa = terroir(vec2(0.0), 26.0);
  float clair = dot(pa.rgb, LUM), vert = smoothstep(0.02, 0.10, pa.g - max(pa.r, pa.b));
  // La roche fraîche a la teinte du pays, délavée ; la terre remuée est plus brune et plus sombre.
  vec3 pays = mix(vec3(pa.r, min(pa.g, pa.r * 0.84), min(pa.b, pa.r * 0.76 + 0.05)), vec3(0.50, 0.44, 0.38), mer);
  vec3 roche = mix(vec3(0.60, 0.545, 0.485), pays * (0.55 / max(dot(pays, LUM), 0.08)), 0.42) * mix(1.20, 0.86, smoothstep(0.34, 0.56, clair));
  vec3 terreau = mix(vec3(0.360, 0.255, 0.165), pays * (0.30 / max(dot(pays, LUM), 0.08)), 0.45);
  float f = 0.0, nu = 0.0, f1, n1, h = 0.0, pente = 0.0, cache = 0.0, pas = max(0.026, 1.4 / R) * (1.0 + 0.6 * lo);
  int nr = int(min(uMarge * 100.0, 6.0));
  for (int k = 0; k < nr; k++) {
    float dk = k == 0 ? 0.0 : k == 1 ? pas : float(k - 1) * 0.055;
    float hk = relief(p + JOUR * dk, dir, g, f1, n1);
    if (k == 0) { h = hk; f = f1; nu = n1; }
    else if (k == 1) pente = clamp((h - hk) / pas * 0.80, -1.0, 1.0);
    else cache = max(cache, hk - h - dk * 0.52);
  }
  float ombre = smoothstep(0.0, 0.050, cache);
  float grain = D(p, 2.0, vec2(g), 0.4).a, strie = D(vec2(q.x * 0.28, q.y * 1.30) + D(p, 0.4, vec2(g), 1.5).r * 0.16, 1.0, vec2(g), 0.5).a;
  float dep = smoothstep(0.0, 0.050, f), niche = smoothstep(0.0, 0.040, nu) * (1.0 - dep);
  // Autour : la pente griffée, l'herbe couchée sous la terre projetée.
  sur(c, mix(s, terreau * 1.15, 0.60), smoothstep(-0.36, 0.0, max(f, nu) + (D(p, 1.1, vec2(g), 0.9).a - 0.45) * 0.42) * terre * 0.80);
  // La niche : la roche à vif, en bancs, et des traînées de terre qui descendent.
  vec3 banc = mix(roche * 0.62, roche * 1.12, smoothstep(0.30, 0.70, D(vec2(q.x * 1.1, q.y * 0.55) + (D(p, 0.5, vec2(g), 1.4).ra - 0.5) * 0.30, 0.8, vec2(g, g * 2.0), 1.0).r));
  float coule = D(vec2(q.x * 0.30, q.y * 0.95) + (D(p, 0.45, vec2(g, 0.7), 1.8).ra - 0.5) * 0.22, 0.75, vec2(g * 2.0, g), 1.4).r;
  sur(c, mix(banc * 0.80, terreau * 1.05, smoothstep(0.38, 0.62, coule) * 0.75) * (0.78 + 0.40 * grain), niche * terre);
  // Le dépôt : terre brune et roche broyée, mêlées par la coulée.
  float mele = smoothstep(0.30, 0.62, strie * 0.55 + D(p, 0.8, vec2(g * 3.0, g), 1.0).r * 0.45);
  sur(c, mix(terreau, roche * 0.88, mele) * (0.70 + 0.60 * grain), dep * terre * 0.98);
  float corps = max(dep, niche) * terre;
  float portee = smoothstep(-0.30, 0.0, max(f, nu)) * terre;
  sur(c, min(roche * mix(1.55, 1.30, niche) + 0.08, vec3(0.96)), max(pente, 0.0) * portee * mix(0.66, 0.48, niche));
  sur(c, vec3(0.050, 0.038, 0.036), max(-pente, 0.0) * portee * 0.68);
  // Des blocs, surtout au pied ; entre eux, on voit la terre.
  float bas = smoothstep(-0.5, 0.8, q.x);
  float dedans = smoothstep(-0.06, 0.10, f + (hasard(floor(p * 5.3)) - 0.60) * 0.30);
  // Quatre tailles, une seule boucle ; la plus grosse ne sert que de loin.
  vec4 bb[4] = vec4[4](vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0));
  int nt = int(min(uMarge * 100.0, lo > 0.02 ? 4.0 : 3.0));
  for (int k = 0; k < nt; k++) {
    vec4 ta = k == 0 ? vec4(12.0, 0.30, 0.0, 0.0) : k == 1 ? vec4(6.0, 0.10 + 0.24 * bas, 0.4, 0.31) : k == 2 ? vec4(3.1, 0.03 + 0.30 * bas, 0.9, 0.77) : vec4(2.1, 0.06 + 0.30 * bas, 0.2, 0.19);
    vec3 te = k == 0 ? mix(terreau * 1.5, roche, 0.55) : roche * (k == 1 ? 1.04 : k == 2 ? 1.12 : 1.22);
    bb[k] = blocs(p + ta.w, ta.x, ta.y, g + ta.z, te);
  }
  vec4 b1 = bb[0], b2 = bb[1], b3 = bb[2];
  float m1 = dedans * terre * (1.0 - 0.6 * lo), m2 = dedans * mix(1.0, 0.72, eau), m3 = dedans * mix(1.0, 0.92, eau);
  c = b1 * m1 + c * (1.0 - b1.a * m1);
  if (vert > 0.05) {
    float mt = smoothstep(-0.10, 0.06, f) * vert * terre;
    vec4 tr = troncs(p + 0.13, 4.6, 0.46, g);
    c = tr * mt + c * (1.0 - tr.a * mt);
  }
  // Dans l'eau, les gros blocs dépassent, cernés d'écume et de vase : on voit encore que ça bloque.
  if (eau > 0.01) {
    float remous = smoothstep(-0.55, 0.75, f + (D(p, 0.5, vec2(g), 1.6).r - 0.5) * 0.9) * eau;
    sur(c, s * 0.55 + vec3(0.160, 0.185, 0.155), remous * 0.80);
    float ecume = D(p, 1.1, vec2(g, 0.4) + vec2(0.010, 0.006) * t, 0.6).a;
    float autour = max(smoothstep(0.03, 0.40, b3.a) * m3, smoothstep(0.03, 0.40, b2.a) * m2 * 0.8);
    sur(c, vec3(0.90, 0.95, 0.95), max(autour, exp(-carre((f - 0.02) / 0.07)) * (1.0 - mer)) * smoothstep(0.34, 0.62, ecume) * eau * 0.66);
  }
  c = b2 * m2 + c * (1.0 - b2.a * m2);
  c = b3 * m3 + c * (1.0 - b3.a * m3);
  // De loin, quelques rochers énormes portent l'image à eux seuls.
  if (lo > 0.02) {
    vec4 b4 = bb[3];
    float m4 = smoothstep(0.02, 0.16, f) * lo;
    c = b4 * m4 + c * (1.0 - b4.a * m4);
  }
  // L'ombre du relief passe sur les blocs aussi.
  sur(c, vec3(0.030, 0.026, 0.034), ombre * terre * smoothstep(-0.50, -0.10, max(f, nu)) * 0.66);
  // Toutes les six secondes, une nouvelle coulée dévale dans sa poussière.
  float n = floor(t / 6.0), age = fract(t / 6.0) * 6.0;
  // Sa nuée roule devant elle, gonfle au pied puis se couche sous le vent ; en mer, ce sont des gerbes.
  vec2 travers = vec2(-dir.y, dir.x);
  vec3 sable = min(mix(roche, vec3(0.74, 0.62, 0.47), 0.55) * 1.26, vec3(0.93));
  for (int k = 0; k < 9; k++) {
    vec2 h = hasard2(vec2(float(k) + 3.0, n + floor(g * 700.0)));
    float ne = float(k) * 0.22, vie = clamp((age - ne) / (2.9 + 0.3 * h.x), 0.0, 1.0);
    float x = -0.95 + 1.85 * smoothstep(0.0, 2.6, ne + 0.35 + min(vie, 0.12) * 2.0);
    vec2 e = p - dir * x - travers * ((hasard(vec2(n, 5.0)) - 0.5) * 0.7 * smoothstep(-0.8, 0.8, x) + (h.y - 0.5) * (0.30 + 0.75 * smoothstep(-0.8, 0.8, x))) - normalize(VENT) * vie * 0.62;
    float ga = 0.11 + 0.09 * smoothstep(-0.8, 0.8, x) + 0.26 * pow(vie, 0.65);
    rouler(c, e, ga, smoothstep(0.0, 0.10, vie) * smoothstep(1.0, 0.25, vie) * 0.80, h + vec2(0.0, vie * 0.05), mix(sable * 0.40, vec3(0.50, 0.58, 0.62), mer), mix(sable, vec3(0.97, 0.99, 1.0), mer), 0.0);
  }
  return c;
}`;

const SEISME = LOIN + BOUFFEE + `
/** Les déchirures, en échelon : la grande, puis cinq plus courtes. Leur centre, leur demi-longueur, leur demi-largeur. */
const vec4 FENTES[6] = vec4[6](vec4(0.0, 0.0, 1.42, 0.230), vec4(-0.66, 0.50, 0.66, 0.085), vec4(0.70, -0.52, 0.62, 0.080), vec4(0.86, 0.36, 0.40, 0.045), vec4(-0.90, -0.34, 0.42, 0.045), vec4(0.10, 0.92, 0.46, 0.036));
const float BIAIS[6] = float[6](0.0, 0.26, 0.22, -0.20, 0.34, 0.10);
/** Les méandres d'une déchirure : des courbes pures, qu'un bruit étiré rendrait carrées. */
vec2 plier(vec2 q, float g) {
  float a = g * 40.0;
  return q + vec2(0.05 * sin(q.y * 4.1 + a), 0.150 * sin(q.x * 2.1 + a) + 0.075 * sin(q.x * 4.7 + a * 1.7 + q.y * 1.2) + 0.034 * sin(q.x * 10.3 + a * 2.3 - q.y * 2.0));
}
/** Le relief : un bourrelet au bord des déchirures, des gradins où le pays s'est affaissé ; fond : la profondeur. */
float relief(vec2 p, vec2 axe, float g, float lo, out float fond) {
  vec2 v = D(p, 0.85, vec2(g * 2.0, g), 0.9).ra - vec2(0.5, 0.4);
  float eb = D(p, 1.7, vec2(g, g * 4.0), 1.1).a - 0.4;
  vec2 q = plier(vec2(dot(p, axe), dot(p, vec2(-axe.y, axe.x))), g) + v * vec2(0.02, 0.040);
  float levre = 0.0;
  fond = 0.0;
  int nb = int(min(uMarge * 100.0, 6.0));
  for (int k = 0; k < nb; k++) {
    vec2 e = tour(BIAIS[k]) * (q - FENTES[k].xy);
    float u = e.x / FENTES[k].z;
    if (abs(u) > 1.15) continue;
    float la = FENTES[k].w * (1.0 + 0.40 * lo) * pow(max(0.0, 1.0 - u * u), 0.75);
    float d = la - abs(e.y) + eb * min(la, 0.10) * 0.42;
    float pr = clamp(d * 1.9, 0.0, la * 1.35);
    fond = max(fond, pr);
    levre = max(levre, la * 0.42 * exp(-max(-d, 0.0) / (0.030 + la * 0.42)) * step(d, 0.0));
  }
  // La paroi descend par paliers.
  float dec = 0.5 * sin(q.x * 3.3 + g * 60.0) + v.x * 0.5;
  float m = fond * 11.0 + dec;
  float palier = (floor(m) + smoothstep(0.30, 1.0, fract(m)) - dec) / 11.0;
  fond = mix(fond, max(palier, 0.0), 0.55 * smoothstep(0.03, 0.10, fond));
  float gradin = (smoothstep(0.012, -0.012, q.y + 0.36 + 0.05 * sin(q.x * 5.0)) + smoothstep(0.012, -0.012, q.y + 0.62 - 0.06 * sin(q.x * 3.7))) * 0.022 * smoothstep(1.25, 0.50, abs(q.x));
  return levre - fond - gradin;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float lo = loin(), mer = auLarge();
  float eau = max(smoothstep(0.35, 0.75, liquide(p)), smoothstep(0.25, 0.45, textureLod(uMatiere, (uVue.xy + (uCentre.xy + p * R) / uVue.z) / vec2(4800.0, 3000.0), 4.0).r)) * mer, terre = 1.0 - eau;
  float zone = smoothstep(1.70, 0.85, r + (D(p, 0.36, vec2(g), 0.8).r - 0.5) * 0.7);
  float ang = g * 6.283;
  vec2 axe = vec2(cos(ang), sin(ang)), perp = vec2(-axe.y, axe.x);
  // Une secousse toutes les six secondes : le sol tremble, une ondulation court dans le pays.
  float age = fract(t / 6.0) * 6.0, force = smoothstep(0.0, 0.08, age) * exp(-age * 1.5);
  vec2 dir = p / max(r, 1e-3);
  float ro = age * 0.62, onde = exp(-carre((r - ro) / 0.16)) * smoothstep(2.4, 0.2, age);
  float rid = sin((r - ro) * 26.0);
  vec2 pp = p + vec2(sin(t * 43.0), cos(t * 37.0)) * force * 1.3 / R + dir * onde * rid * 0.022;
  float x = dot(pp, axe), y = dot(pp, perp);
  // Les deux rives ont glissé l'une contre l'autre.
  vec3 s = sol(pp - p + axe * sign(y) * 0.080 * smoothstep(1.3, 0.2, r) * smoothstep(0.0, 0.22, abs(y)));
  s *= 1.0 + onde * rid * 0.30 * dot(dir, JOUR);
  vec4 pa = terroir(vec2(0.0), 26.0);
  vec3 pays = vec3(pa.r, min(pa.g, pa.r * 0.82), min(pa.b, pa.r * 0.74 + 0.05));
  vec3 argile = mix(vec3(0.60, 0.445, 0.300), pays * (0.47 / max(dot(pays, LUM), 0.08)), 0.45);
  if (terre > 0.01) {
    // Le même relief, relevé sept fois : ici, un pas vers le jour (la pente), puis plus loin (ce qui cache le jour).
    float prof = 0.0, pr1, h = 0.0, pente = 0.0, cache = 0.0, pas = max(0.022, 1.3 / R);
    int nr = int(min(uMarge * 100.0, 7.0));
    for (int k = 0; k < nr; k++) {
      float dk = k == 0 ? 0.0 : k == 1 ? pas : float(k - 1) * 0.042;
      float hk = relief(pp + JOUR * dk, axe, g, lo, pr1);
      if (k == 0) { h = hk; prof = pr1; }
      else if (k == 1) pente = clamp((h - hk) / pas * 0.62, -1.0, 1.0);
      else cache = max(cache, hk - h - dk * 0.62);
    }
    float ombre = smoothstep(0.0, 0.055, cache);
    float fond = prof, dedans = smoothstep(0.004, 0.024, fond);
    // Le pays autour : un peu de poussière retombée, rien de plus.
    sur(c, mix(s, vec3(dot(s, LUM)) * vec3(1.10, 0.98, 0.84), 0.26), zone * terre);
    float nu = smoothstep(-0.020, 0.030, h) * smoothstep(1.6, 0.8, r);
    float grain = D(p, 1.9, vec2(g, g * 2.0), 0.5).a;
    sur(c, argile * (0.72 + 0.50 * grain), nu * terre * 0.86);
    // Les couches du sol : terre noire, argile, ocre pâle, roche sombre au fond.
    float couche = fond * 5.2 + (D(pp, 0.7, vec2(g), 1.4).r - 0.5) * 0.30;
    vec3 roche = mix(argile * 0.52, argile * 1.10, smoothstep(0.04, 0.16, couche));
    roche = mix(roche, argile * vec3(1.32, 1.24, 1.10), smoothstep(0.30, 0.38, couche) * smoothstep(0.56, 0.48, couche));
    roche = mix(roche, argile * vec3(0.66, 0.60, 0.58), smoothstep(0.60, 0.80, couche));
    roche = mix(roche, argile * vec3(0.30, 0.27, 0.27), smoothstep(0.85, 1.30, couche));
    roche *= 0.80 + 0.40 * grain;
    sur(c, roche, dedans * terre);
    sur(c, min(argile * 1.75 + 0.12, vec3(0.98)), max(pente, 0.0) * zone * terre * (0.62 + 0.18 * lo));
    sur(c, vec3(0.055, 0.040, 0.036), max(-pente, 0.0) * zone * terre * 0.66);
    sur(c, vec3(0.040, 0.030, 0.034), ombre * zone * terre * 0.70);
  }
  // En mer, la secousse soulève l'eau : un long bouillon au-dessus de la faille, des trains de houle tout autour.
  if (eau > 0.01) {
    float glace = 0.0;
    for (int k = 0; k < 14; k++) { float a = float(k) * 2.3999632; glace += smoothstep(0.50, 0.70, dot(sol(vec2(cos(a), sin(a)) * 0.95 * sqrt((float(k) + 0.5) / 14.0) - p), LUM)); }
    glace = smoothstep(0.6, 1.8, glace);
    vec2 m = D(p, 0.30, vec2(g, g * 2.0) + vec2(0.004, 0.003) * t, 2.6).ra - vec2(0.5, 0.4);
    vec2 pl = p + JOUR * 0.045;
    float el = length(vec2(x * 0.80, y) + m * 0.34), ell = length(vec2(dot(pl, axe) * 0.80, dot(pl, perp)) + m * 0.34);
    float ho = 0.0, hol = 0.0, crete = 0.0;
    for (int k = 0; k < 4; k++) {
      float ft = fract(t / 9.0 + float(k) * 0.25), rk = 0.16 + ft * 1.45, la = 0.070 + 0.050 * ft + 0.015 * lo;
      float vit = smoothstep(0.0, 0.14, ft) * smoothstep(1.0, 0.40, ft);
      ho += exp(-carre((el - rk) / la)) * vit;
      hol += exp(-carre((ell - rk) / la)) * vit;
      crete += exp(-carre((el - rk) / (la * 0.36))) * vit * smoothstep(0.52, 0.74, D(p, 0.62, vec2(g, float(k) * 0.3) + vec2(0.006, 0.004) * t, 1.4).a + 0.10 * (1.0 - ft));
    }
    float bord_ = smoothstep(1.70, 1.10, r) * eau, pv = clamp((ho - hol) * 1.5, -1.0, 1.0);
    sur(c, sol(vec2(pv) * JOUR * 0.05), zone * eau);
    sur(c, s * vec3(0.18, 0.32, 0.42), max(-pv, 0.0) * bord_ * 0.80);
    sur(c, s * 0.55 + vec3(0.26, 0.50, 0.56), max(pv, 0.0) * bord_ * 0.88);
    sur(c, vec3(0.93, 0.98, 0.99), min(crete, 1.0) * bord_ * 0.80);
    // Le bouillon : l'eau remonte, claire, et mousse en gros bouillons ronds.
    float bouil = 1.0 - 1.4 * glace - length(vec2(x / 1.05, y / 0.32) + m * vec2(0.8, 2.0));
    float mo = D(p + m * 0.10, 0.62, vec2(g * 2.0, g) + vec2(0.012, -0.008) * t, 1.5).g, mol = D(pl + m * 0.10, 0.62, vec2(g * 2.0, g) + vec2(0.012, -0.008) * t, 1.5).g;
    float mousse = D(p + m * 0.06, 1.2, vec2(g, 0.2) - vec2(0.018, 0.012) * t, 0.9).a;
    sur(c, vec3(0.20, 0.53, 0.60), smoothstep(-0.35, 0.60, bouil) * eau * 0.80);
    sur(c, mix(vec3(0.42, 0.66, 0.72), vec3(0.98, 1.0, 1.0), clamp(0.52 + (mo - mol) * 3.2, 0.0, 1.0)), smoothstep(0.44 - 0.12 * force, 0.66 - 0.12 * force, mo + bouil * 0.20) * smoothstep(-0.15, 0.30, bouil) * eau * 0.92);
    sur(c, vec3(0.96, 1.0, 1.0), smoothstep(-0.30, 0.20, bouil) * smoothstep(0.60, 0.74, mousse) * eau * 0.60);
    // Dans la banquise, la glace se déchire : des chenaux d'eau noire, bordés de blocs dressés.
    if (glace > 0.01) {
      vec2 qg = plier(vec2(x, y), g);
      float eg = (D(p, 1.05, vec2(g * 2.0, g), 1.2).a - 0.4) * 0.16;
      float ug = clamp(qg.x / 1.50, -1.0, 1.0), yg = qg.y;
      float dg = 0.200 * (1.0 + 0.3 * lo) * pow(1.0 - ug * ug, 0.75) - abs(yg) + eg;
      float ouv = smoothstep(0.02, 0.10, 1.0 - ug * ug) * glace * eau;
      // Les blocs dressés : une crête blanche cassée, son ombre bleue côté sud-est.
      float dgl = dg + dot(JOUR, perp) * 0.030 * -sign(yg);
      float bl = D(p, 0.62, vec2(g * 3.0, g), 1.2).a, bll = D(p + JOUR * 0.024, 0.62, vec2(g * 3.0, g), 1.2).a;
      float cr = smoothstep(-0.120, -0.055, dg + (bl - 0.45) * 0.16) * ouv;
      sur(c, vec3(0.02, 0.09, 0.17), smoothstep(-0.20, -0.06, dgl) * ouv * 0.55);
      sur(c, mix(vec3(0.52, 0.69, 0.82), vec3(0.98, 1.0, 1.0), clamp(0.66 + (bl - bll) * 3.0 + (yg * dot(JOUR, perp) > 0.0 ? 0.18 : -0.16), 0.0, 1.0)), cr);
      float chenal = smoothstep(-0.012, 0.016, dg) * ouv;
      sur(c, mix(vec3(0.040, 0.190, 0.270), vec3(0.004, 0.036, 0.074), smoothstep(0.0, 0.13, dg)), chenal);
      sur(c, vec3(0.88, 0.96, 1.0), chenal * smoothstep(0.615, 0.650, D(pp + axe * t * 0.004, 0.52, vec2(g, g * 5.0), 1.5).a) * 0.90);
      sur(c, vec3(0.80, 0.94, 0.98), chenal * exp(-carre((dg - 0.020) / 0.014)) * 0.55);
    }
  }
  // La poussière monte des déchirures à chaque secousse, basse et légère, et file sous le vent.
  float nc = floor(t / 6.0);
  for (int k = 0; k < 8; k++) {
    vec2 h = hasard2(vec2(float(k) + 3.0, nc + floor(g * 700.0)));
    vec4 fe = FENTES[k < 5 ? 0 : k - 4];
    float xk = k < 5 ? (float(k) - 2.0) * 0.44 + (h.x - 0.5) * 0.2 : (h.x - 0.5) * 0.4;
    float ne = 0.05 + abs(xk) * 0.40, vie = clamp((age - ne) / (3.6 + 1.0 * h.y), 0.0, 1.0);
    vec2 pied = axe * (fe.x + xk) + perp * (fe.y + (h.y - 0.5) * 0.10);
    float ga = (0.09 + 0.27 * pow(vie, 0.65)) * (k < 5 ? 1.0 : 0.70);
    rouler(c, p - pied - normalize(VENT) * vie * (0.50 + 0.30 * h.y), ga, smoothstep(0.0, 0.10, vie) * smoothstep(1.0, 0.15, vie) * 0.78 * (1.0 - mer), h + vec2(0.0, vie * 0.05), argile * 0.62, min(argile * 1.35 + 0.22, vec3(0.97)), 0.0);
  }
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
  for (int v = 0; v < 2; v++) for (int k = 0; k < 18; k++) {
    float f = float(k) / 17.0;
    vec2 e = p - (v == 0 ? route(tr - f * 10.0, g) : route(-tr * 0.83 + 40.0 + f * 8.5, g + 0.37));
    float l = (v == 0 ? 0.270 : 0.205) * (1.0 - f * 0.45);
    h = max(h, exp(-dot(e, e) / (l * l)) * exp(-f * 4.6));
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
  // La terre retournée est toujours plus sombre qu'un pays clair, plus claire qu'un pays sombre.
  float pays = dot(terroir(vec2(0.0), 14.0).rgb, LUM);
  vec3 terreau = mix(s * 0.8, vec3(0.46, 0.355, 0.245), 0.74) * mix(1.18, 0.62, smoothstep(0.24, 0.52, pays));
  float trace = smoothstep(0.270, 0.140, d0.y) * smoothstep(1.02, 0.35, d0.z);
  sur(c, vec3(0.0), smoothstep(0.34, 0.14, dos(p - vec2(0.045, 0.060), tr, g).y) * smoothstep(1.0, 0.2, d0.z) * 0.50 * zone * terre);
  sur(c, terreau * jour, max(trace * 0.94, smoothstep(0.10, 0.35, d0.x)) * zone * terre);
  // Le milieu du sillon s'est effondré : un creux sombre qui se comble en vieillissant.
  sur(c, terreau * 0.36, smoothstep(0.095, 0.030, d0.y + mottes * 0.05) * smoothstep(0.85, 0.30, d0.z) * smoothstep(0.10, 0.24, d0.z) * 0.72 * zone * terre);
  // La poussière qu'ils soulèvent s'étale derrière eux et dérive.
  float pv = volute(p * 1.5, VENT * t * 0.012, g), pvl = volute(p * 1.5 + JOUR * 0.11, VENT * t * 0.012, g);
  float sou = exp(-carre(d0.y / 0.27)) * smoothstep(1.02, 0.10, d0.z) * zone * terre;
  sur(c, mix(terreau * 1.05, vec3(0.90, 0.82, 0.68), clamp(0.46 + (pv - pvl) * 2.6, 0.0, 1.0)), (1.0 - exp(-max(0.0, sou * (pv * 3.0 - 0.95)) * 1.5)) * 0.72);
  // Dans l'eau, on devine un dos sombre et un sillage d'écume qui s'ouvre derrière lui.
  float eau = (1.0 - terre) * zone;
  if (eau > 0.0) {
    float dent = D(p, 1.05, vec2(g, 0.4) + vec2(0.008, 0.005) * t, 0.7).a;
    sur(c, vec3(0.020, 0.050, 0.075), smoothstep(0.12, 0.60, d0.x) * eau * 0.80);
    float ouvert = 0.075 + 0.17 * d0.z;
    sur(c, vec3(0.88, 0.95, 0.97), (exp(-carre((d0.y - ouvert) / 0.040)) * smoothstep(0.34, 0.62, dent) + smoothstep(ouvert, 0.0, d0.y) * smoothstep(0.52, 0.80, dent) * 0.55) * smoothstep(1.0, 0.25, d0.z) * eau * 0.80);
  }
  // Le sol vibre en cercles autour de la tête.
  vec2 tete = route(tr, g);
  float dt = length(p - tete);
  float rond = pow(0.5 + 0.5 * sin(dt * 40.0 - t * 8.0), 4.0) * smoothstep(0.80, 0.14, dt) * smoothstep(0.10, 0.18, dt);
  sur(c, vec3(0.92, 0.85, 0.72), rond * 0.52 * smoothstep(0.36, 0.66, D(p, 0.9, vec2(g, g * 2.0), 1.0).r) * zone * (1.0 - sort));
  // Il surgit, gueule ouverte, dans une gerbe de terre.
  if (sort > 0.0) {
    float po = nues((p - tete) * 1.6, t, g + n * 0.3), pol = nues((p - tete + JOUR * 0.05) * 1.6, t, g + n * 0.3);
    float gerbe = smoothstep(0.58, 0.20, dt + (po - 0.5) * 0.55) * sort;
    float jg = clamp(0.42 + (po - pol) * 2.2, 0.0, 1.0);
    sur(c, mix(mix(vec3(0.24, 0.185, 0.125), vec3(0.78, 0.66, 0.50), jg), mix(vec3(0.42, 0.56, 0.62), vec3(0.96, 0.98, 0.98), jg), 1.0 - terre), gerbe * 0.94);
    vec4 gu = gueule(p - tete, 0.27 * sort, t, 0.55 + 0.45 * smoothstep(7.8, 8.6, age), g);
    c = gu + c * (1.0 - gu.a);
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
  float eau = smoothstep(0.35, 0.75, liquide(p));
  sur(c, vec3(0.035, 0.025, 0.020), fissure * 0.72 * (1.0 - eau));
  sur(c, vec3(0.88, 0.95, 0.97), smoothstep(1.15, 0.62, r) * smoothstep(0.52, 0.80, D(p - p / max(r, 1e-3) * t * 0.03, 1.15, vec2(g, 0.4), 0.7).a) * eau * 0.72);
  float secousse = pow(0.5 + 0.5 * sin(r * 21.0 - t * 5.0), 6.0) * smoothstep(1.15, 0.5, r) * smoothstep(0.3, 0.5, r);
  sur(c, vec3(0.86, 0.78, 0.63), secousse * 0.26);
  float cour = smoothstep(0.92, 0.50, r + (n - 0.5) * 0.75);
  float jour = clamp(0.45 + (n - nl) * 2.1 + dot(p / max(r, 1e-3), JOUR) * 0.22, 0.0, 1.0);
  sur(c, vec3(0.0), smoothstep(0.98, 0.55, length(p - vec2(0.07, 0.10)) + (n - 0.5) * 0.7) * 0.45);
  sur(c, mix(mix(vec3(0.17, 0.125, 0.085), vec3(0.78, 0.65, 0.48), jour), mix(vec3(0.16, 0.30, 0.38), vec3(0.90, 0.96, 0.98), jour), eau), cour * 0.97);
  // La poussière retombe loin autour, poussée par le vent.
  float pv = volute(p * 1.2, VENT * t * 0.011, g), pvl = volute(p * 1.2 + JOUR * 0.12, VENT * t * 0.011, g);
  vec2 pw = p - normalize(VENT) * 0.28;
  sur(c, mix(mix(vec3(0.42, 0.34, 0.25), vec3(0.90, 0.80, 0.64), clamp(0.46 + (pv - pvl) * 2.6, 0.0, 1.0)), vec3(0.84, 0.91, 0.94), eau), (1.0 - exp(-max(0.0, smoothstep(1.55, 0.45, length(pw)) * (pv * 3.0 - 0.95)) * 1.25)) * mix(0.70, 0.26, eau));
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
  float zone = smoothstep(1.85, 0.40, r + (D(p, 0.25, vec2(g), 1.5).r - 0.5) * 0.7);
  vec3 s = sol(vec2(0.0));
  // Le ciel s'assombrit et bleuit sous l'aurore : le sol n'est plus éclairé que par elle.
  sur(c, s * vec3(0.22, 0.32, 0.46), zone * 0.78);
  vec2 q = tour(0.35 + (g - 0.5) * 0.7) * p;
  // Trois rideaux : un pied lumineux, des rayons qui montent et se fondent, du vert au violet.
  for (int k = 0; k < 3; k++) {
    float f = float(k);
    float x = q.x;
    float pli = (D(vec2(x, f * 0.8), 0.24, vec2(g + f * 0.27, 0.0) + vec2(0.0062, 0.004) * t, 1.5).r - 0.5) * 1.75
              + (D(vec2(x, f * 0.5), 0.75, vec2(g * 2.0, f * 0.3) + vec2(-0.010, 0.006) * t, 1.5).r - 0.5) * 0.34;
    float h = 0.62 - f * 0.50 + pli - q.y;
    float rayon = D(vec2(x + pli * 0.35, 0.0), 1.5, vec2(f * 0.37 + t * 0.012, g + t * 0.004), 0.6).a;
    float fin = D(vec2(x + pli * 0.35, 0.0), 4.0, vec2(f * 0.11 - t * 0.016, g), 0.8).a;
    float haut = 0.42 + 0.85 * smoothstep(0.25, 0.80, rayon);
    float i = smoothstep(-0.085, 0.045, h) * exp(-max(h, 0.0) / haut * 2.3);
    i *= (0.34 + 1.05 * smoothstep(0.26, 0.78, rayon)) * (0.74 + 0.5 * fin);
    // Le long du rideau, la lumière va et vient.
    i *= 0.45 + 0.85 * smoothstep(0.32, 0.66, D(vec2(x, f), 0.35, vec2(g * 3.0, f * 0.4) + vec2(0.020, 0.0) * t, 2.0).r);
    vec3 teinte = mix(vec3(0.14, 1.0, 0.52), vec3(0.16, 0.70, 0.96), smoothstep(0.06, 0.38, h));
    teinte = mix(teinte, vec3(0.70, 0.28, 0.98), smoothstep(0.26, 0.80, h));
    c.rgb += teinte * i * zone * (0.92 - f * 0.14);
    // La lumière tombe sur le relief, en avant du rideau.
    c.rgb += s * vec3(0.12, 0.95, 0.50) * exp(-carre((h + 0.10) / 0.30)) * zone * 0.36;
  }
  return c;
}`;

const IMPACT = LOIN + CRATERE + BOUFFEE + `
/** Les rayons d'éjection : treize langues de terre, chacune sa longueur, qui s'amincissent vers le bout. */
float rayons(vec2 p, float r, float g, float grain, float long_) {
  float a = (atan(p.y, p.x) / 6.28319 + 0.5) * 13.0 + (grain - 0.5) * 0.30;
  float i = floor(a);
  vec2 h = hasard2(vec2(mod(i, 13.0) + 5.0, floor(g * 900.0)));
  float bout = (1.35 + 0.95 * h.y) * long_;
  float la = 0.58 * (1.0 - smoothstep(0.60, bout + 0.15, r));
  return smoothstep(la + 0.05, la * 0.20, abs(a - i - 0.40 - 0.20 * h.x) + (grain - 0.5) * 0.35) * smoothstep(bout, bout * 0.42, r + (grain - 0.5) * 0.5);
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float l = loin(), mer = auLarge();
  // Une mare ou une rivière prise dans le choc s'évapore : seul le large reste de l'eau.
  float eau = max(smoothstep(0.35, 0.75, liquide(p)), smoothstep(0.25, 0.45, textureLod(uMatiere, (uVue.xy + (uCentre.xy + p * R) / uVue.z) / vec2(4800.0, 3000.0), 4.0).r)) * mer, terre = 1.0 - eau;
  vec3 s = sol(vec2(0.0));
  // La terre jetée par le choc : une étoile de longs rayons, pâles au bout, brûlés près du trou.
  float grain = D(p, 1.25, vec2(g), 0.6).a;
  float jet = max(rayons(p, r, g, grain, 1.0), smoothstep(1.30, 0.92, r + (grain - 0.5) * 0.6) * 0.85);
  sur(c, vec3(0.05, 0.04, 0.035), rayons(p - vec2(0.030, 0.045), r, g, grain, 1.0) * terre * 0.45);
  sur(c, mix(s, vec3(0.92, 0.80, 0.64), 0.84) * (0.88 + 0.30 * grain), jet * terre * 0.95);
  float suie = max(rayons(p, r, g + 0.37, grain, 0.60), smoothstep(0.98, 0.72, r + (grain - 0.5) * 0.5));
  sur(c, mix(s, vec3(dot(s, LUM)), 0.7) * vec3(0.27, 0.235, 0.22) + vec3(0.012, 0.009, 0.007), suie * terre * 0.90);
  // Les blocs retombés ont creusé leurs propres trous.
  for (int k = 0; k < 5; k++) {
    vec3 h = alea(float(k) + 4.0);
    float an = (float(k) + h.x * 0.8) * 1.2566;
    cratere(c, p - vec2(cos(an), sin(an)) * (0.92 + h.y * 0.34), 0.070 + h.z * 0.065, h.y, 0.45, terre);
  }
  // Le grand cratère : sa lèvre prend le jour d'un côté, l'ombre de l'autre.
  cratere(c, p, 0.74, g, 0.24, terre);
  float pente = clamp((cuvette(p, 0.74, g) - cuvette(p + JOUR * 0.10, 0.74, g)) * 1.15, -1.0, 1.0) * terre;
  sur(c, vec3(0.97, 0.86, 0.70), max(pente, 0.0) * (0.58 + 0.24 * l));
  sur(c, vec3(0.012, 0.010, 0.014), max(-pente, 0.0) * (0.56 + 0.22 * l));
  // En mer : l'eau creusée bout, et le choc lance ses vagues en cercles.
  if (eau > 0.01) {
    float dent = D(p, 0.80, vec2(g, 0.4) + vec2(0.012, 0.009) * t, 1.6).a, mou = D(p, 0.40, vec2(g), 2.4).r - 0.5;
    vec2 pl = p + JOUR * 0.045;
    float rl = length(pl), ho = 0.0, hol = 0.0, crete = 0.0;
    for (int k = 0; k < 3; k++) {
      float ft = fract(t / 6.5 + float(k) / 3.0), rk = 0.30 + ft * 1.35 + mou * 0.16, la = 0.075 + 0.045 * ft;
      float vit = smoothstep(0.0, 0.12, ft) * smoothstep(1.0, 0.40, ft);
      ho += exp(-carre((r - rk) / la)) * vit;
      hol += exp(-carre((rl - rk) / la)) * vit;
      crete += exp(-carre((r - rk) / (la * 0.36))) * vit * smoothstep(0.46, 0.68, dent + 0.10 * (1.0 - ft));
    }
    float pv = clamp((ho - hol) * 1.5, -1.0, 1.0);
    sur(c, s * 0.42 + vec3(0.010, 0.035, 0.040), smoothstep(1.15, 0.25, r + mou * 0.8) * eau * 0.72);
    sur(c, s * vec3(0.18, 0.32, 0.42), max(-pv, 0.0) * eau * 0.80);
    sur(c, s * 0.55 + vec3(0.26, 0.50, 0.56), max(pv, 0.0) * eau * 0.88);
    sur(c, vec3(0.93, 0.98, 0.99), min(crete, 1.0) * eau * 0.80);
    float mo = D(p, 0.62, vec2(g * 2.0, g) + vec2(0.014, -0.010) * t, 1.4).g, mol = D(pl, 0.62, vec2(g * 2.0, g) + vec2(0.014, -0.010) * t, 1.4).g;
    sur(c, vec3(0.20, 0.53, 0.60), smoothstep(0.62, 0.20, r + mou * 0.5) * eau * 0.80);
    sur(c, mix(vec3(0.42, 0.66, 0.72), vec3(0.98, 1.0, 1.0), clamp(0.54 + (mo - mol) * 3.2, 0.0, 1.0)), smoothstep(0.50, 0.30, r + (mo - 0.5) * 0.55) * eau * 0.94);
    sur(c, mix(vec3(0.16, 0.10, 0.08), vec3(1.0, 0.52, 0.16), exp(-carre(r / 0.17)) * (0.80 + 0.20 * sin(t * 2.3))), smoothstep(0.26, 0.10, r + (dent - 0.5) * 0.4) * eau * 0.92);
    c.rgb += vec3(1.0, 0.40, 0.10) * exp(-carre(r / 0.42)) * 0.20 * eau;
  }
  // Le fond a fondu : une croûte noire, craquelée, et la roche encore blanche dessous.
  float m = (D(p, 0.70, vec2(g * 4.0, g), 1.0).r - 0.5) * 0.34;
  float mare = smoothstep(0.440, 0.350, r + m) * terre;
  float fente = B(p, 1.35, vec2(g * 1.7, g * 2.0) + vec2(0.0012, 0.0008) * t).b * 0.58 + B(p, 2.9, vec2(g)).b * 0.42;
  float coeur = smoothstep(0.50, 0.0, r + m);
  float chaud = max(smoothstep(0.53 - coeur * 0.36, 0.88 - coeur * 0.28, fente), coeur * coeur * l * 0.95) * (0.86 + 0.14 * sin(t * 1.5 + fente * 9.0));
  sur(c, vec3(0.055, 0.040, 0.036) * (0.7 + 0.8 * grain), mare * 0.96);
  sur(c, feu(0.40 + chaud * 0.62), mare * smoothstep(0.02, 0.30, chaud));
  c.rgb += vec3(1.0, 0.36, 0.07) * (chaud * mare * 0.32 + exp(-carre(r / 0.50)) * (0.36 + 0.26 * l) * (0.88 + 0.12 * sin(t * 2.1))) * terre;
  // Une colonne lourde en sort sans arrêt, rougie du dedans, et part au vent ; en mer, c'est de la vapeur.
  vec2 vf = normalize(VENT);
  for (int k = 0; k < 8; k++) {
    float tt = t / 7.6 + float(k) / 8.0;
    float cycle = floor(tt), vie = fract(tt);
    vec2 h0 = hasard2(vec2(float(k) + 15.0, cycle + floor(g * 900.0)));
    vec2 e = p - (h0 - 0.5) * (0.20 + 0.22 * vie) - vf * (0.14 + vie * 1.62);
    vec3 ombre = mix(mix(vec3(0.040, 0.034, 0.034), vec3(0.200, 0.185, 0.175), vie), mix(vec3(0.42, 0.47, 0.50), vec3(0.56, 0.61, 0.64), vie), mer);
    vec3 clair = mix(mix(vec3(0.50, 0.44, 0.40), vec3(0.84, 0.79, 0.73), vie), vec3(0.97, 0.99, 1.0), mer);
    rouler(c, e, 0.13 + 0.42 * pow(vie, 0.72), smoothstep(0.0, 0.10, vie) * smoothstep(1.0, 0.46, vie) * 0.94, h0 + vec2(0.0, vie * 0.05), ombre, clair, exp(-vie * 7.0) * 1.1);
  }
  return c;
}`;

const RADIATION = LOIN + `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float lo = loin();
  // Un lac pris dans la zone s'est asséché : verdi, il passerait pour de l'acide. Seul le large reste de l'eau.
  float terre = 1.0 - auLarge() * max(smoothstep(0.35, 0.75, liquide(p)), smoothstep(0.25, 0.45, textureLod(uMatiere, (uVue.xy + (uCentre.xy + p * R) / uVue.z) / vec2(4800.0, 3000.0), 4.0).r));
  float n = D(p, 0.30, vec2(g * 2.0, g), 0.8).r;
  float zone = smoothstep(1.70, 0.30, r + (n - 0.5) * 0.95);
  // L'air tremble au-dessus du sol chaud.
  vec2 air = (textureLod(uVagues, p * 0.80 + vec2(0.018, -0.030) * t, niveau(0.80) + 1.2).xy - 0.5) * 2.0;
  vec3 s = sol(air * 0.016 * zone);
  float lum = dot(s, LUM);
  // À la lisière, la vie recule : l'herbe et les arbres roussissent avant de tomber en cendre.
  vec4 pa = terroir(vec2(0.0), 14.0);
  float vert = smoothstep(0.0, 0.10, pa.g - max(pa.r, pa.b));
  sur(c, mix(s, vec3(0.34, 0.205, 0.090) * (0.55 + 1.3 * lum), 0.80), smoothstep(0.02, 0.22, zone) * smoothstep(0.66, 0.36, zone) * terre * mix(0.30, 0.88, vert));
  // Au centre, la terre morte : grise, pâle par plaques, le relief et les troncs noircis restent.
  float mort = D(tour(0.6) * p, 0.95, vec2(g, g * 3.0), 1.3).r * 0.55 + D(p, 0.42, vec2(g * 2.0, g), 1.4).r * 0.45;
  vec3 cendre = min(vec3(lum) * vec3(1.16, 1.12, 1.02) + vec3(0.130, 0.126, 0.108), vec3(0.62, 0.61, 0.56) + 0.12 * lum);
  cendre *= mix(1.0, 0.52, smoothstep(0.42, 0.66, mort) * smoothstep(0.15, 0.75, zone));
  // Le sol le plus touché a vitrifié : une croûte sombre, à reflets, sans bord franc.
  float verre = smoothstep(0.95, 0.10, r + (mort - 0.5) * 1.5) * terre;
  cendre = mix(cendre, vec3(0.085, 0.092, 0.082) + s * 0.26, verre * 0.84);
  // Sur l'eau, plus rien ne bouge : une eau éteinte.
  vec3 morte = vec3(lum) * vec3(0.62, 0.74, 0.72) + vec3(0.035, 0.050, 0.045);
  sur(c, mix(mix(s, morte, 0.80), mix(s, cendre, 0.94), terre), mix(smoothstep(0.10, 0.75, zone), smoothstep(0.26, 0.52, zone + (mort - 0.5) * 0.35), terre) * 0.94);
  // Des débris irradiés, à demi enfouis : un éclat pâle, un halo qui bat, chacun à son rythme.
  float champ = 0.0;
  for (int k = 0; k < 9; k++) {
    vec3 h = alea(float(k) + 21.0);
    float an = float(k) * 2.39996 + g * 6.283, rk = 0.16 + 0.27 * sqrt(float(k)) + 0.10 * (h.x - 0.5);
    vec2 e = p - vec2(cos(an), sin(an)) * rk;
    float bat = 0.62 + 0.38 * sin(t * (0.8 + h.y * 0.9) + h.z * 6.283), ta = (0.040 + 0.034 * h.y) * (1.0 + 0.55 * lo), d2 = dot(e, e);
    champ += exp(-d2 / 0.085) * (0.55 + 0.45 * bat);
    sur(c, vec3(0.030, 0.032, 0.028), exp(-d2 / carre(ta * 2.0)) * 0.80 * mix(0.35, 1.0, terre));
    float ecl = length(tour(h.x * 6.283) * e * vec2(1.0, 1.7)) / ta + (D(p, 2.2, h.xy, 0.5).a - 0.4) * 1.1;
    sur(c, mix(vec3(0.40, 0.50, 0.16), vec3(0.95, 1.0, 0.74), smoothstep(0.85, 0.10, ecl)), smoothstep(0.95, 0.60, ecl) * terre * (0.55 + 0.45 * bat));
    c.rgb += vec3(0.66, 0.92, 0.32) * (exp(-d2 / carre(ta * 1.1)) * 0.42 + exp(-d2 / carre(ta * 3.6)) * 0.30) * bat;
  }
  // Une lueur rase, sans contour, flotte sur tout le champ et respire.
  float br = volute(p * 1.15, VENT * t * 0.0060, g), brl = volute(p * 1.15 + JOUR * 0.10, VENT * t * 0.0060, g);
  float brume = smoothstep(0.30, 0.72, br) * min(champ, 1.25) * smoothstep(1.55, 0.40, r);
  sur(c, mix(vec3(0.30, 0.35, 0.20), vec3(0.80, 0.88, 0.58), clamp(0.46 + (br - brl) * 2.8, 0.0, 1.0)), brume * 0.40);
  c.rgb += (s * 0.7 + 0.10) * vec3(0.50, 0.86, 0.22) * min(champ, 1.5) * (0.24 + 0.20 * lo) * (0.88 + 0.12 * sin(t * 0.9 + g * 20.0));
  // Des particules crépitent partout.
  float e = clamp(R / 60.0, 0.8, 2.2);
  for (int k = 0; k < 3; k++) {
    float pas = (9.0 + float(k) * 5.0) * e;
    vec2 ce = (p * R + vec2(sin(t * 0.7 + float(k)) * 2.0, t * (4.0 + float(k) * 3.0)) * e) / pas + float(k) * 9.3;
    vec3 h = vec3(hasard2(ce), hasard(ce + 33.0));
    float vie = fract(t * (0.40 + h.x * 0.55) + h.z);
    float x = length((fract(ce) - 0.2 - h.xy * 0.6) * pas) / e;
    c.rgb += vec3(0.86, 1.0, 0.56) * (smoothstep(1.0, 0.25, x) + 0.16 * exp(-x * 0.6)) * step(0.60, h.z) * smoothstep(0.0, 0.10, vie) * smoothstep(0.70, 0.25, vie) * smoothstep(1.30, 0.25, r) * 0.85;
  }
  return c;
}`;

const PLUIE = GOUTTES + `
float averse(vec2 p, float t, float g) {
  vec2 q = p - VENT * t * 0.012;
  float tours = D(q, 0.24, vec2(g * 2.0, g) + vec2(0.0, 0.0012) * t, 1.3).g * 0.60 + D(tour(0.8) * q, 0.58, vec2(g, g * 5.0) - vec2(0.0, 0.0030) * t, 1.1).g * 0.40;
  return (volute(p * 0.85, VENT * t * 0.0055, g) - 0.5) * 1.45 + (tours - 0.5) * 1.25 + 0.96 - length(p) * 0.66;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float d = averse(p, t, g);
  float zone = smoothstep(0.0, 0.50, d);
  // L'ombre des nuées, puis le sol trempé : plus sombre et plus dense.
  sur(c, vec3(0.03, 0.05, 0.10), smoothstep(-0.05, 0.75, averse(p - vec2(0.13, 0.18), t, g)) * 0.34);
  vec3 s = sol(vec2(0.0));
  sur(c, mix(vec3(dot(s, LUM)), s, 1.25) * vec3(0.47, 0.54, 0.62), zone * 0.84);
  // Les gouttes éclatent au sol, visibles de près.
  float gros = smoothstep(70.0, 130.0, R);
  if (gros > 0.0) {
    vec2 ce = p * R / 15.0;
    float tt = t * 1.6 + hasard(ce) * 7.0, vie = fract(tt);
    vec3 h = vec3(hasard2(ce + floor(tt) * 13.0), hasard(ce + 21.0));
    float x = length((fract(ce) - 0.3 - h.xy * 0.4) * 15.0);
    c.rgb += vec3(0.70, 0.82, 0.92) * smoothstep(1.0, 0.0, abs(x - vie * 4.2)) * (1.0 - vie) * zone * 0.22 * gros;
  }
  // Les nuées basses, trouées, éclairées par le nord-ouest.
  float l1 = averse(p + JOUR * 0.06, t, g), l2 = averse(p + JOUR * 0.18, t, g);
  float jour = clamp(0.46 + (d - l1) * 1.05 + (d - l2) * 0.60, 0.0, 1.0);
  float trou = smoothstep(0.40, 0.60, volute(p * 1.2 + 5.0, VENT * t * 0.0085, g + 0.17));
  sur(c, mix(vec3(0.16, 0.195, 0.255), vec3(0.70, 0.75, 0.81), jour), smoothstep(0.02, 0.62, d) * (0.22 + 0.74 * trou));
  sur(c, vec3(0.84, 0.91, 0.98), gouttes(p, t, g) * smoothstep(-0.02, 0.50, d) * 1.05);
  return c;
}`;

const NEIGE = `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  vec3 s = sol(vec2(0.0));
  vec4 pa = terroir(vec2(0.0), 7.0);
  float lum = dot(s, LUM), moyen = max(dot(pa.rgb, LUM), 0.04);
  float vif = lum / moyen;
  float sec = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  // La couche : épaisse au cœur, elle finit en plaques prises dans le relief, jamais sur un bord net.
  float n = D(p, 0.34, vec2(g * 2.0, g), 1.2).r * 0.76 + D(tour(0.7) * p, 0.95, vec2(g), 1.6).r * 0.24;
  float couche = 1.02 - r * 0.70 + (n - 0.5) * 1.35 + (vif - 1.0) * 0.55 - smoothstep(0.07, 0.17, pa.a) * 0.16;
  float prise = smoothstep(0.14, 0.62, couche) * mix(0.16, 1.0, sec);
  // Le froid gagne plus loin que la neige.
  float zone = smoothstep(1.75, 0.45, r + (n - 0.5) * 0.6);
  sur(c, s * vec3(0.78, 0.88, 1.02), zone * 0.62);
  // Le relief du pays reste entier dessous : ombres bleues, crêtes blanches.
  float jour = smoothstep(0.52, 1.30, mix(vif, 1.0, 0.18) + (n - 0.5) * 0.25);
  vec3 neige = mix(vec3(0.40, 0.50, 0.70), vec3(0.965, 0.98, 1.0), jour);
  sur(c, neige, prise * (0.70 + 0.26 * smoothstep(0.35, 0.95, couche)));
  // La poudre file au ras du sol, en écharpes.
  vec2 dir = normalize(VENT);
  vec2 q = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x)));
  q.y += (D(p, 0.30, vec2(g) + 0.006 * t, 1.0).r - 0.5) * 0.55;
  float voile = textureLod(uBruit, vec2(q.x * 0.20 - t * 0.060, q.y * 0.62 + g), niveau(0.6) + 2.0).r * 0.62
              + textureLod(uBruit, vec2(q.x * 0.46 - t * 0.150, q.y * 1.55 + g * 3.0), niveau(1.5) + 1.4).r * 0.38;
  sur(c, vec3(0.90, 0.94, 1.0), smoothstep(0.44, 0.84, voile) * zone * zone * 0.58);
  // Les flocons, fins et nombreux, à trois hauteurs.
  float e = clamp(R / 60.0, 0.8, 2.2);
  for (int k = 0; k < 3; k++) {
    float f = float(k), pas = (6.5 + f * 4.5) * e;
    vec2 v = dir * t * (17.0 + f * 17.0) * e + vec2(sin(t * (0.9 + f * 0.3)), cos(t * 0.7 + f)) * 2.0 * e;
    vec2 ce = (p * R - v) / pas + f * 5.1;
    vec3 h = vec3(hasard2(ce), hasard(ce + 17.0));
    vec2 x = (fract(ce) - 0.2 - h.xy * 0.6) * pas;
    float gr = (0.42 + f * 0.24 + h.x * 0.20) * e;
    sur(c, vec3(1.0), smoothstep(gr + 0.55, gr * 0.3, length(x)) * step(h.z, 0.46) * zone * (0.60 + f * 0.16));
  }
  return c;
}`;

const VENT_FORT = `
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float zone = smoothstep(1.80, 0.45, r + (D(p, 0.3, vec2(g), 1.0).r - 0.5) * 0.7);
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
  vec3 pays = terroir(vec2(0.0), 12.0).rgb;
  pays = vec3(max(pays.r, pays.g * 0.92), min(pays.g, pays.r * 0.92 + 0.02), min(pays.b, pays.r * 0.95 + 0.06));
  vec3 poudre = pays * 0.62 + vec3(0.37, 0.340, 0.285);
  sur(c, s * (0.90 + 0.12 * rafale), zone * 0.85);
  float nappe = textureLod(uBruit, vec2(q.x * 0.20 - t * 0.125, q.y * 0.52 + g), niveau(0.45) + 0.9).r * 0.62
              + textureLod(uBruit, vec2(q.x * 0.42 - t * 0.260, q.y * 1.15 + g * 2.0), niveau(0.9) + 0.9).g * 0.38;
  float nappel = textureLod(uBruit, vec2(q.x * 0.20 - t * 0.125, (q.y - 0.10) * 0.52 + g), niveau(0.45) + 0.9).r * 0.62
              + textureLod(uBruit, vec2(q.x * 0.42 - t * 0.260, (q.y - 0.10) * 1.15 + g * 2.0), niveau(0.9) + 0.9).g * 0.38;
  sur(c, vec3(0.02), smoothstep(0.36, 0.70, nappel) * (0.35 + 0.65 * rafale) * zone * 0.34);
  sur(c, poudre * (0.86 + clamp((nappe - nappel) * 2.4, -0.35, 0.45)), smoothstep(0.30, 0.70, nappe) * (0.36 + 0.80 * rafale) * zone * 0.90);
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
export const MARGES: Record<string, number> = { incendie: 2.7, brouillard: 2.1, fumees: 2.9, pluie: 2.0, neige: 2.0, radiation: 2.2, inondation: 2.0, explosion: 2.2, impact: 2.3, tempete: 2.0, cyclone: 2.0, nuage_magnetique: 1.9, aurore: 2.0, vent: 1.95, vers: 1.7, ver_surgi: 2.0, eboulement: 2.1, seisme: 2.0 };
export const MARGE = 1.6;
/** Dans l'ombre, la lumière que donnent ces dangers sur le sol, et sa portée (plus grand : plus court). */
export const LUEURS: Record<string, [number, number, number, number]> = {
  incendie: [1.5, 0.62, 0.18, 0.75],
  coulee: [1.5, 0.45, 0.1, 1.3],
  explosion: [1.4, 0.75, 0.3, 1.4],
  impact: [1.2, 0.5, 0.16, 1.6],
  radiation: [0.6, 1.5, 0.4, 1.5],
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
