"""엇갈리는 두 다리 가운데 위에 있는 토막과 그 층을 뽑는다.

python3 scripts/seoul/road-layers.py <osm.json>

지도 자료(seoul-streets.bin)에는 다리인지만 있고 층이 없어, 다리끼리 엇갈리면 두 바닥판이 같은 높이에서
서로 뚫었다. OSM의 layer로 위아래를 정한다. osm.json은 {"ways": [[id, tags, [[x, z], ...]], ...]}이고
좌표는 roads.py와 같다. OSM에서 층이 같은 쌍과 못 찾은 쌍은 수만 적고 넣지 않는다.
"""
from collections import Counter, defaultdict
import gzip
import json
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
streets, _ = json.loads(gzip.open(ROOT/'native/assets/data/seoul-streets.bin').read())
ways = json.loads(Path(sys.argv[1]).read_text())['ways']


def grid(x, z, size=50):
    return math.floor(x/size), math.floor(z/size)


parts = defaultdict(list)
for _, tags, line in ways:
    if 'highway' not in tags or tags.get('bridge', 'no') == 'no':
        continue
    try:
        layer = int(tags.get('layer', '1'))
    except ValueError:
        continue
    for a, b in zip(line, line[1:]):
        length = math.dist(a, b)
        if length < .5:
            continue
        n = int(length//30) + 1
        for k in range(n):
            t = (k + .5)/n
            parts[grid(a[0] + (b[0] - a[0])*t, a[1] + (b[1] - a[1])*t)].append((a, b, length, layer))


class Road:
    def __init__(self, row):
        self.row = row
        self.x, self.z, self.u, self.v, self.width = row[:5]
        self.length = math.hypot(self.u - self.x, self.v - self.z)
        self.dx, self.dz = (self.u - self.x)/self.length, (self.v - self.z)/self.length
        self.salt = row[9]
        self.layer = self.find()

    def find(self):
        x, z = (self.x + self.u)/2, (self.z + self.v)/2
        i, j = grid(x, z)
        best = None
        for a, b, length, layer in (p for k in range(-1, 2) for m in range(-1, 2) for p in parts.get((i + k, j + m), ())):
            dx, dz = (b[0] - a[0])/length, (b[1] - a[1])/length
            if abs(dx*self.dz - dz*self.dx) > .2:
                continue
            s, q = (x - a[0])*dx + (z - a[1])*dz, abs((z - a[1])*dx - (x - a[0])*dz)
            if -3 < s < length + 3 and q < 9 and (best is None or q < best[0]):
                best = q, layer
        return best and best[1]

    def meets(self, o):
        det = self.dx*o.dz - self.dz*o.dx
        if abs(det) < .2:
            return False
        s = ((o.x - self.x)*o.dz - (o.z - self.z)*o.dx)/det
        t = ((o.x - self.x)*self.dz - (o.z - self.z)*self.dx)/det
        # 차선의 가장자리끼리 겹치는 곳까지.
        a, b = o.width/2/abs(det), self.width/2/abs(det)
        return -a < s < self.length + a and -b < t < o.length + b

    def joined(self, o):
        return any(math.dist(p, q) < 1.5 for p in ((self.x, self.z), (self.u, self.v)) for q in ((o.x, o.z), (o.u, o.v)))


bridges = [Road(r) for rows in streets.values() for r in rows if len(r) > 9 and r[4] >= 6 and r[5] and r[:2] != r[2:4]]
cells = defaultdict(list)
for r in bridges:
    cells[grid((r.x + r.u)/2, (r.z + r.v)/2, 60)].append(r)
count, below = Counter(), defaultdict(list)
for (i, j), rows in cells.items():
    around = [o for k in range(-1, 2) for m in range(-1, 2) for o in cells.get((i + k, j + m), ())]
    for r in rows:
        for o in around:
            if o is r or o.salt == r.salt or not r.meets(o) or r.joined(o):
                continue
            if r.layer is None or o.layer is None:
                count['OSM에서 못 찾음'] += 1
            elif r.layer == o.layer:
                count['같은 층'] += 1
            elif r.layer > o.layer:
                count['위아래'] += 1
                below[id(r)].append(o)


def rank(r):
    return 1 + max((rank(o) for o in below[id(r)]), default=0) if below[id(r)] else 0


out = sorted([*r.row[:4], rank(r)] for r in bridges if below[id(r)])
Path(ROOT/'native/metal/src/port/data/road-layers.json').write_text(json.dumps(out, separators=(',', ':')) + '\n')
print(dict(count), len(out), '토막', Counter(r[4] for r in out))
