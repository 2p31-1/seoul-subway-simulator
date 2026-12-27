#!/usr/bin/env python3
"""4호선, 수인분당선, 공항철도, 1호선의 대피선이 본선에서 벌어지는 모양을 OSM에서 잰다.

Usage: south-loops.py rails.json native/assets/data/seoul.json native/metal/src/port/data/south-loops.txt K4 Kd Ke
       south-loops.py rails.json native/assets/data/seoul.json native/metal/src/port/data/l1-loops.txt K1S
rails.json은 rails.py가 만든다. 하행 본선을 따라 10 m마다 수직으로 자르고, 승강장 바깥의
선로를 양쪽으로 따라가며 본선에 닿을 때까지의 거리를 적는다.
`@ 역번호` 아래 한 줄은 `거리 하행쪽 상행쪽`(m)이다. 거리는 역의 가운데에서 하행 쪽으로 잰
값이고, 하행쪽은 하행 본선에서 하행 대피선까지, 상행쪽은 상행 본선에서 상행 대피선까지다.
지도에 한쪽만 있으면(월곶) 다른 쪽도 같다고 본다. 본선에 닿기 전에 기지로 갈라져 나가는
선로(죽전의 상행 쪽)는 거기서부터 반대쪽의 값을 쓴다.
한대앞은 4호선, 오이도는 수인분당선이 안쪽의 곧은 본선이고 다른 노선이 바깥이다.
"""
import json
import math
import sys

STEP, REACH = 10, 560
STATIONS = {
    'K4': ['444', '448', '449', '453', '454'],
    'Kd': ['K232', 'K233', 'K237', 'K241', 'K246', 'K249', 'K258', 'K260', 'K262', 'K264', 'K267'],
    'Ke': ['A04', 'A072'],
    'K1S': ['101', '103', '104', '105', '107', '113', '116', 'P174', 'P176', 'P177'],
}
# 지도가 뒤쪽 분기기를 11.6도의 곧은 선 하나로 그린 역. 앞쪽에서 잰 모양을 뒤집어 쓴다.
MIRRORED = {'A04'}
# 자료의 점열이 대피선을 지나는 역: 점열에서 두 본선까지의 좌우 거리(m).
# 신창은 상행의 점열이 역에서 시작한다.
MAINS = {'P174': (10.3, 14.4), 'P177': (0, 3.5)}
rails, network, target, *keys = sys.argv[1:]
data = json.load(open(rails))
nodes = {str(k): v for k, v in (data['nodes'] if isinstance(data['nodes'], list) else data['nodes'].items())}
routes = json.load(open(network))
# 1호선 밑을 지나는 도시철도(도봉산의 7호선)를 대피선으로 읽지 않는다.
LINES = [[p for n in refs if (p := nodes.get(str(n)))] for _, tags, refs in data['ways'] if keys != ['K1S'] or tags['railway'] == 'rail']
SEGMENTS = [(*a, *b) for line in LINES for a, b in zip(line, line[1:]) if a != b]


def cut(ax, az, bx, bz, o, t):
    """수직선까지의 좌우 거리. 만나지 않으면 None."""
    u = (ax - o[0]) * t[0] + (az - o[1]) * t[1]
    v = (bx - o[0]) * t[0] + (bz - o[1]) * t[1]
    if u * v > 0 or u == v or abs(u - v) < 0.9 * math.hypot(bx - ax, bz - az):
        return None
    f = u / (u - v)
    return -(ax + (bx - ax) * f - o[0]) * t[1] + (az + (bz - az) * f - o[1]) * t[0]


def centre(route, i, path, along):
    """상·하행 정차점의 중간을 하행 본선에 내린 자리."""
    forward, back = route['forward'], route['back']
    # 종점은 마지막 구간의 끝이다.
    a, b = (forward[i][0], back[len(back) - i][0]) if i < len(forward) else (forward[-1][-1], back[0][0])
    p = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
    here = along[min(range(len(path)), key=lambda k: math.dist(path[k], a))]
    best = math.inf, 0
    for (x, z), (u, v), s in zip(path, path[1:], along):
        run = math.dist((x, z), (u, v))
        if not run or s + run < here - 235 or s > here + 235:
            continue
        f = min(max(((p[0] - x) * (u - x) + (p[1] - z) * (v - z)) / run ** 2, 0), 1)
        best = min(best, (math.dist(p, (x + (u - x) * f, z + (v - z) * f)), s + f * run))
    return best[1]


def frame(path, along, d):
    for a, b, s in zip(path, path[1:], along):
        run = math.dist(a, b)
        # 종점 너머는 마지막 토막을 곧게 늘인다.
        if run and (s <= d <= s + run or d > s + run and b is path[-1]):
            t = (b[0] - a[0]) / run, (b[1] - a[1]) / run
            return (a[0] + t[0] * (d - s), a[1] + t[1] * (d - s)), t
    raise ValueError(d)


