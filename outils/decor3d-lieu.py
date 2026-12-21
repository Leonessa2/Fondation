# D1457 : rend le lieu d'un combat depuis la carte de la planète (sol, forêt, eau, mucus) et garde son relief. Lancé par decor3d-replay.mjs.
# usage : decor3d-lieu.py <id> <saison> <x> <y>, planète dans PLANET ; /r = rendu des cartes (lecture seule), /s = travail
import sys,os,json,time,numpy as np,cv2
sys.path.insert(0,'/r/travail/riv');sys.path.insert(1,'/r')
src=open('/r/travail/riv/rendu12_leger.py',encoding='utf-8').read()
k='        Z = R * (2 * K);';assert src.count(k)==1
open('/tmp/rendu_lieu.py','w',encoding='utf-8').write(src.replace(k,"        globals()['RELIEF'] = R[m:m+Hp, m:m+Wp].copy()\n"+k))
sys.path.insert(0,'/tmp')
import planet as PL, rendu_lieu as R, gpu;gpu.brancher(R)
def num(a):return a.get() if hasattr(a,'get') else np.asarray(a)
ID,S=sys.argv[1:3];cx,cy=float(sys.argv[3]),float(sys.argv[4]);t0=time.time()
sites=[dict(x,kind=x['type'],lie=bool(x.get('liee'))) for x in json.load(open(f'/d/cartes-12/{PL.NAME}/lieux.json'))['lieux'] if x['type']!='retire']
def rendre(nom,x0,y0,w,h,ppu):
    H=int(round(h*ppu));out=None
    cals=['sol','foret','eau']+(['mucus'] if ID=='teide-essaim' else [])
    for cq in cals:
        os.environ['FORET']='calque' if cq=='foret' else 'sol';os.environ['CALQUE']=cq if cq in('eau','mucus') else ''
        R.SANS_EAU=cq!='eau';R.PHASE=1.0 if cq=='eau' else 0.0
        if cq=='mucus':R._SITES=sites
        im=[];z=[];n=max(1,int(np.ceil(h*ppu/700)));nx=max(1,int(np.ceil(w*ppu/1300)))
        for j in range(n):
            L=[];Lz=[]
            for i in range(nx):
                a=num(R.render(x0+i*w/nx,y0+j*h/n,w/nx,h/n,ppu,S,True))
                if cq!='sol':a=np.dstack([a[...,:3],num(R.DERNIER_ALPHA)])
                else:Lz.append(num(R.RELIEF).astype(np.float32))
                L.append(a)
            im.append(np.hstack(L));
            if Lz:z.append(np.hstack(Lz))
        a=np.vstack(im).astype(np.float32)
        if cq=='sol':
            out=a[...,:3];np.save(f'/s/{ID}_{nom}_z.npy',np.vstack(z))
        else:
            al=a[...,3:]/255;out=out*(1-al)+a[...,:3]*al
            cv2.imwrite(f'/s/{ID}_{nom}_{cq}.png',a[...,3].astype(np.uint8))
        print(ID,nom,cq,out.shape,round(time.time()-t0),flush=True)
    cv2.imwrite(f'/s/{ID}_{nom}.png',out[...,::-1].clip(0,255).astype(np.uint8))
# monde : x = cx+wx*95, y = cy-(wz-.95)*95
rendre('pres',cx-2.4*95,cy-(2.0-.95)*95,4.8*95,2.5*95,8.)
rendre('loin',cx-6.6*95,cy-(3.6-.95)*95,13.2*95,5.1*95,3.)
