// Les marais de la carte (D1780, Preda, 26/12 : « simple décor ») : quatre par planète, sur des rives que la marée recouvre.
// Un dessin seulement : les flottes passent dessus, le moteur ne les connaît pas. Calculés une fois pour toutes, loin des
// bases et des autres lieux. Par planète, des suites « vide.plein » en base 36, case par case de 10 unités (480 × 300).
const LARGEUR = 480;
const HAUTEUR = 300;

const SUITES: Record<string, string> = {
  teide: '13n.b d1.b d1.b d1.b d1.b d1.b d1.c cz.g cw.g cw.g cw.g cw.g cw.g cw.g cw.e cy.e cy.d cz.d d1.9 d2.a d2.a d2.a d3.9 d4.8 1e65.2 d9.3 d8.4 d7.5 d4.8 d1.b cz.d cx.f cv.h ct.j cr.l cq.m cp.n cp.n cp.n cp.g 1.6 cp.f 3.5 cp.e cy.e 15.9 bk.d 15.e bl.7 15.g bk.1 1a.j ct.g 1.3 cs.g 1.3 cs.f 1.5 cr.d 1.7 cr.l cr.l cr.7 1.1 2.a cr.6 2.9 1.3 cs.h 1.2 cs.h cv.a 1.6 d7.6 d7.5 d6.6 d6.6 d6.6 d7.5 ep8.8 4.7 cr.b 1.9 cq.m cp.n co.o cn.p cm.q cl.r cl.r cl.r cl.a 1.f cm.8 4.g cx.f',
  aliare: 'pwr.6 d6.6 d6.6 d6.6 d6.4 d8.5 1.2 d4.8 d3.9 1.3 cz.g cw.i cu.8 1.a ct.k cs.k cs.l cr.l cr.l cr.l cr.l cs.k ct.j d7.5 d8.4 ggl.8 d4.9 d3.9 d4.8 d5.7 cy.3 3.8 cy.e cx.2 1.c cx.f cx.f cx.f cx.g cw.g cw.g cw.g cw.g cw.g cw.g cw.5 1.a cx.f cx.c d1.b d1.a dmv.3 cv.c 1.4 cu.h cu.i cu.i cu.h cv.g cw.e cy.d cz.d cz.d cz.d cz.d cz.d cz.e cy.e cz.e cz.d 9x.8 2w.b 9v.a 2x.a 9u.c 2w.a 9u.d 2w.9 9t.i 2t.8 9s.l cr.l cr.m cq.m cq.m cq.m cq.m cr.l ct.j cv.h cz.3 1.9 d3.9 d3.9',
  celean: 'mnn.b cz.e cy.f cw.h cv.4 1.d cu.3 2.e ct.3 2.e ct.k cs.k cs.k cs.k cu.i cv.h ct.j ct.1 1.h ct.e cz.d cz.d f51.9 d2.a d1.b d0.d cx.g cw.h cv.h cv.h cx.f cy.e cz.f cx.f cx.8 2.5 cy.7 3.4 cy.6 4.4 cx.6 4.5 cx.f cx.f cw.f cx.d cz.b d1.9 d3.8 fpu.a d2.a d2.a d2.a d2.a d2.a d2.a d3.9 ct.6 5.8 ct.7 3.9 ct.8 1.8 cv.d cz.c d0.b d1.c d1.c d0.c d1.b d3.9 d1.b d1.b 7f.9 5d.a 7f.a 5d.b 7c.c 5f.9 7b.d 5e.a 7a.e 5e.a 79.e 5i.6 7a.d 5i.5 7c.d cz.e 2.4 cs.e 2.4 cs.k cs.a 1.9 cs.k cs.k ct.j cu.i cv.h cw.d cz.b d2.9',
  jademe: 'tfg.8 d1.c cz.e cy.b 1.4 cw.b 1.5 cv.l cr.l cr.7 1.e cq.8 1.6 1.6 cq.f 2.5 cq.g 1.5 cq.e 3.5 cq.d 4.5 cr.b 2.1 1.6 d1.b d0.c d0.b d1.b d1.b 1mwe.8 cs.6 5.9 cs.k cr.l cq.l cr.l 6b.5 6a.l 67.a 6a.l 67.a 6a.m 65.b 6a.m 5y.i 6a.m 5w.k 6c.k 5v.l 6c.k 5v.l 6c.3 3.e 5s.o 6j.d 5s.o 6j.d 5s.n 6q.3 5w.n cp.m cq.l cr.j cz.c d1.a d3.6 2v.i cu.j ct.k cr.l cq.m cm.q cm.q cl.r cm.q cm.q cm.q cm.h cw.f cy.b',
  veyra: '10gg.7 d5.8 d4.b d1.c d1.b d1.b cz.d cx.e cx.e cy.f cx.g cw.j ct.j ct.j cu.i cu.i cu.i cu.g cy.e cy.e cz.d 7su.9 d3.9 d3.f cx.g cw.h cv.m cq.4 2.g cq.m cq.m cq.n cp.i 2.3 cp.h cv.h 1.2 cs.l 1.1 cp.n cp.n mbj.7 d4.8 d4.8 d4.8 d4.8 d4.8 d4.8 d3.9 cy.3 1.9 cy.f cw.g cv.h cv.h cu.b 1.4 cw.b 1.4 cw.g cw.f cx.d cz.c d0.c d1.b d2.a d3.9 d4.8 d5.7 d5.7 d5.7 d7.2 cfx.6 d4.9 d2.b d0.d 3.1 cv.e 1.2 cu.j ct.k cs.l cr.l cr.l cr.l cr.l cr.l cr.l cr.e 1.6 cr.d cz.c d0.b d7.2',
  ossane: 'sai.5 2.2 d0.9 1.2 cy.e cx.f cx.e cy.e cy.e cy.e cy.d cy.a d2.e cy.e cy.e cy.a 1.3 cy.f cx.d cz.e cy.f cy.e cz.c d1.b d2.a d3.9 d6.6 a7z.b cv.i cu.i cu.i cu.i cu.i cu.i cu.i cu.j 6g.7 66.j 6f.8 66.j 6f.8 66.j 6f.9 65.j 6f.9 66.i 6f.9 6a.e 6f.a 6b.c 6f.a 6b.c 6f.b 6a.c 6e.c d0.d cz.e cz.d cz.d 5.5 cq.c 4.6 cq.m cq.m cq.m cr.j cu.e d0.b d2.9 d3.8 d4.4 zuu.8 cy.k cr.n cp.n cp.n cp.n cp.n cp.n cp.n cq.m cu.i cx.f cx.f cy.d cz.c d1.8 d4.8',
  meride: '808.1 d7.5 d7.5 d6.6 d5.7 d5.7 d5.7 d5.6 d6.6 d6.6 d6.5 d7.5 d6.5 d6.5 cu.5 7.6 ct.7 5.7 ct.9 2.7 cu.i cu.h cv.g cx.f cy.d cy.e cx.e 2l.6 4.2 9y.a 3.3 2m.c 9y.9 2t.c 9x.9 2u.c 9x.8 2v.c 9x.7 2v.d 9x.7 2v.d 9x.7 2t.e 9y.7 2q.h 9y.5 2s.h 9y.4 2t.h cv.i cu.j ct.k cs.l cs.k ct.j cu.i cu.i 1yhf.b d1.b d0.c 89.e 47.4 1.d 89.f 46.i 89.f 46.i 88.g 46.i 88.g 45.j 88.h 44.j 87.i 45.i 86.j 45.i 86.j 45.i 86.j 45.i 86.f 1.3 45.i 86.e 1.4 45.i 86.f 2.2 45.i 86.f 2.2 47.g 86.g 1.1 49.f 86.g cw.c d1.a d4.7',
  naesepe: '287.7 d5.9 d2.a d2.a 5.8 cp.b 3.9 co.d 1.a co.o co.o co.o cp.n cp.8 1.e cp.8 3.c cq.m cs.k ct.i cw.g 3m9.7 5c.a 7g.h 55.a 7g.h 55.a 7g.h 55.a 7g.h 56.9 7g.h 57.8 7g.h 56.a 7f.h 55.c 7e.h 54.d 7e.h 54.d 7e.h 54.d 7e.h 54.d 7e.g 55.d 7e.g 55.d 7e.g 55.d 7e.g 55.d 7e.f 56.d 7e.e 57.d 7e.d 21.3 33.e 9o.8 32.e 9l.c 7.1 2t.e 9k.e 2.5 2t.e 9k.8 1.e 2s.c 9l.8 2.f 2q.c 9l.7 4.g 2o.b 9m.4 7.h cv.i cu.i cu.j cu.j cu.i cv.h cw.f cw.f cx.2 1.c d1.7 1.3 d2.5',
  thalys: 'na0.6 cy.6 1.7 cy.e cy.e co.6 5.d co.6 6.c co.7 5.c co.9 3.c co.n cp.m cq.m cq.l cr.k cs.i cu.i cu.h cw.f 7my.6 3.2 d0.d 4.6 cp.o cn.q cl.6 2.d 1.6 cj.8 1.k cj.8 2.j cj.9 1.k ci.5 1.o ci.5 2.m cj.5 1.e 1.6 cl.a 1.8 ct.9 3.6 niq.4 d4.8 d4.9 d2.9 k.1 ci.9 j.2 ci.9 h.4 cf.8 j.1 2.3 cf.7 k.4 ch.6 j.1 1.4 ch.4 k.6 ci.3 k.7 ci.3 5.2 3.6 3.6 ck.3 3.5 1.8 1.2 1.5 cj.4 3.g 1.5 cj.5 2.g 1.4 ck.4 3.l ck.3 5.5 1.e ck.4 3.6 1.d cl.5 1.6 2.7 1.5 cl.8 uia.c d0.d cz.e cy.e cy.d cz.c d0.d 1.3 cv.h cv.h cv.h cv.h cv.h cv.h cv.h cv.h cv.g cw.d cz.c d0.b d1.b d3.7',
  aurele: '2kx.4 1.5 d1.c d0.d cw.g cu.i ct.j ct.j ct.j ct.i cw.h cj.9 4.h ci.9 5.g ch.b 3.c 2.3 ch.p co.k cs.i g0b.2 1.5 d4.3 1.4 1.6 cx.4 1.2 1.8 cv.5 1.b cu.j cr.k cr.6 1.d cr.m cq.n cp.n cp.l cr.j ct.j ct.j ct.j ct.i d3.9 8ew.5 d6.6 d6.6 d5.7 d5.7 d4.8 d4.7 d4.8 5.5 ct.8 6.6 cr.a 5.6 cq.c 4.6 cp.e 2.7 cp.n cp.n cp.n cp.m cq.k cs.i cu.g cw.f cz.c 13a1.3 d4.9 d3.a d2.f cx.g cw.g cv.i ct.j cq.m cq.m cp.k 1.2 cp.n cp.m cr.h cv.g cw.g cx.f cy.5 1.8 cz.3 1.3',
  lazuria: 'e95.8 d4.8 d4.3 1.4 d4.5 1.3 d3.9 d3.9 d3.a 9.5 cn.c 7.6 cm.d 7.7 cl.f 4.8 cl.f 2.a cl.7 1.8 1.a cl.g 1.a cl.r cl.i 1.8 cl.d 3.b cm.c 6.3 cr.7 15hs.a d2.a ct.8 1.a cs.8 3.9 cr.6 2.d cr.6 1.e cr.l cr.d 1.1 cx.d d0.e cy.h cv.i cu.j cv.i cv.h cw.g cx.f cz.d d1.b bnf.6 d6.c d0.c d0.c cy.e cx.f cw.g cr.l cr.k cs.k cs.m cq.l cr.l cr.l cs.k ct.j 5p.7 6y.9 5x.9 6x.9 5w.b 6w.9 5v.c 6x.1 62.d cy.f cx.f cx.f cx.f cx.f cx.f cx.f cx.f cx.f cx.f cx.3 1.b cx.3 2.9 cy.d cz.d cz.c d0.a d2.9 d3.8 d4.7',
  opaline: 'ay.m cq.m cw.g cu.f cx.2 1.a cz.b d1.9 1imx.6 d5.8 d3.c cz.e cx.g cv.i ct.j ct.j ct.j ct.j cu.i ct.j ct.j ct.j ct.j ct.j cu.i cv.h d9.2 djr.4 d7.c d0.c d0.c d0.1 1.6 1.3 d2.a cy.8 1.5 cy.e cx.g cw.g cw.7 1.8 cw.g cw.g cw.g cw.g cw.c 1.3 cw.g cw.g cw.g d1.b d2.a d3.9 d3.9 3h3.4 d5.9 cv.5 2.a cv.5 1.b cv.5 1.b cv.h cv.h cv.h cv.h cv.h cv.h cv.g cw.e cy.e cy.d cz.c d0.b d1.a d2.a d2.9 d4.8 d4.7 d5.7 d5.7 9t1.8 d4.8 d4.9 cs.k cs.j ct.j cq.m cq.m cq.m cq.m cq.m',
};

/** Les cases de marais d'une planète (255 : marais) ; nul s'il n'y en a pas, ou l'hiver, où tout gèle. */
export function maraisDe(planete: string, saison: string): Uint8Array | null {
  const suites = SUITES[planete];
  if (suites === undefined || saison === 'hiver') return null;
  const cases = new Uint8Array(LARGEUR * HAUTEUR);
  let ou = 0;
  for (const suite of suites.split(' ')) {
    const [vide, plein] = suite.split('.').map((n) => parseInt(n, 36));
    ou += vide;
    cases.fill(255, ou, ou + plein);
    ou += plein;
  }
  return cases;
}
