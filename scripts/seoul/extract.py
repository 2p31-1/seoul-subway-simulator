"""Compile local OSM route relations to stop-to-stop track geometry in metres."""
import heapq
import json
import math
import sys

import osmium
import metro
import rail_fixes

# Each pair is a south/eastbound service and its return. Branches sharing
# tracks are joined at stop positions, never at a relation's arbitrary end.
pairs = {
    'K1': (16850861, 16851104), 'K1S': (8692707, 8692830),
    'K1D': (8692928, 8692927), 'K1G': (10881612, 4748705),
    'K2': (4729409, 2404374), 'K2S': (4729406, 4729405), 'K2D': (4729407, 4729408),
    'K3': (443803, 4729445), 'K4N': (13938877, 13675921), 'K4': (2718884, 4744311),
    'K5': (12497486, 12497485), 'K5M': (19427675, 19427674), 'K6': (12080315, 11509732),
    'K7': (12746493, 12746498), 'K8': (2718901, 7919018), 'K9': (2718888, 7883314)
}

pairs.update(metro.pairs)
source = sys.argv[1]
relations = {}
ways = {}
points = {}
names = {}
wanted = {i for pair in pairs.values() for i in pair}
for r in osmium.FileProcessor(source, osmium.osm.RELATION).with_filter(osmium.filter.IdFilter(wanted)):
    stops = [m.ref for m in r.members if m.type == 'n' and (m.role.startswith('stop') or m.ref==9221654398)]
    path = [m.ref for m in r.members if m.type == 'w' and m.role in ('', 'forward', 'backward')]
    relations[r.id] = stops, path

for w in osmium.FileProcessor(source, osmium.osm.WAY).with_filter(
                              osmium.filter.IdFilter({i for _, path in relations.values() for i in path})):
    ways[w.id] = [n.ref for n in w.nodes]

ids = {i for nodes in ways.values() for i in nodes} | {i for stops, _ in relations.values() for i in stops}
for n in osmium.FileProcessor(source, osmium.osm.NODE).with_filter(osmium.filter.IdFilter(ids)):
    points[n.id] = (round((n.location.lon - 126.978) * 88400, 1),
                    round((37.566 - n.location.lat) * 110990, 1))
    names[n.id] = (n.tags.get('name',''), n.tags.get('name:en',''))

def connect(graph, a, b):
    weight = math.dist(points[a],points[b])
    graph.setdefault(a, {})[b] = weight
    graph.setdefault(b, {})[a] = weight

def shortest(graph, a, b):
    queue = [(0, a, None)]
    prev = {}
    while queue:
        d, node, last = heapq.heappop(queue)
        if node in prev:
            continue
        prev[node] = last
        if node == b:
            trace = []
            while node:
                trace.append(points[node])
                node = prev[node]
            return trace[::-1]
        for other, cost in graph.get(node, {}).items():
            if other not in prev:
                heapq.heappush(queue, (d + cost, other, node))
    raise ValueError((a,b,'missing track link'))


def extract(rid):
    stops, path = relations[rid]
    graph = {}
    for i in path:
        for a,b in zip(ways[i], ways[i][1:]):
            connect(graph, a, b)
    print(rid, len(stops), ' '.join(names[n][0] or str(n) for n in stops))
    return [[*names[a], shortest(graph,a,b) if b else [points[a]]] for a,b in zip(stops,stops[1:]+[None])]

data = {key:[extract(i) for i in pair] for key,pair in pairs.items()}


# Some stop_position nodes only carry a Korean name. Look up the
# corresponding station label first, then use a local transliteration.
def clean(s):
    return s.split('(')[0].strip()

english = {clean(ko):clean(en) for ko,en in names.values() if ko and en}
for n in osmium.FileProcessor(source,osmium.osm.NODE).with_filter(osmium.filter.TagFilter(('railway','station'))):
    if 126.5 < n.location.lon < 127.4 and 36.7 < n.location.lat < 38.2 and n.tags.get('name:en'):
        english.setdefault(clean(n.tags.get('name','')), clean(n.tags.get('name:en')))
print('no English:',[ko for ko in sorted({clean(a[0]) for pair in data.values() for line in pair for a in line}) if ko not in english])

english.update({'부천시청':'Bucheon City Hall','석남':'Seongnam','불암산':'Buramsan','서울역':'Seoul Station'})
# Attach Jinjeop and the Gyeongwon line. Supply the last missing northbound
# Seokgye leg from the other Gyeongbu service.
north,south=data.pop('K4N')
data['K4'][0]=north[:3]+data['K4'][0]
data['K4'][1]=data['K4'][1][:-1]+south[-4:]
data['K1D'][0]=data['K1'][0][13:22]+data['K1D'][0]
data['K1D'][1]=data['K1D'][1][:-1]+data['K1'][1][-24:-13]
data['K1S'][0]=data['K1'][0][:23]+data['K1S'][0][1:]
data['K1S'][1]=data['K1S'][1][:-2]+data['K1'][1][-24:]

def number(k,i):
    if k.startswith('K1'):
        j=i+{'K1':97,'K1S':97,'K1D':110,'K1G':139}[k]
        if j<100:return '100-'+str(100-j)
        if k=='K1G' and j==145:return 'P144-1'
        if k=='K1D' and j==158:return 'P157-1'
        if k!='K1' and j>=142:return 'P'+str(j+int(j>=175))
        return str(j)
    if k=='K2':return str(201+i%43)
    if k=='K2S':return '211'+('-'+str(i) if i else '')
    if k=='K2D':return '234'+('-'+str(i) if i else '')
    if k=='K4':return str(405+i+int(i>1))
    if k=='K5M' and i>38:return 'P'+str(510+i)
    if k=='K6' and i==6:return '610'
    return str({'K3':309,'K5':510,'K5M':510,'K6':610-int(i>6),'K7':709,'K8':804,'K9':901}[k]+i)

regional={key:data.pop(key) for key in metro.pairs}
routes={}
for key,(forward,back) in data.items():
    stops=[]
    for i,(name,_,pts) in enumerate(forward):
        ko=clean(name)
        stops.append([number(key,i),ko,english[ko]])
    assert [clean(a[0]) for a in back]==[s[1] for s in stops][::-1][:len(back)]
    assert len(back)==len(forward)-(6 if key=='K6' else 0)
    def paths(line):
        out=[]
        for (_,_,pts),(_,_,next_pts) in zip(line,line[1:]):
            assert math.dist(pts[-1],next_pts[0])<100
            # Each leg includes both ends, even when joining two relations.
            out.append(pts[:-1]+[next_pts[0]])
        return out
    routes[key]=dict(stops=stops,forward=paths(forward),back=paths(back))
metro.extend(routes,regional,english)
rail_fixes.tidy(routes)
with open('native/assets/data/seoul.json','w') as file:
    json.dump(routes,file,ensure_ascii=False,separators=(',',':'))
