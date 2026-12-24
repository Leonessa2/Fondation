// D1750 (vue Surface vivante) : le décor de la carte, animé d'une seule passe sur tout l'écran.
// Le terrain (les tuiles validées) est d'abord posé dans une image cachée ; ce programme la relit en la faisant onduler là
// où il y a de l'eau, de la forêt ou du mucus (carte des matières), et y passe la lumière : houle, éclats, écume, rafales,
// ombres des nuages. À vent nul, l'image est celle des tuiles, au point près.

import { NUIT_GLSL } from './nuit-gl';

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
uniform float uBourbe;

const vec2 MONDE = vec2(4800.0, 3000.0);
const vec2 VENT = vec2(0.90, 0.43);
const vec3 LUMA = vec3(0.299, 0.587, 0.114);
${NUIT_GLSL}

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

  // D1756, les marais (essai) : on n'y passe pas, et cela se voit. Une vase sombre, des flaques qui prennent le ciel, des roseaux
  // couchés par le vent, une brume basse. Sur la planète des sables, c'est du sable mouvant : il tourne et s'enfonce.
  if (uBourbe > 0.0) {
    float brut = textureLod(uMarais, mu, 0.0).r;
    if (brut > 0.05) {
      // Deux bruits doux : l'un dessine le contour, l'autre les mares.
      float bord = textureLod(uBruit, m / 200.0, detail(200.0) + 1.5).r, creux = textureLod(uBruit, m / vec2(96.0, 100.0) + 0.3, detail(96.0) + 0.6).r;
      float grain = bruit(m / vec2(48.0, 50.0) + 0.3, 48.0).a;
      float mar = smoothstep(0.17, 0.44, brut + (bord - 0.5) * 0.55) * (1.0 - smoothstep(0.15, 0.6, ma.r)) * uBourbe;
      if (mar > 0.01) {
        float l0 = dot(c, LUMA);
        if (uMer == 1) {
          // Du sable mouvant : des entonnoirs lents, à la teinte des mers de sable, qui tournent et s'enfoncent.
          float s = textureLod(uBruit, m / vec2(120.0, 125.0) + (bord - 0.5) * 0.3, detail(120.0) + 1.6).r;
          float onde = sin(s * 44.0 + t * 0.55);
          float fond = smoothstep(0.56, 0.72, s);
          c = mix(c, vec3(0.70, 0.45, 0.39) * (0.40 + l0 * 0.80) * (1.0 + onde * 0.085 * pres) * (1.0 - fond * 0.28), mar * 0.86);
        } else {
          // La vase, plus sombre et luisante que le sol sec, bosselée.
          vec3 vase = mix(vec3(l0), c, 0.65) * vec3(0.60, 0.57, 0.42) * (0.86 + (grain - 0.5) * 0.55);
          float flaque = smoothstep(0.485, 0.505, creux + (grain - 0.5) * 0.05);
          float fond = smoothstep(0.49, 0.62, creux);
          vec2 rid = (mix(textureLod(uVagues, a1 * 2.0 + t * vec2(0.010, 0.006), uNiveau.x + 1.6).xy, textureLod(uVagues, a2 * 2.0 + t * vec2(0.010, 0.006), uNiveau.y + 1.6).xy, uOctave) - 0.5) * 2.0;
          float miroir = clamp(0.44 + 0.20 * dot(rid, vec2(-0.6, -0.8)) + (bord - 0.5) * 1.3, 0.0, 1.0);
          vec3 stagne = mix(vec3(0.24, 0.27, 0.17), vec3(0.10, 0.17, 0.15), fond) + vec3(0.34, 0.42, 0.42) * miroir * miroir;
          // Une lisière de mousse vive borde l'eau.
          vase = mix(vase, vec3(0.36, 0.42, 0.15) * (0.55 + l0), smoothstep(0.440, 0.485, creux) * (1.0 - flaque) * 0.62);
          c = mix(c, mix(vase, stagne, flaque * 0.94), mar);
          // Les roseaux, de près : des touffes blondes au bord des mares, couchées par les rafales, avec leur ombre.
          float ici = mar * smoothstep(0.41, 0.46, creux) * (1.0 - smoothstep(0.50, 0.535, creux)) * smoothstep(1.0, 2.4, uEchelle);
          if (ici > 0.0) {
            vec2 pen = VENT * (0.4 + 2.2 * rafale) * sin(t * 1.3 + bord * 30.0) * 0.4;
            float touffe = smoothstep(0.60, 0.70, bruit((m + pen) / vec2(24.0, 25.0), 24.0).a);
            float ombre = smoothstep(0.60, 0.70, bruit((m + vec2(-0.7, -0.9)) / vec2(24.0, 25.0), 24.0).a);
            c *= 1.0 - ombre * ici * 0.38;
            c = mix(c, vec3(0.66, 0.60, 0.32) * (0.72 + 0.5 * rafale), touffe * ici * 0.85);
          }
          // La brume rase dérive lentement.
          float brume = smoothstep(0.46, 0.76, bruit(m / 300.0 - VENT * t * 0.010, 300.0).g * 0.7 + bruit(m / 150.0 - VENT * t * 0.016 + 0.4, 150.0).r * 0.3);
          c = mix(c, vec3(0.66, 0.72, 0.70), brume * mar * 0.26);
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
  if (uSoleil.y > 0.0) {
    // Les sommets clairs gardent le soleil un peu plus longtemps que les vallées.
    float h = soleil(mu) + smoothstep(0.50, 0.92, dot(c, LUMA)) * (1.0 - eau) * 0.13;
    float nuit = nuitA(h), soir = crepuscule(h);
    vec3 plein = c;
    c = mix(c * mix(vec3(1.0), vec3(1.22, 0.90, 0.66), soir * 0.62), sousLaLune(c) + vec3(0.004, 0.008, 0.020), nuit);
    c *= 1.0 - soir * (1.0 - nuit) * 0.10;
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
