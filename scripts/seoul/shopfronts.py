"""Match named shops to existing Seoul building faces, never to free-standing points.

Run from the repository root after buildings.py and roads.py, with Python 3.11+,
osmium 4, Shapely 2, NumPy and the project's Node version:
  python scripts/seoul/shopfronts.py .cache/korea.osm.pbf .cache/sbiz-20260930.zip
© OpenStreetMap contributors, ODbL 1.0. Geofabrik South Korea 2026-12-13.
https://download.geofabrik.de/asia/south-korea.html
소상공인시장진흥공단 상가(상권)정보 20260930, 전국 CSV ZIP
https://www.data.go.kr/data/15083033/fileData.do

The gzip JSON rows use ShopSite in src/scene/shop-map.ts. Coordinates refer
to a building in the game, not a surveyed storefront. Only the business name,
category and (when present) floor are retained from the matched records.
"""
from collections import Counter, defaultdict
import csv, gzip, io, json, math, re, subprocess, sys, zipfile
from pathlib import Path

import numpy as np
import osmium
import shapely as geo

DATA = Path('native/assets/data')
RANGE = 220
COFFEE = ('스타벅스', '이디야', '메가MGC커피', '컴포즈커피', '투썸플레이스', '빽다방',
          '할리스', '커피빈', '더벤티', '매머드커피', '파스쿠찌', '폴바셋')
BAKERY = ('파리바게뜨', '뚜레쥬르', '던킨')
ALIASES = {'메가커피': '메가MGC커피', '메가엠지씨커피': '메가MGC커피',
           '파리바게트': '파리바게뜨', '뚜레주르': '뚜레쥬르', '스타벅스커피': '스타벅스',
           '이디야커피': '이디야', 'starbucks': '스타벅스', 'ediya': '이디야'}
OSM = {'cafe':'cafe', 'restaurant':'restaurant', 'fast_food':'fastfood', 'bar':'bar',
       'pub':'bar', 'pharmacy':'pharmacy', 'bank':'bank', 'dentist':'clinic', 'clinic':'clinic',
       'bakery':'bakery', 'supermarket':'market', 'greengrocer':'market', 'butcher':'market',
       'laundry':'laundry', 'dry_cleaning':'laundry', 'hairdresser':'beauty', 'beauty':'beauty',
       'clothes':'fashion', 'shoes':'fashion', 'mobile_phone':'retail', 'florist':'retail',
       'optician':'retail', 'books':'retail', 'estate_agent':'estate'}
INDUSTRY = {'I21201':'cafe', 'I21001':'bakery', 'I21002':'bakery', 'I21103':'bar',
            'I21104':'bar', 'G20404':'market', 'G21501':'pharmacy', 'L10203':'estate',
            'G21503':'beauty', 'M11301':'service', 'R10307':'service'}
GROUP = {'I210':'fastfood', 'G205':'market', 'G209':'fashion', 'Q102':'clinic',
         'S207':'beauty', 'S209':'laundry', 'P105':'service', 'P106':'service',
         'S201':'service', 'S202':'service', 'S206':'service'}
for prefix in ('I201','I202','I203','I204','I205','I206'):
    GROUP[prefix] = 'restaurant'
for prefix in ('G202','G208','G210','G211','G212','G213','G216','G217','G219','G220'):
    GROUP[prefix] = 'retail'


def geometry():
    # Follow current track portals, including branches and the reverse track.
    # Reusing departure avoids maintaining a second station/tunnel table here.
    node = """
    import db from './native/assets/data/seoul.json' with {type:'json'}
    import {departure} from './src/seoul/network.ts'
    import {shops} from './src/scene/storefronts.ts'
    const lines=[]
    for (const key of Object.keys(db)) {
      for (const {path,zones} of departure(db,key,0,1).tracks[key]) {
        for(let i=1,j=0;i<path.length;i++){
          const [x,z,d]=path[i-1], [u,v,end]=path[i]
          while(zones[j+1]?.[0]<=d)j++
          const point=p=>[x+(u-x)*(p-d)/(end-d),z+(v-z)*(p-d)/(end-d)]
          for(let a=d;a<end;){
            const b=Math.min(zones[j+1]?.[0]??end,end)
            if(!zones[j][1]&&a<b)lines.push([point(a),point(b)])
            if(b<end)j++
            a=b
          }
        }
      }
    }
    console.log(JSON.stringify([lines,shops.map(s=>s.slice(0,2))]))
    """
    lines, reserved = json.loads(subprocess.check_output(['node','--input-type=module','-e',node]))
    return geo.STRtree(geo.linestrings(lines)), {tuple(p) for p in reserved}


