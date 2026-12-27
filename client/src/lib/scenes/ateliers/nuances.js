// Les programmes de la carte graphique. Une seule matière générale (peinture usée, métal, néon, métal chaud, tapis…), une lampe
// principale qui porte ombre, des lampes locales, le reflet du hall sur chaque pièce, le reflet exact des machines au sol.
const TETE = `#version 300 es
precision highp float; precision highp int; precision highp sampler2D;
`;
const BRUIT = `
float hs(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
`;
// sommet commun : la pièce lit sa place dans une texture (quatre cases par pièce)
const PIECE = `
layout(location=0) in vec3 aP; layout(location=1) in vec4 aN; layout(location=2) in uvec4 aA;
uniform sampler2D uPc; uniform mat4 uVP;
void lire(out vec4 a, out vec4 b, out vec4 c, out vec4 d){ int k=int(aA.x); a=texelFetch(uPc,ivec2(0,k),0); b=texelFetch(uPc,ivec2(1,k),0); c=texelFetch(uPc,ivec2(2,k),0); d=texelFetch(uPc,ivec2(3,k),0); }
`;
export const V_OMBRE = TETE + PIECE + `void main(){ vec4 a,b,c,d; lire(a,b,c,d); gl_Position=uVP*vec4(mat3(a.xyz,b.xyz,c.xyz)*aP+d.xyz,1.); }`;
export const F_VIDE = TETE + `void main(){}`;
export const V_PRE = TETE + PIECE + `out vec3 vN; void main(){ vec4 a,b,c,d; lire(a,b,c,d); vN=mat3(cross(b.xyz,c.xyz),cross(c.xyz,a.xyz),cross(a.xyz,b.xyz))*aN.xyz; gl_Position=uVP*vec4(mat3(a.xyz,b.xyz,c.xyz)*aP+d.xyz,1.); }`;
export const F_PRE = TETE + `in vec3 vN; out vec4 o; void main(){ o=vec4(normalize(vN)*.5+.5,1.); }`;

export const V_PLEIN = TETE + `out vec2 v; void main(){ v=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2)); gl_Position=vec4(v*2.-1.,0.,1.); }`;

// occlusion de contact, courte portée (pas d'auréoles : D1219)
export const F_AO = TETE + BRUIT + `in vec2 v; out vec4 o; uniform sampler2D uZ, uN; uniform vec2 uRes; uniform vec3 uR, uU, uD; uniform vec4 uEch; uniform int uPas;
// uEch : largeur et hauteur du cadre, profondeur du champ, rayon (en unités)
void main(){
  float z=texture(uZ,v).r; if(z>=1.){ o=vec4(1.); return; }
  vec3 n0=texture(uN,v).xyz*2.-1., n=normalize(vec3(dot(n0,uR),dot(n0,uU),-dot(n0,uD)));
  float a0=hs(gl_FragCoord.xy)*6.2831, s=0.; int N=uPas; vec2 t=vec2(cos(a0),sin(a0)); const mat2 TO=mat2(-.7373684,.6754934,-.6754934,-.7373684);
  for(int i=0;i<N;i++){ float f=(float(i)+.5+.4*hs(gl_FragCoord.yx+float(i)))/float(N), r=sqrt(f)*uEch.w;
    vec2 d=t*r; t=TO*t; float z2=textureLod(uZ,v+d/uEch.xy,0.).r; vec3 q=vec3(d,(z-z2)*uEch.z); float l=length(q);
    s+=max(dot(q,n)-.012,0.)/(l*l+.0012)*l*smoothstep(uEch.w*1.6,uEch.w*.5,l); }
  o=vec4(clamp(1.-1.75*s/float(N),0.,1.)); }`;
export const F_AOFLOU = TETE + `in vec2 v; out vec4 o; uniform sampler2D uT, uZ; uniform vec2 uPx; uniform float uProf;
void main(){ float z=texture(uZ,v).r, s=0., p=0.; for(int i=-2;i<=2;i++) for(int j=-2;j<=2;j++){ vec2 q=v+vec2(i,j)*uPx; float w=exp(-float(i*i+j*j)*.18)*step(abs(texture(uZ,q).r-z)*uProf,.09); s+=texture(uT,q).r*w; p+=w; } o=vec4(s/max(p,.001)); }`;

const FLAQUES = `// nappes de lumière des projecteurs, projetées dans l'axe de la lampe principale
float flaques(vec3 p){ vec2 g=p.xz-uK.xz*(p.y/uK.y); float s=uFl[5].x, z=textureLod(uG,vec2(g.x*.058+.21,g.y*.010+.37),4.).r; z=.70+.52*smoothstep(.40,.58,z); for(int i=0;i<5;i++){ if(uFl[i].w<=0.) continue; vec2 d=(g-uFl[i].xy)*vec2(1.,1.25); s+=uFl[i].w*z*smoothstep(uFl[i].z,uFl[i].z*.30,length(d)); } return s; }
`;
// l'air du hall, en demi-taille : la place de chaque point se retrouve d'après le relief de la vue
export const F_AIR = (NL) => TETE + `in vec2 v; out vec4 o; uniform sampler2D uZ, uG; uniform vec3 uCi, uR, uU, uD, uK, uV; uniform vec3 uEch; uniform vec4 uLP[${NL}], uLC[${NL}], uFl[6]; uniform int uNL, uAir; uniform vec2 uBrume;
` + FLAQUES + `// la lumière prise dans l'air entre la pièce et l'œil : faisceaux de la lampe principale, lueur autour de ce qui brûle
vec3 air(vec3 p){
  vec3 s=vec3(0.); float L=clamp((4.4-p.y)/uV.y,0.,8.);
  if(uAir>0){ float j=.5, a=0.; for(int i=0;i<uAir;i++){ vec3 q=p+uV*((float(i)+j)/float(uAir)*L); a+=max(flaques(q)-uFl[5].x-.42,0.)*smoothstep(4.4,2.6,q.y); } s+=vec3(.62,.80,1.)*a/float(uAir)*L*uBrume.x; }
  for(int i=0;i<uNL;i++){ vec3 d=uLP[i].xyz-p; float b=dot(d,uV), h=sqrt(max(dot(d,d)-b*b,.0)+.05), e=h/uLP[i].w; if(e>=1.) continue; e=1.-e*e; s+=uLC[i].rgb*(atan((L-b)/h)+atan(b/h))/h*e*e*uBrume.y; }
  return s; }
void main(){ float z=(texture(uZ,v).r-.5)*uEch.z; o=vec4(air(uCi+uR*((v.x-.5)*uEch.x)+uU*((v.y-.5)*uEch.y)+uD*z),0.); }`;
export const F_COPIE = TETE + `in vec2 v; out vec4 o; uniform sampler2D uT; void main(){ o=vec4(texture(uT,v).rgb,0.); }`;

export const V_SCENE = TETE + PIECE + `
uniform mat4 uVL; uniform float uMir;
centroid out vec3 vP, vN, vO, vON; centroid out float vE; out vec3 vND; flat out ivec3 vM; flat out vec4 vQ; out vec3 vL;
void main(){ vec4 a,b,c,d; lire(a,b,c,d); vec3 w=mat3(a.xyz,b.xyz,c.xyz)*aP+d.xyz;
  vP=w; vN=mat3(cross(b.xyz,c.xyz),cross(c.xyz,a.xyz),cross(a.xyz,b.xyz))*aN.xyz; vND=normalize(vN); vO=aP; vON=aN.xyz; vE=float(aA.z)/255.; vM=ivec3(aA.y,aA.x,aA.w); vQ=vec4(a.w,b.w,c.w,d.w);
  vec4 l=uVL*vec4(w,1.); vL=l.xyz*.5+.5; gl_Position=uVP*vec4(w.x,uMir>.5?-w.y:w.y,w.z,1.); }`;

