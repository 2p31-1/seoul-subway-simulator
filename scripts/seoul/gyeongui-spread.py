#!/usr/bin/env python3
"""경의중앙·경춘·서해선의 나란한 선로가 하행 선로에서 얼마나 떨어져 있는지 적는다.

사용법: gyeongui-spread.py > native/metal/src/port/data/gyeongui-spread.txt
seoul.json의 점열(OSM, © OpenStreetMap contributors, ODbL)만 읽는다. 50 m마다 재고
표준편차 22 m로 고른다. 분기기처럼 간격이 빨리 바뀌어 그 값이 OSM에서 벗어나는
곳은 25 m마다 재고 15 m로 고른다. 서해선과 서울역 계통이 갈라지는 분기기는 호와 직선으로 적는다. 승강장이 있는 대곡과 행신~강매에서는 안쪽 두 선로를 바깥
두 선로의 가운데에 놓는다(OSM에서 최대 0.7 m 옮겨짐).
"""
import bisect
import json
import math
from pathlib import Path

DATA = json.loads((Path(__file__).parents[2] / 'native/assets/data/seoul.json').read_text())
STEP = 50
WIDE, NARROW = 22, 15
# 망우선은 단선이라 광운대~상봉 앞 분기기까지는 두 방향이 한 선이고 표에 없다.


def trace(legs):
    path, stops, d = [], [0.0], 0.0
    for leg in legs:
        for x, z in leg:
            if path:
                gap = math.dist((x, z), path[-1][:2])
                if gap < 0.01:
                    continue
                d += gap
            path.append((x, z, d))
        stops.append(d)
    return path, stops


def at(path, d):
    i = min(max(bisect.bisect_left(path, d, key=lambda q: q[2]), 1), len(path) - 1)
    a, b = path[i - 1], path[i]
    n = b[2] - a[2]
    t = (d - a[2]) / n
    return a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, (b[0] - a[0]) / n, (b[1] - a[1]) / n