def main(cuts, start, x):
    """가운데에서 `x` 떨어진 선로를 양쪽으로 이어 간 좌우 거리."""
    out = {start: x}
    for step in (1, -1):
        i, last = start, x
        while 0 <= i + step < len(cuts):
            i += step
            last = min(cuts[i], key=lambda y: abs(y - last), default=last)
            out[i] = last
    return out


def follow(cuts, start, side):
    """승강장에서 바깥 선로를 따라 본선까지. cuts는 본선에서 잰 선로들의 거리."""
    near = [x * side for x in cuts[start] if 7 < x * side < 17]
    if not near:
        return None
    out = {start: min(near)}
    for step in (1, -1):
        i, x = start, out[start]
        while 0 <= i + step < len(cuts):
            i += step
            found = [y * side for y in cuts[i] if y * side > -0.3 and -2.6 < y * side - x < 1.7]
            if not found:
                break
            # 본선 가까이에서는 본선도 후보에 든다. 대피선이 지도에 따로 있는 동안은 그것을 따라간다.
            apart = [y for y in found if y >= 0.3 and (x > 2.6 or y < x + 0.3)]
            x = min(apart, default=0)
            out[i] = x
            if x < 0.3:
                break
    return out


def joined(own, other, start, n):
    """본선에 닿은 뒤는 0. 닿지 않고 다시 멀어지면 반대쪽의 값을 쓴다."""
    row = [0.] * n
    for i, x in own.items():
        row[i] = x
    for edge, step in ((max(own), -1), (min(own), 1)):
        if own[edge] < 0.3 or other is None:
            continue
        ends = range(start, edge - step, -step)
        turn = min(ends, key=lambda i: own[i])
        for i in range(turn, n if step < 0 else -1, -step):
            row[i] = min(own[turn], other.get(i, 0.))
    return row


def smooth(row, width):
    reach = int(width * 3)
    weights = [math.exp(-(h / width) ** 2 / 2) for h in range(-reach, reach + 1)]
    last = len(row) - 1
    return [sum(row[min(last, max(0, i + h))] * w for h, w in zip(range(-reach, reach + 1), weights)) / sum(weights)
            for i in range(len(row))]


text = ['# 자료 © OpenStreetMap contributors, ODbL. scripts/seoul/south-loops.py가 만든다.']
for key in keys:
    codes = STATIONS[key]
    route = routes[key]
    path = [p for leg in route['forward'] for p in leg]
    back = [p for leg in route['back'] for p in leg]
    along = [0]
    for a, b in zip(path, path[1:]):
        along.append(along[-1] + math.dist(a, b))
    for code in codes:
        i = [s[0] for s in route['stops']].index(code)
        middle = centre(route, i, path, along)
        ts = list(range(-REACH, REACH + 1, STEP))
        down, up = [], []
        for t in ts:
            o, way = frame(path, along, middle + t)
            near = [s for s in SEGMENTS if abs(s[0] - o[0]) < 400 and abs(s[1] - o[1]) < 400]
            found = [x for s in near if (x := cut(*s, o, way)) is not None and abs(x) < 60]
            other = min((x for a, b in zip(back, back[1:]) if (x := cut(*a, *b, o, way)) is not None), key=abs, default=0)
            down.append(found)
            up.append([x - other for x in found])
        start = ts.index(0)
        if code in MAINS:
            own, far = (main(down, start, x) for x in MAINS[code])
            down, up = [[[x - road[k] for x in found] for k, found in enumerate(down)] for road in (own, far)]
        own = [follow(down, start, -1), follow(up, start, 1)]
        rows = [joined(a or b, b, start, len(ts)) for a, b in (own, own[::-1])]
        # 지도의 꺾인 점을 분기기가 지나는 곡선으로.
        rows = [smooth(row, 1.2) for row in rows]
        if code in MIRRORED:
            hall = start + 7
            for row in rows:
                scale = row[hall] / row[start - 7]
                for k in range(hall + 1, len(row)):
                    row[k] = row[2 * start - k] * scale
        text.append(f'@ {code}')
        used = [k for k in range(len(ts)) if max(r[k] for r in rows) > 0.005]
        # 재는 구간 안에서 본선에 닿지 않는 쪽은 끝까지 적는다(한대앞의 상록수 쪽).
        for k in range(max(used[0] - 1, 0), min(used[-1] + 2, len(ts))):
            text.append(f'{ts[k]} {rows[0][k]:.2f} {rows[1][k]:.2f}')
        toe = [(ts[min(k for k in used if r[k] > 0.05)], ts[max(k for k in used if r[k] > 0.05)]) for r in rows]
        print(key, code, route['stops'][i][1], '승강장 옆', [round(r[start], 1) for r in rows], '분기', toe, '지도에 있음', [o is not None for o in own])
open(target, 'w').write('\n'.join(text) + '\n')