// douceur de l'ombre : des prises en tournesol, dont la place est écrite d'avance (bien moins cher que de la calculer à chaque point)
const PRISES = (n) => Array.from({ length: n }, (_, i) => { const f = Math.sqrt((i + 0.5) / n), a = i * 2.39996; return `s+=textureLod(uO,vec3(q.xy+vec2(${(Math.cos(a) * f).toFixed(6)},${(Math.sin(a) * f).toFixed(6)})*uOpx,q.z),0.);`; }).join('') + ` s*=${(1 / n).toFixed(8)};`;
/** Le programme d'une scène, réduit aux motifs dont elle se sert : sa compilation est l'essentiel de l'attente (1,4 s avec tous). */
export const F_SCENE = (NL, motifs) => { let garde = true; return SCENE(NL).split('\n').filter((l) => { if (l.startsWith('/*28*/')) return motifs.has(28); const m = l.match(/^  (?:else )?if\(mo==(\d+)\)/); if (m) garde = m[1] === '1' || motifs.has(+m[1]); else if (l.startsWith('  n=normalize(n+(vec3(h.r')) garde = true; return garde; }).join('\n'); };
const SCENE = (NL) => TETE + BRUIT + `
centroid in vec3 vP, vN, vO, vON; centroid in float vE; in vec3 vND; flat in ivec3 vM; flat in vec4 vQ; in vec3 vL; out vec4 o;
uniform vec4 uMB[72], uMP[72]; uniform vec3 uV, uK, uKC, uTeinte; uniform vec4 uLP[${NL}], uLC[${NL}], uFl[6]; uniform float uVoile, uMirH, uMir, uS, uLod, uNeonY, uNeonZ, uNeonF, uExt; uniform vec2 uRes;
uniform highp sampler2DShadow uO; uniform sampler2D uG, uAO, uSC, uSP, uRf; uniform vec4 uSol; uniform vec2 uOpx; uniform vec4 uBal, uBz; uniform int uTaps, uNL, uRefl; uniform vec3 uFroid;
const float PI=3.14159265;
float ombre(vec3 n){
  vec3 q=vL; float nl=dot(n,uK); q.z-=.0006+.0016*(1.-nl); if(q.x<0.||q.x>1.||q.y<0.||q.y>1.) return 1.;
  if(uTaps<2) return textureLod(uO,q,0.);
  float s=0.; if(uTaps==20){ ${PRISES(20)} } else if(uTaps==12){ ${PRISES(12)} } else { ${PRISES(6)} } return s; }
` + FLAQUES + `float bande(float x, float c, float h, float f){ return smoothstep(h+f,h-f,abs(x-c))*h/(h+f*.6); }
// le hall vu dans une pièce : rampes au plafond, bandeau de néon au mur du fond, sol éclairé par flaques
// et : de combien le reflet tourne d'un point au voisin ; un reflet plus fin qu'un point s'étale au lieu de scintiller
vec3 hall(vec3 p, vec3 r, float ru, float et){
  float f=.04+ru*ru*2.6; vec3 c=mix(vec3(.010,.013,.018),vec3(.040,.055,.075),smoothstep(-.5,.9,r.y));
  if(r.y>.04){ float t=(6.6-p.y)/r.y, fe=min(f+et*t,1.6); vec2 q=p.xz+r.xz*t; float k=smoothstep(.04,.2,r.y);
    float b=bande(mod(q.y+1.4,3.4),1.7,.16,fe), l=bande(mod(q.x+.6,4.2),2.1,1.7,fe*1.2); c+=vec3(.82,.92,1.)*5.5*b*l*k; }
  if(r.z<-.04){ float t=(uNeonZ-p.z)/r.z, y=p.y+r.y*t, x=p.x+r.x*t; if(t>0.){ c+=vec3(.55,.82,1.)*4.2*bande(y,uNeonY,.035,.02+f*.55*min(t,3.)*.5+et*t); c+=vec3(.05,.07,.10)*smoothstep(4.,1.5,y)*smoothstep(-.4,.4,y); } }
  if(r.y<-.04){ vec3 q=p-r*(p.y/r.y); c+=vec3(.050,.058,.070)*min(flaques(vec3(q.x,0.,q.z)),1.6); }
  if(r.z>.05){ vec2 q=p.xy+r.xy*(8.-p.z)/r.z; c+=vec3(.75,.86,1.)*1.1*bande(q.y,6.2,1.3,.2+f*2.+et*5.)*bande(q.x,-5.,4.,.4+f*2.); }
  return c; }
float ggx(float nh, float a2){ float d=nh*nh*(a2-1.)+1.; return a2/(PI*d*d); }
vec3 lampe(vec3 n, vec3 l, vec3 lc, vec3 dif, vec3 f0, float ru){
  float nl=max(dot(n,l),0.); if(nl<=0.) return vec3(0.); vec3 h=normalize(l+uV); float nh=max(dot(n,h),0.), nv=max(dot(n,uV),.05), a=max(ru*ru,.02), a2=a*a, k=(ru+1.)*(ru+1.)*.125;
  float x=1.-max(dot(h,uV),0.), x2=x*x; vec3 F=f0+(1.-f0)*(x2*x2*x); return (dif/PI*(1.-F)+F*ggx(nh,a2)*.25/((nv*(1.-k)+k)*(nl*(1.-k)+k)))*lc*nl; }
vec3 braise(float t){ t=clamp(t,0.,1.2); return vec3(1.,.055+.30*t*t,.006+.055*t*t*t*t)*(t*t*2.25); }
// les essences du Labo : bleu, vert, ambre, puis bleu ; entre deux, ce que donne leur mélange (turquoise, or, rubis)
vec3 essence(float w){ if(w>90.) return vec3(.10,.36,.50); w=mod(w,3.)*2.; vec3 E[7]=vec3[7](vec3(.04,.40,1.),vec3(.015,.72,.70),vec3(.03,.90,.27),vec3(1.,.50,.035),vec3(1.,.26,.02),vec3(1.,.022,.018),vec3(.04,.40,1.)); int i=int(w); return mix(E[i],E[i+1],w-float(i)); }
// dans une fiole ronde au fond et droite en haut : ce que l'œil traverse de liquide, qui tourne ; vQ : force, angle, niveau, essence
vec3 fiole(vec3 n, float R){
  vec3 d=refract(-uV,n,.80), C=essence(vQ.w), a=vec3(0.); float st=R*.155, tr=1., yl=vQ.z; vec3 p=vO+d*st*(.35+.3*hs(gl_FragCoord.xy));
  if(vO.y>yl+.001&&d.y<0.){ vec3 q=vO+d*((yl-vO.y)/d.y); float r=length(q.xz)/R; if(r<1.) a+=C*(.40+.9*smoothstep(.86,1.,r)); }
  for(int i=0;i<12;i++){ float r=length(p.xz), l=p.y>0.?R:sqrt(max(R*R-p.y*p.y,0.)); if(r<l&&p.y<yl){
      float t=vQ.y+1.9*(1.-r/R), c=cos(t), s=sin(t); vec2 q=mat2(c,-s,s,c)*p.xz; float g=textureLod(uG,q*(.42/R)+vec2(p.y*.30,p.y*.17),2.2).r, k=smoothstep(.40,.64,g), fd=.42+.58*smoothstep(-R,.4*R,p.y);
      a+=tr*C*fd*(.05+1.15*k*k+.60*exp(-r*r*7./(R*R)))*.30; tr*=.92-.14*k; }
    p+=d*st; }
  return a; }
vec4 grain(vec3 q, vec3 n, float k, float d){ vec3 w=abs(n); vec2 u=w.y>w.x&&w.y>w.z?q.xz:(w.x>w.z?q.zy:q.xy); return textureLod(uG,u*k+d,max(uLod+log2(k*512.),0.)); }
/*28*/ #define ONDE(i,n,p) sin(6.2831853*(i)*(n)/48.+(p))
/*28*/ #define HA(x,y) fract(sin((x)*12.9898+(y)*78.233)*43758.547)
/*28*/ float COT(float a,float i){ float m=mod(i,48.), s=a+1.; return abs(a-4.)<.5?.17+.07*ONDE(i,3.,1.)+.05*ONDE(i,11.,2.)+.03*ONDE(i,17.,0.)+.62*smoothstep(11.,21.,m)*(1.-smoothstep(24.,46.,m)):.50+.20*ONDE(i,1.,s*1.7)+.13*ONDE(i,3.,s*4.1)+.08*ONDE(i,7.,s*2.3)+.06*ONDE(i,13.,s*9.7)+.04*ONDE(i,19.,s*5.1); }
/*28*/ float PRI(float a,float i){ return floor(10.*pow(10.,1.5+1.9*HA(a,17.))*(.6+.8*COT(a,i)))*.1; }
/*28*/ float VAR(float a,float i){ return clamp((PRI(a,i)/PRI(a,i-4.)-1.)*100.,-99.,99.); }
/*28*/ vec3 ICO(vec3 f,float a,vec2 p){ vec2 k=vec2(100.,-100.)/2048., gx=dFdx(p)*k, gy=dFdy(p)*k; if(p.x<0.||p.y<0.||p.x>1.||p.y>1.) return f; vec2 c=a<15.5?vec2(mod(a,4.),floor(a*.25+.01))*100.:vec2(1648.+mod(a-16.,4.)*100.,floor((a-16.)*.25+.01)*100.); vec3 q=textureGrad(uSC,(c+vec2(p.x,1.-p.y)*100.)/2048.,gx,gy).rgb; return q*q; }
/*28*/ float NOM(vec2 p,float v,float n,float d,float fin){ vec2 k=vec2(50.,-100.)/2048., gx=dFdx(p)*k, gy=dFdy(p)*k; float c=floor(p.x), t=n+1.+d, g=-1.; if(p.y<.04||p.y>.97||c<0.||c>t) return 0.; v=floor(v*10.+.5)*.1+.0004;
/*28*/   if(c<n-.5){ float e=n-1.-c, q=floor(v*pow(10.,-e)); if(q>.5||e<.5) g=mod(q,10.); } else if(c<n+.5) g=10.; else if(c<t-.5) g=mod(floor(v*pow(10.,c-n)),10.); else g=fin;
/*28*/   if(g<0.) return 0.; return textureGrad(uSC,(vec2(1648.+mod(g,8.)*50.,200.+floor(g*.125+.01)*100.)+vec2(fract(p.x)*50.,(1.-p.y)*100.))/2048.,gx,gy).r; }
/*28*/ float FLE(vec2 p,float h){ vec2 q=p*2.-1.; q.y*=h>0.?1.:-1.; float e=fwidth(q.x)+fwidth(q.y); return smoothstep(e,-e,max(abs(q.x)-.5*(1.-q.y)*.95,abs(q.y)-.9)); }
void main(){
  if(uMir>.5){ if(vP.y<.004) discard; if(vP.y>=uMirH){ o=vec4(0.,0.,0.,1.); return; } } // le reflet s'éteint à cette hauteur
  int m=vM.x; vec4 B=uMB[m], Q=uMP[m]; vec3 n=normalize(vN), b=B.rgb, em=vec3(0.); float ru=B.a, me=Q.x, us=Q.y, ao=uMir>.5?1.:texture(uAO,gl_FragCoord.xy/uRes).r, refl=0.; int mo=int(Q.z+.5);
  float dec=vM.z>0?float(vM.z)*.137:float(vM.y)*.37; // deux pièces de même marque ont la même usure : la relève ne se voit pas
  vec4 g=grain(vO,vON,.42,dec), h=grain(vO,vON,2.1,dec*1.7);
  float bru=g.r*.62+h.g*.38;
  vec3 pr=vP;
  if(mo==1){ // le sol, peint d'avance
    vec2 u=(vP.xz-uSol.xy)/uSol.zw; vec4 c=texture(uSC,u), q=texture(uSP,u); vec2 px=1./vec2(textureSize(uSP,0));
    float hx=texture(uSP,u+vec2(px.x,0.)).g-q.g, hz=texture(uSP,u+vec2(0.,px.y)).g-q.g; n=normalize(vec3(-hx*1.6-(h.r-.5)*.05,1.,-hz*1.6-(h.g-.5)*.05));
    b=c.rgb*c.rgb*(.80+.36*g.r); vec4 l=textureLod(uG,vP.xz*.085+.37,1.); float mouille=smoothstep(.47,.66,l.r*.8+g.r*.2)*q.b; ru=clamp(q.r*(.82+.36*h.g)-mouille*.40,.06,1.); b*=1.-.26*mouille; me=.25; refl=1.-ru*.78; }
  else if(mo==2){ // peinture usée : éclats sur les arêtes et en pleine face, rouille autour, rayures, coulures, crasse
    if(vM.z>0) us*=.35; // une pièce marquée est un produit : il sort neuf
    vec4 p=grain(vO,vON,1.15,dec*.6+.21); float vx=smoothstep(.30,.60,us), zo=smoothstep(.46,.76,g.r), se=1.14-.60*zo-(h.g-.48)*.85-(h.r-.48)*.40, ta=p.r*.58+h.g*.30+h.r*.12;
    float ec=smoothstep(se,se+.07,vE)*us, ap=smoothstep(se-.18,se-.04,vE)*us, pl=smoothstep(.618,.634,ta)*vx, au=smoothstep(.575,.625,ta)*vx;
    float ra=smoothstep(.45,.75,h.b)*smoothstep(.46,.62,g.g)*us*.55; vec3 w=abs(vON); vec2 u=w.y>w.x&&w.y>w.z?vO.xz:(w.x>w.z?vO.zy:vO.xy); float co=textureLod(uG,vec2(u.x*2.6+dec,u.y*.16+dec),max(uLod+log2(2.6*512.),0.)).g; co=smoothstep(.56,.72,co)*vx*smoothstep(.40,.60,p.g);
    float cr=smoothstep(.40,.78,g.b*.5+g.r*.5)*.60*us; b*=.80+.40*bru; b=mix(b,b*1.18+.006,smoothstep(.55,.75,p.b)*.5*vx); b=mix(b,b*vec3(.42,.38,.35),cr); b=mix(b,b*vec3(.46,.36,.28),co*.55); ru=mix(ru,.75,max(cr,co*.7)*.6); b*=1.+.35*vE;
    ap=max(ap,max(pl,ra)); ec=max(max(ec,ra),pl*smoothstep(.44,.56,h.g*.5+p.a*.5)); b=mix(b,mix(b*.5,vec3(.115,.046,.018),.62),max(au*(1.-pl),0.)*.62); b=mix(b,b*.18+vec3(.030,.020,.014),ap*.85); b=mix(b,vec3(.27,.27,.28)*(.7+.6*h.g),ec); me=mix(me,1.,ec); ru=mix(ru+(h.g-.5)*.12,.36,ec); }
  else if(mo==3){ // métal nu : rayures, arêtes polies
    b*=.84+.30*g.r; float ry=h.b; ru=clamp(ru+(g.r-.5)*.24-ry*.08,.08,1.); b*=1.+.5*vE*us; ru=mix(ru,ru*.72,vE*us); b=mix(b,b*vec3(.55,.47,.40),smoothstep(.52,.80,g.r)*.6*us); }
  else if(mo==4){ // bandes de danger, dans le repère de la pièce
    float s=(vO.x+vO.y+vO.z)*Q.w, f=fract(s), e=Q.w*uExt; float j=smoothstep(0.,e,f)*smoothstep(.5+e,.5,f); float ec=smoothstep(1.34,1.42,vE*.8+bru); b=mix(vec3(.018),vec3(.58,.36,.02),j)*(.7+.5*bru); b=mix(b,vec3(.2),ec*us); ru=.55; }
  else if(mo==5){ em=B.rgb*Q.w*(vQ.x>0.?vQ.x:1.); b=vec3(.02); ru=.3; } // néon, voyant : force donnée par la pièce
  else if(mo==6){ // métal chaud : croûte sombre qui se fend, arêtes plus froides
    float t=vQ.x*(vQ.z>vQ.y?smoothstep(vQ.y,vQ.z,vO.x):1.), ref=1.-smoothstep(.12,.45,t), so=1.-smoothstep(.96,1.04,t); float ca=smoothstep(.44,.62,h.g*.55+g.g*.45)*so, fe=smoothstep(.055,.0,abs(h.r-.5))*smoothstep(.36,.60,g.g)*so; float tl=t*(1.-.17*vE)*(.95+.10*smoothstep(.3,.66,g.r))*(1.-.135*ca+.07*fe); b=mix(vec3(.05,.045,.045),uFroid*(.7+.5*bru),ref); me=ref; ru=mix(.80,.42,ref); em=braise(tl)*(1.-.34*ca+.35*fe)*(.66+.42*max(n.y,0.)+.16*max(n.z,0.)); }
  else if(mo==7){ // tapis à écailles : lames, chevrons en creux ; tout défile avec vQ.y
    b*=.75+.5*bru; if(vON.y>.6){ float x=vO.x-vQ.y, l=fract(x/.225), z=abs(vO.z)/max(vQ.z,.01); float el=max(.045,uExt*4.2), j=smoothstep(0.,el,l)*smoothstep(1.,1.-el,l); b*=mix(mix(.10,.55,1.-.045/el),1.,j); n=normalize(n+vec3((l<.5?-1.:1.)*(1.-smoothstep(.0,.13,min(l,1.-l)))*.55,0.,0.)); ru=mix(.9,ru+(h.g-.5)*.2-h.b*.12,j);
        float cs=fract((x+abs(vO.z)*.62)/.9), e=uExt/.9, ch=smoothstep(0.,e,cs)*smoothstep(.085+e,.085,cs)*step(z,.80)*step(.16,z); ch*=.35+.65*smoothstep(.30,.46,bru); b=mix(b,vec3(.30,.40,.46),ch*.45); me=mix(me,0.,ch*.8); } }
  else if(mo==8){ float x=vON.y>.6?vO.x*Q.w:(abs(vON.x)>.5?vO.z:vO.x)*Q.w, z=vON.y>.6?vO.z*Q.w:vO.y*Q.w; float f=min(smoothstep(0.,.18,fract(x))*smoothstep(1.,.82,fract(x))+0.,1.); b*=mix(.08,1.,f)*(.8+.4*bru); ru=mix(1.,ru,f); } // caillebotis, ouïes
  else if(mo==9){ // cordon de soudure : posé jusqu'à l'angle vQ.z, refroidit derrière la torche (vQ.x : chaleur)
    float a=atan(vO.z,vO.x); a=a<0.?a+2.*PI:a; if(a>vQ.z*2.*PI+.0001) discard; float t=vQ.x*exp(-max(vQ.z*2.*PI-a,0.)*1.1); b=vec3(.20,.18,.17)*(.6+.8*step(.45,fract(a*11.))); me=.8; ru=.45; em=braise(t*1.05); }
  else if(mo==10){ // écran : lignes qui défilent, faible
    float y=vO.y*46.; em=B.rgb*(.25+.75*step(.42,fract(y+floor(uS*2.)*.37))*step(hs(vec2(floor(y),float(vM.z)+floor(uS*.5))),.7))*Q.w; b=vec3(.01); ru=.12; }
  else if(mo==11){ // blindage usiné : anneaux fins de tournage sur le dessus
    float r=length(vO.xz); b*=.7+.5*bru; if(vON.y>.6) n=normalize(n+vec3(vO.x,0.,vO.z)/max(r,.02)*sin(r*230.)*.10*clamp(1.6-uExt*230./2.,0.,1.)); ru+=(h.g-.5)*.12-h.b*.1; b*=1.+.6*vE; }
  else if(mo==12){ // bobinage de cuivre : spires
    float f=fract((abs(vON.y)>.5?length(vO.xz):vO.y)*Q.w); b*=.45+.75*smoothstep(0.,.35,f)*smoothstep(1.,.65,f); ru=.34+.2*h.g; }
  else if(mo==13){ // bain de métal : plaques de croûte qui dérivent, veines claires ; vQ.y : rayon, vQ.z : coupe quand la poche penche
    if(vQ.w>.5&&vO.x<vQ.z) discard;
    vec2 u=vO.xz*.50+vec2(uS*.006,-uS*.004), w=(textureLod(uG,u*.8+uS*.0025,1.5).rg-.5)*.22; float p1=textureLod(uG,u+w,1.).r, p2=textureLod(uG,u*2.1-w*1.3+.3,0.).g, r=length(vO.xz)/max(vQ.y,.01);
    float cro=smoothstep(.47,.58,p1*.62+p2*.38), ve=smoothstep(.045,.0,abs(p1*.62+p2*.38-.468)); em=braise(vQ.x*(1.-.27*cro+.05*ve)*(1.-.20*smoothstep(.72,1.,r)))*(1.-.45*cro+.35*ve); b=vec3(.05); me=0.; ru=.45; n=normalize(n+vec3(p2-.5,0.,p1-.5)*.35); }
  else if(mo==14){ // jet : le front et la queue tombent (vQ.y, vQ.z), des filets glissent dessus
    if(vO.y<vQ.y&&vQ.y<8.) discard; if(vO.y>vQ.z) discard;
    float f=textureLod(uG,vec2((vQ.y<8.?atan(vO.z,vON.x*.05):vO.z*4.)*.12,(vQ.y<8.?vO.y:vO.x)*.35+uS*(vQ.y<8.?1.1:-.7)),1.).r; em=braise(vQ.x)*(.95+.9*smoothstep(.35,.65,f)); b=vec3(.02); ru=.4; }
  else if(mo==15){ // minerai : roche mate, grains de métal
    b*=.45+1.1*bru; float ec=smoothstep(.62,.70,h.r); b=mix(b,vec3(.42,.38,.33),ec*.55); me=ec*.7; ru=mix(ru,.32,ec); }
  else if(mo==24){ // plaine de cendre : gravier, plaques, bords brûlés mangés par le bruit (vE)
    vec4 f=grain(vO,vON,2.6,.3), p=grain(vO,vON,.45,.7); b*=(.50+.95*g.r)*(.70+.60*p.g); b=mix(b,b*vec3(1.25,.96,.78),smoothstep(.45,.62,p.r)*.7); b*=1.-.45*smoothstep(.55,.70,f.g); float br=smoothstep(.10,.50,vE+(f.r*.5+h.g*.5-.5)*1.3*min(1.,vE*4.)); b=mix(b,vec3(.017,.016,.016)*(.6+.9*f.r),br); ru=.92; n=normalize(n+(f.rgb-.5)*.55*vec3(1.,.3,1.)+(h.rgb-.5)*.45*vec3(1.,.3,1.)); }
  else if(mo==25){ // tôle râpée par les roches : poussière rousse, sillons clairs dans le sens de la descente
    vec4 f=grain(vO,vON,1.1,.3); float s1=textureLod(uG,vec2(vO.x*.10,vO.z*2.3+dec),max(uLod+log2(1200.),0.)).g, s2=textureLod(uG,vec2(vO.x*.22+.4,vO.z*5.1),max(uLod+log2(2600.),0.)).a, si=smoothstep(.50,.66,s1*.6+s2*.4); b*=.55+.70*f.r; b=mix(b,vec3(.150,.078,.050)*(.6+.8*g.r),smoothstep(.40,.62,f.g*.5+g.r*.5)*.72); me=mix(.35,1.,si); b=mix(b,vec3(.34,.33,.32)*(.7+.6*h.g),si*.62); ru=mix(.78,.40,si); n=normalize(n+vec3(0.,0.,(s2-.5)*.35)); }
  else if(mo==26){ // vis de forage : bords polis par la roche, poussière rousse vers l'âme ; vQ.x chaleur, de vQ.y (froid) à vQ.z (la pointe)
    float t=vQ.x*smoothstep(vQ.y,vQ.z,vO.x), ra=length(vO.yz); vec4 f=grain(vO,vON,1.6,.3); float po=smoothstep(.40,.60,f.r*.55+g.r*.45+.42*smoothstep(.80,.32,ra)-.16*smoothstep(.80,.92,ra)), ch=smoothstep(.10,.34,t); b*=.55+.7*f.g; b=mix(b,vec3(.120,.066,.044)*(.5+.9*g.r),po*.85); me=1.-.85*po; ru=mix(.36+.22*f.b,.86,po); ru=mix(ru,.80,ch); b=mix(b,vec3(.050,.040,.038),ch*.85); me*=1.-ch; float s=smoothstep(.38,.75,t); em=braise(t*(1.-.10*vE)*(.90+.16*f.r)*(1.-.10*po))*vec3(1.,.24+.76*s,.04+.96*s)*smoothstep(.10,.42,t)*mix(.42,1.,s)*(1.-.62*po*(1.-.5*s))*(.70+.35*max(n.y,0.)); }
  else if(mo==17){ // fiole d'essence ; vue de dessus, la surface du bain tourne en spirale
    em=fiole(n,Q.w)*vQ.x; if(vON.y>.95&&abs(vO.y)<.002){ float r=length(vO.xz)/Q.w, t=vQ.y+2.6*(1.-r), c=cos(t), s=sin(t); vec2 q=mat2(c,-s,s,c)*vO.xz; float g=textureLod(uG,q*.55,1.).r, f=textureLod(uG,q*1.7+.4,1.).g; em+=essence(vQ.w)*vQ.x*(.9*smoothstep(.50,.66,g*.7+f*.3)+.8*exp(-r*r*9.)); n=normalize(n+vec3(g-.5,0.,f-.5)*.5); }
    em*=.80+.20*max(dot(n,uV),0.); }
  else if(mo==19){ // filet d'essence qui tombe, entre les hauteurs vQ.y et vQ.z
    if(vP.y<vQ.y||vP.y>vQ.z) discard; float f=textureLod(uG,vec2(atan(vO.z,vO.x)*.16,vP.y*.30+uS),1.).r; em=essence(vQ.w)*vQ.x*(.7+1.5*smoothstep(.42,.62,f)); }
  else if(mo==20){ // peau de légume : teinte inégale, taches, stries fines ; réglage : terre
    vec4 f=grain(vO,vON,5.5,dec*2.3); b*=.62+.75*g.r; b=mix(b,b*vec3(1.25,1.05,.55),smoothstep(.45,.70,g.b)*.6); b=mix(b,b*vec3(.40,.33,.28),smoothstep(.56,.72,f.r*.6+h.g*.4)*.75*Q.w); ru=clamp(ru+(f.g-.5)*.45,.22,.95); n=normalize(n+(f.rgb-.5)*.38); b+=b*.35*pow(1.-max(dot(n,uV),0.),2.); }
  else if(mo==21){ // chair coupée ; vE : du cœur (0) au bord (1)
    vec4 f=grain(vO,vON,7.,dec*2.3); float r=vE+(f.g-.5)*.10, k=Q.w; b*=.80+.40*f.r;
    if(k<.5){ b=mix(b*vec3(1.25,1.45,1.6),b,smoothstep(.34,.44,r)); b*=1.-.38*smoothstep(.07,.0,abs(r-.42)); b*=1.-.25*smoothstep(.86,1.,r); }
    else if(k<1.5){ float gel=smoothstep(.20,.30,r)*smoothstep(.78,.68,r)*smoothstep(.40,.50,h.r); b=mix(b*1.25,b*vec3(.62,.75,.5),gel); b=mix(b,vec3(.52,.36,.13),gel*smoothstep(.60,.66,f.b)); ru=mix(ru,.16,gel); }
    else if(k<2.5){ b=mix(b*vec3(1.1,1.05,1.2),b,smoothstep(.50,.62,r)); b=mix(b,b*vec3(.62,.72,.45),smoothstep(.10,.0,abs(r-.38))*smoothstep(.50,.60,f.b)); b=mix(b,b*vec3(.45,.62,.30),smoothstep(.84,1.,r)); }
    else { b=mix(b,b*vec3(.48,.38,.30),smoothstep(.62,.95,r)); }
    ru=clamp(ru+(f.a-.5)*.40,.14,.9); n=normalize(n+(f.rgb-.5)*.26); }
  else if(mo==22){ // ragoût : épais, inégal, herbes hachées et yeux de gras
    vec4 f=grain(vO,vON,3.4,.3), p=grain(vO,vON,9.,.7); b*=.55+.95*g.r; b=mix(b,b*vec3(1.6,1.5,1.2),smoothstep(.50,.68,h.b)*.7); float yeux=smoothstep(.60,.64,f.r)*smoothstep(.30,.55,g.g); b=mix(b,vec3(.42,.16,.022),yeux*.55); b=mix(b,vec3(.030,.055,.014),smoothstep(.70,.74,p.g)*.85); ru=mix(clamp(ru+(f.g-.5)*.5,.24,.8),.14,yeux); n=normalize(n+vec3(h.r-.5+.6*(f.r-.5),0.,h.g-.5+.6*(f.b-.5))*.55); }
  else if(mo==18){ // essence dans son verre : vQ.x force, vQ.yzw couleur
    float f=dot(n,uV); em=vQ.yzw*vQ.x*(.35+1.5*f*f*(.55+.9*h.r)); ru=.10; }
  else if(mo==23){ // bête de l'Essaim, morte : vE ombre d'origine, vQ.x feu (0 à 1), vQ.y lecture de l'arche
    vec4 f=grain(vO,vON,1.6,.3), p=grain(vO,vON,5.2,.7); float k=Q.w; b*=clamp(vE*2.5,.12,2.1);
    if(k>4.5&&k<5.5){ b*=.35+1.1*h.r+.5*(p.g-.5); n=normalize(n+(f.rgb-.5)*.7+(p.rgb-.5)*.8); ru=.95; em=braise(vQ.x*(.55+.9*smoothstep(.45,.62,f.r)))*smoothstep(.40,.62,f.g*.6+p.r*.4); }
    else {
      if(k<.5){ b=mix(b,b*vec3(1.7,1.25,1.2),smoothstep(.45,.70,f.r)); b*=1.-.55*smoothstep(.06,.0,abs(f.g-.50)); n=normalize(n+(f.rgb-.5)*.55); ru=.24+.3*p.g; }
      else if(k<1.5){ b*=.55+.9*f.r; b=mix(b,b*vec3(1.5,1.35,1.15),smoothstep(.52,.70,p.b)*.6); b*=1.-.5*smoothstep(.05,.0,abs(f.b-.47)); n=normalize(n+(f.rgb-.5)*.42+(p.rgb-.5)*.22); ru=clamp(.26+.55*(p.g-.3),.2,.7); }
      else if(k<2.5){ b*=.60+.75*f.g; b=mix(b,b*vec3(.45,.36,.30),smoothstep(.55,.72,h.r)*.8); n=normalize(n+(p.rgb-.5)*.25); }
      else if(k>5.5){ b*=.6+.8*f.r; b*=1.-.5*smoothstep(.05,.0,abs(f.g-.52)); n=normalize(n+(f.rgb-.5)*.4); }
      float gi=smoothstep(.50,.66,h.g*.6+p.a*.4)*max(n.y,0.)*(1.-smoothstep(0.,.06,vQ.x)); b=mix(b,vec3(.42,.50,.56),gi*.30); // givre du transport
      float ch=smoothstep(0.,.30,vQ.x+(f.r-.5)*.25); b=mix(b,vec3(.012,.011,.011),ch); ru=mix(ru,.85,ch); em+=braise(vQ.x>.001?.35+.75*vQ.x:0.)*smoothstep(.034,.0,abs(f.g*.7+p.r*.3-.50))*ch*(.25+1.1*smoothstep(.42,.60,f.r)); em+=braise(.75)*.55*ch*smoothstep(.62,.78,f.b+vQ.x*.12); em*=1.-vQ.w;
      float fr=1.-max(dot(n,uV),0.); em+=vec3(.10,.55,.95)*vQ.y*exp(-abs(vP.x-vQ.z)*5.5)*(.22+1.3*fr*fr)*(.55+.9*step(.5,fract(vP.x*26.))); }
  }
  else if(mo==27){ // salle de contrôle : image d'un écran (0 à 3, prise dans la planche du sol), couleur donnée par la pièce (8), tracé qui avance (9)
    float k=Q.w; b=vec3(.006); ru=.20; me=0.;
    if(k<4.5){ vec2 u=vec2(vO.x*.5+.5,.5-vO.y*.5); float i=floor(vQ.z); vec4 r=k<.5?vec4(2.,2.,2044.,736.):k<1.5?vec4(692.+mod(i,2.)*350.+fract(vQ.z)*42.,1056.+floor(i/2.)*220.,300.,188.):k<2.5?vec4(mod(i,3.)*683.+2.+fract(vQ.z)*206.,742.+floor(i/3.)*300.,470.,286.):i<107.5?vec4(1.+mod(i,18.)*113.,1501.+floor(i/18.)*68.,111.,66.):vec4(1403.+mod(i-108.,5.)*113.,1041.+floor((i-108.)/5.)*68.,111.,66.);
      vec3 q=texture(uSC,(r.xy+u*r.zw)/2048.).rgb; q*=q; if(k>2.5) q*=.80+.75*exp(-6.*fract(fract(vQ.z)-(mod(i,3.)<1.5?u.x:u.y))); ru=1.; em=mix(q,vec3(1.,.40,.09)*dot(q,vec3(.45,.75,.35))*1.5,vQ.y)*vQ.x; }
    else if(k<8.5) em=vQ.yzw*vQ.x;
    else { if(vE>vQ.y||vE<vQ.z) discard; em=B.rgb*vQ.x*(.22+.78*exp((vE-vQ.y)*5.)); } }
  else if(mo==29){ // le port en plein air : peinture qui part par plaques, rouille autour, coulures sous les joints, suie, rayures ; Q.y : combien, Q.w : taille des plaques
    float k=Q.w; vec4 a=grain(vO,vON,.16*k,dec), c=grain(vO,vON,.55*k,dec*1.3+.4); vec3 w=abs(vON); bool plat=w.y>w.x&&w.y>w.z; vec2 u=plat?vO.xz:(w.x>w.z?vO.zy:vO.xy);
    float z=smoothstep(.40,.64,a.r), ta=a.g*.42+c.r*.36+h.g*.22, s=mix(.640,.528,us*(.45+.55*z)), pl=smoothstep(s,s+.012,ta), bo=smoothstep(s-.050,s-.004,ta), se=1.02-.50*us*z-(c.g-.48)*.9-(h.g-.48)*.7, ar=smoothstep(se,se+.08,vE)*step(.02,us), ab=smoothstep(se-.22,se-.03,vE)*step(.02,us);
    float co=0.; if(!plat){ float l=max(uLod+log2(1.5*k*512.),0.); co=smoothstep(.47,.62,textureLod(uG,vec2(u.x*1.5*k+dec,u.y*.075*k+dec),l).g)*smoothstep(.30,.52,a.b); }
    float ra=smoothstep(.50,.74,c.b*.5+h.b*.5)*smoothstep(.44,.60,a.a), cr=smoothstep(.40,.66,a.b*.55+c.a*.45);
    b*=.74+.46*bru; b=mix(b,vec3(dot(b,vec3(.35,.45,.20)))*1.12,.22*us*c.a); b*=1.-.52*us*cr; b=mix(b,vec3(.120,.050,.021)*(.6+.8*h.r),min(1.,us*co*.95)); ru=mix(ru,.80,us*max(cr*.7,co));
    float r1=max(bo,ab), n1=max(pl,ar), ox=smoothstep(.40,.60,c.g*.55+h.a*.45); b=mix(b,vec3(.150,.060,.024)*(.55+.9*h.g),r1*.80); b=mix(b,mix(vec3(.25,.25,.26),vec3(.135,.056,.024),ox)*(.55+.8*h.g),n1); me=mix(me,.85*(1.-ox),n1); ru=mix(ru,mix(.38,.85,ox),n1); b=mix(b,b*1.5+.03,ra*us*.45*(1.-n1));
    n=normalize(n+(h.rgb-.5)*.16*n1); }
  else if(mo==28){ // Bourse : cours calculés, matériaux et entreprises. vQ = force, valeur (0 à 15 : matériaux, 16 à 23 : entreprises), défilement en bougies, mise en page
    float k=Q.w, a=vQ.y; vec2 u=vO.xy*.5+.5; if(k<.5) u=vec2(atan(vO.x,-vO.z)/1.706+.5,(vO.y-1.135)/.90); vec2 w=fwidth(u); b=vec3(.006); ru=k>5.5?.2:1.; me=0.; vec3 f=vec3(.003,.009,.020), VE=vec3(.03,.95,.40), RO=vec3(1.,.075,.05), BC=vec3(.80,.92,1.); float ti=floor(vQ.z*2.)*.5;
    if(k<.5){ // le grand écran : l'actif suivi, son prix, sa variation, les suivants ; dessous, ses bougies
      vec2 p=vec2(u.x*2.56,u.y-.765)/.235; float va=VAR(a,ti); vec3 t=va>=0.?VE:RO, h=vec3(.006,.018,.036);
      h=ICO(h,a,(p-vec2(.22,.08))/.84); h+=BC*NOM((p-vec2(1.22,.13))/vec2(.37,.74),PRI(a,ti),4.,1.,-1.); h+=t*FLE((p-vec2(3.62,.24))/.50,va); h+=t*NOM((p-vec2(4.25,.20))/vec2(.29,.60),abs(va),2.,1.,14.);
      float j=floor((p.x-6.05)/.93); if(j>=0.&&j<5.){ float e=a<15.5?mod(a+1.+j,16.):16.+mod(a-15.+j,8.), ve=VAR(e,ti); vec2 q=vec2(p.x-6.05-j*.93,p.y); h=ICO(h,e,(q-vec2(.10,.27))/.66); h+=(ve>=0.?VE:RO)*step(abs(q.x-.43),.33)*step(abs(q.y-.14),.05); }
      const float N=44.; vec2 c=vec2(u.x,u.y/.75); float sc=vQ.z, ic=floor(sc), pr=sc-ic, q=ic+smoothstep(0.,.30,pr)+.6-(1.-c.x)*N, wq=max(w.x*N,1e-4), i=floor(q), r=q-i-.5; float tete=step(i,ic+.5), y=(c.y-.16)/.80, wy=max(w.y/.60,1e-4);
      f+=vec3(.012,.040,.065)*(smoothstep(1.4*wy,0.,abs(fract(y*5.)-.5)/5.)+smoothstep(1.4*wq,0.,abs(mod(q,6.)-3.)));
      float vif=step(ic-.5,i), o1=COT(a,i), c1=mix(COT(a,i+1.),mix(o1,COT(a,i+1.),pr)+.035*sin(pr*15.7+a)*(1.-pr)*smoothstep(0.,.1,pr),vif), av=mix(1.,smoothstep(0.,.6,pr),vif), hi=max(o1,c1)+(.015+.05*HA(mod(i,48.),a+3.))*av, lo=min(o1,c1)-(.015+.05*HA(mod(i,48.),a+7.))*av, mi=(o1+c1)*.5, de=max(abs(c1-o1)*.5,.008); vec3 tc=c1>=o1?VE:RO;
      float co=smoothstep(.34+wq,.34-wq,abs(r))*smoothstep(de+wy,de-wy,abs(y-mi)), me2=smoothstep(.05+wq,.05-wq*.3,abs(r))*step(lo,y)*step(y,hi); f=mix(f,tc,max(co,me2*.85)*tete);
      float vo=(.03+.10*HA(mod(i,48.),a+11.)*(.5+6.*min(.10,abs(COT(a,i+1.)-o1)*.5)))*av; f=mix(f,tc*.35,smoothstep(.36+wq,.36-wq,abs(r))*step(c.y,vo)*tete);
      float m=0., m2=0.; for(int j=-2;j<3;j++){ m+=COT(a,q-3.0+float(j)*1.4)*.2; m2+=COT(a,q-2.9+float(j)*1.4)*.2; } float d=abs(y-m)/sqrt(1.+pow((m2-m)*10./wy*wq,2.)); f+=vec3(1.,.62,.16)*smoothstep(2.2*wy,.4*wy,d)*step(q,sc)*.9;
      float px=mix(COT(a,ic),COT(a,ic+1.),pr)+.035*sin(pr*15.7+a)*(1.-pr)*smoothstep(0.,.1,pr); f+=vec3(.45,.62,.75)*.5*smoothstep(1.3*wy,.2*wy,abs(y-px))*step(.5,fract(u.x*N*1.5));
      f=mix(f,h,step(.758,u.y)); f+=vec3(.05,.14,.20)*smoothstep(1.5*w.y,0.,abs(u.y-.758)); }
    else if(k<1.5){ // tableau de cotes : image, tracé, prix, sens. Mise en page = lignes + proportion / 10
      float n=floor(vQ.w), L=fract(vQ.w)*10.*n, y=(1.-u.y)*n, j=floor(y), e=a<15.5?mod(a+j,16.):16.+mod(a-16.+j,8.), va=VAR(e,ti); vec2 p=vec2(u.x*L,1.-y+j); vec3 t=va>=0.?VE:RO;
      f+=vec3(.004,.012,.020)*mod(j,2.)+t*.16*step(.72,HA(e,mod(ti*2.,96.)+5.))*(1.-fract(vQ.z*2.)); f=ICO(f,e,(p-vec2(.10,.08))/.84); f+=BC*NOM((p-vec2(L-2.62,.16))/vec2(.32,.68),PRI(e,ti),4.,1.,-1.); f+=t*FLE((p-vec2(L-.62,.24))/.50,va);
      float x0=1.12, x1=L-2.78, x=(p.x-x0)/(x1-x0); if(x1-x0>.6&&x>0.&&x<1.){ float q=vQ.z-(1.-x)*20., g=(COT(e,q+.4)-COT(e,q-.4))*.75*20./(.8*(x1-x0)), yy=.12+.76*COT(e,q), wy=w.y*n; f+=t*(smoothstep(2.4*wy,.5*wy,abs(p.y-yy)/sqrt(1.+g*g))+.12*step(p.y,yy)*step(.06,p.y)); } }
    else if(k<2.5){ // tuiles : image et variation. Mise en page = colonnes + proportion / 10, sur deux rangs
      float n=floor(vQ.w), L=fract(vQ.w)*20./n; vec2 c=vec2(u.x*n,(1.-u.y)*2.), i=floor(c), p=vec2((c.x-i.x)*L,1.-c.y+i.y); float e=a+i.x+i.y*n; e=a<15.5?mod(e,16.):16.+mod(e-16.,8.); float va=VAR(e,ti); vec3 t=va>=0.?VE:RO; float bo=min(min(p.x,L-p.x),min(p.y,1.-p.y)); f=mix(f,t*(.05+.012*min(abs(va),30.)),smoothstep(.02,.035,bo)); f=ICO(f,e,(p-vec2((L-.50)*.5,.41))/.50); f+=BC*NOM((p-vec2((L-.80)*.5,.09))/vec2(.16,.27),abs(va),2.,1.,14.); }
    else if(k<3.5){ // fiche : une valeur, son prix, sa courbe
      float L=vQ.w; vec2 p=vec2(u.x*L,u.y-.68)/.32; float va=VAR(a,ti); vec3 t=va>=0.?VE:RO; f=ICO(f,a,(p-vec2(.15,.06))/.86); f+=BC*NOM((p-vec2(1.12,.20))/vec2(.33,.62),PRI(a,ti),4.,1.,-1.); f+=t*FLE((p-vec2(3.22,.26))/.52,va);
      f+=vec3(.012,.040,.065)*step(u.y,.66)*smoothstep(1.4*w.y,0.,abs(fract(u.y*6.)-.5)/6.); float q=vQ.z-(1.-u.x)*30., yy=.05+.58*COT(a,q), g=(COT(a,q+.4)-COT(a,q-.4))*.725*30.*w.x/w.y; f+=t*(smoothstep(2.6*w.y,.6*w.y,abs(u.y-yy)/sqrt(1.+g*g))+.22*step(u.y,yy)*exp((u.y-yy)*5.)); }
    else if(k<5.5){ // ruban : les cotes défilent d'un écran à l'autre. Mise en page = rang de l'écran
      float nb=a<15.5?16.:8., X=u.x+vQ.w+vQ.z*nb/48., i=floor(X), e=a+mod(i,nb), va=VAR(e,ti); vec2 p=vec2((X-i)*1.81,u.y); vec3 t=va>=0.?VE:RO; f+=vec3(.05,.14,.20)*smoothstep(.02,.0,p.x); f=ICO(f,e,(p-vec2(.09,.20))/.60); f+=BC*NOM((p-vec2(.76,.50))/vec2(.165,.33),PRI(e,ti),4.,1.,-1.); f+=t*FLE((p-vec2(.80,.19))/.24,va); f+=t*NOM((p-vec2(1.10,.17))/vec2(.13,.26),abs(va),2.,1.,14.); }
    else { vec2 p=vP.xz*15., a=mod(p,vec2(1.,1.732))-vec2(.5,.866), c=mod(p+vec2(.5,.866),vec2(1.,1.732))-vec2(.5,.866), g2=dot(a,a)<dot(c,c)?a:c; g2=abs(g2); float h2=max(g2.x,dot(g2,vec2(.5,.866))), e=fwidth(p.x)+fwidth(p.y); f=mix(vec3(.62,.86,1.),vec3(.10,.34,.46),smoothstep(.36-e*.5,.42+e*.5,h2)*(1.-min(e*.8,.7))); }
    em=f*vQ.x;  if(k>5.5){ float sa=smoothstep(.34,.70,g.r*.65+h.g*.35), ry=smoothstep(.62,.72,h.b); em*=mix(vec3(1.),vec3(.16,.12,.08),sa*.92)*(1.-.45*ry); } }
  n=normalize(n+(vec3(h.r,h.g,h.a)-.5)*(.012+.075*ru)*(mo==5||mo>15?0.:1.)); // néon et verre restent lisses
  if(uMir<.5&&dot(n,uV)<0.&&mo!=1) n=normalize(n-uV*dot(n,uV)*1.02);
  // crasse au pied des machines
  if(mo!=1&&mo!=5&&mo!=6&&mo<13){ float pied=smoothstep(.34,.0,vP.y)*(.35+.65*g.r)*.6; b*=1.-pied; ru=mix(ru,.85,pied*.6); }
  float et; { vec3 dx=dFdx(vND), dy=dFdy(vND); float va=.5*(dot(dx,dx)+dot(dy,dy)); et=1.6*sqrt(va)+(mo==1?.075:.014+.085*ru); float a2=ru*ru*ru*ru; ru=sqrt(sqrt(min(a2+min(va,.22),1.))); }
  vec3 f0=mix(vec3(.045),b,me), dif=b*(1.-me); float nv=max(dot(n,uV),.02);
  float om=dot(n,uK)>0.?ombre(n):0., nap=flaques(vP); vec3 c=lampe(n,uK,uKC*om*nap,dif,f0,ru);
  // contre-jour froid du fond, lumière d'ambiance
  c+=lampe(n,normalize(vec3(.35,.55,-.80)),vec3(.42,.62,.85)*.95*(.4+.6*ao),dif,f0,ru);
  vec3 amb=mix(vec3(.040,.040,.048),vec3(.105,.135,.175),n.y*.5+.5)+vec3(.030,.042,.055)*max(n.z,0.); c+=dif*amb*ao*(.55+.45*min(nap,1.4))*1.15;
  vec3 oc=vec3(ao);
  { float rl=max(ru,.36), al=max(rl*rl,.02), a2=al*al, k=(rl+1.)*(rl+1.)*.125, nl1=1.-k, gv=max(dot(n,uV),.05)*nl1+k, al1=mix(ao,1.,.35); vec3 d1=dif/PI;
  for(int i=0;i<uNL;i++){ vec3 d=uLP[i].xyz-vP; float q=dot(d,d), r2=uLP[i].w*uLP[i].w; if(q>r2) continue; vec3 l=d*inversesqrt(q); float nl=dot(n,l); if(nl<=0.) continue; float w=1.-q/r2; vec3 h=normalize(l+uV); float nh=max(dot(n,h),0.), x=1.-max(dot(h,uV),0.), x2=x*x, e=nh*nh*(a2-1.)+1.;
    vec3 F=f0+(1.-f0)*(x2*x2*x); c+=(d1*(1.-F)+F*(a2*.25/(PI*e*e*gv*(nl*nl1+k))))*uLC[i].rgb*(w*w/(q+.06)*al1*nl); } }
  // le bandeau de néon du mur : une ligne de lumière, donc en 1/distance
  { vec2 d=vec2(uNeonY-vP.y,uNeonZ+.10-vP.z); float q=length(d); vec3 l=vec3(0.,d/max(q,.001)); c+=(dif*(max(dot(n,l),0.)*.8+.2)+f0*.10)*vec3(.55,.80,1.)*uNeonF*ao/(q+.22)*smoothstep(3.4,.4,q); }
  vec3 r=reflect(-uV,n), Fr=f0+(max(vec3(1.-ru),f0)-f0)*pow(1.-nv,5.);
  vec3 spe=hall(vP,r,mo==1?max(ru,.3):ru,et); if(refl>0.&&uRefl==1){ vec4 q=textureLod(uRf,gl_FragCoord.xy/uRes+n.xz*vec2(.035,.05),ru*ru*6.5); float f=.10+.90*pow(1.-nv,4.); c+=q.rgb*refl*refl*mix(.16,.55,f)*mix(vec3(1.),b*4.,.25); spe*=.55; }
  c+=spe*Fr*mix(.25,1.,ao)*(.35+.65*ao);
  // le trait de lumière du scanner suit le relief de la pièce
  if(uBal.w>0.&&vP.y>uBz.x&&vP.y<uBz.y){ float t=abs(dot(vP.xz,uBal.xy)-uBal.z); if(t<.16&&abs(dot(vP.xz,vec2(-uBal.y,uBal.x))-uBz.z)<uBz.w) em+=vec3(.3,.85,1.)*(5.*smoothstep(.022+uExt,.004,t)+.5*smoothstep(.16,0.,t))*uBal.w; }
  if(uMir>.5&&mo==5&&B.g<.2) em*=.08; // les petits voyants rouges ne font pas de point perdu au sol
  c+=em;
  // l'air du hall : un voile froid qui gagne avec la profondeur
  float br=smoothstep(-1.2,-6.5,vP.z)*.75+smoothstep(-1.0,-3.0,vP.z)*.10; c=mix(c,uTeinte,br*uVoile*(mo==5?.35:1.));
  if(uMir>.5){ o=vec4(min(c,vec3(12.))*smoothstep(uMirH,.0,vP.y),1.); return; }
  float l=max(c.r,max(c.g,c.b)); o=vec4(c/(1.+l),1.); }`;

