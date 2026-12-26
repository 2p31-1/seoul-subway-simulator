#!/usr/bin/env python3
"""경의중앙·경춘선의 대피선이 본선에서 갈라져 승강장까지 벌어지는 모양을 적는다.

사용법: gyeongui-loops.py 선로.json > native/metal/src/port/data/gyeongui-loops.txt
선로.json은 Overpass의 `way["railway"="rail"]; out geom;`(© OpenStreetMap contributors,
ODbL), 본선은 seoul.json의 하행과 상행이다. 10 m마다 재고 표준편차 12 m로 고른다.
값은 승강장 자리를 1, 본선을 0으로 본 비율이다. 승강장 앞의 거리는 `=` 줄에 따로 적는다.
승강장 모형이 두 섬을 같은 폭으로 지어 하행과 상행의 평균 하나를 쓴다.
"""
import importlib.util
import json
import math
import statistics
import sys
from pathlib import Path

spec = importlib.util.spec_from_file_location('spread', Path(__file__).with_name('gyeongui-spread.py'))
base = importlib.util.module_from_spec(spec)
spec.loader.exec_module(base)

STEP, FAR = 10, 700
# 승강장 앞에서 왼쪽의 대피선까지. 이 범위에 선로가 없으면 앱의 식을 그대로 쓴다.
LOOP = -1, 8, 14
# 앱에 바깥 대피선이 없거나, 자리를 따로 정한 역에는 거리를 적지 않는다.
WITHOUT = {'K110', 'K117', 'K120', 'K138', 'K311', 'K314', 'K316', 'K318', 'P140'}
# 바깥 선로에 승강장이 있는 역의 통과선은 gyeongui-through.py가 적는다.
THROUGH = {'K123', 'K125', 'K135', 'K137'}


def profile(path, centre, tracks, road, half=90, retry=True):
    """역 가운데에서 잰 거리마다 `road`의 선로까지의 거리. 이어지는 선로를 따라간다."""
    side, narrow, wide = road

    def beside(u, last, inner=False):
        found = []
        if not 0 <= centre + u <= path[-1][2]:
            return None
        x, z, dx, dz = base.at(path, centre + u)
        for a, b in tracks:
            ta, tb = ((p - x) * dx + (q - z) * dz for p, q in (a, b))
            if ta * tb > 0 or ta == tb or abs(tb - ta) < 0.8 * math.dist(a, b):
                continue
            t = ta / (ta - tb)
            p, q = a[0] + (b[0] - a[0]) * t - x, a[1] + (b[1] - a[1]) * t - z
            found.append(side * (q * dx - p * dz))
        if last is None:
            found = [v for v in found if narrow <= v <= wide]
            return min(found, default=None)
        # 10 m에 2.6 m보다 빨리 옮겨 가는 선로는 다른 선로다.
        found = [v for v in found if -2.6 <= v - last <= 1.2]
        if inner:
            found = [v for v in found if abs(v - last) < 0.9]
            return min(found, default=None)
        return min(found, key=lambda v: abs(v - last), default=None)

    # 섬식의 안쪽 두 선로 사이가 비어 있는 역은 지도에 구내의 반만 있다. 앞뒤를 따로 잰다.
    out = {}
    # 대피선에서 측선이 또 갈라지면(평내호평) 가까운 것만 따라가다 본선에 닿지 못한다.
    # 그때는 본선 쪽을 골라 다시 잰다.
    for way, inner in ((1, False), (1, True), (-1, False), (-1, True)):
        if inner and (not retry or any(u * way > half for u in out)):
            continue
        middle = beside(0, None) or beside(way * 80, None)
        if middle is None:
            continue
        out[0] = last = middle
        for u in range(STEP, FAR + 1, STEP):
            here = beside(way * u, last, inner)
            if here is None and u > 80 and last < 1.2:
                # 두 측점 사이에서 본선에 닿았다.
                here = 0
            last = middle if here is None and u <= 80 else here
            if last is None:
                break
            out[way * u] = last
            if last < 0.35:
                break
        # 본선에 닿지 않았으면 이쪽 모양은 모른다.
        if last is None or last >= 0.35:
            for u in [u for u in out if u * way > half]:
                del out[u]
    return out or None


