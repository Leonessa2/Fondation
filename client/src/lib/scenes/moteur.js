// @ts-nocheck
// FABRIQUÉ par outils/scenes-fonctionnement.mjs depuis maquettes/atelier-idees/ingenierie/index.html (v48, D1220) : ne pas
// modifier ici ; retoucher la maquette puis relancer « node outils/scenes-fonctionnement.mjs » (D1142).

/** Ce que le moteur attend de la maquette : le cycle figé (`cyc`), la vue du poste de coulée. */
const FO = { cyc: null, vue: null };
/** Les images fixes, par scène (adresses données par le client). */
const IMAGES = {};
/** Le poste de coulée montré par la Fonderie, et s'il coule. */
let POSTE = { moule: 'lingot', mat: 'fer' };
let PRODS = [];
function poste() {
  return POSTE;
}
const teinte = (hex, a) => { const n = parseInt(hex.slice(1), 16); return `rgba(${n >> 16},${(n >> 8) & 255},${n & 255},${a})`; };
/** Sans rendu 3D, la Fonderie montre son image fixe, comme les autres scènes. */
function dessinePoste2D(_hud, _i, t) {
  if (VUES.o) qImage(VUES.o, t, '');
}

const GLSL_POSTE = "#version 300 es\nprecision highp float;\nuniform vec2 uRes; uniform float uT, uScale; uniform vec3 uTarget; uniform int uZero; uniform vec4 uQ;\nuniform vec3 uS, uE, uW, uCup, uJA, uJB, uAx; uniform float uTilt, uFill, uJet, uMFill, uMT, uRun, uCuivre, uPool;\nuniform vec4 uC[4]; uniform int uForme; uniform float uEj, uPush;\nout vec4 sortie;\nconst float PI = 3.14159265, EL = 0.6109, YAW = 0.16;\nfloat gT; vec3 gL;\nfloat sdBox(vec3 p, vec3 b, float r) { vec3 q = abs(p) - b + r; return length(max(q, 0.)) + min(max(q.x, max(q.y, q.z)), 0.) - r; }\nfloat sdCyl(vec3 p, float r, float h) { vec2 d = abs(vec2(length(p.xz), p.y)) - vec2(r, h); return min(max(d.x, d.y), 0.) + length(max(d, 0.)); }\nfloat sdTor(vec3 p, float R, float r) { return length(vec2(length(p.xz) - R, p.y)) - r; }\nfloat sdCap(vec3 p, vec3 a, vec3 b, float r) { vec3 pa = p - a, ba = b - a; float h = clamp(dot(pa, ba) / dot(ba, ba), 0., 1.); return length(pa - ba * h) - r; }\nfloat extr(float d, float y, float h) { vec2 w = vec2(d, abs(y) - h); return min(max(w.x, w.y), 0.) + length(max(w, 0.)); }\nfloat sdStar(vec2 p, float r, float m) {\n  float an = PI / 8., en = PI / m; vec2 acs = vec2(cos(an), sin(an)), ecs = vec2(cos(en), sin(en));\n  float bn = mod(atan(p.x, p.y), 2. * an) - an; p = length(p) * vec2(cos(bn), abs(sin(bn)));\n  p -= r * acs; p += ecs * clamp(-dot(p, ecs), 0., r * acs.y / ecs.y); return length(p) * sign(p.x);\n}\nfloat sdMoulin(vec2 p) { float an = PI / 4., a = mod(atan(p.y, p.x), an), l = length(p); vec2 q = l * vec2(cos(a), sin(a)); float lame = max(abs(q.y - q.x * .32) - .07, l - .45); return min(lame * .8, l - .12); }\n// la coulée, centrée, 2 étages de cubes de 0,2 (hauteur 0,4)\nfloat forme(vec3 p) {\n  if (uForme == 1) return sdCyl(p, .4, .2);\n  if (uForme == 2) return sdBox(p, vec3(.4, .2, .4), .015);\n  if (uForme == 3) return extr(sdStar(p.xz, .46, 3.2), p.y, .2);\n  if (uForme == 4) return extr(sdMoulin(p.xz), p.y, .2);\n  return sdBox(p, vec3(.4, .2, .2), .015);\n}\nfloat hs(vec3 p) { p = fract(p * .3183099 + .1); p *= 17.; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }\nfloat vn(vec3 x) { vec3 i = floor(x), f = fract(x); f = f * f * (3. - 2. * f);\n  return mix(mix(mix(hs(i), hs(i + vec3(1, 0, 0)), f.x), mix(hs(i + vec3(0, 1, 0)), hs(i + vec3(1, 1, 0)), f.x), f.y),\n             mix(mix(hs(i + vec3(0, 0, 1)), hs(i + vec3(1, 0, 1)), f.x), mix(hs(i + vec3(0, 1, 1)), hs(i + vec3(1, 1, 1)), f.x), f.y), f.z); }\nvec3 tapE(int i) { return .5773 * (2. * vec3(float(((i + 3) >> 1) & 1), float((i >> 1) & 1), float(i & 1)) - 1.); }\nvec2 U(vec2 a, vec2 b) { return a.x < b.x ? a : b; }\nvec2 map(vec3 p) {\n  vec2 r = vec2(p.y, 0.);\n  r = U(r, vec2(p.z + .35, 1.));\n  r = U(r, vec2(length(p.yz - vec2(3.05, -.18)) - .1, 3.));\n  r = U(r, vec2(length(p.yz - vec2(3.32, -.2)) - .07, 3.));\n  r = U(r, vec2(length(p.yz - vec2(1.85, -.22)) - .06, 3.));\n  r = U(r, vec2(length(p.yz - vec2(1.7, -.24)) - .035, 17.));\n  for (int k = 0; k < 2 + uZero; k++) { float x = 5.25 + 1.1 * float(k), rr = .075 - .025 * float(k);\n    r = U(r, vec2(sdCap(p, vec3(x, 3.6, 1.25), vec3(x, 2.34, 1.25), rr), 3.));\n    r = U(r, vec2(sdTor(p - vec3(x, 2.5, 1.25), rr + .012, .018), 13.)); }\n  r = U(r, vec2(sdBox(p - vec3(10., 2.55, -.33), vec3(20., .025, .03), .0), 13.));\n  // minerai : tapis qui entre par la gauche du cadre, capot d'entrée du four\n  r = U(r, vec2(sdBox(p - vec3(1.3, .15, 2.2), vec3(3.05, .15, .32), .03), 8.));\n  r = U(r, vec2(sdBox(vec3(p.x - 1.3, p.y - .33, abs(p.z - 2.2) - .34), vec3(3.05, .03, .025), .01), 3.));\n  r = U(r, vec2(max(sdBox(p - vec3(4.35, .42, 2.2), vec3(.22, .3, .44), .04), -sdBox(p - vec3(4.1, .3, 2.2), vec3(.2, .16, .36), .0)), 2.));\n  for (int k = 0; k < 12 + uZero; k++) { float f = fract(uT * .068 + float(k) / 12.); vec3 c = vec3(-1.8 + f * 6.05, .36, 2.2 + (fract(float(k) * .37) - .5) * .32);\n    float d = sdBox(p - c, vec3(.07, .05, .06), .04); if (d < .06) d = (d + (vn((p - c) * 26. + float(k) * 7.) - .5) * .035) * .8; r = U(r, vec2(d, 7.)); }\n  // four à induction : socle, creuset, bobines, cage, bec\n  { vec3 q = p - vec3(5.8, 0., 2.2);\n    if (sdBox(q - vec3(0., 1.2, 0.), vec3(1.65, 1.3, 1.35), 0.) < .3) {\n      r = U(r, vec2(sdBox(q - vec3(0., .15, 0.), vec3(1.5, .15, 1.2), .05), 2.));\n      float v = sdCyl(q - vec3(0., 1.08, 0.), .9, .78); v = max(v, -sdCyl(q - vec3(0., 1.9, 0.), .78, .14)); r = U(r, vec2(v, 4.));\n      r = U(r, vec2(sdCyl(q - vec3(0., 1.8 + .012 * uPool, 0.), .78, .02), 6.));\n      for (int k = 0; k < 4 + uZero; k++) r = U(r, vec2(sdTor(q - vec3(0., .55 + .3 * float(k), 0.), .97, .055), 5.));\n      r = U(r, vec2(sdTor(q - vec3(0., 1.88, 0.), .88, .075), 3.));\n      { float sec = 1.0471976, an = atan(q.z, q.x), a2 = mod(an + sec * .5, sec) - sec * .5; vec2 rq = length(q.xz) * vec2(cos(a2), sin(a2));\n        r = U(r, vec2(sdBox(vec3(rq.x - 1.0, q.y - .98, rq.y), vec3(.045, .56, .035), .01) * .8, 3.)); }\n      { vec3 pq = vec3(abs(q.x), q.y, abs(q.z) - .5); r = U(r, vec2(sdCap(pq, vec3(1.36, .32, 0.), vec3(1.36, .85, 0.), .075), 3.)); r = U(r, vec2(sdCap(pq, vec3(1.36, .85, 0.), vec3(1.3, 1.45, 0.), .035), 17.)); }\n      vec3 a = vec3(abs(q.x) - 1.25, q.y - 1.25, abs(q.z) - .95); r = U(r, vec2(sdBox(a, vec3(.07, .95, .07), .02), 2.));\n      r = U(r, vec2(max(sdBox(q - vec3(0., 2.24, 0.), vec3(1.32, .06, 1.02), .02), -sdBox(q - vec3(0., 2.24, 0.), vec3(1.18, .1, .88), .0)), 2.));\n      r = U(r, vec2(sdBox(vec3(abs(q.x) - 1.25, q.y - 1.25, abs(q.z) - .87), vec3(.012, .8, .005), .0), 13.));\n      r = U(r, vec2(sdBox(q - vec3(1.08, 1.76, 0.), vec3(.34, .05, .1), .03), 4.));\n    } else r = U(r, vec2(sdBox(q - vec3(0., 1.2, 0.), vec3(1.65, 1.3, 1.35), 0.) - .2, 99.));\n  }\n  // pupitre du four, écran\n  { vec3 q = p - vec3(3.95, .78, .62); r = U(r, vec2(sdBox(q, vec3(.24, .78, .18), .04), 2.)); r = U(r, vec2(sdBox(q - vec3(0., .38, .185), vec3(.18, .26, .006), .0), 18.)); }\n  // déchets miniers : le four les évacue par une gaine jusqu'au caisson de vidange posé contre son socle ; le tapis entre dans\n  // le caisson et ressort par sa fente, à l'avant ; les déchets refroidissent en avançant\n  r = U(r, vec2(sdBox(p - vec3(5.0, .1, 5.55), vec3(.26, .1, 2.2), .03), 8.));\n  { vec3 q = p - vec3(5.0, 0., 3.5); float cs = max(sdBox(q - vec3(0., .36, 0.), vec3(.34, .36, .2), .04), -sdBox(q - vec3(0., .33, .02), vec3(.25, .13, .2), .01));\n    r = U(r, vec2(cs, 16.));\n    r = U(r, vec2(sdBox(q - vec3(0., .5, .205), vec3(.3, .025, .015), .005), 3.));\n    r = U(r, vec2(sdCap(p, vec3(5.32, .92, 2.96), vec3(5.0, .66, 3.45), .1), 3.));\n    r = U(r, vec2(sdTor((p - vec3(5.12, .76, 3.27)).xzy, .115, .02), 17.)); }\n  for (int k = 0; k < 8 + uZero; k++) { float f = fract(uT * .0921 + float(k) / 8.); vec3 c = vec3(5.0 + (fract(float(k) * .53) - .5) * .26, .25, 3.3 + f * 4.45);\n    r = U(r, vec2(sdBox(p - c, vec3(.06, .045, .055), .03), 15.)); }\n  // bras robot : socle, tourelle, segments, poignet, poche\n  { if (sdBox(p - vec3(9.4, 1.4, 1.6), vec3(3.4, 1.5, 2.), 0.) < .3) {\n      r = U(r, vec2(sdCyl(p - vec3(8.9, .12, 2.2), .5, .12), 3.));\n      r = U(r, vec2(sdCyl(p - vec3(8.9, .45, 2.2), .27, .26), 12.));\n      r = U(r, vec2(sdCap(p, uS, uE, .15), 12.));\n      r = U(r, vec2(sdCap(p, uE, uW, .115), 12.));\n      r = U(r, vec2(min(sdCap(p, uS - uAx * .24, uS + uAx * .24, .2), sdCap(p, uE - uAx * .19, uE + uAx * .19, .16)), 3.));\n      r = U(r, vec2(min(sdCap(p, uS + uAx * .25, uS + uAx * .27, .14), sdCap(p, uE + uAx * .2, uE + uAx * .22, .11)), 17.));\n      r = U(r, vec2(sdCap(p, mix(uS, uE, .15) + vec3(0., .17, 0.), mix(uS, uE, .85) + vec3(0., .15, 0.), .03), 3.));\n      r = U(r, vec2(sdTor((p - uS).xzy, .2, .025), 13.));\n      // étrier en U pendu au poignet : traverse, deux bras, paliers des tourillons, motoréducteur de basculement à l'avant\n      vec3 w = p - uCup;\n      r = U(r, vec2(length(p - uW) - .1, 3.));\n      r = U(r, vec2(sdCap(p, uW, uCup + vec3(0., .52, 0.), .055), 3.));\n      r = U(r, vec2(sdBox(w - vec3(0., .54, 0.), vec3(.075, .05, .46), .02), 12.));\n      r = U(r, vec2(sdBox(vec3(w.x, w.y - .26, abs(w.z) - .43), vec3(.065, .32, .035), .015), 12.));\n      r = U(r, vec2(sdCyl(vec3(w.x, abs(w.z) - .43, w.y), .085, .05), 3.));\n      r = U(r, vec2(sdCyl(vec3(w.x, w.z - .55, w.y), .12, .07), 3.));\n      r = U(r, vec2(sdTor(vec3(w.x, w.z - .625, w.y), .08, .012), 13.));\n      vec3 q = w; float c = cos(uTilt), sn = sin(uTilt); q.xy = vec2(c * q.x - sn * q.y, sn * q.x + c * q.y);\n      r = U(r, vec2(sdCyl(vec3(q.x, abs(q.z) - .34, q.y), .05, .07), 17.));\n      float poche = max(sdCyl(q, .28, .2), -sdCyl(q - vec3(0., .06, 0.), .23, .2));\n      float bec = max(sdBox(q - vec3(.32, .16, 0.), vec3(.07, .035, .09), .02), -sdBox(q - vec3(.32, .2, 0.), vec3(.1, .03, .05), .0));\n      r = U(r, vec2(min(poche, bec), 10.));\n      r = U(r, vec2(sdTor(q - vec3(0., .2, 0.), .27, .025), 3.));\n      r = U(r, vec2(min(sdTor(q - vec3(0., .07, 0.), .285, .016), sdTor(q - vec3(0., -.11, 0.), .285, .016)), 3.));\n      if (uFill > .02) r = U(r, vec2(sdCyl(q - vec3(0., -.16 + .3 * uFill, 0.), .225, .012), 6.));\n    } else r = U(r, vec2(sdBox(p - vec3(9.4, 1.4, 1.6), vec3(3.4, 1.5, 2.), 0.) - .2, 99.));\n  }\n  // jet : épais à la sortie du bec, fin en bas ; quelques gouttes qui tombent à côté\n  if (uJet > .5) { vec3 pa = p - uJA, ba = uJB - uJA; float hh = clamp(dot(pa, ba) / dot(ba, ba), 0., 1.), rj = mix(.075, .03, sqrt(hh)) * (1. + .14 * sin(uT * 40. + hh * 25.));\n    r = U(r, vec2((length(pa - ba * hh) - rj) * .8, 11.));\n    for (int k = 0; k < 4 + uZero; k++) { float f = fract(uT * 2.3 + float(k) * .25); vec3 dp = mix(uJA, uJB, f) + vec3(sin(float(k) * 7.1), 0., cos(float(k) * 3.7)) * .08 * f; r = U(r, vec2(length(p - dp) - .02 * (1. - .5 * f), 11.)); } }\n  // poste de moulage\n  { vec3 q = p - vec3(11.4, 0., 2.2);\n    r = U(r, vec2(sdBox(q - vec3(0., .22, 0.), vec3(1.0, .22, .85), .05), 2.));\n    r = U(r, vec2(max(sdBox(q - vec3(0., .6, 0.), vec3(.74, .16, .64), .03), -sdBox(q - vec3(0., .74, 0.), vec3(.6, .12, .52), .0)), 3.));\n    r = U(r, vec2(sdBox(vec3(q.x, q.y - .6, abs(q.z) - .645), vec3(.62, .012, .006), .0), 13.));\n    r = U(r, vec2(sdBox(q - vec3(0., .61 + uEj, 0.), vec3(.57, .012, .49), .004), 3.));\n    if (uMFill > .01) { vec3 f = q - vec3(0., .82, 0.); float d = max(forme(f), f.y - (-.2 + .4 * uMFill)); if (d < r.x) { r = vec2(d, 9.); gT = uMT; gL = f; } }\n  }\n  // pousseur : socle, vérin ambre, tige chromée, plaque de poussée\n  { vec3 q = p - vec3(10.05, 0., 2.2);\n    if (sdBox(q - vec3(1.2, .6, 0.), vec3(1.5, .6, .4), 0.) < .3) {\n      r = U(r, vec2(sdBox(q - vec3(0., .4, 0.), vec3(.28, .4, .26), .03), 2.));\n      r = U(r, vec2(sdBox(q - vec3(0., .84, 0.), vec3(.14, .06, .1), .02), 3.));\n      r = U(r, vec2(sdCap(q, vec3(-.26, .96, 0.), vec3(.3, .96, 0.), .11), 12.));\n      r = U(r, vec2(sdTor(vec3(q.y - .96, q.x - .3, q.z), .1, .015), 3.));\n      r = U(r, vec2(sdCap(q, vec3(.3, .96, 0.), vec3(uPush - 10.05 - .04, .96, 0.), .035), 17.));\n      r = U(r, vec2(sdBox(p - vec3(uPush - .035, .96, 2.2), vec3(.035, .13, .3), .015), 12.));\n    } else r = U(r, vec2(sdBox(q - vec3(1.2, .6, 0.), vec3(1.5, .6, .4), 0.) - .2, 99.)); }\n  // tapis de sortie surélevé au ras du moule, sur pieds\n  r = U(r, vec2(sdBox(p - vec3(16.45, .66, 2.2), vec3(4.3, .1, .46), .03), 8.));\n  r = U(r, vec2(sdBox(vec3(p.x - 16.45, p.y - .79, abs(p.z - 2.2) - .49), vec3(4.3, .03, .025), .01), 3.));\n  { float lx = p.x - 13. - clamp(floor((p.x - 13.) / 1.6 + .5), 0., 5.) * 1.6; r = U(r, vec2(sdBox(vec3(lx, p.y - .28, abs(p.z - 2.2) - .38), vec3(.05, .28, .05), .01), 3.)); }\n  for (int k = 0; k < 4 + uZero; k++) { vec4 c = uC[k]; if (c.w > -.5) { vec3 f = p - c.xyz; float d = forme(f); if (d < r.x) { r = vec2(d, 9.); gT = c.w; gL = f; } } }\n  return r;\n}\nvec3 corps(float T) { return clamp(vec3(1., .26 + .7 * T, .04 + .8 * T * T) * (2.6 * T + .4 * T * T * 4.), 0., 9.); }\nvoid main() {\n  vec2 fc = gl_FragCoord.xy;\n  vec3 rd = normalize(vec3(-sin(YAW) * cos(EL), -sin(EL), -cos(YAW) * cos(EL)));\n  vec3 rt = normalize(cross(rd, vec3(0., 1., 0.))), up = cross(rt, rd);\n  vec3 ro = uTarget + rt * (fc.x - uRes.x * .5) * uScale + up * (fc.y - uRes.y * .5) * uScale - rd * 40.;\n  float t = 0.; bool tou = false; vec3 pos = vec3(0.), n = vec3(0.), gLs = vec3(0.); float mh = 0., gTs = 0., ao = 0., sc = 1., sh = 1., st = .02; int ph = 0, k = 0;\n  vec3 L = normalize(vec3(-.45, .85, .5)), q = ro + rd * t;\n  for (int it = 0; it < 215 + uZero; it++) {\n    vec2 d = map(q);\n    if (ph == 0) { if (d.x < .0012) { tou = true; pos = q; mh = d.y; gTs = gT; gLs = gL; ph = 1; k = 0; q = pos + .0015 * tapE(0); } else { t += d.x; if (t > 90. || float(it) > uQ.w) break; q = ro + rd * t; } }\n    else if (ph == 1) { n += tapE(k) * d.x; k++; if (k < 4) q = pos + .0015 * tapE(k); else { n = normalize(n); ph = 2; k = 0; q = pos + n * .02; } }\n    else if (ph == 2) { ao += (.02 + .11 * float(k) - d.x) * sc; sc *= .7; k++; if (float(k) < uQ.y) q = pos + n * (.02 + .11 * float(k)); else { if (uQ.x < .5) break; ph = 3; k = 0; q = pos + n * .003 + L * st; } }\n    else { if (d.y > 98.) st += d.x; else { sh = min(sh, 10. * d.x / st); st += clamp(d.x, .02, .3); } k++; if (sh < .01 || st > 7. || float(k) >= uQ.x) break; q = pos + n * .003 + L * st; }\n  }\n  vec3 col = vec3(.01, .015, .025);\n  if (tou) {\n    ao = clamp(1. - 2.2 * ao, 0., 1.); sh = clamp(sh, 0., 1.);\n    gT = gTs; gL = gLs; float m = mh;\n    vec3 alb = vec3(.1), em = vec3(0.); float gl = .25, sp = 24., met = 0.;\n    if (m < .5) { // sol : tôles 2 × 1, caillebotis sous les machines, bandes de sécurité, couloirs lumineux\n      vec2 pp = pos.xz * vec2(.5, 1.), gg = abs(fract(pp) - .5); float j = smoothstep(.485, .5, max(gg.x, gg.y)), v = hs(vec3(floor(pp), 3.));\n      alb = mix(vec3(.03, .036, .047) * (.75 + .5 * v), vec3(.006), j); gl = .6; sp = 80.; met = .35;\n      float zf = max(abs(pos.x - 5.8) - 1.75, abs(pos.z - 2.2) - 1.45), zm = max(abs(pos.x - 11.4) - 1.25, abs(pos.z - 2.2) - 1.1), zr = length(pos.xz - vec2(8.9, 2.2)) - .8, zz = min(min(zf, zm), zr);\n      if (zz < 0.) { float gx = step(.55, fract(pos.x * 9.)); alb = mix(vec3(.026, .03, .036), vec3(.004), gx); gl = .4; met = .5; }\n      else if (zz < .055) { float s2 = step(.5, fract((pos.x + pos.z) * 4.5)); alb = mix(vec3(.36, .26, .03), vec3(.015), s2); gl = .3; met = 0.; }\n      float lane = (1. - smoothstep(.006, .02, abs(abs(pos.z - 2.2) - .78))) * step(.55, fract(pos.x * 1.2 - uT * .25 * uRun)) * step(.1, zz);\n      em += vec3(.15, .55, .8) * lane * .55;\n      float pous = smoothstep(2.5, 1.3, length((pos.xz - vec2(5.8, 2.2)) * vec2(.8, 1.))) * smoothstep(.35, .65, vn(pos * 5.) * .7 + vn(pos * 23.) * .3);\n      alb = mix(alb, vec3(.075, .062, .05), pous * .8); gl *= 1. - .7 * pous;\n    } else if (m < 1.5) { // mur : panneaux variés, joint, grilles, écrans\n      float px = pos.x / 1.6, fx = fract(px), id = floor(px);\n      float seam = max(smoothstep(.47, .5, abs(fx - .5)), 1. - smoothstep(.0, .02, abs(pos.y - 1.05)));\n      alb = mix(vec3(.034, .044, .06) * (.8 + .4 * hs(vec3(id, 1., 2.))), vec3(.008, .01, .015), seam); gl = .35; sp = 30.; met = .2;\n      em += vec3(.2, .7, 1.) * (1. - smoothstep(.0, .025, abs(pos.y - 2.35))) * .4 * step(.06, abs(fx - .5));\n      if (mod(id, 2.) < .5 && abs(fx - .5) < .3 && pos.y > .3 && pos.y < .85) alb *= .35 + .65 * step(.45, fract(pos.y * 24.));\n      if (mod(id, 3.) < .5 && abs(fx - .3) < .09 && abs(pos.y - 1.5) < .22) { alb = vec3(.02, .05, .08); em += vec3(.1, .4, .6) * (.14 + .1 * step(.5, fract(pos.y * 14. + id * .37))) * step(.02, abs(fract(pos.y * 14.) - .5)); }\n      if (mod(id + 1., 4.) < .5 && abs(fx - .7) < .03 && abs(pos.y - .6) < .03) em += vec3(.3, 1., .5) * .8 * step(.5, fract(uT * .7 + id * .3));\n    }\n    else if (m < 2.5) { vec3 f = fract(pos * 2.5); float seam = max(max(smoothstep(.96, 1., f.x), smoothstep(.96, 1., f.y)), smoothstep(.96, 1., f.z)) * (1. - abs(n.y)); alb = mix(vec3(.075, .11, .16), vec3(.02, .03, .045), seam); gl = .55; sp = 50.; met = .3; }\n    else if (m < 3.5) { alb = vec3(.06, .065, .075); gl = .8; sp = 80.; met = .8;\n      float dm = length((pos.xz - vec2(11.4, 2.2)) * vec2(.85, 1.)), hm = smoothstep(.95, .5, dm) * step(.66, pos.y) * step(pos.y, .8);\n      alb = mix(alb, mix(vec3(.17, .1, .03), vec3(.05, .07, .17), smoothstep(.5, .85, dm)), hm * .85); em += vec3(1., .35, .08) * uMT * .35 * smoothstep(.8, .6, dm) * hm; }\n    else if (m < 4.5) { alb = vec3(.13, .1, .09); gl = .12; }\n    else if (m < 5.5) { float pul = .5 + .5 * sin(uT * (2. + 4. * uRun) - pos.y * 9.); alb = vec3(.55, .25, .1); gl = 1.; sp = 60.; met = 1.; em = vec3(1., .4, .08) * (.08 + (.25 + .9 * uRun) * pul * pul); }\n    else if (m < 6.5) { vec3 bq = vec3(pos.xz * 3.2, uT * .25); float nz = vn(bq) * .6 + vn(bq * 2.3 + 4.) * .4, cr = smoothstep(.58, .7, vn(vec3(pos.xz * 4.5 + vec2(uT * .08, -uT * .05), 1.)));\n      float bord = smoothstep(.62, .78, length(pos.xz - vec2(5.8, 2.2))); em = mix(vec3(1., .32, .05), vec3(1., .7, .35), nz) * mix(1.9, .25, max(cr * .9, bord * .7)); alb = vec3(.05); gl = .3; }\n    else if (m < 7.5) { float sp2 = step(.93, hs(floor(pos * 90.))); alb = mix(vec3(.2, .09, .06), vec3(.08, .22, .18), uCuivre) * (.7 + .5 * vn(pos * 40.)); gl = .15 + .8 * sp2; sp = 90.; }\n    else if (m < 8.5) { alb = vec3(.025, .03, .035); gl = .4; met = .3; if (abs(n.y) < .5) alb *= .5 + .7 * step(.5, fract((pos.z > 3.3 ? pos.z : pos.x) * 10.)); if (n.y > .7) { bool zb = pos.z > 3.3; float ax = zb ? pos.z : pos.x, d = zb ? abs(pos.x - 5.) : abs(pos.z - 2.2); float ch = step(.72, fract(ax * 2.2 + d * 1.6 - uT * .9)); em += (zb ? vec3(.9, .42, .08) : vec3(.15, .6, .9)) * ch * .42 * (1. - smoothstep(zb ? .15 : .34, zb ? .2 : .4, d)); } }\n    else if (m < 9.5) { vec3 f = abs(fract(gL / .2 + .5) - .5); float seam = smoothstep(.44, .5, max(max(f.x, f.y), f.z)); alb = mix(mix(vec3(.15, .16, .18), vec3(.55, .28, .15), uCuivre), vec3(.05), seam * .45); gl = .9; sp = 90.; met = 1. - clamp(gT * 3., 0., 1.); em = corps(gT) * .6 * (1. - .5 * seam); }\n    else if (m < 10.5) { float bnd = step(.06, abs(fract(pos.y * 6.) - .5) - .38); alb = mix(vec3(.09, .085, .08), vec3(.04), bnd); gl = .6; sp = 50.; met = .6; }\n    else if (m < 11.5) { em = vec3(1., .78, .4) * 5.; alb = vec3(0.); }\n    else if (m < 12.5) { vec3 f = fract(pos * 3.); float seam = smoothstep(.95, 1., max(f.x, f.z)) * (1. - abs(n.y)); alb = mix(vec3(.62, .34, .05), vec3(.12, .07, .02), seam); gl = .55; sp = 40.;\n      float ch = smoothstep(.77, .8, vn(pos * 18.) * .65 + vn(pos * 55.) * .35); alb = mix(alb, vec3(.2, .2, .22), ch); met = ch; gl = mix(gl, .9, ch); }\n    else if (m < 13.5) { em = vec3(.2, .75, 1.) * 1.3; alb = vec3(0.); }\n    else if (m < 14.5) { em = vec3(.35, 1., .6) * 1.3; alb = vec3(0.); }\n    else if (m < 15.5) { float c = smoothstep(.6, .95, sin(pos.x * 23.) * sin(pos.z * 19.)); alb = vec3(.06, .05, .05); em = vec3(.9, .2, .05) * c * (.6 + .3 * sin(uT * 1.5)) * (1. - .8 * smoothstep(3.8, 7.6, pos.z)); }\n    else if (m < 16.5) { float s2 = step(.5, fract((pos.x + pos.y) * 3.)); alb = abs(n.y) < .5 && pos.y > .12 && pos.y < .5 ? mix(vec3(.75, .55, .08), vec3(.03), s2) : vec3(.08, .09, .1); gl = .3;\n      if (abs(pos.x - 5.) < .26 && pos.y > .19 && pos.y < .47 && pos.z > 3.3 && pos.z < 3.69) { alb = vec3(.03, .025, .02); em += vec3(1., .35, .08) * .3; } }\n    else if (m < 17.5) { alb = vec3(.5, .53, .58); gl = 1.; sp = 120.; met = 1.; }\n    else { vec2 e = vec2(pos.x - 3.95, pos.y - 1.16); alb = vec3(.01, .02, .03); gl = .9; float cv = 1. - smoothstep(.0, .012, abs(e.y + .05 - .06 * sin(e.x * 30. + uT * 2.))); float bars = step(abs(e.y - .16), .025) * step(.5, fract(e.x * 22.)) * step(e.x, .1); em = vec3(.15, .6, .9) * (.08 + cv * .9 + bars * .5) + vec3(1., .6, .2) * step(abs(e.y + .17), .02) * step(e.x, -.1 + .2 * uRun) * .8; }\n    float us = vn(pos * 5.) * .6 + vn(pos * 21.) * .4;\n    if ((m > 1.5 && m < 3.5) || (m > 11.5 && m < 12.5) || (m > 15.5)) { alb *= .78 + .38 * us; gl *= .65 + .6 * us; }\n    if (m < .5) { alb *= .7 + .45 * vn(pos * 2.5); gl *= .6 + .6 * vn(pos * 7.); }\n    // crasse dans les creux ; ombres de contact sous les coulées posées\n    if (m > 1.5) alb *= mix(.6, 1., ao);\n    if (abs(m - 8.) < .5 || abs(m - 3.) < .5) { vec2 hb = uForme == 0 ? vec2(.4, .2) : vec2(.4, .4); float cs = 1.;\n      for (int k = 0; k < 4; k++) { vec4 c = uC[k]; if (c.w > -.5 && pos.y < c.y) { vec2 d = abs(pos.xz - c.xz) - hb; cs *= mix(.25, 1., smoothstep(-.02, .16, length(max(d, 0.)) + min(max(d.x, d.y), 0.))); } }\n      alb *= cs; em *= cs; }\n    vec3 V = -rd, amb = mix(vec3(.012, .018, .028), vec3(.05, .07, .1), n.y * .5 + .5);\n    float df = max(dot(n, L), 0.); vec3 Hh = normalize(L + V);\n    col = alb * (amb * ao * 1.6 + vec3(.8, .88, 1.05) * df * sh * .6 + vec3(.05, .12, .2) * max(dot(n, normalize(vec3(.6, .3, -.7))), 0.) * ao) + vec3(.8, .88, 1.) * pow(max(dot(n, Hh), 0.), sp) * gl * sh * .55;\n    { vec3 R = reflect(rd, n); vec3 F0 = mix(vec3(.04), alb * 2.2 + .05, met); vec3 fr = F0 + (1. - F0) * pow(1. - max(dot(n, V), 0.), 5.);\n      vec3 envc = mix(vec3(.008, .012, .02), vec3(.05, .07, .1), smoothstep(-.2, .7, R.y));\n      envc += vec3(.6, .8, 1.) * smoothstep(.93, 1., sin(R.x * 7. + R.z * 2.) * .5 + .5) * smoothstep(.35, .8, R.y) * .7;\n      envc += vec3(1., .45, .12) * .12 * smoothstep(.1, -.4, R.y);\n      col += envc * fr * ao * (.3 + .7 * gl) * mix(.35, 1., met); }\n    for (int k = uZero; k < 4; k++) {\n      vec3 lp = vec3(k == 0 ? 5.8 : k == 1 ? 8.9 : k == 2 ? 11.4 : 15.6, 5.4, 2.35), ld = lp - pos; float dl = length(ld); ld /= dl;\n      float cone = smoothstep(.88, .965, ld.y);\n      col += (alb * max(dot(n, ld), 0.) + (gl * .45 + met * .3) * pow(max(dot(n, normalize(ld + V)), 0.), sp)) * vec3(.85, .93, 1.) * cone * 10. / (dl * dl) * ao;\n    }\n    // lumières chaudes : bain du four, jet, coulée chaude\n    for (int k = uZero; k < 3; k++) {\n      vec3 lp = k == 0 ? vec3(5.8, 2.1, 2.2) : k == 1 ? uJB + vec3(0., .25, 0.) : vec3(11.4, 1.15, 2.2);\n      vec3 lc = k == 0 ? vec3(1., .42, .12) * (2.4 + .5 * sin(uT * 7.) * sin(uT * 3.1)) * (.6 + .4 * uRun) : k == 1 ? vec3(1., .55, .2) * 2.6 * uJet : corps(uMT) * .9;\n      vec3 ld = lp - pos; float dl = length(ld); ld /= dl; float at = 1. / (1. + dl * dl * .45);\n      col += (alb * max(dot(n, ld), 0.) + gl * .35 * pow(max(dot(n, normalize(ld + V)), 0.), sp)) * lc * at * ao;\n    }\n    col += em;\n    col = mix(col, vec3(.01, .015, .025), smoothstep(30., 60., t - 25.));\n  }\n  col = col * (2.51 * col + .03) / (col * (2.43 * col + .59) + .14);\n  vec2 uv = fc / uRes - .5; col *= 1. - .55 * dot(uv * vec2(.9, 1.4), uv * vec2(.9, 1.4));\n  sortie = vec4(pow(clamp(col, 0., 1.), vec3(1. / 2.2)), 1.);\n}";
// v31 : la scène du poste en rendu 3D (WebGL2). Une seule fois : le programme se prépare puis reste ; la vue se déplace
// d'une page à l'autre au lieu d'être recréée.
const VUE3 = { SS: 1.3, W: 1396, H: 404, cible: [9.0, 1.18, 2.15], ech: .0128, EL: .6109, YAW: .16 };
var VUES = {};
// Qualité du rendu : mesurée au premier affichage (2 images chronométrées en Moyenne), gardée pour l'appareil, revue à la
// baisse si les images tardent. Coût relatif par pixel : 1 ; 0,8 ; 0,5 ; 0,28. « Image fixe » : la photo de la scène.
const QUAL = [
  { nom: 'Très haute', ss: 1.3, q: [44, 5, 12, 150], k: 1 },
  { nom: 'Haute', ss: 1.0, q: [30, 5, 8, 150], k: .8 },
  { nom: 'Moyenne', ss: .75, q: [16, 3, 4, 120], k: .5 },
  { nom: 'Basse', ss: .5, q: [0, 2, 0, 90], k: .28 },
  { nom: 'Image fixe' }];
