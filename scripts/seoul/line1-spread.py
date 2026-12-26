#!/usr/bin/env python3
"""1호선 네 선로 구간의 선로 간격을 OSM에서 잰다.

Usage: line1-spread.py rails.json native/assets/data/seoul.json native/metal/src/port/data/line1-spread.txt
rails.json은 rails.py가 만든다. 완행 하행 선로를 따라 약 50 m마다 수직으로 잘라
가운데 하행, 가운데 상행, 완행 상행까지의 거리를 적는다. 오른쪽(서쪽)이 +다.
한 줄은 `x z 가운데하행 가운데상행 완행상행`, 단위 m. `@`는 계통과 역 번호다.
구로~구일은 급행이 완행 밑을 비껴 지나므로 가운데 두 값이 음수가 된다.
용산~신도림은 여섯 선로다. 한 줄은 `x z 급행하행 급행상행 본선하행 본선상행 완행상행`이고 계통은 `6`으로 적는다.
서울역~용산은 `N`이다. 한 줄은 `x z 본선하행 본선상행`이다.
수원 구내는 `S`다. 한 줄은 `x z 4번 5번 6번 7번`이고 5번과 6번이 본선이다. 12.5 m마다 적고 다듬지 않는다.
"""
import json
import math
import sys

STEP = 50
FINE = 12.5
# 나란한 두 선로의 중심 간격은 이보다 좁을 수 없다. OSM에는 2 m인 곳도 있다.
LEAST = 4.0
# 계통, 첫 역, 끝 역, 첫 역에서 건너뛰는 거리. 구로 남쪽 145 m까지는
# guro_yard.rs의 배치를 쓴다. 두정 북쪽 끝부터는 상행이 고가로 넘어가 네 선로가 아니다.
# 수원은 상행이 64 m 떨어진 넓은 구내다. 승강장 옆의 급행 선로를 OSM 번호로 가려 쓴다.
# 하행 3번과 상행 8번. 번호가 있는 구간 밖에서 이 거리까지는 이웃한 값을 잇는다.
SUWON = ((477092658,), (625376933,))
SUWON_REACH = 560
# 두 저상 승강장의 선로 4~7번. 본선 하행은 남쪽 목에서 다른 번호로 이어진다.
SUWON_MAINS = ((770793172,), (770793171, 770793173), (477092659,), (481143133,))
# 금천구청 남쪽에서는 시흥연결선이 가운데 두 선로 사이에서 갈라져 네 선로만으로 고를 수 없다. 경부 본선의 하행과 상행.
SEOKSU = ((772081521, 625513368, 625513371), (589960561, 625513367, 625513372))
# 영등포의 신도림 쪽. 자료의 서울 급행 상행은 본선이 아니라 5번 승강장의 선로를 거쳐 온다. 경부 본선의 상행은 이것이다.
YEONGDEUNGPO = (772081519,)
PARTS = [('K1', '141', '160', 0), ('K1S', '141', 'P168', 150)]

rails, network, target = sys.argv[1:]
data = json.load(open(rails))
nodes = {str(k): v for k, v in (data['nodes'] if isinstance(data['nodes'], list) else data['nodes'].items())}
routes = json.load(open(network))
CELL = 100
cells = {}


named = {}


def cell(x, z):
    return math.floor(x / CELL), math.floor(z / CELL)