// le paysage d'une scène d'extérieur (D1255) : l'image est donnée telle qu'on doit la voir, on défait d'avance le tirage final ; la brume y glisse à peine
export const F_DECOR = TETE + `in vec2 v; out vec4 o; uniform sampler2D uT, uG; uniform float uTps, uExpo;
void main(){ vec2 u=vec2(v.x,1.-v.y); float bas=smoothstep(.62,.34,v.y); vec2 w=texture(uG,vec2(v.x*1.1-uTps*.0016,v.y*2.6)).rg-.5; vec3 c=pow(texture(uT,u+w*bas*vec2(.004,.010)).rgb,vec3(2.2)); c*=1.+bas*.55*(texture(uG,vec2(v.x*.55-uTps*.0011,v.y*1.9+.3)).r-.5); c=min(c,.90);
  vec3 A=2.43*c-2.51, B=.59*c-.03, x=(-B-sqrt(max(B*B-.56*A*c,0.)))/(2.*A); vec2 q=(v-.5)*vec2(1.,.8); x=max(x,0.)/uExpo/(1.-1.06*dot(q,q)); float l=max(x.r,max(x.g,x.b)); o=vec4(x/(1.+l),1.); }`;

export const F_DECODE = TETE + `in vec2 v; out vec4 o; uniform sampler2D uT; void main(){ vec3 c=texture(uT,v).rgb; float l=max(c.r,max(c.g,c.b)); o=vec4(c/max(1.-l,.02),1.); }`;

