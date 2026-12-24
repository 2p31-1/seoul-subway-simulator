"""Audit apparent gaps along both surface tracks. Run from the repository root.

python scripts/seoul/audit-voids.py --report .cache/voids.json
python scripts/seoul/audit-voids.py --check-map .cache/voids.json
python scripts/seoul/audit-voids.py --write
Uses the inputs of buildings.py, satellite.py cover and shopfronts.py, plus
the distributed scene and the GlobalBuildingMap ASIAEAST tile
GBM_v1_e125_n40_e130_n35.tif in .cache/geo (doi:10.14459/2024MP1764505.002).
Install scipy alongside the dependencies in scripts/seoul/README.md.
Only --write changes native/assets/data. A 40 m grid
samples the gaps. Individual buildings are tested independently of that grid.
"""
import argparse
from collections import Counter, defaultdict
import csv
import gzip
import io
import json
import math
from pathlib import Path
import random
import re
import subprocess
import sys
import time
import zipfile

import numpy as np
import osmium
from PIL import Image
import rasterio
from scipy import ndimage
import requests
import shapely as geo

DATA = Path('native/assets/data')
STEP = 40
INNER, OUTER = 30, 400
CLEAR = 25


def log(*args):
    print(*args, file=sys.stderr, flush=True)


def read(name):
    with gzip.open(DATA / f'seoul-{name}.bin') as src:
        return json.load(src)


def courses():
    # Use the same alignments, tunnel mouths, station offsets and K9X splice
    # as the driver. Also reserve the game's existing Jeongok settlement.
    code = """
    import {readFileSync} from 'node:fs'
    import {gunzipSync} from 'node:zlib'
    import db from './native/assets/data/seoul.json' with {type:'json'}
    import {Course} from './src/course.ts'
    import {departure,routes} from './src/seoul/network.ts'
    import {decodeCover} from './src/seoul/cover.ts'
    import {jeongokLots} from './src/scene/farmland.ts'
    const read=name=>gunzipSync(readFileSync('native/assets/data/seoul-'+name+'.bin'))
    const lots=jeongokLots(decodeCover(Uint8Array.from(read('cover')).buffer),JSON.parse(read('streets'))[0])
    const lines={}
    for (const key of Object.keys(routes)) for (const dir of [1,-1]) {
      const {plan,tracks}=departure(db,key,0,dir)
      const c=new Course(plan.line,dir,tracks), chunks=lines[key+'/'+dir]=[]
      for (const [i,[start,tunnel]] of c.track.zones.entries()) {
        const end=c.track.zones[i+1]?.[0]??c.length
        if (tunnel||end<=start) continue
        for(let a=start;a<end;a+=160){
          const path=[]
          for(let d=a;;d+=10){
            const p=c.frame(Math.min(d,end))
            path.push([p.x,p.z])
            if(d>=end||d>=a+160)break
          }
          chunks.push(path)
        }
      }
    }
    console.log(JSON.stringify({lines,lots}))
    """
    scene = json.loads(subprocess.check_output(['node', '--input-type=module', '-e', code]))
    lines = {key: [geo.LineString(p) for p in parts] for key, parts in scene['lines'].items()}
    return lines, scene['lots']


def cells(points, size):
    return {tuple(p) for p in np.floor_divide(points, size).astype(int)}


def expand(tiles, n):
    return {(x+i, z+j) for x, z in tiles for i in range(-n, n+1) for j in range(-n, n+1)}