def shape(p, half=90):
    """승강장을 1로 놓고 고른 모양. 본선에 닿은 뒤는 0이다."""
    flat = [v for u, v in p.items() if abs(u) <= half]
    level = sum(flat) / len(flat)
    out = {}
    for way in (1, -1):
        ends = [abs(u) for u in p if u * way > half]
        if not ends:
            continue
        toe, last = max(ends), 1
        for u in range(half, toe + 1, STEP):
            total = weight = 0
            for h in range(-30, 31, 10):
                v = p.get(way * (u + h), 0 if u + h > toe else level)
                w = math.exp(-h * h / 288)
                total, weight = total + w * v, weight + w
            last = min(last, max(0, total / weight / level))
            out[way * u] = 0 if u == toe else last
    return out


if __name__ == '__main__':
    ways = json.load(open(sys.argv[1]))['elements']
    nodes = {n['id']: n for n in ways if n['type'] == 'node'}

    def flat(p):
        return (p['lon'] - 126.978) * 88400, (37.566 - p['lat']) * 110990

    print('''# 대피선이 본선에서 갈라지는 모양. 승강장 앞이 1, 본선이 0이다.
# scripts/seoul/gyeongui-loops.py가 만든다. © OpenStreetMap contributors, ODbL.
# @ 계통 역 up|down(어느 선로의 대피선) before|after(하행 방향으로 본 역의 앞뒤)
# 역 가운데에서 잰 거리(m)와 비율.
# = 계통 역 승강장 앞에서 본선과 대피선 사이의 거리(m, 하행과 상행의 평균)''')
    lines = []
    for w in ways:
        if w['type'] != 'way':
            continue
        line = [flat(p) for p in w.get('geometry') or [nodes[n] for n in w['nodes'] if n in nodes]]
        lines += zip(line, line[1:])
    for key in ('Kc', 'KcS', 'Kf', 'Ki'):
        path, stops = base.trace(base.DATA[key]['forward'])
        back = base.trace(base.DATA[key]['back'])[0]
        for i, (code, name, *_) in enumerate(base.DATA[key]['stops']):
            d = base.station(key, name)
            if code in THROUGH or key == 'Ki' and name not in ('능곡', '원종') or key == 'KcS' and d < base.station(key, '강매'):
                continue
            halves = [abs(base.station(key, base.DATA[key]['stops'][j][1]) - d) / 2 if 0 <= j < len(base.DATA[key]['stops']) else 0 for j in (i - 1, i + 1)]
            x, z, *_ = base.at(path, d)
            if key == 'Ki' and name == '능곡':
                # 능곡의 승강장은 경의중앙선의 역 가운데에 맞춘다(map/east.rs의 SHARED).
                x, z, *_ = base.at(base.trace(base.DATA['Kc']['forward'])[0], base.station('Kc', name))
                d = base.foot(path, x, z)
            near = [s for s in lines if min(math.dist(s[0], (x, z)), math.dist(s[1], (x, z))) < 1100]
            other = base.foot(back, x, z)
            again = code not in WITHOUT
            both = [('down', profile(path, d, near, LOOP, retry=again)), ('up', profile(back, other, near, LOOP, retry=again))]
            levels = [statistics.median(v for u, v in p.items() if abs(u) <= 90) for _, p in both if p]
            if levels and key != 'KcS' and code not in WITHOUT:
                print('=', key, code, f'{sum(levels) / len(levels):.1f}')
            for road, p in both:
                if p is None:
                    continue
                s = shape(p)
                for way, side in ((-1, 'before'), (1, 'after')):
                    # 상행의 앞은 하행의 뒤다.
                    turn = way if road == 'down' else -way
                    rows = sorted((abs(u), v) for u, v in s.items() if u * turn > 0)
                    # 이웃 역 쪽이 더 가까운 곳까지 이어지면 그 역의 선로와 섞인 것이다.
                    half = halves[way > 0]
                    if rows and half <= rows[-1][0] < 1.1 * half:
                        # 두 역의 한가운데를 조금 넘는 분기기는 그 앞에서 닫는다(수색).
                        rows = [r for r in rows if r[0] < half]
                        rows[-1] = rows[-1][0], 0
                    if rows and rows[-1][0] < half:
                        print('@', key, code, road, side)
                        print(*(f'{u}:{v:.3f}' for u, v in rows))
