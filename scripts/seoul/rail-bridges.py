#!/usr/bin/env python3
"""도로 위의 철교를 노선마다 찾아 rail_bridges.rs의 표로 쓴다.

rail-bridges.py <지도에서 뽑은 json> > native/metal/src/port/scene/rail_bridges.rs 의 표

지도(OpenStreetMap)의 bridge 표시가 있는 철도 가운데 차도를 실제로 넘고
노선에서 15 m 안에 있는 것만 고른다. 좌표는 앱의 동쪽, 남쪽 m이다.
json의 ways는 [번호, 꼬리표, [[동, 남], ...]]의 목록이다.
"""
import json, math, sys

LINES = ['K1', 'K1S', 'K1D', 'K1G', 'Kc', 'KcS', 'KcN', 'KcD', 'Kd', 'Kf', 'KfG', 'Kh', 'Ki']
ROADS = {'motorway', 'trunk', 'primary', 'secondary', 'tertiary', 'residential', 'unclassified', 'service', 'living_street'}
ROADS |= {r + '_link' for r in list(ROADS)}


def cut(a, b, c, d):
    """두 선분이 만나는 자리."""
    rx, rz, sx, sz = b[0] - a[0], b[1] - a[1], d[0] - c[0], d[1] - c[1]
    k = rx * sz - rz * sx
    if abs(k) < 1e-9:
        return None
    t = ((c[0] - a[0]) * sz - (c[1] - a[1]) * sx) / k
    u = ((c[0] - a[0]) * rz - (c[1] - a[1]) * rx) / k
    return 0 <= t <= 1 and 0 <= u <= 1


def main():
    ways = json.load(open(sys.argv[1]))['ways']
    rails = [w for w in ways if w[1].get('railway') in ('rail', 'subway', 'light_rail') and w[1].get('bridge') and not w[1].get('service')]
    roads = {}
    for w in ways:
        if w[1].get('highway') in ROADS and not w[1].get('bridge'):
            for a, b in zip(w[2], w[2][1:]):
                for i in range(math.floor(min(a[0], b[0]) / 200), math.floor(max(a[0], b[0]) / 200) + 1):
                    for j in range(math.floor(min(a[1], b[1]) / 200), math.floor(max(a[1], b[1]) / 200) + 1):
                        roads.setdefault((i, j), []).append((a, b, w[1].get('name')))
    found = []
    for number, _, points in rails:
        names, over = [], False
        for a, b in zip(points, points[1:]):
            for i in range(math.floor(min(a[0], b[0]) / 200), math.floor(max(a[0], b[0]) / 200) + 1):
                for j in range(math.floor(min(a[1], b[1]) / 200), math.floor(max(a[1], b[1]) / 200) + 1):
                    for c, d, name in roads.get((i, j), []):
                        if cut(a, b, c, d):
                            over = True
                            if name and name not in names:
                                names.append(name)
        if over:
            found.append((number, points, names))
    data = json.load(open('native/assets/data/seoul.json'))
    for key in LINES:
        path, at = [], 0
        for leg in data[key]['forward']:
            for p in leg:
                if path:
                    at += math.hypot(p[0] - path[-1][0], p[1] - path[-1][1])
                path.append((p[0], p[1], at))

        def project(p):
            best = (15, None)
            for a, b in zip(path, path[1:]):
                if min(a[0], b[0]) - 15 > p[0] or max(a[0], b[0]) + 15 < p[0] or min(a[1], b[1]) - 15 > p[1] or max(a[1], b[1]) + 15 < p[1]:
                    continue
                x, z = b[0] - a[0], b[1] - a[1]
                t = max(0, min(1, ((p[0] - a[0]) * x + (p[1] - a[1]) * z) / (x * x + z * z or 1)))
                q = (a[0] + x * t, a[1] + z * t)
                r = math.hypot(p[0] - q[0], p[1] - q[1])
                if r < best[0]:
                    best = (r, (a[2] + t * (b[2] - a[2]), *q))
            return best[1]

        spans = []
        for number, points, names in found:
            p, q = project(points[0]), project(points[-1])
            if p and q and abs(p[0] - q[0]) > 3:
                spans.append([min(p, q), max(p, q), [number], names[:]])
        spans.sort()
        joined = []
        for s in spans:
            if joined and s[0][0] < joined[-1][1][0] + 6:
                last = joined[-1]
                last[1] = max(last[1], s[1])
                last[2] += s[2]
                last[3] += [n for n in s[3] if n not in last[3]]
            else:
                joined.append(s)
        print(f'        "{key}" => &[')
        for a, b, numbers, names in joined:
            note = ' '.join([str(numbers[0]), *names[:2]])
            print(f'            [{a[1]:.0f}., {a[2]:.0f}., {b[1]:.0f}., {b[2]:.0f}.], // {note}')
        print('        ],')


main()