// étincelles : trajectoire calculée d'après l'âge, deux rebonds ; tout tient dans un tampon fixe, la boucle se referme seule
export const V_ETINCELLE = TETE + `layout(location=0) in vec4 a0; layout(location=1) in vec4 a1; layout(location=2) in vec4 a2; uniform mat4 uVP; uniform float uS, uT, uEp; uniform vec3 uR, uU; out vec3 vC; out vec2 vU;
vec3 ou(float t, out vec3 v){ vec3 p=a0.xyz; v=a1.xyz; const float G=9.8; for(int i=0;i<3;i++){ float dy=max(p.y-a2.x,0.), th=(v.y+sqrt(max(v.y*v.y+2.*G*dy,0.)))/G; if(t<th||i==2){ if(i==2) t=min(t,th); p+=v*t; p.y-=.5*G*t*t; v.y-=G*t; break; } p+=v*th; p.y=a2.x+.004; v.y=(G*th-v.y)*.34; v.xz*=.55; t-=th; } return p; }
void main(){ float age=mod(uS-a0.w,uT), k=age/a1.w; vU=vec2(float(gl_VertexID&1),float(gl_VertexID>>1)); if(k>=1.){ gl_Position=vec4(2.,2.,2.,1.); vC=vec3(0.); return; }
  vec3 v,w,p=ou(age,v), q=ou(max(age-a2.y,0.),w); vec2 d=vec2(dot(p-q,uR),dot(p-q,uU)); float l=length(d); vec2 t=l>1e-4?d/l:vec2(1.,0.); vec3 T=uR*t.x+uU*t.y, N=-uR*t.y+uU*t.x; float e=uEp*a2.z*(1.-.6*k);
  vec3 x=mix(q-T*e,p+T*e,vU.x)+N*e*(vU.y*2.-1.); gl_Position=uVP*vec4(x,1.); float c=1.-k; vC=mix(vec3(1.,.20,.03),vec3(1.,.72,.36),c*c)*(1.2+13.*c*c)*a2.w; }`;
