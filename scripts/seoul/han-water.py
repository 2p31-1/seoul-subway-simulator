"""Build the Han, Jangam and Yeongjong water layers from the Korea OSM extract.

python scripts/seoul/han-water.py .cache/korea.osm.pbf
Requires osmium and shapely >= 2. Shore coordinates use satellite.py metres.
"""
import gzip
import json
from pathlib import Path
import sys

import osmium
import shapely as geo

# Relations include inner rings at Bamseom, Seonyudo and the channel
# separating Yeouido from the south bank. Clip outside the city approaches.
han = (152336, 3769500)
tancheon = 9035438
stream = 16259781
relations = (*han, tancheon, stream)
coasts = (22783407, 562867966, 842121669, 871154016)
keep = osmium.filter.IdFilter(relations)
areas = (osmium.FileProcessor(sys.argv[1]).with_areas(keep)
         .with_filter(osmium.filter.EntityFilter(osmium.osm.AREA | osmium.osm.WAY))
         .with_filter(osmium.filter.IdFilter([2*n+1 for n in relations] + list(coasts))))
factory = osmium.geom.WKBFactory()
source = {}
shores = []


def project(shape):
    return geo.transform(shape, lambda xy: (xy-[126.978, 37.566])*[88400, -110990])


for area in areas:
    if area.is_way():
        if area.id in coasts:
            shores.append(project(geo.from_wkb(factory.create_linestring(area))))
    elif area.orig_id() in relations:
        source[area.orig_id()] = project(geo.from_wkb(factory.create_multipolygon(area)))


def rings(geometry, tolerance, addition=None):
    polygons = []
    outline = geometry.simplify(tolerance)
    # Keep the vertex selection along the rest of the river unchanged.
    if addition is not None:
        outline = geo.union(outline, addition.simplify(tolerance))
    for polygon in geo.get_parts(outline):
        if polygon.area < 250:
            continue
        polygons.append([[[round(x, 1), round(z, 1)] for x, z in ring.coords[:-1]]
                         for ring in (polygon.exterior, *polygon.interiors)])
    return polygons


def channel(shape, window, apron, addition=None, joined=None):
    outline = geo.intersection(shape, window if hasattr(window, 'geom_type') else geo.box(*window))
    # Keep the water slightly under the sloping bank. The terrain mesh
    # intersects this apron at the original shoreline between 32 m vertices.
    surface = rings(outline.buffer(apron), 2.5, addition.buffer(apron) if addition is not None else None)
    if joined:
        # Both sheets lie at the same level where they meet. Cut the overlap.
        other = geo.union_all([geo.Polygon(p[0], p[1:]) for p in joined['surface']])
        sheet = geo.union_all([geo.Polygon(p[0], p[1:]) for p in surface])
        surface = rings(geo.difference(sheet, other), 0)
    return dict(banks=rings(outline, 1.6, addition), surface=surface)


# Join the mouths at Cheongdam and Seoul Forest so the water material
# continues across their confluence with the Han.
mouths = [geo.intersection(source[tancheon], geo.box(7500, 4900, 8900, 7550)),
          geo.intersection(source[stream], geo.box(3800, 500, 6700, 3100))]
# The mapped north bank follows the *outside* of Dumo Bridge. Two runs
# of piers actually stand in the Han (https://ipbg1.tistory.com/6882402).
# Estimate the hidden edge from the visible revetment, the OSM bike path
# and pier positions. Retain the exposed spit between them, and the dry
# terrace around Oksu Pier. Coordinates are metres, not survey points.
dumo = [
    geo.Polygon([(2840, 4089), (2867, 4050), (2902, 4012), (2940, 3984),
                 (2972, 3957), (3003, 3927), (3040, 3905), (3078, 3868), (3085, 4090)]),
    geo.Polygon([(3113, 3797), (3119, 3750), (3138, 3671), (3153, 3629),
                 (3217, 3503), (3235, 3456), (3264, 3400), (3308, 3308),
                 (3358, 3215), (3383, 3168), (3404, 3138), (3422, 3120),
                 (3441, 3110), (3472, 3093), (3472, 3797)])]
# Select the connected water around the suspension span, preserving the
# two islands. Ke already renders a sea plane, so only store the coastline.
window = geo.box(-35700, 1340, -33450, 3100)
edges = geo.union_all([window.boundary, geo.intersection(geo.union_all(shores), window)])
sea, = (p for p in geo.polygonize([edges]).geoms if p.contains(geo.Point(-34900, 2307)))
if len(shores) != len(coasts) or len(sea.interiors) != 2:
    raise ValueError('Incomplete Yeongjong coastline')
river = channel(geo.union_all([source[k] for k in han] + mouths), (-24800, -14336, 25200, 9100), 14, geo.union_all(dumo))
# Jungnangcheon runs from Jangam to Seoul Forest. Its banks start 100 m
# inside the Han outline, so neither bed rises along the seam at x = 6700.
valley = geo.union(geo.box(5900, -16384, 9100, -1000), geo.box(6600, -1100, 9100, 2400))
data = dict(han=river,
            jangam=channel(source[stream], valley, 13, joined=river),
            tidal=dict(banks=rings(sea, 1.6), surface=[]))
payload = json.dumps(data, separators=(',', ':')).encode()
out = Path('native/assets/data/seoul-han-water.bin')
out.write_bytes(gzip.compress(payload, mtime=0))
print(len(source), 'relations,', out.stat().st_size, 'bytes')