const QG = (() => { try { return JSON.parse(localStorage.getItem('fo-qualite')) || {}; } catch (e) { return {}; } })(); // { choix: 'auto' | n, niv, ms }
const qNiv = V => QG.choix != null && QG.choix !== 'auto' ? QG.choix : (QG.nivs || {})[V.cle] != null ? QG.nivs[V.cle] : 2;
const qSauve = () => { try { localStorage.setItem('fo-qualite', JSON.stringify(QG)); } catch (e) {} };
function qAppliquer(V) { const n = qNiv(V), Q = QUAL[n]; if (n < 4 && V.compiler) V.compiler(); if (Q.ss && V.mkRT && V.ss !== Q.ss) V.mkRT(Q.ss); if (V.qb) V.qb.textContent = 'Qualité : ' + (QG.choix == null || QG.choix === 'auto' ? 'auto, ' : '') + Q.nom.toLowerCase(); return Q; }
// chronométrage sur la carte graphique (l'image est attendue jusqu'au bout, readPixels) : les 2 images qui suivent la
// préparation, puis une image toutes les 150 (5 s). On en déduit le niveau le plus beau qui tient en 22 ms, on le vérifie
// (au-delà de 28 ms on descend d'un cran) ; « Basse » au-delà de 40 ms : image fixe. Le contrôle toutes les 5 s descend d'un
// cran après deux images au-delà de 40 ms. La cadence de l'onglet (ralentie quand il est caché) n'entre pas en compte.
function qDebut(V) { V.nb = (V.nb || 0) + 1; V.t0 = V.mes < 3 || V.nb % 150 === 0 ? performance.now() : 0; }
function qPose(V, n, verif) { (QG.nivs = QG.nivs || {})[V.cle] = n; qSauve(); qAppliquer(V); if (verif) { V.mes = 0; V.som = 0; V.verif = true; } }
function qFin(V) {
  if (!V.t0) return; const gl = V.gl; gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4)); const dt = performance.now() - V.t0; V.t0 = 0;
  const auto = QG.choix == null || QG.choix === 'auto', cur = qNiv(V);
  if (V.mes >= 3) { if (!auto || document.hidden || FO.cyc != null) return; V.lents = dt > 40 ? (V.lents || 0) + 1 : 0; if (V.lents >= 2 && cur < 4) { V.lents = 0; qPose(V, cur + 1, false); } return; }
  if (V.mes++ === 0) return; V.som = (V.som || 0) + dt; if (V.mes < 3) return;
  const moy = V.som / 2; V.som = 0; (QG.ms = QG.ms || {})[V.cle] = Math.round(moy * 10) / 10;
  if (!auto) { qSauve(); return; }
  if (V.verif) { V.verif = false; if (moy > 28 && cur < 4) qPose(V, cur + 1, cur + 1 < 4); else qSauve(); return; }
  const Q = QUAL[cur], parPix = moy / (Q.ss * Q.ss * Q.k); let n = 0;
  while (n < 3 && parPix * QUAL[n].ss * QUAL[n].ss * QUAL[n].k > 22) n++;
  if (n === 3 && parPix * QUAL[3].ss * QUAL[3].ss * QUAL[3].k > 40) n = 4;
  if (n !== cur) qPose(V, n, n < 4); else qSauve();
}
// image fixe de la scène : tout de suite pendant la préparation, et à la place du rendu en « Image fixe » ou sans WebGL2
function qImage(V, t, texte) {
  const h = V.hud.getContext('2d'); h.setTransform(2, 0, 0, 2, 0, 0);
  if (V.img && V.img.complete && V.img.naturalWidth) { if (V.imgPose === texte) return; h.drawImage(V.img, 0, 0, VUE3.W, VUE3.H); V.imgPose = texte; }
  else { h.fillStyle = '#03070d'; h.fillRect(0, 0, VUE3.W, VUE3.H); V.imgPose = null; }
  if (texte) { h.font = '700 11px Rajdhani'; h.textAlign = 'right'; const w = h.measureText(texte).width + 16; h.fillStyle = 'rgba(3,7,13,.7)'; h.fillRect(VUE3.W - w - 8, VUE3.H - 24, w, 18);
    h.fillStyle = 'rgba(143,176,211,.85)'; h.fillText(texte, VUE3.W - 16, VUE3.H - 11); }
}
const NOMS_POSTE = ['uRes', 'uT', 'uScale', 'uTarget', 'uZero', 'uQ', 'uS', 'uE', 'uW', 'uCup', 'uJA', 'uJB', 'uAx', 'uTilt', 'uFill', 'uJet', 'uMFill', 'uMT', 'uRun', 'uCuivre', 'uPool', 'uC', 'uForme', 'uEj', 'uPush'];
function vuePoste() { return FO.vue = vueGL('o', GLSL_POSTE, NOMS_POSTE); }
function vueGL(cle, SRC, NOMS) {
  if (VUES[cle]) return VUES[cle];
  const box = document.createElement('div'); box.className = 'fo-vue';
  const can = document.createElement('canvas'), hud = document.createElement('canvas');
  can.width = VUE3.W; can.height = VUE3.H; hud.width = VUE3.W * 2; hud.height = VUE3.H * 2;
  box.append(can, hud);
  const V = VUES[cle] = { box, can, hud, gl: null, pret: false, mes: 0, vis: true, cle }; box.dataset.etat = 'sans WebGL2';
  V.img = new Image(); V.img.src = IMAGES[cle];
  const qb = V.qb = document.createElement('button'); qb.className = 'fo-qual'; qb.title = 'Cliquer pour changer (auto, très haute, haute, moyenne, basse, image fixe)'; box.append(qb);
  qb.onclick = () => { const c = QG.choix == null || QG.choix === 'auto' ? 0 : QG.choix + 1; QG.choix = c > 4 ? 'auto' : c; qSauve(); V.imgPose = null; for (const k in VUES) qAppliquer(VUES[k]); };
  if ('IntersectionObserver' in window) (V.obs = new IntersectionObserver(e => { V.vis = e[e.length - 1].isIntersecting; })).observe(box);
  const gl = can.getContext('webgl2', { antialias: false, alpha: false, preserveDrawingBuffer: true });
  if (gl) V.compiler = () => { if (V.compile) return; V.compile = true;
    box.dataset.etat = 'préparation';
    const sh = (type, src) => { const o = gl.createShader(type); gl.shaderSource(o, src); gl.compileShader(o); return o; };
    const vs = sh(gl.VERTEX_SHADER, '#version 300 es\nin vec2 a; out vec2 v; void main(){ v = a * .5 + .5; gl_Position = vec4(a, 0., 1.); }'), fs = sh(gl.FRAGMENT_SHADER, SRC);
    const prog = f => { const p = gl.createProgram(); gl.attachShader(p, vs); gl.attachShader(p, typeof f === 'string' ? sh(gl.FRAGMENT_SHADER, f) : f); gl.bindAttribLocation(p, 0, 'a'); gl.linkProgram(p); return p; };
    const pr = prog(fs), ent = '#version 300 es\nprecision highp float;\nin vec2 v; out vec4 o;\n';
    // halo : on garde ce qui brille, on le floute à quart de taille, on l'ajoute ; la réduction 1,5 → 1 lisse les bords
    const pB = prog(ent + 'uniform sampler2D uTex; uniform vec2 uPx; void main(){ vec3 c = vec3(0.); for (int i = 0; i < 4; i++) c += texture(uTex, v + (vec2(float(i & 1), float(i >> 1)) - .5) * 2. * uPx).rgb; c *= .25; float l = max(c.r, max(c.g, c.b)); o = vec4(c * smoothstep(.62, 1., l), 1.); }');
    const pF = prog(ent + 'uniform sampler2D uTex; uniform vec2 uDir; void main(){ float w[5] = float[](.227, .195, .122, .054, .016); vec3 c = texture(uTex, v).rgb * w[0]; for (int i = 1; i < 5; i++) c += (texture(uTex, v + uDir * float(i)).rgb + texture(uTex, v - uDir * float(i)).rgb) * w[i]; o = vec4(c, 1.); }');
    const pC = prog(ent + 'uniform sampler2D uSc, uHalo; uniform vec2 uPx; uniform float uK, uT, uG; void main(){ vec3 c = vec3(0.); for (int i = 0; i < 4; i++) c += texture(uSc, v + (vec2(float(i & 1), float(i >> 1)) - .5) * .5 * uPx).rgb; c *= .25; vec2 dv = (v - .5) * .0016; c.r = mix(c.r, texture(uSc, v + dv).r, .7); c.b = mix(c.b, texture(uSc, v - dv).b, .7); c += texture(uHalo, v).rgb * uK; float g = fract(sin(dot(v * 1000. + uT, vec2(12.9898, 78.233))) * 43758.5453); c += (g - .5) * uG; o = vec4(clamp(c, 0., 1.), 1.); }');
    const ext = gl.getExtension('KHR_parallel_shader_compile');
    const fin = () => {
      if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) { box.dataset.etat = 'échec'; console.warn('Scène ' + cle + ' : rendu 3D indisponible', gl.getShaderInfoLog(fs)); return; }
      box.dataset.etat = 'prêt';
      for (const p of [pB, pF, pC]) if (!gl.getProgramParameter(p, gl.LINK_STATUS)) { box.dataset.etat = 'échec'; console.warn('Fonderie : halo indisponible', gl.getProgramInfoLog(p)); return; }
      gl.useProgram(pr); const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
      const cible = (w, h) => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
        for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
        const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0); gl.bindFramebuffer(gl.FRAMEBUFFER, null); return { t, f, w, h }; };
      V.mkRT = ss => { if (V.rt) for (const k in V.rt) { gl.deleteTexture(V.rt[k].t); gl.deleteFramebuffer(V.rt[k].f); }
        const sw = Math.round(VUE3.W * ss), shh = Math.round(VUE3.H * ss); V.ss = ss; return V.rt = { sc: cible(sw, shh), a: cible(sw >> 2, shh >> 2), b: cible(sw >> 2, shh >> 2) }; };
      const rt = V.mkRT(QUAL[Math.min(3, qNiv(V))].ss);
      const uP = (p, ...n) => Object.fromEntries(n.map(k => [k, gl.getUniformLocation(p, k)]));
      Object.assign(V, { pr, rt, post: { pB, pF, pC, uB: uP(pB, 'uTex', 'uPx'), uF: uP(pF, 'uTex', 'uDir'), uC: uP(pC, 'uSc', 'uHalo', 'uPx', 'uK', 'uT', 'uG') } });
      const u = {}; for (const n of NOMS) u[n] = gl.getUniformLocation(pr, n);
      Object.assign(V, { gl, u, pret: true }); qAppliquer(V);
    };
    if (ext) { const att = () => { if (gl.isContextLost()) return; try { if (gl.getProgramParameter(pr, ext.COMPLETION_STATUS_KHR)) fin(); else setTimeout(att, 60); } catch (e) { box.dataset.etat = 'erreur ' + e.message; } }; att(); } else fin();
  };
  if (gl && qNiv(V) !== 4) V.compiler(); else if (gl) box.dataset.etat = 'image fixe';
  qAppliquer(V);
  return V;
}
// Projection d'un point de la scène sur l'écran (mêmes réglages que le shader), en pixels de la vue.
function projette(p) {
  const { EL, YAW, cible, ech, W, H } = VUE3, d = [-Math.sin(YAW) * Math.cos(EL), -Math.sin(EL), -Math.cos(YAW) * Math.cos(EL)];
  const rt = [-d[2], 0, d[0]], l = Math.hypot(rt[0], rt[2]); rt[0] /= l; rt[2] /= l;
  const up = [rt[1] * d[2] - rt[2] * d[1], rt[2] * d[0] - rt[0] * d[2], rt[0] * d[1] - rt[1] * d[0]];
  const q = [p[0] - cible[0], p[1] - cible[1], p[2] - cible[2]];
  return [W / 2 + (q[0] * rt[0] + q[1] * rt[1] + q[2] * rt[2]) / ech, H / 2 - (q[0] * up[0] + q[1] * up[1] + q[2] * up[2]) / ech];
}
// Le bras robot : deux segments, cinématique inverse dans le plan vertical qui passe par la cible.
function brasPoste(Wr) {
  const S = [8.9, .85, 2.2], dx = Wr[0] - S[0], dz = Wr[2] - S[2], hz = Math.max(.01, Math.hypot(dx, dz)), dy = Wr[1] - S[1], L1 = 1.45, L2 = 1.3;
  const d = Math.min(L1 + L2 - .02, Math.hypot(hz, dy)), a = Math.acos(Math.max(-1, Math.min(1, (L1 * L1 + d * d - L2 * L2) / (2 * L1 * d)))), sh = Math.atan2(dy, hz) + a;
  return { S, Ax: [-dz / hz, 0, dx / hz], E: [S[0] + dx / hz * L1 * Math.cos(sh), S[1] + L1 * Math.sin(sh), S[2] + dz / hz * L1 * Math.cos(sh)] };
}
const FORME_N = { lingot: 0, disque: 1, carre: 2, etoile: 3, moulin: 4 };
function dessinePoste(vue, i, t) {
  const V = vuePoste();
  if (!V.vis && FO.cyc == null) return;
  if (V.pret && FO.cyc == null) { if (t - (V.tder || 0) < 31) return; V.tder = t; } // la scène à 30 images/s
  if (!V.pret) {
    if (V.box.dataset.etat !== 'préparation') { dessinePoste2D(V.hud, i, t); return; }
    qImage(V, t, 'Préparation du rendu 3D…'); return;
  }
  if (qNiv(V) === 4) { qImage(V, t, ''); return; }
  V.imgPose = undefined;
  const p = poste(i), coul = PRODS.some(q => q.f === 'o' && q.i === i), cyc = FO.cyc != null ? FO.cyc : (t / (coul ? 8000 : 11000)) % 1;
  const ease = u => (u = Math.max(0, Math.min(1, u))) * u * (3 - 2 * u), fr = x => x - Math.floor(x), dans = (a, b) => cyc >= a && cyc < b;
  // le cycle : la poche va du four (P1) au moule (P2) en passant derrière le bras
  const P1 = [7.42, 1.3, 2.2], P2 = [10.9, 1.22, 2.2], base = [8.9, 2.2];
  const u = cyc < .2 ? 0 : cyc < .36 ? ease((cyc - .2) / .16) : cyc < .58 ? 1 : cyc < .76 ? 1 - ease((cyc - .58) / .18) : 0;
  const th = Math.PI * (1 - u), R = 1.48 + (2.0 - 1.48) * u, cup = [base[0] + Math.cos(th) * R, P1[1] + (P2[1] - P1[1]) * u + .35 * Math.sin(Math.PI * u), base[1] - Math.sin(th) * R * .75];
  const tilt = cyc < .36 ? 0 : cyc < .42 ? .95 * ease((cyc - .36) / .06) : cyc < .53 ? .95 : cyc < .59 ? .95 * (1 - ease((cyc - .53) / .06)) : 0;
  const niveau = cyc < .03 ? 0 : cyc < .19 ? ease((cyc - .03) / .16) : cyc < .4 ? 1 : cyc < .54 ? 1 - ease((cyc - .4) / .14) : 0;
  const tape = dans(.03, .19), verse = dans(.4, .54);
  const plein = cyc < .4 ? 0 : cyc < .54 ? ease((cyc - .4) / .14) : cyc < .86 ? 1 : 0, Tm = cyc < .4 ? 0 : cyc < .58 ? 1 : cyc < .86 ? 1 - .85 * (cyc - .58) / .28 : 0;
  const c = Math.cos(tilt), sn = Math.sin(tilt), lip = [cup[0] + c * .38 + sn * .17, cup[1] - sn * .38 + c * .17, cup[2]];
  const JA = tape ? [7.36, 1.72, 2.2] : lip, JB = tape ? [cup[0] - .05, cup[1] + .05 + .2 * niveau, 2.2] : [11.4, .82, 2.2];
  const Wr = [cup[0], cup[1] + .62, cup[2]], { S, E, Ax } = brasPoste(Wr);
  // démoulage : la plaque d'éjection monte la coulée au ras du moule, le pousseur la fait glisser sur le tapis surélevé
  const RF = { etoile: .46, moulin: .45 }[p.moule] || .4, sv = fr(cyc - .97), C3 = new Float32Array(16).fill(-1);
  for (let k = 0; k < 3; k++) { const x = 12.9 + (sv + k) * 3.3; if (x < 21.5) C3.set([x, .96, 2.2, Math.max(0, .08 - (sv + k) * .2)], k * 4); }
  const ej = cyc < .86 ? 0 : cyc < .89 ? .14 * ease((cyc - .86) / .03) : cyc < .97 ? .14 : .14 * (1 - ease((cyc - .97) / .03));
  const xc = 11.4 + 1.5 * ease((cyc - .91) / .06), rep = 10.5;
  const push = cyc < .89 ? rep : cyc < .91 ? rep + (11.4 - RF - rep) * ease((cyc - .89) / .02) : cyc < .97 ? xc - RF : 12.9 - RF + (rep - 12.9 + RF) * ease((cyc - .97) / .03);
  if (dans(.86, .97)) C3.set([xc, .82 + ej, 2.2, .15], 12);
  const gl = V.gl, uu = V.u;
  const RT = V.rt, P = V.post; gl.useProgram(V.pr); gl.bindFramebuffer(gl.FRAMEBUFFER, RT.sc.f); gl.viewport(0, 0, RT.sc.w, RT.sc.h);
  gl.uniform2f(uu.uRes, RT.sc.w, RT.sc.h); gl.uniform1f(uu.uT, t / 1000); gl.uniform1f(uu.uScale, VUE3.ech / V.ss); gl.uniform3f(uu.uTarget, ...VUE3.cible); gl.uniform1i(uu.uZero, 0); gl.uniform4f(uu.uQ, ...QUAL[Math.min(3, qNiv(V))].q); qDebut(V);
  gl.uniform3f(uu.uS, ...S); gl.uniform3f(uu.uE, ...E); gl.uniform3f(uu.uW, ...Wr); gl.uniform3f(uu.uCup, ...cup); gl.uniform3f(uu.uJA, ...JA); gl.uniform3f(uu.uJB, ...JB); gl.uniform3f(uu.uAx, ...Ax);
  gl.uniform1f(uu.uTilt, tilt); gl.uniform1f(uu.uFill, niveau); gl.uniform1f(uu.uJet, tape || verse ? 1 : 0); gl.uniform1f(uu.uMFill, plein); gl.uniform1f(uu.uMT, Tm);
  gl.uniform1f(uu.uRun, coul ? 1 : 0); gl.uniform1f(uu.uCuivre, p.mat === 'cuivre' ? 1 : 0); gl.uniform1f(uu.uPool, Math.sin(t / 700)); gl.uniform4fv(uu.uC, C3); gl.uniform1i(uu.uForme, FORME_N[p.moule] || 0); gl.uniform1f(uu.uEj, ej); gl.uniform1f(uu.uPush, push);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  posteGL(V, t);
  // calque : lueurs, étincelles, vapeur, étiquettes
  const h = V.hud.getContext('2d'); h.setTransform(2, 0, 0, 2, 0, 0); h.clearRect(0, 0, VUE3.W, VUE3.H);
  const lueur = (q, r, col, a) => { const [x, y] = projette(q), g = h.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, teinte(col, a)); g.addColorStop(1, teinte(col, 0)); h.fillStyle = g; h.fillRect(x - r, y - r, 2 * r, 2 * r); };
  const flk = .85 + .15 * Math.sin(t / 47) * Math.sin(t / 131);
  h.save(); h.globalCompositeOperation = 'lighter';
  for (const x of [5.8, 8.9, 11.4, 15.6]) { const [x1, y1] = projette([x, 5.4, 2.35]), [x2, y2] = projette([x, 0, 2.35]), gb = h.createLinearGradient(x1, y1, x2, y2);
    gb.addColorStop(0, 'rgba(170,205,255,.07)'); gb.addColorStop(.75, 'rgba(170,205,255,.025)'); gb.addColorStop(1, 'rgba(170,205,255,0)'); h.fillStyle = gb;
    h.beginPath(); h.moveTo(x1 - 14, y1); h.lineTo(x1 + 14, y1); h.lineTo(x2 + 95, y2); h.lineTo(x2 - 95, y2); h.closePath(); h.fill(); }
  if (tape || verse) { lueur(JB, 50, '#ffb04a', .25 * flk); }
  
  
  if (verse || tape) { const [x1, y1] = projette(JB); for (let k = 0; k < 26; k++) { const w = fr(t / 640 + k * .618), vx = (Math.sin(k * 91.7) - 0) * 70, vy = -50 - 60 * fr(Math.sin(k * 13.3) * 999), x = x1 + vx * w, y = y1 + vy * w + 150 * w * w; h.strokeStyle = 'rgba(255,' + (210 - 90 * w | 0) + ',110,' + (1 - w) + ')'; h.lineWidth = 1.4; h.beginPath(); h.moveTo(x, y); h.lineTo(x - vx * .035, y - (vy + 300 * w) * .035); h.stroke(); } }
  h.restore();
  if (Tm > .1 && cyc > .58 && cyc < .86) { const [x, y] = projette([11.4, 1.05, 2.2]); for (let k = 0; k < 8; k++) { const w = fr(t / 1900 + k / 8); h.fillStyle = 'rgba(210,225,240,' + (.16 * (1 - w)) + ')'; h.beginPath(); h.arc(x + (Math.sin(k * 3.1) * 30) + Math.sin(w * 6 + k) * 6, y - w * 80, 7 + w * 16, 0, 7); h.fill(); } }
  // hologramme de la forme du moule, tant que le moule est vide
  const vide = cyc < .4 || cyc > .97;
  if (vide) {
    const f = p.moule, pts = [], k8 = (n, r1, r2) => { for (let k = 0; k < 2 * n; k++) { const a = k * Math.PI / n, r = k % 2 ? r2 : r1; pts.push([Math.cos(a) * r, Math.sin(a) * r]); } };
    if (f === 'disque') for (let k = 0; k < 32; k++) pts.push([Math.cos(k / 16 * Math.PI) * .4, Math.sin(k / 16 * Math.PI) * .4]);
    else if (f === 'carre') pts.push([-.4, -.4], [.4, -.4], [.4, .4], [-.4, .4]);
    else if (f === 'etoile') k8(8, .46, .24);
    else if (f === 'moulin') for (let k = 0; k < 8; k++) { const a = k * Math.PI / 4; pts.push([Math.cos(a) * .12, Math.sin(a) * .12], [Math.cos(a + .32) * .45, Math.sin(a + .32) * .45]); }
    else pts.push([-.4, -.2], [.4, -.2], [.4, .2], [-.4, .2]);
    const bob = .04 * Math.sin(t / 600), a0 = .55 + .15 * Math.sin(t / 230);
    h.save(); h.globalCompositeOperation = 'lighter'; h.shadowColor = '#43d1ff'; h.shadowBlur = 10;
    for (const [y, al] of [[1.38 + bob, a0], [1.58 + bob, a0 * .7]]) {
      h.strokeStyle = 'rgba(67,209,255,' + al + ')'; h.lineWidth = 1.4; h.beginPath();
      pts.forEach(([x, z], k) => { const [X, Y] = projette([11.4 + x, y, 2.2 + z]); k ? h.lineTo(X, Y) : h.moveTo(X, Y); }); h.closePath(); h.stroke();
    }
    h.strokeStyle = 'rgba(67,209,255,' + (a0 * .35) + ')'; h.lineWidth = 1; h.beginPath();
    pts.forEach(([x, z], k) => { if (k % Math.max(1, pts.length >> 3)) return; const [X1, Y1] = projette([11.4 + x, 1.38 + bob, 2.2 + z]), [X2, Y2] = projette([11.4 + x, 1.58 + bob, 2.2 + z]); h.moveTo(X1, Y1); h.lineTo(X2, Y2); }); h.stroke();
    const [ex, ey] = projette([11.4, .78, 2.2]), [hx0, hy0] = projette([11.4, 1.38 + bob, 2.2]), g = h.createLinearGradient(ex, ey, hx0, hy0);
    g.addColorStop(0, 'rgba(67,209,255,.22)'); g.addColorStop(1, 'rgba(67,209,255,0)'); h.shadowBlur = 0; h.fillStyle = g;
    h.beginPath(); h.moveTo(ex - 22, ey); h.lineTo(ex + 22, ey); h.lineTo(hx0 + 46, hy0); h.lineTo(hx0 - 46, hy0); h.closePath(); h.fill();
    const sc = fr(t / 1500), [sx0, sy0] = projette([11.4, 1.38 + bob + .2 * sc, 2.2]); h.fillStyle = 'rgba(67,209,255,.18)'; h.fillRect(sx0 - 40, sy0, 80, 1.5);
    h.restore();
  }
}
function posteGL(V, t) {
  const gl = V.gl, RT = V.rt, P = V.post;
  const passe = (prg, dst, w, h) => { gl.useProgram(prg); gl.bindFramebuffer(gl.FRAMEBUFFER, dst ? dst.f : null); gl.viewport(0, 0, w, h); };
  gl.activeTexture(gl.TEXTURE0);
  passe(P.pB, RT.a, RT.a.w, RT.a.h); gl.bindTexture(gl.TEXTURE_2D, RT.sc.t); gl.uniform1i(P.uB.uTex, 0); gl.uniform2f(P.uB.uPx, 1 / RT.sc.w, 1 / RT.sc.h); gl.drawArrays(gl.TRIANGLES, 0, 3);
  for (const [src, dst, dx, dy] of [[RT.a, RT.b, 1.2, 0], [RT.b, RT.a, 0, 1.2], [RT.a, RT.b, 2.6, 0], [RT.b, RT.a, 0, 2.6]]) {
    passe(P.pF, dst, dst.w, dst.h); gl.bindTexture(gl.TEXTURE_2D, src.t); gl.uniform1i(P.uF.uTex, 0); gl.uniform2f(P.uF.uDir, dx / src.w, dy / src.h); gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  passe(P.pC, null, VUE3.W, VUE3.H); gl.bindTexture(gl.TEXTURE_2D, RT.sc.t); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, RT.a.t); gl.activeTexture(gl.TEXTURE0);
  gl.uniform1i(P.uC.uSc, 0); gl.uniform1i(P.uC.uHalo, 1); gl.uniform2f(P.uC.uPx, 1 / VUE3.W, 1 / VUE3.H); gl.uniform1f(P.uC.uK, .85); gl.uniform1f(P.uC.uT, (t / 1000) % 100); gl.uniform1f(P.uC.uG, .035); gl.drawArrays(gl.TRIANGLES, 0, 3); qFin(V);
}
// ───────── v35/v36 : scènes de la Façonneuse et de l'Assembleuse (onglet Fonctionnement), même caméra que la Fonderie ─────────
// Moteur commun : vue à 35° sans perspective (mêmes EL et YAW que le poste de coulée), décor de la Fonderie (mur à nervures,
// bandeau cyan, écrans, voyants, conduites ; sol en tôles, caillebotis sous les machines, bandes de sécurité, couloirs
// lumineux), projecteurs avec faisceaux légers, reflets, halo, grain. Chaque scène ajoute ses zones, sa géométrie, ses
// matières et ses lumières ; le calque 2D porte les étincelles et la vapeur.
var SCN = null;
const GLSL_SC_A = String.raw`#version 300 es
precision highp float;
uniform vec2 uRes; uniform float uT, uScale; uniform vec3 uTgt; uniform int uZero; uniform vec4 uQ;
out vec4 sortie;
const float PI = 3.14159265;
float gT = 0.;
float sdBox(vec3 p, vec3 b, float r) { vec3 q = abs(p) - b + r; return length(max(q, 0.)) + min(max(q.x, max(q.y, q.z)), 0.) - r; }
float sdCyl(vec3 p, float r, float h) { vec2 d = abs(vec2(length(p.xz), p.y)) - vec2(r, h); return min(max(d.x, d.y), 0.) + length(max(d, 0.)); }
float sdTor(vec3 p, float R, float r) { return length(vec2(length(p.xz) - R, p.y)) - r; }
float sdCap(vec3 p, vec3 a, vec3 b, float r) { vec3 pa = p - a, ba = b - a; float h = clamp(dot(pa, ba) / dot(ba, ba), 0., 1.); return length(pa - ba * h) - r; }
float hs(vec3 p) { p = fract(p * .3183099 + .1); p *= 17.; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float vn(vec3 x) { vec3 i = floor(x), f = fract(x); f = f * f * (3. - 2. * f);
  return mix(mix(mix(hs(i), hs(i + vec3(1, 0, 0)), f.x), mix(hs(i + vec3(0, 1, 0)), hs(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(hs(i + vec3(0, 0, 1)), hs(i + vec3(1, 0, 1)), f.x), mix(hs(i + vec3(0, 1, 1)), hs(i + vec3(1, 1, 1)), f.x), f.y), f.z); }
vec3 tapE(int i) { return .5773 * (2. * vec3(float(((i + 3) >> 1) & 1), float((i >> 1) & 1), float(i & 1)) - 1.); }
vec2 U(vec2 a, vec2 b) { return a.x < b.x ? a : b; }
mat2 rot(float a) { float c = cos(a), s = sin(a); return mat2(c, s, -s, c); }
float rq(vec2 p, vec2 c, vec2 b) { vec2 d = abs(p - c) - b; return max(d.x, d.y); }
vec3 corps(float T) { return clamp(vec3(1., .26 + .7 * T, .04 + .8 * T * T) * (2.6 * T + 1.6 * T * T), 0., 9.); }
`;
// le décor de la Fonderie : mur proche à nervures, sol en tôles, caillebotis et bandes autour des zones de machines
const halleSC = (zm, zl) => String.raw`
const float ZM = ${zm}, ZL = ${zl};
vec2 halle(vec3 p) {
  vec2 r = vec2(p.y, 0.);
  r = U(r, vec2(p.z - ZM, 1.));
  r = U(r, vec2(length(p.yz - vec2(3.05, ZM + .17)) - .1, 3.));
  r = U(r, vec2(length(p.yz - vec2(3.32, ZM + .15)) - .07, 3.));
  r = U(r, vec2(length(p.yz - vec2(1.85, ZM + .13)) - .06, 3.));
  r = U(r, vec2(length(p.yz - vec2(1.7, ZM + .11)) - .035, 11.));
  r = U(r, vec2(sdBox(vec3(p.x, p.y - 2.55, p.z - ZM - .02), vec3(80., .025, .03), 0.), 10.));
  return r;
}
void matHalle(float m, vec3 p, vec3 n, inout vec3 alb, inout vec3 em, inout float gl, inout float met, inout float sp) {
  if (m < .5) {
    vec2 pp = p.xz * vec2(.5, 1.), gg = abs(fract(pp) - .5); float j = smoothstep(.485, .5, max(gg.x, gg.y)), v = hs(vec3(floor(pp), 3.));
    alb = mix(vec3(.03, .036, .047) * (.75 + .5 * v), vec3(.006), j); gl = .6; sp = 80.; met = .35;
    float zz = zone(p.xz);
    if (zz < 0.) { float gx = step(.55, fract(p.x * 9.)); alb = mix(vec3(.026, .03, .036), vec3(.004), gx); gl = .4; met = .5; }
    else if (zz < .055) { float s2 = step(.5, fract((p.x + p.z) * 4.5)); alb = mix(vec3(.36, .26, .03), vec3(.015), s2); gl = .3; met = 0.; }
    alb *= .7 + .45 * vn(p * 2.5); gl *= .6 + .6 * vn(p * 7.);
  } else {
    float px = p.x / 1.6, fx = fract(px), id = floor(px);
    float seam = max(smoothstep(.47, .5, abs(fx - .5)), 1. - smoothstep(.0, .02, abs(p.y - 1.05)));
    alb = mix(vec3(.034, .044, .06) * (.8 + .4 * hs(vec3(id, 1., 2.))), vec3(.008, .01, .015), seam); gl = .35; sp = 30.; met = .2;
    em += vec3(.2, .7, 1.) * (1. - smoothstep(.0, .025, abs(p.y - 2.35))) * .4 * step(.06, abs(fx - .5));
    if (mod(id, 2.) < .5 && abs(fx - .5) < .3 && p.y > .3 && p.y < .85) alb *= .35 + .65 * step(.45, fract(p.y * 24.));
    if (mod(id, 3.) < .5 && abs(fx - .3) < .09 && abs(p.y - 1.5) < .22) { alb = vec3(.02, .05, .08); em += vec3(.1, .4, .6) * (.14 + .1 * step(.5, fract(p.y * 14. + id * .37))) * step(.02, abs(fract(p.y * 14.) - .5)); }
    if (mod(id + 1., 4.) < .5 && abs(fx - .7) < .03 && abs(p.y - .6) < .03) em += vec3(.3, 1., .5) * .8 * step(.5, fract(uT * .7 + id * .3));
    alb *= .78 + .38 * (vn(p * 5.) * .6 + vn(p * 21.) * .4);
  }
}
// tapis à chevrons lumineux (comme ceux de la Fonderie)
void matTapis(vec3 p, vec3 n, float hw, inout vec3 alb, inout vec3 em, inout float gl, inout float met) {
  alb = vec3(.025, .03, .035); gl = .4; met = .3;
  if (abs(n.y) < .5) alb *= .5 + .7 * step(.5, fract(p.x * 10.));
  if (n.y > .7) { float d = abs(p.z - ZL), ch = step(.72, fract(p.x * 2.2 + d * 1.6 - uT * .9)); em += vec3(.15, .6, .9) * ch * .42 * (1. - smoothstep(hw - .06, hw, d)); }
}
`;
const GLSL_SC_B = String.raw`
void main() {
  vec2 fc = gl_FragCoord.xy;
  const float EL = .6109, YAW = .16;
  vec3 rd = normalize(vec3(-sin(YAW) * cos(EL), -sin(EL), -cos(YAW) * cos(EL)));
  vec3 rt = normalize(cross(rd, vec3(0., 1., 0.))), up = cross(rt, rd);
  vec3 ro = uTgt + rt * (fc.x - uRes.x * .5) * uScale + up * (fc.y - uRes.y * .5) * uScale - rd * 40.;
  // une seule boucle : marche du rayon, puis 4 échantillons de normale, 5 d'occlusion, l'ombre ; map() n'est appelée qu'ici
  float t = 20.; bool tou = false; vec3 p = vec3(0.), n = vec3(0.); float mh = 0., gTs = 0., ao = 0., sc = 1., sh = 1., st = .02; int ph = 0, k = 0;
  vec3 q = ro + rd * t;
  for (int it = 0; it < 215 + uZero; it++) {
    vec2 d = map(q);
    if (ph == 0) { if (d.x < .0012) { tou = true; p = q; mh = d.y; gTs = gT; ph = 1; k = 0; q = p + .0015 * tapE(0); } else { t += d.x; if (t > 90. || float(it) > uQ.w) break; q = ro + rd * t; } }
    else if (ph == 1) { n += tapE(k) * d.x; k++; if (k < 4) q = p + .0015 * tapE(k); else { n = normalize(n); ph = 2; k = 0; q = p + n * .02; } }
    else if (ph == 2) { ao += (.02 + .11 * float(k) - d.x) * sc; sc *= .7; k++; if (float(k) < uQ.y) q = p + n * (.02 + .11 * float(k)); else { if (uQ.x < .5) break; ph = 3; k = 0; q = p + n * .003 + KEYD * st; } }
    else { if (d.y > 98.) st += d.x; else { sh = min(sh, 10. * d.x / st); st += clamp(d.x, .02, .3); } k++; if (sh < .01 || st > 7. || float(k) >= uQ.x) break; q = p + n * .003 + KEYD * st; }
  }
  vec3 col = vec3(.01, .015, .025); float tf = tou ? t : 60.;
  if (tou) {
    ao = clamp(1. - 2.2 * ao, 0., 1.); sh = clamp(sh, 0., 1.);
    gT = gTs; float m = mh; vec3 alb = vec3(.1), em = vec3(0.); float gl = .3, met = 0., sp = 40.;
    materiau(m, p, n, alb, em, gl, met, sp);
    contact(m, p, alb, em); if (m > 1.5) alb *= mix(.6, 1., ao);
    vec3 V = -rd, amb = mix(vec3(.012, .018, .028), vec3(.05, .07, .1), n.y * .5 + .5);
    col = alb * (amb * ao * 1.6 + vec3(.8, .88, 1.05) * max(dot(n, KEYD), 0.) * sh * .6 + vec3(.05, .12, .2) * max(dot(n, normalize(vec3(.6, .3, -.7))), 0.) * ao) + vec3(.8, .88, 1.) * pow(max(dot(n, normalize(KEYD + V)), 0.), sp) * gl * sh * .55;
    { vec3 R = reflect(rd, n), F0 = mix(vec3(.04), alb * 2.2 + .05, met), fr = F0 + (1. - F0) * pow(1. - max(dot(n, V), 0.), 5.);
      vec3 ec = mix(vec3(.008, .012, .02), vec3(.05, .07, .1), smoothstep(-.2, .7, R.y)) + vec3(.6, .8, 1.) * smoothstep(.93, 1., sin(R.x * 7. + R.z * 2.) * .5 + .5) * smoothstep(.35, .8, R.y) * .7 + vec3(1., .45, .12) * .04 * smoothstep(.1, -.4, R.y);
      col += ec * fr * ao * (.3 + .7 * gl) * mix(.35, 1., met); }
    for (int k = uZero; k < NSP; k++) { vec3 ld = spotP(k) - p; float dl = length(ld); ld /= dl; float cone = smoothstep(.88, .965, ld.y);
      col += (alb * max(dot(n, ld), 0.) + (gl * .45 + met * .3) * pow(max(dot(n, normalize(ld + V)), 0.), sp)) * vec3(.85, .93, 1.) * cone * 10. / (dl * dl) * ao; }
    for (int k = uZero; k < NPL; k++) { vec4 pl = ptL(k); vec3 ld = pl.xyz - p; float dl = length(ld); ld /= dl;
      col += (alb * max(dot(n, ld), 0.) + gl * .35 * pow(max(dot(n, normalize(ld + V)), 0.), sp)) * ptC(k) * pl.w / (1. + dl * dl * .45) * ao; }
    col += em;
  }
  { float jit = hs(vec3(fc, fract(uT) * 50.)), t0 = max(20., tf - 12.), L = tf - t0; vec3 vol = vec3(0.);
    for (int i = uZero; i < 12; i++) { if (float(i) >= uQ.z) break; vec3 q = ro + rd * (t0 + (float(i) + jit) / uQ.z * L);
      for (int k = uZero; k < NSP; k++) { vec3 d = spotP(k) - q; float dl = length(d); vol += vec3(.85, .93, 1.) * smoothstep(.9, .975, d.y / dl) / (1. + dl * dl * .06); }
      for (int k = uZero; k < NPL; k++) { vec4 pl = ptL(k); vec3 d = pl.xyz - q; vol += ptC(k) * pl.w * .05 / (1. + dot(d, d) * 3.); } }
    col += vol * L / max(uQ.z, 1.) * DENS; }
  col = col * (2.51 * col + .03) / (col * (2.43 * col + .59) + .14);
  vec2 uv = fc / uRes - .5; col *= 1. - .55 * dot(uv * vec2(.9, 1.4), uv * vec2(.9, 1.4));
  sortie = vec4(pow(clamp(col, 0., 1.), vec3(1. / 2.2)), 1.);
}`;

