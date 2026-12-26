#!/usr/bin/env python3
"""곧은 통과선에서 승강장 선로가 갈라지는 역(경의중앙선의 망우, 구리, 양정, 양평, 용문)의 선로를 적는다.

사용법: gyeongui-through.py 선로.json > native/metal/src/port/data/gyeongui-through.txt
선로.json은 gyeongui-loops.py와 같다(© OpenStreetMap contributors, ODbL). 통과선을 5 m마다
따라가 표준편차 20 m로 고르고, 승강장 선로는 거기서 식만큼 떨어뜨린다. 갈라지는 쪽은 지도에
가장 맞는 분기기(텅레일의 자리와 번수)의 호와 직선이고, 그 안쪽은 지도의 모양을 고른 값이다.
승강장 앞 105 m까지는 앱의 승강장 모형이 쓰는 거리로 나란하다.
"""
import importlib.util
import json
import math
import sys
from pathlib import Path

spec = importlib.util.spec_from_file_location('spread', Path(__file__).with_name('gyeongui-spread.py'))
base = importlib.util.module_from_spec(spec)
spec.loader.exec_module(base)

STEP, HALL, EASE = 5, 105, 60
# 분기기 번수마다의 반지름(m). 공용 값.
RADII = {8: 145, 10: 245, 12: 350, 15: 565, 18: 850}
# 역, 코드, 승강장 앞에서 하행과 상행의 통과선까지의 거리, 가운데에서 하행과 상행 통과선을 찾는 범위.
# 망우의 하행은 본선에 바로 선다. 상행의 승강장 선로(OSM 404546090)는 본선(404546092)에서 3 m로 그려져 있어 4.15 m로 벌린다.
PLACES = (
    ('Kc', '망우', 'K121', (0, 4.15), None, (2, 5.5)),
    ('Kc', '구리', 'K123', (4.15, 4.15), (3, 6), (3, 6)),
    ('Kc', '양정', 'K125', (3.52, 3.52), (2.5, 6), (3, 6)),
    ('Kc', '양평', 'K135', (10.5, 9.2), (8, 14), (6, 14)),
    ('Kc', '용문', 'K137', (10.0, 21.2), (8, 14), (17, 24)),
)
NARROWEST = 4
PASSES = 2
# 용문 상행의 승강장 선로는 지평 쪽이 가운데로부터 80 m에서 벌써 휘어, 승강장 끝에서 꺾이지 않게 이만큼
# 바깥에서 휘게 한다.
LATER = {('용문', '상행', 1): 70}


def ease(t, a, b):
    return base.ease(t, a, b)


def crossing(lines, x, z, dx, dz):
    """진행 방향의 오른쪽에 있는 나란한 선로들까지의 거리."""
    out = []
    for a, b in lines:
        ta, tb = ((p - x) * dx + (q - z) * dz for p, q in (a, b))
        if ta * tb > 0 or ta == tb or abs(tb - ta) < 0.85 * math.dist(a, b):
            continue
        t = ta / (ta - tb)
        p, q = a[0] + (b[0] - a[0]) * t - x, a[1] + (b[1] - a[1]) * t - z
        out.append(q * dx - p * dz)
    return out


def follow(path, centre, lines, narrow, wide, far=700):
    """역에서 잰 거리마다 통과선까지. 만난 뒤에는 0이다."""
    first = min(v for v in crossing(lines, *base.at(path, centre)) if narrow <= v <= wide)
    out = {0: first}
    for way in (1, -1):
        last, step, met = first, 0, False
        for u in range(STEP, far + 1, STEP):
            if not met:
                here = [v for v in crossing(lines, *base.at(path, centre + way * u)) if v > -0.3]
                near = min(here, key=lambda v: abs(v - last - step), default=None)
                if near is None or abs(near - last) > 1:
                    sys.exit(f'통과선을 놓쳤다: {way * u} m')
                step = max(-0.6, min(0.6, near - last))
                last = near
                met = near < 0.15 and u > 60
            out[way * u] = 0 if met else last
    return out


