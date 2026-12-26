"""고가와 나란한 냇물의 자리와 너비를 OSM에서 뽑는다. native/assets/data/seoul-streams.bin

python scripts/seoul/streams.py [dem]
dem을 붙이면 부용천 가의 표고(seoul-dem.bin)도 고른다. satellite.py dem을 다시 돌린 뒤에 한 번 한다.
town/osm.py가 만든 osm.pkl과 courses.json이 먼저 있어야 한다(scripts/seoul/town/README.md).
물 높이는 넣지 않는다. 앱의 땅은 선로에 맞춰 깎이므로 앱이 둑에서 재어 정한다.
"""
import pickle,sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parent/'town'))
from lib import *
STEP=8; JOIN=656
# 이름, 이어지는 OSM 길, 물가 관계, 물의 절반 너비(관계가 없을 때), 둑에서 물까지(사진에서 어림), 옹벽 물길인가, 자르는 자리
STREAMS=[
 # 의정부의 부용천을 지나 중랑천으로. 군자교 밑에서 seoul-han-water의 중랑천으로 이어진다(han-water.py가 거기서 나눈다).
 ('부용천',[468745010,871750510],16259781,None,4.2,0,lambda x,z:(z<-19343 or x<9500) and z<JOIN),
 # 석계역 서쪽의 복개가 끝나는 곳부터
 ('우이천',[701286549],16259781,None,4.2,0,lambda x,z:True),
 ('회룡천',[455630435],None,4.5,3.2,0,lambda x,z:True),
 ('신갈천',[554718315],718114705,None,4.,0,lambda x,z:x>12150 and (x<14205 or z>32560)),
 ('도림천',[877773357],11576503,None,4.6,1,lambda x,z:True),
 # 신대방역 밑은 덮여 있고, 그 동쪽에서 다시 열린다
 ('도림천 위쪽',[389628717],11576503,None,4.6,1,lambda x,z:x<-4950),
]
WALK=2.7            # 차도 옆 보도
# 물가에 선 역 출구. 출구에서 둑의 끝까지 ROOM만큼 두고, 모자라면 물도 좁힌다(scene/stations/house_doors_*.rs의 자리: 지석, 곤제, 석계 4·7)
EXITS=[(14045.95,32908.42),(9379.65,-20499.39),(7846.17,-5414.12),(7706.42,-5373.83)]; ROOM=6.5
# 물길을 덮은 광장. 구로디지털단지역 6번 출구 앞(사진 20261), 역의 벽 뒤 20 m에서 시흥대로 다리까지. 동서의 끝은 어림이다.
LIDS=[('도림천',-6684,-6631)]
def unit(v): return v/np.hypot(*v)
def cross(poly,p,n,m=70):
    for q in geo.get_parts(geo.LineString([p-n*m,p+n*m]).intersection(poly)):
        if q.geom_type=='LineString' and q.distance(geo.Point(p))<1:
            c=(np.array(q.coords)-p)@n; return c.min(),c.max()
def chain(ways,ids):
    c=[np.array(ways[i].coords) for i in ids]; out=c[0]
    for b in c[1:]:
        k=np.hypot(*(b-out[-1]).T).argmin(); out=np.vstack((out,b[k:]))   # 앞 물이 끝나는 곳부터 잇는다
    return geo.LineString(out[np.r_[True,np.hypot(*np.diff(out,axis=0).T)>.05]])
