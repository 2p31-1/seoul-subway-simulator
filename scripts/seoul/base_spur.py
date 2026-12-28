"""The freight spur from Seobinggo into the Yongsan garrison, laid after yards.py and sidings.py.

The map (way 319981385) cuts the corner of the curve and leaves the road up to 12 m east of
where satellite images show the break in the median and in the kerb. The curve below was fitted
to those openings, the bed inside the wall and the siding it leaves (309507057), with a radius
of 206 m or more. North of the garrison yard the points of the map stay. The spur and the two
tracks beside it carry no wire in the images. Map data (c) OpenStreetMap contributors, ODbL.

python scripts/seoul/base_spur.py, once both have been run from the map.
"""
import gzip, json, math, struct
from pathlib import Path

# From the points on the siding to the switch inside the garrison, in metres.
CURVE = [
    (655.7, 5157.4), (664.6, 5156.3), (673.5, 5154.6), (682.2, 5152.6), (690.9, 5150.2), (699.5, 5147.4),
    (708.0, 5144.2), (716.3, 5140.7), (724.4, 5136.9), (732.4, 5132.7), (740.3, 5128.2), (747.9, 5123.4),
    (755.4, 5118.4), (762.7, 5113.1), (769.8, 5107.5), (776.7, 5101.8), (783.5, 5095.8), (790.1, 5089.6),
    (796.5, 5083.3), (802.7, 5076.8), (808.8, 5070.1), (814.7, 5063.3), (820.4, 5056.3), (826.0, 5049.2),
    (831.3, 5041.9), (836.5, 5034.6), (841.6, 5027.1), (846.5, 5019.5), (851.2, 5011.8), (855.7, 5004.0),
    (860.1, 4996.2), (864.4, 4988.2), (868.5, 4980.2), (872.5, 4972.1), (876.4, 4964.0), (880.2, 4955.8),
    (883.9, 4947.5), (887.5, 4939.3), (891.1, 4931.0), (894.5, 4922.7), (898.0, 4914.3), (901.4, 4906.0),
    (904.7, 4897.6), (908.0, 4889.2), (911.3, 4880.8), (914.5, 4872.4), (917.6, 4863.9), (920.6, 4855.4),
    (923.5, 4846.9), (926.3, 4838.3), (928.9, 4829.7), (931.4, 4821.0), (933.7, 4812.3), (935.8, 4803.5),
    (937.7, 4794.7), (939.3, 4785.8), (940.7, 4776.9), (941.7, 4767.9), (942.5, 4758.9), (942.9, 4749.9),
    (943.1, 4740.9), (942.8, 4731.9), (942.3, 4722.9),
]
YARDS = Path('native/assets/data/seoul-yards.bin')
SIDINGS = Path('native/metal/src/port/data/sidings.bin')

def on(p, a, b, room):
    """How far along a segment a point lies on it, or None."""
    dx, dz = b[0] - a[0], b[1] - a[1]
    t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz or 1)
    return t if 0 < t < 1 and math.hypot(a[0] + t * dx - p[0], a[1] + t * dz - p[1]) < room else None

def patch():
    toe = tuple(round(10 * v) for v in CURVE[0])
    data, tracks = SIDINGS.read_bytes(), []
    while data:
        f, n, x, z = struct.unpack_from('<HHii', data)
        line = [(x, z)]
        for i in range(n - 1):
            dx, dz = struct.unpack_from('<hh', data, 12 + 4 * i)
            line.append((line[-1][0] + dx, line[-1][1] + dz))
        data = data[12 + 4 * (n - 1):]
        tracks.append([f, line])
    end = min((p for _, l in tracks for p in l), key=lambda p: math.dist(p, [10 * v for v in CURVE[-1]]))
    spur = [t for t in tracks if end in (t[1][0], t[1][-1]) and min(t[1][0][0], t[1][-1][0]) < 7000]
    assert len(spur) == 1, spur
    spur = spur[0]
    was = spur[1]
    leaves = was[-1] if was[0] == end else was[0]
    new = [tuple(round(10 * v) for v in p) for p in CURVE[:-1]] + [end]
    if leaves == toe: raise SystemExit('already laid')
    spur[1] = new
    # The whole of the garrison yard is without a wire.
    yard, todo = set(), [end]
    while todo:
        p = todo.pop()
        for t in tracks:
            if t is not spur and p in (t[1][0], t[1][-1]) and id(t) not in yard:
                yard.add(id(t))
                todo += [t[1][0], t[1][-1]]
                t[0] = t[0] & ~3 | 1
    assert len(yard) < 8, len(yard)
    spur[0] = spur[0] & ~3 | 1
    # The siding is one track up to the new switch and another from there.
    halves = [t for t in tracks if leaves in (t[1][0], t[1][-1])]
    assert len(halves) == 2 and halves[0][0] == halves[1][0], halves
    a, b = [t[1] for t in halves]
    whole = (a if a[-1] == leaves else a[::-1]) + (b if b[0] == leaves else b[::-1])[1:]
    k = min(range(len(whole) - 1), key=lambda k: abs(math.dist(whole[k], toe) + math.dist(toe, whole[k + 1]) - math.dist(whole[k], whole[k + 1])))
    halves[0][1], halves[1][1] = whole[:k + 1] + [toe], [toe] + whole[k + 1:]
    out = bytearray()
    for f, line in tracks:
        out += struct.pack('<HHii', f, len(line), *line[0])
        for (x, z), (u, v) in zip(line, line[1:]): out += struct.pack('<hh', u - x, v - z)
    before = SIDINGS.stat().st_size
    SIDINGS.write_bytes(out)
    print('sidings', before, len(out))

    rows = json.loads(gzip.decompress(YARDS.read_bytes()))
    gone = 0
    line = [[v / 10 for v in p] for p in was]
    for key, cell in rows.items():
        keep = []
        for r in cell:
            mid = [(r[0] + r[2]) / 2, (r[1] + r[3]) / 2]
            way = math.atan2(r[3] - r[1], r[2] - r[0])
            hit = any(on(mid, a, b, 0.12) is not None and abs(math.sin(way - math.atan2(b[1] - a[1], b[0] - a[0]))) < 0.05 for a, b in zip(line, line[1:]))
            gone += hit
            t = on(CURVE[0], r[:2], r[2:], 0.12)
            if hit: continue
            keep += [r] if t is None else [[*r[:2], *map(float, CURVE[0])], [*map(float, CURVE[0]), *r[2:]]]
        rows[key] = keep
    metres = [[v / 10 for v in p] for p in new]
    for a, b in zip(metres, metres[1:]):
        rows['%d,%d' % (math.floor((a[0] + b[0]) / 500), math.floor((a[1] + b[1]) / 500))].append([*a, *b])
    before = YARDS.stat().st_size
    YARDS.write_bytes(gzip.compress(json.dumps(rows, separators=(',', ':')).encode(), mtime=0))
    print('yards', gone, 'rows out,', len(metres) - 1, 'in;', before, YARDS.stat().st_size)

if __name__ == '__main__': patch()
