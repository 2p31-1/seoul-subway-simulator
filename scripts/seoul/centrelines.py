#!/usr/bin/env python3
"""선로마다 자기 중심선을 지도의 way에서 뽑는다. 다른 선로에서 떨어진 거리는 쓰지 않는다.

나란한 두 선로를 지도가 LEAST보다 좁게 그린 곳은 둘이 반씩 비킨다. 그래서 한 노선에는 옆을 나란히 달리는 선로를 함께 적는다.

Usage: centrelines.py rail-ways.json centreline-ways.txt out.txt [노선/선로 ...]
       선로를 적으면 그 선로만 맞추고 out.txt의 나머지는 그대로 둔다. 옆 선로와의 간격은 함께 적은 것끼리만 본다.
       centrelines.py --extract korea.osm.pbf rail-ways.json

rail-ways.json은 [way 번호, 태그, [[x, z], ...]]의 목록이다(x 동쪽, z 남쪽, m. extract.py와 같은 좌표).
centreline-ways.txt에는 `@ 노선 선로` 다음에 그 선로가 지나는 way 번호를 순서대로 적는다. 이웃한 way는
한 점을 함께 가져야 하고, way의 가운데에서 갈아타도 된다. 끝의 way는 온 길이를 쓴다. 번호 뒤에 `!3`을 붙이면
그 way의 (0부터 세어) 3째 점을 쓰지 않는다. 앞뒤의 점에서 혼자 1 m 넘게 튄 점에만 붙인다.

지도의 점은 선로 위에 찍혀 있지만 몇십 cm씩 흔들리고, 성긴 곳에서는 곡선을 현으로 그린다. 그래서 점을 그대로
잇지 않고, 곧은 선, 원곡선, 완화곡선으로만 된 선 가운데 점에서 TOL 안을 지나는 가장 단순한 것을 찾는다.
굽은 양, 곡률의 변화, 곡률이 변하는 빠르기의 변화를 저마다 절댓값의 합으로 줄이면(L1) 대부분의 자리에서
0이 되어 그런 조각들이 남는다.

out.txt의 한 줄은 `거리 x z 방위 곡률`이다. 방위는 atan2(dz, dx) 라디안, 곡률은 1/m이고 +는 진행 방향의
오른쪽으로 돈다. 두 줄 사이는 자리, 방위, 곡률을 모두 잇는 5차식으로 읽고, 맞춘 선과 5 mm 안에서 같다.
"""
import json
import math
import os
import sys
from multiprocessing import Pool

H = 5.          # 맞추는 점의 간격
SIGMA = .12     # 지도의 점이 선로에서 벗어나는 크기
TOL = .27       # 점에서 이보다 멀어지지 않는다
TURN, BEND, EASE = 100., 3000., 7.5e4    # 굽은 양(rad), 곡률의 변화(1/m), 완화곡선의 꺾임(1/m²)의 값
ROUNDS = 45
LEAST = 4.      # 나란한 두 선로의 중심은 이보다 가까울 수 없다. 차의 폭이 3.1~3.2 m다
LEASTS = {'KjD': 2.7, 'Kb': 3.2}    # 차의 폭이 좁은 경전철. 추정이다
AGAIN, FEWER = 5, 16    # 간격을 벌리며 다시 맞추는 횟수와, 그때 푸는 횟수


SKIP = set()     # 혼자 튄 지도의 점: (way 번호, 몇째 점)


def extract(source, target):
    import osmium
    ways = [(w.id, dict(w.tags), [n.ref for n in w.nodes])
            for w in osmium.FileProcessor(source, osmium.osm.WAY).with_filter(osmium.filter.KeyFilter('railway'))
            if w.tags.get('railway') in ('rail', 'subway', 'light_rail', 'monorail')]
    need = {n for _, _, nodes in ways for n in nodes}
    at = {n.id: [round((n.lon - 126.978) * 88400, 2), round((37.566 - n.lat) * 110990, 2)]
          for n in osmium.FileProcessor(source, osmium.osm.NODE).with_filter(osmium.filter.IdFilter(need))}
    json.dump([[i, t, [at[n] for n in nodes if n in at]] for i, t, nodes in ways], open(target, 'w'), ensure_ascii=False)


def read_list(path):
    out, key = {}, None
    for line in open(path):
        line = line.split('#')[0].strip()
        if line.startswith('@'):
            key = tuple(line[1:].split())
            assert len(key) == 2 and key not in out, line
            out[key] = []
        elif line:
            for word in line.split():
                way, *skip = word.split('!')
                out[key].append(int(way))
                SKIP.update((int(way), int(i)) for i in skip)
    return out


