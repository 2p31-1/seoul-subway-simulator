"""OSM university roads near Seoul's rail network. Run with korea.osm.pbf."""
from pathlib import Path
import json, sys, osmium
from shapely.geometry import Polygon, Point, LineString
from shapely import STRtree

def ways(*tags):
    stream=osmium.FileProcessor(sys.argv[1],osmium.osm.NODE|osmium.osm.WAY).with_locations()
    return stream.with_filter(osmium.filter.EntityFilter(osmium.osm.WAY)).with_filter(osmium.filter.TagFilter(*tags))

def coord(n):
    return (round((n.lon-126.978)*88400),round((37.566-n.lat)*110990))

polys=[]
names=[]
for w in ways(('amenity','university'),('amenity','college')):
    if not w.is_closed() or len(w.nodes)<4 or w.tags.get('building'):continue
    polygon=Polygon([coord(n) for n in w.nodes if n.location.valid()]).buffer(0)
    if polygon.area<9000:continue
    polys.append(polygon)
    names.append(w.tags.get('name',''))
db=json.load(open('native/assets/data/seoul.json'))
from math import floor
cell=lambda x,z:(floor(x/250),floor(z/250))
route={cell(x,z) for r in db.values() for leg in r['forward'] for x,z in leg}
near={(i+u,j+v) for i,j in route for u in range(-3,4) for v in range(-3,4)}
keep=set()
for i,p in enumerate(polys):
    a,b,c,d=p.bounds
    if any((x,z) in near for x in range(floor(a/250),floor(c/250)+1) for z in range(floor(b/250),floor(d/250)+1)):keep.add(i)
polys=[p for i,p in enumerate(polys) if i in keep]
names=[p for i,p in enumerate(names) if i in keep]
print(len(names),names,flush=True)
index=STRtree(polys)
area=set()
for p in polys:
    a,b,c,d=p.bounds
    area.update((x,z) for x in range(floor(a/250)-1,floor(c/250)+2) for z in range(floor(b/250)-1,floor(d/250)+2))
types=['footway','pedestrian','path','steps','service','living_street','residential','unclassified']
data=[]
for w in ways(*(('highway',t) for t in types)):
    if len(w.nodes)<2 or not w.nodes[0].location.valid() or cell(*coord(w.nodes[0])) not in area:continue
    if any(w.tags.get(k,'no')!='no' for k in ['tunnel','bridge','area','indoor']):continue
    if w.tags.get('footway') in ('sidewalk','crossing') or w.tags.get('service')=='parking_aisle':continue
    points=[coord(n) for n in w.nodes if n.location.valid()]
    if len(points)<2:continue
    line=LineString(points)
    if line.length<2:continue
    p=line.interpolate(.5,normalized=True)
    campus=index.query(p,predicate='within')
    if not len(campus):continue
    kind=w.tags['highway']
    width=1.9 if kind in ('path','footway','steps') else 3.2 if kind=='pedestrian' else 4.5 if kind=='service' else 5.4
    try:width=max(1.2,min(6,float(w.tags.get('width',str(width)))))
    except ValueError:pass
    data.append([w.id,kind,width,*[int(v) for p in line.simplify(.6).coords for v in p]])
print(len(data))
Path('native/assets/data/seoul-campus.json').write_text(json.dumps(data,separators=(',',':'))+'\n')
