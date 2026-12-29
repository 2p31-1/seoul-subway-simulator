"""한쪽으로만 달리는 도로의 차로 수와 자리를 바로잡는 표를 만든다.

python3 scripts/seoul/road-lanes.py <links.pickle> <osm.json> [x0 z0 x1 z1]

roads.py는 차로 수가 적히지 않은 일방 도로에 왕복 도로의 값을 주었고, OSM에 왕복 합계가 적힌 곳도 한 방향의
값으로 썼다. 넓어진 만큼 상하행을 벌려 놓아 자리도 밀렸다. 방향별 차로 수는 국토교통부 표준노드링크
(MOCT_LINK, LANES)에서 얻고, 자리는 OSM의 가운데 선으로 되돌린 뒤 새 폭으로 다시 벌린다.
상하행이 갈라진 토막이 있는 줄기만, 줄이는 것만 하고, 화살표가 적힌 차로보다 적게 줄이지 않는다. 코드에서 손으로 맞춘 줄기는 빼고, 코드나
선로 옆 도로의 표에 좌표가 적힌 끝점과 한강 다리는 움직이지 않는다.

links.pickle은 [(id, 차로, 등급, 형태, 이름, [(x, z), ...]), ...], osm.json은 {"ways": [[id, tags, [[x, z], ...]], ...]}이고
좌표는 roads.py와 같다. 네 수를 주면 그 네모 안에 가운데가 있는 줄기만 고친다.
"""
from collections import Counter, defaultdict
import gzip
import json
import math
from pathlib import Path
import pickle
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT/'native/assets/data'
PORT = ROOT/'native/metal/src/port/data'
SCENE = ROOT/'native/metal/src/port/scene'
links = pickle.loads(Path(sys.argv[1]).read_bytes())
ways = json.loads(Path(sys.argv[2]).read_text())['ways']
area = [float(v) for v in sys.argv[3:7]]


class Road:
    def __init__(self, r):
        self.key = r[:4]
        self.x, self.z, self.u, self.v, self.width, self.bridge, self.forward, self.back, self.freeway = r[:9]
        r = r + [0]*30
        self.salt, self.chain = r[9:11]
        self.turns, self.bus = r[20:22]
        self.name = r[22] or ''
        self.divided = bool(r[24])
        self.begin, self.end = r[12:14]
        self.length = math.hypot(self.u - self.x, self.v - self.z)
        self.dx, self.dz = (self.u - self.x)/self.length, (self.v - self.z)/self.length

    def middle(self):
        return (self.x + self.u)/2, (self.z + self.v)/2


# 소금은 다른 길끼리도 겹치므로 끝과 시작이 맞닿은 토막만 한 줄기로 본다.
def one_way(r):
    return len(r) > 9 and r[6] and not r[7] and not r[8] and r[4] >= 5 and math.dist(r[:2], r[2:4]) >= .5


def nodes_of(line):
    return [tuple(r.key[:2]) for r in line] + [tuple(line[-1].key[2:])]


rows_of_map = [r for rows in json.loads(gzip.open(DATA/'seoul-streets.bin').read())[0].values() for r in rows]
roads = [Road(r) for r in rows_of_map if one_way(r)]
begins = {(r.salt, r.x, r.z): r for r in roads}
stops = {(r.salt, r.u, r.v) for r in roads}
chains, seen = [], set()
for r in sorted(roads, key=lambda r: ((r.salt, r.x, r.z) in stops, r.chain)):
    line = []
    while r and id(r) not in seen:
        seen.add(id(r))
        line.append(r)
        r = begins.get((r.salt, r.u, r.v))
    if line:
        chains.append(line)

by_hand = set()
for path in SCENE.rglob('*.rs'):
    # 이화교의 거더는 다리의 폭을 따라간다. 그 줄의 좌표는 소금도 아니다.
    if path.name == 'blue_span.rs':
        continue
    for row in path.read_text().splitlines():
        if 'salt' in row or 'GALLERY' in row:
            by_hand.update(int(v) for v in re.findall(r'\b(\d{2,4})\b', row))