class Road:
    """가까운 구간을 빨리 찾는 선로."""

    def __init__(self, path):
        self.path = path
        self.cells = {}
        for i, (a, b) in enumerate(zip(path, path[1:])):
            n = int(math.dist(a[:2], b[:2]) // 50) + 1
            for k in range(n + 1):
                p = [a[j] + (b[j] - a[j]) * k / n for j in (0, 1)]
                self.cells.setdefault((int(p[0] // 100), int(p[1] // 100)), set()).add(i)

    def beside(self, x, z, dx, dz, far=60):
        """진행 방향의 오른쪽으로 잰 거리. 나란한 구간이 없으면 None."""
        u, v = int(x // 100), int(z // 100)
        near = set().union(*(self.cells.get((u + i, v + j), ()) for i in (-1, 0, 1) for j in (-1, 0, 1)))
        best = None
        for i in near:
            a, b = self.path[i], self.path[i + 1]
            ex, ez = b[0] - a[0], b[1] - a[1]
            n = ex * ex + ez * ez
            if abs(ex * dx + ez * dz) < 0.9 * math.sqrt(n):
                continue
            t = min(1, max(0, ((x - a[0]) * ex + (z - a[1]) * ez) / n))
            p, q = a[0] + ex * t - x, a[1] + ez * t - z
            r = math.hypot(p, q)
            if r < far and (best is None or r < abs(best)):
                best = math.copysign(r, q * dx - p * dz)
        return best


def smooth(path, road, d, width):
    total = weight = 0
    for h in range(-60, 61, 5):
        if (x := sample(path, road, d + h)) is not None:
            w = math.exp(-h * h / 2 / width**2)
            total += w * x
            weight += w
    return total / weight if weight else None


def sample(path, road, d, seen={}):
    key = id(path), id(road), d
    if key not in seen:
        seen[key] = road.beside(*at(path, d)) if 0 <= d <= path[-1][2] else None
    return seen[key]


def sharp(path, road, d):
    """넓게 고른 값이 이 둘레에서 OSM의 모양을 얼마나 뭉개는지. 0이면 넓게 고른다."""
    most = 0
    for h in range(-STEP, STEP + 1, STEP // 2):
        a, b = (smooth(path, road, (d + h) // 25 * 25, w) for w in (WIDE, NARROW))
        if a is not None:
            most = max(most, abs(a - b))
    return ease(most, 0.2, 0.5)


def spread(path, road, d, w):
    a, b = (smooth(path, road, d, v) for v in (WIDE, NARROW))
    return None if a is None else a + (b - a) * w


def ease(t, a, b):
    t = min(1, max(0, (t - a) / (b - a)))
    return t * t * (3 - 2 * t)


def middle(gap, a, b, w):
    """안쪽 쌍을 `w`만큼 가운데로."""
    inner = (gap - (b - a)) / 2
    return a + (inner - a) * w, b + (gap - inner - b) * w


# 두 선로가 갈라지는 분기기. 표의 열, 대곡 가운데에서 잰 갈라지는 점, OSM에서 잰 각,
# 곡선의 반지름(각에 맞는 분기기의 값, 추정). 50 m마다 고른 값으로는 40 m짜리 분기기가 두 배로 늘어진다.
FORKS = {
    'ki': ((-261.6, 0.0735, 350), (-272.0, 0.078, 350)),
    'kcs': ((2139.0, 0.0565, 700), (2172.7, 0.074, 700)),
}
FINE = 10


def fork(key, side, t, x):
    """텅레일에서 접하는 호로 갈라진 뒤 곧게 나가고, 다 갈라지면 고른 값 `x`로 옮겨 간다."""
    zero, slope, radius = FORKS[key][side]
    v = t - zero + slope * radius / 2
    if v <= 0:
        return 0
    arc = v * v / 2 / radius if v < slope * radius else slope * (t - zero)
    return arc + (x - arc) * ease(t - zero, 40, 75)


def places(length, centre):
    """잴 거리. 분기기 앞뒤에서는 촘촘하다."""
    spans = [(int(centre + a - 50), int(centre + b + 80)) for a, b in ((-272, -262), (2139, 2173))]
    plain = (d for d in range(0, length + 1, STEP // 2) if not any(a - FINE < d < b + FINE for a, b in spans))
    fine = (d for a, b in spans if a > 0 for d in range(a, b + 1, FINE))
    return sorted([(d, False) for d in plain] + [(d, True) for d in fine])


def foot(path, x, z):
    """`x`, `z`에서 가장 가까운 자리의 거리. 점이 성겨서 점 사이에서 찾는다."""
    best = None
    for a, b in zip(path, path[1:]):
        dx, dz = b[0] - a[0], b[1] - a[1]
        run = dx * dx + dz * dz
        t = max(0, min(1, ((x - a[0]) * dx + (z - a[1]) * dz) / run)) if run else 0
        off = math.dist((a[0] + dx * t, a[1] + dz * t), (x, z))
        if best is None or off < best[0]:
            best = off, a[2] + (b[2] - a[2]) * t
    return best[1]


def station(key, name):
    """상행과 하행 정차점의 가운데를 하행 선로에서 잰 거리."""
    names = [s[1] for s in DATA[key]['stops']]
    i = names.index(name)
    path, stops = trace(DATA[key]['forward'])
    back, other = trace(DATA[key]['back'])
    a, b = at(path, stops[i]), at(back, other[len(names) - 1 - i])
    x, z = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
    return foot(path, x, z)


def main():
    print('''# 하행 선로의 점과, 거기서 오른쪽으로 잰 다른 선로의 거리(m).
# scripts/seoul/gyeongui-spread.py가 만든다. © OpenStreetMap contributors, ODbL.
# @ 계통, 첫 점 앞의 역. x z 상행. 대곡~한국항공대는 서해선과 서울역 계통의 안쪽 선로가 더 있다.
# 둘씩이고, 하행은 하행 선로에서, 상행은 상행 선로에서 안쪽으로 잰 거리다.''')
    seohae, seoul = ([Road(trace(DATA[key][side])[0]) for side in ('forward', 'back')] for key in ('Ki', 'KcS'))
    for key in ('Kc', 'KcS', 'Kf', 'KfG', 'Ki'):
        path, stops = trace(DATA[key]['forward'])
        back = Road(trace(DATA[key]['back'])[0])
        centre = station(key, '대곡') if key == 'Kc' else -1e9
        names = [s[0] for s in DATA[key]['stops']]
        last, ki, kcs = None, None, None
        for d, fine in places(int(path[-1][2]), centre):
            w = sharp(path, back, d // 25 * 25)
            if not fine and d % STEP and w == 0:
                continue
            gap = spread(path, back, d, w)
            if gap is None or gap < 2.5:
                last = None
                continue
            if last is None:
                i = max(0, bisect.bisect_right(stops, d) - 1)
                print('@', key, names[min(i, len(names) - 1)])
            x, z, *_ = at(path, d)
            row, t = [gap], d - centre
            if -650 < t < 6300:
                if t < -320:
                    ki = 0, 0
                elif t < 2480:
                    a, b = (spread(path, r, d, w) for r in seohae)
                    a, e = middle(gap, max(0, a), b, 1 - ease(t, 850, 1000))
                    e = gap - e
                    if t < 0:
                        a, e = fork('ki', 0, t, a), fork('ki', 1, t, e)
                    ki = a, e
                if t < 2110:
                    kcs = 0, 0
                elif t < 4680:
                    a, b = (spread(path, r, d, w) for r in seoul)
                    a, e = middle(gap, max(0, a), b, ease(t, 2750, 2950) - ease(t, 4330, 4530))
                    e = gap - e
                    if t < 2300:
                        a, e = fork('kcs', 0, t, a), fork('kcs', 1, t, e)
                    kcs = a, e
                # 갈라지기 전에는 경의중앙선의 선로, 멀어진 뒤에는 마지막 간격이다.
                for a, e in (ki, kcs):
                    row += [a, max(0, e)]
            print(f'{x:.1f} {z:.1f}', *(f'{v:.2f}' for v in row))
            last = d


if __name__ == '__main__':
    main()
