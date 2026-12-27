"""바닥, 골목, 주차장, 텃밭, 담, 나무, 세운 차. gen.make 의 지역 변수를 받아 쓴다."""
import struct
from shapes import *
from rasterio.features import shapes as vector
from rasterio.transform import Affine
from scipy import ndimage as nd
from sat import colour,leaf
FLOOR,ALLEY,PARK,SOIL,LAWN,PLOT,PITCH,PLAZA=range(8)
LAWNS=[[(-15662.4, 496.2), (-15693.6, 478.9), (-15672.7, 441.3), (-15636.0, 461.7), (-15647.6, 482.7), (-15653.2, 479.6)]]      # 김포공항 1번 출구 왼쪽과 뒤(28665)
FOREST=2      # seoul-cover.bin의 숲. 그 나무는 앱이 심는다
TREE,LAMP,POT,BENCH,POST,KIOSK,TAXI,SHELTER=range(8)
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
def yards(floors,homes):
    """바닥을 가장 가까운 집의 것으로 나눈다. 필지 자료가 아니라 집의 자리에서 어림한 마당이다."""
    if len(homes)<3: return floors
    c=geo.get_coordinates(geo.centroid(np.array(homes,object))); c=np.unique(c.round(1),axis=0)
    cells=geo.get_parts(geo.voronoi_polygons(geo.MultiPoint(c),extend_to=geo.box(*geo.total_bounds(np.array(floors,object))) if floors else None)); tree=geo.STRtree(cells); out=[]
    for p in floors:
        near=cells[tree.query(p,'intersects')]; geo.prepare(p)
        for q in near:
            for g in polys(q if geo.contains(p,q) else geo.intersection(p,q)): out.append(g)
    return out
def trim(squares,L,homes,tree,ground,shut):
    """2 m 격자에서 온 앞마당의 톱니를 펴고, 길의 보도와 집의 벽, 골목을 따라 곧게 자른다."""
    if not squares: return []
    # 폭 6 m부터는 앱이 보도를 깐다. 너비는 seoul_land.rs의 pavement와 같다.
    walk=[l.buffer(q+(2.66 if q>=5 else 1.74 if q>=3 else .1),cap_style='flat') for l,q in zip(L['sl'],L['sw'])]
    keep=geo.union_all(walk+L.get('fore',[])+shut+[p.buffer(.3) for c,p,_ in ground]); out=[]
    for p in squares:
        q=geo.make_valid(geo.simplify(p.buffer(6).buffer(-6),4.)).buffer(2.2,join_style='mitre').intersection(L['frame'])
        near=[homes[i].buffer(.9,join_style='mitre') for i in tree.query(q,'intersects')]
        q=q.difference(geo.union_all([keep]+near)).buffer(-1.2,join_style='mitre').buffer(1.2,join_style='mitre')      # 좁은 꼬리
        out+=[g for g in polys(geo.simplify(q,.35)) if g.area>=200]
    # 두 앞마당이 겹치면 앞의 것이 갖는다
    res=[]
    for g in out:
        for r in res: g=g.difference(r.buffer(.05))
        res+=[k for k in polys(g) if k.area>=200]
    return res