def chain(ways, ids):
    """way들을 이어 한 줄의 점으로 만든다. 점마다 그 way의 번호를 함께 적는다."""
    lines = [[tuple(p) for k, p in enumerate(ways[i]) if (i, k) not in SKIP] for i in ids]
    joins = []
    for a, b, i, j in zip(lines, lines[1:], ids, ids[1:]):
        both = set(a) & set(b)
        assert both, f'{i}와 {j}가 만나지 않는다'
        joins.append(both)
    out = []
    for k, line in enumerate(lines):
        def reach(end):
            return line.index(end)
        starts = sorted(map(reach, joins[k - 1])) if k else None
        ends = sorted(map(reach, joins[k])) if k < len(joins) else None
        if starts is None:
            e = ends[0] if ends else len(line) - 1
            s = outer(line, e, beyond(lines[1], line[e])) if ends else 0
        elif ends is None:
            s = out_at(out, line, starts)
            e = outer(line, s, [out[-2] if math.dist(out[-1][:2], line[s]) < .01 else out[-1]])
        else:
            s = out_at(out, line, starts)
            e = min((i for i in ends if i != s), key=lambda i: abs(i - s))
        for i in range(s, e + (1 if e >= s else -1), 1 if e >= s else -1):
            if not out or math.dist(out[-1][:2], line[i]) > .5:
                out.append((*line[i], ids[k]))
    return out


def corrected(line, road, points, fixes):
    """지도의 선이 실제에서 벗어난 곳(track-fixes.json)을 바로잡은 점으로 바꾼다. 옆 선로는 본선과 함께 쓰는 점만 옮긴다."""
    points = [tuple(p[:2]) for p in points]
    for name, new in fixes.get(line, {}).items():
        new = [tuple(p) for p in new]
        ends = [min(range(len(points)), key=lambda i: math.dist(points[i], p)) for p in (new[0], new[-1])]
        if road == name:
            a, b = ends
            assert a < b and all(math.dist(points[i], p) < .2 for i, p in zip(ends, (new[0], new[-1]))), (line, road)
            points[a + 1:b] = new[1:-1]
        elif road.endswith('-' + name):
            def moved_onto(p):
                on = min((nearest(p, u, v) for u, v in zip(new, new[1:])), key=lambda q: math.dist(p, q))
                return on if .05 < math.dist(p, on) < 1.5 else p
            old = {tuple(p) for p in fixes['old'][line, name]}
            points = [moved_onto(p) if p in old else p for p in points]
    return points


def nearest(p, a, b):
    u, v = b[0] - a[0], b[1] - a[1]
    f = min(max(((p[0] - a[0]) * u + (p[1] - a[1]) * v) / (u * u + v * v), 0), 1)
    return a[0] + f * u, a[1] + f * v


def beyond(line, joint):
    """이음매에서 다음 way로 나아가는 이웃한 점."""
    i = line.index(joint)
    return [line[k] for k in (i - 1, i + 1) if 0 <= k < len(line)]


def outer(line, joint, others):
    """끝의 way에서 어느 쪽 끝까지 쓸 것인가. 다음 way와 곧게 이어지는 쪽이다. 옆 선로는 본선 way의 가운데에서 갈라진다."""
    if joint in (0, len(line) - 1):
        return len(line) - 1 - joint
    x, z = line[joint]

    def straight(end):
        near = line[joint + (1 if end else -1)]
        u, w = x - near[0], z - near[1]
        return max((u * (q[0] - x) + w * (q[1] - z)) / math.hypot(u, w) / math.dist(q[:2], (x, z)) for q in others)
    return max((0, len(line) - 1), key=straight)


def out_at(out, line, starts):
    return min(starts, key=lambda i: math.dist(line[i], out[-1][:2]))


