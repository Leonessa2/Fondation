// D1750 (vue Surface vivante) : le décor de la carte, animé d'une seule passe sur tout l'écran.
// Le terrain (les tuiles validées) est d'abord posé dans une image cachée ; ce programme la relit en la faisant onduler là
// où il y a de l'eau, de la forêt ou du mucus (carte des matières), et y passe la lumière : houle, éclats, écume, rafales,
// ombres des nuages. À vent nul, l'image est celle des tuiles, au point près.

import { OMBRE_GLSL } from './eclipse-gl';

export const DECOR = `#version 300 es
precision highp float;
in vec2 vUv;
out vec4 sortie;
uniform sampler2D uTerrain;
uniform sampler2D uMatiere;
uniform sampler2D uBruit;
uniform sampler2D uVagues;
uniform vec4 uVue;
uniform vec2 uPixel;
uniform float uEchelle;
uniform float uTemps;
uniform vec4 uRep;
uniform float uOctave;
uniform vec2 uNiveau;
uniform float uForce;
uniform int uMer;
uniform vec3 uNuage;
uniform float uPart;
uniform float uVoile;
uniform sampler2D uMarais;
uniform bool uBourbe;
uniform vec3 uVase;
uniform vec3 uHerbe;
uniform vec3 uFlaque;
/** Des touffes : deux couches tournées par des matrices entières (sans couture au bord du monde), pour qu'aucune rangée ne se voie. */
float herbier(vec2 m) {
  vec2 w = m / vec2(4800.0, 3000.0);
  return textureLod(uBruit, vec2(128.0 * w.x - 60.0 * w.y, 96.0 * w.x + 80.0 * w.y), max(0.0, log2(512.0 / (uEchelle * 30.0)))).g * 0.52
    + textureLod(uBruit, vec2(144.0 * w.x + 120.0 * w.y, -192.0 * w.x + 90.0 * w.y) + 0.37, max(0.0, log2(512.0 / (uEchelle * 20.0)))).g * 0.48;
}

const vec2 MONDE = vec2(4800.0, 3000.0);
const vec2 VENT = vec2(0.90, 0.43);
const vec3 LUMA = vec3(0.299, 0.587, 0.114);
${OMBRE_GLSL}

vec3 sol(vec2 d) {
  vec2 uv = vUv + d * uEchelle * uPixel;
  return textureLod(uTerrain, vec2(uv.x, 1.0 - uv.y), 0.0).rgb;
}
// Le niveau de détail est toujours donné (le navigateur ne sait pas le deviner dans un « si ») : p est la période en unités.
float detail(float p) { return max(0.0, log2(512.0 / (uEchelle * p))); }
vec4 bruit(vec2 uv, float p) { return textureLod(uBruit, uv, detail(p)); }
/**
 * La houle : deux couches, la seconde tournée de 27° pour que rien ne s'aligne en damier. La rotation est faite de nombres
 * entiers : les répétitions tombent toujours juste, la mer n'a pas de couture au bord de la planète. La pente est ramenée au nord.
 */
vec4 houle(vec2 a, float t, float niveau) {
  vec4 l = textureLod(uVagues, a + vec2(0.0105, 0.0065) * t, niveau);
  vec4 k = textureLod(uVagues, vec2(2.0 * a.x - a.y, a.x + 2.0 * a.y) + vec2(0.31, 0.77) + vec2(-0.0085, 0.0150) * t, niveau + 1.16);
  vec2 g = k.xy - 0.5;
  k.xy = vec2(2.0 * g.x + g.y, 2.0 * g.y - g.x) * 0.4472 + 0.5;
  return l * 0.54 + k * 0.46;
}
/** Les facettes qui brillent : une couche plus large, tournée de 45°, pour la même raison. */
vec2 facette(vec2 a, float t, float niveau) {
  vec2 g = textureLod(uVagues, vec2(a.x - a.y, a.x + a.y) + vec2(0.0105, 0.0065) * t, niveau).xy - 0.5;
  return vec2(g.x + g.y, g.y - g.x) * 0.7071;
}
/** Le ciel : trois bruits de périodes différentes, pour ne jamais voir deux fois le même nuage. */
float ciel(vec2 m) {
  vec2 d = VENT * uTemps * 3.2;
  float a = bruit((m - d) / vec2(2400.0, 3000.0), 2400.0).r;
  float b = bruit((m - d * 1.25) / vec2(1200.0, 1000.0) + 0.37, 1000.0).g;
  float c = bruit((m - d * 1.4) / vec2(480.0, 500.0) + 0.71, 480.0).g;
  return a * 0.62 + b * 0.24 + c * 0.14;
}

void main() {
  vec2 m = uVue.xy + vUv * uVue.zw;
  vec2 mu = m / MONDE;
  vec4 ma = texture(uMatiere, mu);
  float t = uTemps;
  float px = 1.0 / uEchelle;
  // De haut, la mer se lit d'un bloc : les effets de près s'y effacent.
  float pres = smoothstep(0.30, 1.40, uEchelle);
  vec2 dep = vec2(0.0);
  vec4 v = vec4(0.5);
  vec2 n = vec2(0.0);
  float eau = smoothstep(0.50, 0.95, ma.r) * uForce;
  float foret = ma.g * (1.0 - eau) * uForce;
  float mucus = ma.b * uForce;
  float rive = ma.a * 60.0;
  float large = 0.0, calme = 1.0;
  vec2 a1 = mu * uRep.xy, a2 = mu * uRep.zw;

  if (eau > 0.0) {
    large = textureLod(uMatiere, mu, 5.0).r;
    calme = mix(0.30, 1.0, smoothstep(0.30, 0.75, large));
    v = mix(houle(a1, t, uNiveau.x), houle(a2, t, uNiveau.y), uOctave);
    n = (v.xy - 0.5) * 2.0 * calme;
    if (uMer == 0) dep += n * eau * min(1.1, 2.6 * px);
  }
  // Le vent dans les arbres : de grandes rafales traversent la planète, les cimes suivent.
  float rafale = 0.0, feuilles = 0.0;
  float vert = foret;
  if (uForce > 0.0) {
    float g1 = bruit(m / 600.0 - VENT * t * 0.024, 600.0).r;
    float g2 = bruit(m / vec2(300.0, 250.0) - VENT * t * 0.060 + 0.4, 250.0).r;
    rafale = smoothstep(0.44, 0.72, g1 * 0.55 + g2 * 0.45);
  }
  if (foret > 0.01) {
    feuilles = mix(textureLod(uVagues, a1 * 2.0 - VENT * t * 0.075, uNiveau.x + 1.0).b, textureLod(uVagues, a2 * 2.0 - VENT * t * 0.075, uNiveau.y + 1.0).b, uOctave) - 0.5;
    dep += VENT * (feuilles * (0.5 + 1.6 * rafale)) * foret * min(1.0, 2.4 * px);
  }
  float battement = 0.0;
  if (mucus > 0.01) {
    vec4 w = bruit(m / 300.0 + vec2(0.004, -0.003) * t, 300.0);
    battement = sin(t * 0.85 + w.r * 14.0);
    dep += (w.ra - 0.5) * mucus * min(1.6, 3.0 * px) * (0.6 + 0.4 * battement);
  }

  vec3 c;
  if (uMer != 0 && eau > 0.0) {
    // Sable mouvant, lave ou boue : la matière s'écoule. Deux copies décalées d'un demi-cycle se relaient : rien ne saute.
    vec2 e = vec2(bruit(m / 600.0 + 0.13, 600.0).r, bruit(m / 600.0 + vec2(0.55, 0.29), 600.0).r) - 0.5;
    vec2 cours = vec2(e.y, -e.x) * 5.0 + VENT * 0.25;
    float duree = uMer == 1 ? 9.0 : uMer == 2 ? 14.0 : 26.0;
    float portee = (uMer == 1 ? 9.0 : uMer == 2 ? 8.0 : 5.0) * smoothstep(1.0, 16.0, rive) * eau * max(1.0, 1.1 * px);
    float decale = bruit(m / 300.0, 300.0).a;
    float p1 = fract(t / duree + decale), p2 = fract(p1 + 0.5);
    vec3 c1 = sol(dep - cours * (p1 - 0.5) * portee), c2 = sol(dep - cours * (p2 - 0.5) * portee);
    c = mix(c1, c2, abs(1.0 - 2.0 * p1));
  } else c = sol(dep);
  float lum = dot(c, LUMA);

  if (eau > 0.0) {
    if (uMer == 0) {
      // La houle prend la lumière du nord-ouest, comme le relief.
      float pente = dot(n, vec2(-0.62, -0.78));
      c *= 1.0 + pente * mix(0.13, 0.27, pres) * eau;
      // Des plaques de vent où la mer brille.
      float plaque = smoothstep(0.42, 0.72, bruit(m / vec2(1200.0, 1000.0) - VENT * t * 0.006, 1000.0).r);
      // Des facettes plus larges que la houle : des éclats doux, pas des échardes. Une mer sombre brille moins.
      vec2 lisse = mix(facette(a1, t, uNiveau.x + 1.9), facette(a2, t, uNiveau.y + 1.9), uOctave) * 2.0 * calme;
      vec3 nn = normalize(vec3(n * 0.55 + lisse * 1.5, 1.0));
      float eclat = pow(max(0.0, dot(nn, normalize(vec3(-0.42, -0.56, 1.0)))), 42.0);
      c += vec3(0.70, 0.88, 1.0) * eclat * (0.02 + 0.26 * plaque) * smoothstep(0.02, 0.22, lum) * mix(0.16, 1.0, smoothstep(0.9, 2.6, uEchelle)) * eau * calme;
      // Le fond clair danse sous l'eau peu profonde.
      float peu = smoothstep(0.24, 0.46, lum) * smoothstep(0.8, 2.0, uEchelle) * smoothstep(0.25, 0.60, large);
      if (peu > 0.0) {
        float cau = min(textureLod(uVagues, a2 * 2.0 + n * 0.012 + vec2(0.006, 0.004) * t, uNiveau.y + 1.0).a, textureLod(uVagues, a2 * 2.0 + 0.43 - vec2(0.005, 0.007) * t, uNiveau.y + 1.0).a);
        c += c * cau * peu * eau * 0.34;
      }
      // L'écume : des crêtes qui roulent vers le rivage et s'y défont.
      float lam = clamp(17.0 * px, 7.0, 34.0);
      float brise = bruit(m / 150.0 + vec2(0.01, -0.008) * t, 150.0).a;
      float cr = fract(rive / lam + t * 0.13 + bruit(m / 300.0, 300.0).r * 1.6);
      float crete = smoothstep(0.0, 0.10, cr) * exp(-cr * 4.5) * 1.5;
      float loin = rive / (lam * 1.35);
      float bord = exp(-loin * loin) * smoothstep(56.0, 24.0, rive) * smoothstep(0.35, 0.70, large);
      float mousse = crete * bord * smoothstep(0.30, 0.62, brise + 0.12);
      c = mix(c, vec3(0.88, 0.96, 0.98), clamp(mousse * mix(0.30, 0.95, pres), 0.0, 0.82) * eau);
    } else if (uMer == 1) {
      float pente = dot(n, vec2(-0.62, -0.78));
      c *= 1.0 + pente * 0.16 * eau;
    } else if (uMer == 2) {
      // La lave éclaire : ses veines respirent, les plus claires débordent.
      float chaud = smoothstep(0.22, 0.60, c.r - c.b * 0.6);
      float vit = 0.5 + 0.5 * sin(t * 0.7 + v.z * 11.0);
      c += vec3(1.0, 0.36, 0.06) * chaud * (0.05 + 0.24 * vit) * eau;
      c *= 1.0 + dot(n, vec2(-0.6, -0.8)) * 0.12 * eau;
    } else {
      float pente = dot(n, vec2(-0.62, -0.78));
      c *= 1.0 + pente * 0.10 * eau;
    }
  }
  if (vert > 0.01) {
    c *= 1.0 + vert * ((rafale - 0.30) * 0.30 + feuilles * (0.35 + 1.1 * rafale) * 0.55);
  }
  if (uForce > 0.0 && eau < 1.0) {
    // L'herbe suit aussi, plus discrètement.
    float herbe = smoothstep(0.03, 0.14, c.g - max(c.r, c.b)) * (1.0 - vert) * (1.0 - eau) * (1.0 - mucus);
    c *= 1.0 + herbe * (rafale - 0.35) * 0.16 * uForce;
  }
  if (mucus > 0.01) c *= 1.0 + mucus * battement * 0.09;

  // D1756, les marais : on n'y passe pas, et cela se voit. Une prairie noyée : des chenaux qui serpentent, du sable
  // mouillé, des touffes d'herbe en relief, aux couleurs de la planète. Sur celle des sables, du sable mouvant.
  if (uBourbe) {
    float brut = textureLod(uMarais, mu, 0.0).r;
    if (brut > 0.02) {
      float bord = textureLod(uBruit, m / 200.0, detail(200.0) + 1.5).r;
      float mar = smoothstep(0.10, 0.46, brut + (bord - 0.5) * 0.45) * (1.0 - smoothstep(0.15, 0.6, ma.r));
      if (mar > 0.005) {
        float l0 = dot(c, LUMA);
        if (uMer == 1) {
          float s = textureLod(uBruit, m / vec2(120.0, 125.0) + (bord - 0.5) * 0.3, detail(120.0) + 1.6).r;
          float onde = sin(s * 44.0 + t * 0.55);
          float fond = smoothstep(0.56, 0.72, s);
          c = mix(c, vec3(0.70, 0.45, 0.39) * (0.40 + l0 * 0.80) * (1.0 + onde * 0.085 * pres) * (1.0 - fond * 0.28), smoothstep(0.1, 0.7, mar) * 0.86);
        } else {
          const vec2 L = vec2(-0.6, -0.8);
          // Les chenaux suivent les lignes de niveau d'un bruit doux : ils serpentent et se rejoignent.
          vec2 mt = m + (vec2(textureLod(uBruit, m / 100.0 + 0.2, detail(100.0) + 1.8).r, textureLod(uBruit, m / 100.0 + 0.7, detail(100.0) + 1.8).r) - 0.5) * 18.0;
          float nA = textureLod(uBruit, mt / vec2(240.0, 250.0) + 0.11, detail(240.0) + 2.2).r;
          float nB = textureLod(uBruit, mt / vec2(120.0, 125.0) + 0.47, detail(120.0) + 1.8).r;
          float canal = min(abs(nA - 0.5) / 0.085, abs(nB - 0.5) / 0.045) + (1.0 - mar) * 1.1;
          // Le sable mouillé d'abord, plus sombre et plus froid.
          c = mix(c, mix(c, uVase, 0.45) * 0.80, mar * 0.85);
          // L'eau des chenaux : claire au bord, plus profonde au milieu ; elle frémit à peine.
          float mouille = (1.0 - smoothstep(0.80, 1.10, canal)) * smoothstep(0.42, 0.62, mar), profond = 1.0 - smoothstep(0.0, 0.85, canal);
          vec2 rid = (mix(textureLod(uVagues, a1 * 2.0 + t * vec2(0.010, 0.006), uNiveau.x + 1.6).xy, textureLod(uVagues, a2 * 2.0 + t * vec2(0.010, 0.006), uNiveau.y + 1.6).xy, uOctave) - 0.5) * 2.0;
          vec3 onde = mix(mix(c, min(uFlaque * 1.60, vec3(0.80)), 0.60), uFlaque * 1.10, profond) * (1.0 + 0.11 * dot(rid, L)) + vec3(0.05, 0.07, 0.07) * smoothstep(0.45, 0.65, bord);
          c = mix(c, onde, mouille);
          // Les touffes : boursouflées, éclairées du nord-ouest, serrées loin de l'eau, clairsemées sur ses bords.
          vec2 pen = VENT * rafale * sin(t * 1.4 + nB * 40.0) * 0.30;
          vec2 q = m + pen;
          float dense = clamp((canal - 0.9) * 0.55, 0.0, 0.36) - (1.0 - mar) * 0.55;
          float p0 = herbier(q), p1 = herbier(q + L * 0.9), p2 = herbier(q + L * 1.5);
          float touffe = smoothstep(0.50, 0.57, p0 * 0.62 + dense + 0.10);
          float voisine = smoothstep(0.50, 0.57, p2 * 0.62 + dense + 0.10);
          c *= 1.0 - voisine * (1.0 - touffe) * 0.34;
          float relief = clamp(0.52 + (p0 - p1) * 4.2, 0.0, 1.0);
          float varie = textureLod(uBruit, m / 60.0 + 0.6, detail(60.0) + 0.5).r;
          vec3 herbe = mix(uVase * 0.62, mix(uHerbe, uHerbe * vec3(1.12, 1.08, 0.86), smoothstep(0.40, 0.62, varie)), relief) * (0.88 + 0.34 * relief) * (1.0 + rafale * 0.10);
          c = mix(c, herbe, touffe);
        }
      }
    }
  }

  // Les ombres des nuages glissent sur tout ; les nuages eux-mêmes ne se voient que de haut.
  if (uPart > 0.0) {
    float seuil = 0.692 - 0.05 * uPart;
    float om = smoothstep(seuil - 0.01, seuil + 0.12, ciel(m + vec2(30.0, 44.0)));
    c *= 1.0 - om * mix(0.22, 0.34, uVoile) * uForce;
    if (uVoile > 0.0) {
      // Le bord s'effiloche, le cœur est dense ; la lumière du nord-ouest creuse les boursouflures.
      float brin = bruit((m - VENT * t * 4.6) / 240.0, 240.0).g - 0.5;
      float d = ciel(m) + brin * 0.070;
      float nu = smoothstep(seuil - 0.02, seuil + 0.13, d);
      if (nu > 0.0) {
        vec2 vers = m + vec2(-9.0, -12.0);
        float dl = ciel(vers) + (bruit((vers - VENT * t * 4.6) / 240.0, 240.0).g - 0.5) * 0.070;
        float relief = clamp(0.62 + (d - dl) * 9.0, 0.0, 1.0);
        vec3 nuee = uNuage * mix(vec3(0.46, 0.51, 0.60), vec3(0.98), relief);
        c = mix(c, nuee, nu * 0.66 * uVoile * uForce);
      }
    }
  }
  if (uOmbre.y * uOmbre.z > 0.0) {
    // Les sommets clairs gardent la lumière un peu plus longtemps que les vallées.
    float h = hauteur(mu) + smoothstep(0.50, 0.92, dot(c, LUMA)) * (1.0 - eau) * 0.10;
    float nuit = nuitA(h), or = couronne(h) * (1.0 - nuit * 0.6);
    // L'astre est déjà entamé : hors de l'ombre, le jour pâlit et tire vers l'argent.
    float pale = smoothstep(0.0, 0.7, uOmbre.y) * uOmbre.z;
    vec3 plein = c;
    vec3 jour = mix(c, mix(vec3(dot(c, LUMA)), c, 0.78) * vec3(0.86, 0.87, 0.90), pale);
    c = mix(jour, dansLOmbre(c) + vec3(0.006, 0.008, 0.020), nuit);
    c += plein * vec3(0.36, 0.27, 0.12) * or;
    if (nuit > 0.0) {
      // Le mucus luit dans le noir, ses filaments surtout.
      if (mucus > 0.01) c += max(plein - vec3(min(plein.r, min(plein.g, plein.b))), 0.0) * plein * mucus * nuit * (0.50 + 0.18 * battement);
      // La lave s'éclaire elle-même, et rougit ses rives.
      if (uMer == 2) {
        c = mix(c, plein, eau * nuit * 0.94);
        c += plein * vec3(1.5, 0.42, 0.08) * (textureLod(uMatiere, mu, 5.0).r * 0.8 + textureLod(uMatiere, mu, 3.0).r * 0.5) * (1.0 - eau) * nuit;
      }
    }
  }
  sortie = vec4(c, 1.0);
}`;
