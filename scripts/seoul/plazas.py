"""역 앞 광장, 버스 차로, 주차장을 OpenStreetMap에서 뽑아 앱 자료로 만든다.

  python3 scripts/seoul/plazas.py <town/osm.py가 만든 osm.pkl> [그림을 둘 폴더]

차로와 주차장, 보행 광장의 자리는 지도의 것이다. 포장이 끝나는 자리와 나무, 차양,
등, 세워 둔 차의 자리는 사진을 보고 정한 추정이다. 결과는
native/metal/src/port/data/plazas.json이고, 도시 타일(176 m)마다 나누어 적는다.
길이는 m, 다각형은 지도 좌표에 5 cm 단위다.
"""
import collections, gzip, json, math, pathlib, pickle, random, sys
import shapely as geo
from shapely import affinity
from shapely.geometry import LineString, MultiPolygon, Point, Polygon, box
from shapely.ops import unary_union

ROOT = pathlib.Path(__file__).resolve().parents[2]
PORT = ROOT / 'native/metal/src/port/data'
TILE = 176.0

# 역마다: 포장 무늬, 광장의 바깥 테두리, 차양 [선, 폭, 높이, 모양], 나무 간격, 지상 선로인지.
# 테두리에서 차로, 주차장, 이미 있는 도로, 선로를 뺀 것이 보도가 된다.
SITES = {
    '신둔도예촌': dict(paving='mauve', rail=6, trees=11,
        area=[[37701, 27698], [37729, 27702], [37759, 27786], [37768, 27824], [37738, 27826], [37722, 27800], [37699, 27766], [37696, 27735]],
        shelters=[[[[37731.5, 27771], [37727, 27795]], 3, 3.2, 'dark']]),
    '이천': dict(paving='ochre', rail=9, trees=9,
        area=[[40968, 33384], [41165, 33384], [41165, 33404], [41122, 33412], [41110, 33437], [41000, 33437], [40964, 33428]],
        shelters=[[[[41025, 33401.5], [41060, 33401.5]], 2.6, 3.4, 'dark'], [[[41025, 33411], [41060, 33411]], 2.6, 3.4, 'dark']]),
    '세종대왕릉': dict(paving='slate', rail=9, trees=12,
        area=[[52336, 30160], [52352, 30155], [52470, 30158], [52462, 30170], [52436, 30200], [52340, 30200]],
        shelters=[[[[52402, 30168.3], [52422, 30168.3]], 2.6, 3.3, 'dark']]),
    '여주': dict(paving='pale', rail=9, trees=10,
        area=[[57462, 31462], [57585, 31470], [57584, 31540], [57562, 31548], [57484, 31545], [57470, 31530]],
        shelters=[[[[57498, 31505], [57528, 31510]], 2.6, 3.3, 'dark']]),
    '부발': dict(paving='rose', rail=9, trees=10,
        area=[[45244, 34033], [45262, 34002], [45292, 33984], [45338, 33986], [45358, 34000], [45350, 34012], [45300, 34024], [45256, 34038]],
        shelters=[[[[45269, 34004.6], [45289, 33998.4]], 2.6, 3.4, 'dark']]),
    '곤지암': dict(paving='pale', rail=0, trees=14,
        area=[[32497, 23921], [32530, 23932], [32608, 23966], [32594, 23992], [32566, 23975], [32500, 23940]],
        shelters=[]),
    '삼동': dict(paving='pale', rail=0, trees=13,
        area=[[19897, 17486], [19926, 17466], [19990, 17462], [19994, 17482], [19990, 17508], [19945, 17522], [19894, 17522]],
        shelters=[[[[19938, 17487], [19958, 17481]], 3, 3.2, 'dark']]),
    '경기광주': dict(paving='rose', rail=0, trees=9,
        area=[[24236, 18500], [24300, 18530], [24404, 18592], [24356, 18632], [24330, 18630], [24286, 18594], [24248, 18556], [24228, 18520]],
        more=[[[24268, 18470], [24300, 18470], [24345, 18514], [24300, 18510], [24276, 18498]]],
        shelters=[[[[24262, 18555], [24285, 18577]], 3, 3.2, 'dark'], [[[24296, 18588], [24314, 18604]], 3, 3.2, 'dark']]),
    '월곶': dict(paving='pale', rail=0, trees=14,
        area=[[-20866, 19322], [-20846, 19300], [-20752, 19430], [-20788, 19456]], shelters=[]),
    '소래포구': dict(paving='rose', rail=0, trees=10,
        area=[[-21668, 18322], [-21640, 18312], [-21560, 18372], [-21548, 18404], [-21568, 18420], [-21660, 18345]],
        more=[[[-21640, 18275], [-21580, 18300], [-21560, 18325], [-21590, 18328], [-21625, 18300]]], shelters=[]),
    '인천논현': dict(paving='rose', rail=0, trees=10,
        area=[[-22620, 18376], [-22540, 18358], [-22540, 18372], [-22618, 18392]], shelters=[]),
    '연수': dict(paving='rose', rail=0, trees=12,
        area=[[-26505, 16462], [-26475, 16440], [-26410, 16510], [-26420, 16522]], shelters=[]),
    '송도': dict(paving='rose', rail=0, trees=12,
        area=[[-28645, 15130], [-28560, 15180], [-28555, 15192], [-28610, 15165], [-28650, 15142]], shelters=[]),
    '남동인더스파크': dict(paving='brick', rail=9, trees=17,
        area=[[-25044.7, 17577], [-24963, 17627], [-24996.3, 17680.3], [-25064.7, 17633.7]],
        more=[[[-24996.3, 17503.7], [-24921.3, 17553.7], [-24939.7, 17578.7], [-25008, 17527]]], shelters=[]),
    '달월': dict(paving='mauve', rail=0, trees=10,
        area=[[-20560, 20672], [-20520, 20665], [-20512, 20635], [-20526, 20626], [-20545, 20650]], shelters=[]),
    '사리': dict(paving='pale', rail=0, trees=10,
        area=[[-10655, 30500], [-10628, 30506], [-10642, 30560], [-10668, 30556]], shelters=[]),
}
# 앱의 도로에 없는 길을 이 폭(m)으로 놓는다. 일방통행은 뒤의 값이다.
WIDTH = dict(service=(6, 3.8), residential=(6, 4.5), living_street=(5.5, 4.5), unclassified=(6, 4.5), tertiary=(7, 4.5), track=(3.2, 3.2))