export const F_ETINCELLE = TETE + `in vec3 vC; in vec2 vU; out vec4 o; void main(){ float y=1.-abs(vU.y*2.-1.); o=vec4(vC*y*mix(.15,1.,vU.x),0.); }`;

// fumée et vapeur : bouffées tournées vers la caméra, bords mangés par le bruit, éclairées par ce qui brûle dessous
export const V_FUMEE = TETE + `layout(location=0) in vec4 a0; layout(location=1) in vec4 a1; layout(location=2) in vec4 a2; layout(location=3) in vec4 a3; uniform mat4 uVP; uniform float uS, uT; uniform vec3 uR, uU, uD; out vec2 vU; out vec4 vC; out float vK, vG, vZ;
void main(){ float age=mod(uS-a0.w,uT), k=age/a1.w; vU=vec2(float(gl_VertexID&1),float(gl_VertexID>>1))*2.-1.; if(k>=1.){ gl_Position=vec4(2.,2.,2.,1.); return; }
  float f=1.-exp(-age*a2.w); vec3 p=a0.xyz+a1.xyz*f/a2.w; p.y+=a2.z*age; float r=a2.x+(a2.y-a2.x)*sqrt(k), an=a3.w*6.28+age*(.5-a3.w); vec2 q=mat2(cos(an),sin(an),-sin(an),cos(an))*vU;
  vec4 c=uVP*vec4(p+uR*q.x*r+uU*q.y*r,1.); gl_Position=c; vZ=c.z*.5+.5; vK=k; vG=a3.w; vC=vec4(a3.rgb,smoothstep(0.,.10,k)*pow(1.-k,1.5)); }`;
