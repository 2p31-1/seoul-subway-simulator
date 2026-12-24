"""Generate scenery from Geofabrik South Korea OSM (ODbL).

Run after buildings.py and roads.py with the same south-korea.osm.pbf.
Node type 0 means an estimated street pole. Types 1-4 are mapped distribution,
154 kV class, 345 kV class and 765 kV class supports. Heights without OSM tags
and the cross-arm arrangements are visual approximations.
"""
import gzip
import json
import math
import sys
from collections import Counter, defaultdict
from pathlib import Path
import osmium

data=Path('native/assets/data')
network=json.loads((data/'seoul.json').read_text())
def cell(p):
    return int(p.real//250),int(p.imag//250)
corridor={cell(complex(x,z)) for r in network.values() for leg in r['forward'] for x,z in leg}
near={(x+i,z+j) for x,z in corridor for i in range(-1,2) for j in range(-1,2)}
far={(x+i,z+j) for x,z in corridor for i in range(-8,9) for j in range(-8,9)}

def locate(p):
    return complex((p.lon-126.978)*88400,(37.566-p.lat)*110990)
def number(s):
    try:return float(s.split(';')[0].strip('m '))
    except (AttributeError,ValueError):return 0

# One support per actual OSM node, shared by all segments of a circuit.
mapped={}
nodes=[]
spans=set()
streets=[]
def support(p,kind,direction,height=0,circuits=0):
    h=height if 7<=height<=110 else [11.7,12,37,55,88][kind]
    nodes.append([round(p.real,1),round(p.imag,1),round(1000*math.atan2(direction.imag,direction.real)),kind,round(h*10),circuits])
    return len(nodes)-1
tags={}
source=osmium.FileProcessor(sys.argv[1],osmium.osm.NODE|osmium.osm.WAY).with_locations()
for item in source.with_filter(osmium.filter.KeyFilter('power','highway')):
    power=item.tags.get('power')
    if item.is_node():
        if power in ('tower','pole','portal','terminal') and cell(locate(item)) in far:
            tags[item.id]=(power,number(item.tags.get('height')))
        continue
    if len(item.nodes)<2:continue
    if power in ('line','minor_line'):
        voltage=number(item.tags.get('voltage'))
        kind=1 if power=='minor_line' else 4 if voltage>=500000 else 3 if voltage>=300000 else 2
        circuits=4 if number(item.tags.get('cables'))>=12 or number(item.tags.get('circuits'))>=4 else 2
        pts=[(n.ref,locate(n)) for n in item.nodes if n.location.valid()]
        for i,(ref,p) in enumerate(pts):
            if ref in mapped or cell(p) not in (near if kind==1 else far):continue
            label,height=tags.get(ref,('',0))
            axis=pts[min(i+1,len(pts)-1)][1]-pts[max(i-1,0)][1]
            mapped[ref]=support(p,1 if label=='pole' else kind,axis,height,circuits)
        for (a,p),(b,q) in zip(pts,pts[1:]):
            if a in mapped and b in mapped and 3<abs(p-q)<1200:
                spans.add(tuple(sorted([mapped[a],mapped[b]])))
    elif item.tags.get('highway') in ('residential','unclassified','tertiary'):
        if 'bridge' in item.tags or 'tunnel' in item.tags or item.id%4==1:continue
        first=item.nodes[0]
        if not first.location.valid() or cell(locate(first)) not in near:continue
        lanes=number(item.tags.get('lanes'))
        if lanes>2:continue
        width=3.7 if lanes or item.tags['highway']!='residential' else 2.5
        streets.append(([locate(n) for n in item.nodes if n.location.valid()],width,item.id))

# OSM omits most local utility poles. Fill a subset along short local roads,
# staying away from mapped circuits, buildings, and intersecting streets.
def key(x,z):
    return int(x//40),int(z//40)
def nearby(grid,p):
    x,z=key(p.real,p.imag)
    for i in range(x-1,x+2):
        for j in range(z-1,z+2):
            yield from grid.get((i,j),())
occupied=defaultdict(list)
for x,z,angle,kind,*_ in nodes:
    if kind==1:occupied[key(x,z)].append(complex(x,z))
walls=defaultdict(list)
with gzip.open(data/'seoul-buildings.bin') as file:
    for x,z,w,l,yaw,*_ in json.load(file):
        a=yaw*.001
        r=(w+l)*.5
        for i in range(int((x-r)//40),int((x+r)//40)+1):
            for j in range(int((z-r)//40),int((z+r)//40)+1):
                walls[i,j].append((complex(x,z),complex(math.cos(a),-math.sin(a)),w*.5+.35,l*.5+.35))
roads=defaultdict(list)
with gzip.open(data/'seoul-streets.bin') as file:
    for rows in json.load(file)[0].values():
        for x,z,u,v,w,bridge,*_ in rows:
            if bridge:continue
            a,b=complex(x,z),complex(u,v)
            axis=b-a
            if abs(axis)<1:continue
            roads[key((x+u)/2,(z+v)/2)].append((a,axis,1/axis,w*.5+.15))
def clear(p):
    if any(abs(other-p)<15 for other in nearby(occupied,p)):return False
    for center,d,w,l in walls.get(key(p.real,p.imag),()):
        v=(p-center)*d
        if abs(v.real)<w and abs(v.imag)<l:return False
    for a,axis,inverse,limit in nearby(roads,p):
        t=max(0,min(1,((p-a)*inverse).real))
        if abs(p-a-axis*t)<limit:return False
    return True

for pts,width,seed in streets:
    if len(pts)<2:continue
    side=1 if seed%2 else -1
    last=None
    distance=11+seed%14
    for start,end in zip(pts,pts[1:]):
        length=abs(end-start)
        if length<.1:continue
        heading=(end-start)/length
        while distance<length:
            q=start+heading*distance
            distance+=32+seed%9
            if cell(q) not in near:continue
            p=q+heading*side*(width+1.27)*1j
            if not clear(p):
                if last is not None:continue
                p=q-heading*side*(width+1.27)*1j
                if not clear(p):continue
                side*=-1
            if last is not None and 18<abs(p-last[0])<56:
                mid=(last[0]+p)/2
                if any(abs(v.real)<w and abs(v.imag)<l for c,d,w,l in walls.get(key(mid.real,mid.imag),()) for v in [(mid-c)*d]):
                    last=(p,heading,None)
                    continue
                i=last[2]
                if i is None:
                    i=support(last[0],0,last[1])
                    occupied[key(last[0].real,last[0].imag)].append(last[0])
                j=support(p,0,heading)
                occupied[key(p.real,p.imag)].append(p)
                spans.add((i,j))
                last=(p,heading,j)
            else:last=(p,heading,None)
        distance-=length
print(Counter(n[3] for n in nodes),len(spans))
raw=json.dumps([nodes,sorted(spans)],separators=(',',':')).encode()
(data/'seoul-power.bin').write_bytes(gzip.compress(raw,mtime=0))