// ── Façonneuse : four de chauffe → scie (laser de coupe) → presse ; les plaques repartent à droite
const GLSL_SCF = GLSL_SC_A + String.raw`
uniform vec4 uPos[5], uSiz[5]; uniform float uBlade, uRam, uHeat, uCut, uLaser;
const vec3 KEYD = normalize(vec3(-.45, .85, .5));
const float DENS = .02;
float zone(vec2 q) { return min(min(rq(q, vec2(-4.5, 0.), vec2(1.35, 1.05)), rq(q, vec2(0., 0.), vec2(.75, 1.3))), rq(q, vec2(4.5, 0.), vec2(1.6, 1.25))); }
` + halleSC('-2.4', '0.') + String.raw`
const int NSP = 3, NPL = 3;
vec3 spotP(int k) { return vec3(k == 0 ? -4.5 : k == 1 ? 0. : 4.5, 5.4, .15); }
vec4 ptL(int k) { return k == 0 ? vec4(-4.5, 1.6, .2, .6 + 1.6 * uHeat) : k == 1 ? vec4(0., max(uBlade - .55, .95), .3, 3. * uCut) : vec4(uPos[0].x, 1.4, 0., 1.6 * uPos[0].w * uSiz[0].w); }
vec3 ptC(int k) { return k == 1 ? vec3(1., .62, .25) : vec3(1., .42, .12); }
vec2 map(vec3 p) {
  vec2 r = halle(p);
  // convoyeur : il entre par la gauche et sort par la droite du cadre
  r = U(r, vec2(sdBox(p - vec3(2., .75, 0.), vec3(16., .15, .32), .03), 6.));
  r = U(r, vec2(sdBox(vec3(p.x - 2., p.y - .93, abs(p.z) - .34), vec3(16., .03, .025), .01), 3.));
  { vec3 q = p; q.x = mod(q.x + 1., 2.) - 1.; r = U(r, vec2(sdBox(vec3(q.x, q.y - .3, abs(q.z) - .3), vec3(.06, .3, .06), .01), 3.)); }
  // four de chauffe à induction : caisson, hublot, bobines aux bouches, ouïes, conduites vers le mur
  { vec3 q = p - vec3(-4.5, 1.05, 0.); float bb = sdBox(q - vec3(0., .5, -.7), vec3(1.3, 1.6, 1.8), 0.);
    if (bb < .3) {
      float d = sdBox(q, vec3(1.1, .95, .8), .08); d = max(d, -sdBox(q - vec3(0., -.12, 0.), vec3(1.3, .3, .4), .03)); r = U(r, vec2(d, 2.));
      r = U(r, vec2(sdBox(q - vec3(0., .28, .81), vec3(.72, .13, .012), .0), 9.));
      r = U(r, vec2(sdBox(vec3(abs(q.x) - .5, q.y - .96, q.z), vec3(.3, .012, .5), .0), 9.));
      r = U(r, vec2(sdBox(vec3(abs(q.x) - .5, q.y - .955, q.z), vec3(.34, .02, .55), .01) + .0, 3.));
      for (int k = 0; k < 2 + uZero; k++) { vec3 c = q - vec3(-1.12 + 2.24 * float(k), -.12, 0.); r = U(r, vec2(sdTor(c.yxz, .4, .055), 5.)); }
      r = U(r, vec2(sdBox(vec3(q.x, q.y - .6, abs(q.z) - .81), vec3(1.0, .012, .006), .0), 10.));
      for (int k = 0; k < 2 + uZero; k++) { float x = -.4 + .8 * float(k); r = U(r, vec2(min(sdCap(q, vec3(x, .95, -.35), vec3(x, 1.6, -.35), .07), sdCap(q, vec3(x, 1.6, -.35), vec3(x, 1.6, -2.3), .07)), 3.)); }
    } else r = U(r, vec2(bb - .2, 99.)); }
  // scie : portique, chariot, vérin, carter ambre, lame, moteur, laser de coupe
  { float bb = sdBox(p - vec3(0., 1.6, 0.), vec3(1., 1.6, 1.4), 0.);
    if (bb < .3) {
      r = U(r, vec2(sdBox(vec3(p.x, p.y - 1.45, abs(p.z) - 1.05), vec3(.14, 1.45, .14), .03), 2.));
      r = U(r, vec2(sdBox(p - vec3(0., 2.95, 0.), vec3(.2, .15, 1.2), .04), 4.));
      r = U(r, vec2(sdCap(p, vec3(0., uBlade + .65, 0.), vec3(0., 2.85, 0.), .06), 11.));
      vec3 b = p - vec3(0., uBlade, 0.), bx = b.yxz;
      float car = max(max(sdCyl(bx, .67, .11), -sdCyl(bx, .6, .2)), -b.y - .02); r = U(r, vec2(car, 4.));
      r = U(r, vec2(sdBox(b - vec3(0., .66, 0.), vec3(.2, .1, .26), .03), 3.));
      float an = atan(b.z, b.y) + uT * 25.; r = U(r, vec2(sdCyl(bx, .55 + .025 * fract(an * 6.366), .014) * .9, 8.));
      r = U(r, vec2(sdCyl(bx - vec3(0., .05, 0.), .1, .05), 3.));
      r = U(r, vec2(sdCap(p, vec3(.2, uBlade, 0.), vec3(.62, uBlade, 0.), .16), 3.));
      r = U(r, vec2(sdTor((p - vec3(.62, uBlade, 0.)).yxz, .16, .02), 10.));
      if (uLaser > .5) r = U(r, vec2(sdCap(p, vec3(-.25, uBlade + .55, 0.), vec3(-.02, 1.33, 0.), .008), 12.));
    } else r = U(r, vec2(bb - .2, 99.)); }
  // presse hydraulique : banc, enclume, colonnes, couronne, vérin, coulisseau rayé, voyant
  { vec3 q = p - vec3(4.5, 0., 0.); float bb = sdBox(q - vec3(0., 2., 0.), vec3(1.55, 2.1, 1.3), 0.);
    if (bb < .3) {
      r = U(r, vec2(sdBox(q - vec3(0., .38, 0.), vec3(1.35, .38, 1.05), .04), 2.));
      r = U(r, vec2(sdBox(vec3(q.x, q.y - .8, abs(q.z) - .7), vec3(1.2, .05, .3), .02), 3.));
      r = U(r, vec2(sdCyl(vec3(abs(q.x) - 1.08, q.y - 1.95, abs(q.z) - .8), .11, 1.1), 11.));
      r = U(r, vec2(min(sdBox(vec3(q.x, q.y - 3.3, abs(q.z) - .82), vec3(1.42, .22, .2), .05), sdBox(q - vec3(0., 3.3, 0.), vec3(.55, .2, 1.0), .05)), 4.));
      r = U(r, vec2(sdBox(q - vec3(0., 3.3, 1.025), vec3(1.2, .035, .006), .0), 10.));
      r = U(r, vec2(sdBox(q - vec3(.95, 3.3, 1.03), vec3(.08, .08, .02), .02), 15.));
      r = U(r, vec2(sdCyl(q - vec3(0., 3.8, 0.), .45, .22), 3.));
      r = U(r, vec2(sdCyl(q - vec3(0., (uRam + .36 + 3.) * .5, 0.), .17, max(.01, (3. - uRam - .36) * .5)), 11.));
      r = U(r, vec2(sdBox(q - vec3(0., uRam + .18, 0.), vec3(1.25, .18, .78), .03), 14.));
    } else r = U(r, vec2(bb - .2, 99.)); }
  // pièces : lingot, moitiés, plaques
  for (int k = 0; k < 5 + uZero; k++) { vec4 c = uPos[k], s = uSiz[k]; if (s.w > .5) { float d = sdBox(p - c.xyz, s.xyz, .022); if (d < r.x) { r = vec2(d, 7.); gT = c.w; } } }
  return r;
}
void materiau(float m, vec3 p, vec3 n, inout vec3 alb, inout vec3 em, inout float gl, inout float met, inout float sp) {
  if (m < 1.5) { matHalle(m, p, n, alb, em, gl, met, sp); return; }
  float us = vn(p * 5.) * .6 + vn(p * 21.) * .4;
  if (m < 2.5) { vec3 f = fract(p * 2.5); float seam = max(max(smoothstep(.96, 1., f.x), smoothstep(.96, 1., f.y)), smoothstep(.96, 1., f.z)) * (1. - abs(n.y)); alb = mix(vec3(.075, .11, .16), vec3(.02, .03, .045), seam) * (.78 + .38 * us); gl = .55; met = .3; sp = 50.; }
  else if (m < 3.5) { alb = vec3(.06, .065, .075) * (.78 + .38 * us); gl = .8; met = .8; sp = 80.; }
  else if (m < 4.5) { vec3 f = fract(p * 3.); float seam = smoothstep(.95, 1., max(f.x, f.z)) * (1. - abs(n.y)); alb = mix(vec3(.62, .34, .05), vec3(.12, .07, .02), seam) * (.85 + .3 * us); gl = .55; sp = 40.;
    float ch = smoothstep(.77, .8, vn(p * 18.) * .65 + vn(p * 55.) * .35); alb = mix(alb, vec3(.2, .2, .22), ch); met = ch; gl = mix(gl, .9, ch); }
  else if (m < 5.5) { float pul = .5 + .5 * sin(uT * 4. - p.x * 9.); alb = vec3(.55, .25, .1); gl = 1.; met = 1.; sp = 60.; em = vec3(1., .4, .08) * (.15 + (.4 + .8 * uHeat) * pul * pul); }
  else if (m < 6.5) matTapis(p, n, .3, alb, em, gl, met);
  else if (m < 7.5) { float nz = vn(p * 14.); alb = vec3(.15, .16, .18) * (.8 + .3 * nz); gl = .9; met = 1. - clamp(gT * 2.5, 0., 1.); sp = 90.; em = corps(gT) * .55 * (.85 + .3 * nz);
    if (uLaser > .5 && n.y > .7) em += vec3(1., .1, .05) * 3. * (1. - smoothstep(.006, .016, abs(p.x))); }
  else if (m < 8.5) { float rr = length(p.yz - vec2(uBlade, 0.)); alb = vec3(.55, .58, .62) * (.8 + .2 * sin(rr * 300.)); gl = 1.; met = 1.; sp = 140.; }
  else if (m < 9.5) { em = vec3(1., .38, .07) * (.25 + 2. * uHeat) * (.8 + .2 * sin(uT * 9.)); alb = vec3(.02); gl = 1.; }
  else if (m < 10.5) { em = vec3(.2, .75, 1.) * 1.3; alb = vec3(0.); }
  else if (m < 11.5) { alb = vec3(.5, .53, .58); gl = 1.; met = 1.; sp = 120.; }
  else if (m < 12.5) { em = vec3(1., .12, .06) * 4.; alb = vec3(0.); }
  else if (m < 14.5) { alb = vec3(.06, .065, .075) * (.78 + .38 * us); gl = .8; met = .8; sp = 80.; if (abs(n.y) < .5 && p.y < uRam + .1) { float s2 = step(.5, fract((p.x + p.y) * 3.)); alb = mix(vec3(.5, .36, .04), vec3(.02), s2); met = 0.; } }
  else { em = (uRam < 2. ? vec3(1., .2, .1) : vec3(.3, 1., .5)) * 1.6; alb = vec3(0.); }
}
// ombres de contact : tapis et enclume sous les pièces
void contact(float m, vec3 p, inout vec3 alb, inout vec3 em) {
  if (abs(m - 6.) > .5 && abs(m - 3.) > .5) return; float cs = 1.;
  for (int k = 0; k < 5; k++) { vec4 c = uPos[k], z = uSiz[k]; if (z.w > .5 && p.y < c.y) { vec2 d = abs(p.xz - c.xz) - z.xz; cs *= mix(.25, 1., smoothstep(-.02, .14, length(max(d, 0.)) + min(max(d.x, d.y), 0.))); } }
  alb *= cs; em *= cs;
}
` + GLSL_SC_B;