export const F_FUMEE = TETE + `in vec2 vU; in vec4 vC; in float vK, vG, vZ; out vec4 o; uniform sampler2D uG, uZ; uniform vec2 uRes; uniform float uProf, uBord; void main(){ float d=length(vU); if(d>1.) discard; vec4 g=texture(uG,vU*.17+vG*7.3+vec2(0.,-vK*.05)), h=texture(uG,vU*.41+vG*3.1); float b=g.r*.65+h.r*.35;
  float a=smoothstep(1.,.15,d+(.5-b)*1.1)*smoothstep(.22,.62,b+(1.-d)*.35); a*=vC.a*clamp((texture(uZ,gl_FragCoord.xy/uRes).r-vZ)*uProf*4.,0.,1.)*(1.-uBord*smoothstep(.45,1.,d)); o=vec4(vC.rgb*a*(.6+.8*b),a*.55); }`;

// lueurs : halos, éclairs de bouche, traits de lumière ; liste refaite à chaque image
export const V_LUEUR = TETE + `layout(location=0) in vec4 a0; layout(location=1) in vec4 a1; layout(location=2) in vec4 a2; uniform mat4 uVP; uniform vec3 uR, uU; out vec2 vU; flat out vec4 vC; flat out float vI; out float vZ;
void main(){ vI=fract(a0.x*1.37+a0.z*2.11); vU=vec2(float(gl_VertexID&1),float(gl_VertexID>>1))*2.-1.; vec3 x; if(a2.w>1.5){ vec3 d=a1.xyz-a0.xyz; vec2 t=vec2(dot(d,uR),dot(d,uU)); t/=max(length(t),1e-4); vec3 N=-uR*t.y+uU*t.x; x=mix(a0.xyz,a1.xyz,vU.x*.5+.5)+N*vU.y*a0.w; } else x=a0.xyz+(uR*vU.x+uU*vU.y)*a0.w;
  vec4 c=uVP*vec4(x,1.); gl_Position=c; vZ=c.z*.5+.5; vC=vec4(a2.rgb,a2.w+a1.w*.0); }`;
