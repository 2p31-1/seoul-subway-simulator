"""Extract arterial roads and off-corridor skyline for the daylight scene."""
import json,gzip,math,osmium,sys
from collections import defaultdict
db=json.load(open('public/data/seoul.json'))
def tile(x,z):
    return math.floor(x/250),math.floor(z/250)
corridor={tile(x,z) for r in db.values() for leg in r['forward'] for x,z in leg}
near={(x+i,z+j) for x,z in corridor for i in range(-2,3) for j in range(-2,3)}
far={(x+i,z+j) for x,z in corridor for i in range(-9,10) for j in range(-9,10)}
streets={'motorway':12,'trunk':11,'primary':16,'secondary':12,'tertiary':8,'residential':5,'unclassified':5}
roads=defaultdict(list)
towers=defaultdict(list)
stream=osmium.FileProcessor(sys.argv[1],osmium.osm.NODE|osmium.osm.WAY).with_locations()
for w in stream.with_filter(osmium.filter.EntityFilter(osmium.osm.WAY)).with_filter(osmium.filter.KeyFilter('building','highway')):
    if len(w.nodes)<2 or not w.nodes[0].location.valid():continue
    kind=w.tags.get('highway')
    building=w.tags.get('building')
    p=w.nodes[0]
    cell=tile((p.lon-126.978)*88400,(37.566-p.lat)*110990)
    if cell not in far:continue
    if kind in streets and not w.tags.get('tunnel'):
        if cell not in near and streets[kind]<10:continue
        try:width=min(30,max(4,int(w.tags.get('lanes'))*3.25))
        except (ValueError,TypeError):width=streets[kind]
        if cell not in corridor and width<6:continue
        pts=[complex((n.lon-126.978)*88400,(37.566-n.lat)*110990) for n in w.nodes if n.location.valid()]
        if not pts:continue
        a=pts[0]
        for p in pts[1:]:
            if abs(a-p)<11 and p!=pts[-1]:continue
            if abs(a-p)<2:continue
            n=math.ceil(abs(p-a)/48)
            for i in range(n):
                u=a+(p-a)*i/n
                v=a+(p-a)*(i+1)/n
                c=(u+v)/2
                roads['%d,%d'%tile(c.real,c.imag)].append([round(u.real),round(u.imag),round(v.real),round(v.imag),round(width),int(bool(w.tags.get('bridge')))])
            a=p
    elif building and cell not in near and len(w.nodes)>=4:
        level=w.tags.get('building:levels')
        try:h=float(w.tags.get('height','0').strip('m ')) or float(level or 0)*3.1
        except ValueError:h=0
        if h<18 and building not in ('apartments','residential','commercial','office','hotel'):continue
        pts=[complex((n.lon-126.978)*88400,(37.566-n.lat)*110990) for n in w.nodes if n.location.valid()]
        edge=max([b-a for a,b in zip(pts,pts[1:])],key=abs,default=0)
        if abs(edge)<12:continue
        d=edge/abs(edge)
        a=[(p/d).real for p in pts]
        b=[(p/d).imag for p in pts]
        x,z=max(a)-min(a),max(b)-min(b)
        if x*z<250 or max(x,z)>165:continue
        c=complex((max(a)+min(a))/2,(max(b)+min(b))/2)*d
        towers['%d,%d'%cell].append([round(c.real),round(c.imag),round(x),round(z),round(math.atan2(d.imag,d.real)*1000),round(h or (48 if building=='apartments' else 22))])
print(sum(map(len,roads.values())),sum(map(len,towers.values())))
payload=json.dumps([roads,towers],separators=(',',':')).encode()
open('public/data/seoul-streets.bin','wb').write(gzip.compress(payload,mtime=0))
