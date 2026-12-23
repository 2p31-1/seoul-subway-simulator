"""Extract OSM footprints, storeys and building usage near the Seoul network."""
import gzip, json, math, osmium, re, sys
routes=json.load(open('native/assets/data/seoul.json'))
tiles=set()
for route in routes.values():
    for leg in route['forward']:
        for (x,y),(u,v) in zip(leg,leg[1:]):
            count=math.ceil(math.hypot(u-x,v-y)/100)
            for i in range(count):
                a=math.floor((x+(u-x)*i/count)/250)
                b=math.floor((y+(v-y)*i/count)/250)
                for da in range(-2,3):
                    for db in range(-2,3):
                        tiles.add((a+da,b+db))

def number(tag):
    try: return float(tag.strip('m '))
    except ValueError: return 0

def outline(pts,center,width,length):
    # Keep the original footprint when a cuboid would fill a courtyard or
    # erase setbacks. Offsets in whole metres keep long apartment rows small.
    area=abs(sum((p.conjugate()*q).imag for p,q in zip(pts,pts[1:])))/2
    if area>width*length*.95 or len(pts)>200: return []
    ring=[complex(round((p-center).real),round((p-center).imag)) for p in pts[:-1]]
    while len(ring)>3:
        error,index=min((abs(((p-a)/(b-a)).imag)*abs(b-a) if a!=b else 0,i)
            for i,p in enumerate(ring) for a,b in [(ring[i-1],ring[(i+1)%len(ring)])])
        if error>1.15: break
        ring.pop(index)
    if len(set(ring))!=len(ring):return []
    return [int(n) for p in ring for n in [p.real,p.imag]]

blocks={}
stream=osmium.FileProcessor(sys.argv[1],osmium.osm.NODE|osmium.osm.WAY).with_locations().with_filter(osmium.filter.EntityFilter(osmium.osm.WAY)).with_filter(osmium.filter.KeyFilter('building'))
for w in stream:
    if len(w.nodes)<4 or not w.nodes[0].location.valid() or not w.is_closed():continue
    x=(w.nodes[0].lon-126.978)*88400
    y=(37.566-w.nodes[0].lat)*110990
    if (math.floor(x/250),math.floor(y/250)) not in tiles:continue
    tags=w.tags
    kind=tags.get('building')
    # Seobinggo's sports grounds (way 1571979552) explicitly negate the
    # building tag. Ruins and footprints of future buildings lack a full shell.
    if kind in ('no','false','roof','construction','underground','ruins','proposed','demolished','destroyed','razed'):continue
    if tags.get('location')=='underground':continue
    pts=[complex((n.lon-126.978)*88400,(37.566-n.lat)*110990) for n in w.nodes if n.location.valid()]
    edge=max((b-a for a,b in zip(pts,pts[1:])),key=abs,default=0)
    if abs(edge)<6:continue
    axis=edge/abs(edge)
    local=[p/axis for p in pts]
    xs=[p.real for p in local]
    ys=[p.imag for p in local]
    width,length=max(xs)-min(xs),max(ys)-min(ys)
    if width*length<85 or max(width,length)>190:continue
    center=complex(min(xs)+width/2,min(ys)+length/2)*axis
    floors=round(number(tags.get('building:levels','0')))
    height=number(tags.get('height','0'))
    apartment=kind in ('apartments','dormitory') or 'building:flats' in tags
    office=kind in ('commercial','office','hotel','tower') or 'office' in tags or tags.get('building:material')=='glass'
    factory=kind in ('industrial','warehouse','hangar','factory')
    category=1 if apartment else 2 if office else 3 if factory else 0
    if floors>125 or floors<0:floors=0
    if height>560 or height<0 or floors and not 2.1<=height/floors<=6.2:
        height=0
    height=round(height or floors*(3.9 if office else 3.0))
    row=[round(center.real),round(center.imag),round(width),round(length),round(math.atan2(axis.imag,axis.real)*1000),height]
    if category or floors or height>=20:
        row.extend([category,floors])
        serial=re.search(r'(\d{2,4})동?$',tags.get('name','')) if apartment else None
        ring=outline(pts,center,width,length) if height>=20 or apartment else []
        if serial or ring:row.append(int(serial[1]) if serial else 0)
        if ring:row.append(ring)
    # Some complexes are mapped twice with different heights.
    key=tuple(row[:4])
    if key not in blocks or blocks[key][5]<height:blocks[key]=row
with gzip.GzipFile('native/assets/data/seoul-buildings.bin','wb',mtime=0) as f:
    f.write(json.dumps(list(blocks.values()),separators=(',',':')).encode())
print(len(blocks))