export const F_LUEUR = TETE + `in vec2 vU; flat in vec4 vC; flat in float vI; in float vZ; out vec4 o; uniform sampler2D uG; uniform float uB; uniform sampler2D uZ; uniform vec2 uRes; uniform float uProf; void main(){ float a; int k=int(vC.w+.1); if(k==2){ float y=1.-abs(vU.y); a=y*y; } else if(k==3){ float y=1.-vU.y*vU.y; a=y*y*(.5-.5*vU.x)*.6; }
  else if(k==4){ float u=vU.x*.5+.5, n=texture(uG,vec2(vU.y*.10+vI*3.,u*.16-uB*3.)).r, m=texture(uG,vec2(vU.y*.24+vI*5.,u*.42-uB*7.)).g; float y=vU.y+(n-.5)*2.6*u, w=mix(.62,.10,u*u)+.10*sin(u*3.1); float f=1.-abs(y)/w+(m-.5)*1.1-u*u*.55; a=smoothstep(0.,.75,f)*smoothstep(0.,.10,u)*smoothstep(1.,.75,u); vec3 q=mix(vec3(1.,.13,.012),vec3(1.,.62,.20),smoothstep(.35,1.1,f)*(1.-u*.6)); a*=clamp((texture(uZ,gl_FragCoord.xy/uRes).r-vZ)*uProf*5.+.6,0.,1.); o=vec4(vC.rgb*q*a,0.); return; }
  else if(k==5){ // lance à flammes : étroite et bleutée à la buse, elle s'ouvre, roule et s'effiloche
    float u=vU.x*.5+.5, n=texture(uG,vec2(vU.y*.13+vI*3.,u*.26-uB*34.)).r, m=texture(uG,vec2(vU.y*.30+vI*5.,u*.70-uB*88.)).g; float y=vU.y+(n-.5)*1.3*u, w=.10+.64*pow(u,.8), f=1.-abs(y)/w+(m-.5)*2.3*(.25+u)+(n-.5)*.9*u; a=smoothstep(0.,.45,f)*smoothstep(0.,.015,u)*smoothstep(1.,.70,u+(n-.5)*.5);
    float c=smoothstep(.55,1.50,f)*(1.-u*.65); vec3 q=mix(vec3(1.,.15,.012),vec3(1.,.40,.060),smoothstep(.05,.70,f)); q=mix(q,vec3(1.,.80,.40),c); q=mix(vec3(.35,.55,1.),q,smoothstep(.02,.16,u)); a*=clamp((texture(uZ,gl_FragCoord.xy/uRes).r-vZ)*uProf*5.+.6,0.,1.); o=vec4(vC.rgb*q*a,a*.88*min(1.,vC.r)); return; }
  else if(k==6){ // grand feu vif : la flamme k = 4, plus large et bien plus rapide
    float u=vU.x*.5+.5, n=texture(uG,vec2(vU.y*.12+vI*3.,u*.18-uB*11.)).r, m=texture(uG,vec2(vU.y*.26+vI*5.,u*.44-uB*31.)).g; float y=vU.y+(n-.5)*2.2*u, w=mix(.66,.14,u*u)+.12*sin(u*3.1), f=1.-abs(y)/w+(m-.5)*1.4-u*u*.6; a=smoothstep(0.,.6,f)*smoothstep(0.,.10,u)*smoothstep(1.,.72,u); vec3 q=mix(vec3(1.,.13,.012),vec3(1.,.52,.13),smoothstep(.35,1.25,f)*(1.-u*.6)); a*=clamp((texture(uZ,gl_FragCoord.xy/uRes).r-vZ)*uProf*5.+.6,0.,1.); o=vec4(vC.rgb*q*a,a*.70*min(1.,vC.r)); return; }
  else { float d=length(vU); if(d>1.) discard; a=pow(1.-d,2.6); if(k==1){ float an=atan(vU.y,vU.x); a+=pow(1.-d,1.6)*pow(abs(cos(an*3.)),14.)*.35; } }
  a*=clamp((texture(uZ,gl_FragCoord.xy/uRes).r-vZ)*uProf*5.+.6,0.,1.); o=vec4(vC.rgb*a,0.); }`;

