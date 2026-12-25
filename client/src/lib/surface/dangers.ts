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

const AMAS = `
/** Les tours d'un amas de nuages, en spirale : leur place, et leur taille. */
const vec3 TOURS[20] = vec3[20](vec3(0.133, 0.000, 0.971), vec3(-0.170, 0.155, 0.949), vec3(0.026, -0.296, 0.935), vec3(0.214, 0.279, 0.923), vec3(-0.392, -0.069, 0.912), vec3(0.372, -0.236, 0.903), vec3(-0.124, 0.462, 0.895), vec3(-0.237, -0.456, 0.887), vec3(0.514, 0.188, 0.880), vec3(-0.535, 0.221, 0.873), vec3(0.258, -0.551, 0.866), vec3(0.191, 0.608, 0.860), vec3(-0.575, -0.333, 0.854), vec3(0.674, -0.148, 0.848), vec3(-0.411, 0.585, 0.843), vec3(-0.095, -0.733, 0.837), vec3(0.583, 0.492, 0.832), vec3(-0.785, 0.032, 0.827), vec3(0.573, -0.570, 0.822), vec3(-0.038, 0.829, 0.818));
void dessous(inout vec4 c, vec4 l) { c += l * (1.0 - c.a); }
/** Un amas de nuages peint du sommet vers la base : les tours du milieu montent au jour, celles du bord restent dans l'ombre.
    foudre : la place et la force d'un éclair qui l'allume du dedans, et sa teinte. */
vec4 amas(vec2 p, float t, float g, float nb, float duree, float ga0, vec3 hs, vec3 hc, vec3 bs, vec3 bc, vec3 foudre, vec3 teinte) {
  vec4 c = vec4(0.0);
  mat2 to = tour(g * 20.0);
  vec2 v = normalize(VENT);
  float gg = floor(g * 700.0);
  int n = int(min(uMarge * 100.0, nb));
  for (int k = 0; k < n && c.a < 0.90; k++) {
    vec2 e = p - to * TOURS[k].xy;
    if (dot(e, e) > 0.60) continue;
    float ka = float(k), tt = t / duree + ka * 0.7548777, vie = fract(tt);
    vec2 h = hasard2(vec2(ka + 5.0, floor(tt) + gg));
    e -= (h - 0.5) * 0.16 + v * (vie - 0.5) * 0.26;
    float ga = ga0 * (0.78 + 0.44 * h.x) * (0.80 + 0.40 * vie) * TOURS[k].z;
    vec2 u = e / ga;
    if (dot(u, u) > 2.4) continue;
    float haut = clamp(1.0 - ka / 15.0 + (h.y - 0.5) * 0.35, 0.0, 1.0), force = smoothstep(0.0, 0.16, vie) * smoothstep(1.0, 0.80, vie) * 0.97;
    vec2 o = h + vec2(vie * 0.03, vie * 0.05);
    float d = bouffee(u, ga, o);
    vec4 l = vec4(0.0);
    l.a = (1.0 - exp(-max(0.0, 1.10 - length(u - vec2(0.26, 0.34))) * 1.6)) * force * 0.30;
    if (d > 0.0) {
      float jour = clamp(0.42 + (d - bouffee(u + JOUR * 0.13, ga, o)) * 1.35 + dot(u, JOUR) * 0.22, 0.0, 1.0);
      vec3 col = mix(mix(bs, hs, haut), mix(bc, hc, haut), jour);
      vec2 f = p - foudre.xy;
      col += teinte * foudre.z * exp(-dot(f, f) * 6.0) * (0.35 + 0.95 * smoothstep(0.9, 0.05, d));
      sur(l, col, (1.0 - exp(-d * 3.4)) * force);
    }
    dessous(c, l);
  }
  return c;
}
/** L'étendue de l'amas, floue : ce qu'il ombre et ce qu'il noie. */
float etendue(vec2 p, float g, float t) { return 1.15 - length(p) + (D(p, 0.34, vec2(g, g * 2.0) - VENT * t * 0.002, 2.6).r - 0.5) * 0.8; }
/** Où et quand l'éclair frappe : comme eclair(), pour l'allumer du dedans. */
vec3 allume(float t, float periode, float decale) {
  float n = floor(t / periode + decale), f = fract(t / periode + decale) * periode;
  vec3 h = alea(n + decale * 131.0);
  return vec3((h.xy - 0.5) * vec2(1.0, 0.8), h.z > 0.78 ? 0.0 : exp(-f * 7.0) + 0.75 * exp(-max(f - 0.17, 0.0) * 6.0) * step(0.17, f));
}
`;

