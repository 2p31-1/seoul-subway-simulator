"""Map named OSM apartment complexes along Lines 1 and 2 to their brands.

Usage: python scripts/seoul/apartment-sites.py .cache/korea.osm.pbf

Only named `landuse=residential` areas are complexes. The brand comes from
the mapped name alone; an unrecognised name keeps the complex with no brand.
A dong number is attached only to a `building=apartments` footprint whose
centre lies inside that complex. Nothing is guessed from proximity.
Writes native/metal/src/scenery/apartment_sites/data.rs.
"""
import json, math, re, sys
import osmium
from shapely.geometry import Polygon, MultiPolygon
from shapely.ops import unary_union
from shapely.strtree import STRtree

ROUTES = ('K1', 'K1S', 'K1D', 'K1G', 'K2', 'K2S', 'K2D')
OUT = 'native/metal/src/scenery/apartment_sites/data.rs'

# (variant, pattern). The first match in the name is the primary brand; a
# second, different brand is the partner (래미안위브, 자이더샵). Longer and
# more specific names precede the company names they contain.
BRANDS = [
    ('Acro', r'아크로'), ('TheH', r'디에이치|디 에이치'), ('Summit', r'푸르지오\s*써밋|(?<!호반)(?<!호반 )써밋'),
    ('Lel', r'르엘'), ('Trimage', r'트리마제'),
    ('Raemian', r'래미안|레미안'), ('Xi', r'자이(?!언)|\bXi\b'),
    ('Hillstate', r'힐스테이트'), ('Prugio', r'푸르지오'),
    ('EPyeonhan', r'e\s*-?\s*편한세상|이편한세상'), ('IPark', r'아이파크|I-?PARK'),
    ('LotteCastle', r'롯데캐슬'), ('TheSharp', r'더샵|더#'),
    ('Centreville', r'센트레빌'), ('Weve', r'위브'), ('Kkumegreen', r'꿈에그린'),
    ('Forena', r'포레나'), ('SkView', r'SK\s*VIEW|SK\s*뷰|에스케이뷰'),
    ('Harrington', r'[해헤]링턴'), ('Yubora', r'유보라'), ('Richeville', r'리슈빌'),
    ('Desian', r'데시앙'), ('Brownstone', r'브라운스톤'), ('Woonam', r'우남'),
    ('Hoban', r'호반\s*써밋|호반|베르디움'), ('Vivaldi', r'비발디'), ('Haneulchae', r'하늘채'),
    ('Eoullim', r'어울림'), ('Starhills', r'스타힐스'), ('SClass', r'S-?클래스'),
    ('Sujain', r'수자인'),
    ('Humansia', r'휴먼시아'), ('Jugong', r'주공|LH'), ('Booyoung', r'부영'),
    ('Hometown', r'홈타운'), ('Shindongah', r'신동아(?!파트)'), ('Byucksan', r'벽산'),
    ('Keukdong', r'극동'), ('Ssangyong', r'쌍용|예가'), ('Hanyang', r'한양'),
    ('Misung', r'미성'), ('Lucky', r'럭키'), ('Hanshin', r'한신'), ('Woosung', r'우성'),
    ('Kyungnam', r'경남'), ('Poonglim', r'풍림|아이원'), ('Woobang', r'우방'),
    ('Sunkyung', r'선경'), ('Kolon', r'코오롱'), ('Hanjin', r'한진'), ('Samik', r'삼익'),
    ('Chunggu', r'청구'), ('Kunyoung', r'건영'), ('Jinro', r'진로'),
    ('Hyundai', r'현대'), ('Samsung', r'삼성'), ('Daewoo', r'대우'), ('Daelim', r'대림'),
    ('Lg', r'LG|엘지'), ('Sk', r'SK'), ('Lotte', r'롯데'), ('Taeyoung', r'태영'), ('Hyosung', r'효성'), ('Bando', r'반도'), ('Gyeryong', r'계룡'), ('Dongah', r'동아(?!파트)'), ('Doosan', r'두산'),
]
BRANDS = [(v, re.compile(p, re.I)) for v, p in BRANDS]
# Legacy company names inside a modern brand (LG자이, 삼성래미안, 대우푸르지오,
# 현대홈타운, 대림e편한세상) name the same builder, not a joint venture.
SAME = {
    'Xi': {'Lg'}, 'Raemian': {'Samsung'}, 'Prugio': {'Daewoo'}, 'Summit': {'Prugio', 'Daewoo'},
    'EPyeonhan': {'Daelim'}, 'Acro': {'Daelim', 'EPyeonhan'}, 'Hillstate': {'Hyundai'},
    'Hometown': {'Hyundai'}, 'TheH': {'Hyundai'}, 'IPark': {'Hyundai'}, 'Lel': {'LotteCastle', 'Lotte'},
    'Weve': {'Doosan'}, 'Humansia': {'Jugong'}, 'Forena': {'Kkumegreen'},
    'Haneulchae': {'Kolon'}, 'Sujain': {'Hanyang'},
    'SkView': {'Sk', 'Sunkyung'}, 'LotteCastle': {'Lotte'}, 'Desian': {'Taeyoung'}, 'Harrington': {'Hyosung'},
    'Yubora': {'Bando'}, 'Richeville': {'Gyeryong'},
}
# 목동아파트 and 대동아파트 are place names, not 동아; 신동아 contains 동아; 현대 inside 현대아이파크 is HDC's legacy name.
CONTAINS = {'Shindongah': {'Dongah'}}


