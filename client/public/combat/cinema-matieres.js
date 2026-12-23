// D1466 : les matières fines du replay en 3D, cuites une fois par la carte graphique au chargement (aucun fichier à télécharger).
// Huit couches qui se répètent sans couture : 0 chair, 1 chitine, 2 mucus, 3 terre, 4 roche, 5 métal, 6 béton, 7 gravier.
// Rangement : rg pente, b hauteur, a second signal (veines, usure, cailloux…).
export const COUCHES = 8;
const TETE = `#version 300 es
precision highp float;precision highp int;precision highp sampler2D;
`;
export const HAUTEUR = TETE + `out vec4 o;uniform float uK,uT;
float h(vec2 p,float n){p=mod(p,n);p=fract(p*vec2(.1031,.1030)+uK*.173);p+=dot(p,p.yx+33.33);return fract((p.x+p.y)*p.x*17.3);}
vec2 h2(vec2 p,float n){return vec2(h(p,n),h(p+57.,n));}
float v(vec2 p,float n){vec2 i=floor(p),f=fract(p);f=f*f*f*(f*(f*6.-15.)+10.);return mix(mix(h(i,n),h(i+vec2(1,0),n),f.x),mix(h(i+vec2(0,1),n),h(i+vec2(1,1),n),f.x),f.y);}
float vv(vec2 p,vec2 n){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
#define H(a) h(mod(i+a,n)+n.y*.0,4096.)
  return mix(mix(H(vec2(0,0)),H(vec2(1,0)),f.x),mix(H(vec2(0,1)),H(vec2(1,1)),f.x),f.y);}
float fb(vec2 u,float n,int k){float s=0.,a=.5;for(int i=0;i<k;i++){s+=a*v(u*n+float(i)*17.,n);n*=2.;a*=.5;}return s;}
float cr(vec2 u,float n,int k){float s=0.,a=.5,p=1.;for(int i=0;i<k;i++){float x=1.-abs(v(u*n+float(i)*17.,n)*2.-1.);x*=x;s+=a*x*p;p=x;n*=2.;a*=.5;}return s;}
/* cellules : distance au centre, au bord, tirage de la cellule */
vec3 ce(vec2 p,float n){vec2 i=floor(p),f=fract(p),b=vec2(0.);float d=9.,q=0.;for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 g=vec2(x,y),c=g+.1+.8*h2(i+g,n)-f;float l=dot(c,c);if(l<d){d=l;b=c;q=h(i+g+91.,n);}}float e=9.;for(int y=-2;y<3;y++)for(int x=-2;x<3;x++){vec2 g=vec2(x,y),c=g+.1+.8*h2(i+g,n)-f;if(dot(c-b,c-b)>1e-4)e=min(e,dot(.5*(b+c),normalize(c-b)));}return vec3(sqrt(d),e,q);}
/* cailloux ronds, de tailles tirées au sort */
vec2 ca(vec2 p,float n,float part){vec3 c=ce(p,n);float r=.20+.30*fract(c.z*7.3),a=step(c.z,part);float y=smoothstep(0.,.32,c.y)*a;return vec2(pow(y,.55)*(.45+r),c.z*a);}
float sil(vec2 u,float n,float w){float s=0.;for(int k=0;k<4;k++){vec2 d=k==0?vec2(1.,5.):k==1?vec2(-3.,4.):k==2?vec2(0.,1.):vec2(4.,-1.);float x=dot(u,d)*n,i=floor(x);float t=h(vec2(i,float(k)*13.),n),y=dot(u,vec2(-d.y,d.x));s=max(s,smoothstep(w,0.,abs(fract(x)-.5))*step(.72,t)*smoothstep(.55,.75,v(vec2(y*4.+t*9.,i),4096.)));}return s;}
void main(){vec2 u=gl_FragCoord.xy/uT;vec2 z=vec2(fb(u,3.,4),fb(u+.37,3.,4))-.5;float a=0.,b=0.;
  if(uK<.5){vec2 q=u+z*.10;float fi=vv(q*vec2(10.,64.)+z*3.,vec2(10.,64.))*.6+vv(q*vec2(20.,128.),vec2(20.,128.))*.4,pli=cr(q,4.,4);vec3 c=ce(u*46.+z*5.,46.);float ve=pow(cr(u+z*.16,3.,3),1.6);a=.42*pli+.24*fi+.10*fb(u,40.,3)-.10*smoothstep(.16,.05,c.x)*step(.5,c.z)+.40*ve;b=smoothstep(.22,.62,ve);}
  else if(uK<1.5){vec2 q=u+z*.07;float st=vv(q*vec2(4.,40.)+z*4.,vec2(4.,40.))*.55+vv(q*vec2(8.,120.)+z*6.,vec2(8.,120.))*.45,gr=fb(u,5.,4);vec3 c=ce(u*70.,70.),k=ce(u*7.+z*2.2,7.);float fe=smoothstep(.022,.0,k.y)*smoothstep(.45,.62,fb(u+.2,6.,3));a=.50*gr+.20*st-.10*smoothstep(.24,.08,c.x)*step(.45,c.z)-.30*fe+.05*fb(u,64.,3)+.12*smoothstep(.0,.16,k.y);b=clamp(smoothstep(.52,.70,fb(u+z*.1,5.,5))+.4*smoothstep(.55,.75,st)*gr,0.,1.);}
  else if(uK<2.5){vec2 q=u+z*.20;float w=pow(cr(q,4.,3),1.3),w2=pow(cr(q+.31,10.,3),1.5);vec3 c=ce(u*15.+z*3.,15.),d=ce(u*37.+z*4.,37.);float bu=sqrt(max(0.,1.-pow(c.x/(.12+.34*c.z),2.)))*step(.62,c.z),b2=sqrt(max(0.,1.-pow(d.x/(.14+.3*d.z),2.)))*step(.70,d.z);a=.55*w+.20*w2+.24*bu+.09*b2+.22*fb(u,5.,4);b=clamp(w*1.3+.35*w2,0.,1.);}
  else if(uK<3.5){vec2 g=ca(u*34.+z*2.,34.,.13),g2=ca(u*88.,88.,.20);float r=vv(u*vec2(5.,30.)+z*vec2(3.,9.),vec2(5.,30.));a=.30*fb(u,8.,6)+.16*r+.16*fb(u,90.,3)+.55*g.x+.20*g2.x;b=clamp(max(g.x*1.5,g2.x*1.2),0.,1.);}
  else if(uK<4.5){vec2 q=u+z*.12;vec3 c=ce(q*6.,6.),d=ce(q*17.+3.,17.);float s=fb(q,4.,6),st=fract(s*5.+c.z);a=.58*cr(q,4.,6)+.18*c.z+.10*d.z+.08*smoothstep(0.,.05,c.y)+.06*smoothstep(0.,.10,d.y)+.10*st+.10*fb(u,48.,4);b=1.-smoothstep(.0,.06,c.y)*(.5+.5*smoothstep(.0,.08,d.y));}
  else if(uK<5.5){float s=sil(u,24.,.10)+.6*sil(u+.23,60.,.16);a=.5+.060*fb(u,6.,4)+.025*fb(u,120.,2)-.030*s;b=clamp(.75*smoothstep(.42,.74,fb(u+z*.12,5.,6))+.6*s,0.,1.);}
  else if(uK<6.5){vec3 c=ce(u*52.,52.),d=ce(u*9.+z*3.,9.);float fe=smoothstep(.018,.0,d.y)*smoothstep(.48,.62,fb(u+.6,5.,3));a=.5+.14*fb(u,6.,6)+.07*fb(u,80.,3)-.20*smoothstep(.20,.06,c.x)*step(.66,c.z)-.26*fe;b=clamp(smoothstep(.40,.72,fb(u*vec2(1.,1.)+z*.16,4.,6))*.8+fe,0.,1.);}
  else{/* D1711 : des pierres éparses de trois tailles ; toutes serrées et pareilles, on croyait voir un pavage */ vec2 g=ca(u*17.+z*1.6,17.,.30),g2=ca(u*41.+z,41.,.46),g3=ca(u*97.,97.,.55);float m=max(g.x*1.05,max(g2.x*.58,g3.x*.27));a=.8*m+.13*fb(u,60.,4)+.12*fb(u,7.,3);b=g.x*1.05>max(g2.x*.58,g3.x*.27)?g.y*3.2:g2.x*.58>g3.x*.27?g2.y*2.1:g3.y*1.7;b=clamp(b,0.,1.);}
  o=vec4(a,b,0.,1.);}`;
