"""Fill dense low-rise blocks that audit-voids.py leaves open.

python scripts/seoul/roof-lots.py Kc Kf KfG            report only
python scripts/seoul/roof-lots.py Kc Kf KfG --write    append to seoul-infill.bin
python scripts/seoul/roof-lots.py K3 K4 --stations --write
At 3 m resolution the roofs of a whole block merge into one patch of the
GlobalBuildingMap and have no separate centres. Line up estimated lots along
the OSM streets and keep those whose footprint is mostly roof on that map.
Every veto of audit-voids.py still applies. Same inputs, run from the root.
Run it after audit-voids.py --write, which replaces the whole layer.
With --stations the lots surround underground stations instead of surface
tracks. They keep off the street entrances. The first row along a wide road
is a shop building of three to nine storeys, the rest have two to five.
Outlines of the map that the scene does not have yet come before any lot.
"""
import argparse
from collections import Counter
import importlib.util
import json
import math
from pathlib import Path
import random
import re
import subprocess

import numpy as np
import rasterio
import shapely as geo

spec = importlib.util.spec_from_file_location('voids', Path(__file__).with_name('audit-voids.py'))
voids = importlib.util.module_from_spec(spec)
spec.loader.exec_module(voids)
REACH = 170
HALL, AROUND, ENTRANCE = 100, 260, 12
ROOF, ROOF_SHOP = .72, .6
# Roads at least this wide in the scene are lined with shop buildings. Storeys
# follow the buildings with a surveyed height that are not apartments: 18 m in
# the middle along such roads (642 buildings) and 11-12 m behind (8,223).
WIDE = 14
SHOPS, HOUSES = (3, 4, 5, 5, 6, 7, 9), (2, 2, 3, 3, 3, 4, 4, 5)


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


def frontage(p, q, roads, widths):
    """Width of the carriageway drawn along p-q and of the whole road."""
    ux, uz = q.x-p.x, q.y-p.y
    size = math.hypot(ux, uz) or 1
    own = whole = 0
    for i in roads.query(p, 'dwithin', distance=18):
        (a, b), (c, d) = roads.geometries[i].coords
        if abs(ux*(d-b)-uz*(c-a)) > .2*size*math.hypot(c-a, d-b):
            continue
        off = roads.geometries[i].distance(p)
        if off <= 3:
            own = max(own, 2*widths[i])
        elif off >= 7:
            whole = max(whole, 2*widths[i])
    return own, own and own+whole


def lots(streets, tracks, reach, roads=None, widths=None):
    """Two rows of lots on both sides of every street close to a track."""
    paths = streets.geometries[np.unique(streets.query(tracks.geometries, 'dwithin', distance=reach)[0:2][1])]
    for path in paths:
        length = path.length
        if length < 14:
            continue
        x, z = path.coords[0]
        rng = random.Random(round(x)*7919 ^ round(z)*104729)
        for side in (-1, 1):
            d = 2+rng.random()*4
            while d < length-6:
                own, whole = frontage(path.interpolate(d), path.interpolate(min(length, d+9)), roads, widths) if roads else (0, 0)
                shop = whole >= WIDE
                w = rng.randint(13, 20) if shop else rng.randint(9, 13)
                if d+w > length:
                    break
                p, q = path.interpolate(d), path.interpolate(d+w)
                chord = math.hypot(q.x-p.x, q.y-p.y)
                if chord > w*.93:
                    ux, uz = (q.x-p.x)/chord, (q.y-p.y)/chord
                    back = own/2+4.5 if shop else 4.2
                    # The wall of a wide road is not known to the metre.
                    for n in range(5 if shop else 2):
                        front = shop and n < 4
                        l = rng.randint(10, 14) if front else rng.randint(9, 12)
                        h = 0
                        if roads:
                            h = rng.choice(SHOPS)*3.6+1 if front else rng.choice(HOUSES)*3
                        off = side*(back+l/2)
                        yield [round((p.x+q.x)/2-uz*off), round((p.y+q.y)/2+ux*off), w, l, round(math.atan2(uz, ux)*1000), round(h), 0, 0]
                        back += 2 if front and n < 3 else l+2
                d += w+rng.choice((2, 2, 3, 5))


