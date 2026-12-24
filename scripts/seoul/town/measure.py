"""선로 300 m 안의 100 m 칸마다 앱의 건물 넓이와 위성 건물 지도의 넓이를 견준다.
measure.py N/M  : 나눠 돌린다 → measure-N.npy 의 행 [i,j,쓰임,앱,위성,Overture,길,지상 여부]"""
import sys,pickle; from lib import *; from quarters import raster,on,GREEN,FARM; from gbm import patch; from floor import cover
n_,m_=map(int,sys.argv[1].split('/'))
L=json.load(open(T+'courses.json'))['lines']; want={}
for a in L.values():
    a=np.array(a)[::3]
    for x,z,_,u in a:
        for i in range(int((x-300)//100),int((x+300)//100)+1):
            for j in range(int((z-300)//100),int((z+300)//100)+1):
                if np.hypot((i+.5)*100-x,(j+.5)*100-z)<=300: want[i,j]=max(want.get((i,j),0),int(not u))
B=20; blocks={}
for (i,j),u in want.items(): blocks.setdefault((i//B,j//B),[]).append((i,j,u))
keys=sorted(blocks)[n_::m_]
rows=read('buildings')+read('infill')+[r for g in read('streets')[1].values() for r in g]
F=footprints(rows); tf=geo.STRtree(F); ov=np.load(T+'ov.npz',allow_pickle=True); og=geo.from_wkb(ov['wkb']); to=geo.STRtree(og)
st=[r for v in read('streets')[0].values() for r in v if r[:2]!=r[2:4]]; sg=geo.buffer(geo.linestrings(np.array([[r[:2],r[2:4]] for r in st],float)),np.array([r[4]/2 for r in st]),cap_style='flat'); ts=geo.STRtree(sg)
ar=[(tg,geo.from_wkb(w)) for k,_,tg,w in pickle.load(open(T+'osm.pkl','rb')) if k=='a' and ('landuse' in tg or 'railway' in tg or 'natural' in tg)]; ta=geo.STRtree([g for _,g in ar])
yd=[r for v in read('yards').values() for r in v if r[:2]!=r[2:4]]; yg=geo.buffer(geo.linestrings(np.array([[r[:2],r[2:4]] for r in yd],float)),2.5); ty=geo.STRtree(yg)
USE=['주거','상업','공업','농경지','산·숲','물','철도','그 밖의 도시','풀밭·공원']; R=4; out=[]
for bi,bj in keys:
    x0,z0,n=bi*B*100,bj*B*100,B*100; box=geo.box(x0,z0,x0+n,z0+n); k=n//R; s=100//R
    mean=lambda a:a.reshape(B,s,B,s).mean((1,3)); g=lambda t,l:mean(raster(list(l[t.query(box)]),x0,z0,k,R))
    app=g(tf,F); over=g(to,og); road=g(ts,sg); sat=mean(patch(x0,z0,x0+n,z0+n,2.).reshape(k,2,k,2).mean((1,3)))
    c=cover(x0,z0,n,R); osm=[ar[q] for q in ta.query(box)]; lu=lambda f:mean(raster([q for tg,q in osm if f(tg)],x0,z0,k,R))
    share=np.stack([lu(lambda t:t.get('landuse')=='residential'),lu(lambda t:t.get('landuse')in('commercial','retail')),lu(lambda t:t.get('landuse')in('industrial','port')),mean(c==3),mean(c==2),mean(c==1),np.maximum(g(ty,yg)*2,lu(lambda t:t.get('landuse')=='railway')),mean(c==0)*.6,mean(c==4)*.9])
    share[0]*=1-share[4]; use=share.argmax(0)
    for i,j,u in blocks[bi,bj]:
        a,b=j-bj*B,i-bi*B; out.append((i,j,use[a,b],app[a,b],sat[a,b],over[a,b],road[a,b],u))
np.save(T+f'measure-{n_}.npy',np.array(out)); print(len(out),len(keys))
