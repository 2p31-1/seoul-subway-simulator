"""Fill dense low-rise blocks that audit-voids.py leaves open.

python scripts/seoul/roof-lots.py Kc Kf KfG            report only
python scripts/seoul/roof-lots.py Kc Kf KfG --write    append to seoul-infill.bin
At 3 m resolution the roofs of a whole block merge into one patch of the
GlobalBuildingMap and have no separate centres. Line up estimated lots along
the OSM streets and keep those whose footprint is mostly roof on that map.
Every veto of audit-voids.py still applies. Same inputs, run from the root.
Run it after audit-voids.py --write, which replaces the whole layer.
"""
import argparse
from collections import Counter
import importlib.util
import json
import math
from pathlib import Path
import random

import numpy as np
import rasterio
import shapely as geo

spec = importlib.util.spec_from_file_location('voids', Path(__file__).with_name('audit-voids.py'))
voids = importlib.util.module_from_spec(spec)
spec.loader.exec_module(voids)
REACH = 170
ROOF = .72


def roof_share(path, boxes):
    """Share of 25 points inside each footprint that the map calls a building."""
    corners = geo.get_coordinates(geo.get_exterior_ring(boxes)).reshape(-1, 5, 2)
    o, u, v = corners[:, 0], corners[:, 1]-corners[:, 0], corners[:, 3]-corners[:, 0]
    out = np.zeros(len(boxes))
    f = np.linspace(.08, .92, 5)
    with rasterio.open(path) as src:
        buckets = {}
        for n, key in enumerate(map(tuple, np.floor_divide(o, 1200).astype(int))):
            buckets.setdefault(key, []).append(n)
        for ids in buckets.values():
            p = o[ids][:, None, None]+u[ids][:, None, None]*f[None, :, None, None]+v[ids][:, None, None]*f[None, None, :, None]
            lon, lat = np.radians(126.978+p[..., 0]/88400), np.radians(37.566-p[..., 1]/110990)
            i, j = ~src.transform * (6378137*lon, 6378137*np.arcsinh(np.tan(lat)))
            i, j = i.astype(int), j.astype(int)
            a, b = i.min(), j.min()
            patch = src.read(1, window=rasterio.windows.Window(a, b, i.max()-a+1, j.max()-b+1)) > 0
            out[ids] = patch[j-b, i-a].mean(axis=(1, 2))
    return out


def lots(streets, tracks):
    """Two rows of lots on both sides of every street close to a track."""
    paths = streets.geometries[np.unique(streets.query(tracks.geometries, 'dwithin', distance=REACH)[0:2][1])]
    for path in paths:
        length = path.length
        if length < 14:
            continue
        x, z = path.coords[0]
        rng = random.Random(round(x)*7919 ^ round(z)*104729)
        for side in (-1, 1):
            d = 2+rng.random()*4
            while d < length-6:
                w = rng.randint(9, 13)
                if d+w > length:
                    break
                p, q = path.interpolate(d), path.interpolate(d+w)
                chord = math.hypot(q.x-p.x, q.y-p.y)
                if chord > w*.93:
                    ux, uz = (q.x-p.x)/chord, (q.y-p.y)/chord
                    back = 4.2
                    for _ in range(2):
                        l = rng.randint(9, 12)
                        off = side*(back+l/2)
                        yield [round((p.x+q.x)/2-uz*off), round((p.y+q.y)/2+ux*off), w, l, round(math.atan2(uz, ux)*1000), 0, 0, 0]
                        back += l+2
                d += w+rng.choice((2, 2, 3, 5))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('lines', nargs='+')
    parser.add_argument('--osm', default='.cache/korea.osm.pbf')
    parser.add_argument('--mask', default='.cache/geo/GBM_v1_e125_n40_e130_n35.tif')
    parser.add_argument('--write', action='store_true')
    parser.add_argument('--report', type=Path)
    args = parser.parse_args()
    every, reserved = voids.courses()
    mine = {k: v for k, v in every.items() if k.split('/')[0] in args.lines}
    _, near, tiles = voids.grid(mine)
    # Other lines need the same clearance even where only these are filled.
    tracks = geo.STRtree([p for paths in every.values() for p in paths])
    before = voids.read('infill')
    _, streets, widths, yards = voids.scene_indexes(tiles, reserved)
    blocks = [r for r in voids.read('buildings')+reserved+before if (r[0]//voids.OUTER, r[1]//voids.OUTER) in tiles]
    buildings = geo.STRtree(voids.footprints(blocks))
    features, _ = voids.osm_map(args.osm, tiles, buildings)
    rows = list(lots(features['street'], near))
    boxes = voids.footprints(rows)
    keep = (roof_share(args.mask, boxes) >= ROOF) & voids.matched(near, geo.centroid(boxes), REACH)
    keep &= ~voids.matched(features['building'], boxes, 1)
    rows = [r for r, k in zip(rows, keep) if k]
    voids.log('lots on mapped roofs', len(rows), 'of', len(keep))
    rows, _ = voids.select(rows, ['lot']*len(rows), tracks, buildings, streets, widths, yards, features)
    taken = {tuple(r[:2]) for r in blocks}
    rows = [r for r in rows if tuple(r[:2]) not in taken]
    centers = geo.STRtree(geo.points([r[:2] for r in rows]))
    print(json.dumps(dict(added=len(rows), perLine={k: len(np.unique(centers.query(np.array(v, object), 'dwithin', distance=REACH)[1])) for k, v in mine.items()})))
    if args.report:
        args.report.write_text(json.dumps(rows))
    if args.write:
        voids.write_rows(before+rows)


if __name__ == '__main__':
    main()