def low(a,k): return np.array([a[max(0,i-k):i+k+1].min() for i in range(len(a))])
def even(a,k): return np.array([a[max(0,i-k):i+k+1].mean() for i in range(len(a))])
def build():
    # 큰 osm.pkl에서 물길만 한 번 꺼내 둔다.
    if not Path(T+'water.pkl').exists():
        pickle.dump([r for r in pickle.load(open(T+'osm.pkl','rb')) if r[2].get('waterway') or r[2].get('natural')=='water'],open(T+'water.pkl','wb'))
    rows=pickle.load(open(T+'water.pkl','rb'))
    ids={i for s in STREAMS for i in s[1]}|{s[2] for s in STREAMS}
    ways={r[1]:geo.from_wkb(r[3]) for r in rows if r[0]=='w' and r[1] in ids}
    area={r[1]:geo.make_valid(geo.from_wkb(r[3])) for r in rows if r[0]=='a' and r[1] in ids}
    guides=[chain(ways,s[1]) for s in STREAMS]
    zone=geo.union_all([g.simplify(5).buffer(120) for g in guides]); boxes=[g.buffer(120).bounds for g in guides]
    near=lambda x,z: any(a<x<c and b<z<d for a,b,c,d in boxes)
    area={i:geo.intersection(g,zone) for i,g in area.items()}
    streets=[r for c in read('streets')[0].values() for r in c if near(*r[:2])]
    line=geo.linestrings(np.array([r[:4] for r in streets],float).reshape(-1,2,2)); wide=np.array([r[4] for r in streets]); deck=np.array([r[5] for r in streets],bool)
    tree=geo.STRtree(line)
    built=footprints([r for n in ('buildings','infill') for r in read(n) if near(*r[:2])]); btree=geo.STRtree(built)
    L=json.load(open(T+'courses.json'))['lines']
    rail=geo.STRtree(rails:=[geo.LineString(np.array(c)[i:i+9,:2]) for c in L.values() for i in range(0,len(c)-1,8) if c[i][3]==0 and near(*c[i][:2])])
    out=[]; report=[]
    for name,way,rel,half,depth,walled,keep in STREAMS:
        g=chain(ways,way); poly=area.get(rel); n=int(g.length//STEP)
        s=np.arange(n+1)*g.length/n; p=np.array([g.interpolate(q).coords[0] for q in s])
        p=even(p.T[0],3),even(p.T[1],3); p=np.stack(p,1)
        def normals(p): t=np.gradient(p,axis=0); t/=np.hypot(*t.T)[:,None]; return np.stack((t[:,1],-t[:,0]),1)
        m=normals(p); w=np.full(len(p),half or np.nan)
        if poly is not None:
            for i in range(len(p)):
                if (c:=cross(poly,p[i],m[i])): p[i]+=m[i]*(c[0]+c[1])/2; w[i]=(c[1]-c[0])/2
        ok=np.array([keep(*q) for q in p]); seen=np.flatnonzero(np.isfinite(w))
        # 다리 밑에서 관계가 잠깐 끊긴 곳은 앞뒤로 잇는다. 260 m 넘게 없으면 거기서 끝난다.
        gap=np.abs(seen[:,None]-np.arange(len(w))).min(0)*STEP; ok&=gap<130
        w=np.interp(np.arange(len(w)),seen,w[seen]); w=np.maximum(w,.45*np.median(w)); w=even(np.minimum(w,np.median(w)*1.8),2)
        p=np.stack((even(p[:,0],2),even(p[:,1],2)),1)
        # 너비에 견주어 급하게 굽은 곳은 이웃한 단면이 엇갈리지 않을 때까지 펴고 좁힌다.
        for _ in range(60):
            m=normals(p); u=np.diff(p,axis=0); bad=np.zeros(len(p),bool)
            for side in (1,-1):
                f=(np.diff(p+m*side*(w[:,None]+3),axis=0)*u).sum(1)<.12*(u*u).sum(1); bad[:-1]|=f; bad[1:]|=f
            if not bad.any(): break
            for i in np.flatnonzero(bad):
                k=slice(max(0,i-4),i+5); p[i]=p[k].mean(0); w[i]=.97*w[k].mean()
        # 둑이 바깥으로 갈 수 있는 거리. 차도와 보도, 건물, 선로를 비켜 간다.
        far=np.full((len(p),2),0.); over=np.zeros(len(p),bool)
        for i in range(len(p)):
            want=w[i]+(1. if walled else 27. if name=='부용천' and p[i][1]>-16384 else 17.)      # 하류는 둔치가 넓다(56236)
            for k,side in enumerate((1,-1)):
                ray=geo.LineString([p[i],p[i]+m[i]*side*(want+20)]); best=want
                for j in tree.query(ray.buffer(9)):
                    if deck[j]: continue
                    d=line[j].distance(ray)
                    if d<wide[j]/2+3: best=min(best,line[j].distance(geo.Point(p[i]))-wide[j]/2-(0 if walled else WALK)-.4)
                for j in btree.query(ray,predicate='intersects'): best=min(best,built[j].distance(geo.Point(p[i]))-1)
                if not walled:
                    d=min((rails[j].distance(geo.Point(p[i])) for j in rail.query(ray,predicate='intersects')),default=1e9)
                    if d>w[i]+4: best=min(best,d-2.6)
                for e in EXITS:
                    v=np.array(e)-p[i]
                    if (d:=np.hypot(*v))<60 and v@m[i]*side>0 and abs(v@np.array([m[i][1],-m[i][0]]))<ROOM+STEP: best=min(best,max(v@m[i]*side-ROOM,.6*w[i]+1.2)); w[i]=min(w[i],max(best-1.2,.6*w[i]))
                far[i,k]=best
            here=geo.LineString([p[i]-m[i]*w[i],p[i]+m[i]*w[i]])
            for j in tree.query(here,predicate='intersects'):
                a=np.diff(np.array(line[j].coords),axis=0)[0]
                if deck[j]: over[i]=True
                elif abs(unit(a)@m[i])>.5: ok[i]=False; report.append((name,'다리 표시 없는 길',streets[j][:6]))
        for k in (0,1): far[:,k]=np.minimum(even(low(far[:,k],1),2),far[:,k]+.6)
        if walled:                        # 옹벽은 물가 관계의 가장자리에 선다. 길과 겹치면 벽을 안으로
            w=np.minimum(w,np.maximum(far.min(1),6.)); far=np.stack((w,w),1)
        else: far=np.maximum(far,w[:,None]+1.2)
        ok[1:]&=np.hypot(*np.diff(p,axis=0).T)<3*STEP
        # 이웃한 단면이 엇갈리면 뺀다.
        for k,side in enumerate((1,-1)):
            e=p+m*side*far[:,k:k+1]; f=np.einsum('ij,ij->i',np.diff(e,axis=0),np.diff(p,axis=0))
            if (f<0).any(): report.append((name,'엇갈린 단면',int((f<0).sum())))
            for i in np.flatnonzero(f<.12*STEP**2): far[max(0,i-1):i+3,k]=np.minimum(far[max(0,i-1):i+3,k],w[max(0,i-1):i+3]+1.2)
        i=0
        while i<len(p):
            j=i
            while j<len(p) and ok[j]: j+=1
            if j-i>5: out.append(dict(name=name,depth=depth,walled=walled,rows=[[round(float(v),1) for v in (*p[k],w[k],*far[k])]+[int(over[k])] for k in range(i,j)]))
            i=j+1
    # 다른 물에 드는 끝은 그 물가에서 멈추고, 드는 쪽의 둑을 튼다(바깥 한계를 물가와 같게 둔다).
    for a in out:
        for b in out:
            if a is b or a['walled'] or b['walled']: continue
            q=np.array(b['rows']); tail=np.array(a['rows'][-1][:2]); d=np.hypot(*(q[:,:2]-tail).T)
            if d.min()>q[d.argmin(),2]+20: continue
            k=0
            while True:
                e=np.array(a['rows'][-1][:2]); d=np.hypot(*(q[:,:2]-e).T); k=d.argmin()
                if d[k]>=q[k,2]-1: break
                a['rows'].pop()
            t=np.gradient(q[:,:2],axis=0)[k]; t/=np.hypot(*t); left=(e-q[k,:2])@np.array([t[1],-t[0]])>0
            # 물가 바로 밖이 드는 물의 두 둑 사이인 단면만 튼다. 그 밖을 트면 땅의 옆면이 열린다.
            def normal(r): v=np.gradient(r[:,:2],axis=0); v/=np.hypot(*v.T)[:,None]; return np.stack((v[:,1],-v[:,0]),1)
            r=np.array(a['rows'][-30:]); v=normal(r); l,o=r[:,:2]+v*r[:,3:4],r[:,:2]-v*r[:,4:5]; side=1 if left else -1
            mouth=geo.union_all([geo.Polygon([l[i],l[i+1],o[i+1],o[i]]) for i in range(len(r)-1)]); v=normal(q)
            for i in np.flatnonzero(d<60):
                if mouth.contains(geo.Point(q[i,:2]+v[i]*side*(q[i,2]+2))): b['rows'][i][3 if left else 4]=b['rows'][i][2]
            a['into']=b['name']
    out[0]['into']='중랑천'
    for name,x0,x1 in LIDS:
        for s in out:
            if s['name']==name:
                for r in s['rows']:
                    if x0<r[0]<x1: r[5]=2
    return out,report
def smooth(streams):
    '''부용천 가의 땅을 고른다. 64 m 표고는 아파트를 땅으로 읽어 새말역 앞에 13 m 둔덕이 있다. 둑의 높이는 어림이다.'''
    dem=read('dem'); g={}
    for key,t in dem.items():
        a,b=map(int,key.split(','))
        for n,h in enumerate(t): g[a*64+n%65,b*64+n//65]=h
    r=np.array(next(s for s in streams if s['name']=='부용천')['rows']); r=r[(r[:,1]<-19700)&(r[:,0]<8500)&(r[:,0]>6800)]
    box=[(i,j) for i,j in g if r[:,0].min()-200<i*64<r[:,0].max()+200 and r[:,1].min()-200<j*64<r[:,1].max()+200]
    q=np.array(box)*64.; h=np.array([g[k] for k in box],float); d=np.hypot(q[:,None,0]-r[None,:,0],q[:,None,1]-r[None,:,1])
    base=np.array([np.percentile(h[d[:,i]<160],35) for i in range(len(r))])
    line=np.polyval(np.polyfit(np.arange(len(r)),base,1),np.arange(len(r)))   # 물은 고르게 내려간다
    near=d.argmin(1); away=d.min(1); k=np.clip((away-90)/70,0,1); k=k*k*(3-2*k)
    want=np.clip(h,line[near]-.5,line[near]+1+.06*np.maximum(0,away-40)); new=np.where(away<160,np.round(want*(1-k)+h*k),h)
    print('둑',line[0].round(1),'→',line[-1].round(1),'바뀐 높이',int((new!=h).sum()),'가장 크게',(new-h).min(),(new-h).max())
    for a,v in zip(box,new):
        for i in (a[0]>>6,(a[0]>>6)-1):
            for j in (a[1]>>6,(a[1]>>6)-1):
                u,w=a[0]-i*64,a[1]-j*64
                if u<=64 and w<=64 and (t:=dem.get(f'{i},{j}')): t[w*65+u]=int(v)
    Path(D+'seoul-dem.bin').write_bytes(gzip.compress(json.dumps(dem,separators=(',',':')).encode(),mtime=0))
if __name__=='__main__':
    out,report=build()
    for r in out: a=np.array(r['rows']); print(r['name'],len(a),'단면',a[0,:2],'→',a[-1,:2],'물 절반',a[:,2].min(),np.median(a[:,2]),a[:,2].max(),'둑',np.median(a[:,3]-a[:,2]).round(1),np.median(a[:,4]-a[:,2]).round(1),'다리 밑',int(a[:,5].sum()))
    for r in {str(r):r for r in report}.values(): print(*r)
    Path(D+'seoul-streams.bin').write_bytes(gzip.compress(json.dumps(out,ensure_ascii=False,separators=(',',':')).encode(),mtime=0))
    pickle.dump(out,open(T+'streams.pkl','wb'))
    if 'dem' in sys.argv: smooth(out)