def solve(n, points, bands, rhs):
    """띠 폭 4의 대칭 양정치 방정식. bands[i]는 대각에서 왼쪽으로 다섯 값이다."""
    L = bands
    D = [0.] * n
    x = [r[0] for r in rhs]
    z = [r[1] for r in rhs]
    for i in range(n):
        row = L[i]
        top = min(4, i)
        for m in range(top, 0, -1):
            s = row[m]
            other = L[i - m]
            for k in range(m + 1, top + 1):
                s -= row[k] * other[k - m]        # row[k]는 아직 D를 곱한 값
            row[m] = s
        d = row[0]
        for m in range(1, top + 1):
            v = row[m] / D[i - m]
            d -= v * row[m]
            row[m] = v
            x[i] -= v * x[i - m]
            z[i] -= v * z[i - m]
        D[i] = d
    for i in range(n):
        x[i] /= D[i]
        z[i] /= D[i]
    for i in range(n - 1, -1, -1):
        for m in range(1, min(4, n - 1 - i) + 1):
            v = L[i + m][m]
            x[i] -= v * x[i + m]
            z[i] -= v * z[i + m]
    return list(zip(x, z))


STENCILS = (((1., -2., 1.), TURN, H, 1e-6), ((-1., 3., -3., 1.), BEND, H ** 2, 3e-8), ((1., -4., 6., -4., 1.), EASE, H ** 3, 1e-9))


