"""Railways beside the lines as whole tracks, for scene/siding_map.rs.

python scripts/seoul/sidings.py korea.osm.pbf

Run yards.py too, then base_spur.py.

seoul-yards.bin cuts the same ways into loose rows, for planting and piers. A track
here runs from one switch, end or change of structure to the next and knows
whether it has a wire, a bridge or a buffer stop. Map data © OpenStreetMap
contributors, ODbL.

native/metal/src/port/data/sidings.bin, little endian. For each track:
u16 flags, u16 number of points, i32 x, z of the first in decimetres, then
i16 steps. Tracks meet where their ends are the same point.
"""
import json, math, struct, sys
from collections import Counter, defaultdict
from pathlib import Path
import osmium
from relaid import GONE, MOVED, jangam

NO_WIRE, UNKNOWN, BRIDGE, TUNNEL = 1, 2, 4, 8
KINDS = {None: 0, 'siding': 1, 'yard': 2, 'spur': 3, 'crossover': 4}  # << 4
# 어느 노선의 열차도 달리지 않는 화물 지선. 종류는 5다. 열차가 달리는 지선(망우선, 병점기지선)은 그 노선이 그린다.
FREIGHT = {'남부화물기지선', '평택선'}
START, END = 128, 256  # a buffer stop at the first or last point
LAYER = 9  # bits 9 to 11: how many levels above the ground
DEAD = {'disused', 'abandoned', 'construction', 'razed', 'proposed'}

db = json.load(open('native/assets/data/seoul.json'))
route = {(math.floor(x / 250), math.floor(z / 250)) for r in db.values() for leg in r['forward'] for x, z in leg}
near = {(a + i, b + j) for a, b in route for i in range(-3, 4) for j in range(-3, 4)}

def layer(t):
    try: return int(t.get('layer') or 0)
    except ValueError: return 0
def roofed(t):
    """Under a deck. The tracks below a station hall, as at Seoul, are in the open."""
    return t.get('covered') == 'yes' and (layer(t) < -1 or layer(t) < 0 and t.get('service') == 'yard')

def flags(t):
    f = (5 if t.get('usage') == 'branch' and t.get('name') in FREIGHT else KINDS.get(t.get('service'), 0)) << 4
    power = t.get('electrified')
    f |= NO_WIRE if power == 'no' else UNKNOWN if power is None else 0
    if t.get('bridge', 'no') != 'no': f |= BRIDGE
    if t.get('tunnel', 'no') != 'no' or t.get('location') == 'underground' or roofed(t): f |= TUNNEL
    return f | min(max(layer(t), 0), 7) << LAYER

at, stops, links = {}, set(), defaultdict(dict)
stream = osmium.FileProcessor(sys.argv[1], osmium.osm.NODE | osmium.osm.WAY).with_locations().with_filter(osmium.filter.KeyFilter('railway'))
for o in stream:
    kind = o.tags['railway']
    if o.is_node():
        if kind == 'buffer_stop': stops.add(o.id)
        continue
    if kind not in ('rail', 'light_rail', 'subway') or any(k in DEAD and v != 'no' for k, v in o.tags): continue
    if o.id in GONE | MOVED: continue
    f = flags(o.tags)
    refs = [n.ref for n in o.nodes if n.location.valid()]
    for n in o.nodes:
        if n.location.valid():
            at[n.ref] = (round((n.lon - 126.978) * 884000), round((37.566 - n.lat) * 1109900))
    for a, b in zip(refs, refs[1:]):
        if at[a] != at[b]: links[a][b] = links[b][a] = f

new = jangam()
refs = [next((n for n, p in at.items() if p == q), -1 - i) if i in (0, len(new) - 1) else -1 - i for i, q in enumerate(new)]
at.update(zip(refs, new))
for a, b in zip(refs, refs[1:]): links[a][b] = links[b][a] = 0

def through(n):
    """A point in the middle of a track."""
    return len(links[n]) == 2 and len(set(links[n].values())) == 1 and n not in stops
def cell(n): return at[n][0] // 2500, at[n][1] // 2500

seen, tracks = set(), []
def follow(a, b):
    line = [a, b]
    seen.add((a, b)); seen.add((b, a))
    while through(line[-1]):
        c = next((c for c in links[line[-1]] if (line[-1], c) not in seen), None)
        if c is None: break
        seen.add((line[-1], c)); seen.add((c, line[-1]))
        line.append(c)
    return line
for first in (lambda n: not through(n), lambda n: True):
    for a in sorted(links):
        if first(a):
            for b in sorted(links[a]):
                if (a, b) not in seen: tracks.append((links[a][b], follow(a, b)))

out, count, length = bytearray(), Counter(), Counter()
for f, line in tracks:
    if not any(cell(n) in near for n in line): continue
    f |= (START if line[0] in stops and len(links[line[0]]) == 1 else 0) | (END if line[-1] in stops and len(links[line[-1]]) == 1 else 0)
    points = [at[line[0]]]
    for n in line[1:]:
        # Steps must fit in 16 bits.
        (x, z), (u, v) = points[-1], at[n]
        parts = math.ceil(max(abs(u - x), abs(v - z), 1) / 30000)
        points += [(round(x + (u - x) * i / parts), round(z + (v - z) * i / parts)) for i in range(1, parts + 1)]
    out += struct.pack('<HHii', f, len(points), *points[0])
    for (x, z), (u, v) in zip(points, points[1:]): out += struct.pack('<hh', u - x, v - z)
    kind = ('tunnel' if f & TUNNEL else 'bridge' if f & BRIDGE else 'ground', 'no wire' if f & NO_WIRE else 'unknown' if f & UNKNOWN else 'wire')
    count[kind] += 1
    length[kind] += sum(math.dist(p, q) for p, q in zip(points, points[1:])) / 10000
Path('native/metal/src/port/data/sidings.bin').write_bytes(out)
for k in sorted(count): print(*k, count[k], 'tracks', round(length[k], 1), 'km')
print(len(out), 'bytes')