def grid(lines):
    """Unique world cells. Adjacent tracks, branches and shared trunks overlap."""
    tracks = geo.STRtree([path for paths in lines.values() for path in paths])
    corridor = cells(geo.get_coordinates(tracks.geometries), OUTER)
    offsets = np.arange(STEP//2, OUTER, STEP)
    local = np.stack(np.meshgrid(offsets, offsets), axis=-1).reshape(-1, 2)
    origins = np.array(sorted(expand(corridor, 1))) * OUTER
    points = geo.points((origins[:, None] + local).reshape(-1, 2))
    (idx, _), dist = tracks.query_nearest(points, max_distance=OUTER, return_distance=True, all_matches=False)
    points = points[idx[(dist >= INNER) & (dist <= OUTER)]]
    log(len(lines), 'directions,', len(points), 'unique corridor samples')
    return points, tracks, expand(corridor, 2)


def footprints(rows):
    """The oriented rectangles or explicit outlines used by SeoulBlocks."""
    x, z, w, l, yaw = np.array([r[:5] for r in rows], float).T
    mid = x + 1j*z
    a = np.exp(.001j*yaw)*.5
    u, v = a*w, a*l*1j
    pts = mid[:, None]+np.stack((-u-v, u-v, u+v, -u+v), axis=1)
    polygons = geo.polygons(np.stack((pts.real, pts.imag), axis=2))
    for i, row in enumerate(rows):
        if len(row) > 9:
            polygons[i] = geo.Polygon(np.reshape(row[9], (-1, 2)) + row[:2])
    return polygons


def matched(tree, geometries, radius):
    mask = np.zeros(len(geometries), bool)
    mask[tree.query(geometries, 'dwithin', distance=radius)[0]] = True
    return mask


def distance(tree, geometries):
    return geo.distance(geometries, tree.geometries[tree.nearest(geometries)])


def scene_indexes(tiles, lots):
    roads, distant = read('streets')
    def edges(source):
        return np.array([row[:5] for rows in source.values() for row in rows
                         if (row[0]//OUTER, row[1]//OUTER) in tiles])
    e = edges(roads)
    widths = e[:, 4]/2
    streets = geo.STRtree(geo.linestrings(e[:, :4].reshape(-1, 2, 2)))
    yards = geo.STRtree(geo.linestrings(edges(read('yards'))[:, :4].reshape(-1, 2, 2)))
    blocks = read('buildings')+lots+[r for group in distant.values() for r in group]
    buildings = geo.STRtree(footprints([r for r in blocks if (r[0]//OUTER, r[1]//OUTER) in tiles]))
    return buildings, streets, widths, yards


def on_road(streets, widths, geometries, margin):
    # Nearest centreline is insufficient at crossings with unequal lane counts.
    i, j = streets.query(geometries, 'dwithin', distance=widths.max()+margin)
    mask = np.zeros(len(geometries), bool)
    mask[i[geo.distance(geometries[i], streets.geometries[j]) <= widths[j]+margin]] = True
    return mask


def protective_area(tags):
    land, nature, play = tags.get('landuse'), tags.get('natural'), tags.get('leisure')
    if nature in ('water', 'wetland') or tags.get('waterway') == 'riverbank':
        return 'water'
    if land == 'railway' or tags.get('railway') in ('platform', 'station', 'yard'):
        return 'rail'
    if play in ('park', 'pitch', 'playground', 'garden', 'golf_course', 'sports_centre', 'stadium') or land in ('cemetery', 'recreation_ground'):
        return 'park'
    if land in ('forest', 'meadow', 'grass') or nature in ('wood', 'grassland', 'scrub'):
        return 'green'
    if land in ('farmland', 'orchard', 'farmyard', 'allotments', 'greenhouse_horticulture'):
        return 'farm'
    if tags.get('amenity') in ('parking', 'bus_station') or tags.get('aeroway'):
        return 'transport'
    if land in ('construction', 'brownfield', 'quarry', 'military'):
        return 'reserved'


def projected(coords):
    return (coords - [126.978, 37.566]) * [88400, -110990]


def surface_way(tags):
    if tags.get('tunnel', 'no') != 'no' or tags.get('location') == 'underground':
        return
    if tags.get('railway') in ('rail', 'tram', 'light_rail', 'subway', 'monorail', 'narrow_gauge'):
        return 'track'
    if tags.get('waterway') in ('stream', 'canal', 'river', 'ditch'):
        return 'stream'
    if tags.get('highway') in ('service', 'residential', 'living_street', 'unclassified',
                                'pedestrian', 'tertiary', 'secondary', 'primary', 'trunk', 'motorway'):
        return 'street'


# The game omits some small streets, sidings and drainage channels. Use
# their centre lines as additional vetoes even when no mesh is rendered.
MARGINS = {'track':6, 'stream':4, 'street':2.5}


def numeric(value):
    try:
        return float(value.strip('m '))
    except ValueError:
        return 0


def osm_map(path, tiles, buildings):
    """Handle holes and multipolygon relations, including untagged outer ways."""
    features = defaultdict(list)
    candidates = []
    factory = osmium.geom.WKBFactory()
    keys = ('building', 'landuse', 'natural', 'leisure', 'waterway', 'railway', 'amenity', 'aeroway')
    source = osmium.FileProcessor(path).with_locations().with_areas(osmium.filter.KeyFilter(*keys))
    source = source.with_filter(osmium.filter.EntityFilter(osmium.osm.AREA | osmium.osm.WAY))
    source = source.with_filter(osmium.filter.KeyFilter(*keys, 'highway'))
    for obj in source:
        tags = obj.tags
        if obj.is_way():
            group = surface_way(tags)
            if not group or len(obj.nodes) < 2:
                continue
            p = obj.nodes[0]
            if not p.location.valid() or ((p.lon-126.978)*88400//OUTER, (37.566-p.lat)*110990//OUTER) not in tiles:
                continue
            try:
                features[group].append(geo.transform(geo.from_wkb(factory.create_linestring(obj)), projected))
            except (RuntimeError, geo.errors.GEOSException):
                continue
            continue
        kind = tags.get('building')
        group = 'building' if kind else protective_area(tags)
        if not group:
            continue
        outer = next(iter(obj.outer_rings()), None)
        if not outer:
            continue
        if kind or len(outer) < 32:
            p = outer[0]
            if ((p.lon-126.978)*88400//OUTER, (37.566-p.lat)*110990//OUTER) not in tiles:
                continue
        try:
            shape = geo.transform(geo.from_wkb(factory.create_multipolygon(obj)), projected)
        except (RuntimeError, geo.errors.GEOSException):
            continue
        for part in shape.geoms:
            if not part.is_valid:
                continue
            features[group].append(part)
            if not kind or kind in ('no', 'roof', 'construction', 'underground', 'ruins', 'greenhouse',
                                    'train_station', 'station', 'bridge', 'carport', 'parking', 'stadium',
                                    'container', 'storage_tank'):
                continue
            if tags.get('location') == 'underground' or tags.get('ruins') or part.interiors or part.area < 36:
                continue
            if len(buildings.query(part, 'intersects')):
                continue
            ident = ('w' if obj.from_way() else 'r')+str(obj.orig_id())
            candidates.append((part, ident, kind, numeric(tags.get('height', '0')), numeric(tags.get('building:levels', '0'))))
    log('OSM features', {k:len(v) for k, v in features.items()}, 'outside existing blocks', len(candidates))
    return {k:geo.STRtree(v) for k,v in features.items()}, candidates


def business_points(path, tiles):
    """One ground address per building ID, omitting all tenant information."""
    groups = {}
    with zipfile.ZipFile(path) as archive:
        for name in sorted(archive.namelist()):
            if not re.search(r'_(서울|인천|경기|충남|강원)_\d+\.csv$', name):
                continue
            with io.TextIOWrapper(archive.open(name), encoding='utf-8-sig', newline='') as f:
                rows = csv.reader(f)
                keys = next(rows)
                number, floor, lon, lat = map(keys.index, ('건물관리번호', '층정보', '경도', '위도'))
                for row in rows:
                    if not row[number] or not row[lon] or not row[lat] or row[floor] and not row[floor].isdigit():
                        continue
                    x, z = round((float(row[lon])-126.978)*88400), round((37.566-float(row[lat]))*110990)
                    if (x//OUTER,z//OUTER) not in tiles:
                        continue
                    record = groups.setdefault(row[number], [x,z,0,0])
                    record[2] += 1
                    record[3] = max(record[3], int(row[floor] or 0))
    return np.array(sorted(groups.values()))


def imagery(xz):
    """Read original WorldCover classes and July 2025 Sentinel-2 RGB."""
    cover = np.zeros(len(xz), np.uint8)
    rgb = np.zeros((len(xz),3), float)
    buckets = defaultdict(list)
    for n, (i, j) in enumerate(np.floor_divide(xz, 4096).astype(int)):
        buckets[i,j].append(n)
    with rasterio.open('.cache/geo/worldcover.tif') as src:
        for (i, j), idx in buckets.items():
            x, z = xz[idx].T
            u, v = ~src.transform * (126.978+x/88400, 37.566-z/110990)
            u, v = u.astype(int), v.astype(int)
            a, b = u.min(), v.min()
            crop = src.read(1, window=rasterio.windows.Window(a, b, u.max()-a+1, v.max()-b+1))
            cover[idx] = crop[v-b,u-a]
            # One-texel apron around each 384 x 384 tile.
            img = np.asarray(Image.open(DATA / 'satellite' / f'{i}_{j}.webp'))
            p, q = ((xz[idx]%4096)*384/4096).astype(int).T+1
            rgb[idx] = img[q,p]
    r, g, b = rgb.T
    # Colour is a veto for dark or green sites, never proof of a roof.
    paved = (r > 64) & (g < r*1.17) & (g < b*1.20) & (rgb.min(axis=1) < 236)
    return cover, paved


def roof_peaks(image, bounds, world):
    # At 3 m resolution, several adjacent roofs can form one blob. Use
    # local maxima of the distance to a non-building pixel as conservative
    # centres. Collapse plateaus and never treat a whole block as one roof.
    dist = ndimage.distance_transform_edt(image)
    peaks = (dist >= 3) & (dist == ndimage.maximum_filter(dist, size=7))
    labels, count = ndimage.label(peaks, structure=np.ones((3,3)))
    if not count:
        return
    x0, z0, x1, z1 = bounds
    for v,u in ndimage.center_of_mass(peaks, labels, np.arange(1,count+1)):
        z, x = round(v), round(u)
        if not peaks[z,x]:
            continue
        cx, cz = world(x+.5, z+.5)
        if x0 <= cx < x1 and z0 <= cz < z1:
            # A 3 m Web Mercator pixel is about 2.38 m on the ground here.
            radius = dist[z,x]*2.38
            if radius <= 24:
                yield round(cx), round(cz), radius


def roof_sites(path, tracks):
    # GlobalBuildingMap, Zhu et al., CC BY 4.0. The GeoTIFF is in Web
    # Mercator, stored one scanline per strip. Read each latitude band
    # once. Never materialise the 40 billion pixel continental tile.
    size, pad = 1200, 48
    tiles = defaultdict(list)
    for a,b in expand(cells(geo.get_coordinates(tracks.geometries), size), 1):
        tiles[b].append(a)
    with rasterio.Env(GDAL_CACHEMAX=32*1024*1024), rasterio.open(path) as src:
        def pixel(x,z):
            lon, lat = math.radians(126.978+x/88400), math.radians(37.566-z/110990)
            i,j = ~src.transform * (6378137*lon, 6378137*math.asinh(math.tan(lat)))
            return round(i), round(j)
        def world(i,j):
            e,n = src.transform * (i,j)
            return ((math.degrees(e/6378137)-126.978)*88400,
                    (37.566-math.degrees(math.atan(math.sinh(n/6378137))))*110990)
        for b, columns in sorted(tiles.items()):
            z = b*size
            left, top = pixel(min(columns)*size-pad, z-pad)
            right, bottom = pixel((max(columns)+1)*size+pad, z+size+pad)
            band = src.read(1, window=rasterio.windows.Window(left, top, right-left, bottom-top))
            for a in sorted(columns):
                x = a*size
                i, _ = pixel(x-pad, z)
                j, _ = pixel(x+size+pad, z)
                image = band[:,i-left:j-left] > 0
                if not image.any():
                    continue
                yield from roof_peaks(image, (x,z,x+size,z+size), lambda u,v:world(i+u, top+v))


def street_bearings(roads, points, radius):
    (i,j), dist = roads.query_nearest(points, max_distance=radius, return_distance=True, all_matches=False)
    paths = roads.geometries[j]
    along = geo.line_locate_point(paths, points[i])
    first = geo.line_interpolate_point(paths, np.maximum(0, along-5))
    last = geo.line_interpolate_point(paths, along+5)
    angles = np.arctan2(geo.get_y(last)-geo.get_y(first), geo.get_x(last)-geo.get_x(first))
    return zip(i, angles, dist)


def osm_row(part, ident, kind, height, floors):
    rect = part.minimum_rotated_rectangle
    (x,z), (u,v), (a,b) = list(rect.exterior.coords)[:3]
    w, l = round(math.hypot(u-x,v-z)), round(math.hypot(a-u,b-v))
    if min(w,l) < 4 or max(w,l) > 190 or part.area < w*l*.74:
        return
    angle = round(math.atan2(v-z,u-x)*1000)
    level = round(floors) if 1 <= floors <= 100 else 0
    use = 1 if kind in ('apartments', 'dormitory') else 2 if kind in ('commercial', 'office', 'hotel') else 3 if kind in ('factory', 'industrial', 'warehouse', 'hangar', 'shed', 'barn') else 0
    h = round(height) if 2.4 <= height <= 400 and (not level or 2.1 <= height/level <= 6.2) else 0
    h = h or round(level * (3.9 if use == 2 else 3.1))
    if not h and w*l < 85:
        h = 4 if use != 3 else 5
    return [round((x+a)/2),round((z+b)/2),w,l,angle,h,use,level]


def frontage_row(group, yaw):
    x, z, count, floor = map(int, group)
    # The address is a point. Estimate a small block from the lower fifth
    # of mapped OSM spans at similar sites. 68,986 registered addresses were
    # within 4 m of an existing centre in December 2026. Cap the largest
    # group, where a shared address could denote a whole shopping complex.
    width, depth, low = ((9,12,2) if count <= 2 else (9,13,3) if count <= 4
                         else (10,15,3) if count <= 8 else (12,20,4))
    levels = max(floor, low)
    return [x,z,width,depth,round(yaw*1000),round(3.5*levels),0,levels]


def select(rows, refs, tracks, buildings, streets, widths, yards, features):
    if not rows:
        return [], []
    xz = np.array([row[:2] for row in rows])
    centers = geo.points(xz)
    boxes = footprints(rows)
    dist = distance(tracks, centers)
    keep = (dist >= INNER) & (dist <= OUTER)
    keep &= ~matched(buildings, boxes, .8)
    keep &= ~matched(tracks, boxes, 20)
    keep &= ~matched(yards, boxes, 6)
    keep &= ~on_road(streets, widths, boxes, 1.5)
    for key, tree in features.items():
        if key != 'building':
            keep &= ~matched(tree, boxes, MARGINS.get(key, 1))
    # WorldCover urban pixels include roads and yards. Check every proposed
    # site against both the urban class and the later Sentinel-2 observation.
    ids = np.flatnonzero(keep)
    cover, paved = imagery(xz[ids])
    keep[ids] &= (cover == 50) & paved
    with gzip.open(DATA / 'seoul-cover.bin') as f:
        names = json.loads(f.read(int.from_bytes(f.read(4), 'little')))
        raster = {key:f.read(65536) for key in names}
    for i in np.flatnonzero(keep):
        for x,z in [xz[i], *boxes[i].exterior.coords[:-1]]:
            a, b = math.floor(x/4096), math.floor(z/4096)
            if raster[f'{a},{b}'][int(z%4096//16)*256+int(x%4096//16)]:
                keep[i] = False
                break
    # Prefer mapped walls to inferred blocks. A second pass uses rounded
    # coordinates, so even quantisation cannot make two additions overlap.
    ids = np.flatnonzero(keep)
    near = geo.STRtree(boxes[ids])
    used = set()
    out, sources = [], []
    for j, i in enumerate(ids):
        if j in used:
            continue
        used.update(near.query(boxes[i], 'dwithin', distance=1))
        out.append(rows[i])
        sources.append(refs[i])
    return out, sources


def additions(candidates, businesses, tracks, buildings, streets, widths, yards, features, mask):
    rows, refs = [], []
    for element in candidates:
        row = osm_row(*element)
        if row:
            rows.append(row)
            refs.append(element[1])
    log('OSM eligible', len(rows))
    # Never substitute a guessed rectangle for any OSM outline or extend
    # an existing block using address points falling just outside its walls.
    points = geo.points(businesses[:, :2])
    ids = np.flatnonzero((businesses[:,3] <= 8) & ((businesses[:,2] >= 2) | (businesses[:,3] > 0)))
    ids = ids[~matched(features['building'], points[ids], 12)]
    ids = ids[~matched(buildings, points[ids], 12)]
    # Most local lanes don't survive road mesh thinning. Follow the
    # nearest original street tangent and independently test the game's
    # road width and the unthinned centreline against all four walls.
    roads = features['street']
    for i, yaw, d in street_bearings(roads, points[ids], 30):
        if d >= 8.5:
            rows.append(frontage_row(businesses[ids[i]], yaw))
            refs.append('address')
    log('OSM + registered sites', len(rows))
    roofs = list(roof_sites(mask, tracks))
    if not roofs:
        raise ValueError('Empty GBM tile')
    centers = geo.points([r[:2] for r in roofs])
    # Require corroboration from a nearby registered site and an OSM
    # street. No single-pixel or land-cover-only buildings are inserted.
    close = matched(tracks, centers, OUTER)
    close &= matched(geo.STRtree(points), centers, 100)
    close &= ~matched(buildings, centers, 12)
    close &= ~matched(features['building'], centers, 12)
    ids = np.flatnonzero(close)
    log('GBM peaks', len(roofs), 'at unoccupied sites near businesses', len(ids))
    for i, yaw, d in street_bearings(roads, centers[ids], 30):
        x,z,r = roofs[ids[i]]
        # Keep the corners inside the high-confidence roof core. Alignment
        # follows the street. The existing renderer estimates the height.
        w,l = min(15,round(r)), min(19,round(r*1.2))
        if d > l/2+2.5:
            rows.append([x,z,w,l,round(yaw*1000),0,0,0])
            refs.append('mask')
    return select(rows, refs, tracks, buildings, streets, widths, yards, features)


def classify(points, buildings, streets, widths, yards, features, businesses):
    # Assign one explanation per sample so corridor totals remain additive.
    result = np.full(len(points), 'unknown', dtype=object)
    cover, paved = imagery(geo.get_coordinates(points))
    result[cover == 50] = 'builtUnresolved'
    result[(cover == 50) & ~paved] = 'mixed'
    result[cover == 60] = 'bare'
    result[np.isin(cover, [10,20,30,90])] = 'green'
    result[cover == 40] = 'farm'
    result[cover == 80] = 'water'
    for key in ('reserved', 'farm', 'green', 'park', 'transport', 'rail', 'water'):
        if key in features:
            result[matched(features[key], points, 0)] = key
    for key, label in [('street', 'road'), ('stream', 'water'), ('track', 'rail')]:
        result[matched(features[key], points, MARGINS[key])] = label
    result[on_road(streets, widths, points, 2)] = 'road'
    result[matched(yards, points, 8)] = 'rail'
    result[matched(geo.STRtree(geo.points(businesses[:, :2])), points, 20)] = 'addressNearby'
    result[matched(features['building'], points, 20)] = 'osmNearby'
    result[matched(buildings, points, CLEAR)] = 'existing'
    return result


def summary(lines, points, labels, rows, refs):
    centers = geo.STRtree(geo.points([r[:2] for r in rows]))
    samples = geo.STRtree(points)
    after = matched(geo.STRtree(footprints(rows)), points, CLEAR) & (labels != 'existing')
    per_line = {}
    for name, segments in lines.items():
        route = np.array(segments, dtype=object)
        selection = np.unique(samples.query(route, 'dwithin', distance=OUTER)[1])
        per_line[name] = dict(counts=Counter(labels[selection]), newlyCovered=int(after[selection].sum()),
                              added=len(np.unique(centers.query(route, 'dwithin', distance=OUTER)[1])))
    return dict(step=STEP, clearance=CLEAR, inner=INNER, outer=OUTER, samples=len(labels),
                counts=Counter(labels), newlyCovered=int(after.sum()), directions=per_line,
                added=len(rows), addresses=refs.count('address'), roofs=refs.count('mask'),
                mapped=len(rows)-refs.count('address')-refs.count('mask'))


def check_map(path, limit, category_filter):
    """Independent online spot checks, never a source of exported geometry.

    MOIS road-name map via https://www.arcgis.com/home/item.html?id=b2c7a37bac8d4e40a85435b3f3d96d05
    Count footprints intersecting a 6 m square at an added centre, or a 34 m
    square inscribed in the original 25 m search disc for each apparent gap.
    """
    url = 'https://portal.esrikr.com/arcgis/rest/services/MOIS_KR_Buildings_v2/FeatureServer/0/query'
    report = json.loads(path.read_bytes())
    samples = defaultdict(list)
    for x,z,label in report['gaps']:
        samples[label].append((x,z,17))
    for row, ref in report['buildings']:
        key = {'address':'registeredSite', 'mask':'roofSite'}.get(ref,'mappedSite')
        samples[key].append((*row[:2],3))
    rng = random.Random(202612)
    with requests.Session() as session:
        for category, points in sorted(samples.items()):
            results = Counter()
            group = rng.sample(points, min(limit, len(points)))
            if category_filter and category != category_filter:
                continue
            for x,z,r in group:
                box = (126.978+(x-r)/88400, 37.566-(z+r)/110990,
                       126.978+(x+r)/88400, 37.566-(z-r)/110990)
                params = dict(f='json', geometryType='esriGeometryEnvelope', inSR=4326,
                              geometry=','.join(f'{n:.7f}' for n in box), returnCountOnly='true',
                              spatialRel='esriSpatialRelIntersects')
                response = session.get(url, params=params, timeout=15)
                response.raise_for_status()
                results['occupied' if response.json()['count'] else 'empty'] += 1
                time.sleep(.25)
            print(json.dumps(dict(category=category, **results)), flush=True)


def write_rows(rows):
    path = DATA/'seoul-infill.bin'
    temp = path.with_suffix('.part')
    temp.write_bytes(gzip.compress(json.dumps(rows, separators=(',', ':')).encode(), mtime=0))
    temp.replace(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--osm', default='.cache/korea.osm.pbf')
    parser.add_argument('--businesses', default='.cache/sbiz-20260930.zip')
    parser.add_argument('--mask', default='.cache/geo/GBM_v1_e125_n40_e130_n35.tif')
    parser.add_argument('--report', type=Path)
    parser.add_argument('--check-map', type=Path, help='check a local report against online building counts')
    parser.add_argument('--samples', type=int, default=10, help='spot checks per class')
    parser.add_argument('--category', help='check just one class, for example roofSite')
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    if args.check_map:
        return check_map(args.check_map, args.samples, args.category)
    lines, lots = courses()
    log('surface paths', sum(map(len, lines.values())), 'Jeongok lots', len(lots))
    points, tracks, tiles = grid(lines)
    buildings, streets, widths, yards = scene_indexes(tiles, lots)
    log('scene', len(buildings), 'buildings,', len(streets), 'roads,', len(yards), 'tracks')
    features, candidates = osm_map(args.osm, tiles, buildings)
    businesses = business_points(args.businesses, tiles)
    log('registered sites', len(businesses))
    rows, refs = additions(candidates, businesses, tracks, buildings, streets, widths, yards, features, args.mask)
    labels = classify(points, buildings, streets, widths, yards, features, businesses)
    totals = summary(lines, points, labels, rows, refs)
    print(json.dumps(totals))
    if args.report:
        with args.report.open('w') as f:
            json.dump(dict(summary=totals, buildings=list(zip(rows, refs)),
                           gaps=[[int(x),int(z),label] for (x,z),label in zip(geo.get_coordinates(points), labels)
                                 if label != 'existing']), f, separators=(',', ':'))
    if args.write:
        write_rows(rows)


if __name__ == '__main__':
    main()
