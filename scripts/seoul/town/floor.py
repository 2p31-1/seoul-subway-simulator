"""바닥, 골목, 주차장, 텃밭, 담, 나무, 세운 차. gen.make 의 지역 변수를 받아 쓴다."""
import struct
from shapes import *
from rasterio.features import shapes as vector
from rasterio.transform import Affine
from scipy import ndimage as nd
FLOOR,ALLEY,PARK,SOIL,LAWN,PLOT,PITCH=range(7)
_cover={}
def cover(x0,z0,n,res=2):
    """앱의 땅 덮개(16 m 칸)를 res m 격자로."""
    if not _cover:
        b=gzip.open(D+'seoul-cover.bin').read(); k,=struct.unpack('<I',b[:4]); names=json.loads(b[4:4+k])
        for i,s in enumerate(names): _cover[tuple(map(int,s.split(',')))]=np.frombuffer(b,np.uint8,65536,4+k+65536*i).reshape(256,256)
    q=(np.arange(n//res)+.5)*res; c=((q+x0)//16).astype(int); r=((q+z0)//16).astype(int); out=np.zeros((len(r),len(c)),np.uint8)
    for i in np.unique(c>>8):
        for j in np.unique(r>>8):
            t=_cover.get((int(i),int(j)))
            if t is None: continue
            a,b=np.flatnonzero(r>>8==j),np.flatnonzero(c>>8==i); out[np.ix_(a,b)]=t[np.ix_(r[a]&255,c[b]&255)]
    return out
def outline(m,x0,z0,res,tol,least):
    """참인 칸을 다각형으로."""
    g=[geo.Polygon(s['coordinates'][0],s['coordinates'][1:]) for s,v in vector(m.astype(np.uint8),mask=m,transform=Affine(res,0,x0,0,res,z0)) if v]
    out=[]
    for p in g:
        if p.area<least: continue
        p=geo.make_valid(geo.simplify(geo.Polygon(p.exterior,[h for h in p.interiors if geo.Polygon(h).area>max(30,least/3)]),tol))
        out+=[q for q in geo.get_parts(p) if q.geom_type=='Polygon' and q.area>=least]
    return out
def polys(g): return [p for p in geo.get_parts(g) if p.geom_type=='Polygon' and p.area>4] if g is not None else []
def floor_plan(L):
    x0,z0,n=L['x0'],L['z0'],L['n']; near,hard=L['near'],L['hard']; ways,areas=L['ways'],L['areas']; frame=L['frame']
    RND=L['hashed']; out,fp=L['out'],L['fp']; ground=[]; walls=[]; trees=[]; cars=[]
    R_rail,R_wet,R_gate,R_street=L['R_rail'],L['R_wet'],L['R_gate'],L['R_street']
    solid=L['R_old']|L['taken']; grid=L['grid']; build=geo.STRtree(list(L['old'])+fp); shapes_=list(L['old'])+fp
    two=lambda a:a[::2,::2]
    lane=grid(L['street'],-.3); ban=R_rail|R_wet|R_gate|~near; stop=ban|lane
    # 집이 모인 자리: 건물에서 8 m 안을 이어 붙인다
    c=cover(x0,z0,n); built=c==0
    d=nd.distance_transform_edt(~two(solid)); close=nd.distance_transform_edt(d<=4.5)>4.5
    green=two(L['R_green']); farm=two(L['R_farm']); town=(close|(built&(d<14)))&~green&~farm|(built&~green&~farm&(d<30))
    paved=nd.binary_opening(town&~two(stop),iterations=1)
    # ---- 아파트 단지: 동 둘레는 잔디, 단지 길은 아스팔트
    flats=[p for r,p in zip(L['rows'],L['old']) if len(r)>6 and r[6]==1]+[p for o,p in zip(out,fp) if o['kind']==4]
    estates=[g for tg,g in areas if tg.get('landuse')=='residential' and g.area<400000 and sum(q.within(g) for q in flats)>=2] if flats else []
    lawn=np.zeros_like(paved)
    if flats:
        yard=grid([geo.union_all([p.buffer(11,join_style='mitre') for p in flats])]); inside=grid(estates) if estates else np.zeros((n,n),bool)
        lawn=two((yard|inside)&~solid&~stop&~L['R_alley'])
        lawn&=nd.distance_transform_edt(~two(grid([p for p in flats])))<9
        lawn=nd.binary_opening(lawn,iterations=1); paved&=~lawn
    # ---- 빈 터: 바닥 가운데 집도 길도 없는 자리. 넓이와 집의 촘촘함으로 쓰임을 추정
    hole=paved&(d>3.2)&~nd.binary_dilation(two(L['R_alley']|lane),iterations=1); hole=nd.binary_opening(hole,iterations=2)
    inland=two(L['R_estate']) if 'R_estate' in L else two(grid([p.buffer(30) for p in flats])) if flats else np.zeros_like(hole)
    lab,k=nd.label(hole); spare={}
    for s,i in zip(nd.find_objects(lab),range(1,k+1)):
        m=lab[s]==i; a=m.sum()*4
        if a<110: continue
        cx,cz=x0+(s[1].start+s[1].stop),z0+(s[0].start+s[0].stop); r=RND(cx,cz,3).random()
        dens=built[s][m].mean(); kind=(PARK if r<.42 else SOIL if r<.6 else PLOT if r<.72 else None) if a<1600 and dens>.5 else (PLOT if r<.45 else SOIL if r<.75 else None) if a<2600 else None
        if a<2600 and inland[s][m].mean()>.4: kind=PARK if r<.5 else LAWN
        if kind is not None: spare.setdefault(kind,np.zeros_like(hole))[s]|=m
    # ---- 실제 자료의 주차장, 운동장, 밭
    cut=geo.union_all([g for g in L['street']]+[q.buffer(.3) for q in L['wet']]) if L['street'] else None
    def real(gs,cls,least=40):
        res=[]
        for g in gs:
            g=g.intersection(frame)
            if g.is_empty: continue
            if cut is not None: g=g.difference(cut)
            for p in polys(g):
                i=[shapes_[q] for q in build.query(p,'intersects')]
                if i: p=p.difference(geo.union_all(i))
                res+=[q for q in polys(p) if q.area>=least]
        res=[p for p in res if (lambda s:s is not None and s[2].any() and not ban[s[0],s[1]][s[2]].any())(L['cells'](p))]
        ground.extend((cls,p,1) for p in res); return res
    lots=real([g for tg,g in areas if tg.get('amenity')=='parking' and tg.get('parking','surface') in('surface','street_side','lane')],PARK)
    real([g for tg,g in areas if tg.get('leisure')=='pitch'],PITCH); real([g for tg,g in areas if tg.get('landuse') in('allotments','plant_nursery')],PLOT)
    school=real([g for tg,g in areas if tg.get('amenity')=='school'],PITCH,900)
    real([g for tg,g in areas if tg.get('landuse') in('construction','brownfield')],SOIL)
    known=two(grid([g[1] for g in ground])) if ground else np.zeros_like(paved)
    # ---- 앱이 그리지 않는 좁은 길
    al=[g.buffer(w,cap_style='round',quad_segs=2) for g,w,_ in L['alley'] if g.intersects(frame)]
    if al:
        g=geo.union_all(al).intersection(frame); i=[shapes_[q].buffer(.2) for q in build.query(g,'intersects')]
        g=g.difference(geo.union_all(i+([cut.buffer(-.4)] if cut is not None else [])))
        ok=outline(~nd.binary_dilation(two(ban),iterations=1),x0,z0,2,1.5,50); g=g.intersection(geo.union_all(ok))
        ground.extend((ALLEY,geo.simplify(p,.25),1) for p in polys(g)); known|=two(grid(al))
    for cls,m in spare.items():
        ps=outline(m&~known,x0,z0,2,2.3,90); ground.extend((cls,p,0) for p in ps)
        if cls==PARK: lots+=ps
    ground.extend((LAWN,p,0) for p in outline(lawn&~known,x0,z0,2,2.1,24))
    ground.extend((FLOOR,p,0) for p in outline(nd.binary_dilation(paved|known&~two(stop),iterations=1)&~two(ban)&~lawn,x0,z0,2,2.3,50))
    # ---- 주차 칸과 차. 가장 작은 네모의 긴 변을 따라 두 줄씩
    stalls=[]
    for p in lots:
        r=rect(p)
        if not r or r[2]<5.4: continue
        x,z,w,l,t,_=r; rng=RND(x,z,5); q=geo.buffer(p,-.25); geo.prepare(q); ct,sn=math.cos(t),math.sin(t); u=-w/2+2.7; k=0
        while u<=w/2-2.6:
            for i in range(int(l/2.5)):
                v=-l/2+1.4+i*2.5; cx,cz=x+u*ct-v*sn,z+u*sn+v*ct
                c4=[(cx+a*ct-b*sn,cz+a*sn+b*ct) for a in(-2.4,2.4) for b in(-1.2,1.2)]
                if all(geo.contains_xy(q,*e) for e in c4):
                    stalls.append((cx,cz,t))
                    if rng.random()<.62: cars.append((cx,cz,t+(math.pi if rng.random()<.35 else 0),rng.randrange(256)))
            u+=(11.2 if k%2==0 else 5.0) if w>14 else 5+6; k+=1
    # ---- 골목 가장자리에 한 대씩
    for g,wd,tg in L['alley']:
        if wd<2.1 or tg.get('highway')=='pedestrian' or not g.intersects(frame): continue
        s=RND(*geo.get_coordinates(g)[0],9); t=s.uniform(6,30)
        while t<g.length-6:
            a,b=g.interpolate(t-1),g.interpolate(t+1); an=math.atan2(b.y-a.y,b.x-a.x); side=s.choice((-1,1)); o=wd-.55
            cx,cz=(a.x+b.x)/2-math.sin(an)*o*side,(a.y+b.y)/2+math.cos(an)*o*side; ix,iz=int(cx-x0),int(cz-z0)
            if 4<ix<n-4 and 4<iz<n-4 and not (stop|solid)[iz-2:iz+3,ix-2:ix+3].any(): cars.append((cx,cz,an,s.randrange(256)))
            t+=s.uniform(14,70)
    # ---- 담: 단독주택의 마당, 공장의 둘레
    blocked=stop|L['R_alley']
    def fence(p,kind,gap):
        e=geo.get_coordinates(p.exterior); s=RND(*e[0],11); skip=s.randrange(max(1,len(e)-1))
        for i,(a,b) in enumerate(zip(e[:-1],e[1:])):
            h=math.hypot(*(b-a))
            if h<1.2: continue
            k=max(1,int(h/6)); 
            for j in range(k):
                u,v=a+(b-a)*j/k,a+(b-a)*(j+1)/k
                if i==skip and j==k//2 and h>gap: v=u+(v-u)*max(0,(h/k-gap)/(h/k))
                q=np.linspace(u,v,5); ix,iz=(q[:,0]-x0).astype(int),(q[:,1]-z0).astype(int)
                if ix.min()<1 or iz.min()<1 or ix.max()>=n-1 or iz.max()>=n-1 or (blocked|solid)[iz,ix].any() or np.hypot(*(v-u))<.8: continue
                walls.append((*u,*v,kind))
    homes=[p for o,p in zip(out,fp) if o['kind']==1]
    if homes: 
        yard=geo.union_all([p.buffer(1.7,join_style='mitre') for p in homes])
        for p in polys(yard): fence(geo.simplify(p,.4),RND(*p.centroid.coords[0]).choice((0,0,1,1,2)),1.3)
        for o,p in zip(out,fp):
            if o['kind']==1 and RND(*o['r'][:2],4).random()<.3:
                r=o['r']; tx,tz=r[0]+math.cos(r[4])*(r[2]/2+1.1),r[1]+math.sin(r[4])*(r[2]/2+1.1); ix,iz=int(tx-x0),int(tz-z0)
                if 2<ix<n-2 and 2<iz<n-2 and not (blocked|solid)[iz,ix]: trees.append((tx,tz,RND(tx,tz).uniform(2.6,4.6)))
    for p in polys(geo.union_all([p.buffer(6,join_style='mitre') for o,p in zip(out,fp) if o['kind']==3 and o['r'][2]*o['r'][3]>250])) : fence(geo.simplify(p,1),3,7)
    # ---- 나무: 단지의 잔디, 빈 터 가장자리
    dist=nd.distance_transform_edt(lawn)
    for a in range(0,lawn.shape[0]-4,4):
        for b in range(0,lawn.shape[1]-4,4):
            if lawn[a+2,b+2] and dist[a+2,b+2]>=1.4:
                r=RND(a+L['fi']*9973,b+L['fj']*7919,6)
                if r.random()<.42: trees.append((x0+2*b+4+r.uniform(-2,2),z0+2*a+4+r.uniform(-2,2),r.uniform(4,8.5)))
    L['extra'].update(walls=walls,trees=trees,cars=cars,stalls=stalls)
    return ground
