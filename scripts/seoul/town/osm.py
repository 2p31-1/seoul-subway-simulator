"""OSM에서 선로 둘레 700 m의 땅 쓰임, 길, 담, 선로, 물길을 한 번 꺼내 둔다."""
import pickle,osmium,time,collections
from lib import *
t0=time.time()
L=json.load(open(T+'courses.json'))['lines']; near=set()
for a in L.values():
    for x,z,*_ in a[::10]:
        i,j=int(x//400),int(z//400)
        for u in range(-2,3):
            for v in range(-2,3): near.add((i+u,j+v))
inside=lambda n:n.location.valid() and (int((n.lon-126.978)*88400//400),int((37.566-n.lat)*110990//400)) in near
KEYS=('landuse','natural','leisure','amenity','waterway','railway','aeroway','highway','barrier','man_made','parking','building','place','power','bridge','area:highway')
KEEP=('landuse','natural','leisure','amenity','waterway','railway','aeroway','highway','barrier','man_made','parking','building','location','tunnel','bridge','layer','width','lanes','oneway','service','surface','name','residential','military','sport','area','building:levels','height','shop','office','industrial','construction')
out=[]; f=osmium.geom.WKBFactory()
src=osmium.FileProcessor(C+'korea.osm.pbf').with_locations().with_areas(osmium.filter.KeyFilter('landuse','natural','leisure','amenity','waterway','railway','aeroway','highway','man_made','area:highway'))
src=src.with_filter(osmium.filter.EntityFilter(osmium.osm.AREA|osmium.osm.WAY|osmium.osm.NODE)).with_filter(osmium.filter.KeyFilter(*KEYS))
AREA={'landuse','natural','leisure','amenity','aeroway','man_made','area:highway'}
for o in src:
    tg=o.tags
    if o.is_node():
        if ('barrier' in tg or tg.get('natural')=='tree' or tg.get('amenity')) and inside(o):
            out.append(('n',o.id,{k:tg[k] for k in KEEP if k in tg},geo.to_wkb(geo.Point((o.location.lon-126.978)*88400,(37.566-o.location.lat)*110990))))
        continue
    if o.is_way():
        if not any(k in tg for k in ('highway','barrier','railway','waterway')) or len(o.nodes)<2: continue
        ns=[n for n in o.nodes]
        if not any(inside(n) for n in (ns[0],ns[len(ns)//2],ns[-1])): continue
        try: g=geo.LineString([((n.lon-126.978)*88400,(37.566-n.lat)*110990) for n in ns if n.location.valid()])
        except Exception: continue
        k='w'
    else:
        if 'building' in tg: continue
        r=next(iter(o.outer_rings()),None)
        if not r or not any(k in tg for k in AREA|{'waterway','railway','highway'}): continue
        pts=[n for n in r]
        if not any(inside(n) for n in pts[::max(1,len(pts)//60)]): continue
        try: g=geo.transform(geo.from_wkb(f.create_multipolygon(o)),proj)
        except Exception: continue
        k='a'
    out.append((k,o.orig_id() if k=='a' else o.id,{q:tg[q] for q in KEEP if q in tg},geo.to_wkb(g)))
pickle.dump(out,open(T+'osm.pkl','wb'),protocol=5)
print(len(out),collections.Counter(q[0] for q in out),time.time()-t0)
