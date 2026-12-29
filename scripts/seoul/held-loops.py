#!/usr/bin/env python3
"""1호선 완행이 급행을 먼저 보낼 때만 들어가는 바깥 대피선이 완행의 본선에서 벌어지는 모양을 지도에서 잰다.

Usage: held-loops.py rail-ways.json native/metal/src/port/data/centrelines.txt native/metal/src/port/data/l1-held.txt

rail-ways.json은 centrelines.py가 쓰는 것과 같다. 하행 본선의 중심선을 따라 10 m마다 수직으로 자르고, 하행 쪽은 하행
본선에서, 상행 쪽은 상행 본선에서 잰다. 거리의 0점은 `ZERO`의 자리이고 seoul/map/l1.rs의 `HELD`와 같아야 한다.
"""
import bisect
import json
import math
import sys

STEP = 10
# 이보다 가까우면 본선에 닿은 것으로 본다(m). 지도의 꺾인 점은 이 너비(칸)로 다듬는다.
TOE, WIDTH = .25, 1.2
ZERO = {'P157': (4886.30, 39874.89), 'P160': (7847.10, 46754.03), 'P165': (9531.14, 63876.44), 'P166': (13171.22, 72118.25)}
# 역마다 하행 쪽과 상행 쪽의 길: (way 번호, 0점에서 잰 구간의 처음, 끝). 하행으로 가는 차례다.
# 평택의 하행은 평택선의 옆 선로를 지나 712 m의 건넘선으로, 병점의 상행은 230 m의 건넘선에서 드나든다고 본다(추정).
ALL = (-1000, 1000)
WAYS = {
    'P157': ([], [(476267022, -520, -90), (1175003233, -96, 173), (625376937, 171, 231), (625376940, 230, 330)]),
    'P160': ([(624401454, *ALL)], [(477093650, *ALL)]),
    'P165': ([(624370817, *ALL), (624370851, 626, 712), (624370837, 712, 780)],
             [(624370809, *ALL), (624370810, -470, -393), (624370806, *ALL)]),
    'P166': ([], [(603052097, *ALL)]),
}


def centre(text, name):
    knots, inside = [], False
    for line in text.splitlines():
        if line.startswith('@'):
            inside = line == f'@ gyeongbu {name}'
        elif inside and not line.startswith('#'):
            knots.append([float(v) for v in line.split()])
    return knots


def spot(knots, s):
    """자리와 달리는 쪽. 두 줄 사이는 자리, 방위, 곡률을 잇는 5차식이다."""
    i = min(max(bisect.bisect_right([k[0] for k in knots], s), 1), len(knots) - 1)
    a, b = knots[i - 1], knots[i]
    run = b[0] - a[0]
    t = (s - a[0]) / run
    at, way = [], []
    for j in (0, 1):
        def end(k):
            sin, cos = math.sin(k[3]), math.cos(k[3])
            turn = k[4] * run * run
            return k[1 + j], (sin if j else cos) * run, (cos if j else -sin) * turn
        (p, v, f), (q, w, g) = end(a), end(b)
        c = (p, v, f / 2, 10 * (q - p) - 6 * v - 4 * w - 1.5 * f + .5 * g, -15 * (q - p) + 8 * v + 7 * w + 1.5 * f - g,
             6 * (q - p) - 3 * (v + w) - .5 * (f - g))
        at.append(sum(k * t ** n for n, k in enumerate(c)))
        way.append(sum(n * k * t ** (n - 1) for n, k in enumerate(c) if n))
    long = math.hypot(*way)
    return at, [w / long for w in way]


def nearest(knots, p):
    s = min(knots, key=lambda k: math.dist(k[1:3], p))[0]
    for _ in range(20):
        at, way = spot(knots, s)
        s = min(max(s + (p[0] - at[0]) * way[0] + (p[1] - at[1]) * way[1], 0), knots[-1][0])
    return s


def across(at, way, p):
    return (p[1] - at[1]) * way[0] - (p[0] - at[0]) * way[1]


def cut(at, way, line):
    """수직선이 꺾은선과 만나는 옆 거리들."""
    along = [(p[0] - at[0]) * way[0] + (p[1] - at[1]) * way[1] for p in line]
    for p, q, u, v in zip(line, line[1:], along, along[1:]):
        if u <= 0 < v or v <= 0 < u:
            f = u / (u - v)
            yield across(at, way, [a + (b - a) * f for a, b in zip(p, q)])


def other(knots, at, way):
    """수직선이 반대쪽 본선과 만나는 옆 거리."""
    s = nearest(knots, at)
    for _ in range(12):
        p, to = spot(knots, s)
        s -= ((p[0] - at[0]) * way[0] + (p[1] - at[1]) * way[1]) / (to[0] * way[0] + to[1] * way[1])
    return across(at, way, spot(knots, s)[0])


def smooth(row):
    reach = int(WIDTH * 3)
    weights = [math.exp(-(h / WIDTH) ** 2 / 2) for h in range(-reach, reach + 1)]
    last = len(row) - 1
    return [sum(row[min(last, max(0, i + h))] * w for h, w in zip(range(-reach, reach + 1), weights)) / sum(weights) for i in range(len(row))]


rails, lines, target = sys.argv[1:]
ways = {w: points for w, _, points in json.load(open(rails))}
text = open(lines).read()
down, up = centre(text, 'main2-down'), centre(text, 'main2-up')
out = ['# 자료 © OpenStreetMap contributors, ODbL. scripts/seoul/held-loops.py가 만든다.']
for code, sides in WAYS.items():
    zero = nearest(down, ZERO[code])
    ts = list(range(ALL[0], ALL[1] + 1, STEP))
    rows = []
    for k, parts in enumerate(sides):
        line = []
        for way, a, z in parts:
            placed = sorted((nearest(down, p) - zero, p) for p in ways[way])
            line += [p for t, p in placed if a <= t <= z and (not line or math.dist(p, line[-1]) > .05)]
        row, last = [], 0
        for t in ts:
            at, way = spot(down, zero + t)
            base = other(up, at, way) if k else 0
            found = [(x - base) * (1 if k else -1) for x in cut(at, way, line)]
            last = min(found, key=lambda x: abs(x - last), default=0)
            row.append(last if last > TOE else 0)
        rows.append([x if x > .03 else 0 for x in smooth(row)])
    used = [i for i in range(len(ts)) if max(r[i] for r in rows) > 0]
    out.append(f'@ {code}')
    out += [f'{ts[i]} {rows[0][i]:.2f} {rows[1][i]:.2f}' for i in range(used[0] - 1, used[-1] + 2)]
    for k, r in enumerate(rows):
        on = [i for i in used if r[i] > 0]
        if on:
            bend = max(abs(r[i - 1] - 2 * r[i] + r[i + 1]) for i in range(1, len(r) - 1)) / STEP ** 2
            print(code, '상행' if k else '하행', '분기', ts[on[0]], ts[on[-1]], '가운데', round(r[ts.index(0)], 2), '본선에 견준 반지름', round(1 / bend))
open(target, 'w').write('\n'.join(out) + '\n')