def gauss(values, width):
    """양 끝을 점대칭으로 이어 고른다. 굽은 곳이 안으로 줄지 않게 한 번 되돌린다."""
    n, r = len(values), int(3 * width / STEP)
    weights = [math.exp(-((h * STEP) ** 2) / 2 / width**2) for h in range(-r, r + 1)]

    def once(v):
        def pick(j):
            return v[j] if 0 <= j < n else 2 * v[0] - v[-j] if j < 0 else 2 * v[n - 1] - v[2 * n - 2 - j]

        return [sum(w * pick(i + h) for w, h in zip(weights, range(-r, r + 1))) / sum(weights) for i in range(n)]

    a = once(values)
    b = once(a)
    return [2 * p - q for p, q in zip(a, b)]


def lead(v, number):
    """텅레일에서 `v`만큼 들어온 곳까지 벌어진 거리: 본선에 접하는 호와 직선."""
    radius = RADII[number]
    if v <= 0:
        return 0
    return v * v / 2 / radius if v < radius / number else (v - radius / number / 2) / number


def turnout(profile, way):
    """한쪽의 텅레일 자리와 번수, 지도와의 차이."""
    half = 0.5 * profile[way * HALL]
    points = [(u, profile[way * u]) for u in range(HALL, 700, STEP)]
    end = next(u for u, v in points if v == 0)
    points = [(u, v) for u, v in points if v < half and u < end + 60]
    best = None
    for number in RADII:
        for toe in range(end - 40, end + 60, 2):
            error = math.sqrt(sum((lead(toe - u, number) - v) ** 2 for u, v in points) / len(points))
            if best is None or error < best[0]:
                best = error, number, toe, half
    return best


def opening(profile, full, name, road):
    """역에서 잰 거리마다 승강장 선로가 통과선에서 떨어진 거리와, 앞뒤의 텅레일."""
    places = sorted(profile)
    for way in (-1, 1):
        later = LATER.get((name, road, way), 0)
        moved = {way * u: profile[way * max(0, u - later)] for u in range(0, 701, STEP)}
        profile = {**profile, **moved}
    plain = dict(zip(places, gauss([profile[u] for u in places], 12)))
    out, toes = {}, {}
    for way in (-1, 1):
        error, number, toe, half = turnout(profile, way)
        toes[way] = toe
        print(f'{name} {road} {"뒤" if way > 0 else "앞"}: {number}번, 텅레일 {toe} m, 지도와 {error:.2f} m', file=sys.stderr)
        for u in range(0, 701, STEP):
            formed = lead(toe - u, number)
            within = full + (plain[way * u] - full) * ease(u, HALL, HALL + EASE)
            out[way * u] = 0 if u >= toe else formed + (within - formed) * ease(formed, half * 0.7, half * 1.3)
    # 곧은 데서 승강장 쪽으로 되굽는 곳은 식이 둘이라 꺾인다. 텅레일과 승강장은 두고 거기만 고른다.
    keys = sorted(out)
    for _ in range(PASSES):
        soft = dict(zip(keys, gauss([out[u] for u in keys], 18)))
        for u in keys:
            formed = lead(toes[1 if u > 0 else -1] - abs(u), 12)
            w = ease(formed, half * 0.45, half * 0.95) * ease(abs(u), HALL, HALL + 25)
            out[u] += (soft[u] - out[u]) * w
    return out, toes


def shift(path, centre, offsets, sign=1):
    out = []
    for u in sorted(offsets):
        x, z, dx, dz = base.at(path, centre + u)
        out.append((x - dz * offsets[u] * sign, z + dx * offsets[u] * sign))
    return out


def along(line):
    d, out = 0, []
    for i, p in enumerate(line):
        d += math.dist(p, line[i - 1]) if i else 0
        out.append((*p, d))
    return out


def level(line):
    return list(zip(*(gauss([p[k] for p in line], 20) for k in (0, 1))))


