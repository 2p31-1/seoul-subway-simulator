"""Infer door sides from nearby platform footprints on each directional rail."""
import json, math, sys, osmium
from collections import defaultdict
from statistics import median

db=json.load(open('native/assets/data/seoul.json'))
grid=defaultdict(list)
def tile(p):
    return math.floor(p.real/200),math.floor(p.imag/200)
stream=osmium.FileProcessor(sys.argv[1],osmium.osm.NODE|osmium.osm.WAY).with_locations()
for w in stream.with_filter(osmium.filter.EntityFilter(osmium.osm.WAY)).with_filter(osmium.filter.TagFilter(('railway','platform'),('public_transport','platform'))):
    pts=[complex((n.lon-126.978)*88400,(37.566-n.lat)*110990) for n in w.nodes if n.location.valid()]
    if len(pts)<2:continue
    span=max(abs(p-pts[0]) for p in pts)
    if not 50<span<560:continue
    mid=sum(pts)/len(pts)
    grid[tile(mid)].append(pts)

def side(leg):
    p=complex(*leg[0])
    q=next(complex(*x) for x in leg[1:] if abs(complex(*x)-p)>30)
    d=(q-p)/abs(q-p)
    a,b=tile(p)
    choices=[]
    for i in range(a-1,a+2):
        for j in range(b-1,b+2):
            for pts in grid[i,j]:
                local=[(x-p)/d for x in pts]
                near=[v.imag for v in local if -230<v.real<100]
                if len(near)<2:continue
                if max(x.real for x in local)<-170 or min(x.real for x in local)>70:continue
                if max(x.imag for x in local)-min(x.imag for x in local)>34:continue
                offset=median(near)
                if 1<abs(offset)<11:
                    choices.append(offset)
    if choices:
        return 1 if min(choices,key=abs)<0 else -1
    return 0

for k,r in db.items():
    def sides(legs):
        return [side(leg) for leg in legs]+[-side(legs[-1][::-1])]
    r['sides']=[sides(r['forward']),sides(r['back'])]
    print(k,sum(bool(n) for n in r['sides'][0]),' '.join(s[1]+('우' if v>0 else '좌') for s,v in zip(r['stops'],r['sides'][0]) if v))
json.dump(db,open('.cache/platforms.json','w'),ensure_ascii=False,separators=(',',':'))