survey = (SCENE/'road_survey.rs').read_text()
by_hand.update(int(v) for v in re.findall(r'^\s+(\d{3,4}) => \(', survey, re.M))
by_hand.update(int(v) for v in re.findall(r'(?:chain|id) == (\d{3,4})\.', (SCENE/'gyeongwon_road.rs').read_text()))

# 코드에 좌표로 적힌 끝점은 그 자리에 있어야 한다.
fixed = set()
number = r'(-?\d+(?:\.\d+)?)\.?'
for path in SCENE.rglob('*.rs'):
    text = path.read_text()
    for pair in re.findall(number + r', ' + number, text) + re.findall(r'[xu] == ' + number + r' && r?\.?[zv] == ' + number, text):
        fixed.add(tuple(float(v) for v in pair))
for file in ('cut-roads.json', 'yard-roads.json'):
    rows = json.loads((PORT/file).read_text())
    for row in rows if isinstance(rows, list) else [r for v in rows.values() for r in v]:
        fixed |= {tuple(row[:2]), tuple(row[2:4])}
spans = re.findall(r'crossing\("[^"]+", \d+, \[([^]]+)\], \[([^]]+)\], (\d+)\.', (SCENE/'han_crossings.rs').read_text())
spans = [([float(v) for v in a.split(',')[:2]], [float(v) for v in b.split(',')[:2]], float(w)) for a, b, w in spans]


def over_the_river(r):
    if not r.bridge:
        return False
    x, z = r.middle()
    for (a, b), (c, d), w in spans:
        n = math.hypot(c - a, d - b)
        dx, dz = (c - a)/n, (d - b)/n
        if -10 < (x - a)*dx + (z - b)*dz < n + 10 and abs((z - b)*dx - (x - a)*dz) < w/2 + 45:
            return True
    return False



