# D1457 : réduit les rendus de decor3d-lieu.py aux fichiers du replay (sol_<id>_pres.webp, _loin.webp, .bin). Lancé par decor3d-replay.mjs.
import sys,os,numpy as np,cv2
# relief : Int16, d'abord le loin (528 x 204) puis le pres (480 x 250), puis l'eau (528 x 204, octets). z du monde croissant.
for i in sys.argv[1:]:
    if not all(os.path.exists(f'/s/{i}_{n}{e}') for n in('pres','loin') for e in('.png','_z.npy','_eau.png')) :print('manque',i);continue
    B=b''
    for n,w,h in(('loin',528,204),('pres',480,250)):
        z=np.load(f'/s/{i}_{n}_z.npy');z=cv2.resize(z,(w,h),interpolation=cv2.INTER_AREA)[::-1];B+=(np.clip(z,-1,1)*32000).astype('<i2').tobytes()
        a=cv2.imread(f'/s/{i}_{n}.png');W,H=((2736,1424) if n=='pres' else (2508,968));cv2.imwrite(f'/o/sol_{i}_{n}.webp',cv2.resize(a,(W,H),interpolation=cv2.INTER_AREA),[cv2.IMWRITE_WEBP_QUALITY,80])
    B+=cv2.resize(cv2.imread(f'/s/{i}_loin_eau.png',0),(528,204),interpolation=cv2.INTER_AREA)[::-1].tobytes();open(f'/o/sol_{i}.bin','wb').write(B)
    print(i,[os.path.getsize(f'/o/sol_{i}{x}')//1024 for x in('_pres.webp','_loin.webp','.bin')])