def project(lon, lat):
    return (float(lon)-126.978)*88400, (37.566-float(lat))*110990


def osm_rows(pbf):
    for obj in osmium.FileProcessor(pbf, osmium.osm.NODE).with_filter(
            osmium.filter.KeyFilter('amenity', 'shop', 'office')):
        tags = obj.tags
        kind = OSM.get(tags.get('amenity') or tags.get('shop') or tags.get('office'))
        if not kind or not obj.location.valid() or tags.get('location') == 'underground':
            continue
        level = tags.get('level', '')
        if level and level not in ('0','1','2'):
            continue
        floor = int(level)+1 if level else 0
        name = tags.get('name:ko') or tags.get('name') or tags.get('brand:ko')
        if name:
            yield *project(obj.location.lon, obj.location.lat), name, kind, floor


def business_rows(archive):
    with zipfile.ZipFile(archive) as files:
        for path in sorted(files.namelist()):
            if not re.search(r'_(서울|인천|경기|충남|강원)_\d+\.csv$', path):
                continue
            with io.TextIOWrapper(files.open(path), encoding='utf-8-sig', newline='') as data:
                rows = csv.reader(data)
                keys = next(rows)
                col, title, level, lon, lat = map(keys.index, ('상권업종소분류코드','상호명','층정보','경도','위도'))
                for row in rows:
                    if row[level] not in ('','1','2','3') or not row[lon] or not row[lat]:
                        continue
                    code = row[col]
                    kind = INDUSTRY.get(code) or GROUP.get(code[:4])
                    if kind:
                        yield *project(row[lon], row[lat]), row[title], kind, int(row[level] or 0)


def label(name, kind):
    name = ' '.join(name.replace(';',' ').split())
    if not 2 <= len(name) <= 20 or not re.search('[가-힣a-zA-Z]', name):
        return
    compact = name.replace(' ','').lower()
    if compact in ('없음','업소명없음','상호없음','카페','식당','미용실') or re.search(
            r'출장|\d{3,}[-.]?\d{4}|[<>]|^(?:gs25|지에스25|cu|씨유|세븐일레븐|이마트24)', compact):
        return
    if kind in ('cafe','bakery','restaurant','fastfood'):
        for alias, brand in ALIASES.items():
            if compact.startswith(alias):
                return brand, 'bakery' if brand in BAKERY else 'cafe'
        for brand in COFFEE + BAKERY:
            if compact.startswith(brand.lower()):
                return brand, 'bakery' if brand in BAKERY else 'cafe'
    return name,kind


def shop_key(name):
    # OSM labels sometimes repeat the Korean name in English, or include
    # a branch suffix that is stored separately in the public register.
    korean = re.sub('[^가-힣0-9]', '', name)
    return korean if len(korean)>=2 else re.sub(r'\W','',name.lower())


def same_branch(a,b):
    short,long = sorted((a,b),key=len)
    return short==long or (len(short)>=2 and long.startswith(short)
                           and long.endswith('점') and len(long)-len(short)<=7)


def read_blocks(route):
    rows = json.load(gzip.open(DATA/'seoul-buildings.bin'))
    centers = geo.points([r[:2] for r in rows])
    ids = np.unique(route.query(centers, predicate='dwithin', distance=RANGE+120)[0])
    blocks = [rows[i] for i in ids]
    polys = []
    for row in blocks:
        x,z,w,l,yaw = row[:5]
        c,s = math.cos(yaw*.001),math.sin(yaw*.001)
        polys.append([(x+c*a*w-s*b*l,z+s*a*w+c*b*l) for a,b in
                      [(-.5,-.5),(.5,-.5),(.5,.5),(-.5,.5)]])
    return blocks, geo.STRtree(geo.polygons(polys))


