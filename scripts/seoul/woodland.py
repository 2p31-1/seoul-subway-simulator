"""Check actual grove omissions against Sentinel-2 and OSM before planting.

Run from the repository root with numpy, Pillow, osmium and shapely >= 2
after generating the buildings, infill, streets, cover and satellite layers.
node scripts/seoul/audit-woodland.mjs --before > .cache/gaps.jsonl
python scripts/seoul/woodland.py .cache/korea.osm.pbf .cache/gaps.jsonl native/assets/data/seoul-woodland.bin > .cache/sites.jsonl
node scripts/seoul/audit-woodland.mjs > .cache/remaining.jsonl

Inputs use the same projection and OSM extract as satellite.py and roads.py.
The colour test is a conservative July 2025 visible-light heuristic, not NDVI.
Each site record lists x, z, decision, green votes, OSM wood ID, services,
competing OSM use and count of adjacent tree-cover cells including the site.
"""
from collections import Counter, defaultdict
from functools import lru_cache
import gzip
import json
import math
from pathlib import Path
import sys

import numpy as np
import osmium
from PIL import Image
import shapely as geo


@lru_cache(maxsize=8)
def image(i, j):
    with Image.open(f'native/assets/data/satellite/{i}_{j}.webp') as tile:
        return np.asarray(tile.convert('RGB'), dtype=np.int16)