for way, tags, refs in data['ways']:
    if 'service' in tags or tags.get('tunnel'):
        continue
    line = [nodes.get(str(n)) for n in refs]
    if any(way in ids for ids in (*SUWON, *SUWON_MAINS, *SEOKSU, YEONGDEUNGPO)):
        named[way] = [tuple(p) for p in line if p]
    for a, b in zip(line, line[1:]):
        if not a or not b or a == b:
            continue
        n = int(math.dist(a, b) // 50) + 1
        for k in range(n + 1):
            at = cell(a[0] + (b[0] - a[0]) * k / n, a[1] + (b[1] - a[1]) * k / n)
            cells.setdefault(at, set()).add((*a, *b))


def cut(ax, az, bx, bz, o, t):
    """좌우 거리. 수직선과 만나지 않으면 None."""
    u = (ax - o[0]) * t[0] + (az - o[1]) * t[1]
    v = (bx - o[0]) * t[0] + (bz - o[1]) * t[1]
    if u * v > 0 or u == v or abs(u - v) < 0.9 * math.hypot(bx - ax, bz - az):
        return None
    f = u / (u - v)
    return -(ax + (bx - ax) * f - o[0]) * t[1] + (az + (bz - az) * f - o[1]) * t[0]


def crossings(o, t):
    i, j = cell(*o)
    near = set().union(*(cells.get((i + a, j + b), ()) for a in (-1, 0, 1) for b in (-1, 0, 1)))
    found = sorted(x for s in near if (x := cut(*s, o, t)) is not None and abs(x) < 70)
    # 이어진 두 구간이 한 점에서 만나면 한 선로다.
    return [x for i, x in enumerate(found) if i == 0 or x - found[i - 1] > 0.3]


def nearest(path, o, t):
    found = [x for a, b in zip(path, path[1:]) if math.dist(a, o) < 400 and (x := cut(*a, *b, o, t)) is not None]
    return min(found, key=abs, default=None)


def filled(row):
    known = [i for i, x in enumerate(row) if x is not None]
    out = []
    for i, x in enumerate(row):
        if x is None:
            a = max((k for k in known if k < i), default=known[0])
            b = min((k for k in known if k > i), default=known[-1])
            x = row[a] if a == b else row[a] + (row[b] - row[a]) * min(max((i - a) / (b - a), 0), 1)
        out.append(x)
    return out


def smooth(row, width=30 / FINE):
    reach = int(width * 3)
    weights = [math.exp(-(h / width) ** 2 / 2) for h in range(-reach, reach + 1)]
    last = len(row) - 1
    return [sum(row[min(last, max(0, i + h))] * weights[h + reach] for h in range(-reach, reach + 1)) / sum(weights)
            for i in range(len(row))]


def apart(row):
    """바깥 선로에 붙은 쪽은 그 선로만 옮기고, 가운데 두 선로는 중심을 두고 간격만 넓힌다."""
    a, b, up = row
    up = max(up, 3 * LEAST)
    if b - a > 2 * LEAST:
        a, b = max(a, LEAST), min(b, up - LEAST)
    middle, half = (a + b) / 2, min(max(b - a, LEAST), up - 2 * LEAST) / 2
    middle = min(max(middle, LEAST + half), up - LEAST - half)
    return middle - half, middle + half, up


def walk(route, codes, first, last, skip):
    """하행 완행을 따라 일정한 간격의 자리와 방향."""
    for i in range(codes.index(first), codes.index(last)):
        gone, due = 0, skip if codes[i] == first else 0
        for a, b in zip(route['forward'][i], route['forward'][i][1:]):
            run = math.dist(a, b)
            while run and due <= gone + run:
                f = (due - gone) / run
                yield codes[i], (a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f), ((b[0] - a[0]) / run, (b[1] - a[1]) / run)
                due += FINE
            gone += run


def points(legs):
    return [p for leg in legs for p in leg]


def write(text, name, rows, columns, fit, free=0):
    whole = [list(c) if i < free else fit(c) for i, c in enumerate(zip(*columns))]
    code = None
    for i in range(0, len(rows), round(STEP / FINE)):
        if rows[i][0] != code:
            code = rows[i][0]
            text.append(f'@ {name} {code}')
        text.append(' '.join(f'{v:.2f}' for v in (*rows[i][1], *whole[i])))
    raw = [r[2] for r in rows]
    n = len(columns)
    off = max(abs(whole[i][k] - raw[i][k]) for i in range(len(rows)) for k in range(n) if raw[i][k] is not None)
    print(name, len(rows), '빠진 표본', [sum(r[k] is None for r in raw) for k in range(n)], f'OSM과 가장 큰 차 {off:.2f} m')


text = ['# 자료 © OpenStreetMap contributors, ODbL. scripts/seoul/line1-spread.py가 만든다.']
for key, first, last, skip in PARTS:
    route = routes[key]
    codes = [s['code'] if isinstance(s, dict) else s[0] for s in route['stops']]
    back = points(route['back'])
    fast = [points(legs) for _, legs in route['fast']] if key == 'K1' else None
    suwon = points([route['forward'][codes.index('P155')]])[0] if 'P155' in codes else None
    rows = []
    for code, o, t in walk(route, codes, first, last, skip):
        up = nearest(back, o, t)
        inner = [None, None]
        if suwon and math.dist(o, suwon) < SUWON_REACH:
            inner = [next((x for w in ids if (x := nearest(named[w], o, t)) is not None), None) for ids in SUWON]
            # 두 선로는 북쪽에서 완행 선로에 붙는다. 급행은 본선으로 이어지므로 거기는 쓰지 않는다.
            inner = [inner[0] if inner[0] and inner[0] > 8 else None, inner[1] if inner[1] and up and up - inner[1] > 8 else None]
        elif fast:
            inner = [nearest(p, o, t) for p in fast]
        elif up:
            found = [x for x in crossings(o, t) if 2.5 < x < up - 2.5]
            # 병점의 셋 가운데 첫째는 급행이 서는 대피선이다.
            if len(found) == 3 and code in ('P156', 'P157'):
                found = found[1:]
            if code == 'P144':
                found = [x for ids in SEOKSU if (x := next((x for w in ids if (x := nearest(named[w], o, t)) is not None), None))]
            inner = found if len(found) == 2 else inner
        rows.append((code, o, [*inner, up]))
    # 구로~구일의 급행은 아래층으로 지난다. 구일에서 200 m 앞부터 네 선로가 나란하다.
    below = sum(r[0] == '141' for r in rows) - 200 / FINE if key == 'K1' else 0
    write(text, key, rows, [smooth(filled([r[2][c] for r in rows])) for c in range(3)], apart, below)

# 용산~신도림. 완행은 K1, 급행은 K1의 급행, 본선은 K1S 서울 급행의 선로다.
route = routes['K1']
codes = [s['code'] if isinstance(s, dict) else s[0] for s in route['stops']]
six = [points(legs) for _, legs in route['fast']] + [points(legs) for _, legs in routes['K1S']['limited']] + [points(route['back'])]
rows = []
for code, o, t in walk(route, codes, '135', '141', 0):
    row = [nearest(p, o, t) for p in six]
    main = [x for w in YEONGDEUNGPO if code == '139' and (x := nearest(named[w], o, t)) is not None]
    row[3] = main[0] if main else row[3]
    rows.append((code, o, row))
write(text, '6', rows, [smooth(filled([r[2][c] for r in rows])) for c in range(5)], list)
# 서울역~용산. 경부 본선은 서울 급행의 선로다. 지하 구간의 입구부터 나란하다.
rows = [(code, o, [nearest(p, o, t) for p in six[2:4]]) for code, o, t in walk(route, codes, '133', '135', 500)]
# 남영의 승강장은 곧게 지어 상행 완행이 북쪽 끝에서 OSM보다 0.6 m 가깝다. 본선 하행을 최대 0.45 m 밀어 4 m를 둔다.
NAMYEONG = [(2584, 0), (2633.8, 14.5), (2684, 14.9), (2734, 14.95), (2784, 0)]


def clear(column):
    column = list(column)
    for i, (_, (_, z), _) in enumerate(rows):
        for (a, p), (b, q) in zip(NAMYEONG, NAMYEONG[1:]):
            if a <= z <= b and p and q:
                column[i] = max(column[i], p + (q - p) * (z - a) / (b - a))
    return column


mains = [smooth(filled([r[2][c] for r in rows])) for c in range(2)]
write(text, 'N', rows, [clear(mains[0]), mains[1]], list)

# 수원 구내의 가운데 네 선로. 정차점의 북쪽 325 m부터 남쪽 목이 끝나는 700 m까지.
route = routes['K1S']
codes = [s['code'] if isinstance(s, dict) else s[0] for s in route['stops']]
stop = route['forward'][codes.index('P155')][0]
rows = [(code, o, [next((x for w in ids if (x := nearest(named[w], o, t)) is not None), None) for ids in SUWON_MAINS])
        for code, o, t in walk(route, codes, 'P154', 'P156', 0) if -325 < (o[1] - stop[1]) / 0.906 < 700]
text.append('@ S P155')
for (_, o, _), *row in zip(rows, *(filled([r[2][c] for r in rows]) for c in range(4))):
    text.append(' '.join(f'{v:.2f}' for v in (*o, *row)))
open(target, 'w').write('\n'.join(text) + '\n')