export const F_BAISSE = TETE + `in vec2 v; out vec4 o; uniform sampler2D uT; uniform vec2 uPx; uniform float uSeuil; void main(){ vec3 c=texture(uT,v).rgb*.25; for(int i=0;i<4;i++){ vec2 d=vec2(float(i&1),float(i>>1))*2.-1.; c+=texture(uT,v+d*uPx*.75).rgb*.1875; } if(uSeuil>0.){ float l=max(c.r,max(c.g,c.b)); c*=smoothstep(uSeuil,uSeuil*3.,l); c=min(c,vec3(14.)); } o=vec4(c,1.); }`;
export const F_MONTE = TETE + `in vec2 v; out vec4 o; uniform sampler2D uT; uniform vec2 uPx; uniform float uF; void main(){ vec3 c=texture(uT,v).rgb*4.; for(int i=0;i<4;i++){ vec2 d=vec2(float(i&1),float(i>>1))*2.-1.; c+=texture(uT,v+d*uPx).rgb; } c+=2.*(texture(uT,v+vec2(uPx.x,0.)).rgb+texture(uT,v-vec2(uPx.x,0.)).rgb+texture(uT,v+vec2(0.,uPx.y)).rgb+texture(uT,v-vec2(0.,uPx.y)).rgb); o=vec4(c/16.*uF,1.); }`;

// étalonnage : air chaud qui tremble, halo, courbe de film, ombres froides et lumières chaudes, grain
export const F_FINAL = TETE + BRUIT + `in vec2 v; out vec4 o; uniform sampler2D uT, uH, uG; uniform vec2 uRes; uniform float uTps, uExpo; uniform vec4 uCh[4];
vec3 film(vec3 x){ return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.,1.); }
void main(){ vec2 u=v; for(int i=0;i<4;i++){ if(uCh[i].w<=0.) continue; vec2 d=(v-uCh[i].xy)*vec2(uRes.x/uRes.y,1.)/uCh[i].z; d.y*=d.y>0.?.42:1.6; float k=smoothstep(1.,.1,length(d)); if(k>0.){ vec2 w=texture(uG,v*vec2(3.4,1.)*1.3-vec2(0.,uTps*.22)).rg-.5; u+=w*k*uCh[i].w*vec2(1.,1.6)/uRes*3.; } }
  vec2 px=1./uRes; vec3 c=texture(uT,u).rgb, f=(texture(uT,u+vec2(px.x,0.)).rgb+texture(uT,u-vec2(px.x,0.)).rgb+texture(uT,u+vec2(0.,px.y)).rgb+texture(uT,u-vec2(0.,px.y)).rgb)*.25; c=max(c+clamp((c-f)*.28,-.05,.05),0.);
  c+=texture(uH,u).rgb*.62; c*=uExpo; vec2 q=(v-.5)*vec2(1.,.8); c*=1.-.85*dot(q,q)*1.25;
  c=film(c); float l=dot(c,vec3(.3,.59,.11)); c=mix(c,c*vec3(.90,1.,1.12),(1.-smoothstep(0.,.35,l))*.6); c=mix(c,c*vec3(1.05,1.,.93),smoothstep(.45,1.,l)*.5); c=mix(vec3(l),c,1.06);
  c=pow(c,vec3(1./2.2)); c+=(hs(gl_FragCoord.xy+fract(uTps)*311.)-.5)*.018; o=vec4(c,1.); }`;

/** La même chose avec une vraie perspective, pour les vues d'extérieur (D1255). `recul` : distance de l'œil au plan visé, où l'échelle reste celle du cadre.
 *  La carte garde la profondeur qu'il faut à la perspective ; tout ce qui la relit la ramène d'abord à une distance droite. */
export const PRES = 0.12, LOIN = 26;
export const enPerspective = (src, recul, prof, dedans = false) => { // `dedans` : une salle fermée garde les reflets et la fumée du hall
  const a = (-2 * PRES * LOIN) / (LOIN - PRES), b = 1 - a / LOIN, f = (x) => x.toFixed(7), droit = '(uZ,', change = (de, vers) => { if (!src.includes(de)) throw new Error('perspective : ' + de.slice(0, 60)); src = src.replaceAll(de, vers); };
  const aide = `
const float RC=${f(recul)}, PF=${f(prof)};
float DZ(float d){ return (${f(a)}/(d*2.-1.-(${f(b)}))-1.)*RC/PF+.5; }
float WZ(float z){ return 1.+(z-.5)*PF/RC; }
`;
  if (src.includes('sampler2D uZ')) src = src.replace(/texture(Lod)?\(uZ,([^;]*?)\)\.r/g, (m) => 'DZ(' + m + ')');
  if (src.includes('vZ=c.z*.5+.5')) change('vZ=c.z*.5+.5', 'vZ=(c.w-1.)*RC/PF+.5');
  if (src.includes('uniform vec4 uEch; uniform int uPas')) { change('vec3 n0=', 'float w1=WZ(z); vec3 n0='); change('v+d/uEch.xy', 'v+d/uEch.xy/w1'); change('vec3 q=vec3(d,(z-z2)*uEch.z);', 'vec2 vs=v+d/uEch.xy/w1; vec3 q=vec3(((vs-.5)*WZ(z2)-(v-.5)*w1)*uEch.xy,(z-z2)*uEch.z);'); }
  if (src.includes('uProf,.09)')) change('uProf,.09)', 'uProf,.09*WZ(z))');
  // la poussière prend la lumière : flanc chaud face au soleil bas, ventre froid, et la lueur des jets tant qu'elle est jeune
  if (!dedans && src.includes('out float vK, vG, vZ;')) { change('out float vK, vG, vZ;', 'out float vK, vG, vZ; out vec2 vQ;'); change('gl_Position=c; vZ=', 'vQ=q; gl_Position=c; vZ='); }
  if (!dedans && src.includes('in float vK, vG, vZ;')) {
    change('in float vK, vG, vZ;', 'in float vK, vG, vZ; in vec2 vQ;'); change('float a=smoothstep(1.,.15,d+(.5-b)*1.1)*smoothstep(.22,.62,b+(1.-d)*.35);', 'float a=smoothstep(1.,.35,d+(.5-b)*1.25)*smoothstep(.20,.55,b+(1.-d)*.35);');
    change('o=vec4(vC.rgb*a*(.6+.8*b),a*.55);', 'float l=dot(vQ,vec2(.80,.60))+(b-.5)*1.7; vec3 q=mix(vec3(.30,.33,.46),vec3(1.70,1.18,.80),smoothstep(-.75,.95,l)); q+=vec3(.35,.60,1.15)*exp(-vK*9.)*.9*step(vC.b,vC.r); o=vec4(vC.rgb*q*a,a*.50);');
  }
  if (/\buV\b/.test(src)) {
    src = src.replace(/\buV\b/g, 'VV').replace('uK, VV;', 'uK, uOeil; vec3 VV;').replace('uniform vec3 VV, uK', 'vec3 VV; uniform vec3 uOeil, uK');
    if (src.includes('vec3 air(vec3 p)')) { change('vec3 s=vec3(0.); float L=clamp((4.4-p.y)/VV.y,0.,8.);', 'VV=normalize(uOeil-p); vec3 s=vec3(0.); float L=clamp((4.4-p.y)/max(VV.y,.05),0.,8.);'); change('uR*((v.x-.5)*uEch.x)+uU*((v.y-.5)*uEch.y)', '(uR*((v.x-.5)*uEch.x)+uU*((v.y-.5)*uEch.y))*(1.+z/RC)'); }
    else {
      change('  int m=vM.x; vec4 B=', '  VV=normalize(uOeil-vP); int m=vM.x; vec4 B='); change('max(uLod+log2(k*512.),0.)', 'max(uLod-log2(gl_FragCoord.w)+log2(k*512.),0.)');
      // dehors, une pièce ne reflète plus le hall mais le ciel : clair à l'horizon, chaud du côté du soleil
      if (!dedans) change('vec3 hall(vec3 p, vec3 r, float ru, float et){', `vec3 hall(vec3 p, vec3 r, float ru, float et){ float az=dot(normalize(r.xz+1e-4),normalize(uK.xz))*.5+.5, f=.05+ru*.8; vec3 h=mix(vec3(.13,.15,.21),vec3(1.05,.52,.27),az*az*az); vec3 s=mix(h,vec3(.045,.080,.165),smoothstep(-.05,.35+f,r.y)); return mix(vec3(.040,.036,.038),s,smoothstep(-f,f*.6,r.y)); }
vec3 hallDedans(vec3 p, vec3 r, float ru, float et){`);
      // au sol mouillé, le reflet s'étale en longueur : vingt et une lectures pesées au lieu d'une, sinon les filets de lumière font des marches
      change('vec4 q=textureLod(uRf,gl_FragCoord.xy/uRes+n.xz*vec2(.035,.05),ru*ru*6.5);', 'vec4 q=vec4(0.); { vec2 uv=gl_FragCoord.xy/uRes+n.xz*vec2(.020,.05); float ps=0., et2=.55+1.1*ru; for(int i=-3;i<=3;i++) for(int j=-1;j<=1;j++){ float w=exp(-float(i*i)*.20-float(j*j)*.6); q+=w*min(textureLod(uRf,uv+vec2(float(j)*.0042,float(i)*.0170)*et2,1.4+ru*2.4),vec4(5.)); ps+=w; } q/=ps; }');
      src = src.replace(/  float br=smoothstep\(-1\.2.*\n/, () => '  { float lo=max(1./gl_FragCoord.w-.75,0.), br=1.-exp(-lo*uVoile); vec2 dv=normalize(-VV.xz); float az=max(dot(dv,normalize(uK.xz)),0.); c=mix(c,uTeinte' + (dedans ? '' : '+vec3(.34,.15,.06)*az*az') + ',br*(mo==5?.4:1.)); }\n');
    }
  }
  return src.replace(/(#version 300 es\n(?:precision .*\n)+)/, (m) => m + aide);
};