def lanes(L,homes,open_,road):
    """지도에 없는 골목(추정): 이웃한 두 집의 벽에서 같은 거리에 있는 선. 3.4 m보다 넓게 벌어지고 길에 이어진 것만 남긴다.
    open_은 골목이 지나도 되는 자리, road는 이미 있는 길(둘 다 1 m 격자)."""
    from scipy.spatial import Voronoi
    x0,z0,n=L['x0'],L['z0'],L['n']
    if len(homes)<8: return []
    e=geo.segmentize(geo.get_exterior_ring(np.array(homes,object)),1.6); pts,own=geo.get_coordinates(e,return_index=True)
    pts,k=np.unique(pts.round(2),axis=0,return_index=True); own=own[k]; v=Voronoi(pts)
    a,b=v.ridge_points.T; r=np.array(v.ridge_vertices); ok=(own[a]!=own[b])&(r>=0).all(1); r=r[ok]; a=a[ok]
    P,Q=v.vertices[r[:,0]],v.vertices[r[:,1]]; wide=np.minimum(np.hypot(*(P-pts[a]).T),np.hypot(*(Q-pts[a]).T)); M=(P+Q)/2
    i,j=np.floor(M-[x0,z0]).astype(int).T; ok=(wide>1.7)&(wide<7.5)&(i>1)&(j>1)&(i<n-2)&(j<n-2); r,wide,i,j=r[ok],wide[ok],i[ok],j[ok]
    ok=open_[j,i]&~road[j,i]; r,wide=r[ok],wide[ok]
    if not len(r): return []
    near=nd.distance_transform_edt(~road)<4.5; xy=v.vertices; ends=lambda q:near[min(n-1,max(0,int(q[1]-z0))),min(n-1,max(0,int(q[0]-x0)))]
    lines=geo.get_parts(geo.line_merge(geo.multilinestrings(list(geo.linestrings(xy[r])))))
    def tips(ls):
        c=[tuple(np.round(geo.get_coordinates(geo.get_point(l,k))[0],3)) for l in ls for k in(0,-1)]; deg={}
        for q in c: deg[q]=deg.get(q,0)+1
        return c,deg
    for least in (6,11,15,15):      # 짧은 막다른 가지를 떼고 다시 잇는다
        c,deg=tips(lines); keep=[l for k,l in enumerate(lines) if l.length>=least or not any(deg[q]==1 and not ends(q) for q in c[2*k:2*k+2])]
        if not keep: return []
        lines=geo.get_parts(geo.line_merge(geo.multilinestrings(keep)))
    # 이어진 무리마다: 길에 닿고 20 m가 넘어야 골목이다
    c,_=tips(lines); up={q:q for q in c}
    def root(q):
        while up[q]!=q: up[q]=up[up[q]]; q=up[q]
        return q
    for k in range(len(lines)): up[root(c[2*k])]=root(c[2*k+1])
    size={}; joined=set()
    for k,l in enumerate(lines):
        q=root(c[2*k]); size[q]=size.get(q,0)+l.length
        if ends(c[2*k]) or ends(c[2*k+1]): joined.add(q)
    tree=geo.STRtree(homes); out=[]
    for k,l in enumerate(lines):
        q=root(c[2*k])
        if q not in joined or size[q]<20: continue
        g=geo.simplify(l,1.1); h=geo.points(geo.get_coordinates(geo.segmentize(l,3))); w,d=tree.query_nearest(h,return_distance=True,all_matches=False)
        out.append((g,float(np.clip(np.percentile(d,30)-.25,1.25,2.1)),{'highway':'residential','guess':'yes'}))
    return out
def ripple(x0,z0,n,res):
    """풀과 흙의 가장자리를 흩뜨리는 물결, -1~1. 지도의 자리로 정해 칸이 바뀌어도 이어진다."""
    q=(np.arange(n)+.5)*res; x,z=np.meshgrid(q+x0,q+z0); a=x+9*np.sin(z*.071)+3*np.sin(z*.31+1); b=z+8*np.sin(x*.083)+3*np.sin(x*.27+2)
    return (np.sin(a*.19)*np.sin(b*.17+1)+.7*np.sin(a*.47+b*.21)*np.sin(b*.53-a*.16)+.45*np.sin(a*.93+2)*np.sin(b*1.01))/2.15