def parts(lines, size):
    """[(점들, 덧붙일 것)]을 칸으로 나눈다."""
    out = defaultdict(list)
    for line, extra in lines:
        for a, b in zip(line, line[1:]):
            n = math.dist(a, b)
            if n < .3:
                continue
            d = (b[0] - a[0])/n, (b[1] - a[1])/n
            cells = {(math.floor((a[0] + d[0]*t)/size), math.floor((a[1] + d[1]*t)/size)) for t in [min(n, k*size/2) for k in range(int(n//(size/2)) + 2)]}
            for cell in cells:
                out[cell].append((a, n, d, extra))
    return out


def beside(grid, size, p, h, sign, low, high, slack):
    """`p` 옆의 토막과 `h`의 오른쪽으로 잰 거리. `sign`이 -1이면 마주 오는 것."""
    i, j = math.floor(p[0]/size), math.floor(p[1]/size)
    done = set()
    for a, n, d, extra in (e for k in (-1, 0, 1) for m in (-1, 0, 1) for e in grid.get((i + k, j + m), ())):
        if (a, d) in done or (d[0]*h[0] + d[1]*h[1])*sign < .93:
            continue
        done.add((a, d))
        t = (p[0] - a[0])*d[0] + (p[1] - a[1])*d[1]
        if -4 < t < n + 4:
            q = (a[1] + d[1]*t - p[1])*h[0] - (a[0] + d[0]*t - p[0])*h[1]
            if low <= q <= high:
                yield q, extra


nodes = parts([([tuple(p) for p in l[5]], (l[1], l[4])) for l in links if l[1] > 0], 50)
kinds = {'primary', 'secondary', 'tertiary', 'trunk', 'residential', 'unclassified'}
single = []
for _, tags, line in ways:
    if tags.get('highway') in kinds and tags.get('oneway') in ('yes', 'true', '1', '-1') and len(line) > 1:
        line = [tuple(p) for p in line]
        lanes = tags.get('lanes', '')
        single.append((line[::-1] if tags['oneway'] == '-1' else line, (int(lanes) if lanes.isdigit() else 0, tags.get('name', ''))))
mapped = parts(single, 25)


def nearest(found, name, ease=0):
    """이름이 같은 것을 앞세워 가장 가까운 것."""
    best = None
    for q, (lanes, other) in found:
        if name and other and other != name and not ease:
            continue
        score = abs(q) - (ease if name and other == name else 0)
        if ease and other != name and abs(q) > 9:
            continue
        if best is None or score < best[0]:
            best = score, q, lanes, other == name
    return best and best[1:]


def width(lanes):
    return max(7, round(lanes*3.25 + .6))


def turning(mask):
    n = 0
    while mask:
        mask //= 8
        n += 1
    return n


def level(line, lanes, held):
    """60 m 안에서 줄었다 돌아오는 차로 수를 편다. 하나 늘었다 줄거나 화살표가 적힌 곳은 교차로 어귀로 보고 둔다."""
    i = 0
    while i < len(lanes):
        j = i
        while j < len(lanes) and lanes[j] == lanes[i]:
            j += 1
        if i and j < len(lanes) and lanes[i - 1] == lanes[j] and sum(r.length for r in line[i:j]) < 60 and not any(held[i:j]):
            n = lanes[j]
            if lanes[i] < n or lanes[i] > n + 1:
                for k in range(i, j):
                    lanes[k] = min(line[k].forward, max(n, turning(int(line[k].turns))))
                count['편 차로 수'] += 1
        i = j


# 가운데에 버스전용차로가 있는 구간: 이름, 네모. 링크의 차로 수는 버스차로를 합한 것이다. 통일로 무악재는 방향마다
# 일반 차로 둘과 파란 선의 버스차로 하나다. https://commons.wikimedia.org/wiki/File:Muakjae_and_Ansan.jpg
MIDDLE_BUS = [('통일로', (-3300, -2800, -1600, -700))]


# 두 차도 사이의 띠에 고가의 교각이 서는 길: 줄기, 네모, 새 폭, 바깥으로 미는 거리. 의정부중앙역의 호국로는 방향마다 세 차로이고
# 교각은 경계석을 두른 띠에 선다. 폭과 거리는 띠가 3 m 넘게 남도록 정한 추정이다.
STRIPS = [({1059, 6702, 2984, 148}, (5650, -20100, 6900, -19600), 9, .7)]


def strip(r):
    x, z = r.middle()
    return next(((w, d) for salts, (a, b, c, e), w, d in STRIPS if int(r.salt) in salts and a < x < c and b < z < e), None)


def bus_lane(r, name, n):
    x, z = r.middle()
    return 2 if n > 2 and any(name == m and a < x < c and b < z < d for m, (a, b, c, d) in MIDDLE_BUS) else r.bus


table, count, length, planned, drafts, slim = {}, Counter(), Counter(), [], [], []
for line in chains:
    if any(int(r.salt) in by_hand for r in line):
        length['손으로 맞춘 줄기'] += sum(r.length for r in line)
        continue
    if not any(r.divided for r in line):
        # 갈라지지 않은 일방 길은 차로 수가 안 적히면 두 차로를 받았다. 링크와 OSM이 한 차로라 하는 것만 줄이고 자리는 그대로 둔다.
        # 월계로53길: https://commons.wikimedia.org/wiki/File:Korail-118-Wolgye-station-entrance-3-20181126-134330.jpg
        if any(r.forward != 2 or r.width != 7 or r.bridge or turning(int(r.turns)) > 1 for r in line):
            continue
        found = [(nearest(beside(nodes, 50, r.middle(), (r.dx, r.dz), 1, -9, 9, 2), r.name), r.length) for r in line]
        tags = [nearest(beside(mapped, 25, r.middle(), (r.dx, r.dz), 1, -3, 3, 2), r.name) for r in line]
        whole = sum(r.length for r in line)
        if sum(l for v, l in found if v and v[1] == 1) > .7*whole and not any(v and v[1] > 1 for v, _ in found) and all(not t or t[1] < 2 for t in tags):
            slim.append(line)
            length['한 차로 일방'] += whole
        continue
    if area and not any(area[0] < r.middle()[0] < area[2] and area[1] < r.middle()[1] < area[3] for r in line):
        continue
    held = [over_the_river(r) for r in line]
    name = next((r.name for r in line if r.name), '')
    votes = [nearest(beside(nodes, 50, r.middle(), (r.dx, r.dz), 1, -22, 22, 2), name, 12) for r in line]
    lanes, moves = [], []
    for n, r in enumerate(line):
        poll = Counter()
        for vote, o in list(zip(votes, line))[max(0, n - 6):n + 7]:
            away = abs(o.chain - r.chain)
            if vote and away < 2000:
                poll[vote[1]] += o.length*(3 if vote[2] else 1)/(1 + away/800)
        own = nearest(beside(mapped, 25, r.middle(), (r.dx, r.dz), 1, -9, 1.5, 2), name)
        want = max(max(poll, key=poll.get), turning(int(r.turns))) if poll else r.forward
        # OSM에 적힌 값이 하나만 많으면 버스 차로나 넓어진 어귀로 보고 둔다.
        if own and own[1] == r.forward and r.forward - want <= 1:
            want = r.forward
        # 둘 많으면 가운데 값. 종로는 OSM이 옛 4차로, 링크는 버스차로를 뺀 2차로인데 실제로는 버스차로까지 셋이다.
        # https://news.seoul.go.kr/traffic/archives/34157
        elif own and own[1] == r.forward and r.forward - want == 2 and r.forward <= 6:
            want += 1
        lanes.append(r.forward if held[n] else min(r.forward, want))
        moves.append(own)
        inside = not area or area[0] < r.middle()[0] < area[2] and area[1] < r.middle()[1] < area[3]
        length['링크 없음' if not poll else '줄임' if lanes[-1] < r.forward else '그대로'] += r.length*inside
    level(line, lanes, held)
    if lanes == [r.forward for r in line] and not any(map(strip, line)):
        continue
    drafts.append((line, held, name, lanes, moves))

# 마주 오는 차도의 새 폭과 자리를 알아야 둘 사이를 벌릴 수 있어, 차로 수를 모두 정한 뒤에 옮긴다.
fresh = {id(r): n for line, _, _, lanes, _ in drafts for r, n in zip(line, lanes)}
facing = parts([([tuple(r.key[:2]), tuple(r.key[2:])], r) for r in roads], 25)


def oncoming(p, h, line):
    """`p`의 왼쪽에서 마주 오는 가장 가까운 차도와 그 거리."""
    found = [(q, o) for q, o in beside(facing, 25, p, h, -1, -45, -1, 0) if o.salt != line[0].salt]
    return max(found, key=lambda f: f[0], default=None)


for line, held, name, lanes, moves in drafts:
    shift = []
    for r, n, own in zip(line, lanes, moves):
        if strip(r):
            shift.append(strip(r)[1])
            continue
        # 차로가 그대로인 토막은 OSM에서 못 찾아도 옆 토막의 옮김을 베끼지 않는다.
        if n == r.forward:
            shift.append(0.)
            continue
        if own is None:
            shift.append(None)
            continue
        q, w = own[0], width(n)
        x, z = r.middle()
        base = x - r.dz*q, z + r.dx*q
        twin = nearest(beside(mapped, 25, base, (r.dx, r.dz), -1, -40, -1, 2), name)
        push = min(w*.4, max(0, (w + .65 + twin[0])/2)) if twin else 0
        other = oncoming(base, (r.dx, r.dz), line)
        if other:
            gap, o = other
            m = fresh.get(id(o), o.forward)
            if m == o.forward:
                # 맞은편이 제자리에 남으면 벌리는 몫을 이쪽이 다 진다. 지도에 있던 자리보다 멀어지지는 않는다.
                push = max(push, min((w + o.width)/2 + .65 + gap, -q))
            elif twin:
                push = max(push, min(w*.4, ((w + width(m))/2 + .65 + twin[0])/2))
        shift.append(q + push)
    known = [i for i, d in enumerate(shift) if d is not None]
    shift = [shift[min(known, key=lambda k: abs(k - i))] if known else 0. for i in range(len(line))]
    shift = [sum(shift[max(0, i - 1):i + 2])/len(shift[max(0, i - 1):i + 2]) for i in range(len(line))]
    want = []
    for i in range(len(line) + 1):
        a, b = line[max(0, i - 1)], line[min(len(line) - 1, i)]
        d = (shift[max(0, i - 1)] + shift[min(len(line) - 1, i)])/2
        across = -(a.dz + b.dz), a.dx + b.dx
        n = math.hypot(*across) or 1
        still = nodes_of(line)[i] in fixed or held[max(0, i - 1)] or held[min(len(line) - 1, i)]
        want.append((0., 0.) if still else (across[0]/n*d, across[1]/n*d))
    planned.append((line, lanes, want, name))

# 고치지 않는 길과 나눠 쓰는 끝점은 그대로 두고, 고치는 길끼리 나눠 쓰는 끝점은 함께 옮긴다.
uses, moves = Counter(), defaultdict(list)
for r in rows_of_map:
    uses.update({tuple(r[:2]), tuple(r[2:4])})
for line, _, want, _ in planned:
    for i, (p, d) in enumerate(zip(nodes_of(line), want)):
        moves[p].append((d, 1 + (0 < i < len(line))))
joint = {}
for p, all_of in moves.items():
    if p in fixed or uses[p] > sum(n for _, n in all_of):
        joint[p] = 0., 0.
    elif len(all_of) > 1:
        joint[p] = tuple(sum(d[k] for d, _ in all_of)/len(all_of) for k in (0, 1))
placed = []
for line, lanes, want, name in planned:
    at = [0.]
    for r in line:
        at.append(at[-1] + r.length)
    pulls = [(at[i], [joint[p][k] - want[i][k] for k in (0, 1)]) for i, p in enumerate(nodes_of(line)) if p in joint]
    points = []
    for i, p in enumerate(nodes_of(line)):
        d = joint.get(p)
        if d is None:
            # 가까운 이음매가 물러난 만큼을 6%의 기울기로 나눠 진다.
            back = max(([v*max(0, 1 - abs(at[i] - s)*.06/max(.01, math.hypot(*e))) for v in e] for s, e in pulls), key=lambda e: math.hypot(*e), default=(0, 0))
            d = want[i][0] + back[0], want[i][1] + back[1]
        points.append((round(p[0] + d[0], 1), round(p[1] + d[1], 1)))
    for r, p, q in zip(line, points, points[1:]):
        n = math.dist(p, q)
        if n < .4 or ((q[0] - p[0])*r.dx + (q[1] - p[1])*r.dz)/n < .8:
            count['뒤집힐 뻔한 줄기'] += 1
            points = nodes_of(line)
            break
    # 이음매의 꺾임은 두 토막의 방향으로 다시 잰다.
    bends = []
    for a, b, c, r, o in zip(points, points[1:], points[2:], line, line[1:]):
        h = math.atan2(c[1] - b[1], c[0] - b[0]) - math.atan2(b[1] - a[1], b[0] - a[0])
        bends.append(max(-127, min(127, round(math.remainder(h, math.tau)*100))) if o.begin or r.end else 0)
    placed.append((line, lanes, points, bends, name))

for line in slim:
    for r in line:
        table[tuple(r.key)] = (*r.key, 6, 1, r.chain, r.begin, r.end, r.bus)

# 고치지 않는 줄기도 버스차로는 받는다. 모양은 그대로 둔다.
known = {id(line) for line, *_ in placed}
for line in chains:
    if id(line) not in known and any(r.forward > 2 for r in line):
        name = next((r.name for r in line if r.name), '')
        placed.append((line, [r.forward for r in line], nodes_of(line), None, name))

# 중앙버스차로는 중앙 정류장 사이로 이어진다. 정류장은 버스차로 오른쪽의 섬이라 그 방향의 차도 안이나 옆에 있다.
islands = [(s['x'], s['z']) for s in json.loads((PORT/'bus-stops.json').read_text())['stops'] if s['type'] == '중앙차로']
served = defaultdict(list)
for x, z in islands:
    best = None
    for k, (line, lanes, points, _, _) in enumerate(placed):
        at = 0
        for n, p, q in zip(lanes, points, points[1:]):
            l = math.dist(p, q)
            dx, dz = (q[0] - p[0])/l, (q[1] - p[1])/l
            t, side = (x - p[0])*dx + (z - p[1])*dz, (z - p[1])*dx - (x - p[0])*dz
            if -2 < t < l + 2 and n > 2 and not line[0].bridge and abs(side) < width(n)/2 + 4 and (not best or abs(side) < best[0]):
                best = abs(side), k, at + t
            at += l
    if best:
        served[best[1]].append(best[2])
count['중앙 정류장이 붙은 줄기'], count['붙은 중앙 정류장'] = len(served), sum(map(len, served.values()))
for k, (line, lanes, points, bends, name) in enumerate(placed):
    spans = []
    for s in sorted(served.get(k, [])):
        if spans and s - spans[-1][1] < 1800:
            spans[-1][1] = s + 350
        else:
            spans.append([s - 350, s + 350])
    run = 0
    far = line[0].chain/10
    for i, (r, n, p, q) in enumerate(zip(line, lanes, points, points[1:])):
        middle = run + math.dist(p, q)/2
        run += math.dist(p, q)
        bus = 2 if n > 2 and any(a < middle < b for a, b in spans) else bus_lane(r, name, n)
        length['중앙버스차로'] += math.dist(p, q)*(bus == 2)
        if bends is None:
            if bus != r.bus:
                table[tuple(r.key)] = (*p, *q, r.width, n, r.chain, r.begin, r.end, bus)
        elif n < r.forward or strip(r) or bus != r.bus or math.dist(p, r.key[:2]) + math.dist(q, r.key[2:]) > .05:
            table[tuple(r.key)] = (*p, *q, strip(r)[0] if strip(r) else width(n) if n < r.forward else r.width, n, round(far*10), bends[i - 1] if i else r.begin, bends[i] if i < len(bends) else r.end, bus)
        far += math.dist(p, q)
# 지하차도는 이어지는 도로를 따라간다.
ends = {}
for key, row in table.items():
    ends[key[:2]] = (row[:2], row[4], row[5])
    ends[key[2:]] = (row[2:4], row[4], row[5])
under = defaultdict(list)
for row, _ in json.loads((PORT/'road-underpasses.json').read_text()):
    under[row[11]].append(row)
# 지하차도는 rows_of_map에 없어, 그 어귀에 닿은 끝이 끊긴 끝으로 세어진다.
mouths = {tuple(p) for rows in under.values() for p in (rows[0][:2], rows[-1][2:4])}
for rows in under.values():
    a, b = (ends.get(tuple(p)) for p in (rows[0][:2], rows[-1][2:4]))
    if not a and not b or rows[0][10]:
        continue
    points = [r[:2] for r in rows] + [rows[-1][2:4]]
    run = [0]
    for p, q in zip(points, points[1:]):
        run.append(run[-1] + math.dist(p, q))
    move = [[e[0][k] - p[k] if e else 0 for k in (0, 1)] for e, p in ((a, points[0]), (b, points[-1]))]
    placed = [[round(p[k] + move[0][k] + (move[1][k] - move[0][k])*t/run[-1], 1) for k in (0, 1)] for p, t in zip(points, run)]
    n = min(int(rows[0][9]), *(e[2] for e in (a, b) if e))
    for r, p, q in zip(rows, placed, placed[1:]):
        table[tuple(r[:4])] = (*p, *q, min(r[8], width(n)), n, *r[12:15], 0)
    count['지하차도'] += 1

# 넓던 차도의 가장자리에서 끝나던 옆길을 좁아진 차도까지 잇는다. 폭 0은 끝점만 옮긴다는 뜻이다.
def off(x, z, u, v, w, px, pz):
    n = math.hypot(u - x, v - z)
    dx, dz = (u - x)/n, (v - z)/n
    t = (px - x)*dx + (pz - z)*dz
    k = max(0, min(n, t))
    return math.hypot(max(0, -t, t - n), max(0, abs((px - x)*dz - (pz - z)*dx) - w/2)), (x + dx*k, z + dz*k), w


grid = defaultdict(list)
for r in rows_of_map:
    if math.dist(r[:2], r[2:4]) < .5:
        continue
    new = table.get(tuple(r[:4])) if one_way(r) else None
    if new or r[4] >= 6:
        pair = r[:5], (new[:5] if new else r[:5]), r
        for i in range(int((min(r[0], r[2]) - 25)//50), int((max(r[0], r[2]) + 25)//50) + 1):
            for j in range(int((min(r[1], r[3]) - 25)//50), int((max(r[1], r[3]) + 25)//50) + 1):
                grid[i, j].append(pair)
for r in rows_of_map:
    key = tuple(r[:4])
    if key in table or r[5] or r[8] or math.dist(key[:2], key[2:]) < 1:
        continue
    points = [key[:2], key[2:]]
    for i, p in enumerate(points):
        close = [c for c in grid[int(p[0]//50), int(p[1]//50)] if c[2] is not r]
        if uses[p] > 1 or p in fixed or not any(c[0] != c[1] and off(*c[0], *p)[0] == 0 for c in close):
            continue
        gap, foot, w = min(off(*c[1], *p) for c in close)
        if gap > .3:
            k = 1 - max(0, w/2 - .8)/math.dist(p, foot)
            points[i] = p[0] + (foot[0] - p[0])*k, p[1] + (foot[1] - p[1])*k
    if points != [key[:2], key[2:]]:
        n = math.dist(*points)
        if ((points[1][0] - points[0][0])*(key[2] - key[0]) + (points[1][1] - points[0][1])*(key[3] - key[1]))/n/math.dist(key[:2], key[2:]) < .8:
            count['꺾여서 못 이은 옆길'] += 1
            continue
        table[key] = (*points[0], *points[1], 0, 0, 0, 0, 0, 0)
        count['이은 옆길'] += 1

# 함께 좁아진 갈래의 끝도 큰길의 새 가장자리까지 잇는다.
for line in chains:
    for r, i in ((line[0], 0), (line[-1], 2)):
        key, p = tuple(r.key), tuple(r.key[i:i + 2])
        row = table.get(key)
        if uses[p] > 1 or p in fixed or p in mouths or r.bridge or not (row and row[4]):
            continue
        close = [c for c in grid[int(p[0]//50), int(p[1]//50)] if len(c[2]) < 10 or c[2][9] != r.salt]
        if not any(off(*c[0], *p)[0] == 0 for c in close):
            continue
        ends = [row[:2], row[2:4]]
        gap, foot, w = min(off(*c[1], *ends[i//2]) for c in close)
        if gap <= .3:
            continue
        a = ends[i//2]
        k = 1 - max(0, w/2 - .8)/math.dist(a, foot)
        ends[i//2] = tuple(round(a[m] + (foot[m] - a[m])*k, 1) for m in (0, 1))
        n = math.dist(*ends)
        if n < .5 or ((ends[1][0] - ends[0][0])*r.dx + (ends[1][1] - ends[0][1])*r.dz)/n < .8:
            count['꺾여서 못 이은 갈래'] += 1
            continue
        # 이 토막이 돌아간 만큼 이웃과의 꺾임도 고친다.
        turn = round(math.remainder(math.atan2(ends[1][1] - ends[0][1], ends[1][0] - ends[0][0]) - math.atan2(row[3] - row[1], row[2] - row[0]), math.tau)*100)
        begin, end = row[7:9]
        if len(line) > 1:
            near = line[1] if i == 0 else line[-2]
            if i == 0:
                end = max(-127, min(127, end - turn))
            else:
                begin = max(-127, min(127, begin + turn))
            if tuple(near.key) in table:
                o = list(table[tuple(near.key)])
                o[7 if i == 0 else 8] = end if i == 0 else begin
                table[tuple(near.key)] = tuple(o)
        table[key] = (*ends[0], *ends[1], *row[4:7], begin, end, row[9])
        count['이은 갈래'] += 1

rows = [[round(v*10) for v in (*key, *row[:4])] + [round(v) for v in row[4:]] for key, row in sorted(table.items())]
(PORT/'road-lanes.bin').write_bytes(gzip.compress(json.dumps(rows, separators=(',', ':')).encode(), mtime=0))
print({k: f'{v/1000:.0f} km' for k, v in length.items()}, dict(count), len(rows), '토막')
moved = sorted(math.dist(k[:2], v[:2]) for k, v in table.items())
print('움직임 중앙, 90%, 최대', [round(moved[int((len(moved) - 1)*q)], 1) for q in (.5, .9, 1)] if moved else None)
