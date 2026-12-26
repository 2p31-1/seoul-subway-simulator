import sys,pickle,glob; from lib import *; from floor import cover,_cover
L=json.load(open(T+'courses.json'))['lines']; ST=[r for v in read('streets')[0].values() for r in v if r[:2]!=r[2:4]]; Y=[r for v in read('yards').values() for r in v if r[:2]!=r[2:4]]
E=[(e['x'],e['z']) for e in json.load(open(W+'native/metal/src/port/data/subway-entrances.json'))]
for f in [T+'gen/{}_{}.pkl'.format(*a.split(',')) for a in sys.argv[1:] if a!='--'] or sorted(glob.glob(T+'gen/*.pkl')):
    d=pickle.load(open(f,'rb')); fp=np.array(d['fp'],object); i,j=d['at']; b=(i*2816-50,j*2816-50,i*2816+2866,j*2816+2866); t=geo.STRtree(fp)
    def hit(gs): return len(set(np.unique(t.query(gs,'intersects')[1]))) if len(gs) else 0
    tr=[geo.LineString([p[:2] for p in a[k:k+2]]).buffer(4) for a in L.values() for k in range(len(a)-1) if b[0]<a[k][0]<b[2] and b[1]<a[k][1]<b[3] and not a[k][3]]
    st=[geo.LineString([r[:2],r[2:4]]).buffer(r[4]/2,cap_style='flat') for r in ST if b[0]<r[0]<b[2] and b[1]<r[1]<b[3]]
    yd=[geo.LineString([r[:2],r[2:4]]).buffer(1.7) for r in Y if b[0]<r[0]<b[2] and b[1]<r[1]<b[3]]
    en=[geo.Point(p) for p in E if b[0]<p[0]<b[2] and b[1]<p[1]<b[3]]
    cover(0,0,16); c=geo.get_coordinates(geo.segmentize(fp,1.)); w=[(_cover.get((int(x//4096),int(z//4096)))is not None and _cover[int(x//4096),int(z//4096)][int(z//16)&255,int(x//16)&255]==1) for x,z in c]
    rows=[r for r in read('buildings')+read('infill') if b[0]<r[0]<b[2] and b[1]<r[1]<b[3]]; q=footprints(rows); a,k=t.query(q,'intersects'); ov=sum(geo.area(geo.intersection(q[x],fp[y]))>1 for x,y in zip(a,k))
    a,k=t.query(fp,'intersects'); se=sum(x<y and geo.area(geo.intersection(fp[x],fp[y]))>1 for x,y in zip(a,k))
    va=[g for g in valleys() if g.intersects(geo.box(*b))]
    print(d['at'],len(fp),'냇물',hit(va),'선로',hit(tr),'길',hit(st),'구내',hit(yd),'출구',hit(en),'물(벽의 점)',sum(w),'기존 건물',ov,'서로',se,flush=True)