const TEMPETE = ECLAIR + GOUTTES + BOUFFEE + AMAS + `
vec4 effet(vec2 p, float r, float t, float g) {
  // Un orage : une enclume blanche au sommet, des tours d'ardoise autour ; la pluie, la foudre et le sol noyé sont DESSOUS.
  vec3 f1 = allume(t, 1.9, 0.0), f2 = allume(t, 3.1, 0.43), f = f1.z > f2.z ? f1 : f2;
  f.z *= 1.45;
  vec4 c = amas(p * 0.98 + vec2(0.07, 0.09), t, g, 20.0, 30.0, 0.285, vec3(0.150, 0.180, 0.255), vec3(0.960, 0.970, 0.990), vec3(0.026, 0.033, 0.058), vec3(0.250, 0.290, 0.370), f, vec3(0.62, 0.76, 1.15));
  // Dès qu'un nuage passe, même mince, il cache l'averse.
  float libre = 1.0 - smoothstep(0.02, 0.30, c.a);
  vec2 ps = p - vec2(0.10, 0.13);
  float d = etendue(ps * 0.86, g, t), sous = smoothstep(-0.10, 0.45, d);
  vec4 b = vec4(0.0);
  vec3 s = sol(vec2(0.0));
  // Le sol noyé, dans l'ombre du nuage.
  sur(b, mix(vec3(dot(s, LUM)), s, 1.15) * vec3(0.30, 0.37, 0.48), sous * 0.86);
  // Les rideaux de pluie tombent de la base : des nappes grises que le vent penche, striées de traits.
  vec2 v = normalize(VENT);
  float nappe = D(vec2(dot(ps, v) * 1.5 - t * 0.055, dot(ps, vec2(-v.y, v.x)) * 0.55), 0.62, vec2(g, g * 3.0), 1.6).r;
  sur(b, vec3(0.400, 0.460, 0.540), smoothstep(0.36, 0.66, nappe) * smoothstep(0.02, 0.55, d) * 0.55);
  sur(b, vec3(0.80, 0.88, 0.96), gouttes(p, t, g) * sous * libre * 1.05);
  // La foudre frappe le sol sous l'orage : on la voit par les trouées et au bord, elle blanchit la pluie autour d'elle.
  vec4 e1 = eclair((p - vec2(0.18, 0.26)) * 0.72, t, 1.9, 0.0), e2 = eclair((p - vec2(-0.20, 0.22)) * 0.72, t, 3.1, 0.43);
  b.rgb += (e1.rgb + e2.rgb) * sous * 0.55 + vec3(0.90, 0.95, 1.0) * (e1.a + e2.a) * 1.5 * libre;
  dessous(c, b);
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

const NUAGE_MAGNETIQUE = BOUFFEE + AMAS + `
vec4 effet(vec2 p, float r, float t, float g) {
  // Un orage magnétique : des nuées d'encre violette, traversées de lueurs, reliées par des arcs qui ne s'éteignent pas.
  vec3 f = allume(t, 1.5, 0.2);
  float pouls = 0.5 + 0.5 * sin(t * 1.3 + g * 30.0);
  f.z = max(f.z * 1.5, 0.38 + 0.30 * pouls);
  vec4 c = amas(p * 0.96, t, g + 0.31, 16.0, 26.0, 0.275, vec3(0.115, 0.075, 0.245), vec3(0.655, 0.575, 0.930), vec3(0.030, 0.020, 0.075), vec3(0.270, 0.205, 0.500), f, vec3(0.62, 0.36, 1.25));
  float nuee = c.a;
  float d = etendue(p * 0.94, g + 0.31, t);
  vec3 s = sol(vec2(0.0));
  // Les arcs : d'un point à l'autre de l'amas, tordus, avec leur halo ; chacun vit une seconde et demie.
  vec3 lu = vec3(0.0);
  float dedans = 0.0;
  int na = int(min(uMarge * 100.0, 4.0));
  for (int k = 0; k < na; k++) {
    float ka = float(k), tt = t / 1.5 + ka * 0.618, vie = fract(tt);
    vec3 h = alea(floor(tt) * 7.0 + ka * 31.0);
    float a0 = h.x * 6.283, a1 = a0 + 1.6 + h.y * 2.4;
    vec2 a = vec2(cos(a0), sin(a0)) * (0.15 + 0.35 * h.z), b = vec2(cos(a1), sin(a1)) * (1.08 + 0.32 * h.y), ab = b - a, q = p - a;
    float lo_ = length(ab), x = dot(q, ab) / (lo_ * lo_), y = (ab.x * q.y - ab.y * q.x) / lo_;
    if (x < -0.45 || x > 1.45) continue;
    float tenu = clamp(x * (1.0 - x) * 4.0, 0.0, 1.0);
    y -= (0.16 * (h.z - 0.5) * 4.0 * x * (1.0 - x) + (B(vec2(x * lo_, ka * 0.37), 0.55, h.xy + floor(t * 9.0) * 0.013).r - 0.5) * 0.34 + (B(vec2(x * lo_, ka * 0.21), 1.3, h.yx + floor(t * 9.0) * 0.031).a - 0.5) * 0.09) * tenu;
    float w = abs(y) * R, vif = smoothstep(0.0, 0.08, vie) * smoothstep(1.0, 0.45, vie) * (0.70 + 0.30 * sin(t * 47.0 + ka * 9.0));
    dedans += exp(-y * y * 26.0) * vif * smoothstep(-0.25, 0.20, x) * smoothstep(1.25, 0.70, x);
    vec2 im = p - b;
    lu += vec3(0.62, 0.42, 1.0) * exp(-dot(im, im) * 70.0) * vif * 0.7;
    lu += (vec3(1.0, 0.95, 1.0) * exp(-w * w * 1.4) * 1.15 + vec3(0.62, 0.38, 1.0) * exp(-w * 0.30) * 0.55 + vec3(0.30, 0.20, 0.80) * exp(-abs(y) * 9.0) * 0.18) * vif * smoothstep(-0.05, 0.06, x) * smoothstep(1.05, 0.94, x);
  }
  dessous(c, vec4(vec3(0.075, 0.050, 0.150), 1.0) * smoothstep(0.15, 0.75, d) * 0.80);
  dessous(c, vec4(mix(vec3(dot(s, LUM)), s, 0.35) * vec3(0.60, 0.52, 0.98), 1.0) * smoothstep(-0.35, 0.35, d) * 0.72);
  dessous(c, vec4(0.02, 0.01, 0.05, 1.0) * smoothstep(-0.10, 0.60, etendue(p - vec2(0.14, 0.20), g + 0.31, t)) * 0.42);
  // Les arcs courent sous la nuée et frappent le sol à son bord : le nuage les cache, mais ils l'allument du dedans.
  float creux = 1.0 - smoothstep(0.10, 0.62, dot(c.rgb, LUM) / max(c.a, 0.05));
  c.rgb += vec3(0.60, 0.34, 1.15) * min(dedans, 1.2) * nuee * (0.06 + 0.60 * creux);
  c.rgb += lu * (1.0 - smoothstep(0.04, 0.42, nuee));
  return c;
}`;

const BROUILLARD = BOUFFEE + AMAS + `
vec4 effet(vec2 p, float r, float t, float g) {
  // Un banc de brume : des nappes rondes, basses et larges, couchées dans le sens du vent ; les crêtes en sortent.
  vec2 dir = normalize(VENT);
  vec2 q = vec2(dot(p, dir) * 0.62, dot(p, vec2(-dir.y, dir.x)) * 0.84);
  vec4 pa = terroir(vec2(0.0), 10.0);
  float crete = smoothstep(0.060, 0.170, pa.a), d = etendue(q, g + 0.41, t);
  vec4 c = amas(q, t, g + 0.41, 20.0, 46.0, 0.290, vec3(0.640, 0.690, 0.750), vec3(0.965, 0.975, 0.985), vec3(0.540, 0.600, 0.670), vec3(0.930, 0.945, 0.960), vec3(0.0), vec3(0.0));
  // Elle s'effiloche par endroits, et laisse passer la teinte du pays.
  float mince = smoothstep(0.36, 0.62, volute(p * 0.9, VENT * t * 0.0045, g));
  c *= (0.42 + 0.54 * mince) * (1.0 - 0.52 * crete);
  // Dessous et autour, un voile qui s'éteint sans bord, puis l'ombre légère du banc.
  dessous(c, vec4(mix(vec3(0.800, 0.835, 0.870), pa.rgb * 1.2 + 0.12, 0.30), 1.0) * smoothstep(-0.30, 0.75, d) * 0.46 * (1.0 - 0.6 * crete));
  dessous(c, vec4(0.03, 0.05, 0.09, 1.0) * smoothstep(0.0, 0.70, etendue(q - vec2(0.06, 0.11), g + 0.41, t)) * 0.24);
  return c;
}`;

const FUMEES = LOIN + BOUFFEE + `
/** La masse du nuage : 1 au milieu, 0 au bord, avec un bord en lambeaux doux. */
float masse(vec2 p, float t, float g) {
  vec2 v = normalize(VENT) * t;
  float n = D(p, 0.30, vec2(g * 3.0, g) - v * 0.0030, 2.0).g * 0.60 + D(p, 0.72, vec2(g, g * 4.0) - v * 0.0065, 1.5).g * 0.40;
  return 1.17 - length(p) + (n - 0.48) * 0.70;
}
/** Les bouffées, en spirale : leur place, et leur taille. */
const vec3 PLACES[20] = vec3[20](vec3(0.133, 0.000, 0.971), vec3(-0.170, 0.155, 0.949), vec3(0.026, -0.296, 0.935), vec3(0.214, 0.279, 0.923), vec3(-0.392, -0.069, 0.912), vec3(0.372, -0.236, 0.903), vec3(-0.124, 0.462, 0.895), vec3(-0.237, -0.456, 0.887), vec3(0.514, 0.188, 0.880), vec3(-0.535, 0.221, 0.873), vec3(0.258, -0.551, 0.866), vec3(0.191, 0.608, 0.860), vec3(-0.575, -0.333, 0.854), vec3(0.674, -0.148, 0.848), vec3(-0.411, 0.585, 0.843), vec3(-0.095, -0.733, 0.837), vec3(0.583, 0.492, 0.832), vec3(-0.785, 0.032, 0.827), vec3(0.573, -0.570, 0.822), vec3(-0.038, 0.829, 0.818));
/** Pose une couche SOUS ce qui est déjà peint. */
void dessous(inout vec4 c, vec4 l) { c += l * (1.0 - c.a); }
/** Quelques trouées qui dérivent : la fumée s'y amincit, on devine le relief dessous. */
float trouee(vec2 p, float t, float g) { return 1.0 - 0.42 * smoothstep(0.50, 0.68, D(p, 0.52, vec2(g * 4.0, g * 9.0) - normalize(VENT) * t * 0.0040, 2.2).r) * smoothstep(1.05, 0.70, length(p)); }
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float mince = trouee(p, t, g);
  float lo = loin();
  vec2 v = normalize(VENT);
  // Les bouffées, de la plus haute, au milieu, aux plus basses, au bord. Chacune gonfle, roule, dérive sous le vent, puis se refait.
  // Peintes du dessus vers le dessous : dès que la fumée ferme la vue, le reste n'est pas calculé.
  mat2 to = tour(g * 20.0);
  float gg = floor(g * 700.0);
  int nb = int(min(uMarge * 100.0, 20.0));
  for (int k = 0; k < nb && c.a < 0.86; k++) {
    vec2 e = p - to * PLACES[k].xy;
    if (dot(e, e) < 0.45) {
      float ka = float(k), tt = t / 34.0 + ka * 0.7548777, vie = fract(tt);
      vec2 h = hasard2(vec2(ka + 5.0, floor(tt) + gg));
      e -= (h - 0.5) * 0.14 + v * (vie - 0.5) * 0.30;
      float ga = (0.250 + 0.110 * h.x) * (0.80 + 0.40 * vie) * PLACES[k].z * (1.0 + 0.10 * lo);
      vec2 u = e / ga;
      if (dot(u, u) < 2.4) {
        // La suie noire des cheminées, ou la vapeur ocre qui a vieilli ; en un seul relevé de bruit par face.
        float vieux = clamp(0.95 - ka / 24.0 + (h.y - 0.5) * 0.24, 0.0, 1.0), force = smoothstep(0.0, 0.16, vie) * smoothstep(1.0, 0.80, vie) * 0.96;
        vec2 o = h + vec2(vie * 0.03, vie * 0.05);
        float d = bouffee(u, ga, o);
        vec4 l = vec4(0.0);
        l.a = (1.0 - exp(-max(0.0, 1.10 - length(u - vec2(0.26, 0.34))) * 1.6)) * force * 0.24;
        if (d > 0.0) {
          float jour = clamp(0.42 + (d - bouffee(u + JOUR * 0.13, ga, o)) * 1.35 + dot(u, JOUR) * 0.20, 0.0, 1.0);
          // Le détail des volutes, qui garde la fumée nette quand on s'approche.
          jour = clamp(jour + (D(u, 0.92, o * 1.7, 0.2 + max(0.0, log2(0.45 / ga))).g - 0.5) * 0.46 * smoothstep(0.0, 0.5, d), 0.0, 1.0);
          sur(l, mix(mix(vec3(0.046, 0.046, 0.050), vec3(0.165, 0.160, 0.150), vieux), mix(vec3(0.390, 0.385, 0.375), vec3(0.830, 0.805, 0.735), vieux), jour), (1.0 - exp(-d * 3.4)) * force);
        }
        dessous(c, l);
      }
    }
  }
  // La lumière d'ensemble : le nuage entier a un flanc au jour et un flanc à l'ombre, pas seulement chaque bouffée.
  float gm = masse(p, t, g) - masse(p + JOUR * 0.20, t, g), grand = clamp(0.50 + gm * 1.05 - 0.10 * dot(p, -JOUR), 0.0, 1.0);
  c.rgb *= mix(vec3(0.52, 0.53, 0.56), vec3(1.36, 1.34, 1.29), grand);
  if (c.a >= 0.86) return vec4(c.rgb + (1.0 - c.a) * vec3(0.215, 0.202, 0.176), 1.0) * mince;
  // Le fond : une fumée épaisse, qui ferme la vue.
  float d0 = masse(p, t, g), d1 = masse(p + JOUR * 0.10, t, g);
  float fond = smoothstep(0.05, 0.42, d0) * 0.94;
  dessous(c, vec4(mix(vec3(0.095, 0.094, 0.094), vec3(0.370, 0.362, 0.340), clamp(0.46 + (d0 - d1) * 1.6, 0.0, 1.0)) * fond, fond));
  if (c.a > 0.965) return c * mince;
  // L'air qui jaunit autour, et l'ombre du nuage, au sud-est.
  vec3 s = sol(vec2(0.0));
  float air = smoothstep(-0.30, 0.20, d0) * 0.44, om = smoothstep(0.02, 0.60, masse(p + JOUR * 0.22, t, g)) * 0.52;
  dessous(c, vec4(mix(vec3(dot(s, LUM)), s, 0.35) * vec3(0.92, 0.86, 0.68) * air, air));
  dessous(c, vec4(vec3(0.020, 0.018, 0.014) * om, om));
  return c * mince;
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
/** Une bouffée de feu qui se couvre de suie : le cœur brûle dans les creux, la croûte noircit sur les bosses. */
void brasier(inout vec4 c, vec2 e, float rayon, float force, vec2 o, float ch, float vieux) {
  vec2 u = e / rayon;
  if (dot(u, u) > 4.0 || force <= 0.0) return;
  float d = bouffee(u, rayon, o);
  if (d <= 0.0) return;
  float dj = bouffee(u + JOUR * 0.13, rayon, o), jour = clamp(0.42 + (d - dj) * 1.35 + dot(u, JOUR) * 0.22, 0.0, 1.0);
  float fin = D(u, 0.62, o + 0.2, 0.6 + max(0.0, log2(1.0 / rayon))).g;
  vec3 suie = mix(mix(vec3(0.030, 0.026, 0.025), vec3(0.430, 0.385, 0.340), jour), mix(vec3(0.215, 0.195, 0.175), vec3(0.800, 0.755, 0.690), jour), vieux) * (0.74 + 0.52 * fin);
  // La chaleur perce par les plis, d'abord partout, puis seulement au fond.
  float pli = smoothstep(0.78, 0.26, fin + (jour - 0.5) * 0.35), x = clamp(ch * (0.72 + 0.42 * pli) + (ch - 0.6) * 0.75 + (d - 0.5) * 0.16, 0.0, 1.0);
  vec3 flamme = mix(vec3(0.62, 0.11, 0.015), vec3(1.0, 0.52, 0.09), smoothstep(0.15, 0.55, x));
  flamme = mix(flamme, vec3(1.0, 0.93, 0.66), smoothstep(0.55, 0.98, x)) * (0.72 + 0.45 * jour);
  sur(c, mix(suie, flamme, smoothstep(0.08, 0.66, x)), (1.0 - exp(-d * 4.6)) * force);
}
const float PER = 8.5;
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float terre = 1.0 - smoothstep(0.35, 0.75, liquide(p)), n0 = D(p, 0.42, vec2(g, g * 2.0), 0.9).r - 0.5;
  vec3 s = sol(vec2(0.0));
  // Le terrain déjà frappé : terre retournée et suie en étoile, sans bord net.
  float a = atan(p.y, p.x), rai = D(vec2(cos(a), sin(a)) * 0.60 + p * 0.10, 1.0, vec2(g * 7.0, g), 1.0).r - 0.5;
  float brule = smoothstep(1.25, 0.20, r + n0 * 0.9 + rai * 1.1);
  sur(c, mix(s, vec3(dot(s, LUM)), 0.6) * vec3(0.34, 0.300, 0.280), brule * terre * 0.88);
  for (int k = 0; k < 5; k++) {
    vec3 h = alea(float(k) + 11.0);
    float an = (float(k) + h.x) * 2.4;
    cratere(c, p - vec2(cos(an), sin(an)) * (0.42 + 0.34 * h.y), 0.060 + h.z * h.z * 0.055, h.x, 0.5, terre);
  }
  // Une grande déflagration, puis sa colonne de fumée ; la suivante part d'un autre point.
  float tt = t / PER, n = floor(tt), age = fract(tt) * PER;
  vec3 h = alea(n * 7.0 + 31.0);
  vec2 lieu = (h.xy - 0.5) * 0.44, e = p - lieu;
  float d = length(e), vie = age / PER;
  vec2 dd = e / max(d, 1e-4), v = normalize(VENT);
  cratere(c, e, 0.24, h.y, 0.9, terre * smoothstep(0.0, 0.25, age));
  // L'éclat : tout le pays blanchit un instant, puis rougeoie.
  float eclat = exp(-age * 9.0) + 0.42 * exp(-age * 1.5);
  c.rgb += (s * 0.9 + 0.10) * mix(vec3(1.0, 0.45, 0.13), vec3(1.0, 0.88, 0.64), exp(-age * 5.0)) * eclat * exp(-d * d * 1.5) * 1.9;
  // Le souffle : l'air plisse l'image du sol, et une couronne de poussière roule derrière lui.
  float ro = 1.75 * (1.0 - exp(-age * 1.45)) + 0.16, on = exp(-carre((d - ro) / 0.050)) * smoothstep(1.4, 0.1, age);
  if (on > 0.01) sur(c, sol(-dd * on * 0.09) * 1.22 + 0.05, on * 0.80);
  vec4 pa = terroir(-e, R * 0.6);
  vec3 poudre = mix(mix(vec3(0.52, 0.44, 0.35), pa.rgb * (0.50 / max(dot(pa.rgb, LUM), 0.10)), 0.45), vec3(0.90, 0.95, 0.98), 1.0 - terre);
  float rp = 1.10 * (1.0 - exp(-age * 1.25)) + 0.12, vp = smoothstep(0.03, 0.25, age) * smoothstep(3.6, 1.0, age);
  int nc = int(min(uMarge * 100.0, 14.0));
  if (vp > 0.0 && d < rp + 0.42 && d > rp - 0.42) for (int k = 0; k < nc; k++) {
    vec2 hk = hasard2(vec2(float(k) + 41.0, n));
    float an = (float(k) + hk.x * 0.7) * 6.283 / 14.0;
    rouler(c, e - vec2(cos(an), sin(an)) * rp * (0.86 + 0.24 * hk.y), 0.085 + 0.115 * smoothstep(0.0, 2.5, age), vp * 0.72, hk + age * 0.02, poudre * 0.48, min(poudre * 1.45, vec3(0.98)), 0.0);
  }
  // Les débris : ils montent, retombent, et chacun tire derrière lui un filet de fumée.
  int nd = int(min(uMarge * 100.0, 11.0));
  if (age < 3.4) for (int k = 0; k < nd; k++) {
    vec3 hk = alea(n * 13.0 + float(k) + 80.0);
    float an = (float(k) + hk.x * 0.8) * 6.283 / 11.0, port = 0.62 + 0.75 * hk.y, vol = 1.0 + 0.7 * hk.z, x = min(age / vol, 1.0);
    vec2 di = vec2(cos(an), sin(an));
    float av = dot(e, di), co = dot(e, vec2(-di.y, di.x)), te = port * (1.0 - carre(1.0 - x)), cl = 0.34 * 4.0 * x * (1.0 - x);
    // Vu d'en haut, ce qui monte se décale vers le nord.
    co += 0.26 * (4.0 * clamp(av / port, 0.0, 1.0) * (1.0 - clamp(av / port, 0.0, 1.0))) * di.x * -0.5;
    float lon = clamp(av / max(te, 1e-3), 0.0, 1.0), la = (0.010 + 0.030 * (1.0 - lon) * smoothstep(0.0, 1.5, age)) * (0.7 + 0.6 * hk.z);
    float fil = smoothstep(la * 1.7, la * 0.3, abs(co + (D(vec2(av, hk.x), 1.1, hk.xy, 1.0).r - 0.5) * 0.05)) * step(0.10, av) * smoothstep(te + 0.01, te - 0.02, av);
    sur(c, mix(vec3(0.30, 0.275, 0.25), vec3(0.17, 0.15, 0.14), lon), fil * smoothstep(3.2, 1.0, age) * (0.30 + 0.55 * lon));
    vec2 tet = vec2(av - te, co);
    float g_ = length(tet) * R / clamp(R / 60.0, 0.8, 2.0);
    if (x < 1.0) { sur(c, mix(vec3(0.10, 0.08, 0.07), vec3(1.0, 0.78, 0.36), exp(-age * 0.9)), smoothstep(2.2, 1.2, g_)); c.rgb += vec3(1.0, 0.45, 0.10) * exp(-g_ * 0.55) * exp(-age * 1.1) * 0.6; }
  }
  // L'ombre de la colonne s'allonge au sud-est à mesure qu'elle monte.
  float gr = 1.0 - exp(-age * 2.4), rf = 0.24 + 0.40 * gr + 0.030 * age, haut = 0.46 * smoothstep(0.2, 5.0, age), fin_ = smoothstep(PER, PER - 3.4, age);
  vec2 derive = v * age * age * 0.0065;
  for (int k = 0; k < 3; k++) sur(c, vec3(0.012, 0.012, 0.018), smoothstep(1.25, 0.35, length(e - derive - vec2(0.34, 0.44) * (0.25 + haut * float(k) * 0.9)) / rf) * fin_ * smoothstep(0.05, 0.5, age) * 0.30);
  // Le pied, puis le chapeau : des bouffées en couronne d'abord, la plus haute pour finir.
  float ch = exp(-age * 0.50) * 1.20, vx = smoothstep(1.8, 6.5, age);
  int nf = int(min(uMarge * 100.0, 19.0));
  for (int k = 0; k < nf; k++) {
    float ka = float(k);
    vec2 hk = hasard2(vec2(ka + 3.0, n * 5.0));
    float et = k < 9 ? 0.0 : k < 15 ? 0.55 : 1.0, an = ka * 2.39996 + h.z * 6.283;
    float ray = k < 9 ? 0.80 : k < 15 ? 0.52 : 0.20;
    vec2 pl = vec2(cos(an), sin(an)) * rf * ray * (0.82 + 0.36 * hk.x) + vec2(-0.30, -0.62) * haut * et + derive * (0.7 + 0.6 * et);
    float rk = rf * (k < 9 ? 0.32 : k < 15 ? 0.38 : 0.40) * (0.78 + 0.50 * hk.y);
    float part = smoothstep(PER - 0.2, PER - 3.6 + 1.4 * et + 0.6 * hk.x, age);
    brasier(c, e - pl, rk, smoothstep(0.0, 0.08, age) * part * 0.97, hk + vec2(0.0, age * 0.016), clamp(ch * mix(1.0 + 0.10 * et, 1.0 - 0.34 * et, smoothstep(0.25, 1.5, age)) * (0.85 + 0.3 * hk.x), 0.0, 1.0), clamp(vx * (0.25 + 0.75 * et) + 0.10 * et, 0.0, 1.0));
  }
  // Au tout premier instant, un cœur blanc.
  sur(c, vec3(1.0, 0.97, 0.86), smoothstep(1.0, 0.25, d / (0.12 + 0.50 * gr)) * exp(-age * 7.0));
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
/** Où les blocs se sont arrêtés, sans détail : un bloc est là en entier, ou pas du tout. */
vec4 chute = vec4(0.0, 1.0, 0.0, 0.0);
const float AMPLE = 1.42;
float arrivee(vec2 p) {
  p /= AMPLE;
  vec2 q = vec2(dot(p, chute.xy), dot(p, vec2(-chute.y, chute.x)));
  float cote = 0.40 + 0.46 * smoothstep(-0.30, 0.85, q.x) - abs(q.y), bout = 1.16 - q.x - q.y * q.y * 0.42;
  return smoothstep(-0.10, 0.34, min(min(cote, bout), q.x + 0.42));
}
/** Des blocs : chaque cellule porte une pierre taillée, éclairée du nord-ouest, avec son ombre. */
vec4 blocs(vec2 p, float n, float plein, float g, float deca, vec3 teinte) {
  vec2 q = p * n, i = floor(q);
  vec4 s = vec4(0.0);
  float flou = max(0.03, 1.1 * n / R);
  for (int passe = 0; passe < 2; passe++) for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 k = i + vec2(x, y);
    vec3 h = vec3(hasard2(k + floor(g * 300.0)), hasard(k + 77.0));
    if (h.z > plein || h.z > plein * arrivee((k + 0.5) / n - deca)) continue;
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
    sur(s, min(teinte * (0.26 + 1.18 * clamp(jour, 0.0, 1.0)) * (0.80 + 0.40 * fract(h.y * 9.0)) * (0.72 + 0.56 * D(e, 0.42, h.xy, 1.2).r), vec3(0.96)), pl);
  }
  return s;
}
/** La pente qui a lâché. q : le long de la chute et en travers. f : l'étendue de la coulée ; nu : celle de l'arrachement (0 au bord). */
float relief(vec2 q, vec3 b, float g, out float f, out float nu) {
  // L'arrachement : un amphithéâtre ouvert vers le bas, descendu en gradins.
  vec2 a = q - vec2(-0.62, 0.0);
  float ouvert = max(a.x, 0.0);
  nu = 0.56 - length(vec2(a.x > 0.0 ? a.x * 0.72 : a.x * 1.35, a.y * (0.76 + 0.75 * ouvert))) + b.x * 0.42 + b.y * 0.12;
  float gr = nu * 10.0 + b.x * 1.5, pal = floor(gr), fr = fract(gr);
  float marche = (pal + smoothstep(0.0, 0.34, fr) - 0.18 * smoothstep(0.34, 1.0, fr)) / 10.0;
  float creux = smoothstep(0.0, 0.03, nu) * (0.040 + 0.40 * clamp(marche, 0.0, 0.40));
  // La coulée : une langue qui s'étale au pied, en bourrelets serrés contre son front.
  float large = 0.36 + 0.52 * smoothstep(-0.30, 0.85, q.x) + 0.07 * sin(q.x * 5.0 + g * 40.0);
  float front = 1.16 + 0.12 * sin(q.y * 4.6 + g * 30.0) + 0.07 * sin(q.y * 9.5 + g * 70.0) - q.y * q.y * 0.42;
  float cote = (large - abs(q.y + 0.10 * sin(q.x * 2.6 + g * 17.0))) / 0.50, bout = (front - q.x) / 0.60, haut = (q.x + 0.78) / 0.42;
  f = min(min(cote, bout), haut);
  f = f - 0.22 * exp(-carre((cote - bout) / 0.55)) + b.x * 0.75 + b.y * 0.30;
  float ride = sin((q.x + q.y * q.y * 0.75 + b.x * 0.30) * 31.0) * smoothstep(0.15, 0.85, q.x) * smoothstep(0.0, 0.5, f);
  float bosses = b.x * 0.16 + b.y * 0.080;
  float dep = smoothstep(0.0, 0.55, f);
  return dep * (0.055 + 0.085 * smoothstep(-0.2, 0.9, q.x) + bosses + ride * 0.013) - creux * (1.0 - dep * 0.85);
}
vec3 remue(vec2 p, float g) { return vec3(D(p, 0.34, vec2(g * 2.0, g), 2.0).r - 0.5, D(p, 1.35, vec2(g, g * 3.0), 0.9).r - 0.5, D(p, 3.4, vec2(g * 5.0, g), 0.3).a - 0.5); }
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
  vec2 dir = normalize(vec2(cos(g * 6.283) * 0.8, 0.75)), tra = vec2(-dir.y, dir.x);
  chute.xy = dir;
  vec2 q = vec2(dot(p, dir), dot(p, tra)) / AMPLE;
  vec4 pa = terroir(-p, R * 0.8);
  float clair = dot(pa.rgb, LUM), vert = smoothstep(0.02, 0.10, pa.g - max(pa.r, pa.b)), neige = smoothstep(0.0, 0.07, pa.b - pa.r) * smoothstep(0.30, 0.45, clair) * (1.0 - mer);
  // La terre et la roche prennent la teinte du pays : un peu plus sombres au sable, plus claires en forêt.
  vec3 pays = mix(vec3(pa.r, min(pa.g, pa.r * 0.84), min(pa.b, pa.r * 0.70 + 0.03)), vec3(0.50, 0.44, 0.38), mer);
  pays *= 0.42 / max(dot(pays, LUM), 0.08);
  vec3 roche = mix(vec3(0.555, 0.500, 0.445), pays * 1.24, 0.82), terreau = mix(vec3(0.335, 0.235, 0.155), pays * 0.88, 0.85);
  roche = mix(roche, vec3(0.52, 0.54, 0.58), neige * 0.9);
  terreau = mix(terreau, vec3(0.33, 0.335, 0.36), neige * 0.85);
  float f = 0.0, nu = 0.0, f1, n1, h = 0.0, pente = 0.0, cache = 0.0, pas = max(0.022, 1.3 / R) * (1.0 + 0.6 * lo);
  vec3 b = remue(p, g);
  vec2 jq = vec2(dot(JOUR, dir), dot(JOUR, tra)) / AMPLE;
  int nr = int(min(uMarge * 100.0, 6.0));
  for (int k = 0; k < nr; k++) {
    float dk = k == 0 ? 0.0 : k == 1 ? pas : float(k - 1) * 0.060;
    float hk = relief(q + jq * dk, k == 0 ? b : remue(p + JOUR * dk, g), g, f1, n1);
    if (k == 0) { h = hk; f = f1; nu = n1; }
    else if (k == 1) pente = clamp((h - hk) / pas * 0.90, -1.0, 1.0);
    else cache = max(cache, hk - h - dk * 0.50);
  }
  float dep = smoothstep(-0.04, 0.24, f + b.z * 0.45), niche = smoothstep(0.0, 0.030, nu + b.z * 0.03) * (1.0 - dep), tout = max(dep, niche);
  float portee = max(smoothstep(-0.14, 0.02, nu), smoothstep(-0.30, 0.05, f)) * terre;
  // Le terrain descend avec la pente ; au bord, l'herbe est arrachée et la terre projetée.
  vec3 s = sol(vec2(0.0, clamp(h, -0.2, 0.2) * 0.22));
  sur(c, s, portee);
  sur(c, terreau * 1.10, smoothstep(-0.42, 0.10, max(f, nu * 1.5) + b.z * 0.75 + b.y * 0.5) * (1.0 - tout) * terre * 0.62);
  // Les parois : des bancs de roche à vif sur chaque marche, de la terre sur les replats.
  float gr = fract(nu * 10.0 + b.x * 1.5);
  float banc = D(vec2(nu * 1.6, 0.0) + b.xy * 0.10, 1.0, vec2(g, g * 2.0), 0.6).r;
  vec3 paroi = mix(roche * 0.62, roche * 1.20, smoothstep(0.35, 0.65, banc));
  sur(c, mix(paroi, terreau * (1.0 + b.y * 0.9), smoothstep(0.24, 0.46, gr)) * (0.92 + b.z * 0.9), niche * terre * 0.97);
  // La coulée : traînées de terre et de roche broyée, étirées dans le sens de la chute.
  float strie = D(vec2(q.x * 0.24, q.y * 1.15) + b.xy * 0.14, 0.9, vec2(g), 0.7).r;
  vec3 coulee = mix(terreau * 0.88, mix(terreau, roche, 0.75) * 1.05, smoothstep(0.36, 0.62, strie)) * (0.94 + b.z * 1.1);
  sur(c, coulee, dep * terre * 0.97);
  // Des lambeaux du terrain d'origine, emportés d'un bloc et disloqués.
  float rad = smoothstep(0.04, 0.11, D(q * vec2(0.9, 1.1), 0.62, vec2(g * 7.0, g), 1.6).r - 0.56 + b.y * 0.12) * smoothstep(0.15, 0.45, f) * smoothstep(1.25, 0.2, q.x);
  sur(c, sol(-dir * 0.42 + b.xy * 0.10) * 0.90, rad * terre * 0.88);
  // La lumière et les ombres du relief, d'un seul tenant.
  sur(c, min(mix(roche, vec3(1.0, 0.95, 0.85), 0.30) * 1.45, vec3(0.97)), max(pente, 0.0) * portee * 0.52);
  sur(c, vec3(0.045, 0.034, 0.034), max(-pente, 0.0) * portee * 0.50);
  // Les blocs : semés par paquets, les plus gros roulent le plus loin, quelques-uns dépassent le front.
  float bas = smoothstep(-0.1, 1.0, q.x);
  vec4 bb[4] = vec4[4](vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0));
  int nt = int(min(uMarge * 100.0, lo > 0.02 ? 4.0 : 3.0));
  for (int k = 0; k < nt; k++) {
    vec4 ta = k == 0 ? vec4(27.0, 0.30, 0.0, 0.0) : k == 1 ? vec4(15.0, 0.08 + 0.26 * bas, 0.4, 0.31) : k == 2 ? vec4(8.6, 0.03 + 0.17 * bas, 0.9, 0.77) : vec4(5.2, 0.02 + 0.13 * bas, 0.2, 0.19);
    bb[k] = blocs(p + ta.w, ta.x, ta.y + (k > 0 ? 0.12 * mer : 0.0), g + ta.z, ta.w, k == 0 ? mix(terreau * 1.35, roche, 0.45) : roche * (k == 1 ? 1.02 : k == 2 ? 1.10 : 1.18));
  }
  vec4 b2 = bb[1], b3 = bb[2];
  float m1 = terre * (1.0 - 0.6 * lo), m2 = 1.0, m3 = 1.0;
  c = bb[0] * m1 + c * (1.0 - bb[0].a * m1);
  if (vert > 0.05) {
    float mt = smoothstep(-0.12, 0.10, f) * vert * terre;
    vec4 tr = troncs(p + 0.13, 11.0, 0.42, g);
    c = tr * mt + c * (1.0 - tr.a * mt);
  }
  // Dans l'eau, les gros blocs dépassent, cernés d'écume et de vase : on voit encore que ça bloque.
  if (eau > 0.01) {
    float remous = smoothstep(-0.55, 0.75, f + b.x * 0.9) * eau;
    sur(c, sol(vec2(0.0)) * 0.55 + vec3(0.150, 0.180, 0.150), remous * 0.78);
    float ecume = D(p, 1.1, vec2(g, 0.4) + vec2(0.010, 0.006) * t, 1.0).r;
    float autour = max(smoothstep(0.03, 0.40, b3.a) * m3, smoothstep(0.03, 0.40, b2.a) * m2 * 0.8);
    sur(c, vec3(0.90, 0.95, 0.95), max(autour, exp(-carre((f - 0.02) / 0.09)) * (1.0 - mer)) * smoothstep(0.32, 0.62, ecume) * eau * 0.70);
  }
  c = b2 * m2 + c * (1.0 - b2.a * m2);
  c = b3 * m3 + c * (1.0 - b3.a * m3);
  // De loin, quelques rochers énormes portent l'image à eux seuls.
  if (lo > 0.02) { vec4 b4 = bb[3]; float m4 = smoothstep(0.02, 0.16, f) * lo; c = b4 * m4 + c * (1.0 - b4.a * m4); }
  sur(c, vec3(0.030, 0.026, 0.034), smoothstep(0.0, 0.055, cache) * portee * 0.44);
  // Toutes les neuf secondes, un pan entier repart : une vague de poussière descend sur toute la largeur.
  const float DUREE = 9.0;
  float n = floor(t / DUREE), age = fract(t / DUREE) * DUREE;
  vec3 sable = mix(mix(vec3(0.60, 0.52, 0.42), pays * 1.42, 0.55), vec3(0.90, 0.93, 0.98), max(neige, mer));
  vec3 creuse = mix(sable * 0.44, vec3(0.47, 0.56, 0.66), max(neige, mer));
  // Le voile qu'elle laisse derrière elle, mince, que le vent emporte.
  float X = -0.85 + 1.98 * (1.0 - exp(-age * 0.62)), vq = D(p, 0.55, vec2(g * 2.0, n * 0.17) - normalize(VENT) * age * 0.035, 1.9).r;
  sur(c, sable * 0.92, smoothstep(0.38, 0.66, vq) * smoothstep(-0.10, 0.35, f + 0.25) * smoothstep(X + 0.05, X - 0.55, q.x) * smoothstep(0.2, 1.6, age) * smoothstep(7.5, 2.5, age) * 0.46);
  // La vague : trois rangs de bouffées serrées, les plus basses devant, nées d'un même front.
  int nv = int(min(uMarge * 100.0, 24.0));
  if (age < 7.6) for (int k = 0; k < nv; k++) {
    float ka = float(k), rang = floor(ka / 8.0);
    vec2 h = hasard2(vec2(ka + 3.0, n + floor(g * 700.0)));
    float y = ((mod(ka, 8.0) + 0.5 + (h.y - 0.5) * 0.8) / 4.0 - 1.0), ne = (2.0 - rang) * 0.42 + h.x * 0.25;
    float ax = max(age - ne, 0.0), x = -0.85 + (1.90 - 0.40 * y * y - (2.0 - rang) * 0.10) * (1.0 - exp(-ax * 0.62));
    float large = 0.30 + 0.50 * smoothstep(-0.6, 0.85, x), fin = smoothstep(7.4 - 0.9 * h.y, 3.0, age);
    vec2 e = p - (dir * x + tra * y * large) * AMPLE - normalize(VENT) * carre(max(age - 2.0, 0.0)) * 0.014;
    float ga = (0.085 + 0.135 * smoothstep(0.0, 4.5, ax)) * (0.80 + 0.55 * h.x) * (1.0 + 0.25 * lo);
    rouler(c, e, ga, smoothstep(0.0, 0.35, ax) * fin * 0.90, h + vec2(ax * 0.010, -ax * 0.022), creuse, min(sable * 1.22, vec3(0.99)), 0.0);
  }
  return c;
}`;

const SEISME = LOIN + BOUFFEE + `
/** Où en est l'onde k : son rayon, sa force, sa largeur, et le cap où elle frappe le plus fort. */
vec4 onde(int k, float t, float lo) {
  float n = t / 10.0 + float(k) / 3.0, f = fract(n);
  return vec4(f * 1.66 - 0.06, smoothstep(0.05, 0.26, f) * smoothstep(1.0, 0.50, f), (0.100 + 0.055 * f) * (1.0 + 0.30 * lo), floor(n) * 2.4 + float(k) * 2.1);
}
/** La distance à l'épicentre, un peu tordue par le pays : des courbes pures, qu'un bruit rendrait anguleuses. */
float portee(vec2 p, float a) { return length(p) + 0.050 * sin(p.x * 2.5 + a) + 0.045 * sin(p.y * 2.9 + a * 1.7) + 0.024 * sin(p.x * 4.8 - p.y * 4.1 + a * 2.3); }
/** Une onde ne frappe pas partout pareil : plus forte vers son cap. */
float vers_(vec2 p, float cap) { return 0.46 + 0.62 * smoothstep(-0.95, 0.75, dot(p / (length(p) + 0.35), vec2(cos(cap), sin(cap)))); }
/** Le sol qui se soulève : trois longues crêtes, plus raides devant que derrière, et le creux qui les suit. */
float houle(vec2 p, float t, float a, float lo) {
  float el = portee(p, a), h = 0.0;
  int nb = int(min(uMarge * 100.0, 3.0));
  for (int k = 0; k < nb; k++) {
    vec4 o = onde(k, t, lo);
    float x = (el - o.x) / o.z;
    h += (exp(-x * x * (x > 0.0 ? 1.15 : 0.75)) - 0.32 * exp(-carre(x + 2.1) * 0.6)) * o.y * vers_(p, o.w);
  }
  return h;
}
/** Le voile de poussière que l'onde arrache au sol : épais sur la crête, il traîne derrière elle et file sous le vent. */
float voile(vec2 p, float t, float a, float lo) {
  float tr = 0.0;
  int nb = int(min(uMarge * 100.0, 3.0));
  for (int k = 0; k < nb; k++) {
    vec4 o = onde(k, t, lo);
    float d = portee(p - normalize(VENT) * 0.06, a) - o.x;
    tr += smoothstep(0.20, -0.10, d) * exp(-max(-d, 0.0) * 3.2) * smoothstep(0.05, 0.45, o.x) * smoothstep(1.60, 0.80, o.x) * vers_(p, o.w);
  }
  return tr;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float lo = loin(), mer = auLarge(), a = g * 40.0;
  float eau = max(smoothstep(0.35, 0.75, liquide(p)), smoothstep(0.25, 0.45, textureLod(uMatiere, (uVue.xy + (uCentre.xy + p * R) / uVue.z) / vec2(4800.0, 3000.0), 4.0).r)) * mer, terre = 1.0 - eau;
  float zone = smoothstep(1.70, 1.10, r);
  // Le relief de l'onde : sa pente vers le jour, et l'ombre qu'elle porte derrière elle.
  float pas = max(0.030, 1.5 / R), h = houle(p, t, a, lo), pente = 0.0, cache = 0.0;
  int nr = int(min(uMarge * 100.0, 4.0));
  for (int k = 1; k < nr; k++) {
    float dk = k == 1 ? pas : float(k) * 0.055, hk = houle(p + JOUR * dk, t, a, lo);
    if (k == 1) pente = clamp((h - hk) / pas * 0.088, -1.0, 1.0);
    else cache = max(cache, (hk - h) * 0.15 - dk * 0.46);
  }
  pente *= zone;
  float ombre = smoothstep(0.0, 0.050, cache) * zone;
  // Le terrain lui-même se soulève : ce qui est haut se décale vers le haut de l'écran, et tremble au passage.
  vec3 s = sol(vec2(sin(t * 47.0), cos(t * 39.0)) * abs(h) * zone * 0.9 / R + vec2(0.0, h * zone * 0.100));
  float clair = max(pente, 0.0), noir = max(-pente, 0.0);
  vec3 leve = s * (1.0 + clair * vec3(1.20, 1.08, 0.90)) + clair * vec3(0.10, 0.085, 0.055);
  leve *= (1.0 - noir * vec3(0.62, 0.60, 0.52)) * (1.0 - ombre * 0.44);
  sur(c, leve, zone);
  // En mer : la même onde, en eau claire ; elle ne déferle que par places, en longues traînées d'écume.
  if (eau > 0.01) {
    vec2 w = vec2(0.010, 0.007) * t;
    float ec = volute(p * 2.6, w, g), fin = D(p, 1.35, vec2(g, 0.3) + w * 0.6, 1.1).g;
    float brise = smoothstep(0.40, 0.68, D(p, 0.42, vec2(g * 5.0, 0.7) + w * 0.8, 2.0).g + 0.30 * (ec - 0.5));
    float front = h * (0.30 + 1.25 * ec) * (0.42 + 0.72 * brise);
    sur(c, s * 0.75 + vec3(0.08, 0.27, 0.32), clamp(clair * 0.95 + max(h, 0.0) * 0.26, 0.0, 1.0) * eau * zone);
    sur(c, vec3(0.010, 0.050, 0.105), (noir * 0.55 + ombre * 0.25) * eau * zone);
    sur(c, vec3(0.46, 0.74, 0.82), smoothstep(0.26, 0.90, front) * eau * zone * 0.55);
    sur(c, vec3(0.94, 0.98, 1.0), smoothstep(0.38, 1.25, front * (0.35 + 1.25 * fin)) * eau * zone * 0.80);
    // Derrière l'onde, l'eau reste laiteuse un moment.
    sur(c, vec3(0.42, 0.68, 0.75), smoothstep(0.40, 0.70, ec) * voile(p, t, a, lo) * (0.35 + 0.65 * brise) * eau * zone * 0.42);
  }
  // La poussière, de la couleur du pays (blanche sur la neige), éclairée du nord-ouest, son ombre au sol.
  float du = (1.0 - mer) * terre;
  if (du > 0.01) {
    vec4 pa = terroir(-p, R * 0.95);
    float neige = smoothstep(0.52, 0.72, dot(pa.rgb, LUM));
    vec3 pays = vec3(pa.r, min(pa.g, pa.r * 0.88), min(pa.b, pa.r * 0.74 + 0.03));
    vec3 poudre = mix(mix(vec3(0.72, 0.60, 0.44), pays * (0.60 / max(dot(pays, LUM), 0.10)), 0.40), vec3(0.88, 0.93, 0.98), neige);
    vec2 w = normalize(VENT) * t * 0.026;
    float v0 = volute(p * 1.5, w, g), v1 = volute(p * 1.5 + JOUR * 0.10, w, g), tr = voile(p, t, a, lo);
    float dens = tr * (0.10 + 1.25 * smoothstep(0.36, 0.66, v0));
    sur(c, vec3(0.05, 0.035, 0.03), (1.0 - exp(-voile(p + JOUR * 0.14, t, a, lo) * 0.7)) * zone * du * 0.30);
    sur(c, mix(poudre * 0.70, min(poudre * 1.22 + 0.05, vec3(0.98)), clamp(0.50 + (v0 - v1) * 3.0, 0.0, 1.0)), (1.0 - exp(-dens * 1.9)) * zone * du * 0.80);
  }
  return c;
}`;

const VERS = LOIN + BOUFFEE + `
/** Le chemin du ver : une grande boucle irrégulière, parcourue à allure presque constante. */
vec2 route(float t, float g) {
  float a = t * 0.190 + g * 6.283;
  return vec2(cos(a), sin(a) * 0.86) * (0.74 + 0.15 * sin(a * 2.0 + g * 9.0) + 0.06 * sin(a * 3.0 + g * 21.0));
}
const float ALLURE = 0.148;
/** Où l'on est par rapport au ver : écart au chemin (signé), longueur derrière la tête (négative devant), et le sens « vers l'arrière ». */
vec4 champ(vec2 p, float t, float g) {
  vec4 m = vec4(9.0, 0.0, 1.0, 0.0);
  float pres_ = 99.0, dt = 0.74;
  float t0 = t + dt * 2.0, u = t;
  vec2 a = route(t0, g);
  int n = int(min(uMarge * 100.0, 28.0));
  for (int k = 0; k < n; k++) {
    vec2 b = route(t0 - float(k + 1) * dt, g), ab = b - a, e = p - a;
    float lo_ = length(ab), h = dot(e, ab) / (lo_ * lo_);
    vec2 pe = e - ab * clamp(h, 0.0, 1.0);
    float d = dot(pe, pe);
    if (d < pres_) {
      pres_ = d;
      u = t0 - (float(k) + clamp(h, 0.0, 1.0)) * dt;
    }
    a = b;
  }
  // Affiné sur la vraie courbe : sans cela, le bord du corps se verrait en facettes.
  float u0 = u;
  vec2 o = vec2(0.0), d1 = vec2(1.0, 0.0);
  for (int k = 0; k < 3; k++) {
    o = route(u, g);
    d1 = (route(u + 0.05, g) - route(u - 0.05, g)) / 0.10;
    if (k < 2) u = clamp(u + dot(p - o, d1) / max(dot(d1, d1), 1e-4), u0 - dt, u0 + dt);
  }
  vec2 ar_ = -normalize(d1), e = p - o;
  m = vec4(ar_.x * e.y - ar_.y * e.x, (t - u) * ALLURE, ar_);
  return m;
}
/** Un petit pas sur la carte, dans le repère du ver. */
vec2 pas_(vec4 m, vec2 d) { return vec2(m.z * d.y - m.w * d.x, dot(m.zw, d)); }
/** Le sol soulevé par le ver, puis, derrière lui, la tranchée affaissée entre deux levées de terre. */
float bosse(vec2 q, float w) {
  float x = abs(q.x) / w, s = q.y;
  float dos_ = exp(-pow(x, 2.4) * 1.15) * smoothstep(-0.20, 0.05, s) * smoothstep(1.35, 0.30, s);
  float vieux = smoothstep(0.45, 1.25, s) * smoothstep(2.70, 1.60, s);
  return dos_ + vieux * (0.42 * exp(-carre((x - 0.98) / 0.34)) - 0.46 * exp(-carre(x / 0.56)));
}
/** La hauteur de l'arche hors du sol : le corps sort par un trou, passe en l'air, rentre par l'autre. */
float arche(float s, float t) {
  float u = t - s / ALLURE;
  u = (u - (floor(u / 23.0) + 0.5) * 23.0) / 4.7;
  return 1.0 - u * u;
}
float CORPS = 1.62;
/** La grosseur du corps le long du ver : tête ronde, queue effilée. */
float gros(float s) { return s < 0.0 || s > CORPS ? 0.0 : 0.192 * sqrt(clamp(1.0 - carre(1.0 - min(s / 0.20, 1.0)), 0.0, 1.0)) * mix(1.0, 0.30, smoothstep(0.65, CORPS, s)) * sqrt(clamp((CORPS - s) / 0.42, 0.0, 1.0)); }
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float lo = loin(), eau = smoothstep(0.35, 0.75, liquide(p)), terre = 1.0 - eau, w = 0.215 * (1.0 + 0.25 * lo);
  vec4 m = champ(p, t, g);
  float n0 = D(p, 0.8, vec2(g, g * 2.0), 1.2).r - 0.5, n1 = D(p, 1.9, vec2(g * 3.0, g), 0.5).a - 0.5;
  vec2 q = m.xy + vec2(n0 * 0.045, n0 * 0.05);
  // Le relief du sol, éclairé du nord-ouest, et l'ombre qu'il porte.
  float h = bosse(q, w), pas = max(0.022, 1.3 / R);
  float pente = clamp((h - bosse(q + pas_(m, JOUR * pas), w)) / pas * 0.105, -1.0, 1.0), cache = 0.0;
  for (int k = 1; k < 4; k++) cache = max(cache, bosse(q + pas_(m, JOUR * 0.075 * float(k)), w) - h - 0.36 * float(k));
  float portee = smoothstep(2.3, 1.4, abs(q.x) / w) * smoothstep(-0.32, -0.12, q.y) * smoothstep(2.70, 1.8, q.y);
  vec3 s = sol(vec2(0.0, max(h, 0.0) * 0.060) + vec2(sin(t * 41.0), cos(t * 37.0)) * 0.6 / R * smoothstep(0.7, 0.0, abs(q.y)));
  vec3 pays = terroir(vec2(0.0), 18.0).rgb;
  float lp = dot(pays, LUM), neige = smoothstep(0.0, 0.07, pays.b - pays.r) * smoothstep(0.30, 0.45, lp) * terre;
  vec3 terreau = mix(mix(vec3(0.40, 0.30, 0.20), vec3(pays.r, min(pays.g, pays.r * 0.86), min(pays.b, pays.r * 0.72)) * (0.38 / max(lp, 0.1)), 0.62), vec3(0.62, 0.68, 0.76), neige);
  sur(c, s, portee * terre);
  // La terre retournée : par plaques sur la bosse, partout dans la tranchée, puis l'herbe et le sable la reprennent.
  float tourne = smoothstep(-0.05, 0.30, q.y) * smoothstep(1.35, 0.95, abs(q.x) / w) * smoothstep(2.65, 1.60, q.y);
  float plaques = smoothstep(-0.10, 0.22, n0 * 0.55 + n1 * 0.25 + tourne * 0.62 - 0.10);
  sur(c, terreau * (0.95 + n0 * 0.5 + n1 * 0.7 * (1.0 - lo)), plaques * tourne * terre * 0.90);
  // Le sol craque le long de la crête et devant la tête.
  float fend = abs(D(vec2(q.x * 1.5, q.y) + n0 * 0.05, 0.9, vec2(g * 5.0, g), 0.9).r - 0.5);
  sur(c, terreau * mix(0.16, 0.45, neige), smoothstep(0.050, 0.004, fend) * smoothstep(0.40, 0.95, h) * terre * 0.14);
  // En mer : le dos sombre sous la surface, la vague d'étrave et le sillage.
  if (eau > 0.01) {
    float ec = D(p, 1.05, vec2(g, 0.4) + vec2(0.010, 0.006) * t, 1.5).r, x = abs(q.x) / w;
    sur(c, vec3(0.010, 0.045, 0.075), smoothstep(0.25, 0.95, h) * eau * 0.72);
    float ouvre = 0.95 + 1.15 * max(q.y, 0.0);
    float v = exp(-carre((x - ouvre) / (0.20 + 0.18 * max(q.y, 0.0)))) * smoothstep(-0.16, 0.02, q.y) * smoothstep(1.7, 0.2, q.y);
    float etrave = exp(-carre((length(vec2(q.x, min(q.y, 0.0) * 1.1)) / w - 0.95) / 0.20)) * smoothstep(0.10, -0.03, q.y);
    float remous = smoothstep(ouvre, 0.2, x) * smoothstep(0.25, 0.7, q.y) * smoothstep(2.2, 0.8, q.y);
    sur(c, vec3(0.40, 0.68, 0.75), (v * 0.6 + remous * 0.5) * eau * 0.55);
    sur(c, vec3(0.93, 0.98, 1.0), (max(v, etrave) * smoothstep(0.30, 0.66, ec) + remous * smoothstep(0.50, 0.75, ec) * 0.7) * eau * 0.80);
  }
  vec3 clairT = mix(terreau * 1.9 + 0.10, vec3(0.75, 0.93, 1.0), eau);
  sur(c, min(clairT, vec3(0.98)), max(pente, 0.0) * portee * mix(0.62, 0.34, eau));
  sur(c, vec3(0.030, 0.026, 0.034), (max(-pente, 0.0) * 0.72 + smoothstep(0.0, 0.25, cache) * 0.34 * terre) * portee);
  // Les deux trous de l'arche : la terre crevée autour, le noir au fond.
  float ar = arche(m.y, t), pa = smoothstep(CORPS + 0.40, CORPS, m.y) * smoothstep(-0.10, 0.04, m.y);
  float cx = length(vec2(m.x / (w * 1.12), min(max(ar, -ar * 0.55), 1.0) * 1.35)) + n0 * 0.55 + n1 * 0.25;
  sur(c, mix(terreau * 0.62, vec3(0.86, 0.95, 0.98), eau), smoothstep(1.25, 0.75, cx) * pa * mix(0.80, 0.75 * smoothstep(0.30, 0.66, D(p, 0.85, vec2(g, 0.9) - vec2(0.012, 0.009) * t, 2.0).r), eau));
  sur(c, vec3(0.022, 0.016, 0.014), smoothstep(0.86, 0.30, cx) * pa * 0.80 * terre * smoothstep(CORPS + 0.40, CORPS * 0.8, m.y));
  // L'ombre de l'arche, d'autant plus loin qu'elle est haute.
  vec2 qo = m.xy + pas_(m, JOUR * 0.19 * clamp(ar, 0.0, 1.0));
  float ao = arche(qo.y, t), go = gros(qo.y) * (1.0 + 0.2 * lo);
  if (go > 0.0) sur(c, vec3(0.010, 0.010, 0.016), smoothstep(1.25, 0.70, abs(qo.x) / go) * smoothstep(0.05, 0.45, ao) * smoothstep(0.03, 0.11, go) * 0.52);
  // Le corps : un cylindre de cuir en anneaux qui se chevauchent ; ce qui est haut se décale vers le haut de l'écran.
  vec2 qc = m.xy + pas_(m, vec2(0.0, 0.085 * clamp(ar, 0.0, 1.0)));
  float ac = arche(qc.y, t), gc = gros(qc.y) * (1.0 + 0.2 * lo) * (1.0 + 0.10 * clamp(ac, 0.0, 1.0));
  if (gc > 0.0 && ac > 0.0) {
    float x = qc.x / gc, z = sqrt(max(0.0, 1.0 - x * x));
    float an = qc.y * 15.0 - x * x * 0.62, fa = fract(an), no = floor(an);
    float cuir = D(vec2(qc.y, x * 0.16), 1.6, vec2(g, 0.3), 0.6).a, tache = D(vec2(qc.y, x * 0.14), 0.6, vec2(g * 3.0, 0.7), 1.0).r;
    // Chaque anneau est bombé, plus haut devant, et recouvre le suivant.
    vec3 no_ = normalize(vec3(vec2(-m.w, m.z) * x + m.zw * (fa - 0.45) * 0.50, z * 0.95 + 0.12));
    float jour = clamp(dot(no_, normalize(vec3(JOUR, 0.75))), 0.0, 1.0);
    vec3 peau = mix(vec3(0.30, 0.215, 0.165), vec3(0.62, 0.475, 0.345), clamp(tache * 1.1 - 0.05 + (hasard(vec2(no, 3.0)) - 0.5) * 0.25, 0.0, 1.0));
    peau = mix(peau, vec3(0.50, 0.30, 0.235), smoothstep(0.55, 0.95, abs(x)) * 0.5);
    vec3 col = peau * (0.20 + 1.42 * jour) * (0.78 + 0.44 * cuir);
    col *= 1.0 - 0.52 * smoothstep(0.76, 1.0, fa) - 0.26 * smoothstep(0.12, 0.0, fa);
    col *= 0.90 + 0.10 * sin(qc.y * 94.0 - x * x * 3.9 + cuir * 3.0);
    // Une crête de plaques sur le dos, et l'éclat du jour sur le cuir.
    float crete = smoothstep(0.17, 0.11, abs(x) + (fa - 0.4) * 0.10);
    col = mix(col, vec3(0.80, 0.70, 0.54) * (0.25 + 1.0 * jour) * (1.0 - 0.75 * smoothstep(0.72, 0.95, fa)), crete * 0.55);
    col += vec3(1.0, 0.90, 0.74) * pow(jour, 14.0) * 0.30;
    // La gueule, tout devant : des lèvres de chair, une couronne de dents, le noir de la gorge.
    float cr = length(vec2(x * 0.98, (qc.y - 0.092) / 0.080)), ca = atan(qc.y - 0.092, x * 0.080);
    if (cr < 1.1) {
      float bee = 0.80 + 0.08 * sin(t * 1.7), dn = abs(fract(ca * 3.5014) - 0.5) * 2.0, pr = (bee - cr) / 0.34;
      col = mix(col, vec3(0.46, 0.130, 0.095) * (0.45 + 0.9 * jour), smoothstep(bee + 0.12, bee, cr));
      col = mix(col, vec3(0.018, 0.006, 0.008), smoothstep(bee - 0.10, bee - 0.36, cr));
      col = mix(col, vec3(0.94, 0.87, 0.73) * (0.55 + 0.6 * jour), smoothstep(0.0, 0.10, pr) * smoothstep(0.16, -0.10, dn - (1.0 - pr) * 0.75) * step(pr, 1.0));
    }
    // Près des trous, la terre colle au corps ; en mer, l'écume.
    float colle = smoothstep(0.42, 0.04, ac + n1 * 0.5) * smoothstep(0.85, 1.15, cr);
    col = mix(col, mix(terreau * (0.5 + 0.7 * jour), vec3(0.86, 0.94, 0.97), eau), colle * 0.85);
    sur(c, col, smoothstep(1.0, 1.0 - max(0.05, 1.4 / (gc * R)), abs(x)) * smoothstep(0.0, 0.10, ac) * smoothstep(0.030, 0.060, gc));
  }
  // La poussière : elle jaillit des deux trous et de la tête, puis part sous le vent.
  vec3 poudre = mix(mix(terreau * 1.75 + 0.06, vec3(0.88, 0.93, 0.98), neige), vec3(0.95, 0.98, 1.0), eau);
  int nb = int(min(uMarge * 100.0, 14.0));
  for (int k = 0; k < nb; k++) {
    float ka = float(k), tt = t / 3.4 + ka * 0.7548777, vie = fract(tt), ne = t - vie * 3.4;
    vec2 a = hasard2(vec2(ka + 3.0, floor(tt) + floor(g * 700.0)));
    // Né sous la tête, ou au bord d'un trou quand le corps y passe.
    float W = (floor(ne / 23.0) + 0.5) * 23.0, ou = k < 5 ? ne : k < 10 ? W - 4.5 : W + 4.5, passe = ne - ou;
    float force = k < 5 ? 0.62 : smoothstep(-0.4, 0.3, passe) * smoothstep(CORPS / ALLURE + 0.6, CORPS / ALLURE - 1.0, passe);
    if (force <= 0.0) continue;
    vec2 e = p - route(ou, g) - (a - 0.5) * 0.30 - normalize(VENT) * vie * 0.34;
    rouler(c, e, (0.075 + 0.13 * pow(vie, 0.6)) * (0.8 + 0.6 * a.x), force * smoothstep(0.0, 0.10, vie) * smoothstep(1.0, 0.30, vie) * 0.80, a + vec2(0.0, vie * 0.05), mix(poudre * 0.42, vec3(0.42, 0.56, 0.64), max(eau, neige)), min(poudre, vec3(0.98)), 0.0);
  }
  return c * smoothstep(1.68, 1.35, r);
}`;

const VER_SURGI = BOUFFEE + `
/** Le sol crevé autour du trou : un bourrelet de terre soulevée, le vide au milieu. */
float leve(vec2 p, float g) {
  float r = length(p), n = D(p, 0.42, vec2(g, g * 3.0), 1.8).r - 0.5, m = D(p, 1.3, vec2(g * 4.0, g), 0.9).r - 0.5;
  float a = r + n * 0.26;
  return exp(-carre((a - 0.60) / 0.20)) * (0.75 + m * 1.3) + 0.22 * exp(-carre((a - 0.95) / 0.20)) * (1.0 + m * 2.0) - smoothstep(0.56, 0.34, a) * 0.9;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float eau = smoothstep(0.35, 0.75, liquide(p)), terre = 1.0 - eau, noy = max(eau, auLarge());
  float n0 = D(p, 0.8, vec2(g, g * 2.0), 1.2).r - 0.5, n1 = D(p, 2.2, vec2(g * 3.0, g), 0.5).a - 0.5;
  vec4 pa = terroir(-p, R * 1.1);
  float lp = dot(pa.rgb, LUM), neige = smoothstep(0.0, 0.07, pa.b - pa.r) * smoothstep(0.30, 0.45, lp) * terre;
  vec3 terreau = mix(mix(vec3(0.40, 0.30, 0.20), vec3(pa.r, min(pa.g, pa.r * 0.86), min(pa.b, pa.r * 0.72)) * (0.38 / max(lp, 0.1)), 0.62), vec3(0.60, 0.65, 0.73), neige);
  // Le sol : il se bombe, craque en étoile, et la terre du fond s'y répand.
  float h = leve(p, g), pas = max(0.022, 1.3 / R), pente = clamp((h - leve(p + JOUR * pas, g)) / pas * 0.13, -1.0, 1.0), cache = 0.0;
  for (int k = 1; k < 4; k++) cache = max(cache, leve(p + JOUR * 0.07 * float(k), g) - h - 0.34 * float(k));
  float portee = smoothstep(1.35, 0.85, r + n0 * 0.4);
  float a = atan(p.y, p.x), rayon = abs(D(vec2(cos(a), sin(a)) * 0.42 + p * 0.55, 0.9, vec2(g * 5.0, g), 1.2).r - 0.5);
  sur(c, sol(vec2(0.0, max(h, 0.0) * 0.05)), portee * terre);
  sur(c, terreau * mix(0.20, 0.45, neige), smoothstep(0.026, 0.004, rayon) * smoothstep(1.22, 0.80, r) * terre * 0.70);
  sur(c, terreau * (0.92 + n0 * 0.6 + n1 * 0.8), smoothstep(1.05, 0.70, r + n0 * 0.55 + n1 * 0.15) * terre * 0.95);
  sur(c, min(terreau * 1.9 + 0.10, vec3(0.98)), max(pente, 0.0) * portee * terre * 0.62);
  sur(c, vec3(0.030, 0.024, 0.030), (max(-pente, 0.0) * 0.70 + smoothstep(0.0, 0.25, cache) * 0.40) * portee * terre);
  sur(c, vec3(0.018, 0.012, 0.012), smoothstep(0.52, 0.36, r + n0 * 0.20) * terre * 0.92);
  // En mer, l'eau bouillonne en couronnes qui s'écartent.
  if (eau > 0.01) {
    float ec = D(p, 0.95, vec2(g, 0.4) + vec2(0.011, 0.007) * t, 1.5).r, onde = pow(0.5 + 0.5 * sin(r * 15.0 - t * 3.2 + n0 * 5.0), 3.0);
    sur(c, vec3(0.015, 0.060, 0.090), smoothstep(1.05, 0.55, r + n0 * 0.3) * eau * 0.60);
    sur(c, vec3(0.92, 0.97, 1.0), (smoothstep(0.92, 0.52, r + n0 * 0.5) * smoothstep(0.30, 0.62, ec) + onde * smoothstep(1.35, 0.65, r) * smoothstep(0.40, 0.66, ec) * 0.75) * eau * 0.85);
  }
  // Le corps jaillit du trou, se courbe et cherche sa proie ; de temps en temps il se dresse d'un coup et rugit.
  float rug = smoothstep(0.0, 0.35, fract(t / 7.0) * 7.0) * smoothstep(2.6, 1.3, fract(t / 7.0) * 7.0);
  vec2 pied = vec2(0.20, 0.27), tete = vec2(-0.34 + 0.15 * sin(t * 0.47), -0.50 + 0.07 * cos(t * 0.71)) + vec2(-0.05, -0.09) * rug;
  tete += vec2(sin(t * 33.0), cos(t * 29.0)) * 0.006 * rug;
  vec2 axe = normalize(tete - pied), flan = vec2(-axe.y, axe.x), cou = pied + (tete - pied) * 0.52 + flan * (0.17 * sin(t * 0.47 + 0.9) + 0.10);
  // Le pied est tout entier dans l'eau, ou tout entier dans la terre : le rivage ne le coupe pas.
  float mouille = max(smoothstep(0.35, 0.75, liquide(pied)), auLarge());
  // Son ombre s'allonge au sud-est.
  for (int k = 0; k < 8; k++) { float f = float(k) / 7.0; sur(c, vec3(0.010, 0.010, 0.016), smoothstep(0.36, 0.16, length(p - pied - vec2(0.62, 0.70) * f - (cou - pied) * 0.4 * f)) * 0.24); }
  // Peint de la tête vers le pied : chaque tranche ne montre que ce que les précédentes laissent voir.
  vec4 k_ = vec4(0.0);
  float ann = 13.0;
  int na = int(min(uMarge * 100.0, 56.0));
  for (int k = 0; k < na && k_.a < 0.98; k++) {
    float f = 1.0 - float(k) / 55.0, gf = 1.0 - f;
    vec2 o = pied * gf * gf + cou * 2.0 * gf * f + tete * f * f, e = p - o;
    float fr = fract(f * ann), no = floor(f * ann);
    // Chaque anneau se bombe et déborde sur le suivant.
    float ra = (0.262 - 0.050 * sin(f * 2.9) + 0.052 * smoothstep(0.72, 1.0, f)) * (0.93 + 0.085 * sqrt(clamp(sin(fr * 3.14159), 0.0, 1.0)));
    float l = length(e);
    if (l > ra * 1.02) continue;
    vec2 d = e / max(l, 1e-3);
    float dosx = dot(d, flan), bord = l / ra;
    float an = atan(d.y, d.x), cuir = D(vec2(an * 0.30, f * 1.1), 1.5, vec2(g, 0.3), 0.7).a, tache = D(vec2(an * 0.20, f * 0.8), 0.62, vec2(g * 3.0, 0.7), 1.0).r;
    float jour = clamp(dot(vec3(flan * dosx, sqrt(max(0.0, 1.0 - dosx * dosx)) * 0.92), normalize(vec3(JOUR, 0.80))) + 0.10 + 0.14 * dot(axe, JOUR) * (fr - 0.5), 0.0, 1.0);
    vec3 peau = mix(vec3(0.225, 0.150, 0.115), vec3(0.560, 0.405, 0.285), clamp(tache * 1.3 - 0.15 + (hasard(vec2(no, 3.0)) - 0.5) * 0.18, 0.0, 1.0));
    // Le ventre est plus clair et plissé ; les flancs portent des plaques de corne sombres.
    float plaque = smoothstep(0.42, 0.62, abs(dosx)) * smoothstep(0.10, 0.24, fr) * smoothstep(0.94, 0.80, fr);
    peau = mix(peau, vec3(0.640, 0.470, 0.345), smoothstep(0.55, 0.0, abs(dosx)) * 0.45);
    peau = mix(peau, vec3(0.185, 0.135, 0.115), plaque * 0.72);
    vec3 col = peau * (0.20 + 1.55 * jour) * (0.70 + 0.60 * cuir);
    col *= mix(0.26, 1.0, smoothstep(0.0, 0.26, fr) * smoothstep(1.0, 0.90, fr)) * mix(0.55, 1.0, smoothstep(0.02, 0.42, f));
    col += vec3(1.0, 0.90, 0.74) * (pow(jour, 9.0) * 0.20 + plaque * pow(jour, 5.0) * 0.20) * smoothstep(0.15, 0.5, fr);
    // La lumière du ciel ourle le côté à l'ombre.
    col += vec3(0.16, 0.20, 0.27) * smoothstep(0.88, 1.0, bord) * (1.0 - jour) * 0.55;
    col = mix(col, mix(terreau * (0.35 + 0.9 * jour), vec3(0.80, 0.90, 0.94) * (0.55 + 0.5 * jour), mouille), smoothstep(0.26, 0.02, f + n1 * mix(0.35, 0.10, mouille)) * 0.88);
    float al = smoothstep(1.0, 1.0 - max(0.02, 1.5 / (ra * R)), bord);
    k_ += vec4(col, 1.0) * al * (1.0 - k_.a);
  }
  c = k_ + c * (1.0 - k_.a);
  // La gueule, vue de trois quarts : une collerette de lèvres, puis des rangs de crocs courbes, puis la gorge.
  vec2 e = p - tete;
  e = vec2(dot(e, flan), dot(e, axe));
  e.y = (e.y - 0.030) / 0.84;
  e /= 0.302 * (1.0 + 0.07 * rug);
  vec2 jl = vec2(dot(JOUR, flan), dot(JOUR, axe));
  float l = length(e), an = atan(e.y, e.x), jour = dot(e / max(l, 1e-3), jl), bat = 0.80 + 0.045 * sin(t * 1.6) + 0.11 * rug;
  if (l < 1.12) {
    float irr = D(e / max(l, 1e-3) * 0.5, 0.45, vec2(g, g * 3.0), 1.6).r - 0.5;
    // Douze lobes de corne bordent la gueule.
    float lob = abs(fract(an * 1.90986 + irr * 0.5) - 0.5) * 2.0, bordl = 1.02 + 0.050 * sqrt(max(0.0, 1.0 - lob * lob)) - 0.05 * lob;
    float cor = clamp(0.40 + jour * 0.58 + irr * 0.6, 0.0, 1.0) * (1.0 - 0.62 * smoothstep(0.70, 1.0, lob)), rond = (l - bat) / max(bordl - bat, 0.05);
    vec3 levre = mix(vec3(0.115, 0.070, 0.055), vec3(0.690, 0.500, 0.365), clamp(cor * (0.55 + 0.75 * sin(clamp(rond, 0.0, 1.0) * 3.0)), 0.0, 1.0));
    levre += vec3(1.0, 0.9, 0.75) * pow(clamp(jour, 0.0, 1.0), 4.0) * 0.16 * smoothstep(0.35, 0.6, rond) * smoothstep(0.95, 0.7, rond);
    float bx = 1.6 / (0.30 * R);
    sur(c, levre, smoothstep(bordl + bx, bordl - bx, l));
    // Dedans, la lumière s'inverse : la paroi opposée au jour la reçoit. La chair est humide, plissée en anneaux.
    float rr = l * (1.0 + irr * 0.12), x = rr / bat, prof_ = smoothstep(1.0, 0.18, x);
    float plis = 0.5 + 0.5 * sin(an * 24.0 + irr * 18.0 + x * 3.0), gorge = 0.5 + 0.5 * sin(log(max(x, 0.05)) * 13.0 + t * 1.5);
    vec3 chair = mix(vec3(0.120, 0.018, 0.018), vec3(0.600, 0.150, 0.105), clamp(0.40 - jour * 0.50 + plis * 0.20 + gorge * 0.16, 0.0, 1.0)) * (1.0 - 0.97 * smoothstep(0.15, 0.78, prof_));
    chair += vec3(1.0, 0.72, 0.62) * pow(clamp(-jour, 0.0, 1.0), 6.0) * smoothstep(0.55, 0.9, plis) * smoothstep(0.35, 0.70, x) * 0.24;
    sur(c, chair, smoothstep(1.0 + bx, 1.0 - bx, x));
    // Trois rangs de crocs, du fond vers le bord : longs, courbes, inégaux.
    for (int k = 2; k >= 0; k--) {
      float f = float(k), nb = 22.0 - f * 5.0, base = 1.02 - f * 0.235, av0 = (an + f * 0.41) * nb / 6.28318;
      for (int m = 0; m < 2; m++) {
        float cel = floor(av0 + (m == 0 ? 0.0 : fract(av0) > 0.5 ? 1.0 : -1.0)), no = mod(cel, nb), ha = hasard(vec2(no, f + 5.0)), hb = hasard(vec2(no, f + 15.0));
        float lon = (0.36 - f * 0.075) * (0.60 + 0.60 * ha), pr = (base - x) / lon;
        if (pr < 0.0 || pr > 1.0) continue;
        float cx = (av0 - cel - 0.5) * 2.0 - (hb - 0.5) * 0.5 - (hb - 0.5) * 0.9 * pr * pr, la = 0.50 * pow(1.0 - pr, 0.75) * (0.75 + 0.35 * hb);
        float px = 2.0 / (max(x, 0.12) * bat * 6.283 / nb * 0.30 * R);
        float flanc = clamp(0.5 + cx / max(la, 0.04) * 0.55 * sign(dot(vec2(-e.y, e.x), jl)), 0.0, 1.0);
        vec3 os = mix(vec3(0.330, 0.205, 0.125), vec3(0.985, 0.930, 0.800), clamp(flanc * 0.85 + 0.12, 0.0, 1.0));
        os = mix(vec3(0.360, 0.120, 0.075), os, smoothstep(0.0, 0.30, pr)) * (1.0 - f * 0.30);
        sur(c, vec3(0.020, 0.004, 0.006), smoothstep(la + 0.42, la, abs(cx - 0.12)) * 0.55);
        sur(c, os, smoothstep(la + px, la - px, abs(cx)));
      }
    }
    // Des filets de bave quand il rugit.
    float bave = smoothstep(0.035, 0.0, abs(sin(an * 3.0 + g * 20.0 + irr))) * smoothstep(1.0, 0.8, x) * smoothstep(0.35, 0.6, x) * rug;
    sur(c, vec3(0.85, 0.80, 0.70), bave * 0.35);
  }
  // Des mottes sautent du trou quand il se dresse.
  float am = fract(t / 7.0) * 7.0;
  int nm = int(min(uMarge * 100.0, 12.0));
  if (am < 1.7) for (int k = 0; k < nm; k++) {
    vec3 h = alea(floor(t / 7.0) * 17.0 + float(k) + 90.0);
    float am2 = h.x * 6.283, vm = am / (1.0 + 0.6 * h.y);
    if (vm > 1.0) continue;
    vec2 pm = pied + vec2(cos(am2), sin(am2)) * (0.30 + (0.55 + 0.45 * h.z) * vm) + vec2(-0.10, -0.42) * vm * (1.0 - vm) * 2.0;
    vec2 em = tour(am * 5.0 + h.z * 6.0) * (p - pm);
    float tm = 0.016 + 0.024 * h.y * h.y;
    sur(c, vec3(0.02), smoothstep(tm * 1.8, tm * 0.4, length(p - pm - vec2(0.05, 0.07) * (0.3 + 4.0 * vm * (1.0 - vm)))) * 0.4);
    sur(c, mix(terreau, vec3(0.85, 0.93, 0.97), noy) * (0.75 + 0.7 * h.z), smoothstep(tm, tm * 0.6, max(abs(em.x), abs(em.y) * 1.3)));
  }
  // La poussière jaillit du trou, retombe tout autour et part sous le vent ; en mer, des gerbes.
  vec3 poudre = mix(mix(terreau * 1.75 + 0.06, vec3(0.88, 0.93, 0.98), neige), vec3(0.95, 0.98, 1.0), noy);
  int nb = int(min(uMarge * 100.0, 12.0));
  for (int k = 0; k < nb; k++) {
    float ka = float(k), tt = t / 3.8 + ka * 0.7548777, vie = fract(tt);
    vec2 h2 = hasard2(vec2(ka + 3.0, floor(tt) + floor(g * 700.0)));
    // Jamais devant la gueule : la poussière reste au pied, surtout au sud.
    float an2 = 0.25 + 2.7 * h2.x + (k % 3 == 0 ? 3.0 : 0.0);
    vec2 e2 = p - vec2(cos(an2), sin(an2)) * (0.50 + 0.32 * sqrt(vie)) - normalize(VENT) * vie * 0.30;
    vec2 ce = p - e2 - tete;
    rouler(c, e2, (0.10 + 0.17 * pow(vie, 0.6)) * (0.8 + 0.5 * h2.y), smoothstep(0.0, 0.10, vie) * smoothstep(1.0, 0.30, vie) * smoothstep(0.55, 0.80, length(ce)) * 0.80, h2 + vec2(0.0, vie * 0.05), mix(poudre * 0.42, vec3(0.42, 0.56, 0.64), max(noy, neige)), min(poudre, vec3(0.98)), 0.0);
  }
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

const RADIATION = LOIN + CRATERE + BOUFFEE + `
/** Un éclat de coque : une plaque de métal tordue, à demi enfouie, avec son ombre et sa tranche encore chaude. */
void eclat(inout vec4 c, vec2 e, float ta, vec3 h, float bat, float terre) {
  if (dot(e, e) > ta * ta * 9.0) return;
  sur(c, vec3(0.020, 0.018, 0.018), smoothstep(1.5, 0.5, length(e - vec2(0.45, 0.58) * ta) / ta) * 0.62);
  c.rgb += vec3(0.62, 0.78, 0.32) * exp(-dot(e, e) / (ta * ta * 3.2)) * 0.13 * bat;
  vec2 q = tour(h.x * 6.283) * e / ta;
  q.x += q.y * q.y * 0.35;
  float d = max(max(abs(q.x) - 0.85, abs(q.y) - 0.42 - 0.14 * q.x), dot(q, vec2(0.62, 0.78)) - 0.55 - 0.2 * h.y), px = 1.3 / (ta * R);
  float jour = clamp(0.50 + 0.45 * dot(tour(h.x * 6.283) * JOUR, vec2(0.25, q.y * 1.8)) + q.x * 0.18, 0.0, 1.0);
  vec3 metal = mix(vec3(0.115, 0.118, 0.115), vec3(0.560, 0.555, 0.520), jour) * (0.72 + 0.56 * D(q, 0.30, h.xy, 1.0).r);
  metal = mix(metal, vec3(0.36, 0.22, 0.12), smoothstep(0.50, 0.66, D(q, 0.36, h.yx, 1.2).r) * 0.6);
  sur(c, metal, smoothstep(px, -px, d) * mix(0.6, 1.0, terre));
  sur(c, vec3(0.90, 1.0, 0.62), smoothstep(px * 1.6 + 0.05, 0.0, abs(d + 0.03)) * smoothstep(0.1, 0.7, q.x) * bat * 0.75);
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  float lo = loin();
  // Un lac pris dans la zone s'est asséché : verdi, il passerait pour de l'acide. Seul le large reste de l'eau.
  float terre = 1.0 - auLarge() * max(smoothstep(0.35, 0.75, liquide(p)), smoothstep(0.25, 0.45, textureLod(uMatiere, (uVue.xy + (uCentre.xy + p * R) / uVue.z) / vec2(4800.0, 3000.0), 4.0).r));
  float a = atan(p.y, p.x), n1 = D(p, 0.55, vec2(g * 2.0, g), 1.6).r - 0.5, n2 = D(p, 1.5, vec2(g, g * 3.0), 0.9).r - 0.5;
  float ro = r + 0.10 * sin(a * 3.0 + g * 40.0) + 0.06 * sin(a * 5.0 + g * 90.0) + n1 * 0.55 + n2 * 0.18;
  float mort = smoothstep(1.28, 0.62, ro), lisiere = smoothstep(1.62, 1.10, ro) * (1.0 - mort);
  vec2 air = (textureLod(uVagues, p * 0.80 + vec2(0.018, -0.030) * t, niveau(0.80) + 1.2).xy - 0.5) * 2.0;
  vec3 s = sol(air * 0.014 * mort);
  float lum = dot(s, LUM);
  vec4 pa = terroir(vec2(0.0), 14.0);
  float vert = smoothstep(0.0, 0.10, pa.g - max(pa.r, pa.b));
  // À la lisière la vie recule : le feuillage roussit, puis tombe.
  sur(c, mix(s, vec3(0.36, 0.235, 0.115) * (0.45 + 1.7 * lum), 0.78), lisiere * terre * vert * 0.88);
  // La terre morte : cendre et sol nu, le relief du pays reste entier dessous.
  vec3 cendre = min(vec3(lum) * vec3(1.02, 0.97, 0.87) * 1.05 + vec3(0.165, 0.158, 0.140), vec3(0.64, 0.62, 0.57));
  cendre *= 0.86 + n2 * 0.9 + n1 * 0.4;
  sur(c, mix(mix(s, vec3(lum) * vec3(0.62, 0.74, 0.72) + vec3(0.035, 0.050, 0.045), 0.80), cendre, terre), mort * 0.95);
  // Le souffle a couché la terre en rayons, sombres près du cœur.
  float rai = D(vec2(cos(a), sin(a)) * 0.55 + p * 0.12, 1.1, vec2(g * 7.0, g), 1.0).r;
  sur(c, vec3(0.055, 0.050, 0.045), smoothstep(0.46, 0.62, rai) * smoothstep(1.05, 0.25, r + n1 * 0.4) * terre * 0.40);
  // Le cratère de la chute, et ses rebonds.
  for (int k = 0; k < 3; k++) {
    vec3 h = alea(float(k) + 61.0);
    float an = h.x * 6.283;
    if (k == 0) cratere(c, p, 0.46 * (1.0 + 0.25 * lo), g, 0.60, terre);
    else cratere(c, p - vec2(cos(an), sin(an)) * (0.62 + 0.20 * h.y), 0.085 + 0.05 * h.z, h.y, 0.5, terre);
  }
  float pouls = 0.80 + 0.20 * sin(t * 1.15 + g * 20.0) + 0.06 * sin(t * 7.3);
  // Le cœur d'un réacteur, crevé : une coque sombre à demi enfouie, et la lumière qui s'en échappe.
  vec2 q = p / (0.250 * (1.0 + 0.35 * lo));
  float rq = length(q), aq = atan(q.y, q.x), px = 1.4 / (0.250 * R);
  c.rgb += (s * 0.7 + 0.12) * vec3(0.86, 0.95, 0.48) * exp(-r * r * 9.0) * 0.85 * pouls;
  c.rgb += (s * 0.7 + 0.08) * vec3(0.70, 0.82, 0.38) * exp(-r * r * 1.9) * (0.13 + 0.20 * lo) * pouls;
  if (rq < 2.2) {
    float dech = 0.08 * sin(aq * 7.0 + g * 30.0) + 0.05 * sin(aq * 17.0 + g * 80.0);
    float trou = smoothstep(0.56, 0.72, D(vec2(cos(aq), sin(aq)) * 0.42, 0.62, vec2(g * 3.0, g), 1.6).r + 0.10 * sin(aq * 2.0 + g * 9.0));
    float dehors = 1.0 - 0.14 * trou, dedans = 0.60 + dech + 0.42 * trou;
    sur(c, vec3(0.012), smoothstep(1.45, 0.75, length(q - vec2(0.20, 0.26))) * 0.70);
    // Le fond, blanc au centre, vert pâle contre la paroi.
    float ch = smoothstep(0.66, 0.0, rq + (D(q, 0.25, vec2(g) + 0.010 * t, 1.0).r - 0.5) * 1.1 + 0.07 * sin(aq * 3.0 + g * 50.0 + t * 0.2));
    sur(c, mix(mix(vec3(0.050, 0.056, 0.040), vec3(0.52, 0.60, 0.22), smoothstep(0.02, 0.50, ch * pouls)), vec3(1.0, 1.0, 0.88), smoothstep(0.30, 0.72, ch * pouls)), smoothstep(dedans + 0.10, dedans - 0.02, rq));
    // Dedans, des membrures sombres qui convergent, à contre-jour.
    float memb = smoothstep(0.30, 0.10, abs(fract(aq * 1.4324 + g) - 0.5) * 2.0) * smoothstep(0.26, 0.42, rq) * smoothstep(dedans + 0.02, dedans - 0.06, rq);
    float anneau = smoothstep(0.045, 0.020, abs(rq - 0.36));
    sur(c, vec3(0.040, 0.044, 0.036), max(memb, anneau * 0.8) * 0.85);
    // La coque : une paroi épaisse, déchirée, éclairée du nord-ouest dehors et par le cœur dedans.
    float coque = smoothstep(dedans - px, dedans + px, rq) * smoothstep(dehors + px, dehors - px, rq);
    float mi = clamp((rq - dedans) / max(dehors - dedans, 0.05), 0.0, 1.0), jour = clamp(0.40 + 0.55 * dot(q / max(rq, 1e-3), JOUR) * (mi * 2.0 - 0.6), 0.0, 1.0);
    vec3 metal = mix(vec3(0.095, 0.098, 0.096), vec3(0.620, 0.610, 0.570), jour) * (0.70 + 0.60 * D(q, 0.30, vec2(g, 0.4), 0.8).r);
    metal *= 1.0 - 0.45 * smoothstep(0.05, 0.02, abs(fract(aq * 1.9099) - 0.5) - 0.40);
    metal = mix(metal, vec3(0.34, 0.20, 0.11), smoothstep(0.50, 0.68, D(q, 0.42, vec2(0.3, g), 1.0).r) * 0.55);
    metal += vec3(0.66, 0.80, 0.34) * smoothstep(0.35, 0.0, mi) * 0.42 * pouls;
    sur(c, metal, coque * mix(0.75, 1.0, terre));
    c.rgb += vec3(0.80, 0.92, 0.50) * exp(-rq * rq * 2.2) * 0.26 * pouls;
  }
  // Les morceaux de la coque, projetés tout autour.
  int ne = int(min(uMarge * 100.0, 9.0));
  for (int k = 0; k < ne; k++) {
    vec3 h = alea(float(k) + 21.0);
    float an = float(k) * 2.39996 + g * 6.283, rk = 0.50 + 0.17 * sqrt(float(k)) + 0.14 * (h.x - 0.5);
    eclat(c, p - vec2(cos(an), sin(an)) * rk, (0.046 + 0.060 * h.z * h.z) * (1.0 + 0.5 * lo), h, 0.62 + 0.38 * sin(t * (0.8 + h.y * 0.9) + h.z * 6.283), terre);
  }
  // Une vapeur pâle monte du cœur, éclairée par-dessous, et se couche sous le vent.
  int nv = int(min(uMarge * 100.0, 8.0));
  for (int k = 0; k < nv; k++) {
    float ka = float(k), tt = t / 7.5 + ka * 0.7548777, vie = fract(tt);
    vec2 h = hasard2(vec2(ka + 5.0, floor(tt) + floor(g * 700.0)));
    vec2 e = p - (h - 0.5) * 0.16 - normalize(VENT) * (0.10 + vie * 0.92) - vec2(0.0, -0.10) * vie;
    vec3 chaude = vec3(0.30, 0.36, 0.15) * exp(-vie * 4.5);
    rouler(c, e, 0.070 + 0.200 * pow(vie, 0.7), smoothstep(0.0, 0.14, vie) * smoothstep(1.0, 0.25, vie) * 0.74, h + vec2(0.0, vie * 0.06), vec3(0.205, 0.215, 0.170) + chaude, min(vec3(0.700, 0.715, 0.600) + chaude, vec3(1.0)), 0.0);
  }
  // Des particules crépitent partout.
  float e = clamp(R / 60.0, 0.8, 2.2);
  for (int k = 0; k < 2; k++) {
    float pas = (10.0 + float(k) * 6.0) * e;
    vec2 ce = (p * R + vec2(sin(t * 0.7 + float(k)) * 2.0, t * (4.0 + float(k) * 3.0)) * e) / pas + float(k) * 9.3;
    vec3 h = vec3(hasard2(ce), hasard(ce + 33.0));
    float vie = fract(t * (0.40 + h.x * 0.55) + h.z), x = length((fract(ce) - 0.2 - h.xy * 0.6) * pas) / e;
    c.rgb += vec3(0.86, 1.0, 0.56) * (smoothstep(0.8, 0.2, x) + 0.14 * exp(-x * 0.7)) * step(0.68, h.z) * smoothstep(0.0, 0.10, vie) * smoothstep(0.70, 0.25, vie) * smoothstep(1.10, 0.20, r) * 0.75;
  }
  return c;
}`;

const PLUIE = GOUTTES + BOUFFEE + AMAS + `
vec4 effet(vec2 p, float r, float t, float g) {
  // Un front pluvieux : des cumulus gris-bleu, clairsemés, et entre eux le pays trempé sous l'averse.
  vec4 c = amas(p * 0.74, t, g + 0.17, 20.0, 38.0, 0.200, vec3(0.330, 0.375, 0.450), vec3(0.890, 0.910, 0.940), vec3(0.150, 0.180, 0.235), vec3(0.560, 0.605, 0.670), vec3(0.0), vec3(0.0));
  // De loin en loin, une éclaircie : la nuée s'y déchire.
  float ouvre_ = 1.0 - 0.96 * smoothstep(0.47, 0.63, D(p, 0.40, vec2(g * 7.0, g) - normalize(VENT) * t * 0.0045, 2.2).r);
  c *= smoothstep(0.0, 1.0, ouvre_);
  float libre = 1.0 - smoothstep(0.02, 0.30, c.a);
  float d = etendue(p * 0.80, g + 0.17, t), zone = smoothstep(-0.15, 0.45, d), go = gouttes(p, t, g);
  vec4 b = vec4(0.0);
  vec3 s = sol(vec2(0.0));
  float eau = smoothstep(0.35, 0.75, liquide(p));
  // Le sol trempé : plus sombre, plus dense, avec des reflets de ciel dans les creux.
  sur(b, mix(vec3(dot(s, LUM)), s, 1.25) * vec3(0.50, 0.57, 0.66), zone * 0.84);
  float flaque = smoothstep(0.56, 0.68, D(p, 0.95, vec2(g * 3.0, g), 1.2).r) * smoothstep(0.75, 0.35, dot(s, LUM));
  sur(b, vec3(0.62, 0.70, 0.78), flaque * zone * (1.0 - eau) * 0.26);
  sur(b, vec3(0.02, 0.04, 0.08), smoothstep(-0.05, 0.60, etendue((p - vec2(0.13, 0.18)) * 0.80, g + 0.17, t)) * 0.26);
  // Les gouttes éclatent au sol, visibles de près.
  float gros = smoothstep(70.0, 130.0, R);
  if (gros > 0.0) {
    vec2 ce = p * R / 15.0;
    float tt = t * 1.6 + hasard(ce) * 7.0, vie = fract(tt);
    vec3 h = vec3(hasard2(ce + floor(tt) * 13.0), hasard(ce + 21.0));
    float x = length((fract(ce) - 0.3 - h.xy * 0.4) * 15.0);
    b.rgb += vec3(0.70, 0.82, 0.92) * smoothstep(1.0, 0.0, abs(x - vie * 4.2)) * (1.0 - vie) * zone * 0.22 * gros;
  }
  // Des rideaux gris tombent des nuages, poussés par le vent ; les traits ne se voient qu'où le ciel est ouvert.
  vec2 v = normalize(VENT);
  float nappe = D(vec2(dot(p, v) * 1.5 - t * 0.050, dot(p, vec2(-v.y, v.x)) * 0.55), 0.55, vec2(g, g * 3.0), 1.7).r;
  sur(b, vec3(0.500, 0.560, 0.630), smoothstep(0.36, 0.68, nappe) * zone * 0.46);
  sur(b, vec3(0.86, 0.92, 0.98), go * zone * libre * 1.10);
  dessous(c, b);
  return c;
}`;

const NEIGE = BOUFFEE + AMAS + `
/** L'épaisseur de la couche : pleine au cœur, en congères étirées par le vent, en plaques au bord. */
float manteau(vec2 p, float g) {
  vec2 dir = normalize(VENT), q = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x)));
  float a = atan(p.y, p.x), n = D(p, 0.42, vec2(g * 2.0, g), 2.0).r - 0.5, m = D(p, 1.25, vec2(g, g * 4.0), 1.0).r - 0.5;
  float cong = D(vec2(q.x * 0.55, q.y * 1.35) + n * 0.12, 0.85, vec2(g * 5.0, g), 1.3).r - 0.5;
  return 1.10 - length(p) + (0.10 * sin(a * 3.0 + g * 40.0) + 0.06 * sin(a * 5.0 + g * 90.0)) * smoothstep(0.10, 0.70, length(p)) + n * 0.70 + m * 0.20 + cong * 0.42;
}
vec4 effet(vec2 p, float r, float t, float g) {
  vec4 c = vec4(0.0);
  vec2 dir = normalize(VENT);
  vec3 s = sol(vec2(0.0));
  vec4 pa = terroir(vec2(0.0), 9.0);
  float lum = dot(s, LUM), vif = lum / max(dot(pa.rgb, LUM), 0.04), sec = 1.0 - smoothstep(0.35, 0.75, liquide(p));
  float zone = smoothstep(1.70, 0.55, r), h = manteau(p, g), pas = max(0.030, 1.4 / R);
  float pente = clamp((h - manteau(p + JOUR * pas, g)) / pas * 0.20, -1.0, 1.0);
  // Le froid gagne plus loin que la neige.
  sur(c, s * vec3(0.76, 0.86, 1.02), zone * 0.60);
  // La couche : les arbres et les crêtes en sortent tant qu'elle est mince, les creux se comblent d'abord.
  float perce = clamp((vif - 1.0) * 1.5, -0.45, 0.55) * smoothstep(0.015, 0.050, pa.a), couche = smoothstep(0.10, 0.42, h + perce * 0.45 - smoothstep(0.08, 0.20, pa.a) * 0.10) * sec;
  float epais = smoothstep(0.35, 1.05, h);
  // L'ombre portée du manteau sur le pays, à son bord.
  sur(c, vec3(0.05, 0.08, 0.16), smoothstep(0.02, 0.30, manteau(p + JOUR * 0.045, g)) * (1.0 - couche) * sec * 0.40);
  float jour = clamp(0.62 + pente * 0.95 + (vif - 1.0) * smoothstep(0.015, 0.050, pa.a) * mix(0.75, 0.22, epais), 0.0, 1.0);
  vec3 neige = mix(vec3(0.360, 0.470, 0.690), vec3(0.985, 0.992, 1.0), jour);
  sur(c, neige, couche * 0.97);
  // Sur l'eau, la neige fond : seule une bouillie de glace flotte au cœur.
  float eau = 1.0 - sec;
  if (eau > 0.01) {
    float gl = D(p, 1.0, vec2(g * 3.0, g) + 0.002 * t, 1.1).r;
    sur(c, vec3(0.80, 0.89, 0.96), smoothstep(0.52, 0.62, gl) * smoothstep(0.35, 0.95, h) * eau * 0.62);
  }
  // Des nuées de neige basses, trouées.
  vec4 nu = amas(p * 0.84, t, g + 0.23, 14.0, 34.0, 0.200, vec3(0.500, 0.575, 0.710), vec3(0.985, 0.992, 1.0), vec3(0.340, 0.420, 0.580), vec3(0.860, 0.905, 0.970), vec3(0.0), vec3(0.0));
  nu *= 0.94 * (1.0 - 0.95 * smoothstep(0.44, 0.58, D(p, 0.42, vec2(g * 7.0, g) - dir * t * 0.0045, 2.2).r));
  c = nu + c * (1.0 - nu.a);
  // La poudrerie : des écharpes que le vent arrache et fait courir au ras du sol.
  vec2 q = vec2(dot(p, dir), dot(p, vec2(-dir.y, dir.x)));
  q.y += (D(p, 0.30, vec2(g) + 0.006 * t, 1.6).r - 0.5) * 0.50;
  float voile = D(vec2(q.x * 0.34 - t * 0.090, q.y * 1.25), 0.62, vec2(g, g * 2.0), 1.4).r * 0.62 + D(vec2(q.x * 0.50 - t * 0.170, q.y * 2.1), 0.95, vec2(g * 3.0, g), 1.0).r * 0.38;
  sur(c, vec3(0.94, 0.965, 1.0), smoothstep(0.50, 0.74, voile) * zone * smoothstep(1.35, 0.6, r) * 0.52);
  // Les flocons filent, chacun étiré dans sa course, à trois hauteurs.
  float e = clamp(R / 60.0, 0.8, 2.2);
  for (int k = 0; k < 3; k++) {
    float f = float(k), pas2 = (9.0 + f * 7.0) * e, an = 0.10 * sin(t * 0.7 + f * 2.0);
    vec2 d2 = tour(an) * dir, v = d2 * t * (30.0 + f * 26.0) * e, a = p * R - v;
    vec2 ce = vec2(dot(a, d2) * 0.55, dot(a, vec2(-d2.y, d2.x))) / pas2;
    ce.x += hasard(vec2(floor(ce.y), f + 3.0));
    vec3 h3 = vec3(hasard2(ce + f * 31.0), hasard(ce + f * 31.0 + 17.0));
    vec2 x = (fract(ce) - vec2(0.3, 0.22) - h3.xy * vec2(0.4, 0.56)) * pas2 * vec2(1.0 / 0.55, 1.0);
    float gr = (0.40 + f * 0.24 + h3.x * 0.35) * e;
    sur(c, vec3(1.0), exp(-dot(x * vec2(0.36, 1.0), x * vec2(0.36, 1.0)) / (gr * gr)) * step(h3.z, 0.46) * smoothstep(1.55, 0.7, r) * (0.80 - f * 0.12));
  }
  return c;
}`;

const VENT_FORT = BOUFFEE + `
/** Un champ étiré dans le sens du vent, qui file : des mèches longues et souples. */
float meches(vec2 q, float s, float al, float vit, float t, vec2 o, float flou) { return D(vec2(q.x / al - t * vit / al, q.y), s, o, flou).r; }
vec4 effet(vec2 p, float r, float t, float g) {
  // Une bourrasque vue d'en haut : des rafales qui passent en vagues, et ce qu'elles emportent au ras du sol.
  vec4 c = vec4(0.0);
  float eau = smoothstep(0.35, 0.75, liquide(p)), terre = 1.0 - eau;
  vec4 pa = terroir(vec2(0.0), 12.0);
  float lp = dot(pa.rgb, LUM), vert = smoothstep(0.02, 0.10, pa.g - max(pa.r, pa.b)) * terre, neige = smoothstep(0.0, 0.07, pa.b - pa.r) * smoothstep(0.30, 0.45, lp) * terre;
  vec3 s = sol(vec2(0.0));
  vec2 dir = normalize(VENT), tra = vec2(-dir.y, dir.x), q = vec2(dot(p, dir), dot(p, tra));
  // L'air ondule : les mèches serpentent, sans jamais revenir en arrière.
  q.y += 0.030 * sin(q.x * 2.6 - t * 1.15 + g * 30.0) + (D(p, 0.22, vec2(g, g * 2.0) - dir * t * 0.020, 2.0).r - 0.5) * 0.16;
  float zone = smoothstep(1.62, 0.60, r + (D(p, 0.40, vec2(g * 4.0, g), 2.0).r - 0.5) * 0.7);
  // Les rafales : trois fronts larges et inégaux, raides devant, longs derrière.
  float raf = 0.0;
  for (int k = 0; k < 3; k++) {
    float ka = float(k), tt = t / 5.4 + ka * 0.3333, vie = fract(tt);
    vec2 h = hasard2(vec2(ka + 2.0, floor(tt) + floor(g * 700.0)));
    float x = q.x - (-1.9 + 3.9 * vie) + 0.42 * (q.y - (h.x - 0.5)) * (q.y - (h.x - 0.5)) + (D(vec2(q.y * 0.8, ka * 0.3), 0.45, h, 1.6).r - 0.5) * 0.55;
    raf += smoothstep(0.05, -0.10, x) * smoothstep(-1.05, -0.08, x) * (0.65 + 0.35 * h.y);
  }
  raf = clamp(raf, 0.0, 1.0) * zone;
  // La cime des arbres et l'herbe se couchent par vagues : la lumière y court.
  float houle = sin(q.x * 17.0 - t * 8.5 + 3.2 * sin(q.y * 3.4 + t * 0.6) + (D(p, 0.55, vec2(g), 1.4).r - 0.5) * 9.0);
  vec3 couche = sol(dir * (0.012 + 0.010 * houle) * raf);
  sur(c, couche * (1.0 + (0.40 * houle + 0.14) * raf) + vec3(0.075, 0.095, 0.045) * smoothstep(0.0, 1.0, houle) * raf, max(vert, 0.12 * terre) * raf * 0.95);
  // En mer : la surface se fonce sous la rafale, l'écume s'étire en longues lignes, les crêtes blanchissent.
  if (eau > 0.01) {
    sur(c, s * vec3(0.52, 0.64, 0.74), raf * eau * 0.62);
    float li = meches(q, 1.25, 7.0, 0.22, t, vec2(g, g * 3.0), 0.8), mou = D(vec2(q.x * 1.3 - t * 0.10, q.y * 0.8), 1.7, vec2(g * 2.0, g), 1.1).r;
    sur(c, vec3(0.90, 0.96, 1.0), (smoothstep(0.50, 0.68, li) * 0.50 + smoothstep(0.54, 0.74, mou) * 0.16) * raf * eau);
  }
  // Ce que le vent emporte : sable et poussière au ras du sol, poudreuse sur la neige, embruns en mer.
  vec3 poudre = mix(vec3(0.62, 0.52, 0.38), pa.rgb * (0.60 / max(lp, 0.10)), 0.55);
  poudre = mix(poudre, vec3(0.93, 0.96, 1.0), max(eau, neige));
  float charge = mix(1.0, 0.80, vert) * mix(1.0, 0.80, eau), souffle = (0.34 + 0.66 * raf) * zone;
  // Un voile bas que le vent étire, puis deux rangs de traînées longues, droites, serrées ; la plus fine file le plus vite.
  vec2 jq = vec2(dot(JOUR, dir), dot(JOUR, tra));
  float nap = meches(q, 0.50, 3.2, 0.34, t, vec2(g * 3.0, g), 2.0);
  sur(c, poudre * 1.04, smoothstep(0.40, 0.62, nap) * souffle * charge * 0.40);
  for (int k = 0; k < 2; k++) {
    float f = float(k), s_ = 1.15 + f * 1.25, al = 9.0 + f * 5.0, vi = 0.62 + f * 0.42;
    vec2 o = vec2(g * (2.0 + f * 3.0), g + f * 0.37);
    float m = meches(q, s_, al, vi, t, o, 0.7), mo = meches(q + jq * (0.050 - 0.018 * f), s_, al, vi, t, o, 0.9);
    float paq = smoothstep(0.36, 0.60, D(vec2(q.x * 0.6 - t * vi * 0.6, q.y * 1.1), 0.62, o + 0.5, 1.8).r);
    // L'ombre d'abord, puis la traînée, plus claire sur son flanc au jour.
    sur(c, vec3(0.05, 0.045, 0.05), smoothstep(0.52, 0.66, mo) * paq * souffle * charge * 0.40);
    sur(c, mix(poudre * 0.92, min(poudre * 1.60, vec3(0.99)), clamp(0.50 + (m - mo) * 3.0, 0.0, 1.0)), smoothstep(0.51, 0.66, m) * paq * souffle * charge * (0.82 - 0.12 * f));
  }
  // Les feuilles, les brindilles et les grains filent dans les rafales, chacun étiré dans sa course.
  float e = clamp(R / 60.0, 0.8, 2.2);
  vec2 qp = vec2(q.x, q.y) * R;
  for (int k = 0; k < 2; k++) {
    float f = float(k);
    vec2 cel = vec2(24.0 + f * 14.0, 6.0 + f * 4.0) * e, ce = (qp - vec2(t * (95.0 + f * 45.0) * e, 0.0)) / cel;
    ce.x += hasard(vec2(floor(ce.y), f + 3.0));
    vec3 h = vec3(hasard2(ce + f * 31.0), hasard(ce + f * 31.0 + 17.0));
    vec2 x = (fract(ce) - vec2(0.25, 0.25) - h.xy * vec2(0.5, 0.5)) * cel;
    x.y += sin(t * (5.0 + h.x * 4.0) + h.y * 6.283) * 1.2 * e;
    float grain = exp(-(x.x * x.x * 0.075 + x.y * x.y * 1.7) / (e * e)) * step(h.z, 0.34 + 0.22 * vert);
    vec3 tein = mix(mix(poudre * 1.30, vec3(0.98), max(eau, neige)), h.x > 0.5 ? vec3(0.62, 0.66, 0.20) : vec3(0.60, 0.40, 0.16), vert);
    sur(c, min(tein, vec3(1.0)), grain * max(raf, 0.35 * zone) * 0.95);
  }
  return c;
}`;

/** Jusqu'où le dessin déborde de son rayon : ombres et lueurs partout, et la fumée d'un incendie loin sous le vent. */
export const MARGES: Record<string, number> = { incendie: 2.7, brouillard: 2.1, fumees: 1.6, pluie: 2.0, neige: 2.0, radiation: 2.2, inondation: 2.0, explosion: 2.2, impact: 2.3, tempete: 2.0, cyclone: 2.0, nuage_magnetique: 1.9, aurore: 2.0, vent: 1.95, vers: 1.7, ver_surgi: 2.0, eboulement: 2.4, seisme: 2.0 };
export const MARGE = 1.6;
/** Dans l'ombre, la lumière que donnent ces dangers sur le sol, et sa portée (plus grand : plus court). */
export const LUEURS: Record<string, [number, number, number, number]> = {
  incendie: [1.5, 0.62, 0.18, 0.75],
  coulee: [1.5, 0.45, 0.1, 1.3],
  explosion: [1.4, 0.75, 0.3, 1.4],
  impact: [1.2, 0.5, 0.16, 1.6],
  radiation: [1.0, 1.25, 0.55, 1.5],
  aurore: [0.18, 0.6, 0.45, 1.2],
  nuage_magnetique: [0.55, 0.38, 1.35, 1.3],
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