/** Pentes, par différences ; amplitude propre à chaque couche. */
export const PENTES = TETE + `out vec4 o;uniform sampler2D uC;uniform float uA,uT;void main(){ivec2 p=ivec2(gl_FragCoord.xy);int m=int(uT)-1;
#define T(x,y) texelFetch(uC,(p+ivec2(x,y))&m,0).r
  vec4 c=texelFetch(uC,p,0);float x=(T(1,0)-T(-1,0))*2.+T(1,1)-T(-1,1)+T(1,-1)-T(-1,-1),y=(T(0,1)-T(0,-1))*2.+T(1,1)-T(1,-1)+T(-1,1)-T(-1,-1);o=vec4(clamp(vec2(x,y)*uT*.125*uA,-1.,1.)*.5+.5,clamp(c.r,0.,1.),c.g);}`;
/** Pente maximale rangée (valeur 1) = 1 / amplitude, en unités de hauteur par tuile. */
export const AMPLI = [.050, .075, .055, .028, .040, .10, .060, .024];
/** Lecture dans les programmes : pente (dans le repère de la matière, déjà remise à l'échelle), hauteur, second signal. */
export const LIRE = `
uniform sampler2DArray uDet;
vec4 d2(float k,vec2 u){vec4 c=texture(uDet,vec3(u,k));c.xy=c.xy*2.-1.;return c;}
vec3 d3(float k,vec3 p,vec3 w,out vec2 s){vec4 a=d2(k,p.zy),b=d2(k,p.xz+.31),c=d2(k,p.xy+.67);s=a.zw*w.x+b.zw*w.y+c.zw*w.z;return w.x*vec3(0.,a.y,a.x)+w.y*vec3(b.x,0.,b.y)+w.z*vec3(c.xy,0.);}
`;