def floor_plan(L):
    x0,z0,n=L['x0'],L['z0'],L['n']; near,hard=L['near'],L['hard']; ways,areas=L['ways'],L['areas']; frame=L['frame']
    RND=L['hashed']; out,fp=L['out'],L['fp']; ground=[]; walls=[]; trees=[]; cars=[]
    R_rail,R_wet,R_gate,R_street=L['R_rail'],L['R_wet'],L['R_gate'],L['R_street']
    solid=L['R_old']|L['taken']; grid=L['grid']; build=geo.STRtree(list(L['old'])+fp); shapes_=list(L['old'])+fp
    two=lambda a:a[::2,::2]
    lane=grid(L['street'],-.3); edge=nd.distance_transform_edt(two(near))*2<16+15*ripple(x0,z0,n//2,2.); edge=np.repeat(np.repeat(edge,2,0),2,1)
    ban=R_rail|R_wet|R_gate|edge; stop=ban|lane
    # 집이 모인 자리: 건물에서 8 m 안을 이어 붙인다
    c=cover(x0,z0,n); built=c==0
    d=nd.distance_transform_edt(~two(solid)); close=nd.distance_transform_edt(d<=4.5)>4.5
    green=two(L['R_green']); farm=two(L['R_farm']); town=(close|(built&(d<14)))&~green&~farm|(built&~green&~farm&(d<30))
    paved=nd.binary_opening(town&~two(stop),iterations=1)
    shot=colour(x0,z0,n//2,2.); wave=ripple(x0,z0,n//2,2.); seen=shot.sum(-1)>0; green_=nd.gaussian_filter(leaf(shot),2)+.022*wave; light=nd.gaussian_filter(shot.mean(-1),2)+11*wave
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
        if a>=700: kind=None        # 넓은 빈 땅은 아래에서 위성 색으로 나눈다
        if kind is not None: spare.setdefault(kind,np.zeros_like(hole))[s]|=m
    # ---- 집과 떨어진 넓은 빈 땅: 2025년 7월 위성 색의 초록과 밝기로 풀, 흙, 포장을 가른다
    wide=built&~two(solid|stop)&~green&~farm&~lawn&~nd.binary_dilation(two(L['R_alley']),iterations=1)&seen&~two(L['R_hall'])&((d>9)|~town); wide=nd.binary_opening(wide,iterations=2)
    lab,k=nd.label(wide); size=np.bincount(lab.ravel()); size[0]=0; wide&=size[lab]>150
    grass=wide&(green_>.085); bare=wide&~grass&(light>176)&(light<226)&~two(L['G'])
    grass=nd.binary_opening(grass,iterations=1); bare=nd.binary_opening(bare,iterations=2); paved&=~grass&~bare; paved|=wide&~grass&~bare
    for m in spare.values(): m&=~grass&~bare
    spare[LAWN]=spare.get(LAWN,np.zeros_like(hole))|grass; spare[SOIL]=spare.get(SOIL,np.zeros_like(hole))|bare
    # ---- 역 앞마당: 역 건물에서 55 m, 건물 자료가 없으면 역 가운데에서 65 m 안의 빈 바닥
    square=np.zeros_like(paved)
    if L.get('fronts'):
        body=two(grid(L['halls'])) if L['halls'] else np.zeros_like(paved); mid=np.ones_like(paved)
        for x,z in L['fronts']:
            i_,j_=int((x-x0)//2),int((z-z0)//2)
            if 0<=i_<n//2 and 0<=j_<n//2: mid[j_,i_]=False
        far_=nd.distance_transform_edt(mid)*2; reach_=(nd.distance_transform_edt(~body)*2<55)&(far_<240) if body.any() else np.zeros_like(paved)
        small_=[p for o,p in zip(out,fp) if o['kind'] in(0,1,7)]; homes_=two(grid(small_,3)) if small_ else np.zeros_like(paved)
        square=(reach_|(far_<65))&~body&~two(solid|stop)&~homes_&~lawn&~green&~farm&~nd.binary_dilation(two(L['R_alley']),iterations=1)
        square=nd.binary_opening(square,iterations=2); lab,k=nd.label(square); size=np.bincount(lab.ravel()); size[0]=0
        if k:      # 길에 닿지 않는 선로 사이의 땅은 앞마당이 아니다
            road_=nd.distance_transform_edt(~(two(lane)|two(L['R_alley'])))*2; touch=np.r_[False,np.asarray(nd.minimum(road_,lab,range(1,k+1)))<8]; square&=(size>60)[lab]&touch[lab]
        paved&=~square
        for m in spare.values(): m&=~square
    # ---- 실제 자료의 주차장, 운동장, 밭
    cut=geo.union_all([g for g in L['street']]+[q.buffer(.3) for q in L['wet']]+L.get('fore',[])) if L['street'] else None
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
    # 사진에서 읽은 잔디. 지도와 위성 색에는 나오지 않는다. 모서리는 어림이고, 찻길에서 4 m를 물린다.
    # 출구 바로 옆까지 이어지므로 마지막에 따로 깐다
    turf=[geo.Polygon(p).difference(geo.union_all([g.buffer(4) for g in L['street']])) for p in LAWNS if geo.Polygon(p).intersects(frame)] if L['street'] else []
    areas=[(tg,g.difference(geo.union_all(turf))) if turf and tg.get('amenity')=='parking' else (tg,g) for tg,g in areas]
    lots=real([g for tg,g in areas if tg.get('amenity')=='parking' and tg.get('parking','surface') in('surface','street_side','lane')],PARK)
    real([g for tg,g in areas if tg.get('leisure')=='pitch'],PITCH); real([g for tg,g in areas if tg.get('landuse') in('allotments','plant_nursery')],PLOT)
    school=real([g for tg,g in areas if tg.get('amenity')=='school'],PITCH,900)
    real([g for tg,g in areas if tg.get('landuse') in('construction','brownfield')],SOIL)
    known=two(grid([g[1] for g in ground])) if ground else np.zeros_like(paved)
    # ---- 지도에 없는 골목
    full=lambda m:np.repeat(np.repeat(m,2,0),2,1)
    made=lanes(L,shapes_,full(paved&~known&~square)&~stop,L['R_alley']|L['R_street'])
    if made: L['alley']=L['alley']+made; L['R_alley']=L['R_alley']|grid([g.buffer(w) for g,w,_ in made]); L['info']['lanes']=[len(made),round(sum(g.length for g,_,_ in made))]
    # ---- 앱이 그리지 않는 좁은 길
    al=[g.buffer(w,cap_style='round',quad_segs=2) for g,w,_ in L['alley'] if g.intersects(frame)]
    if al:
        # 앱의 176 m 칸마다 따로 셈한다. 어차피 그 칸으로 잘려 담기고, 한꺼번에 하면 느리다
        no=[g.buffer(-.4) for g in L['street']+L.get('fore',[])]+[q.buffer(-.1) for q in L['wet']]; no=np.array([g for g in no if not g.is_empty],object); nt=geo.STRtree(no); at=geo.STRtree(al)
        ok=np.array(outline(~nd.binary_dilation(two(ban),iterations=1),x0,z0,2,1.5,50),object); kt=geo.STRtree(ok); geo.prepare(ok); C=176
        for i_ in range(int(x0//C),int((x0+n)//C)+1):
            for j_ in range(int(z0//C),int((z0+n)//C)+1):
                box=geo.box(i_*C,j_*C,i_*C+C,j_*C+C).intersection(frame); q=at.query(box,'intersects')
                if box.is_empty or not len(q): continue
                g=geo.union_all([geo.intersection(al[k],box) for k in q])
                g=g.difference(geo.union_all([shapes_[k].buffer(.2) for k in build.query(g,'intersects')]+[no[k].intersection(box) for k in nt.query(g,'intersects')]))
                k=ok[kt.query(g,'intersects')]
                if not any(geo.contains(o,g) for o in k): g=g.intersection(geo.union_all(geo.intersection(k,box)))
                ground.extend((ALLEY,geo.simplify(p,.25),1) for p in polys(g))
        known|=two(grid(al))
    things=[]; squares=trim(outline(square&~known,x0,z0,2,1.6,220),L,shapes_,build,ground,outline(two(ban)|green|farm|lawn,x0,z0,2,1.,20)); bays=[]
    street_=nd.distance_transform_edt(~two(lane)) if squares else None
    for p in squares:
        s=RND(*p.centroid.coords[0],61); e=geo.get_coordinates(p.exterior); rim=[]
        for a,b in zip(e[:-1],e[1:]):
            h=math.hypot(*(b-a)); m_=(a+b)/2; i_,j_=int((m_[0]-x0)//2),int((m_[1]-z0)//2)
            if h>5 and 0<=i_<n//2 and 0<=j_<n//2 and street_[j_,i_]*2<6:
                d_=(b-a)/h; q_=np.array([-d_[1],d_[0]]); q_=q_ if geo.contains_xy(p,*(m_+q_)) else -q_
                rim.append((h,a,b,d_,q_))
        rim.sort(key=lambda r:-r[0]); core=p
        inside=lambda pts,m=0:all(geo.contains_xy(core if not m else core.buffer(-m),*q) for q in pts)
        if rim and rim[0][0]>16:      # 택시가 서는 자리
            h,a,b,d_,q_=rim[0]; l=min(h-3,34); c_=(a+b)/2; w_=[c_+d_*f*l/2+q_*o for f,o in((-1,-.5),(1,-.5),(1,2.9),(-1,2.9))]
            bay=geo.Polygon(w_).intersection(p); core=p.difference(bay)
            bays+=polys(bay); k=int(l//6.2)
            for i in range(k):
                q=c_+d_*((i+.5)/k-.5)*l+q_*1.4
                if s.random()<.75 and geo.contains_xy(bay,*q): things.append((*q,math.atan2(d_[1],d_[0]),TAXI))
        if len(rim)>1 and rim[1][0]>12 or rim and rim[0][0]>60:      # 정류장
            h,a,b,d_,q_=rim[1] if len(rim)>1 and rim[1][0]>12 else rim[0]; q=(a+b)/2+q_*2.2 if h<=60 else a+d_*(h/2+26)+q_*2.2
            if inside([q+d_*f+q_*g for f in(-3,0,3) for g in(-.8,.8)]): things.append((*q,math.atan2(-q_[1],-q_[0])-math.pi/2,SHELTER))
        for h,a,b,d_,q_ in rim:      # 차도 쪽 말뚝
            for t in np.arange(1.,h-1,1.8):
                q=a+d_*t+q_*.5
                if inside([q]): things.append((*q,0,POST))
        r=rect(p)
        if not r: continue
        x,z,w_,l_,t_,_=r; ct,sn=math.cos(t_),math.sin(t_); core1=core.buffer(-1.6); core5=core.buffer(-6.5); used=[(q[0],q[1]) for q in things if q[3] in(TAXI,SHELTER)]
        ok=lambda q,g:all(abs(q[0]-c[0])+abs(q[1]-c[1])>g for c in used)
        for i,u in enumerate(np.arange(-w_/2+2.4,w_/2-1,7.2)):
            for j,v in enumerate(np.arange(-l_/2+2.4,l_/2-1,7.2)):
                q=(x+u*ct-v*sn,z+u*sn+v*ct)
                if not geo.contains_xy(core1,*q) or not ok(q,4): continue
                if not geo.contains_xy(core5,*q):
                    k=(i+j)%4; things.append((*q,t_,LAMP if k==3 else POT if k==1 and s.random()<.5 else TREE))
                elif i%3==1 and j%2==0: things.append((*q,t_,(POT,TREE,BENCH,TREE)[(i//3+j//2)%4]))
                elif i%3==1 and s.random()<.35: things.append((*q,t_,BENCH))
        for h,a,b,d_,q_ in rim[:1]:
            q=(a+b)/2+q_*9
            if s.random()<.7 and inside([q+d_*f+q_*g for f in(-1.6,1.6) for g in(-1.4,1.4)]) and ok(q,3): things.append((*q,math.atan2(-q_[1],-q_[0])-math.pi/2,KIOSK))
        ground.extend((PLAZA,q,1) for q in polys(core))
    ground.extend((PARK,q,1) for q in bays)
    if squares: known|=square
    for cls,m in spare.items():
        ps=outline(m&~known,x0,z0,2,1.1 if cls in(LAWN,SOIL) else 2.3,90); ground.extend((cls,p,0) for p in ps)
        if cls==PARK: lots+=ps
    ground.extend((LAWN,p,0) for p in outline(lawn&~known,x0,z0,2,2.1,24))
    ground.extend((FLOOR,p,0) for p in yards(outline(nd.binary_dilation(paved|known&~two(stop),iterations=1)&~two(ban)&~lawn,x0,z0,2,2.3,50),shapes_))
    sites=[p for cls,p,q in ground if cls==SOIL and 1200<p.area<40000]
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
            if 4<ix<n-4 and 4<iz<n-4 and not (stop[iz-2:iz+3,ix-2:ix+3].any() or solid[iz-2:iz+3,ix-2:ix+3].any()): cars.append((cx,cz,an,s.randrange(256)))
            t+=s.uniform(8,38)
    # ---- 공원의 산책로와 나무. 산책로는 지도의 것, 나무의 자리와 키는 추정이다
    parks=[g for tg,g in areas if tg.get('leisure') in('park','garden') and 300<g.area<400000]
    if parks:
        paths=[g.buffer(1.5 if tg['highway']!='path' else 1.) for tg,g in ways if tg.get('highway') in('footway','path','cycleway','pedestrian') and not tg.get('area')]
        pt=geo.STRtree(paths); track=[]
        for g in parks:
            k=pt.query(g,'intersects'); q=geo.make_valid(g).intersection(frame)
            if not len(k) or q.is_empty: continue
            q=geo.union_all([paths[i] for i in k]).intersection(q); q=q.difference(geo.union_all([shapes_[i].buffer(.2) for i in build.query(q,'intersects')]+([cut] if cut is not None else [])))
            for p in polys(q):
                s=L['cells'](p)
                if s is not None and s[2].any() and not ban[s[0],s[1]][s[2]].any(): track.append(p); ground.append((ALLEY,geo.simplify(p,.25),1))
        inside=grid(parks)&~solid&~stop&~L['R_alley']&~grid(track,1.2)&~L['R_hold']&~full(cover(x0,z0,n)==FOREST); W=8
        for a in range(0,n-W,W):
            for b in range(0,n-W,W):
                r=RND(a//W+L['fi']*9973,b//W+L['fj']*7919,71); u,v=b+r.randrange(W),a+r.randrange(W)
                if inside[v,u] and r.random()<(.8 if green_[v//2,u//2]>.12 else .3): trees.append((x0+u+.5,z0+v+.5,r.uniform(5,10.5)))
    # ---- 담: 단독주택의 마당, 공장의 둘레
    blocked=stop|L['R_alley']; shut=blocked|solid; firm=stop|solid
    def fence(p,kind,gap):
        e=geo.get_coordinates(p.exterior); s=RND(*e[0],11); skip=s.randrange(max(1,len(e)-1))
        for i,(a,b) in enumerate(zip(e[:-1],e[1:])):
            h=math.hypot(*(b-a))
            if h<1.2: continue
            k=max(1,int(h/6)); 
            for j in range(k):
                u,v=a+(b-a)*j/k,a+(b-a)*(j+1)/k
                door=None
                if i==skip and j==k//2 and h>gap:
                    e_=v; v=u+(v-u)*max(0,(h/k-gap)/(h/k)); g_=(int((v[0]+e_[0])/2-x0),int((v[1]+e_[1])/2-z0))
                    if h/k>gap+.4 and 1<g_[0]<n-1 and 1<g_[1]<n-1 and not (stop[g_[1],g_[0]] or solid[g_[1],g_[0]]): door=(*v,*e_,4)
                q=np.linspace(u,v,5); ix,iz=(q[:,0]-x0).astype(int),(q[:,1]-z0).astype(int)
                if ix.min()<1 or iz.min()<1 or ix.max()>=n-1 or iz.max()>=n-1 or shut[iz,ix].any() or np.hypot(*(v-u))<.8: continue
                walls.append((*u,*v,kind))
                if door: walls.append(door)
    # 빌라의 앞마당: 셋 가운데 하나는 낮은 담과 대문이 있다
    for o,p in zip(out,fp):
        if o['kind']==0 and RND(*o['r'][:2],21).random()<.36: fence(geo.simplify(p.buffer(1.3,join_style='mitre'),.4),RND(*o['r'][:2],22).choice((0,0,2,1)),2.2)
    for q in sites:
        for p in polys(q.buffer(-1)): fence(geo.simplify(p,1.5),3,7)
    homes=[p for o,p in zip(out,fp) if o['kind']==1]
    if homes: 
        yard=geo.union_all([p.buffer(1.7,join_style='mitre') for p in homes])
        for p in polys(yard): fence(geo.simplify(p,.4),RND(*p.centroid.coords[0]).choice((0,0,1,1,2)),1.3)
        for o,p in zip(out,fp):
            if o['kind']==1 and RND(*o['r'][:2],4).random()<.3:
                r=o['r']; tx,tz=r[0]+math.cos(r[4])*(r[2]/2+1.1),r[1]+math.sin(r[4])*(r[2]/2+1.1); ix,iz=int(tx-x0),int(tz-z0)
                if 2<ix<n-2 and 2<iz<n-2 and not shut[iz,ix]: trees.append((tx,tz,RND(tx,tz).uniform(2.6,4.6)))
    for p in polys(geo.union_all([p.buffer(6,join_style='mitre') for o,p in zip(out,fp) if o['kind']==3 and o['r'][2]*o['r'][3]>250])) : fence(geo.simplify(p,1),3,7)
    # ---- 전봇대: 골목 한쪽에 26~34 m마다. 앱에 이미 있는 전봇대에서 14 m 안에는 세우지 않는다
    poles=[]; spans=[]; stood=set(); key=lambda x,z:(int(x//14),int(z//14))
    for x,z in L.get('masts',()): stood.add(key(x,z))
    free=lambda x,z:not any((key(x,z)[0]+a,key(x,z)[1]+b) in stood for a in(-1,0,1) for b in(-1,0,1)) if L.get('masts') is not None else True
    here={}
    for g,wd,tg in sorted(L['alley'],key=lambda a:-a[0].length):
        if not g.intersects(frame) or g.length<14: continue
        s=RND(*geo.get_coordinates(g)[0],31); side=s.choice((-1,1)); t=s.uniform(2,7); last=None
        while t<g.length-1:
            a,b=g.interpolate(max(0,t-1)),g.interpolate(min(g.length,t+1)); an=math.atan2(b.y-a.y,b.x-a.x); guess='guess' in tg; o=wd-.1 if guess else wd+.3; found=None
            for sd in (side,-side):
                cx,cz=(a.x+b.x)/2-math.sin(an)*o*sd,(a.y+b.y)/2+math.cos(an)*o*sd; ix,iz=int(cx-x0),int(cz-z0)
                if not(2<ix<n-3 and 2<iz<n-3) or (firm[iz,ix] if guess else firm[iz-1:iz+2,ix-1:ix+2].any()) or not guess and L['R_alley'][iz,ix] and wd>1.9 and L['R_alley'][iz-1:iz+2,ix-1:ix+2].all(): continue
                if any(abs(q[0]-cx)<13 and abs(q[1]-cz)<13 for q in here.get((int(cx//13),int(cz//13)),())) or not free(cx,cz): continue
                found=(cx,cz,an); break
            if found:
                poles.append(found); [here.setdefault((int(cx//13)+a_,int(cz//13)+b_),[]).append(found) for a_ in(-1,0,1) for b_ in(-1,0,1)]
                if last and math.hypot(cx-last[0],cz-last[1])<48 and not len(build.query(geo.LineString([last[:2],(cx,cz)]),'intersects')): spans.append((last[0],last[1],cx,cz))
                last=found; t+=s.uniform(26,34)
            else: t+=4
    # ---- 집 옆에 세운 차
    busy=stop|solid|L['R_alley']; busy=busy.copy()
    def mark(pts):
        for x,z in pts:
            i_,j_=int(x-x0),int(z-z0)
            if 1<=i_<n-1 and 1<=j_<n-1: busy[j_-1:j_+2,i_-1:i_+2]=True
    mark((c[0],c[1]) for c in cars); mark((p[0],p[1]) for p in poles)
    for w_ in walls: mark(np.linspace(w_[:2],w_[2:4],7))
    for o,p in zip(out,fp):
        r=o['r']; s=RND(r[0],r[1],41)
        if o['kind'] not in(0,2) or s.random()>.6: continue
        ct,sn=math.cos(r[4]),math.sin(r[4]); sides=[(r[2]/2+1.35,0,math.pi/2),(-r[2]/2-1.35,0,math.pi/2),(0,r[3]/2+1.35,0),(0,-r[3]/2-1.35,0)]; s.shuffle(sides)
        for u,v,a in sides:
            cx,cz=r[0]+u*ct-v*sn,r[1]+u*sn+v*ct; an=r[4]+a; e=[(cx+f*math.cos(an)-h_*math.sin(an),cz+f*math.sin(an)+h_*math.cos(an)) for f in np.linspace(-2.3,2.3,6) for h_ in(-.85,0,.85)]
            if all(2<int(q[0]-x0)<n-2 and 2<int(q[1]-z0)<n-2 and not busy[int(q[1]-z0),int(q[0]-x0)] for q in e):
                cars.append((cx,cz,an+(math.pi if s.random()<.5 else 0),s.randrange(256))); mark(e); break
    # ---- 풀밭의 덤불
    far=nd.distance_transform_edt(grass)
    for a in range(0,grass.shape[0]-3,3):
        for b in range(0,grass.shape[1]-3,3):
            if far[a,b]>2:
                r=RND(a+L['fi']*9973,b+L['fj']*7919,51)
                if r.random()<(.05 if green_[a,b]<.14 else .13): trees.append((x0+2*b+r.uniform(-2,2),z0+2*a+r.uniform(-2,2),r.uniform(1.3,4.2)))
    # ---- 나무: 단지의 잔디, 빈 터 가장자리
    dist=nd.distance_transform_edt(lawn)
    for a in range(0,lawn.shape[0]-4,4):
        for b in range(0,lawn.shape[1]-4,4):
            if lawn[a+2,b+2] and dist[a+2,b+2]>=1.4:
                r=RND(a+L['fi']*9973,b+L['fj']*7919,6)
                if r.random()<.42: trees.append((x0+2*b+4+r.uniform(-2,2),z0+2*a+4+r.uniform(-2,2),r.uniform(4,8.5)))
    L['extra'].update(things=things,poles=poles,spans=spans,walls=walls,trees=trees,cars=cars,stalls=stalls)
    if turf:
        turf=geo.union_all(turf).difference(geo.union_all([p.buffer(.5) for p in shapes_]) if shapes_ else geo.Point())
        ground=[(k,q,s) for k,p,s in ground for q in (polys(p.difference(turf)) if k not in(FLOOR,ALLEY) and p.intersects(turf) else [p])]+[(LAWN,p,1) for p in polys(turf)]
    return ground
