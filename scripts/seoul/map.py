"""Small, simplified OSM road and stream overlay for the route picker."""
import json, sys, math, osmium
pbf=sys.argv[1]
ways=[]
for w in osmium.FileProcessor(pbf,osmium.osm.WAY).with_filter(osmium.filter.KeyFilter('highway','waterway')):
    road=w.tags.get('highway')
    if w.tags.get('waterway')=='river':
        level=3 if w.tags.get('name') in ['한강','남한강','북한강'] else 2
    elif road in ('motorway','trunk','primary','secondary'):
        level=int(road in ('motorway','trunk'))
    else:
        continue
    ways.append((level,[n.ref for n in w.nodes]))
points={}
for n in osmium.FileProcessor(pbf,osmium.osm.NODE).with_filter(osmium.filter.IdFilter({i for _,ns in ways for i in ns})):
    x,y=round((n.location.lon-126.978)*88400),round((37.566-n.location.lat)*110990)
    if -62000<x<90000 and -63000<y<93000:
        points[n.id]=(x,y)
def simplify(pts):
    a,b=pts[0],pts[-1]
    if len(pts)>2:
        d=math.dist(a,b) or 1
        gap,i=max((abs((x-a[0])*(b[1]-a[1])-(y-a[1])*(b[0]-a[0]))/d,i) for i,(x,y) in enumerate(pts))
        if gap>22:
            return simplify(pts[:i+1])[:-1]+simplify(pts[i:])
    return [a,b]
layers=[[] for _ in range(4)]
for level,ns in ways:
    pts=[points[i] for i in ns if i in points]
    if len(pts)>1 and (level>1 or math.dist(pts[0],pts[-1])>75):
        layers[level].append(simplify(pts))
json.dump(layers,open('native/assets/data/seoul-map.json','w'),separators=(',',':'))