def evidence(x, z):
    # One-texel apron. Require a green centre and most of the surrounding
    # ~32 m square, to reject field edges, bright grass, water and new roofs.
    tile = image(x // 4096, z // 4096)
    u, v = 1 + x % 4096 * 384 // 4096, 1 + z % 4096 * 384 // 4096
    red, green, blue = tile[v-1:v+2, u-1:u+2].transpose(2, 0, 1)
    woods = (green - red >= 15) & (green - blue >= 16) & (green < 77)
    return int(woods.sum()) if woods[1, 1] else 0


def tree_counts(candidates):
    # Summer paddies can be dark green too. Where OSM has no forest
    # polygon require a majority of tree cover across the surrounding 48 m.
    data = gzip.decompress(Path('native/assets/data/seoul-cover.bin').read_bytes())
    n = int.from_bytes(data[:4], 'little')
    tiles = {k: 4+n+i*65536 for i, k in enumerate(json.loads(data[4:4+n]))}

    def tree(x, z):
        start = tiles.get(f'{x//4096},{z//4096}')
        return start is not None and data[start + z%4096//16*256 + x%4096//16] == 2

    offsets = (-16, 0, 16)
    return {p: sum(tree(p[0]+a, p[1]+b) for a in offsets for b in offsets) for p in candidates}


def blocks():
    for name in ('buildings', 'infill'):
        with gzip.open(f'native/assets/data/seoul-{name}.bin') as file:
            yield from json.load(file)
    with gzip.open('native/assets/data/seoul-streets.bin') as file:
        towers = json.load(file)[1]
    for rows in towers.values():
        yield from rows


def footprints(candidates):
    # Compare the actual rotated rectangles used in the game including
    # large footprints whose centres belong to a different streaming tile.
    cache = defaultdict(list)
    for x, z in candidates:
        cache[x // 250, z // 250].append((x, z))
    blocked = set()
    for x, z, width, length, yaw, *_ in blocks():
        radius = math.hypot(width, length) / 2 + 8
        for i in range(math.floor((x-radius)/250), math.floor((x+radius)/250)+1):
            for j in range(math.floor((z-radius)/250), math.floor((z+radius)/250)+1):
                for a, b in cache.get((i, j), ()):
                    c, s = math.cos(yaw*.001), math.sin(yaw*.001)
                    if abs((a-x)*c+(b-z)*s) <= width/2+8 and abs((b-z)*c-(a-x)*s) <= length/2+8:
                        blocked.add((a, b))
    return blocked


def land_use(source, candidates):
    # Keep multipolygon holes. WorldCover and the visible mosaic can
    # both mistake wooded river edges, orchards or treed parks for forest.
    tags = [('natural', 'wood'), ('landuse', 'forest')]
    for key, values in {
        'natural': 'water wetland beach grassland bare_rock',
        'landuse': 'farmland farmyard orchard vineyard meadow grass cemetery railway industrial construction',
        'leisure': 'pitch golf_course park playground',
        'amenity': 'parking',
        'waterway': 'riverbank',
    }.items():
        tags.extend((key, value) for value in values.split())
    lines = [('waterway', k) for k in ('river', 'stream', 'canal', 'drain', 'ditch')]
    lines += [('railway', k) for k in ('rail', 'light_rail', 'subway', 'tram')]
    lines += [('highway', k) for k in ('service', 'track', 'path', 'footway', 'cycleway', 'residential',
                                        'unclassified', 'tertiary', 'secondary', 'primary', 'trunk', 'motorway')]
    stream = (osmium.FileProcessor(source).with_areas(osmium.filter.TagFilter(*tags))
              .with_filter(osmium.filter.EntityFilter(osmium.osm.AREA | osmium.osm.WAY))
              .with_filter(osmium.filter.TagFilter(*tags, *lines)))
    factory = osmium.geom.WKBFactory()
    points = geo.STRtree(geo.points(candidates))
    wooded, protected = {}, {}
    def project(shape):
        return geo.transform(shape, lambda xy: (xy - [126.978, 37.566]) * [88400, -110990])

    def exclude(shape, distance, reason):
        for k in points.query(shape, predicate='dwithin', distance=distance):
            protected[candidates[k]] = reason

    invalid = 0
    for area in stream:
        if area.is_way():
            # Also check unrendered farm roads, trails and drainage ditches.
            tag = area.tags.get('waterway') or area.tags.get('highway') or area.tags.get('railway')
            if not tag or area.tags.get('tunnel') in ('yes', 'building_passage'):
                continue
            try:
                line = geo.from_wkb(factory.create_linestring(area))
            except RuntimeError:
                continue
            west, south, east, north = line.bounds
            if east < 126 or west > 128.2 or north < 36.6 or south > 38.3:
                continue
            width = 20 if tag in ('primary', 'trunk', 'motorway', 'river') else 11
            exclude(project(line), width, tag + '/w' + str(area.id))
            continue
        if not any(area.tags.get(key) == value for key, value in tags):
            continue
        source_id = ('w' if area.from_way() else 'r') + str(area.orig_id())
        try:
            shape = geo.from_wkb(factory.create_multipolygon(area))
        except RuntimeError:
            # Avoid treating a broken polygon or clipped ring as positive evidence.
            invalid += 1
            coords = [(n.lon, n.lat) for ring in area.outer_rings() for n in ring if n.location.valid()]
            if coords:
                bounds = geo.envelope(geo.multipoints(coords))
                exclude(project(bounds), 8, 'invalid/' + source_id)
            continue
        west, south, east, north = shape.bounds
        if east < 126 or west > 128.2 or north < 36.6 or south > 38.3:
            continue
        polygon = project(shape)
        if area.tags.get('natural') == 'wood' or area.tags.get('landuse') == 'forest':
            for k in points.query(polygon, predicate='contains'):
                wooded[candidates[k]] = source_id
        else:
            tag = next(value for key, value in tags if area.tags.get(key) == value)
            exclude(polygon, 8, tag + '/' + source_id)
    print('invalid OSM areas', invalid, file=sys.stderr)
    return wooded, protected


def main(source, gaps, dest):
    sites = defaultdict(set)
    for line in Path(gaps).read_text().splitlines():
        row = json.loads(line)
        for x, z, d, side in row['gaps']:
            sites[x, z].add(row['key'])
    votes = {p: evidence(*p) for p in sorted(sites, key=lambda p: (p[0]//4096, p[1]//4096))}
    candidates = [p for p in sites if votes[p] >= 6]
    print('unique gaps', len(sites), 'green centre and at least six pixels', len(candidates), file=sys.stderr)
    if not candidates:
        raise ValueError('No green sites in audit')
    buildings = footprints(candidates)
    counts = tree_counts(candidates)
    woods, protected = land_use(source, candidates)
    decisions = Counter()
    tiles = defaultdict(list)
    for x, z in sorted(sites):
        p = (x, z)
        if votes[p] < 6:
            reason = 'insufficient green'
        elif p in buildings:
            reason = 'building'
        elif p in protected:
            reason = 'other mapped use'
        elif p not in woods and (votes[p] < 9 or counts[p] < 5):
            reason = 'uncertain'
        else:
            reason = 'mapped wood' if p in woods else 'continuous green'
            tiles[f'{x//250},{z//250}'].append([x, z])
        decisions[reason] += 1
        print(json.dumps([x, z, reason, votes[p], woods.get(p), sorted(sites[p]), protected.get(p), counts.get(p)]))
    print(decisions, file=sys.stderr)
    payload = json.dumps(tiles, separators=(',', ':')).encode()
    Path(dest).write_bytes(gzip.compress(payload, mtime=0))


if __name__ == '__main__':
    main(*sys.argv[1:])