def polygons(shape):
    if shape.is_empty:
        return []
    return [p for p in getattr(shape, 'geoms', [shape]) if p.geom_type == 'Polygon' and p.area > 0.3]


def lines(shape):
    if shape.is_empty:
        return []
    return [p for p in getattr(shape, 'geoms', [shape]) if p.geom_type == 'LineString' and p.length > 0.4]


def near(rows, x, z, reach):
    return [r for r in rows if abs(r[0] - x) < reach and abs(r[1] - z) < reach]


def stalls(lot, aisles, solid):
    """주차 통로 양옆에 2.5 x 5 m 칸을 놓는다. 통로가 없으면 긴 변을 따라 줄을 세운다."""
    inner, used, out = lot.buffer(-0.25), [], []
    ways = [s for s in aisles if s.intersects(lot)]
    if sum(w.intersection(lot).length for w in ways) < lot.area / 60:
        ways = []
        r = lot.minimum_rotated_rectangle.exterior.coords
        a, b, c = (r[0], r[1], r[2]) if math.dist(r[0], r[1]) > math.dist(r[1], r[2]) else (r[1], r[2], r[3])
        wide = math.dist(b, c)
        n = [(c[0] - b[0]) / wide, (c[1] - b[1]) / wide]
        k = 8.2
        while k < wide - 4:
            ways.append(LineString([(a[0] + n[0] * k, a[1] + n[1] * k), (b[0] + n[0] * k, b[1] + n[1] * k)]))
            k += 16.4
    lane = unary_union([w.buffer(2.9, cap_style='flat') for w in ways])
    for w in ways:
        for p, q in zip(w.coords, w.coords[1:]):
            long = math.dist(p, q)
            if long < 4:
                continue
            u = ((q[0] - p[0]) / long, (q[1] - p[1]) / long)
            for side in (-1, 1):
                for i in range(int((long - 1) / 2.5)):
                    t = 1.75 + 2.5 * i
                    x, z = (p[0] + u[0] * t - u[1] * side * 5.6, p[1] + u[1] * t + u[0] * side * 5.6)
                    form = Polygon([(x + u[0] * a * 1.2 - u[1] * side * b * 2.45, z + u[1] * a * 1.2 + u[0] * side * b * 2.45) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
                    if not inner.contains(form) or form.intersection(lane).area > 0.5 or form.intersects(solid) or any(form.intersection(o).area > 0.4 for o in used):
                        continue
                    used.append(form)
                    # 칸의 방향은 통로에서 멀어지는 쪽이다.
                    out.append((x, z, math.atan2(u[0] * side, -u[1] * side)))
    return out


def along(line, step, first=None):
    """선 위의 점과 그 방향."""
    k = step / 2 if first is None else first
    while k < line.length:
        a, b = line.interpolate(max(0, k - 0.5)), line.interpolate(min(line.length, k + 0.5))
        p = line.interpolate(k)
        yield p.x, p.y, math.atan2(b.y - a.y, b.x - a.x)
        k += step


def build(name, site, osm, streets, entrances, buildings):
    doors = [e for e in entrances if e['station'] == name]
    x = sum(e['x'] for e in doors) / len(doors)
    z = sum(e['z'] for e in doors) / len(doors)
    rng = random.Random(name)
    here = Point(x, z).buffer(210)
    ways = [(k, i, t, s.intersection(here)) for k, i, t, s in osm if s.intersects(here)]
    roads = unary_union([LineString([r[:2], r[2:4]]).buffer(r[4] / 2, cap_style='square') for r in streets(x, z, 420)])
    rails = [s for k, _, t, s in ways if k == 'w' and t.get('railway') == 'rail']
    track = unary_union([s.buffer(site['rail']) for s in rails]) if site['rail'] else Polygon()
    lanes, aisles, mapped = [], [], []
    for k, _, t, s in ways:
        kind = t.get('highway')
        if k == 'w' and kind in WIDTH and 'tunnel' not in t and 'bridge' not in t:
            if t.get('service') == 'parking_aisle':
                aisles += lines(s)
                continue
            wide = WIDTH[kind][t.get('oneway') == 'yes']
            # 앱이 이미 그리는 길은 뺀다.
            if s.length and s.intersection(roads.buffer(2.5)).length < 0.6 * s.length:
                lanes.append(s.buffer(wide / 2, cap_style='square', join_style='round'))
        if k == 'a' and kind == 'service' and t.get('service') != 'parking_aisle' and s.area < 900:
            lanes.append(s if not s.interiors and s.area > 600 else Polygon())
        if k == 'a' and kind == 'pedestrian':
            mapped.append(s)
    solid = unary_union([roads, track])
    lots = [p for k, _, t, s in ways if k == 'a' and t.get('amenity') == 'parking' and t.get('parking') != 'underground'
            for p in polygons(geo.make_valid(s).difference(solid))]
    parking = unary_union(lots)
    lane = unary_union(lanes).buffer(1.2).buffer(-1.2).difference(unary_union([solid, parking.buffer(-1)]))
    drive = unary_union([lane, parking])
    area = unary_union([Polygon(a) for a in [site['area'], *site.get('more', [])]] + mapped)
    pave = area.buffer(0).difference(unary_union([drive, solid, roads.buffer(3.2)])).buffer(-0.3).buffer(0.3)
    pave = MultiPolygon([p for p in polygons(pave) if p.area > 6])
    # 차로와 만나는 가장자리: 연석, 그 안쪽의 노란 점자 띠.
    rim = pave.boundary.intersection(drive.buffer(0.12))
    kerbs = lines(geo.line_merge(rim) if rim.geom_type != 'LineString' else rim)
    tactile = pave.intersection(lane.buffer(0.95).difference(lane.buffer(0.65)))
    edge = lane.buffer(-0.3).difference(lane.buffer(-0.42))
    out = collections.defaultdict(lambda: collections.defaultdict(list))
    tile = lambda px, pz: f'{math.floor(px / TILE)},{math.floor(pz / TILE)}'
    r2 = lambda v: round(v * 20) / 20

    def lay(kind, shape):
        if shape.is_empty:
            return
        x0, z0, x1, z1 = shape.bounds
        for i in range(math.floor(x0 / TILE), math.floor(x1 / TILE) + 1):
            for j in range(math.floor(z0 / TILE), math.floor(z1 / TILE) + 1):
                part = shape.intersection(box(i * TILE, j * TILE, (i + 1) * TILE, (j + 1) * TILE)).simplify(0.06)
                for p in polygons(geo.make_valid(part)):
                    rings = [[[r2(a), r2(b)] for a, b in ring.coords[:-1]] for ring in [p.exterior, *p.interiors]]
                    out[f'{i},{j}']['ground'].append([kind, rings])

    lay('drive', lane)
    lay('lot', parking)
    lay(site['paving'], pave)
    lay('tactile', tactile)
    lay('line', edge)
    for k in kerbs:
        pts = [p for p in k.simplify(0.05).coords]
        for a, b in zip(pts, pts[1:]):
            n = max(1, round(math.dist(a, b) / 24))
            for i in range(n):
                p, q = [[r2(a[m] + (b[m] - a[m]) * f / n) for m in (0, 1)] for f in (i, i + 1)]
                out[tile(*p)]['kerbs'].append([*p, *q])
    # 물건은 문 앞의 길과 차로, 이미 있는 건물을 비켜 놓는다.
    gate = unary_union([LineString([(e['x'], e['z']), (e['x'] - math.sin(e['yaw']) * 26, e['z'] - math.cos(e['yaw']) * 26)]).buffer(4.5) for e in doors])
    taken = [gate, unary_union(buildings(x, z, 260)).buffer(1.5)]
    # 나무와 등은 역사 앞벽에 너무 붙지 않게 둔다.
    hall = Point(x, z).buffer(13)
    inner = {}

    def free(px, pz, r):
        p = Point(px, pz)
        if r not in inner:
            inner[r] = pave.buffer(-r)
            geo.prepare(inner[r])
        return inner[r].contains(p) and not any(t.distance(p) < r for t in taken)

    def put(what, px, pz, angle, r, *more):
        if not free(px, pz, r):
            return False
        taken.append(Point(px, pz).buffer(r + 0.6))
        out[tile(px, pz)][what].append([r2(px), r2(pz), round(angle, 3), *more])
        return True

    for line, wide, high, _ in site['shelters']:
        # 눈으로 읽은 자리를 가까운 보도 안으로 옮긴다.
        first = LineString(line)
        (ax, az), (bx, bz) = line
        long = math.dist(*line)
        ux, uz = (bx - ax) / long, (bz - az) / long
        best = None
        for turn in range(-16, 17, 2):
            turned = affinity.rotate(first, turn)
            for v in range(-24, 25):
                for u in range(-8, 9, 2):
                    if best and best[0] < 0.2 and abs(turn) * 0.2 + abs(v) * 0.25 + abs(u) * 0.1 > best[1]:
                        continue
                    move = affinity.translate(turned, ux * u - uz * v * 0.25, uz * u + ux * v * 0.25)
                    lost = move.buffer(wide / 2, cap_style='flat').difference(pave).area
                    score = (0 if lost < 0.2 else lost, abs(turn) * 0.2 + abs(v) * 0.25 + abs(u) * 0.1)
                    if best is None or score < best[:2]:
                        best = (*score, move)
        line = best[2]
        if best[0]:
            print(f'  차양 {line.coords[0]}이(가) 보도 밖으로 {best[0]:.1f} m²')
        m = line.interpolate(0.5, normalized=True)
        a, b = line.coords[0], line.coords[-1]
        out[tile(m.x, m.y)]['shelters'].append([r2(m.x), r2(m.y), round(math.atan2(b[1] - a[1], b[0] - a[0]), 3), round(line.length, 1), wide, high])
        taken.append(line.buffer(wide / 2 + 1, cap_style='flat'))
    curbs = [LineString(k.coords).parallel_offset(s, side) for k in kerbs if k.length > 12 for s, side in ((1.5, 'left'), (1.5, 'right'))]
    for c in curbs:
        for l in lines(c):
            for px, pz, a in along(l, 27, 9):
                put('lamps', px, pz, a, 0.5)
            for px, pz, a in along(l, 13.5, 4):
                put('bowls', px, pz, a, 0.9)
    x0, z0, x1, z1 = pave.bounds
    step = site['trees']
    turn = doors[0]['yaw']
    c, s = math.cos(turn), math.sin(turn)
    reach = int(150 / step)
    for i in range(-reach, reach + 1):
        for j in range(-reach, reach + 1):
            u, v = i * step + rng.uniform(-0.5, 0.5), j * step * 0.8 + rng.uniform(-0.5, 0.5)
            px, pz = x + c * u + s * v, z - s * u + c * v
            if hall.contains(Point(px, pz)):
                continue
            if name == '사리' and math.hypot(px + 10639.3, pz - 30528.35) < 0.1:
                px, pz = px + 0.55, pz - 1.5  # 별동의 역 이름판을 가리지 않게 옆으로 옮긴다
            put('trees', px, pz, rng.uniform(0, 3.14), 1.3, 1 if rng.random() < 0.28 else 0)
    n = 0
    for lot in lots:
        for px, pz, a in stalls(lot, aisles, lane):
            car = rng.randrange(1, 9) if rng.random() < 0.55 else 0
            out[tile(px, pz)]['stalls'].append([r2(px), r2(pz), round(a, 3), car])
            n += 1
    for lot in lots:
        for px, pz, a in along(LineString(lot.exterior.coords), 34, 10):
            out[tile(px, pz)]['lamps'].append([r2(px), r2(pz), round(a, 3)])
    print(f"{name}: 차로 {lane.area:.0f} 주차장 {parking.area:.0f}({n}칸) 보도 {pave.area:.0f} m², "
          + ' '.join(f'{k} {sum(len(t[k]) for t in out.values())}' for k in ('kerbs', 'trees', 'lamps', 'bowls', 'shelters')))
    return out, (x, z, lane, parking, pave, tactile, roads, track)


def draw(name, out, view, folder):
    from PIL import Image, ImageDraw
    x, z, *shapes = view
    S, half = 6, 125
    im = Image.new('RGB', (half * 2 * S,) * 2, (216, 226, 204))
    d = ImageDraw.Draw(im)
    p = lambda q: ((q[0] - x + half) * S, (q[1] - z + half) * S)
    tones = [(70, 72, 76), (92, 94, 100), (190, 180, 172), (235, 170, 40), (120, 120, 120), (150, 120, 90)]
    for k in (4, 5, 0, 1, 2, 3):
        for g in polygons(shapes[k]):
            d.polygon([p(c) for c in g.exterior.coords], fill=tones[k])
            for r in g.interiors:
                d.polygon([p(c) for c in r.coords], fill=(216, 226, 204))
    for t in out.values():
        for a, b, u, v in t['kerbs']:
            d.line([p((a, b)), p((u, v))], fill='white', width=2)
        for what, tone, r in (('trees', (40, 130, 50), 1.3), ('lamps', (250, 250, 90), 0.5), ('bowls', (200, 60, 120), 0.6)):
            for q in t[what]:
                a, b = p(q)
                d.ellipse((a - r * S, b - r * S, a + r * S, b + r * S), fill=tone)
        for px, pz, a, car in t['stalls']:
            q = [(px + math.cos(a) * u - math.sin(a) * v, pz + math.sin(a) * u + math.cos(a) * v) for u, v in ((-2.5, -1.25), (2.5, -1.25), (2.5, 1.25), (-2.5, 1.25))]
            d.polygon([p(c) for c in q], outline='white', fill=(150, 60, 60) if car else None)
        for px, pz, a, l, w, _ in t['shelters']:
            q = [(px + math.cos(a) * u - math.sin(a) * v, pz + math.sin(a) * u + math.cos(a) * v) for u, v in ((-l / 2, -w / 2), (l / 2, -w / 2), (l / 2, w / 2), (-l / 2, w / 2))]
            d.polygon([p(c) for c in q], fill=(30, 30, 60))
    im.save(pathlib.Path(folder) / f'plaza-{name}.png')


def main():
    entrances = json.loads((PORT / 'subway-entrances.json').read_text())
    osm = [r for r in pickle.load(open(sys.argv[1], 'rb')) if r[0] != 'n' and {'highway', 'railway', 'amenity'} & set(r[2])]
    shapes = geo.from_wkb([r[3] for r in osm])
    tree = geo.STRtree(shapes)
    spots = {n: [Point(e['x'], e['z']) for e in entrances if e['station'] == n] for n in SITES}
    osm = {n: [(*osm[i][:3], geo.make_valid(shapes[i])) for i in sorted({int(i) for p in v for i in tree.query(p.buffer(260), 'intersects')})] for n, v in spots.items()}
    data = ROOT / 'native/assets/data'
    tables = json.loads(gzip.open(data / 'seoul-streets.bin').read())
    rows = [r for t in tables for v in t.values() for r in v]
    houses = [r for n in ('buildings', 'infill') for r in json.loads(gzip.open(data / f'seoul-{n}.bin').read())]

    def footprints(x, z, reach):
        for r in near(houses, x, z, reach):
            if len(r) > 9 and r[9]:
                yield Polygon([(r[0] + a, r[1] + b) for a, b in zip(r[9][::2], r[9][1::2])]).buffer(0)
            else:
                c, s, w, l = math.cos(r[4] * 0.001), math.sin(r[4] * 0.001), r[2] / 2, r[3] / 2
                yield Polygon([(r[0] + u * w * c - v * l * s, r[1] + u * w * s + v * l * c) for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1))])

    whole = collections.defaultdict(lambda: collections.defaultdict(list))
    for name, site in SITES.items():
        out, view = build(name, site, osm[name], lambda x, z, reach: near(rows, x, z, reach), entrances, lambda x, z, reach: list(footprints(x, z, reach)))
        for key, parts in out.items():
            for what, items in parts.items():
                whole[key][what] += items
        if len(sys.argv) > 2:
            draw(name, out, view, sys.argv[2])
    text = '{\n' + ',\n'.join(f'{json.dumps(k)}: {json.dumps(whole[k], separators=(",", ":"))}' for k in sorted(whole)) + '\n}\n'
    (PORT / 'plazas.json').write_text(text)
    print(len(whole), '타일', len(text) // 1024, 'KB')


main()
