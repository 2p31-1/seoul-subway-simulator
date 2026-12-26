"""칸(2816 m) 하나의 동네를 만든다: 실제 윤곽 → 위성 건물 지도의 남은 자리 → 바닥, 골목, 담.
quarters.py [--keep] i,j …   --keep은 바닥 단계 직전 상태도 저장한다"""
import sys,pickle,time,random,os
from shapes import *
from gbm import patch
from floor import floor_plan,outline,cover
from sat import colour
from fore import yards
from scipy import ndimage as nd
PAD=64; REACH=1000
KIND=dict(villa=0,house=1,shop=2,hall=2,works=3,flats=4,farm=5,green=6,shed=7)
def raster(gs,x0,z0,n,res,buf=0.):
    """다각형을 격자로. 격자의 가운데 점이 안에 들면 참."""
    from rasterio.features import rasterize; from rasterio.transform import Affine
    gs=[g.buffer(buf) if buf else g for g in gs]; gs=[g for g in gs if not g.is_empty]
    if not gs: return np.zeros((n,n),bool)
    return rasterize(gs,out_shape=(n,n),transform=Affine(res,0,x0,0,res,z0),fill=0,default_value=1,all_touched=False,dtype='uint8')>0
class World:
    def __init__(s,tiles):
        # 전국 자료를 다 들고 있으면 몇 GB다. 만들 칸의 둘레 1.6 km만 남긴다
        t=time.time(); M=1600; box=[(i*FILE-M,j*FILE-M,(i+1)*FILE+M,(j+1)*FILE+M) for i,j in tiles]
        def near(x,z): return np.any([(x>a)&(x<c)&(z>b)&(z<d) for a,b,c,d in box],0)
        s.rows=read('buildings')+read('infill'); s.towers=[r for g in read('streets')[1].values() for r in g]
        s.streets=[r for v in read('streets')[0].values() for r in v]; s.yards=[r for v in read('yards').values() for r in v]
        s.lines=json.load(open(T+'courses.json'))
        d=np.load(T+'ov.npz',allow_pickle=True); wkb=d['wkb']; keep=[]
        for k in range(0,len(wkb),50000): keep.append(near(*geo.get_coordinates(geo.centroid(geo.from_wkb(wkb[k:k+50000]))).T))
        keep=np.concatenate(keep); s.og=geo.from_wkb(wkb[keep]); del wkb; bad=~geo.is_valid(s.og); s.og[bad]=geo.make_valid(s.og[bad]); s.ov={k:d[k][keep] for k in d.files if k!='wkb'}
        s.oc=geo.get_coordinates(geo.centroid(s.og))
        zones=geo.box(*np.array(box).T); geo.prepare(zones); s.osm=[]
        rows=pickle.load(open(T+'osm.pkl','rb'))
        for k in range(0,len(rows),50000):
            g=geo.from_wkb([r[3] for r in rows[k:k+50000]]); hit=np.any([geo.intersects(q,g) for q in zones],0)
            s.osm+=[(*rows[k+int(i)][:3],g[i]) for i in np.flatnonzero(hit)]
        del rows
        s.ot=geo.STRtree([o[3] for o in s.osm])
        s.masts=[r[:2] for r in json.loads(gzip.open(D+'seoul-power.bin').read())[0] if r[3]<2]
        s.valleys=valleys(1.2)
        s.gates=[(e['x'],e['z']) for e in json.load(open(W+'native/metal/src/port/data/subway-entrances.json'))]
        print('자료',round(time.time()-t,1),'초, 건물',len(s.og),'지도',len(s.osm),file=sys.stderr)
    def tracks(s,box):
        """[선, 터널 여부, 높이]"""
        out=[]
        for a in s.lines['lines'].values():
            a=np.array(a,float); m=(a[:,0]>box[0])&(a[:,0]<box[2])&(a[:,1]>box[1])&(a[:,1]<box[3])
            i=np.flatnonzero(m)
            for r in np.split(i,np.flatnonzero(np.diff(i)>1)+1):
                for q in np.split(r,np.flatnonzero(np.diff(a[r,3]))+1) if len(r) else []:
                    if len(q)>1: out.append((geo.LineString(a[q,:2]),bool(a[q[0],3])))
        return out
