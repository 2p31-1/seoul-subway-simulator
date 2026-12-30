"""Visible surface railways around the route, including non-passenger yards.

Run sidings.py too, then base_spur.py.
"""
import gzip,json,math,osmium,sys
from collections import defaultdict
from pathlib import Path
from relaid import GONE

db=json.load(open('native/assets/data/seoul.json'))
base={(math.floor(x/250),math.floor(z/250)) for r in db.values() for leg in r['forward'] for x,z in leg}
tiles={(a+i,b+j) for a,b in base for i in range(-2,3) for j in range(-2,3)}
rows=defaultdict(list)
# 다리는 노선의 모형이 놓지만, 남영 철교의 네 번째 본선만은 배경 선로가 이어야 한다.
BRIDGES={380059556}
stream=osmium.FileProcessor(sys.argv[1],osmium.osm.NODE|osmium.osm.WAY).with_locations()
for w in stream.with_filter(osmium.filter.EntityFilter(osmium.osm.WAY)).with_filter(osmium.filter.TagFilter(('railway','rail'),('railway','light_rail'),('railway','subway'))):
    if w.id in GONE:continue
    if w.tags.get('tunnel') or w.tags.get('location')=='underground' or w.tags.get('bridge') and w.id not in BRIDGES:continue
    pts=[complex((n.lon-126.978)*88400,(37.566-n.lat)*110990) for n in w.nodes if n.location.valid()]
    for a,b in zip(pts,pts[1:]):
        if abs(b-a)<.1:continue
        count=math.ceil(abs(b-a)/18)
        for i in range(count):
            p=a+(b-a)*i/count
            q=a+(b-a)*(i+1)/count
            mid=(p+q)/2
            cell=math.floor(mid.real/250),math.floor(mid.imag/250)
            if cell not in tiles:continue
            row=[round(t,1) for t in [p.real,p.imag,q.real,q.imag]]
            # 수서 기지에서는 지도의 두 way가 8 m를 함께 지난다. 두 번 넣으면 레일이 두 벌이고 분기기도 어긋난다.
            if row not in rows['%d,%d'%cell] and row[2:]+row[:2] not in rows['%d,%d'%cell]:rows['%d,%d'%cell].append(row)
data=json.dumps(rows,separators=(',',':')).encode()
Path('native/assets/data/seoul-yards.bin').write_bytes(gzip.compress(data,mtime=0))
print(len(rows),sum(map(len,rows.values())))