def brands(name):
    hits = []
    for variant, pattern in BRANDS:
        m = pattern.search(name)
        if m:
            hits.append((m.start(), -len(m.group(0)), variant, m.span()))
    hits.sort()
    chosen = []
    for start, _, variant, span in hits:
        if any(s[0] <= start < s[1] and v != variant for v, s in chosen):
            continue  # a substring of a longer brand already taken
        if any(variant in CONTAINS.get(v, ()) for v, _ in chosen):
            continue
        chosen.append((variant, span))
    names = [v for v, _ in chosen]
    out = []
    for v in names:
        if v in out or any(v in SAME.get(o, ()) or o in SAME.get(v, ()) for o in out):
            # keep the modern brand over its legacy company name
            for i, o in enumerate(out):
                if o in SAME.get(v, ()):
                    out[i] = v
            continue
        out.append(v)
    return (out + [None, None])[:2]


def year(tags):
    for key in ('start_date', 'opening_date'):
        m = re.match(r'(19[5-9]\d|20[0-4]\d)', tags.get(key, ''))
        if m:
            return int(m[1])
    return None


def project(lon, lat):
    return ((lon - 126.978) * 88400, (37.566 - lat) * 110990)


def corridor():
    routes = json.load(open('public/data/seoul.json'))
    tiles = set()
    for key in ROUTES:
        for leg in routes[key]['forward']:
            for (x, y), (u, v) in zip(leg, leg[1:]):
                n = max(1, math.ceil(math.hypot(u - x, v - y) / 100))
                for i in range(n + 1):
                    a = math.floor((x + (u - x) * i / n) / 250)
                    b = math.floor((y + (v - y) * i / n) / 250)
                    for da in range(-3, 4):
                        for db in range(-3, 4):
                            tiles.add((a + da, b + db))
    return tiles


DONG = re.compile(r'(?:^|\s)(\d{1,4})\s*동$|^(\d{3,4})$')