def samples(v):
    """점과, 그 사이를 20 m마다 나눈 자리. 안쪽은 양 끝의 꺾인 각이 허락하는 활꼴만큼 벗어나도 된다."""
    turn = [0.] * len(v)
    for i in range(1, len(v) - 1):
        a = math.atan2(v[i][1] - v[i - 1][1], v[i][0] - v[i - 1][0])
        b = math.atan2(v[i + 1][1] - v[i][1], v[i + 1][0] - v[i][0])
        turn[i] = (b - a + math.pi) % (2 * math.pi) - math.pi
    out = []
    for i, (a, b) in enumerate(zip(v, v[1:])):
        length = math.dist(a, b)
        # 굽은 곳에는 지도의 점이 촘촘하다. 긴 현은 곧은 선로다.
        bow = min(length, 150 ** 4 / length ** 3) * (abs(turn[i]) + abs(turn[i + 1])) / 16
        n = int(length // 20)
        out.append((a, SIGMA, True))
        for j in range(1, n):
            f = j / n
            out.append(((a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f), 2 * SIGMA + 5 * bow * f * (1 - f), False))
    return out + [(v[-1], SIGMA, True)]


def along(p, run, q, guess):
    """맞춘 점들 위에서 q에 가장 가까운 거리."""
    n = len(p)
    i = min(max(int(guess / H), 0), n - 2)
    for _ in range(12):
        a, b = p[i], p[i + 1]
        f = ((q[0] - a[0]) * (b[0] - a[0]) + (q[1] - a[1]) * (b[1] - a[1])) / ((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2)
        j = min(max(i + math.floor(f), 0), n - 2)
        if j == i:
            break
        i = j
    return run[i] + f * (run[i + 1] - run[i])


def fit(pts, p=None):
    """pts는 (자리, 벗어나는 크기, 지도의 점인지). p를 주면 거기서 이어서 푼다."""
    s = [0.]
    for (a, *_), (b, *_) in zip(pts, pts[1:]):
        s.append(s[-1] + math.dist(a, b))
    weight = [1 / (2 * sigma ** 2) for _, sigma, _ in pts]
    start = 0
    if p:
        start, run = ROUNDS - FEWER, [0.]
        for a, b in zip(p, p[1:]):
            run.append(run[-1] + math.dist(a, b))
        t, first, new = 0., pts[0][0], []
        for q, *_ in pts:
            t = along(p, run, q, t + math.dist(first, q))
            first = q
            new.append(t)
        s = [max(0., t - new[0]) for t in new]
    for turn in range(start, ROUNDS):
        n = math.ceil(s[-1] / H) + 1
        A = [[0.] * 5 for _ in range(n)]
        r = [[0., 0.] for _ in range(n)]
        for t, w, (q, *_) in zip(s, weight, pts):
            i = min(int(t / H), n - 2)
            f = t / H - i
            A[i][0] += w * (1 - f) ** 2
            A[i + 1][0] += w * f * f
            A[i + 1][1] += w * f * (1 - f)
            for k in (0, 1):
                r[i][k] += w * (1 - f) * q[k]
                r[i + 1][k] += w * f * q[k]
        for (c, price, unit, least) in STENCILS:
            m = len(c)
            cc = [(i, i - j, c[i] * c[j]) for i in range(m) for j in range(i + 1)]
            for k in range(n - m + 1):
                size = 1e-3
                if p and k + m <= len(p):
                    size = math.hypot(sum(c[i] * p[k + i][0] for i in range(m)), sum(c[i] * p[k + i][1] for i in range(m))) / unit
                # 처음 몇 번은 넓게 보아 잘못된 자리에 꺾임이 굳지 않게 한다.
                floor = least * 10 ** max(0., 3 - turn / 6)
                w = price / unit ** 2 / (2 * max(size, floor))
                for i, back, v2 in cc:
                    A[k + i][back] += w * v2
        p = solve(n, pts, A, r)
        # 곡선의 길이는 현보다 길다. 점의 거리를 맞춘 선에 다시 내린다.
        run = [0.]
        for a, b in zip(p, p[1:]):
            run.append(run[-1] + math.dist(a, b))
        new = [along(p, run, q, t) for t, (q, *_) in zip(s, pts)]
        far = [off(p, i, s[i], pts[i][0]) for i in range(len(pts))]
        if turn - start > 8 or p and start:
            for i, (_, _, vertex) in enumerate(pts):
                if vertex:
                    weight[i] = min(max(weight[i] * (max(far[i], .05) / TOL) ** 1.5, 1 / (2 * SIGMA ** 2)), 1e6)
        if turn < ROUNDS - 6:
            low = new[0]
            s = [max(0., t - low) for t in new]
    return p


def off(p, _, t, q):
    i = min(max(int(t / H), 0), len(p) - 2)
    best = 1e9
    for j in range(max(0, i - 1), min(len(p) - 1, i + 2)):
        a, b = p[j], p[j + 1]
        L2 = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2
        f = min(max(((q[0] - a[0]) * (b[0] - a[0]) + (q[1] - a[1]) * (b[1] - a[1])) / L2, 0), 1)
        best = min(best, math.hypot(a[0] + (b[0] - a[0]) * f - q[0], a[1] + (b[1] - a[1]) * f - q[1]))
    return best


def slopes(p):
    """점들을 고른 간격으로 지나는 3차 스플라인의 기울기. 두 끝에서는 굽음이 바뀌지 않는다."""
    n = len(p)
    out = []
    for k in (0, 1):
        q = [v[k] for v in p]
        low, mid, top = [1.] * n, [4.] * n, [1.] * n
        r = [0.] + [3 * (q[i + 1] - q[i - 1]) for i in range(1, n - 1)] + [0.]
        mid[0], top[0], r[0] = 1., 1., 2 * (q[1] - q[0])
        low[-1], mid[-1], r[-1] = 1., 1., 2 * (q[-1] - q[-2])
        for i in range(1, n):
            f = low[i] / mid[i - 1]
            mid[i] -= f * top[i - 1]
            r[i] -= f * r[i - 1]
        v = [0.] * n
        v[-1] = r[-1] / mid[-1]
        for i in range(n - 2, -1, -1):
            v[i] = (r[i] - top[i] * v[i + 1]) / mid[i]
        out.append(v)
    return list(zip(*out))


def poses(p):
    """점마다 거리, 자리, 방위, 곡률. 방위와 곡률을 한 스플라인에서 읽어 서로 맞는다."""
    out, s, v = [], 0., slopes(p)
    for i, (u, w) in enumerate(v):
        j = min(i, len(p) - 2)
        a, b = [6 * (p[j + 1][k] - p[j][k]) - (4 * v[j][k] + 2 * v[j + 1][k] if i == j else 0) for k in (0, 1)]
        if i != j:
            a, b = [2 * v[j][k] + 4 * v[i][k] - 6 * (p[i][k] - p[j][k]) for k in (0, 1)]
        long = math.hypot(u, w)
        k = (u * b - w * a) / long ** 3
        if i:
            s += math.dist(p[i - 1], p[i]) * (1 + (k * H) ** 2 / 24)
        out.append((s, *p[i], math.atan2(w, u), k))
    return out


def quintic(a, b, t):
    """두 줄 사이의 자리. Rust의 읽는 코드(seoul/map/centre.rs)와 같은 식이다."""
    L = b[0] - a[0]
    out = []
    for k in (0, 1):
        def side(q):
            c, s = math.cos(q[3]), math.sin(q[3])
            return (q[1], c * L, -s * q[4] * L * L) if k == 0 else (q[2], s * L, c * q[4] * L * L)
        (p0, v0, a0), (p1, v1, a1) = side(a), side(b)
        c3 = 10 * (p1 - p0) - 6 * v0 - 4 * v1 - 1.5 * a0 + .5 * a1
        c4 = -15 * (p1 - p0) + 8 * v0 + 7 * v1 + 1.5 * a0 - a1
        c5 = 6 * (p1 - p0) - 3 * (v0 + v1) - .5 * (a0 - a1)
        out.append(p0 + t * (v0 + t * (a0 / 2 + t * (c3 + t * (c4 + t * c5)))))
    return out


def thin(rows):
    """5차식으로 5 mm 안에서 되살릴 수 있는 줄만 남긴다."""
    def good(i, j):
        a, b = rows[i], rows[j]
        L = b[0] - a[0]
        for m in range(i + 1, j, max(1, (j - i) // 12)):
            q = rows[m]
            f = (q[0] - a[0]) / L
            if math.dist(quintic(a, b, f), q[1:3]) > .005 or abs(a[4] + (b[4] - a[4]) * f - q[4]) > 2e-5:
                return False
        return True
    keep, i = [0], 0
    while i < len(rows) - 1:
        j, step = i + 1, 1
        while j + step < len(rows) and (rows[j + step][0] - rows[i][0]) < 800 and good(i, j + step):
            j += step
            step *= 2
        while step:
            if j + step < len(rows) and (rows[j + step][0] - rows[i][0]) < 800 and good(i, j + step):
                j += step
            step //= 2
        keep.append(j)
        i = j
    return [rows[k] for k in keep]


def crossings(p, other, grid):
    """10 m마다 p의 수직선이 other와 만나는 옆 거리(오른쪽이 +). 나란하지 않으면 None."""
    out = []
    for i in range(1, len(p) - 1, 2):
        (ax, az), (x, z), (bx, bz) = p[i - 1:i + 2]
        L = math.hypot(bx - ax, bz - az)
        u, w = (bx - ax) / L, (bz - az) / L
        near = [k for a in (-1, 0, 1) for b in (-1, 0, 1) for k in grid.get((int(x // 50) + a, int(z // 50) + b), ())]
        best = None
        if near:
            k = min(near, key=lambda k: math.dist(other[k], (x, z)))
            for j in (k - 1, k):
                if 0 <= j < len(other) - 1:
                    (cx, cz), (dx, dz) = other[j], other[j + 1]
                    a, b = (cx - x) * u + (cz - z) * w, (dx - x) * u + (dz - z) * w
                    if a * b <= 0 and a != b and abs(b - a) > .9986 * math.dist(other[j], other[j + 1]):
                        f = a / (a - b)
                        best = (cz + (dz - cz) * f - z) * u - (cx + (dx - cx) * f - x) * w
        out.append((i, best))
    return out


def narrow(roads, least=LEAST):
    """너무 가까운 곳마다 두 선로가 나눠 비킬 거리. 엇갈려 넘는 곳과 한 선로로 모이는 곳은 뺀다."""
    grids = []
    for p in roads:
        grid = {}
        for k, (x, z) in enumerate(p):
            grid.setdefault((int(x // 50), int(z // 50)), []).append(k)
        grids.append(grid)
    push = [{} for _ in roads]
    for a, p in enumerate(roads):
        for b, other in enumerate(roads):
            if a == b:
                continue
            row, run = crossings(p, other, grids[b]), []
            for n, (i, x) in enumerate(row + [(0, None)]):
                if x is not None and abs(x) < least:
                    run.append((n, i, x))
                    continue
                if run:
                    before = row[run[0][0] - 1][1] if run[0][0] else None
                    ends = [y for y in (before, x) if y is not None]
                    if ends and all(y * run[0][2] > 0 for y in ends) and min(abs(q[2]) for q in run) > .5:
                        for _, i, y in run:
                            push[a][i] = push[a].get(i, 0) - math.copysign((least + .02 - abs(y)) / 2, y)
                run = []
    return push


def moved(pts, p, push):
    """좁은 곳의 점을 비키고, 그 사이에는 비킨 자리의 점을 10 m마다 더한다."""
    if not push:
        return pts
    run, out, held = [0.], [], []
    for a, b in zip(p, p[1:]):
        run.append(run[-1] + math.dist(a, b))
    t, last = 0., pts[0][0]
    for q, sigma, vertex in pts:
        t = along(p, run, q, t + math.dist(last, q))
        last = q
        i = min(max(round(t / H), 0), len(p) - 1)
        x = next((push[k] for d in (0, 1, 2) for k in (i - d, i + d) if k in push), 0.)
        if x == 0 or sigma < .1:
            held.append((t, (q, sigma, vertex)))
        elif vertex:
            u, w = way_at(p, i)
            held.append((t, ((q[0] - w * x, q[1] + u * x), sigma, vertex)))
    for i, x in push.items():
        u, w = way_at(p, i)
        held.append((run[i], ((p[i][0] - w * x, p[i][1] + u * x), .099, False)))
    held.sort(key=lambda q: q[0])
    return [q for _, q in held]


def way_at(p, i):
    a, b = p[max(i - 1, 0)], p[min(i + 1, len(p) - 1)]
    L = math.dist(a, b)
    return (b[0] - a[0]) / L, (b[1] - a[1]) / L


def centre(job):
    return fit(*job)


def written(job):
    line, road, points, p = job
    rows = poses(p)
    kept = thin(rows)
    side = signs(rows)
    run, t, last, far = [0.], 0., points[0], []
    for a, b in zip(p, p[1:]):
        run.append(run[-1] + math.dist(a, b))
    for q in points:
        t = along(p, run, q, t + math.dist(last, q))
        last = q
        i = min(max(int(t / H), 0), len(p) - 2)
        far.append(min(off(p, 0, j * H, q) for j in (i - 1, i, i + 1)))
    far.sort()
    note = (f'{line} {road}: {rows[-1][0]:.0f} m, 지도의 점 {len(points)}개까지 가운데 {far[len(far) // 2]:.2f} m, 가장 먼 곳 {far[-1]:.2f} m, '
            f'0.3 m 넘는 점 {sum(f > .3 for f in far)}, 적은 줄 {len(kept)}, 굽는 쪽이 바뀌는 곳 {sum(a != b for a, b in zip(side, side[1:]))}')
    return note, [f'@ {line} {road}'] + [f'{s:.2f} {x:.4f} {z:.4f} {h:.7f} {k:.4e}' for s, x, z, h, k in kept]


def main():
    if sys.argv[1] == '--extract':
        return extract(*sys.argv[2:4])
    source, listed, target, *only = sys.argv[1:]
    ways = {i: p for i, _, p in json.load(open(source))}
    lists = read_list(listed)
    fixes = {k: v for k, v in json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'track-fixes.json'))).items()
             if k != 'note'}
    fixes['old'] = {(line, road): [q[:2] for q in chain(ways, lists[line, road])] for line in fixes for road in fixes[line] if (line, road) in lists}
    jobs = [(line, road, corrected(line, road, chain(ways, ids), fixes)) for (line, road), ids in lists.items()
            if not only or f'{line}/{road}' in only]
    head = ['# 자료 © OpenStreetMap contributors, ODbL. scripts/seoul/centrelines.py가 만든다.', '# 거리 x z 방위 곡률']
    done = sections(target) if only else {}
    with Pool(3) as pool:
        points = [samples(v) for _, _, v in jobs]
        fits = pool.map(centre, [(q,) for q in points], 1)
        for turn in range(AGAIN):
            push = [{} for _ in jobs]
            for line in {j[0] for j in jobs}:
                own = [i for i, j in enumerate(jobs) if j[0] == line]
                for i, row in zip(own, narrow([fits[i] for i in own], LEASTS.get(line, LEAST))):
                    push[i] = row
            print(f'{turn + 1}번째: 좁은 자리 {sum(map(len, push))}, 가장 많이 비킬 거리 '
                  f'{max((abs(x) for row in push for x in row.values()), default=0):.2f} m', flush=True)
            points = [moved(q, p, row) for q, p, row in zip(points, fits, push)]
            some = [i for i, row in enumerate(push) if row]
            for i, p in zip(some, pool.map(centre, [(points[i], fits[i]) for i in some], 1)):
                fits[i] = p
        for note, rows in pool.imap(written, [(*j, p) for j, p in zip(jobs, fits)]):
            print(note, flush=True)
            done[rows[0]] = rows
    names = [f'@ {line} {road}' for line, road in read_list(listed)]
    open(target, 'w').write('\n'.join(head + [row for name in names for row in done.get(name, [])]) + '\n')


def sections(path):
    """만들어 둔 파일을 선로마다 나눈다. 몇 선로만 다시 맞출 때 나머지를 그대로 둔다."""
    out = {}
    for line in open(path).read().splitlines():
        if line.startswith('@'):
            rows = out[line] = []
        if not line.startswith('#'):
            rows.append(line)
    return out


def signs(rows):
    """반지름 5 km보다 급한 곳의 도는 쪽을 차례로."""
    return [k > 0 for *_, k in rows if abs(k) > 1 / 5000]


if __name__ == '__main__':
    main()