// ── Assembleuse : la pince pose le corps puis le couvercle, la torche soude pendant que le plateau tourne, la visseuse serre
const GLSL_SCA = GLSL_SC_A + String.raw`
uniform vec3 uAS[3], uAE[3], uAW[3], uAX[3], uArc; uniform float uGrip, uSpin, uWeld, uRot, uArcOn; uniform vec4 uPal, uCyl, uCap, uBolt, uPrev, uFeed; uniform vec2 uPince; uniform vec3 uKnee;
const vec3 KEYD = normalize(vec3(-.45, .85, .5));
const float DENS = .022;
float zone(vec2 q) { float c = min(length(q - vec2(-1.5, -1.25)), length(q - vec2(1.5, -1.25))) - .68; return min(min(c, rq(q, vec2(-3., -1.5), vec2(.6, .75))), rq(q, vec2(0., -.22), vec2(1.05, 1.35))); }
` + halleSC('-2.9', '0.') + String.raw`
const int NSP = 3, NPL = 2;
vec3 spotP(int k) { return k == 0 ? vec3(0., 5.4, .15) : k == 1 ? vec3(-2.9, 5.4, .15) : vec3(3.2, 5.4, .15); }
vec4 ptL(int k) { return k == 0 ? vec4(uArc, uArcOn * (2.2 + 1.2 * sin(uT * 53.) * sin(uT * 31.))) : vec4(uPal.x + .3, 1.1, 0., uArcOn * .7); }
vec3 ptC(int k) { return k == 0 ? vec3(.7, .82, 1.) : vec3(1., .45, .12); }
void produit(vec3 p, float x, float ro, float cylOn, vec3 cylC, float capOn, vec3 capC, float weld, vec4 bolts, float hot, inout vec2 r) {
  vec3 q = p - vec3(x, 0., 0.); q.xz = rot(ro) * q.xz;
  float bb = sdBox(q - vec3(0., 1.2, 0.), vec3(.65, .5, .55), 0.);
  if (bb > .3) { r = U(r, vec2(bb - .2, 99.)); return; }
  r = U(r, vec2(sdBox(q - vec3(0., .91, 0.), vec3(.55, .035, .45), .02), 8.));
  r = U(r, vec2(sdBox(q - vec3(0., .985, 0.), vec3(.42, .04, .32), .015), 7.));
  for (int i = 0; i < 4 + uZero; i++) { float sx = (i & 1) == 0 ? -1. : 1., sz = (i & 2) == 0 ? -1. : 1., bh = bolts[i];
    vec3 bq = q - vec3(sx * .32, 1.025, sz * .22);
    r = U(r, vec2(min(sdCyl(bq - vec3(0., bh * .5, 0.), .028, bh * .5), sdCyl(bq - vec3(0., bh + .02, 0.), .05, .02)), 11.)); }
  { vec3 bq = q - vec3(0., 1.045, 0.); float a = mod(atan(bq.z, bq.x), 6.2831853);
    if (a <= weld * 6.2831853 + .001) { float d = sdTor(bq, .212, .03); if (d < r.x) { r = vec2(d, 13.); gT = hot * (1. - clamp((weld * 6.2831853 - a) / 1.4, 0., 1.)); } } }
  if (cylOn > .5) { vec3 cq = p - cylC; r = U(r, vec2(sdCyl(cq, .2, .25), 12.)); r = U(r, vec2(sdTor(cq - vec3(0., .12, 0.), .203, .012), 10.)); }
  if (capOn > .5) { vec3 kq = p - capC; r = U(r, vec2(sdCyl(kq, .24, .04), 3.)); r = U(r, vec2(sdTor(kq - vec3(0., .042, 0.), .15, .013), 10.)); }
}
vec2 map(vec3 p) {
  vec2 r = halle(p);
  // convoyeur
  r = U(r, vec2(sdBox(p - vec3(0., .72, 0.), vec3(14., .15, .5), .03), 6.));
  r = U(r, vec2(sdBox(vec3(p.x, p.y - .9, abs(p.z) - .52), vec3(14., .03, .025), .01), 3.));
  { vec3 q = p; q.x = mod(q.x + 1., 2.) - 1.; r = U(r, vec2(sdBox(vec3(q.x, q.y - .29, abs(q.z) - .45), vec3(.06, .29, .06), .01), 3.)); }
  // barrières lumineuses au fond de la cellule
  { vec3 lq = vec3(abs(p.x) - 2.3, p.y - 1.1, p.z + 2.5); r = U(r, vec2(sdBox(lq, vec3(.06, 1.1, .06), .015), 3.)); r = U(r, vec2(sdBox(lq + vec3(.064, 0., 0.), vec3(.004, .95, .022), 0.), 9.)); }
  // alimentation : caissons, liseré ambre, corps et couvercles
  for (int k = 0; k < 2 + uZero; k++) { float z = k == 0 ? -1.1 : -1.9; vec3 q = p - vec3(-3., 0., z);
    r = U(r, vec2(sdBox(q - vec3(0., .42, 0.), vec3(.46, .42, .3), .03), 2.));
    r = U(r, vec2(sdBox(q - vec3(0., .83, .29), vec3(.44, .012, .012), .0), 4.));
    r = U(r, vec2(sdBox(q - vec3(.3, .55, .305), vec3(.06, .04, .006), .0), 10.)); }
  // approvisionnement : deux convoyeurs à rouleaux venus de la gauche ; les files avancent d'un cran après chaque prise
  { float bb = sdBox(p - vec3(-9., .9, -1.5), vec3(5.9, .65, .75), 0.);
    if (bb < .3) {
      for (int k = 0; k < 2 + uZero; k++) { float z = k == 0 ? -1.1 : -1.9;
        r = U(r, vec2(sdBox(p - vec3(-8.9, .76, z), vec3(5.44, .08, .27), .02), 16.));
        r = U(r, vec2(sdBox(vec3(p.x + 8.9, p.y - .87, abs(p.z - z) - .29), vec3(5.44, .03, .02), .008), 3.));
        { vec3 lq = vec3(mod(p.x + 1., 1.6) - .8, p.y - .34, abs(p.z - z) - .22); r = U(r, vec2(sdBox(lq, vec3(.05, .34, .05), .01), 3.)); } }
      // file de corps (pas .55) et file de couvercles (pas .6), la tête au poste de prise x = -3.21
      { float xr = -3.21 + uFeed.x - p.x, c = clamp(floor(xr / .55 + .5), uFeed.y, 22.); vec3 cq = vec3(p.x - (-3.21 + uFeed.x - c * .55), p.y - 1.09, p.z + 1.1);
        r = U(r, vec2(sdCyl(cq, .2, .25), 12.)); r = U(r, vec2(sdTor(cq - vec3(0., .12, 0.), .203, .012), 10.)); }
      { float xr = -3.21 + uFeed.z - p.x, c = clamp(floor(xr / .6 + .5), uFeed.w, 22.); vec3 kq = vec3(p.x - (-3.21 + uFeed.z - c * .6), p.y - .88, p.z + 1.9);
        r = U(r, vec2(sdCyl(kq, .24, .04), 3.)); r = U(r, vec2(sdTor(kq - vec3(0., .042, 0.), .15, .013), 10.)); }
    } else r = U(r, vec2(bb - .2, 99.)); }
  // bras : socle, tourelle, segments, moteurs d'articulation, câble, outil
  for (int k = 0; k < 2 + uZero; k++) {
    vec3 S = uAS[k], E = uAE[k], W = uAW[k], ax = uAX[k], ba = vec3(S.x, 0., S.z);
    float bb = sdBox(p - vec3(ba.x, 1.4, ba.z), vec3(2.7, 1.7, 2.7), 0.);
    if (bb > .3) { r = U(r, vec2(bb - .2, 99.)); continue; }
    r = U(r, vec2(sdCyl(p - ba - vec3(0., .12, 0.), .5, .12), 3.));
    r = U(r, vec2(sdCyl(p - ba - vec3(0., .45, 0.), .27, .26), 4.));
    r = U(r, vec2(sdCap(p, S, E, .15), 4.));
    r = U(r, vec2(sdCap(p, E, W, .115), 4.));
    r = U(r, vec2(min(sdCap(p, S - ax * .24, S + ax * .24, .2), sdCap(p, E - ax * .19, E + ax * .19, .16)), 3.));
    r = U(r, vec2(min(sdCap(p, S + ax * .25, S + ax * .27, .14), sdCap(p, E + ax * .2, E + ax * .22, .11)), 11.));
    r = U(r, vec2(sdCap(p, mix(S, E, .15) + vec3(0., .17, 0.), mix(S, E, .85) + vec3(0., .15, 0.), .03), 3.));
    r = U(r, vec2(length(p - W) - .11, 3.));
    if (k == 0) {
      // pince parallèle : flasque, glissière, deux doigts qui se ferment sur le bord de la pièce (uPince.x) et descendent de uPince.y
      r = U(r, vec2(sdCyl(p - W - vec3(0., -.11, 0.), .11, .06), 3.));
      r = U(r, vec2(sdTor(p - W + vec3(0., .11, 0.), .112, .012), 10.));
      float o = uPince.x + .1 * uGrip; vec3 h0 = W + vec3(0., -.2, 0.), h1 = W + vec3(0., -.25 - uPince.y, 0.);
      r = U(r, vec2(sdCap(p, h0 - ax * (uPince.x + .15), h0 + ax * (uPince.x + .15), .045), 3.));
      r = U(r, vec2(min(sdCap(p, h0 + ax * o, h1 + ax * o, .032), sdCap(p, h0 - ax * o, h1 - ax * o, .032)), 4.));
      r = U(r, vec2(min(length(p - h0 - ax * o) - .05, length(p - h0 + ax * o) - .05), 11.));
    } else {
      // torche coudée : bras horizontal, col de cygne ambre, buse cuivre
      r = U(r, vec2(sdCyl(p - W + vec3(0., .06, 0.), .1, .05), 3.));
      r = U(r, vec2(sdCap(p, W - vec3(0., .05, 0.), uKnee, .05), 3.));
      r = U(r, vec2(sdCap(p, uKnee, mix(uKnee, uArc, .8), .045), 4.));
      r = U(r, vec2(sdCap(p, mix(uKnee, uArc, .8), mix(uKnee, uArc, .985), .03), 5.));
      r = U(r, vec2(sdCap(p, W + vec3(0., .05, 0.), E + vec3(0., -.05, 0.), .025), 3.));
    }
  }
  // portique de vissage au-dessus du poste : poteaux, rails, pont, chariot, broche, visseuse
  { vec3 W = uAW[2]; float bb = sdBox(p - vec3(0., 1.6, -.6), vec3(1.15, 1.6, 1.0), 0.);
    if (bb < .3) {
      r = U(r, vec2(sdBox(vec3(abs(p.x) - .9, p.y - 1.55, p.z + 1.45), vec3(.1, 1.55, .1), .02), 2.));
      r = U(r, vec2(sdBox(vec3(p.x, p.y - 3.02, p.z + 1.45), vec3(1.02, .1, .1), .02), 4.));
      r = U(r, vec2(sdBox(vec3(p.x - W.x, p.y - 3.02, p.z + .6), vec3(.09, .07, .9), .02), 3.));
      r = U(r, vec2(sdBox(p - vec3(W.x, 2.92, W.z), vec3(.15, .12, .15), .03), 4.));
      r = U(r, vec2(sdCap(p, vec3(W.x, 2.85, W.z), W, .045), 11.));
      r = U(r, vec2(sdCap(p, W, W - vec3(0., .22, 0.), .085), 4.));
      r = U(r, vec2(sdTor(p - W + vec3(0., .12, 0.), .088, .012), 10.));
      r = U(r, vec2(sdCap(p, W - vec3(0., .22, 0.), W - vec3(0., .42, 0.), .02), 11.));
    } else r = U(r, vec2(bb - .2, 99.)); }
  // pièces tenues ou posées : dessinées à part, pour ne jamais disparaître
  if (uCyl.w > .5) { vec3 cq = p - uCyl.xyz; r = U(r, vec2(sdCyl(cq, .2, .25), 12.)); r = U(r, vec2(sdTor(cq - vec3(0., .12, 0.), .203, .012), 10.)); }
  if (uCap.w > .5) { vec3 kq = p - uCap.xyz; r = U(r, vec2(sdCyl(kq, .24, .04), 3.)); r = U(r, vec2(sdTor(kq - vec3(0., .042, 0.), .15, .013), 10.)); }
  produit(p, uPal.x, uRot, 0., vec3(0.), 0., vec3(0.), uWeld, uBolt, 1., r);
  if (uPrev.w > .5) produit(p, uPrev.x, 0., 1., vec3(uPrev.x, 1.275, 0.), 1., vec3(uPrev.x, 1.565, 0.), 1., vec4(.015), 0., r);
  return r;
}
void materiau(float m, vec3 p, vec3 n, inout vec3 alb, inout vec3 em, inout float gl, inout float met, inout float sp) {
  if (m < 1.5) { matHalle(m, p, n, alb, em, gl, met, sp); return; }
  float us = vn(p * 5.) * .6 + vn(p * 21.) * .4;
  if (m < 2.5) { vec3 f = fract(p * 2.5); float seam = max(max(smoothstep(.96, 1., f.x), smoothstep(.96, 1., f.y)), smoothstep(.96, 1., f.z)) * (1. - abs(n.y)); alb = mix(vec3(.075, .11, .16), vec3(.02, .03, .045), seam) * (.78 + .38 * us); gl = .55; met = .3; sp = 50.; }
  else if (m < 3.5) { alb = vec3(.06, .065, .075) * (.78 + .38 * us); gl = .8; met = .8; sp = 80.; }
  else if (m < 4.5) { vec3 f = fract(p * 3.); float seam = smoothstep(.95, 1., max(f.x, f.z)) * (1. - abs(n.y)); alb = mix(vec3(.62, .34, .05), vec3(.12, .07, .02), seam) * (.85 + .3 * us); gl = .55; sp = 40.;
    float ch = smoothstep(.77, .8, vn(p * 18.) * .65 + vn(p * 55.) * .35); alb = mix(alb, vec3(.2, .2, .22), ch); met = ch; gl = mix(gl, .9, ch); }
  else if (m < 5.5) { alb = vec3(.55, .25, .1); gl = 1.; met = 1.; sp = 60.; }
  else if (m < 6.5) matTapis(p, n, .36, alb, em, gl, met);
  else if (m < 7.5) { alb = vec3(.3, .31, .33) * (.85 + .25 * sin(length(p.xz - vec2(uPal.x, 0.)) * 160.)); gl = .9; met = 1.; sp = 100.; }
  else if (m < 8.5) { alb = vec3(.03, .035, .04); gl = .5; met = .5; sp = 60.; if (abs(n.y) < .5) em += vec3(.15, .6, .9) * .5; }
  else if (m < 9.5) { em = vec3(.2, .8, 1.) * (1. + .3 * sin(p.y * 40. - uT * 6.)); alb = vec3(0.); }
  else if (m < 10.5) { em = vec3(.2, .75, 1.) * 1.3; alb = vec3(0.); }
  else if (m < 11.5) { alb = vec3(.5, .53, .58); gl = 1.; met = 1.; sp = 120.; }
  else if (m < 12.5) { alb = vec3(.16, .18, .21) * (.85 + .2 * sin(p.y * 220.)); gl = 1.; met = 1.; sp = 130.; if (n.y > .7) alb = vec3(.32, .33, .36) * (.85 + .2 * sin(length(p.xz) * 400.)); }
  else if (m < 13.5) { alb = vec3(.16, .14, .13) * (.8 + .4 * vn(p * 60.)); gl = .6; met = .7; sp = 60.; em = corps(gT) * .7; }
  else { alb = vec3(.05, .055, .065) * (.8 + .3 * us); gl = .6; met = .6; sp = 70.; if (n.y > .7) { float rl = fract(p.x * 7.); alb = mix(vec3(.11, .12, .13), vec3(.008), smoothstep(.75, .9, rl)); gl = .9; met = .9; } }
}
// ombres de contact : tapis sous les palettes, rouleaux sous les files d'approvisionnement
void contact(float m, vec3 p, inout vec3 alb, inout vec3 em) {
  if (abs(m - 6.) > .5 && abs(m - 16.) > .5) return; float cs = 1.;
  for (int k = 0; k < 2; k++) { float x = k == 0 ? uPal.x : uPrev.x; if (k == 1 && uPrev.w < .5) continue; vec2 d = abs(vec2(p.x - x, p.z)) - vec2(.55, .45); cs *= mix(.3, 1., smoothstep(-.02, .14, length(max(d, 0.)) + min(max(d.x, d.y), 0.))); }
  if (abs(p.z + 1.1) < .4) { float c = clamp(floor((-3.21 + uFeed.x - p.x) / .55 + .5), uFeed.y, 22.); cs *= mix(.3, 1., smoothstep(.17, .3, length(vec2(p.x + 3.21 - uFeed.x + c * .55, p.z + 1.1)))); }
  if (abs(p.z + 1.9) < .4) { float c = clamp(floor((-3.21 + uFeed.z - p.x) / .6 + .5), uFeed.w, 22.); cs *= mix(.3, 1., smoothstep(.21, .34, length(vec2(p.x + 3.21 - uFeed.z + c * .6, p.z + 1.9)))); }
  alb *= cs; em *= cs;
}
` + GLSL_SC_B;
const NOMS_SC = ['uRes', 'uT', 'uTgt', 'uScale', 'uZero', 'uQ'];
const NOMS_SCF = NOMS_SC.concat(['uPos', 'uSiz', 'uBlade', 'uRam', 'uHeat', 'uCut', 'uLaser']);
const NOMS_SCA = NOMS_SC.concat(['uAS', 'uAE', 'uAW', 'uAX', 'uGrip', 'uSpin', 'uWeld', 'uRot', 'uArcOn', 'uArc', 'uPal', 'uCyl', 'uCap', 'uBolt', 'uPrev', 'uFeed', 'uPince', 'uKnee']);
// prêt à dessiner ? (30 images/s ; écran d'attente pendant la préparation)
function pretGL(V, t) {
  if (!V.vis && FO.cyc == null) return false;
  if (V.pret && FO.cyc == null && t - (V.tder || 0) < 31) return false;
  if (!V.pret) { qImage(V, t, V.box.dataset.etat === 'préparation' ? 'Préparation du rendu 3D…' : ''); return false; }
  if (qNiv(V) === 4) { qImage(V, t, ''); V.tder = t; return false; }
  if (V.imgPose !== undefined) { V.imgPose = undefined; }
  const ecart = t - (V.tder || t);
  V.dt = Math.min(.05, Math.max(0, ecart / 1000)); V.tder = t; return true;
}
// même caméra que le poste de coulée : vue à 35° sans perspective, réglée par un point visé et une échelle
function camGL(V, t, cible, ech) {
  const gl = V.gl, u = V.u, RT = V.rt; V.cam = { cible, ech };
  gl.useProgram(V.pr); gl.bindFramebuffer(gl.FRAMEBUFFER, RT.sc.f); gl.viewport(0, 0, RT.sc.w, RT.sc.h);
  gl.uniform2f(u.uRes, RT.sc.w, RT.sc.h); gl.uniform1f(u.uT, (t / 1000) % 1000); gl.uniform3f(u.uTgt, ...cible); gl.uniform1f(u.uScale, ech / V.ss); gl.uniform1i(u.uZero, 0);
  gl.uniform4f(u.uQ, ...QUAL[Math.min(3, qNiv(V))].q); qDebut(V);
}
function projO(V, p) {
  const { EL, YAW, W, H } = VUE3, { cible, ech } = V.cam, d = [-Math.sin(YAW) * Math.cos(EL), -Math.sin(EL), -Math.cos(YAW) * Math.cos(EL)];
  const rt = [-d[2], 0, d[0]], l = Math.hypot(rt[0], rt[2]); rt[0] /= l; rt[2] /= l;
  const up = [rt[1] * d[2] - rt[2] * d[1], rt[2] * d[0] - rt[0] * d[2], rt[0] * d[1] - rt[1] * d[0]], q = [p[0] - cible[0], p[1] - cible[1], p[2] - cible[2]];
  return [W / 2 + (q[0] * rt[0] + q[1] * rt[1] + q[2] * rt[2]) / ech, H / 2 - (q[0] * up[0] + q[1] * up[1] + q[2] * up[2]) / ech];
}
// étincelles : petites particules balistiques qui rebondissent sur le sol et sur le tapis
function etincelles(V, h, emet, tapis) {
  const P = V.parts || (V.parts = []), dt = V.dt || 0, R = Math.random;
  for (const e of emet) { let n = e.n * dt; while (n > 0 && P.length < 700) { if (n < 1 && R() > n) break; n--; P.push({ p: e.p(), v: e.v(), vie: e.vie * (.6 + .6 * R()), max: e.vie }); } }
  for (let i = P.length - 1; i >= 0; i--) { const s = P[i]; s.vie -= dt; if (s.vie <= 0) { P.splice(i, 1); continue; }
    s.v[1] -= 6.5 * dt; for (let k = 0; k < 3; k++) s.p[k] += s.v[k] * dt;
    const sol = Math.abs(s.p[2]) < tapis[1] ? tapis[0] : 0; if (s.p[1] < sol && s.v[1] < 0) { s.p[1] = sol; s.v[1] *= -.3; s.v[0] *= .55; s.v[2] *= .55; } }
  h.save(); h.globalCompositeOperation = 'lighter'; h.lineCap = 'round';
  for (const s of P) { const a = projO(V, s.p), b = projO(V, [s.p[0] - s.v[0] * .03, s.p[1] - s.v[1] * .03, s.p[2] - s.v[2] * .03]), k = s.vie / s.max;
    h.strokeStyle = 'rgba(255,' + (150 + 100 * k | 0) + ',' + (60 + 140 * k * k | 0) + ',' + Math.min(1, k * 1.6) + ')'; h.lineWidth = .8 + 1.2 * k; h.beginPath(); h.moveTo(a[0], a[1]); h.lineTo(b[0], b[1]); h.stroke(); }
  h.restore();
}
// vapeur : volutes douces qui montent et s'étalent (comme au poste de coulée)
function vapeur(V, h, t, q, n, a, large) {
  const [x, y] = projO(V, q);
  for (let k = 0; k < n; k++) { const w = (t / 1900 + k / n) % 1, cx = x + Math.sin(k * 3.1) * large + Math.sin(w * 6 + k) * 6, cy = y - w * 70, r = 6 + w * 18, g = h.createRadialGradient(cx, cy, 0, cx, cy, r);
    g.addColorStop(0, 'rgba(210,225,240,' + (a * (1 - w)) + ')'); g.addColorStop(1, 'rgba(210,225,240,0)'); h.fillStyle = g; h.fillRect(cx - r, cy - r, 2 * r, 2 * r); }
}
const scCl = u => Math.max(0, Math.min(1, u)), scDoux = u => (u = scCl(u)) * u * (3 - 2 * u), scMix = (a, b, u) => a.map((x, i) => x + (b[i] - x) * u);
function dessineScF(t) {
  const V = vueGL('sf', GLSL_SCF, NOMS_SCF); if (!pretGL(V, t)) return;
  const cyc = FO.cyc != null ? FO.cyc : (t / 10000) % 1, ph = (a, b) => scCl((cyc - a) / (b - a));
  const chauffe = x => scDoux((x + 5.6) / 2.2);
  const pos = new Float32Array(20), siz = new Float32Array(20), boite = (k, x, hx, hy, hz, temp) => { pos.set([x, .9 + hy, 0, temp], k * 4); siz.set([hx, hy, hz, 1], k * 4); };
  let lame = 2.35, coupe = 0, ram = 2.45, xl = -10;
  if (cyc < .28) { xl = -10 + 10 * (1 - (1 - ph(0, .28)) ** 2); boite(0, xl, .95, .21, .21, chauffe(xl)); }
  else if (cyc < .31) boite(0, 0, .95, .21, .21, 1);
  else if (cyc < .5) { boite(0, -.485, .475, .21, .21, 1); boite(1, .485, .475, .21, .21, 1); }
  else if (cyc < .73) { const u = scDoux(ph(.5, .68)); boite(0, -.485 + 4.335 * u, .475, .21, .21, .97); boite(1, .485 + 4.665 * u, .475, .21, .21, .97); }
  else if (cyc < .84) { const s = ph(.73, .77), hy = .21 + (.07 - .21) * s, hx = .475 + .1 * s, hz = .02095 / (hx * hy); boite(0, 3.85, hx, hy, hz, .95); boite(1, 5.15, hx, hy, hz, .95); }
  else { const u = scDoux(ph(.84, 1)); boite(0, 3.85 + 7 * u, .575, .07, .52, .9 - .25 * u); boite(1, 5.15 + 7 * u, .575, .07, .52, .9 - .25 * u); }
  if (cyc < .4) { const x = 10.85 + cyc * 22; if (x < 22) { boite(2, x, .575, .07, .52, .6 - cyc); boite(3, x + 1.3, .575, .07, .52, .6 - cyc); } }
  if (cyc >= .28 && cyc < .31) lame = 2.35 - .49 * scDoux(ph(.28, .31)); else if (cyc < .44 && cyc >= .31) { lame = 1.86 - .46 * ph(.31, .44); coupe = 1; } else if (cyc >= .44 && cyc < .5) lame = 1.4 + .95 * scDoux(ph(.44, .5));
  if (cyc >= .68 && cyc < .73) ram = 2.45 - 1.13 * scDoux(ph(.68, .73)); else if (cyc >= .73 && cyc < .77) ram = .9 + 2 * (.21 + (.07 - .21) * ph(.73, .77)); else if (cyc >= .77 && cyc < .84) ram = 1.04 + 1.41 * scDoux(ph(.77, .84));
  const dans = xl > -5.7 && xl < -3.3 && cyc < .28 ? 1 : 0, laser = cyc >= .2 && cyc < .31 ? 1 : 0;
  camGL(V, t, [.55, 1.62, -.05], .0118);
  const gl = V.gl, u = V.u;
  gl.uniform4fv(u.uPos, pos); gl.uniform4fv(u.uSiz, siz); gl.uniform1f(u.uBlade, lame); gl.uniform1f(u.uRam, ram); gl.uniform1f(u.uHeat, .55 + .45 * dans); gl.uniform1f(u.uCut, coupe); gl.uniform1f(u.uLaser, laser);
  gl.drawArrays(gl.TRIANGLES, 0, 3); posteGL(V, t);
  const h = V.hud.getContext('2d'); h.setTransform(2, 0, 0, 2, 0, 0); h.clearRect(0, 0, VUE3.W, VUE3.H);
  const R = Math.random, frappe = cyc >= .73 && cyc < .755;
  etincelles(V, h, [
    { n: coupe ? 260 : 0, vie: .7, p: () => [0, Math.max(.95, lame - .55), (R() - .5) * .4], v: () => [-(2 + 4.5 * R()), (R() - .25) * 3.5, (R() - .5) * 2.4] },
    { n: frappe ? 1600 : 0, vie: .5, p: () => [(R() < .5 ? 3.85 : 5.15) + (R() - .5) * 1.1, 1.0, (R() - .5) * 1.0], v: () => { const a = R() * 6.283, s = 1.5 + 2.5 * R(); return [Math.cos(a) * s, .6 + 1.8 * R(), Math.sin(a) * s]; } }], [.9, .34]);
  if (cyc >= .74 && cyc < .98) { h.save(); h.globalAlpha = 1 - ph(.74, .98); vapeur(V, h, t, [4.5, 1.05, .5], 8, .2, 40); h.restore(); }
}
function dessineScA(t) {
  const V = vueGL('sa', GLSL_SCA, NOMS_SCA); if (!pretGL(V, t)) return;
  const cyc = FO.cyc != null ? FO.cyc : (t / 13000) % 1, ph = (a, b) => scCl((cyc - a) / (b - a)), up = (q, d) => [q[0], q[1] + d, q[2]];
  const px = cyc < .12 ? -7 + 7 * scDoux(ph(0, .12)) : cyc < .86 ? 0 : 7 * scDoux(ph(.86, 1));
  const BASES = [[-1.5, 0, -1.25], [1.5, 0, -1.25]], REPOS = [[-1.4, 2.1, -.55], [1.4, 2.1, -.55], [0, 2.6, -.45]];
  const ik = (b, W) => { const L1 = 1.35, L2 = 1.25, S = [b[0], .85, b[2]], dx = W[0] - S[0], dz = W[2] - S[2], hz = Math.max(.01, Math.hypot(dx, dz)), dy = W[1] - S[1], d = Math.min(L1 + L2 - .02, Math.hypot(hz, dy)), a = Math.acos(Math.max(-1, Math.min(1, (L1 * L1 + d * d - L2 * L2) / (2 * L1 * d)))), sh = Math.atan2(dy, hz) + a;
    return { S, E: [S[0] + dx / hz * L1 * Math.cos(sh), S[1] + L1 * Math.sin(sh), S[2] + dz / hz * L1 * Math.cos(sh)], Ax: [-dz / hz, 0, dx / hz] }; };
  // la pince : prendre à la source, poser à la cible
  const transfert = (u, rest, srcTop, dstTop, hh) => {
    if (u <= 0) return { W: rest, g: 1, etat: 0 }; if (u >= 1) return { W: rest, g: 1, etat: 2 };
    let W, g = 0;
    if (u < .25) { W = scMix(rest, up(srcTop, .6), scDoux(u / .25)); g = 1; }
    else if (u < .38) { W = scMix(up(srcTop, .6), up(srcTop, .25), scDoux((u - .25) / .13)); g = 1; }
    else if (u < .45) { W = up(srcTop, .25); g = 1 - scDoux((u - .38) / .07); }
    else if (u < .62) W = scMix(up(srcTop, .25), up(srcTop, .6), scDoux((u - .45) / .17));
    else if (u < .8) W = scMix(up(srcTop, .6), up(dstTop, .6), scDoux((u - .62) / .18));
    else if (u < .9) W = scMix(up(dstTop, .6), up(dstTop, .25), scDoux((u - .8) / .1));
    else if (u < .95) { W = up(dstTop, .25); g = scDoux((u - .9) / .05); }
    else { W = scMix(up(dstTop, .25), rest, scDoux((u - .95) / .05)); g = 1; }
    return { W, g, etat: u < .45 ? 0 : u < .92 ? 1 : 2, obj: [W[0], W[1] - .25 - hh, W[2]] };
  };
  const CYL_F = [-3.21, 1.09, -1.1], CAP_F = [-3.21, .88, -1.9];
  const tc = transfert(ph(.12, .34), REPOS[0], up(CYL_F, .25), [px, 1.525, 0], .25), tk = transfert(ph(.52, .7), REPOS[0], up(CAP_F, .04), [px, 1.605, 0], .04);
  const WA = cyc < .43 ? tc.W : tk.W, grip = cyc < .43 ? tc.g : tk.g;
  const cyl = tc.etat === 0 ? [0, 0, 0, 0] : tc.etat === 1 ? [...tc.obj, 1] : [px, 1.275, 0, 1], cap = tk.etat === 0 ? [0, 0, 0, 0] : tk.etat === 1 ? [...tk.obj, 1] : [px, 1.565, 0, 1];
  // la torche : le plateau tourne sous elle
  // la torche : coudée, sur le dernier axe du bras ; le poignet se place au-dessus du poste et seul l'outil tourne
  const weld = cyc < .38 ? 0 : cyc < .5 ? ph(.38, .5) : 1, WS = [px, 1.95, 0];
  let WB = REPOS[1], phi = 0, arc = 0;
  if (cyc >= .34 && cyc < .38) WB = scMix(REPOS[1], WS, scDoux(ph(.34, .38)));
  else if (cyc >= .38 && cyc < .5) { WB = WS; phi = 6.2831853 * weld; arc = 1; }
  else if (cyc >= .5 && cyc < .53) WB = scMix(WS, REPOS[1], scDoux(ph(.5, .53)));
  const cph = Math.cos(phi), sph = Math.sin(phi), knee = [WB[0] + .38 * cph, WB[1] - .05, WB[2] + .38 * sph], tip = [WB[0] + .27 * cph, WB[1] - .89, WB[2] + .27 * sph];
  const rotP = 0;
  // la visseuse : quatre vis, l'une après l'autre
  const bolts = [.1, .1, .1, .1]; let WC = REPOS[2], spin = 0;
  if (cyc >= .86) bolts.fill(.015);
  else for (let i = 0; i < 4; i++) { const a = .7 + .04 * i, u = ph(a, a + .04); if (u >= 1) { bolts[i] = .015; continue; } if (u <= 0) continue;
    const sx = i & 1 ? 1 : -1, sz = i & 2 ? 1 : -1, top = [px + sx * .32, 1.025 + .1, sz * .22], prev = i ? [px + (i - 1 & 1 ? 1 : -1) * .32, 1.025 + .015 + .62, (i - 1 & 2 ? 1 : -1) * .22] : REPOS[2];
    if (u < .3) WC = scMix(prev, up(top, .62), scDoux(u / .3)); else if (u < .45) WC = scMix(up(top, .62), up(top, .42), scDoux((u - .3) / .15));
    else if (u < .85) { bolts[i] = .1 - .085 * (u - .45) / .4; WC = [top[0], 1.025 + bolts[i] + .42, top[2]]; spin = 1; } else { bolts[i] = .015; WC = scMix([top[0], 1.025 + .015 + .42, top[2]], [top[0], 1.025 + .015 + .62, top[2]], scDoux((u - .85) / .15)); }
  }
  if (cyc >= .86 && cyc < .9) WC = scMix([px + .32, 1.66, .22], REPOS[2], scDoux(ph(.86, .9)));
  const bras = [ik(BASES[0], WA), ik(BASES[1], WB)];
  camGL(V, t, [-.5, 1.5, -.9], .0099);
  const gl = V.gl, u = V.u, f3 = k => new Float32Array(bras.flatMap(b => b[k]));
  gl.uniform3fv(u.uAS, f3('S')); gl.uniform3fv(u.uAE, f3('E')); gl.uniform3fv(u.uAW, new Float32Array([...WA, ...WB, ...WC])); gl.uniform3fv(u.uAX, f3('Ax'));
  gl.uniform1f(u.uGrip, grip); const kc = cyc < .4 ? 0 : cyc < .5 ? scDoux((cyc - .4) / .1) : cyc < .75 ? 1 : cyc < .95 ? 1 - scDoux((cyc - .75) / .2) : 0; gl.uniform2f(u.uPince, .232 + .04 * kc, .3 - .25 * kc); gl.uniform1f(u.uSpin, spin); gl.uniform1f(u.uWeld, weld); gl.uniform1f(u.uRot, rotP); gl.uniform1f(u.uArcOn, arc); gl.uniform3f(u.uArc, ...tip); gl.uniform3f(u.uKnee, ...knee);
  gl.uniform4f(u.uPal, px, 0, 0, 0); gl.uniform4f(u.uCyl, ...cyl); gl.uniform4f(u.uCap, ...cap); gl.uniform4f(u.uBolt, ...bolts);
  gl.uniform4f(u.uPrev, 7 + 25 * cyc, 0, 0, cyc < .12 ? 1 : 0); const avance = (pris, a, b, pas) => pris ? [scDoux(ph(a, b)) * pas, 1] : [0, 0], fC = avance(tc.etat > 0, .36, .48, .55), fK = avance(tk.etat > 0, .74, .86, .6);
  gl.uniform4f(u.uFeed, fC[0], fC[1], fK[0], fK[1]);
  gl.drawArrays(gl.TRIANGLES, 0, 3); posteGL(V, t);
  const h = V.hud.getContext('2d'); h.setTransform(2, 0, 0, 2, 0, 0); h.clearRect(0, 0, VUE3.W, VUE3.H);
  const R = Math.random;
  etincelles(V, h, [{ n: arc ? 220 : 0, vie: .6, p: () => tip.slice(), v: () => { const a = R() * 6.283, s = .8 + 2.6 * R(); return [Math.cos(a) * s + (tip[0] - px) * 3, .5 + 2.2 * R(), Math.sin(a) * s + tip[2] * 3]; } }], [.87, .5]);
  if (arc) { const [x, y] = projO(V, tip), g = h.createRadialGradient(x, y, 0, x, y, 46), f = .6 + .4 * Math.sin(t / 17) * Math.sin(t / 41);
    h.save(); h.globalCompositeOperation = 'lighter'; g.addColorStop(0, 'rgba(220,235,255,' + .85 * f + ')'); g.addColorStop(.2, 'rgba(120,170,255,' + .3 * f + ')'); g.addColorStop(1, 'rgba(80,120,255,0)'); h.fillStyle = g; h.fillRect(x - 46, y - 46, 92, 92); h.restore(); }
  if (cyc >= .5 && cyc < .7) { h.save(); h.globalAlpha = .8 * (1 - ph(.5, .7)); vapeur(V, h, t, [px, 1.1, 0], 4, .14, 14); h.restore(); }
}