def join(blocks, tree, reserved, sources):
    # The public file often gives one point for a whole building. Prefer an
    # OSM storefront position if names match. Only consider the nearest wall
    # or containing footprint, with 2 m tolerance for the simplified geometry.
    tiles = {(x//100+i,z//100+j) for x,z,*_ in blocks for i in range(-1,2) for j in range(-1,2)}
    unique = Counter(tuple(row[:2]) for row in blocks)
    grouped = defaultdict(dict)
    for source, rows in sources:
        count = 0
        for x,z,name,kind,floor in rows:
            if (x//100,z//100) not in tiles:
                continue
            entry = label(name,kind)
            if not entry:
                continue
            name,kind = entry
            point = geo.Point(x,z)
            candidates = tree.query_nearest(point,max_distance=2)
            if not len(candidates):
                continue
            idx = min(candidates,key=lambda i:(math.dist(blocks[i][:2],(x,z)),i))
            row = blocks[idx]
            center = tuple(row[:2])
            if center in reserved or len(row)>9 or unique[center]>1 or min(row[2:4])<6:
                continue
            if len(row)>6 and (row[6] in (1,3) or row[7] and row[7]<floor):
                continue
            slug = shop_key(name)
            match = next((key for key in grouped[idx] if same_branch(key,slug)),None)
            if match:
                ox,oz,old,category,level = grouped[idx].pop(match)
                # Use the more concise display name and preserve mapped position.
                display = min((old,name),key=len)
                grouped[idx][shop_key(display)] = (ox,oz,display,category,level or floor)
                continue
            grouped[idx][slug] = (x,z,name,kind,floor)
            count += 1
        print(source, count, flush=True)
    return grouped


def road_index():
    roads, _ = json.load(gzip.open(DATA/'seoul-streets.bin'))
    edges = [row for tile in roads.values() for row in tile if not row[5] and not row[8]]
    return (geo.STRtree(geo.linestrings([[r[:2],r[2:4]] for r in edges])),
            [row[4]/2 for row in edges])


def frontage(row, idx, tree, roads, widths, route):
    x,z,w,l,yaw = row[:5]
    origin = complex(x,z)
    sites = []
    for edge in range(4):
        angle = yaw*.001+(edge-2)*math.pi/2
        axis = complex(math.cos(angle), math.sin(angle))
        length, depth = (l,w) if edge%2 else (w,l)
        if length<9:
            continue
        mid = origin+axis*1j*depth*.5
        bays = min(5, int(length//8))
        for j in range(bays):
            offset = round((j-(bays-1)*.5)*8)
            center = mid+axis*offset
            p = geo.Point(center.real,center.imag)
            if not len(route.query(p,'dwithin',distance=RANGE)):
                continue
            # Reject neighbouring walls and the road surface for the full
            # illustrated bay, not just the point on the wall centreline.
            corners = [center+axis*v for v in (-4,4,4+2j,-4+2j)]
            area = geo.Polygon([(v.real,v.imag) for v in corners])
            if any(other!=idx for other in tree.query(area,'intersects')):
                continue
            score = math.inf
            for rid in roads.query(p,'dwithin',distance=45):
                road = roads.geometries[rid]
                if area.distance(road)<widths[rid]:
                    break
                nearest = road.interpolate(road.project(p))
                diff = (complex(nearest.x,nearest.y)-center)/axis
                if diff.imag > abs(diff.real)*.5:
                    score = min(score,abs(diff)-widths[rid]+abs(diff.real)*.35)
            else:
                if score<35:
                    sites.append((score,edge,offset,center))
    return sites


def plain(name):
    """Shops in stations are registered under their railway company. The app has
    no names of those: 'X유통간석역' becomes '간석역 편의점'."""
    name = re.sub('코레일수도권동부본부지점', '', name)
    if not name.startswith('코레일유통'):
        return name
    rest = name[5:]
    station = re.fullmatch(r'(.*역)점?', rest)
    return f'{station[1]} 편의점' if station else rest or '편의점'


# Chains get made-up names: these the ones of FINISHES in port/scene/korean_cafes.rs,
# the others those of shop-chains.tsv. The app holds no names of real ones; a preset
# may bring them back.
HOUSES = {'스타벅스|STARBUCKS':'별밭커피', '이디야|EDIYA':'느티커피',
          '메가MGC커피|메가커피|MEGAMGCCOFFEE|MEGACOFFEE':'가득한커피', '컴포즈|COMPOSE':'골목커피',
          '투썸|TWOSOME':'두자리카페', "빽다방|PAIK['’]?SCOFFEE":'동네다방',
          '파리바게[뜨트]|PARISBAGUETTE':'고운빵집', '뚜레쥬르|TOUSLESJOURS':'나날빵집',
          '할리스|HOLLYS':'언덕커피', '커피빈|COFFEEBEAN':'콩볶는언덕', '더벤티|THEVENTI':'넉넉한커피',
          '던킨|DUNKIN':'동그란도넛', '^공차|GONGCHA':'찻잎한잔', '매머드|MAMMOTH':'큰잔커피'}


CHAINS = []


def chains():
    """Rows of shop-chains.tsv as (text to find, made-up name, kinds), longest first."""
    if not CHAINS:
        for line in (Path(__file__).parent/'shop-chains.tsv').read_text().splitlines():
            if not line.startswith('#'):
                house, _, kinds, texts = line.split('\t')
                CHAINS.extend((text, house, kinds.split()) for text in texts.split('|'))
        CHAINS.sort(key=lambda row: -len(row[0]))
    return CHAINS


def housed(name, kind):
    key = re.sub(r'\s','',name).upper()
    if kind in ('cafe','bakery','restaurant','fastfood'):
        for real,house in HOUSES.items():
            if re.search(real,key):
                return house
    # A short text only counts at the start: it may be part of another word.
    key = key.lower()
    return next((house for text,house,kinds in chains()
                 if kind in kinds and (key.startswith(text) or len(text)>=4 and text in key)), name)


def assign(blocks, tree, groups, route):
    roads, widths = road_index()
    centers = geo.points([blocks[i][:2] for i in groups])
    counts = [len(g) for g in groups.values()]
    neighbors = geo.STRtree(centers)
    output = []
    for n,(idx,group) in enumerate(groups.items()):
        row = blocks[idx]
        sites = frontage(row,idx,tree,roads,widths,route)
        if not sites:
            continue
        count = sum(counts[i] for i in neighbors.query(centers[n],'dwithin',distance=100))
        density = 2 if count>=25 else int(count>=7)
        # Reserve spaces for mapped floors first. Keep an unreported floor
        # at 0 for the renderer even when it can share a face with a neighbour.
        floors = defaultdict(set)
        def priority(shop):
            return not shop[4], shop[3] not in ('cafe','bakery'), shop[4], shop[2]
        for x,z,name,kind,floor in sorted(group.values(),key=priority)[:9]:
            def score(site):
                cost,edge,off,center = site
                return cost+abs(center-complex(x,z))*.55+len(floors[edge,off])*4
            for _,edge,offset,_ in sorted(sites,key=score):
                used = floors[edge,offset]
                slot = floor or next((i for i in (1,2,3) if i not in used),0)
                if not slot or slot in used or len(row)>7 and row[7] and slot>row[7]:
                    continue
                used.add(slot)
                output.append([*row[:2],edge,offset,floor,housed(plain(name),kind),kind,density])
                break
    return sorted(output)


def main(pbf, archive):
    route, reserved = geometry()
    blocks, tree = read_blocks(route)
    print('blocks',len(blocks),flush=True)
    groups = join(blocks,tree,reserved,[('OSM',osm_rows(pbf)),('SEMAS',business_rows(archive))])
    result = assign(blocks,tree,groups,route)
    print(len(result),Counter(r[6] for r in result),Counter(r[4] for r in result),Counter(r[7] for r in result))
    payload = json.dumps(result,ensure_ascii=False,separators=(',',':')).encode()
    path = DATA/'seoul-shops.bin'
    tmp = path.with_suffix('.part')
    tmp.write_bytes(gzip.compress(payload,mtime=0))
    tmp.replace(path)


if __name__=='__main__':
    main(*sys.argv[1:])