if __name__ == '__main__':
    lines = []
    for w in json.load(open(sys.argv[1]))['elements']:
        if w['type'] == 'way':
            line = [((p['lon'] - 126.978) * 88400, (37.566 - p['lat']) * 110990) for p in w['geometry']]
            lines += zip(line, line[1:])
    print('''# 곧은 통과선에서 승강장 선로가 갈라지는 역. scripts/seoul/gyeongui-through.py가 만든다.
# © OpenStreetMap contributors, ODbL.
# @ 코드 역 이름. 거리는 역 가운데에서 하행 쪽으로 잰 m다.
# down, up: 승강장 선로의 점. near, far: 하행과 상행의 승강장 선로가 통과선에서 떨어진 거리.
# toes: 하행의 앞뒤와 상행의 앞뒤 텅레일. mains: 두 통과선 사이.''')
    for key, name, code, fulls, down, up in PLACES:
        forward, back = (base.trace(base.DATA[key][k])[0] for k in ('forward', 'back'))
        d = base.station(key, name)
        x, z, *_ = base.at(forward, d)
        near = [s for s in lines if min(math.dist(s[0], (x, z)), math.dist(s[1], (x, z))) < 1200]
        e = base.foot(back, x, z)
        far = 700
        ways = [('하행', forward, d, down), ('상행', back, e, up)]
        mains, loops, toes = [], [], []
        for (road, path, at, reach), full in zip(ways, fulls):
            # 승강장이 본선에 붙은 쪽은 갈라지지 않는다.
            profile = follow(path, at, near, *reach, far) if reach else dict.fromkeys(range(-far, far + 1, STEP), 0)
            main = level(shift(path, at, profile))
            # 하행이 달리는 차례로 둔다.
            if road == '상행':
                main.reverse()
                profile = {-u: v for u, v in profile.items()}
            loop, ends = opening(profile, full, name, road) if reach else (dict.fromkeys(profile, 0), None)
            mains.append(along(main))
            loops.append(loop)
            toes.append(ends)
        # 갈라지지 않는 쪽의 텅레일 자리에는 반대쪽의 것을 적는다.
        toes = [ends[way] for one, other in (toes, toes[::-1]) for ends in [one or other] for way in (-1, 1)]
        # 두 통과선 사이. 승강장을 따라서는 하나다.
        there = base.Road(mains[1])
        middle = mains[0][far // STEP][2]
        gaps = {u: max(NARROWEST, there.beside(*base.at(mains[0], middle + u))) for u in range(-far + STEP, far, STEP)}
        flat = [gaps[u] for u in range(-HALL, HALL + 1, STEP)]
        flat = sum(flat) / len(flat)
        gaps = {u: flat + (g - flat) * ease(abs(u), HALL, HALL + 2 * EASE) for u, g in gaps.items()}
        gaps = dict(zip(gaps, gauss(list(gaps.values()), 15)))
        end = max(toes) // 10 * 10 + 60
        keep = [u for u in range(-end, end + 1, STEP)]
        paths = []
        for i, sign in ((0, -1), (1, 1)):
            row = {u: loops[i][u] if i == 0 else gaps[u] + loops[1][u] for u in keep}
            paths.append(shift(mains[0], middle, row, sign))
        print('@', code, name)
        print('toes', *toes)
        for label, line in zip(('down', 'up'), paths):
            print(label, *(f'{x:.2f},{z:.2f}' for x, z in line))
        for label, loop in zip(('near', 'far'), loops):
            print(label, *(f'{u}:{loop[u]:.3f}' for u in keep))
        print('mains', *(f'{u}:{gaps[u]:.3f}' for u in keep[::2]))
        # 고른 통과선과 만든 승강장 선로가 지도에서 벗어난 거리.
        own = base.Road(forward)
        worst = max(abs(own.beside(*base.at(along(paths[0]), end + u)) or 0) for u in range(-end + 20, end - 20, 10))
        other = base.Road(back)
        rear = along(paths[1][::-1])
        apart = max(abs(other.beside(*base.at(rear, u)) or 0) for u in range(20, int(rear[-1][2]) - 20, 10))
        print(f'{name}: 승강장 선로와 지도 하행 {worst:.2f} m, 상행 {apart:.2f} m, 통과선 사이 {min(gaps[u] for u in keep):.2f}~{max(gaps[u] for u in keep):.2f} m', file=sys.stderr)