// ── Constructeur (v45) : cellule robotisée de montage d'une tourelle de combat, sous un portique gothique à néons, à cadence
// infernale : chaque bras tient déjà la pièce suivante quand le socle arrive. Le chariot autonome amène le socle et, sur son
// berceau, la tête ; premier arrêt : le bras arrière gauche insère le noyau, le portique soulève la tête ; le chariot avance d'un
// cran, le portique pose la tête sur le socle ; le bras arrière droit glisse le double canon dans le mantelet, le bras avant droit
// pose le module de visée, le bras arrière central serre les quatre boulons ; calibrage, verrouillage au laser, rafale de six
// coups dans le tunnel de tir (douilles dans le bac du chariot) ; voyant vert, lumière dorée, le chariot repart. Pendant les
// essais, chaque bras retourne chercher sa pièce suivante. Cycle de 11 s, la dernière image égale la première.
const GLSL_SCC = GLSL_SC_A + String.raw`
uniform vec3 uAS[4], uAE[4], uAW[4], uAX[4], uHoist, uMnt; uniform vec4 uCore, uCoreH, uHead, uHead2, uBar, uFeedC, uFire, uOpt, uBolt; uniform vec2 uFeedO;
uniform vec2 uScan; uniform float uX, uX2, uPitch, uBarSt, uLaser, uOK, uSway, uBless, uBeacon, uImpact, uSpin;
uniform vec4 uCasP[6]; uniform vec3 uCasA[6];
const vec3 KEYD = normalize(vec3(-.45, .85, .5));
const float DENS = .022;
const vec3 NEON = vec3(.55, .78, 1.);
float zone(vec2 q) { return min(rq(q, vec2(-3.2, -2.05), vec2(.5, .9)), rq(q, vec2(3.2, -2.05), vec2(.5, .9))); }
` + halleSC('-2.9', '0.') + String.raw`
const int NSP = 3, NPL = 4;
vec3 spotP(int k) { return vec3(k == 0 ? -2.7 : k == 1 ? 0. : 2.7, 5.4, .15); }
vec3 bouche() { float c = cos(uHead.w), s = sin(uHead.w), lx = .55 + 2.05 * cos(uPitch); return uHead.xyz + vec3(c * lx, 2.05 * sin(uPitch), s * lx); }
vec4 ptL(int k) { return k == 0 ? vec4(uCore.xyz + vec3(0., .12, 0.), uCore.w > 1.5 ? 1.4 : 0.) : k == 1 ? vec4(bouche(), 2.2 * uLaser + 9. * max(uFire.x, uFire.y)) : k == 2 ? vec4(uHead.x, 3.1, .5, 3.2 * uBless) : vec4(0., 2.9, .9, 1.4); }
vec3 ptC(int k) { return k == 0 ? vec3(.2, .8, 1.) : k == 1 ? mix(vec3(1., .15, .1), vec3(1., .72, .38), step(.01, uFire.x + uFire.y)) : k == 2 ? vec3(1., .76, .38) : vec3(.82, .9, 1.); }
// double canon : culasse, deux tubes (reculent chacun de rc), manchons de refroidissement, freins de bouche
float canons(vec3 q, vec2 f, vec2 rc) {
  vec3 l = vec3(dot(q.xz, f), q.y, f.x * q.z - f.y * q.x), lb = vec3(l.x + (l.z > 0. ? rc.y : rc.x), l.y, abs(l.z) - .11);
  float d = sdBox(l - vec3(.025, 0., 0.), vec3(.125, .09, .2), .02);
  d = min(d, sdCap(lb, vec3(.1, 0., 0.), vec3(1.15, 0., 0.), .048));
  d = min(d, sdCap(lb, vec3(.25, 0., 0.), vec3(.6, 0., 0.), .066));
  d = min(d, sdCap(lb, vec3(1.07, 0., 0.), vec3(1.22, 0., 0.), .068));
  return d;
}
// module de visée : boîtier, objectif vers l'avant, réglette lumineuse
vec2 module(vec3 q) { vec2 r = vec2(sdBox(q, vec3(.1, .05, .07), .015), 3.);
  r = U(r, vec2(sdCyl(vec3(q.y, q.x - .1, q.z), .036, .028), 39.));
  return U(r, vec2(sdBox(q - vec3(-.03, .051, 0.), vec3(.05, .004, .045), .0), 10.)); }
vec2 map(vec3 p) {
  vec2 r = halle(p); gT = 0.;
  // portique : deux piliers lisses à néon, poutre qui porte le rail du portique de levage et le scanner
  { float bb = sdBox(p - vec3(0., 1.8, -1.4), vec3(4.3, 1.9, .4), 0.);
    if (bb < .3) {
      vec3 q = vec3(abs(p.x) - 3.9, p.y, p.z + 1.4);
      r = U(r, vec2(sdBox(q - vec3(0., .15, 0.), vec3(.28, .15, .28), .03), 3.));
      r = U(r, vec2(sdBox(q - vec3(0., 1.6, 0.), vec3(.17, 1.45, .17), .02), 37.));
      r = U(r, vec2(sdBox(vec3(q.x, q.y - 1.6, q.z - .175), vec3(.016, 1.15, .01), .006), 38.));
      r = U(r, vec2(sdBox(p - vec3(0., 3.27, -1.4), vec3(4.15, .2, .2), .02), 37.));
    } else r = U(r, vec2(bb - .2, 99.)); }
  // scanner d'inspection pendu à la poutre
  r = U(r, vec2(sdBox(p - vec3(0., 3.0, -1.2), vec3(.13, .07, .1), .02), 4.)); r = U(r, vec2(sdCyl(p - vec3(0., 2.93, -1.15), .045, .02), 39.));
  // tunnel de tir suspendu, dans l'axe du tir : caisson blindé, collerette rayée, tirants, gyrophare
  { float bb = sdBox(p - vec3(6.4, 4., 0.), vec3(2.2, 3., .7), 0.);
    if (bb < .3) {
      vec3 tq = p - vec3(4.6, 2.076, 0.); tq.xy = rot(-.22) * tq.xy;
      r = U(r, vec2(max(sdBox(tq - vec3(1.8, 0., 0.), vec3(1.8, .31, .46), .04), -sdBox(tq - vec3(1.7, 0., 0.), vec3(2., .21, .3), .02)), 33.));
      r = U(r, vec2(max(sdBox(tq - vec3(.04, 0., 0.), vec3(.05, .36, .51), .02), -sdBox(tq, vec3(.2, .21, .3), .0)), 22.));
      r = U(r, vec2(sdBox(vec3(tq.x - 1.8, tq.y, abs(tq.z) - .47), vec3(1.7, .04, .015), .01), 3.));
      vec3 tz = vec3(p.x, p.y, abs(p.z) - .36);
      r = U(r, vec2(min(sdCap(tz, vec3(5.3, 2.5, 0.), vec3(5.3, 7., 0.), .03), sdCap(tz, vec3(7.1, 2.9, 0.), vec3(7.1, 7., 0.), .03)), 3.));
      r = U(r, vec2(sdCyl(p - vec3(4.6, 2.47, 0.), .055, .055), 35.));
    } else r = U(r, vec2(bb - .2, 99.)); }
  // chariots autonomes : bride, bac à douilles, socle blindé octogonal et sa couronne, berceau de la tête (à l'avant)
  for (int i = 0; i < 2 + uZero; i++) { vec3 q = p - vec3(i == 0 ? uX : uX2, 0., 0.); float bb = sdBox(q - vec3(.1, .5, 0.), vec3(2.3, .55, 1.), 0.);
    if (bb < .3) {
      r = U(r, vec2(sdBox(q - vec3(0., .18, 0.), vec3(2., .16, .9), .05), 18.));
      r = U(r, vec2(sdCyl(q - vec3(0., .4, 0.), .72, .05), 3.));
      r = U(r, vec2(min(sdBox(vec3(abs(q.x) - .86, q.y - .42, abs(q.z) - .5), vec3(.1, .07, .1), .02), sdBox(vec3(abs(q.x - 1.4) - .24, q.y - .475, abs(q.z) - .34), vec3(.07, .025, .07), .01)), 4.));
      r = U(r, vec2(sdBox(q - vec3(1.4, .4, 0.), vec3(.36, .06, .56), .02), 3.));
      r = U(r, vec2(sdBox(vec3(q.x - 1.4, q.y - .55, abs(q.z) - .58), vec3(.3, .05, .02), .008), 3.));
      r = U(r, vec2(max(sdBox(q - vec3(.9, .375, .79), vec3(.6, .035, .1), .01), -sdBox(q - vec3(.9, .4, .79), vec3(.575, .05, .075), .0)), 3.));
      { float an = atan(q.z, q.x), a8 = mod(an + .3927, .7854) - .3927, b = max(length(q.xz) * cos(a8) - .62, abs(q.y - .62) - .27);
        b = max(b, -sdCyl(q - vec3(0., .95, 0.), .3, .18)); r = U(r, vec2(b, 19.)); }
      r = U(r, vec2(sdTor(q - vec3(0., .89, 0.), .5, .03), 11.));
      r = U(r, vec2(sdTor(q - vec3(0., .5, 0.), .64, .018), 10.));
    } else r = U(r, vec2(bb - .2, 99.)); }
  // douilles éjectées
  { float bb = sdBox(p - vec3(uX + .7, .8, .65), vec3(1., .55, .35), 0.);
    if (bb < .3) { for (int k = 0; k < 6 + uZero; k++) { vec4 c = uCasP[k]; if (c.w < .5) continue; vec3 a = uCasA[k]; r = U(r, vec2(sdCap(p - c.xyz, -a * .045, a * .045, .02), 28.)); } }
    else r = U(r, vec2(bb - .2, 99.)); }
  // noyaux électroniques : celui du socle, celui que tient le bras
  for (int i = 0; i < 2 + uZero; i++) { vec4 C = i == 0 ? uCore : uCoreH; if (C.w > .5) { vec3 c = p - C.xyz; float d = sdCyl(c, .24, .06); if (d < r.x) { r = vec2(d, 20.); gT = C.w; } r = U(r, vec2(sdTor(c - vec3(0., .06, 0.), .16, .015), 10.)); } }
  // module de visée tenu par le bras avant droit
  if (uOpt.w > .5) r = U(r, module(p - uOpt.xyz));
  // têtes blindées (celle de la cellule, celle du chariot qui attend) : caisse chanfreinée, jupe, mantelet, boulons du dessus,
  // module de visée posé, voyant, antenne, sceau de cire et rubans de prière, double canon monté
  for (int i = 0; i < 2 + uZero; i++) { vec4 H = i == 0 ? uHead : uHead2; vec3 hq = p - H.xyz; float bb = length(hq) - (i == 0 ? 2.4 : .9);
    if (bb < .3) {
      hq.xz = rot(-H.w) * hq.xz;
      float d = sdBox(hq, vec3(.55, .26, .46), .06);
      d = max(d, dot(hq - vec3(.3, .18, 0.), normalize(vec3(1., 1.3, 0.))));
      d = max(d, dot(hq - vec3(-.38, .16, 0.), normalize(vec3(-1., 1.6, 0.))));
      d = max(d, dot(vec3(hq.x, hq.y, abs(hq.z)) - vec3(0., .2, .4), normalize(vec3(0., 1., 1.2))));
      r = U(r, vec2(d, 21.));
      r = U(r, vec2(min(sdBox(vec3(hq.x + .05, hq.y + .02, hq.z + .5), vec3(.42, .18, .035), .015), sdCyl(vec3(hq.x - .55, hq.z, hq.y), .19, .3)), 19.));
      vec4 bo = i == 0 ? uBolt : vec4(0.);
      for (int j = 0; j < 4; j++) { vec2 b = vec2(j == 0 || j == 2 ? .13 : -.17, j < 2 ? .27 : -.27); float pr = .03 * (1. - bo[j]) + .006;
        r = U(r, vec2(sdCyl(vec3(hq.x - b.x, hq.y - .26 - pr * .5, hq.z - b.y), .024, pr * .5), 28.)); }
      if (i == 0 && uMnt.y > .5) r = U(r, module(hq - vec3(.05, .31, .15)));
      r = U(r, vec2(sdBox(hq - vec3(.1, .02, .465), vec3(.07, .03, .01), .005), 3.));
      r = U(r, vec2(sdCap(hq, vec3(-.42, .2, -.3), vec3(-.42, .5, -.3), .012), 11.));
      r = U(r, vec2(sdBox(hq - vec3(-.5, .12, .38), vec3(.03, .03, .03), .005), 26.));
      r = U(r, vec2(sdCyl(vec3(hq.x - .36, hq.z - .47, hq.y), .05, .014) - .004, 31.));
      float sw = i == 0 ? uSway : 0.;
      for (int k = 0; k < 2; k++) { float fk = float(k); vec3 rp = hq - vec3(.34 + .045 * fk, -.03, .49 + .004 * fk); rp.xy = rot(-sw * (1. + .25 * fk)) * rp.xy;
        r = U(r, vec2(sdBox(rp - vec3(0., -.11, 0.), vec3(.017, .11, .003), .001), 32.)); }
      if (i == 0 && uMnt.x > .5) { vec3 bq = hq - vec3(.55, 0., 0.); bq.xy = rot(-uPitch) * bq.xy; r = U(r, vec2(canons(bq - vec3(.23, 0., 0.), vec2(1., 0.), uFire.zw), 25.)); }
    } else r = U(r, vec2(bb - .2, 99.)); }
  // laser de visée et flammes de bouche (hors de la boîte de la tête)
  if (uLaser > .5 || uFire.x + uFire.y > .01) { vec3 bq = p - uHead.xyz; bq.xz = rot(-uHead.w) * bq.xz; bq -= vec3(.55, 0., 0.); bq.xy = rot(-uPitch) * bq.xy;
    if (uLaser > .5) r = U(r, vec2(sdCap(bq, vec3(1.5, 0., 0.), vec3(7.4, 0., 0.), .007), 24.));
    for (int b = 0; b < 2; b++) { float f = b == 0 ? uFire.x : uFire.y; if (f < .01) continue; vec3 m = bq - vec3(1.47 - (b == 0 ? uFire.z : uFire.w), 0., b == 0 ? -.11 : .11);
      float d = min(sdCap(m, vec3(0.), vec3(.55 * f, 0., 0.), .07 * f + .01), sdCyl(vec3(m.y, m.x - .06, m.z), .17 * f, .006));
      r = U(r, vec2(d, 27.)); } }
  // double canon tenu par le bras
  if (uBarSt > .5) { vec3 q = p - uBar.xyz; float bb = length(q) - 1.4; r = U(r, bb > .3 ? vec2(bb - .2, 99.) : vec2(canons(q, vec2(cos(uBar.w), sin(uBar.w)), vec2(0.)), 25.)); }
  // portique de levage : rail porté par la poutre gothique, chariot, mât télescopique rigide à quatre étages, plateau à ventouses ;
  // il travaille au-dessus de l'axe du chariot et se gare à l'arrière, jamais devant la tourelle
  { float bb = sdBox(p - vec3(0., 2.2, -.5), vec3(.4, 1.75, 1.), 0.);
    if (bb < .3) { vec3 h = uHoist; float yb = h.y + .06, c4 = yb + .35;
      r = U(r, vec2(sdBox(p - vec3(0., 3.62, -.52), vec3(.11, .12, .85), .02), 37.));
      r = U(r, vec2(sdBox(p - vec3(0., 3.43, h.x), vec3(.22, .08, .2), .03), 4.));
      r = U(r, vec2(min(sdBox(p - vec3(0., 3., h.x), vec3(.12, .35, .12), .02), sdBox(p - vec3(0., mix(3., c4, .667), h.x), vec3(.08, .35, .08), .01)), 3.));
      r = U(r, vec2(min(sdBox(p - vec3(0., mix(3., c4, .333), h.x), vec3(.1, .35, .1), .015), sdBox(p - vec3(0., c4, h.x), vec3(.06, .35, .06), .01)), 11.));
      r = U(r, vec2(sdBox(p - vec3(0., 3., h.x + .123), vec3(.012, .28, .004), .0), 38.));
      r = U(r, vec2(sdBox(p - vec3(0., yb + .02, h.x), vec3(.16, .03, .22), .015), 4.));
      r = U(r, vec2(sdCyl(vec3(p.x + .02, p.y - yb + .03, abs(p.z - h.x) - .12), .055, .03), 3.));
      r = U(r, vec2(sdBox(p - vec3(0., yb + .02, h.x + .225), vec3(.12, .008, .004), .0), 38.));
    } else r = U(r, vec2(bb - .2, 99.)); }
  // approvisionnement : noyaux à gauche (pas .6), doubles canons à droite (pas 1.45), sortis du mur
  for (int s = 0; s < 2; s++) { float x = s == 0 ? -3.2 : 3.2; vec2 fd = s == 0 ? uFeedC.xy : uFeedC.zw; float bb = sdBox(p - vec3(x, .7, -2.), vec3(.5, .7, 1.1), 0.);
    if (bb > .3) { r = U(r, vec2(bb - .2, 99.)); continue; }
    r = U(r, vec2(sdBox(p - vec3(x, .76, -2.), vec3(.3, .08, .95), .02), 16.));
    r = U(r, vec2(sdBox(vec3(abs(p.x - x) - .32, p.y - .87, p.z + 2.), vec3(.02, .03, .95), .008), 3.));
    r = U(r, vec2(sdBox(vec3(abs(p.x - x) - .24, p.y - .34, p.z + 1.3), vec3(.04, .34, .04), .01), 3.));
    r = U(r, vec2(sdBox(p - vec3(x, .95, -1.02), vec3(.3, .06, .02), .01), 4.));
    r = U(r, vec2(max(sdBox(p - vec3(x, .95, -2.88), vec3(.45, .32, .04), .02), -sdBox(p - vec3(x, .92, -2.88), vec3(.37, .22, .1), .0)), 4.));
    if (s == 0) { float c = clamp(floor((-1.2 + fd.x - p.z) / .6 + .5), fd.y, 6.); vec3 cq = vec3(p.x - x, p.y - .9, p.z + 1.2 - fd.x + c * .6); float d = sdCyl(cq, .24, .06); if (d < r.x) { r = vec2(d, 20.); gT = 1.; } r = U(r, vec2(sdTor(cq - vec3(0., .06, 0.), .16, .015), 10.)); }
    else { float c = clamp(floor((-1.2 + fd.x - p.z) / 1.45 + .5), fd.y, 4.); r = U(r, vec2(canons(vec3(p.x - x, p.y - .93, p.z + 1.2 - fd.x + c * 1.45), vec2(0., -1.), vec2(0.)), 25.)); } }
  // convoyeur des modules de visée : arrive de la droite, hors du cadre
  { float bb = sdBox(p - vec3(5.45, .6, 2.4), vec3(2.4, .6, .4), 0.);
    if (bb < .3) {
      r = U(r, vec2(sdBox(p - vec3(5.45, .8, 2.4), vec3(2.2, .08, .25), .02), 16.));
      r = U(r, vec2(sdBox(vec3(p.x - 5.45, p.y - .91, abs(p.z - 2.4) - .27), vec3(2.2, .03, .02), .008), 3.));
      r = U(r, vec2(sdBox(vec3(mod(p.x - 3.6, 1.5) - .75, p.y - .36, abs(p.z - 2.4) - .2), vec3(.04, .36, .04), .01), 3.));
      r = U(r, vec2(sdBox(p - vec3(3.27, .95, 2.4), vec3(.02, .06, .3), .01), 4.));
      float c = clamp(floor((p.x - 3.45 + uFeedO.x) / .6 + .5), uFeedO.y, 8.);
      r = U(r, module(vec3(p.x - 3.45 + uFeedO.x - c * .6, p.y - .93, p.z - 2.4)));
    } else r = U(r, vec2(bb - .2, 99.)); }
  // bras : socle à anneau néon, tourelle, segments, moteurs, néon, sceau de cire et ruban ; outil : ventouse ou visseuse (arrière central)
  for (int k = 0; k < 4 + uZero; k++) {
    vec3 S = uAS[k], E = uAE[k], W = uAW[k], ax = uAX[k], ba = vec3(S.x, 0., S.z);
    float bb = sdBox(p - vec3(ba.x, 1.4, ba.z), vec3(2.8, 1.7, 2.8), 0.);
    if (bb > .3) r = U(r, vec2(bb - .2, 99.)); else {
      vec3 A = E + ax * .26, w = p - W;
      float d3 = min(min(sdCyl(p - ba - vec3(0., .12, 0.), .5, .12), min(sdCap(p, S - ax * .24, S + ax * .24, .2), sdCap(p, E - ax * .19, E + ax * .19, .16))), length(w) - .11);
      float d4 = min(min(sdCyl(p - ba - vec3(0., .45, 0.), .27, .26), sdCap(p, S, E, .15)), sdCap(p, E, W, .115));
      float d11 = min(sdCap(p, S + ax * .25, S + ax * .27, .14), sdCap(p, E + ax * .2, E + ax * .22, .11));
      float d38 = sdCap(p, mix(S, E, .18) + vec3(0., .15, 0.), mix(S, E, .82) + vec3(0., .15, 0.), .014);
      float d10 = 1e5, d40 = 1e5;
      if (k == 2) { d4 = min(d4, sdCap(w, vec3(0.), vec3(0., -.2, 0.), .055)); d38 = min(d38, sdTor(w + vec3(0., .1, 0.), .058, .01)); d40 = sdCyl(w + vec3(0., .25, 0.), .03, .05); }
      else { d3 = min(min(d3, sdCyl(w + vec3(0., .08, 0.), .07, .06)), sdCyl(vec3(abs(w.x) - .1, w.y + .16, abs(w.z) - .07), .03, .01)); d4 = min(d4, sdBox(w + vec3(0., .14, 0.), vec3(.17, .015, .12), .01)); d10 = sdTor(w + vec3(0., .02, 0.), .075, .01); }
      r = U(r, vec2(d3, 3.)); r = U(r, vec2(d4, 4.)); r = U(r, vec2(d11, 11.)); r = U(r, vec2(d38, 38.)); r = U(r, vec2(d10, 10.)); r = U(r, vec2(d40, 40.));
      r = U(r, vec2(length(p - A) - .045, 31.)); r = U(r, vec2(sdBox(p - A + vec3(0., .17, 0.), vec3(.022, .14, .003), .001), 32.));
    }
  }
  return r;
}
// repère de texture : chaque objet mobile emporte son grain, ses joints et ses bandes avec lui (sans cela, la texture restait
// fixe dans la pièce pendant que l'objet glissait dessous). On cherche l'objet mobile le plus proche du point touché et on
// exprime le point dans son repère ; les objets fixes gardent le repère de la halle.
vec3 gTN;
mat3 lacet(float a) { float c = cos(a), s = sin(a); return mat3(vec3(c, 0., s), vec3(0., 1., 0.), vec3(-s, 0., c)); }
void cand(float d, vec3 o, mat3 B, vec3 p, vec3 n, inout float best, inout vec3 tp) { if (d < best) { best = d; tp = (p - o) * B; gTN = n * B; } }
vec3 repere(float m, vec3 p, vec3 n) {
  gTN = n;
  if ((m > 32.5 && m < 37.5) || abs(m - 16.) < .5 || abs(m - 22.) < .5) return p;
  if (abs(m - 20.) < .5) { if (uCoreH.w > .5 && length(p - uCoreH.xyz) < .35) return p - uCoreH.xyz; if (uCore.w > .5 && length(p - uCore.xyz) < .35) return p - uCore.xyz; return p.x < 0. ? p - vec3(0., 0., uFeedC.x) : p; }
  if (abs(m - 25.) < .5) { float dm = 9., dh = 9.; vec3 bm = p, bh = p, nm = n, nh = n;
    if (uMnt.x > .5) { mat3 L = lacet(uHead.w); bm = (p - uHead.xyz) * L - vec3(.55, 0., 0.); bm.xy = rot(-uPitch) * bm.xy; nm = n * L; nm.xy = rot(-uPitch) * nm.xy;
      if (bm.x > .4) bm.x += bm.z > 0. ? uFire.w : uFire.z; dm = sdCap(bm, vec3(0.), vec3(1.7, 0., 0.), 0.); }
    if (uBarSt > .5) { mat3 L = lacet(uBar.w); bh = (p - uBar.xyz) * L; nh = n * L; dh = sdCap(bh, vec3(-.1, 0., 0.), vec3(1.25, 0., 0.), 0.); }
    if (min(dm, dh) > .35) return p - vec3(0., 0., uFeedC.z);
    if (dm < dh) { gTN = nm; return bm; } gTN = nh; return bh; }
  vec3 tp = p; float best = .05;
  for (int k = 0; k < 4 + uZero; k++) {
    vec3 S = uAS[k], E = uAE[k], W = uAW[k], ax = uAX[k], ba = vec3(S.x, 0., S.z), Y = vec3(0., 1., 0.), A = E + ax * .26;
    cand(min(sdCyl(p - ba - vec3(0., .45, 0.), .28, .27), sdCap(p, S - ax * .25, S + ax * .25, .21)), ba, mat3(cross(Y, ax), Y, ax), p, n, best, tp);
    vec3 X = normalize(E - S);
    cand(min(min(sdCap(p, S, E, .16), sdCap(p, E - ax * .23, E + ax * .23, .17)), min(length(p - A) - .05, sdBox(p - A + vec3(0., .17, 0.), vec3(.03, .15, .01), 0.))), S, mat3(X, cross(ax, X), ax), p, n, best, tp);
    X = normalize(W - E);
    cand(sdCap(p, E, W, .125), E, mat3(X, cross(ax, X), ax), p, n, best, tp);
    cand(min(length(p - W) - .12, sdCap(p, W, W - vec3(0., .3, 0.), .18)), W, mat3(1.), p, n, best, tp);
  }
  for (int i = 0; i < 2 + uZero; i++) { vec3 o = vec3(i == 0 ? uX : uX2, 0., 0.), q = p - o;
    float d = min(min(sdBox(q - vec3(0., .18, 0.), vec3(2., .16, .9), .05), sdCyl(q - vec3(0., .62, 0.), .68, .28)), min(sdBox(q - vec3(.9, .375, .79), vec3(.6, .04, .1), .01), sdBox(q - vec3(1.4, .5, 0.), vec3(.4, .1, .62), .02)));
    d = min(d, min(sdCyl(q - vec3(0., .4, 0.), .73, .06), sdBox(vec3(abs(q.x) - .86, q.y - .42, abs(q.z) - .5), vec3(.11, .08, .11), 0.)));
    cand(d, o, mat3(1.), p, n, best, tp); }
  for (int i = 0; i < 2 + uZero; i++) { vec4 H = i == 0 ? uHead : uHead2; mat3 L = lacet(H.w); vec3 q = (p - H.xyz) * L;
    float d = min(min(sdBox(q, vec3(.56, .27, .47), .06), sdCyl(vec3(q.x - .55, q.z, q.y), .2, .31)), min(sdBox(q - vec3(-.05, -.02, -.5), vec3(.43, .19, .045), .0), sdBox(q - vec3(.05, .31, .15), vec3(.11, .07, .08), .0)));
    d = min(d, min(sdBox(q - vec3(.37, -.12, .49), vec3(.06, .14, .03), 0.), sdCap(q, vec3(-.42, .2, -.3), vec3(-.42, .5, -.3), .02)));
    cand(d, H.xyz, L, p, n, best, tp); }
  { vec3 h = uHoist; float yb = h.y + .06, c4 = yb + .35, c2 = mix(3., c4, .333), c3 = mix(3., c4, .667);
    float d = sdBox(p - vec3(0., (3.51 + yb - .1) * .5, h.x), vec3(.25, (3.51 - yb + .1) * .5, .27), 0.);
    if (d < best) { best = d; gTN = n; tp = p - vec3(0., p.y > 2.65 ? 0. : p.y < yb + .07 ? yb : abs(p.y - c2) < .35 ? c2 : abs(p.y - c3) < .35 ? c3 : c4, h.x); } }
  if (uOpt.w > .5) cand(sdBox(p - uOpt.xyz, vec3(.11, .06, .08), 0.), uOpt.xyz, mat3(1.), p, n, best, tp);
  if (p.x > 3.3 && abs(p.z - 2.4) < .12 && p.y > .87 && p.y < 1.) cand(0., vec3(-uFeedO.x, 0., 0.), mat3(1.), p, n, best, tp);
  return tp;
}
void materiau(float m, vec3 p, vec3 n, inout vec3 alb, inout vec3 em, inout float gl, inout float met, inout float sp) {
  if (m < 1.5) {
    if (m > .5 && abs(abs(p.x) - 3.2) < .37 && abs(p.y - .92) < .22) { alb = vec3(.004); gl = .1; return; }
    matHalle(m, p, n, alb, em, gl, met, sp);
    if (m < .5) { float rl = 1. - smoothstep(.025, .035, abs(abs(p.z) - .5)); alb = mix(alb, vec3(.1, .11, .12), rl); gl = mix(gl, .9, rl); met = mix(met, 1., rl); }
    return; }
  vec3 tp = repere(m, p, n), tn = gTN;
  float us = vn(tp * 5.) * .6 + vn(tp * 21.) * .4, ch = smoothstep(.77, .8, vn(tp * 18.) * .65 + vn(tp * 55.) * .35);
  if (m < 3.5) { alb = vec3(.06, .065, .075) * (.78 + .38 * us); gl = .8; met = .8; sp = 80.; }
  else if (m < 4.5) { vec3 f = fract(tp * 3.); float seam = smoothstep(.95, 1., max(f.x, f.z)) * (1. - abs(tn.y)); alb = mix(vec3(.62, .34, .05), vec3(.12, .07, .02), seam) * (.85 + .3 * us); gl = .55; sp = 40.;
    alb = mix(alb, vec3(.2, .2, .22), ch); met = ch; gl = mix(gl, .9, ch); }
  else if (m < 10.5) { em = vec3(.2, .75, 1.) * 1.3; alb = vec3(0.); }
  else if (m < 11.5) { alb = vec3(.5, .53, .58); gl = 1.; met = 1.; sp = 120.; }
  // tapis à rouleaux : les rayures avancent avec les pièces, d'un nombre entier de rayures par cycle
  else if (m < 16.5) { alb = vec3(.05, .055, .065) * (.8 + .3 * us); gl = .6; met = .6; sp = 70.;
    if (n.y > .7) { float rl = fract(p.z > 1.8 ? (p.x + uFeedO.x) * 6.6667 : p.x < 0. ? (p.z - uFeedC.x) * 6.6667 : (p.z - uFeedC.z) * 6.8966); alb = mix(vec3(.11, .12, .13), vec3(.008), smoothstep(.75, .9, rl)); gl = .9; met = .9; } }
  else if (m < 18.5) { vec3 q = tp; alb = vec3(.03, .035, .042) * (.8 + .3 * us); gl = .6; met = .5; sp = 60.;
    if (abs(n.y) < .5) { em += vec3(.15, .6, .9) * (1. - smoothstep(.01, .02, abs(q.y - .1))) * .9; if (abs(q.x) > 1.72) { float s2 = step(.5, fract((q.x + q.y) * 6.)); alb = mix(vec3(.5, .36, .04), vec3(.02), s2); } } }
  else if (m < 19.5) { alb = vec3(.11, .125, .14) * (.75 + .4 * us); gl = .6; met = .55; sp = 60.; alb = mix(alb, vec3(.25, .26, .28), ch); met = max(met, ch);
    vec3 q = tp; if (abs(n.y) < .5 && abs(q.y - .44) < .04 && length(q.xz) < .66) { float s2 = step(.5, fract((atan(q.z, q.x) * .6366 + q.y) * 4.)); alb = mix(vec3(.5, .36, .04), vec3(.02), s2); met = 0.; } }
  else if (m < 20.5) { alb = vec3(.025, .03, .036); gl = .8; met = .5; sp = 80.; float pu = gT > 1.5 ? .8 + .5 * sin(uT * 5.) : .25;
    em += vec3(.2, .8, 1.) * pu * (n.y > .7 ? (gT > 1.5 ? step(.5, fract(length(p.xz - uCore.xz) * 25.)) * .8 + .2 : .3) : step(.6, fract(tp.y * 40.))); }
  else if (m < 21.5) { vec3 hq = tp, f = fract(hq * vec3(3.2, 4., 3.2) + .5);
    float seam = smoothstep(.965, 1., max(max(f.x, f.z), f.y * step(.5, abs(n.y)))) * .7;
    alb = mix(vec3(.16, .17, .19) * (.8 + .35 * us), vec3(.02), seam); gl = .7; met = .7; sp = 90.; alb = mix(alb, vec3(.3, .31, .33), ch); met = max(met, ch);
    if (abs(hq.y + .14) < .025 && abs(n.y) < .5) { float s2 = step(.5, fract((hq.x + hq.z) * 7.)); alb = mix(vec3(.5, .36, .04), vec3(.02), s2); met = 0.; } }
  else if (m < 22.5) { float s2 = step(.5, fract((p.x - p.z) * 4.)); alb = mix(vec3(.5, .36, .04), vec3(.02), s2) * (.8 + .3 * us); gl = .4; met = .2; }
  else if (m < 24.5) { alb = vec3(0.); em = vec3(1., .12, .06) * 7.; }
  else if (m < 25.5) { alb = vec3(.045, .048, .055) * (.75 + .4 * us); gl = .85; met = .9; sp = 110.; }
  else if (m < 26.5) { alb = vec3(0.); em = mix(vec3(1., .5, .08) * (.5 + .5 * step(.5, fract(uT * 1.5))), vec3(.3, 1., .45), uOK) * 2.; }
  else if (m < 27.5) { alb = vec3(0.); em = vec3(1., .78, .45) * 9. * max(uFire.x, uFire.y); }
  else if (m < 28.5) { alb = vec3(.8, .55, .2); met = 1.; gl = .95; sp = 140.; }
  else if (m < 31.5) { alb = vec3(.38, .03, .03) * (.8 + .3 * us); gl = .8; sp = 60.; }
  else if (m < 32.5) { alb = vec3(.78, .7, .52) * (.75 + .3 * us) * (1. - .35 * step(.55, fract(tp.y * 70.)) * step(.3, fract(tp.x * 90.))); gl = .2; }
  else if (m < 33.5) { vec3 tq = p - vec3(4.6, 2.076, 0.); tq.xy = rot(-.22) * tq.xy; alb = vec3(.05, .055, .06) * (.75 + .4 * us) * (1. - .6 * smoothstep(.93, 1., fract(tq.x * 1.6))); gl = .7; met = .7; sp = 80.;
    if (abs(tq.y) < .215 && abs(tq.z) < .305) { alb *= .4; em += vec3(1., .45, .12) * uImpact * 2.5 * exp(-tq.x * .9); } }
  else if (m < 35.5) { alb = vec3(.1, .06, .01); gl = .9; em = vec3(1., .6, .1) * uBeacon * (.3 + 1.7 * step(.55, fract(atan(p.z, p.x - 4.6) * .159 + uT * 1.6))); }
  else if (m < 37.5) { alb = vec3(.05, .052, .06) * (.75 + .4 * us); gl = .75; met = .8; sp = 100.;
    alb = mix(alb, vec3(.22, .2, .19), ch * .6); }
  else if (m < 38.5) { alb = vec3(0.); em = NEON * (2.2 + .15 * sin(uT * 2.3 + tp.x)); }
  else if (m < 39.5) { alb = vec3(.01); gl = 1.; sp = 220.; met = .3; em = vec3(.15, .55, .9) * .5; }
  else { vec3 q = p - uAW[2]; alb = vec3(.32, .33, .36) * (.7 + .6 * step(.5, fract(atan(q.z, q.x) * .955 + uSpin))); met = 1.; gl = .9; sp = 120.; }
  if (uScan.y > 0. && p.y > .95 && abs(p.z) < .62 && m < 37.5) em += vec3(.3, .95, 1.) * 3. * uScan.y * (1. - smoothstep(.007, .024, abs(p.x - uScan.x)));
}
// ombres de contact : sol sous les chariots, rouleaux sous les noyaux, les canons et les modules
void contact(float m, vec3 p, inout vec3 alb, inout vec3 em) {
  float cs = 1.;
  if (m < .5) { vec2 d = abs(p.xz - vec2(uX + .1, 0.)) - vec2(2.1, .9), d2 = abs(p.xz - vec2(uX2 + .1, 0.)) - vec2(2.1, .9); cs *= mix(.4, 1., smoothstep(-.02, .07, min(length(max(d, 0.)) + min(max(d.x, d.y), 0.), length(max(d2, 0.)) + min(max(d2.x, d2.y), 0.)))); }
  else if (abs(m - 16.) < .5) {
    if (p.z > 1.8) { float c = clamp(floor((p.x - 3.45 + uFeedO.x) / .6 + .5), uFeedO.y, 8.); vec2 d = abs(vec2(p.x - 3.45 + uFeedO.x - c * .6, p.z - 2.4)) - vec2(.1, .07); cs *= mix(.4, 1., smoothstep(-.01, .08, length(max(d, 0.)) + min(max(d.x, d.y), 0.))); }
    else if (p.x < 0.) { float c = clamp(floor((-1.2 + uFeedC.x - p.z) / .6 + .5), uFeedC.y, 6.); cs *= mix(.3, 1., smoothstep(.2, .32, length(vec2(p.x + 3.2, p.z + 1.2 - uFeedC.x + c * .6)))); }
    else { float c = clamp(floor((-1.2 + uFeedC.z - p.z) / 1.45 + .5), uFeedC.w, 4.), z0 = -1.2 + uFeedC.z - c * 1.45; vec2 d = abs(vec2(p.x - 3.2, p.z - z0 + .55)) - vec2(.2, .68); cs *= mix(.4, 1., smoothstep(-.01, .1, length(max(d, 0.)) + min(max(d.x, d.y), 0.))); } }
  alb *= cs; em *= cs;
}
` + GLSL_SC_B.split('.02 + .11 * float(k)').join('.015 + .05 * float(k)').replace('ao = clamp(1. - 2.2 * ao, 0., 1.)', 'ao = clamp(1. - 3.5 * ao, 0., 1.)').replace('sh = min(sh, 10. * d.x / st)', 'sh = min(sh, 18. * d.x / st)');
const NOMS_SCC = NOMS_SC.concat(['uAS', 'uAE', 'uAW', 'uAX', 'uHoist', 'uMnt', 'uCore', 'uCoreH', 'uHead', 'uHead2', 'uBar', 'uFeedC', 'uFire', 'uOpt', 'uBolt', 'uFeedO', 'uScan', 'uX', 'uX2', 'uPitch', 'uBarSt', 'uLaser', 'uOK', 'uSway', 'uBless', 'uBeacon', 'uImpact', 'uSpin', 'uCasP', 'uCasA']);
function dessineScC(t) {
  const V = vueGL('sc', GLSL_SCC, NOMS_SCC); if (!pretGL(V, t)) return;
  const T = 11, cyc = FO.cyc != null ? FO.cyc : (t / (T * 1000)) % 1, s = cyc * T, P = (a, b) => scCl((s - a) / (b - a)), up = (q, d) => [q[0], q[1] + d, q[2]], fr = x => x - Math.floor(x);
  const kfr = (K, x) => { if (x <= K[0][0]) return K[0][1]; for (let i = 1; i < K.length; i++) if (x < K[i][0]) return scMix(K[i - 1][1], K[i][1], scDoux((x - K[i - 1][0]) / (K[i][0] - K[i - 1][0]))); return K[K.length - 1][1]; };
  // le chariot : quitte la file (0–0,9 s) jusqu'au premier arrêt, berceau sous le portique ; avance d'un cran (1,9–2,5 s), socle
  // sous la tête ; repart (8,6–10,6 s, hors champ à 12). Le suivant arrive dans la file (3–4,4 s) et attend son tour.
  const XW = -5.6, XA = -1.4;
  const Xf = x => x < .9 ? XW + (XA - XW) * scDoux(x / .9) : x < 1.9 ? XA : x < 2.5 ? XA * (1 - scDoux((x - 1.9) / .6)) : x < 8.6 ? 0 : 12 * scCl((x - 8.6) / 2) ** 2;
  const X2 = s < 3 ? -12 : -12 + (12 + XW) * (1 - (1 - scCl((s - 3) / 1.4)) ** 2);
  // calibrage (5,7–6,5 s), hausse et verrouillage (6,5–6,8 s), rafale, retour (7,9–8,3 s)
  const yawF = x => { if (x < 5.7 || x >= 6.5) return 0; const u = (x - 5.7) / .8; return .4 * Math.sin(6.2832 * u) * (u < .5 ? 1 : .45); };
  const pitchF = x => x >= 5.7 && x < 6.5 ? .15 * Math.sin(Math.PI * (x - 5.7) / .8) : x >= 6.5 && x < 7.9 ? .22 * scDoux((x - 6.5) / .3) : x >= 7.9 && x < 8.3 ? .22 * (1 - scDoux((x - 7.9) / .4)) : 0;
  const X = Xf(s), yaw = yawF(s), hausse = pitchF(s), TIRS = [7.0, 7.12, 7.24, 7.36, 7.48, 7.6];
  const BASES = [[-1.7, 0, -1.5], [1.7, 0, -1.5], [0, 0, -1.7], [2.7, 0, 1.5]], LONG = [[1.35, 1.25], [1.35, 1.25], [1.35, 1.25], [1.7, 1.6]];
  const REPOS = [[-2.0, 2.0, -1.0], [2.0, 2.0, -1.0], [0, 1.9, -1.1], [3.45, 1.15, 2.0]];
  const ik = (k, W) => { const b = BASES[k], [L1, L2] = LONG[k], S = [b[0], .85, b[2]], dx = W[0] - S[0], dz = W[2] - S[2], hz = Math.max(.01, Math.hypot(dx, dz)), dy = W[1] - S[1], d = Math.min(L1 + L2 - .02, Math.hypot(hz, dy)), a = Math.acos(Math.max(-1, Math.min(1, (L1 * L1 + d * d - L2 * L2) / (2 * L1 * d)))), sh = Math.atan2(dy, hz) + a;
    return { S, E: [S[0] + dx / hz * L1 * Math.cos(sh), S[1] + L1 * Math.sin(sh), S[2] + dz / hz * L1 * Math.cos(sh)], Ax: [-dz / hz, 0, dx / hz] }; };
  // le noyau : le bras arrière gauche le tient prêt au-dessus du premier arrêt, l'insère dès que le socle arrive, puis va chercher
  // le suivant sur la file pendant les essais et revient se tenir prêt
  const CD = [XA, .89, 0], CS = [-3.2, .96, -1.2], R0 = up(CD, .6);
  const W0 = kfr([[0, R0], [.9, R0], [1.12, up(CD, .17)], [1.3, up(CD, .17)], [1.52, up(CD, .5)], [2.1, REPOS[0]], [5.1, REPOS[0]], [5.7, up(CS, .5)], [5.88, up(CS, .17)], [6.02, up(CS, .17)], [6.22, up(CS, .5)], [7.1, R0]], s);
  const coreH = s >= 5.95 || s < 1.21 ? [W0[0], W0[1] - .23, W0[2], 1] : [0, 0, 0, 0], core = s >= 1.21 ? [X, .83, 0, 2] : [0, 0, 0, 0];
  // le portique : attend au-dessus du premier arrêt ; saisit la tête sur le berceau, la soulève, la pose sur le socle quand le
  // chariot a avancé, se gare à l'arrière pendant les essais, revient
  let hz = 0, hy = 2.55;
  if (s >= .9 && s < 1.3) hy = 2.55 - 1.53 * scDoux(P(.9, 1.3));
  else if (s >= 1.3 && s < 2.5) hy = 1.02 + .79 * scDoux(P(1.45, 1.85));
  else if (s >= 2.5 && s < 2.95) hy = 1.81 - .38 * scDoux(P(2.5, 2.85));
  else if (s >= 2.95 && s < 3.8) { hy = 1.43 + 1.12 * scDoux(P(2.95, 3.3)); hz = -.85 * scDoux(P(3.3, 3.8)); }
  else if (s >= 3.8) hz = -.85 * (1 - scDoux(P(9.6, 10.2)));
  const head = s < 1.37 ? [X + 1.4, .76, 0, 0] : s < 2.9 ? [0, hy - .26, 0, 0] : [X, 1.17, 0, yaw];
  // le double canon : le bras arrière droit le tient prêt en retrait, le présente devant le mantelet et l'y glisse, puis va
  // chercher le suivant sur la file (en le tournant) et revient se tenir prêt
  const fF = -Math.PI / 2, FO_ = [3.2, .93, -1.2], OA = [1.28, 1.17, 0], OI = [.78, 1.17, 0], R1 = [1.6, 2.05, -.85];
  const wOf = (O, th) => [O[0] + Math.cos(th) * .025, O[1] + .26, O[2] + Math.sin(th) * .025], Wp = wOf(FO_, fF), Wa = wOf(OA, 0), Wi = wOf(OI, 0);
  const W1 = kfr([[0, R1], [2.95, R1], [3.3, up(Wa, .3)], [3.45, Wa], [3.7, Wi], [3.95, Wi], [4.2, up(Wi, .35)], [4.9, up(Wp, .5)], [5.08, Wp], [5.22, Wp], [5.42, up(Wp, .5)], [6.3, R1]], s);
  const th1 = kfr([[0, [0]], [4.2, [0]], [4.9, [fF]], [5.42, [fF]], [6.3, [0]]], s)[0], barH = s >= 5.15 || s < 3.85 ? 1 : 0, barM = s >= 3.85 ? 1 : 0;
  const barO = [W1[0] - Math.cos(th1) * .025, W1[1] - .26, W1[2] - Math.sin(th1) * .025];
  const fC = [.6 * scDoux(P(6.1, 6.8)), s >= 5.95 ? 1 : 0, 1.45 * scDoux(P(5.3, 6.1)), s >= 5.15 ? 1 : 0];
  // le module de visée : le bras avant droit le tient prêt sur le côté, le pose sur la tête, puis va prendre le suivant au bout
  // du convoyeur
  const OS = [3.45, .98, 2.4], OD = [.05, 1.53, .15], Ro = [4.3, 1.4, 2.1];
  // le bras avant droit se déplace comme un vrai robot : sa base tourne, le bras s'allonge ou se replie (arc autour du socle),
  // au lieu de tirer le poignet en ligne droite à travers son propre socle
  const B3 = BASES[3], pol = (W, a) => [a, Math.hypot(W[0] - B3[0], W[2] - B3[2]), W[1]], car = q => [B3[0] + q[1] * Math.cos(q[0]), q[2], B3[2] + q[1] * Math.sin(q[0])];
  const aH = Math.atan2(OD[2] - B3[2], OD[0] - B3[0]) + 2 * Math.PI, aS = Math.atan2(OS[2] - B3[2], OS[0] - B3[0]), aR = Math.atan2(Ro[2] - B3[2], Ro[0] - B3[0]);
  const W3 = car(kfr([[0, pol(Ro, aR)], [2.55, pol(Ro, aR)], [3.35, pol(up(OD, .25), aH)], [3.5, pol(up(OD, .17), aH)], [3.64, pol(up(OD, .17), aH)], [3.84, pol(up(OD, .25), aH)], [4.75, pol(up(OS, .25), aS)], [4.9, pol(up(OS, .17), aS)], [5.04, pol(up(OS, .17), aS)], [5.2, pol(up(OS, .25), aS)], [6.0, pol(Ro, aR)]], s));
  const optH = s >= 4.97 || s < 3.57, optM = s >= 3.57 ? 1 : 0, opt = optH ? [W3[0], W3[1] - .22, W3[2], 1] : [0, 0, 0, 0];
  const fO = [.6 * scDoux(P(5.1, 5.7)), s >= 4.97 ? 1 : 0];
  // les boulons de la tête : le bras arrière central les serre un à un à la visseuse (approche, contact, vissage, retrait)
  const BOL = [[.13, .27], [-.17, .27], [.13, -.27], [-.17, -.27]], prOf = k => .03 * (1 - k) + .006, serre = [0, 0, 0, 0];
  const KV = [[0, REPOS[2]], [3.75, REPOS[2]]]; let spin = 0, WV = null;
  BOL.forEach(([bx, bz], i) => { const ti = 4.0 + i * .36, std = [bx, 1.43 + prOf(0) + .45, bz];
    KV.push([ti, std], [ti + .06, [bx, 1.43 + prOf(0) + .3, bz]], [ti + .26, [bx, 1.43 + prOf(1) + .3, bz]], [ti + .32, std]);
    serre[i] = scCl((s - ti - .06) / .2); if (s >= ti + .06 && s < ti + .26) { WV = [bx, 1.43 + prOf(serre[i]) + .3, bz]; spin = (s - ti - .06) * 14; } });
  KV.push([5.7, REPOS[2]]);
  const WFL = WV || kfr(KV, s);
  // rafale d'essai : flamme (70 ms) et recul (13 cm, retour amorti) de chaque tube, en alternance
  const fl = [0, 0], rc = [0, 0];
  let impact = 0;
  TIRS.forEach((ti, i) => { const d = s - ti, b = i % 2 ? 0 : 1; if (d < 0) return;
    if (d < .07) fl[b] = Math.max(fl[b], 1 - d / .07);
    rc[b] = Math.max(rc[b], .13 * (d < .035 ? d / .035 : Math.exp(-(d - .035) * 10)));
    const di = d - .05; if (di >= 0 && di < .25) impact = Math.max(impact, 1 - di / .25); });
  // douilles : éjectées par la lumière du flanc, chute libre, rebonds et glissade dans le bac du chariot
  const casP = new Float32Array(24), casA = new Float32Array(18);
  TIRS.forEach((ti, i) => { const d = s - ti; if (d < 0) return;
    const p = [.1, 1.19, .47], v = [.5 + .5 * fr(i * .618), .85 + .2 * fr(i * .37), .42], w = 14 + 6 * fr(i * .29), phi = .4 + 2.6 * fr(i * .71); let tt = 0, ang = 0, sol = false;
    while (tt < d) { const st = Math.min(1 / 240, d - tt); tt += st;
      if (!sol) { v[1] -= 4.9 * st; ang += w * st; } else { const k = Math.exp(-6 * st); v[0] *= k; v[2] *= k; if (Math.hypot(v[0], v[2]) < .02) break; }
      for (let k = 0; k < 3; k++) p[k] += v[k] * st;
      if (p[1] < .41) { if (p[2] > .845) { p[2] = .845; v[2] *= -.35; } if (p[2] < .735) { p[2] = .735; v[2] *= -.35; } if (p[0] > 1.45) { p[0] = 1.45; v[0] *= -.35; } }
      if (p[1] < .37) { p[1] = .37; if (Math.abs(v[1]) < .3) { v[1] = 0; sol = true; } else { v[1] *= -.32; v[0] *= .6; v[2] *= .6; } } }
    const a = sol ? [Math.cos(phi), 0, Math.sin(phi)] : (() => { const x = [Math.cos(ang), Math.sin(ang) * .8, .35], l = Math.hypot(...x); return x.map(c => c / l); })();
    casP.set([X + p[0], p[1], p[2], 1], i * 4); casA.set(a, i * 3); });
  // rubans de prière : pendule amorti, poussé par les accélérations du chariot, la rotation de la tourelle et le recul
  let th = 0;
  if (s > 2.9) { const dt = 1 / 120, aX = x => (Xf(x + dt) - 2 * Xf(x) + Xf(x - dt)) / (dt * dt), aY = x => (yawF(x + dt) - 2 * yawF(x) + yawF(x - dt)) / (dt * dt); let om = 0;
    for (let x = 2.9; x < s; x += dt) { for (const ti of TIRS) if (x >= ti && x < ti + dt) om += 2.5;
      om += (-32.7 * Math.sin(th) - 2.5 * om - (aX(x) - .47 * aY(x)) / .15 * Math.cos(th)) * dt; th += om * dt; } }
  const scan = s >= 5.3 && s < 5.72 ? [-.7 + 2.9 * scDoux((s - 5.3) / .42), Math.sin(Math.PI * (s - 5.3) / .42) ** .3] : [0, 0];
  const laser = s >= 6.8 && s < 8.0 ? 1 : 0, ok = s >= 8.0 ? 1 : 0, beacon = s >= 5.7 && s < 8.1 ? 1 : 0, bless = s >= 8.05 && s < 8.85 ? Math.sin(Math.PI * (s - 8.05) / .8) : 0;
  camGL(V, t, [.03, 1.0, -.09], .011);
  const gl = V.gl, u = V.u, WS = [W0, W1, WFL, W3], bras = WS.map((W, k) => ik(k, W)), f3 = k => new Float32Array(bras.flatMap(b => b[k]));
  gl.uniform3fv(u.uAS, f3('S')); gl.uniform3fv(u.uAE, f3('E')); gl.uniform3fv(u.uAW, new Float32Array(WS.flat())); gl.uniform3fv(u.uAX, f3('Ax'));
  gl.uniform3f(u.uHoist, hz, hy, 0); gl.uniform3f(u.uMnt, barM, optM, 0);
  gl.uniform4f(u.uCore, ...core); gl.uniform4f(u.uCoreH, ...coreH); gl.uniform4f(u.uHead, ...head); gl.uniform4f(u.uHead2, X2 + 1.4, .76, 0, 0);
  gl.uniform4f(u.uBar, ...barO, th1); gl.uniform4f(u.uFeedC, ...fC);
  gl.uniform4f(u.uFire, fl[0], fl[1], rc[0], rc[1]); gl.uniform4f(u.uOpt, ...opt); gl.uniform4f(u.uBolt, ...serre); gl.uniform2f(u.uFeedO, ...fO);
  gl.uniform4fv(u.uCasP, casP); gl.uniform3fv(u.uCasA, casA);
  gl.uniform2f(u.uScan, ...scan); gl.uniform1f(u.uX, X); gl.uniform1f(u.uX2, X2); gl.uniform1f(u.uPitch, hausse); gl.uniform1f(u.uBarSt, barH); gl.uniform1f(u.uLaser, laser); gl.uniform1f(u.uOK, ok);
  gl.uniform1f(u.uSway, th); gl.uniform1f(u.uBless, bless); gl.uniform1f(u.uBeacon, beacon); gl.uniform1f(u.uImpact, impact); gl.uniform1f(u.uSpin, spin);
  gl.drawArrays(gl.TRIANGLES, 0, 3); posteGL(V, t);
  const h = V.hud.getContext('2d'); h.setTransform(2, 0, 0, 2, 0, 0); h.clearRect(0, 0, VUE3.W, VUE3.H);
  const cy = Math.cos(yaw), sy = Math.sin(yaw), dirW = [Math.cos(hausse) * cy, Math.sin(hausse), Math.cos(hausse) * sy];
  const boucheW = zl => { const lx = .55 + 1.45 * Math.cos(hausse); return [X + cy * lx - sy * zl, 1.17 + 1.45 * Math.sin(hausse), sy * lx + cy * zl]; };
  // fumée des tirs : bouffées grises qui gonflent, montent et se dissipent
  TIRS.forEach((ti, i) => { const d = s - ti; if (d < 0 || d > 2.4) return; const m = boucheW(i % 2 ? -.11 : .11);
    for (let k = 0; k < 3; k++) { const dd = d * (.8 + .2 * k), q = [m[0] + dirW[0] * (.15 + .25 * k) * Math.min(1, dd * 4) + .1 * dd, m[1] + .3 * dd + .05 * k, m[2] + .1 * k - .05], [x, y] = projO(V, q), rr = 5 + 26 * Math.sqrt(dd), a = .28 * (1 - d / 2.4), g = h.createRadialGradient(x, y, 0, x, y, rr);
      g.addColorStop(0, 'rgba(160,160,166,' + a + ')'); g.addColorStop(1, 'rgba(160,160,166,0)'); h.fillStyle = g; h.fillRect(x - rr, y - rr, 2 * rr, 2 * rr); } });
  h.save(); h.globalCompositeOperation = 'lighter';
  const lueur = (q, r, c, a) => { const [x, y] = projO(V, q), g = h.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, 'rgba(' + c + ',' + a + ')'); g.addColorStop(1, 'rgba(' + c + ',0)'); h.fillStyle = g; h.fillRect(x - r, y - r, 2 * r, 2 * r); };
  if (s > 1.12 && s < 1.3) lueur([XA, .95, 0], 40, '140,220,255', .8 * (1 - Math.abs(s - 1.21) / .09));
  if (s > 3.5 && s < 3.64) lueur([.05, 1.5, .15], 26, '140,220,255', .7 * (1 - Math.abs(s - 3.57) / .07));
  if (WV) lueur([WV[0], 1.45, WV[2]], 14, '255,190,120', .45);
  if (s > 3.7 && s < 3.92) lueur([OI[0] - .1, 1.17, 0], 26, '255,200,120', .5);
  if (laser) lueur(boucheW(0), 16, '255,60,40', .7);
  if (scan[1] > 0) { const o = projO(V, [0, 2.92, -1.15]), a = projO(V, [scan[0], 1.25, -.55]), b = projO(V, [scan[0], 1.25, .55]), g = h.createLinearGradient(o[0], o[1], (a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
    g.addColorStop(0, 'rgba(90,230,255,' + .45 * scan[1] + ')'); g.addColorStop(1, 'rgba(90,230,255,' + .14 * scan[1] + ')'); h.fillStyle = g; h.beginPath(); h.moveTo(o[0], o[1]); h.lineTo(a[0], a[1]); h.lineTo(b[0], b[1]); h.closePath(); h.fill(); lueur([0, 2.92, -1.15], 14, '120,235,255', .8 * scan[1]); }
  if (beacon) lueur([4.6, 2.5, 0], 22, '255,170,40', .35 + .3 * Math.sin(t / 100));
  TIRS.forEach((ti, i) => { const d = s - ti; if (d < 0 || d > .09) return; const m = boucheW(i % 2 ? -.11 : .11), k0 = d / .09;
    const a = projO(V, m.map((v, j) => v + dirW[j] * 2.8 * Math.max(0, k0 - .3))), b = projO(V, m.map((v, j) => v + dirW[j] * 2.8 * k0));
    h.strokeStyle = 'rgba(255,215,150,.95)'; h.lineWidth = 2.2; h.lineCap = 'round'; h.beginPath(); h.moveTo(a[0], a[1]); h.lineTo(b[0], b[1]); h.stroke(); lueur(m, 36, '255,190,110', .9 * (1 - k0)); });
  if (impact > 0) lueur([4.75, 2.11, 0], 34, '255,140,60', .75 * impact);
  if (ok && s < 10) lueur([X - .5 * cy, 1.29, .38 * cy - .5 * sy], 18, '90,255,140', .8);
  if (bless > 0) { const a = projO(V, [X, 3.6, .3]), b = projO(V, [X, 1.3, .3]), g = h.createLinearGradient(a[0], a[1], b[0], b[1]);
    g.addColorStop(0, 'rgba(255,205,120,0)'); g.addColorStop(1, 'rgba(255,205,120,' + .22 * bless + ')'); h.fillStyle = g;
    h.beginPath(); h.moveTo(a[0] - 8, a[1]); h.lineTo(a[0] + 8, a[1]); h.lineTo(b[0] + 70, b[1]); h.lineTo(b[0] - 70, b[1]); h.closePath(); h.fill(); lueur([X, 1.45, 0], 60, '255,200,110', .35 * bless); }
  h.restore();
  // étincelles : serrage du mantelet, vissage des boulons, gerbes de bouche
  const em = [], R = Math.random;
  if (s > 3.72 && s < 3.9) em.push({ n: 320, p: () => [X + .76, 1.17 + (R() - .5) * .2, (R() - .5) * .3], v: () => [R() * .8 - .2, R() * 1.6, (R() - .2) * 1.4], vie: .5 });
  if (WV) em.push({ n: 60, p: () => [WV[0], 1.45, WV[2]], v: () => [(R() - .5) * .8, R() * .9, R() * .8], vie: .3 });
  TIRS.forEach((ti, i) => { const d = s - ti; if (d >= 0 && d < .04) { const m = boucheW(i % 2 ? -.11 : .11); em.push({ n: 1400, p: () => m.slice(), v: () => dirW.map(v => v * (3 + 3 * R()) + (R() - .5) * 1.4), vie: .14 }); } });
  etincelles(V, h, em, [.34, .9]);
}

const CREER = {
  o: () => vuePoste(),
  sf: () => vueGL('sf', GLSL_SCF, NOMS_SCF),
  sa: () => vueGL('sa', GLSL_SCA, NOMS_SCA),
  sc: () => vueGL('sc', GLSL_SCC, NOMS_SCC),
};
const DESSINER = { o: (t) => dessinePoste(null, 0, t), sf: dessineScF, sa: dessineScA, sc: dessineScC };

/** Crée la vue d'une scène (ou reprend celle qui existe) : son cadre à placer dans la page. */
export function creer(cle, image) {
  IMAGES[cle] = image;
  return CREER[cle]().box;
}
/** Dessine une image de la scène (30 par seconde au plus, rien hors de l'écran). */
export function dessiner(cle, t) {
  if (VUES[cle]) DESSINER[cle](t);
}
/** Le poste de coulée de la Fonderie : son moule, sa matière, et s'il coule. */
export function regler(moule, mat, coule) {
  POSTE = { moule, mat };
  PRODS = coule ? [{ f: 'o', i: 0 }] : [];
}
/** Plafonne la qualité (1 : Haute, 2 : Moyenne) : sans cela, le moteur prend jusqu'à 22 ms par image, trop pour un fond de page. */
const NIVEAUX = QUAL.slice();
export function plafonner(n) {
  for (let i = 0; i < 4; i++) QUAL[i] = NIVEAUX[Math.max(i, n)];
  for (const V of Object.values(VUES)) if (V.pret) qAppliquer(V);
}
/** Fige le cycle à un instant (0 à 1), pour comparer des captures ; null : le cycle tourne. */
export function figer(cyc) {
  FO.cyc = cyc;
}
/** Quitte la scène : libère son contexte WebGL (pour ne pas cumuler les contextes avec la Galaxie, l'Espace…). */
export function liberer(cle) {
  const V = VUES[cle];
  if (!V) return;
  V.obs?.disconnect();
  V.gl?.getExtension('WEBGL_lose_context')?.loseContext();
  V.box.remove();
  delete VUES[cle];
  if (FO.vue === V) FO.vue = null;
}