def main(pbf):
    tiles = corridor()
    sites, blocks = [], []
    fp = osmium.FileProcessor(pbf).with_areas().with_filter(
        osmium.filter.KeyFilter('landuse', 'building'))
    for o in fp:
        if not o.is_area():
            continue
        tags = o.tags
        complex_ = tags.get('landuse') == 'residential' and 'name' in tags
        block = tags.get('building') == 'apartments' and 'name' in tags
        if not (complex_ or block):
            continue
        polys = []
        for outer in o.outer_rings():
            ring = [project(n.lon, n.lat) for n in outer if n.location.valid()]
            if len(ring) >= 4:
                holes = [[project(n.lon, n.lat) for n in inner] for inner in o.inner_rings(outer)]
                polys.append(Polygon(ring, [h for h in holes if len(h) >= 4]))
        if not polys:
            continue
        shape = unary_union([p.buffer(0) for p in polys])
        c = shape.representative_point()
        if (math.floor(c.x / 250), math.floor(c.y / 250)) not in tiles:
            continue
        osm = ('w' if o.from_way() else 'r') + str(o.orig_id())
        # `name` keeps the neighbourhood (구의현대2단지 vs name:ko 현대2단지).
        name = tags['name']
        if complex_:
            if not 2000 <= shape.area <= 600000:
                continue  # a single house or a whole neighbourhood
            sites.append(dict(name=name, osm=osm, shape=shape, year=year(tags)))
        if block:
            m = DONG.search(tags['name'].strip())
            if m:
                blocks.append(dict(dong=int(m[1] or m[2]), shape=shape, osm=osm))
    # The same complex is sometimes mapped twice (with and without
    # residential=apartments). Keep the larger copy of a same-name overlap.
    sites.sort(key=lambda s: -s['shape'].area)
    kept = []
    for s in sites:
        twin = next((k for k in kept if k['name'].replace(' ', '') == s['name'].replace(' ', '')
                     and k['shape'].intersection(s['shape']).area > 0.5 * s['shape'].area), None)
        if not twin:
            kept.append(s)
    sites = kept
    for s in sites:
        s['brand'], s['partner'] = brands(s['name'])
        s['poly'] = s['shape'].simplify(0.75)
        s['dongs'] = []
    tree = STRtree([s['shape'] for s in sites])
    for b in blocks:
        c = b['shape'].representative_point()
        inside = [sites[i] for i in tree.query(c, predicate='within')]
        if not inside:
            continue
        owner = min(inside, key=lambda s: s['shape'].area)
        owner['dongs'].append(b)
    # One dong number per complex: a number mapped twice is ambiguous.
    for s in sites:
        count = {}
        for b in s['dongs']:
            count[b['dong']] = count.get(b['dong'], 0) + 1
        s['dongs'] = sorted((b for b in s['dongs'] if count[b['dong']] == 1), key=lambda b: b['dong'])
    sites.sort(key=lambda s: (s['shape'].centroid.y, s['shape'].centroid.x))
    write(sites)
    branded = sum(1 for s in sites if s['brand'])
    print(f"{len(sites)} complexes, {branded} branded, {sum(len(s['dongs']) for s in sites)} dongs")


def rings(shape):
    geoms = shape.geoms if isinstance(shape, MultiPolygon) else [shape]
    out = []
    for g in geoms:
        out.append(list(g.exterior.coords)[:-1])
        out.extend(list(i.coords)[:-1] for i in g.interiors)
    return out


def pts(ring, c):
    # Whole metres from the complex centre, like buildings.py outlines.
    return '&[' + ','.join(f'[{round(x - c.x)},{round(y - c.y)}]' for x, y in ring) + ']'


def write(sites):
    lines = ['// @generated by scripts/seoul/apartment-sites.py from OpenStreetMap',
             '// (© OpenStreetMap contributors, ODbL). Do not edit by hand.',
             '// Rings are whole metres from `centre`.',
             'use super::{Brand, Dong, Site};', '', 'pub(super) static SITES: &[Site] = &[']
    for s in sites:
        b = lambda v: f'Some(Brand::{v})' if v else 'None'
        y = f"Some({s['year']})" if s['year'] else 'None'
        c = s['shape'].centroid
        dongs = ','.join(f"Dong({d['dong']},&[{','.join(pts(r, c) for r in rings(d['shape'].simplify(1.0)))}])"
                         for d in s['dongs'])
        lines.append(
            f"Site{{name:{json.dumps(s['name'], ensure_ascii=False)},osm:{json.dumps(s['osm'])},"
            f"brand:{b(s['brand'])},partner:{b(s['partner'])},year:{y},"
            f"centre:[{c.x:.1f},{c.y:.1f}],area:{s['shape'].area:.0f}.,"
            f"rings:&[{','.join(pts(r, c) for r in rings(s['poly']))}],dongs:&[{dongs}]}},")
    lines.append('];')
    with open(OUT, 'w') as f:
        f.write('\n'.join(lines) + '\n')


if __name__ == '__main__':
    main(sys.argv[1])