KEEP='sl sw x0 z0 n near hard ways areas frame out fp R_rail R_wet R_gate R_street R_old taken street R_green R_farm R_hold rows old R_alley alley wet fi fj info R_estate masts R_hall G fronts halls fore'.split()
RES=1.0; TILE=176; FILE=16*TILE            # 파일 하나는 176 m 칸 16×16
WIDE=dict(motorway=8,trunk=8,primary=8,secondary=6.5,tertiary=4.5,residential=2.6,unclassified=2.8,living_street=2.4,service=2.2,pedestrian=2.4,footway=1.,path=.8,steps=1.,cycleway=1.2,track=1.8,construction=4)
LANES=dict(residential=2.4,unclassified=2.6,living_street=2.2,service=1.9,pedestrian=2.2,track=1.5)   # 앱이 안 그리는 좁은 길의 반폭
RAIL=('rail','subway','light_rail','monorail','narrow_gauge','construction')
GREEN=dict(landuse=('forest','meadow','grass','cemetery','recreation_ground','village_green','flowerbed'),natural=('wood','scrub','grassland','heath','bare_rock','cliff'),leisure=('park','garden','golf_course','nature_reserve'))
FARM=('farmland','orchard','allotments','plant_nursery','vineyard')
HOLD=dict(landuse=('railway','military','quarry','construction','reservoir','basin'),amenity=('parking','bus_station','fuel'),leisure=('pitch','playground','stadium','sports_centre','track','swimming_pool'),railway=('platform','station','yard'),aeroway=('runway','taxiway','apron','aerodrome'),natural=('water','wetland','sand'),waterway=('riverbank','dock'))
SCHOOL=('school','kindergarten','university','college','hospital')
def on(tg,table): return any(tg.get(k) in v for k,v in table.items())
def surface(tg): return tg.get('tunnel','no') in ('no','building_passage') and tg.get('location')!='underground' and not str(tg.get('layer','0')).startswith('-')
def hashed(x,z,k=0): return random.Random((int(x)*73856093)^(int(z)*19349663)^k)
def rng_(p): return hashed(p.centroid.x,p.centroid.y,17)
def make(w,fi,fj):
    t0=time.time(); X,Z=fi*FILE,fj*FILE; x0,z0=X-PAD,Z-PAD; n=FILE+2*PAD; box=(x0,z0,x0+n,z0+n)
    grid=lambda gs,buf=0.: raster(gs,x0,z0,n,RES,buf)
    frame=geo.box(*box)
    tr=w.tracks((x0-REACH,z0-REACH,x0+n+REACH,z0+n+REACH))
    if not tr: return None
    zone=geo.union_all([geo.simplify(g,3).buffer(300 if u else REACH,quad_segs=4) for g,u in tr]).intersection(frame)
    # 지붕을 씌운 큰 지상역은 선형에 지하로 적혀 있다. 그 둘레는 지상처럼 넓게 본다
    c_=w.oc; hub=[w.og[i].buffer(REACH) for i in np.flatnonzero((w.ov['class']=='train_station')&(c_[:,0]>x0-REACH)&(c_[:,0]<x0+n+REACH)&(c_[:,1]>z0-REACH)&(c_[:,1]<z0+n+REACH)) if geo.area(w.og[i])>9000 and any(u and g.intersects(w.og[i]) for g,u in tr)]
    if hub: zone=geo.union_all([zone,*hub]).intersection(frame)
    if zone.is_empty or not zone.intersects(geo.box(X,Z,X+FILE,Z+FILE)): return None
    near=grid([zone])
    # ---- 비켜 갈 것
    rows=[r for r in w.rows if x0-60<r[0]<x0+n+60 and z0-60<r[1]<z0+n+60]; old=footprints(rows) if rows else np.array([],object)
    tw=[r for r in w.towers if x0-60<r[0]<x0+n+60 and z0-60<r[1]<z0+n+60]; oldt=footprints(tw) if tw else np.array([],object)
    st=[r for r in w.streets if x0-60<r[0]<x0+n+60 and z0-60<r[1]<z0+n+60]
    sl=[geo.LineString([r[:2],r[2:4]]) for r in st if r[:2]!=r[2:4]]; sw=[r[4]/2 for r in st if r[:2]!=r[2:4]]
    os_=[w.osm[i] for i in w.ot.query(frame)]
    ways=[(tg,g) for k,_,tg,g in os_ if k=='w' and surface(tg)]; areas=[(tg,g) for k,_,tg,g in os_ if k=='a']
    street=[l.buffer(q,cap_style='flat') for l,q in zip(sl,sw)]
    rail=[g.buffer(7.5) for tg,g in ways if tg.get('railway') in RAIL]+[geo.LineString([r[:2],r[2:4]]).buffer(6.5) for r in w.yards if box[0]<r[0]<box[2] and box[1]<r[1]<box[3] and r[:2]!=r[2:4]]
    rail+=[g.buffer(15) for g,u in tr if not u]
    rail=[g for g in rail if g.intersects(frame)]
    alley=[(g,LANES[tg['highway']],tg) for tg,g in ways if tg.get('highway') in LANES and not tg.get('area') and tg.get('service') not in ('parking_aisle',)]
    osmroad=[g.buffer(WIDE[tg['highway']],cap_style='flat') for tg,g in ways if tg.get('highway') in WIDE and not tg.get('area')]
    wet=[g for tg,g in areas if tg.get('natural')=='water' or tg.get('waterway') in('riverbank','dock')]+[g.buffer(3) for tg,g in ways if tg.get('waterway') in('stream','river','canal','ditch','drain')]
    wet+=[g for g in w.valleys if g.intersects(frame)]
    hold=[g for tg,g in areas if on(tg,HOLD)]; green=[g for tg,g in areas if on(tg,GREEN)]; farm=[g for tg,g in areas if tg.get('landuse') in FARM]
    works=grid([g for tg,g in areas if tg.get('landuse')in('industrial','port')]); trade=grid([g for tg,g in areas if tg.get('landuse')in('commercial','retail') or tg.get('amenity')=='marketplace'])
    gates=[geo.Point(p).buffer(9) for p in w.gates if box[0]<p[0]<box[2] and box[1]<p[1]<box[3]]
    fore=[g for g in yards(w.lines) if g.intersects(frame)]; gates+=fore; hold=hold+[g.buffer(45) for g in fore]      # 역 정면 모델이 까는 앞마당. 그 둘레에는 추정한 집을 놓지 않는다
    study=[g for tg,g in areas if tg.get('amenity') in SCHOOL]; hold=hold+study      # 학교에는 추정한 집 대신 3-3의 교사를 놓는다
    R_old=grid(list(old)+list(oldt)); R_oldw=grid(list(old)+list(oldt),1.2); R_street=grid(street,1.6); R_rail=grid(rail); R_wet=grid(wet)
    R_green=grid(green); R_farm=grid(farm); R_hold=grid(hold); R_gate=grid(gates); R_alley=grid(osmroad)
    # 역 건물과 승강장은 앱이 따로 만든다. 단지와 큰 건물 둘레에는 추정한 집을 놓지 않는다
    c_=w.oc; q_=np.flatnonzero((c_[:,0]>x0)&(c_[:,0]<x0+n)&(c_[:,1]>z0)&(c_[:,1]<z0+n)); k_=w.ov['class'][q_]
    R_hall=grid([w.og[i].buffer(14) for i,k in zip(q_,k_) if k=='train_station']+[g.buffer(10) for tg,g in areas if tg.get('railway')=='platform' and surface(tg)])
    tall=[g for g,r in zip(old,rows) if len(r)>6 and (r[6]==1 or r[5]>28)]+[w.og[i] for i,k in zip(q_,k_) if k in('apartments','dormitory') and geo.area(w.og[i])>260]
    tt=geo.STRtree(tall) if tall else None
    estate=[g for tg,g in areas if tt is not None and tg.get('landuse')=='residential' and g.area<600000 and (len(tt.query(g,'intersects'))>=3 or tg.get('residential')=='apartments')]
    R_estate=grid(estate+[g.buffer(20) for g in tall]+[g.buffer(9) for g in list(old)+[w.og[i] for i in q_ if w.ov['src'][i]=='OpenStreetMap'] if geo.area(g)>900])
    R_wet|=nd.binary_dilation(cover(x0,z0,n,1)==1,iterations=2)      # 앱이 물로 그리는 16 m 칸
    hard=R_street|R_rail|R_wet|R_gate|R_oldw|R_hall|~near
    soft=hard|R_alley|R_hold|R_green|R_farm|R_estate
    out=[]; taken=np.zeros((n,n),bool); fp=[]; masts=[p for p in w.masts if box[0]<p[0]<box[2] and box[1]<p[1]<box[3]]
    def cells(p,buf=0.):
        a,b,c,d=geo.bounds(p); a,b,c,d=int(a-buf-x0),int(b-buf-z0),int(c+buf-x0)+2,int(d+buf-z0)+2
        a,b=max(a,0),max(b,0); c,d=min(c,n),min(d,n)
        if c<=a or d<=b: return None
        xx,zz=np.meshgrid(np.arange(a,c)+.5+x0,np.arange(b,d)+.5+z0); q=p.buffer(buf,join_style='mitre') if buf else p
        geo.prepare(q); return slice(b,d),slice(a,c),geo.contains_xy(q,xx,zz)
    def poly(r,ring=None):
        return geo.Polygon(np.asarray(ring)+[r[0],r[1]]) if ring is not None else footprints([[*r[:4],r[4]*1000]])[0]
    def put(r,ring,src,floors,group,q):
        s=cells(q,.6)
        if s: taken[s[0],s[1]]|=s[2]
        out.append(dict(r=r,ring=ring,src=src,floors=floors,group=group)); fp.append(q)
    # 광명은 승강장이 땅 밑이지만 역 건물은 땅 위에 있다
    fronts=sorted({(q[2],q[3]) for v in w.lines['stations'].values() for q in v if (not q[4] or q[1]=='P144-1') and box[0]-300<q[2]<box[2]+300 and box[1]-300<q[3]<box[3]+300})
    halls=[w.og[i] for i,k in zip(q_,k_) if k=='train_station' and any(w.og[i].distance(geo.Point(p))<260 for p in fronts)]
    # ---- 1. 실제 윤곽. OSM 먼저, 그다음 위성 판독
    c=w.oc; m=(c[:,0]>x0)&(c[:,0]<x0+n)&(c[:,1]>z0)&(c[:,1]<z0+n); idx=np.flatnonzero(m)
    cls=w.ov['class']; sub=w.ov['subtype']; isosm=w.ov['src']=='OpenStreetMap'; area=geo.area(w.og[idx]); near_old=geo.STRtree(old) if len(old) else None
    order=sorted(range(len(idx)),key=lambda k:(not isosm[idx[k]],-area[k])); stat=dict(osm=0,ea=0,lot=0,hit=0)
    SKIP={'roof','carport','construction','train_station','bridge_structure','transportation','grandstand','stadium','parking','military','storage_tank','silo'}
    for k in order:
        i=idx[k]
        if area[k]<(14 if isosm[i] else 20) or cls[i] in SKIP or w.ov['is_underground'][i]: continue
        for whole in geo.get_parts(w.og[i]):
            if whole.geom_type!='Polygon' or whole.area<14: continue
            if near_old is not None and len(near_old.query(whole,'intersects')):
                h=near_old.query(whole,'intersects')
                if sum(whole.intersection(old[q]).area for q in h)>.12*whole.area: stat['hit']+=1; continue
            parts=[]; big=20000 if isosm[i] else 420
            s=cells(whole)
            if s is None or not s[2].any(): continue
            if not isosm[i] and works[s[0],s[1]][s[2]].mean()>.5: big=2600
            if big==420 and rect(whole)[3]>45 and rect(whole)[2]<19: big=1300     # 아파트 한 동
            split(whole,big,13,parts) if whole.area>big else parts.append(whole)
            for p in parts:
                r,ring=tidy(p) or (None,None)
                if r is None or min(r[2:4])<3.2 or max(r[2:4])>190: continue
                q=poly(r,ring); done=False
                for grow in (1,.88,.74):
                    for dx,dz in ((0,0),(1.5,0),(-1.5,0),(0,1.5),(0,-1.5),(2.5,2.5),(-2.5,2.5),(2.5,-2.5),(-2.5,-2.5)):
                        a=geo.transform(q,lambda v:(v-r[:2])*grow+r[:2]+[dx,dz]); s=cells(a)
                        if s is None or not s[2].any(): break
                        if not ((hard|taken)[s[0],s[1]] if False else (hard[s[0],s[1]]|taken[s[0],s[1]]))[s[2]].any(): done=True; break
                    if done: break
                if not done: continue
                r=[r[0]+dx,r[1]+dz,r[2]*grow,r[3]*grow,r[4]]; ring=None if ring is None else np.asarray(ring)*grow
                f=w.ov['num_floors'][i]; h=w.ov['height'][i]; f=f or (round(h/3.2) if h else 0)
                grp='green' if cls[i] in('greenhouse','glasshouse') else 'flats' if cls[i] in('apartments','dormitory') else 'works' if sub[i]=='industrial' or cls[i] in('warehouse','industrial','factory','hangar') else 'shop' if sub[i]=='commercial' else 'shed' if cls[i] in('shed','garage','hut','barn','farm_auxiliary','toilets') else 'house' if cls[i] in('house','detached') else None
                put(r,ring,1 if isosm[i] else 2,int(f or 0),grp,poly(r,ring)); stat['osm' if isosm[i] else 'ea']+=1
    # ---- 2. 방향의 들판: 이웃한 집과 길에서
    F=32; m=n//F+1; field=np.zeros((m,m),complex)
    def vote(x,z,t,q):
        a,b=int((z-z0)//F),int((x-x0)//F)
        if 0<=a<m and 0<=b<m: field[a,b]+=q*np.exp(4j*t)
    for o in out: vote(o['r'][0],o['r'][1],o['r'][4],math.sqrt(o['r'][2]*o['r'][3]))
    for r in rows: vote(r[0],r[1],r[4]*.001,math.sqrt(r[2]*r[3]))
    for g in sl+[a[0] for a in alley]:
        e=geo.get_coordinates(geo.segmentize(g,20)); v=np.diff(e,axis=0)
        for (a,b),(dx,dz) in zip(e[:-1]+v/2,v): vote(a,b,math.atan2(dz,dx),.35*math.hypot(dx,dz))
    field=nd.gaussian_filter(field.real,1.3)+1j*nd.gaussian_filter(field.imag,1.3)
    # ---- 3. 위성 건물 지도에 있는데 비어 있는 자리
    G=patch(*box,RES); free=G&~soft; free&=~nd.binary_dilation(taken,iterations=1)
    lab,k=nd.label(nd.binary_opening(free,iterations=3)); size=np.bincount(lab.ravel()); size[0]=0; free&=nd.binary_dilation(size[lab]>220,iterations=5)
    core=nd.uniform_filter(free.astype(np.float32),7)
    C=48
    for a in range(n//C):
        for b in range(n//C):
            s=core[a*C:a*C+C,b*C:b*C+C]
            if (s>.75).sum()<30: continue
            cx,cz=x0+(b+.5)*C,z0+(a+.5)*C; t=np.angle(field[min(m-1,int((a+.5)*C//F)),min(m-1,int((b+.5)*C//F))])/4
            rng=hashed(cx,cz); ct,sn=math.cos(t),math.sin(t); W=works[int(cz-z0),int(cx-x0)]
            if rng.random()<.5: ct,sn=-sn,ct; t+=math.pi/2
            v=-C*.72; row=0
            while v<C*.72:
                l=rng.uniform(24,40) if W else rng.uniform(8.5,15); u=-C*.72+rng.random()*3
                while u<C*.72:
                    wd=rng.uniform(15,26) if W else rng.choice((rng.uniform(7,9.5),rng.uniform(8.5,12),rng.uniform(11,16)))
                    mu,mv=u+wd/2,v+l/2; px,pz=cx+mu*ct-mv*sn,cz+mu*sn+mv*ct
                    if abs(px-cx)>C/2 or abs(pz-cz)>C/2: u+=2; continue
                    fu=np.linspace(-.5,.5,6 if not W else 10)*wd; fv=np.linspace(-.5,.5,6 if not W else 14)*l; uu,vv=np.meshgrid(fu,fv)
                    ix=(px+uu*ct-vv*sn-x0).astype(int); iz=(pz+uu*sn+vv*ct-z0).astype(int)
                    if ix.min()<0 or iz.min()<0 or ix.max()>=n or iz.max()>=n: u+=2; continue
                    if free[iz,ix].mean()<.8 or taken[iz,ix].any() or soft[iz,ix].any(): u+=1.5; continue
                    r=[px,pz,wd,l,t]; q=poly(r); s=cells(q)
                    if (soft[s[0],s[1]]|taken[s[0],s[1]])[s[2]].any(): u+=1.5; continue
                    put(r,None,3,0,'works' if W else None,q); stat['lot']+=1
                    u+=wd+rng.choice((1.0,1.0,1.3,1.6,3.2))
                v+=l+(rng.uniform(5,7) if W else 1.2 if row%2==0 else 3.6); row+=1
    # ---- 3-1. 넓은 지붕 하나로 보이는 자리(위성에서 밝고 고르며 둘레에 작은 집이 없다)
    small=nd.uniform_filter((R_old|taken).astype(np.float32),91); tone=colour(x0,z0,n//4,4.).mean(-1); tone=np.repeat(np.repeat(tone,4,0),4,1)
    hall=G&~nd.binary_dilation(hard,iterations=2)&~nd.binary_dilation(taken,iterations=3)&~R_hold; hall=nd.binary_opening(hall,iterations=9)
    lab,k=nd.label(hall)
    for s_,i in zip(nd.find_objects(lab),range(1,k+1)):
        m_=lab[s_]==i; a_=m_.sum()
        if a_<1800 or small[s_][m_].mean()>.12 or tone[s_][m_].mean()<150: continue
        for p in outline(m_,x0+s_[1].start,z0+s_[0].start,1,3.,1500):
            r,ring=tidy(p.buffer(-1)) or (None,None)
            if r is None or min(r[2:4])<22 or max(r[2:4])>185: continue
            for grow in (1,.93,.86,.78):
                r_=[r[0],r[1],r[2]*grow,r[3]*grow,r[4]]; ring_=None if ring is None else np.asarray(ring)*grow; q=poly(r_,ring_); s=cells(q)
                if s is not None and not (hard|taken)[s[0],s[1]][s[2]].any(): put(r_,ring_,3,rng_(q).choice((2,3,3,4)),'hall',q); stat['hall']=stat.get('hall',0)+1; break
    # ---- 3-3. 학교와 병원: 위성 건물 지도의 덩어리를 통째로 한 건물로(층수는 추정)
    yard=grid(study)&G&~nd.binary_dilation(hard|taken,iterations=2); yard=nd.binary_opening(yard,iterations=4)
    for p in outline(yard,x0,z0,1,2.5,260):
        parts=[]; split(p,3600,14,parts) if p.area>3600 else parts.append(p)
        for p in parts:
            r,ring=tidy(p) or (None,None)
            if r is None or min(r[2:4])<8 or max(r[2:4])>150: continue
            for grow in (1,.9,.8,.7):
                r_=[r[0],r[1],r[2]*grow,r[3]*grow,r[4]]; ring_=None if ring is None else np.asarray(ring)*grow; q=poly(r_,ring_); s=cells(q)
                if s is not None and s[2].any() and not (hard|taken)[s[0],s[1]][s[2]].any(): put(r_,ring_,3,4 if q.area>500 else 2,'villa',q); stat['school']=stat.get('school',0)+1; break
    # ---- 3-2. 집 사이에 남은 자리: 위성에서는 건물인데 윤곽이 없는 곳. 큰 것부터 작은 집을 넣는다
    room=G&~soft&~nd.binary_dilation(taken,iterations=1); deep=nd.distance_transform_edt(room); zz,xx=np.nonzero(deep[::2,::2]>=2.9); zz*=2; xx*=2
    order=np.argsort(-np.minimum(deep[zz,xx],7)+((xx*73856093^zz*19349663)&1023)/1023,kind='stable'); full=~room
    for k in order:
        iz,ix=zz[k],xx[k]
        if full[iz,ix]: continue
        t=np.angle(field[min(m-1,iz//F),min(m-1,ix//F)])/4; rng=hashed(ix+x0,iz+z0,13); px,pz=x0+ix+.5,z0+iz+.5
        if rng.random()<.5: t+=math.pi/2
        ct,sn=math.cos(t),math.sin(t); sizes=((13,10.5),(11,9.5),(9.5,8.5),(8.5,7),(7,6.2),(6,5.4))
        for wd,l in sizes[int(rng.random()*2.2) if deep[iz,ix]>5 else 2:]:
            uu,vv=np.meshgrid(np.linspace(-.5,.5,int(wd)+1)*wd,np.linspace(-.5,.5,int(l)+1)*l); a,b=(px+uu*ct-vv*sn-x0).astype(int),(pz+uu*sn+vv*ct-z0).astype(int)
            if a.min()<0 or b.min()<0 or a.max()>=n or b.max()>=n or full[b,a].any(): continue
            r=[px,pz,wd,l,t]; q=poly(r); s=cells(q)
            if full[s[0],s[1]][s[2]].any(): continue
            put(r,None,3,0,None,q); s=cells(q,1.); full[s[0],s[1]]|=s[2]; stat['fill']=stat.get('fill',0)+1; break
    # 1 m 격자로 비킨 두 집이 모서리에서 겹치면 작은 쪽을 뺀다
    a,b=geo.STRtree(fp).query(fp,'intersects') if fp else ([],[]); drop={i if fp[i].area<fp[j].area else j for i,j in zip(a,b) if i<j and fp[i].intersection(fp[j]).area>.5}
    out=[o for i,o in enumerate(out) if i not in drop]; fp=[q for i,q in enumerate(fp) if i not in drop]
    # ---- 4. 갈래와 층수(추정)
    R_study=grid(study); dense=nd.uniform_filter((R_old|taken).astype(np.float32),121)
    wide=[(g,q) for g,q in zip(sl,sw) if q>=4.8]; wt=geo.STRtree([g for g,_ in wide]) if wide else None
    for o,q in zip(out,fp):
        x,z,wd,l=o['r'][:4]; iz,ix=min(n-1,max(0,int(z-z0))),min(n-1,max(0,int(x-x0))); a=wd*l; rng=hashed(x,z,7); road=0
        if wt is not None:
            for k in wt.query(q,'dwithin',distance=26):
                if q.distance(wide[k][0])<wide[k][1]+9: road=max(road,wide[k][1]*2)
        g=o['group']; d=dense[iz,ix]
        if g is None:
            if R_farm[iz,ix] and l>4*wd and wd<10: g='green'
            elif works[iz,ix] and a>90: g='works'
            elif l>38 and 10<wd<19 and not trade[iz,ix]: g='flats'
            elif a<26: g='shed'
            elif (road>=9 or trade[iz,ix]) and a>=70 and d>.07: g='shop'
            elif d<.07: g='farm'
            elif a<78: g='house'
            elif a>900: g='works'
            else: g='villa'
        if R_study[iz,ix] and g in('works','shop','flats'): g='villa'; o['floors']=o['floors'] or (4 if a>500 else 2)      # 교사와 체육관
        if not o['floors']:
            o['guess']=True
            o['floors']=dict(green=1,shed=1,farm=1).get(g) or (rng.choice((1,1,2)) if g=='works' else rng.choice((1,1,2,2,2)) if g=='house' else (rng.choice((3,4,4,5,5)) if a>125 else rng.choice((2,3,3,4))) if g=='villa' else rng.choice((5,5,5,12,15)) if g=='flats' else min(9,max(2,rng.choice((2,3,3,4,4,5))+(1 if road>=16 else 0)+(1 if a>220 else 0)-(1 if a<95 else 0))))
        o['kind']=KIND[g]
    info=dict(stat=stat,cover=[float((R_old&near).sum()/max(1,(G&near).sum())),float(((R_old|taken)&near).sum()/max(1,(G&near).sum()))],secs=round(time.time()-t0,1))
    if '--keep' in sys.argv: pickle.dump({k:v for k,v in locals().items() if k in KEEP},open(T+f'ctx-{fi}_{fj}.pkl','wb'),5)
    extra={}; ground=floor_plan({**locals(),'hashed':hashed}); info['secs']=round(time.time()-t0,1)
    return dict(at=(fi,fj),out=out,fp=fp,ground=ground,info=info,**extra)
if __name__=='__main__':
    w=World([tuple(map(int,a.split(','))) for a in sys.argv[1:] if a[:2]!='--']); os.makedirs(T+'gen',exist_ok=True)
    for a in sys.argv[1:]:
        if a[:2]=='--': continue
        i,j=map(int,a.split(',')); d=make(w,i,j)
        if d: pickle.dump(d,open(T+f'gen/{i}_{j}.pkl','wb'),5); print(a,d['info'],len(d['ground']),*(len(d[k]) for k in('walls','trees','cars','stalls','poles','spans','things')),flush=True)
        else: print(a,'없음')
