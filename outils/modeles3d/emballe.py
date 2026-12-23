# D1463, D1710 : range les images du replay 3D dans m3/. Trois usages :
#   emballe.py <lieux…>      les rendus de lieu.py (/s) deviennent sol_<id>_*. Lancé par sols.mjs.
#   emballe.py --feu <noms…> les films de feu.mjs (/s/feu_<nom>.png) deviennent feu_<nom>.webp
#   emballe.py --reprend     reprend les fichiers d'avant D1710 (/m : l'ancien dossier combat) et les range à neuf
# Chaque image existe en deux tailles : la grande, et la petite (_p), qui s'affiche la première et suffit aux petits appareils.
import sys,os,io,numpy as np
from PIL import Image
from concurrent.futures import ThreadPoolExecutor
def pose(nom,im,q):
    f=io.BytesIO();im.save(f,'WEBP',quality=q,method=6);open('/o/'+nom,'wb').write(f.getbuffer());return len(f.getbuffer())//1024
def plans(A): # l'écart au voisin prévu, octets faibles puis forts : le brotli du serveur les réduit trois fois mieux
    A=A.astype(np.int32);P=np.zeros_like(A);P[:,1:]+=A[:,:-1];P[1:]+=A[:-1];P[1:,1:]-=A[:-1,:-1];d=A-P;z=((d<<1)^(d>>31)).astype(np.uint32);return (z&255).astype(np.uint8).tobytes()+(z>>8).astype(np.uint8).tobytes()
def relief(i,loin,pres,eau): # hauteurs sur 32000, au demi-pas ; loin 560 x 400, pres 520 x 330, eau 560 x 400
    e=eau.astype(np.int16).ravel();B=plans(np.round(loin/2.))+plans(np.round(pres/2.))+(np.diff(e,prepend=0)&255).astype(np.uint8).tobytes();open(f'/o/sol_{i}.bin','wb').write(B)
def sol(i,n,im):
    r=[]
    for t,s,q in((3200 if n=='pres' else 3136,'',72),(1200 if n=='pres' else 1176,'_p',70)):
        h=round(im.height*t/im.width/2)*2;r.append(pose(f'sol_{i}_{n}{s}.webp',im if (t,h)==im.size else im.resize((t,h),Image.LANCZOS),q))
    return i,n,r
def feu(nom,im): # en haut la lumière (déjà multipliée par l'épaisseur), en bas l'épaisseur, en gris : sans couche transparente, quatre fois plus léger
    if im.height>im.width:Z=np.asarray(im.convert('RGB')).astype(np.float32);P=np.dstack([Z[:im.width],Z[im.width:,:,:1]]);r=[] # déjà rangé par feu.mjs
    else:P=np.asarray(im.convert('RGBA')).astype(np.float32).copy();P[...,:3]*=P[...,3:]/255;r=[]
    for t,s,q in((2048,'',80),(1024,'_p',76)):
        L=[Image.fromarray(P[...,k]) for k in range(4)]
        if t!=im.width:L=[x.resize((t,t),Image.BOX if t<im.width else Image.BICUBIC) for x in L]
        R,G,B,A=[np.clip(np.asarray(x)+.5,0,255).astype(np.uint8) for x in L];r.append(pose(f'feu_{nom}{s}.webp',Image.fromarray(np.vstack([np.dstack([R,G,B]),np.dstack([A,A,A])])),q))
    return nom,r
a=sys.argv[1:]
with ThreadPoolExecutor(8) as X:
    J=[]
    if a[0]=='--feu':J=[X.submit(feu,n,Image.open(f'/s/feu_{n}.png')) for n in a[1:]]
    elif a[0]=='--reprend':
        J=[X.submit(feu,n,Image.open(f'/m/m3/feu_{n}.webp')) for n in('boum','poudre','noire','jet','terre','flamme')]+[X.submit(feu,'acide',Image.open('/m/effet_acide.webp'))]
        for i in('teide-ete','teide-essaim','aliare','celean'):
            b=open(f'/m/m3/sol_{i}.bin','rb').read();n=560*400;m=520*330;relief(i,np.frombuffer(b,'<i2',n).reshape(400,560),np.frombuffer(b,'<i2',m,n*2).reshape(330,520),np.frombuffer(b,np.uint8,n,(n+m)*2).reshape(400,560))
            J+=[X.submit(sol,i,k,Image.open(f'/m/m3/sol_{i}_{k}.webp').convert('RGB')) for k in('pres','loin')]
    else:
        import cv2
        for i in a: # z du monde croissant
            if not all(os.path.exists(f'/s/{i}_{n}{e}') for n in('pres','loin') for e in('.png','_z.npy','_eau.png')):print('manque',i);continue
            Z=[np.clip(cv2.resize(np.load(f'/s/{i}_{n}_z.npy'),(w,h),interpolation=cv2.INTER_AREA)[::-1],-1,1)*32000 for n,w,h in(('loin',560,400),('pres',520,330))]
            relief(i,*Z,cv2.resize(cv2.imread(f'/s/{i}_loin_eau.png',0),(560,400),interpolation=cv2.INTER_AREA)[::-1]);J+=[X.submit(sol,i,k,Image.open(f'/s/{i}_{k}.png').convert('RGB')) for k in('pres','loin')]
    for j in J:print(*j.result(),flush=True)