def stations(lines):
    """The platform axis of every underground station, for both directions."""
    code = """
    import db from './native/assets/data/seoul.json' with {type:'json'}
    import {Course} from './src/course.ts'
    import {departure} from './src/seoul/network.ts'
    const out={}
    for(const key of LINES){
      const {plan,tracks}=departure(db,key,0,1),c=new Course(plan.line,1,tracks)
      out[key]=c.stations.filter(s=>c.tunnel(s.d)).map(s=>[-HALL,0,HALL].map(o=>{
        const p=c.frame(Math.max(0,Math.min(c.length,s.d+o)));return [p.x,p.z]}))
    }
    console.log(JSON.stringify(out))
    """.replace('LINES', json.dumps(lines)).replace('HALL', str(HALL))
    rows = json.loads(subprocess.check_output(['node', '--input-type=module', '-e', code]))
    return {k: [geo.LineString(p) for p in v] for k, v in rows.items()}


def entrances():
    """Entrances and lift towers on the pavement."""
    source = json.loads(Path('native/metal/src/port/data/subway-entrances.json').read_text())
    lifts = Path('src/scene/stations/street-lifts.ts').read_text()
    places = [(e['x'], e['z']) for e in source]
    places += [(float(x), float(z)) for x, z in re.findall(r"station:'[^']+',x:(-?[\d.]+),z:(-?[\d.]+)", lifts)]
    return geo.STRtree(geo.points(places))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('lines', nargs='+')
    parser.add_argument('--stations', action='store_true')
    parser.add_argument('--osm', default='.cache/korea.osm.pbf')
    parser.add_argument('--mask', default='.cache/geo/GBM_v1_e125_n40_e130_n35.tif')
    parser.add_argument('--write', action='store_true')
    parser.add_argument('--report', type=Path)
    args = parser.parse_args()
    every, reserved = voids.courses()
    mine = stations(args.lines) if args.stations else {k: v for k, v in every.items() if k.split('/')[0] in args.lines}
    reach = AROUND if args.stations else REACH
    _, near, tiles = voids.grid(mine)
    # Other lines need the same clearance even where only these are filled.
    tracks = geo.STRtree([p for paths in every.values() for p in paths])
    before = voids.read('infill')
    if args.stations:
        # Entrances mapped later may stand where an older lot was guessed.
        clear = ~voids.matched(entrances(), voids.footprints(before), 4)
        before = [r for r, k in zip(before, clear) if k]
    _, streets, widths, yards = voids.scene_indexes(tiles, reserved)
    blocks = [r for r in voids.read('buildings')+reserved+before if (r[0]//voids.OUTER, r[1]//voids.OUTER) in tiles]
    buildings = geo.STRtree(voids.footprints(blocks))
    features, mapped = voids.osm_map(args.osm, tiles, buildings)
    rows = list(lots(features['street'], near, reach, *((streets, widths) if args.stations else ())))
    # Shop buildings take their place first.
    rows.sort(key=lambda r: not (args.stations and r[2] >= 13 and r[5] > 10))
    boxes = voids.footprints(rows)
    keep = (roof_share(args.mask, boxes) >= np.where([r[2] >= 13 for r in rows], ROOF_SHOP, ROOF)) & voids.matched(near, geo.centroid(boxes), reach)
    keep &= ~voids.matched(features['building'], boxes, 1)
    if args.stations:
        keep &= ~voids.matched(entrances(), boxes, ENTRANCE) & ~voids.matched(tracks, boxes, voids.INNER)
        near_stations, surface = near, tracks
        # The street above the platforms keeps its own width.
        tracks, voids.INNER = near, 0
    rows = [r for r, k in zip(rows, keep) if k]
    voids.log('lots on mapped roofs', len(rows), 'of', len(keep))
    if args.stations:
        known = [r for r in (voids.osm_row(*m) for m in mapped) if r]
        boxes = voids.footprints(known)
        keep = voids.matched(near_stations, geo.centroid(boxes), reach) & ~voids.matched(entrances(), boxes, 4) & ~voids.matched(surface, boxes, voids.CLEAR)
        known = [r for r, k in zip(known, keep) if k]
        voids.log('mapped outlines', len(known))
        rows = known+rows
    rows, _ = voids.select(rows, ['lot']*len(rows), tracks, buildings, streets, widths, yards, features)
    taken = {tuple(r[:2]) for r in blocks}
    rows = [r for r in rows if tuple(r[:2]) not in taken]
    centers = geo.STRtree(geo.points([r[:2] for r in rows]))
    print(json.dumps(dict(added=len(rows), perLine={k: len(np.unique(centers.query(np.array(v, object), 'dwithin', distance=reach)[1])) for k, v in mine.items()})))
    if args.report:
        args.report.write_text(json.dumps(rows))
    if args.write:
        voids.write_rows(before+rows)


if __name__ == '__main__':
    main()
