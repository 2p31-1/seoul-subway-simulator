"""Extract arterial roads and off-corridor skyline for the daylight scene."""
import json,gzip,math,osmium,sys
from pathlib import Path
from collections import defaultdict
db=json.load(open('native/assets/data/seoul.json'))
def tile(x,z):
    return math.floor(x/250),math.floor(z/250)
corridor={tile(x,z) for r in db.values() for leg in r['forward'] for x,z in leg}
near={(x+i,z+j) for x,z in corridor for i in range(-2,3) for j in range(-2,3)}
far={(x+i,z+j) for x,z in corridor for i in range(-9,10) for j in range(-9,10)}
streets={'motorway':12,'trunk':11,'primary':16,'secondary':12,'tertiary':8,'residential':5,'unclassified':5}
# OSM way 1227652836 beside the Maseok tunnel meets two small junctions.
# Their other arms start outside the railway cells, including the link
# south to Gyeongchun-ro. Keep the shared nodes on both sides of the cut.
maseok_links={1227652835,588399501,1190349199,1190349202}
# Gimpo Airport: its own roads are mapped as service roads, but have 2 to 7 lanes and run past exits 1 to 3
# of the station. The two ramps into the underpass (227085077, 227085081) are left out: they lie in a cutting.
# Way 1313988790 has no lane count. It lies between ways of 7 and 4 lanes, so 5 is an estimate.
airport={37399275,220313330,220313331,220313332,220313338,220313339,220313340,220313343,220313346,220313354,220313355,220313356,220313357,220313359,220313363,220313735,220313738,226544061,226575482,226575490,227085073,227085075,227085078,264039959,264039960,264039961,264039962,264039963,264039964,264039991,264039994,264040001,264040007,264040010,264040011,264040012,264040013,264040014,264040015,264040016,264042208,264042209,264042212,264042213,264042218,264042219,465459859,468199876,468199877,468199878,468199882,468199883,468199884,468199885,581428820,581428823,855898989,855898990,1313988786,1313988789,1313988790,1313988791,1320743226,1501145350}
roads=defaultdict(list)
# Join fragments with the same lane arrangement so traffic crosses way
# boundaries and streamed tiles without restarting at each intersection.
starts=defaultdict(list)
ends=defaultdict(list)
degree=defaultdict(int)
edges=[]
marks={}
junctions=defaultdict(list)
labels={}
def turn_mask(tag):
    # Low nibble is the curb lane on the right, mirroring lanes() in TS.
    n=0
    for lane in (tag or '').split('|')[:8]:
        n=n*8+('left' in lane)+2*('through' in lane)+4*('right' in lane)
    return n

towers=defaultdict(list)
stream=osmium.FileProcessor(sys.argv[1],osmium.osm.NODE|osmium.osm.WAY).with_locations()
for w in stream.with_filter(osmium.filter.KeyFilter('building','highway')):
    if w.is_node():
        kind=w.tags.get('highway')
        if kind not in ('crossing','traffic_signals'):continue
        if w.tags.get('crossing') in ('no','unmarked'):continue
        marks[w.id]=2 if kind=='traffic_signals' else 1
        continue
    if len(w.nodes)<2 or not w.nodes[0].location.valid():continue
    kind='tertiary' if w.id in airport else w.tags.get('highway')
    building=w.tags.get('building')
    p=w.nodes[0]
    cell=tile((p.lon-126.978)*88400,(37.566-p.lat)*110990)
    if cell not in far:continue
    # A street through a building is on the ground. Achasan-ro runs under the
    # whole of Guui station this way. Every other tunnel value goes below it.
    if kind in streets and w.tags.get('tunnel','no') in ('no','building_passage'):
        if cell not in near and streets[kind]<10:continue
        reverse=w.tags.get('oneway')=='-1'
        one=reverse or w.tags.get('oneway') in ('yes','true','1') or (not w.tags.get('oneway') and (kind=='motorway' or w.tags.get('junction')=='roundabout'))
        def count(tag,default):
            try:return max(1,min(9,int(w.tags[tag])))
            except (ValueError,TypeError,KeyError):return default
        lanes=count('lanes',5 if w.id==1313988790 else round(streets[kind]/3.25))
        reverse_lanes=0 if one else count('lanes:backward',lanes//2)
        forward=lanes if one else count('lanes:forward',lanes-reverse_lanes)
        freeway=int(kind in ('motorway','trunk'))
        width=round(min(34,max(4,(forward+reverse_lanes)*3.25+.6)))
        if kind=='residential' and 'lanes' not in w.tags:width=5
        bridge=int(w.tags.get('bridge','no') not in ('no','false','0'))
        if cell not in corridor and width<6 and w.id not in maseok_links:continue
        pts=[complex((n.lon-126.978)*88400,(37.566-n.lat)*110990) for n in w.nodes if n.location.valid()]
        if not pts:continue
        marked={(round((n.lon-126.978)*88400),round((37.566-n.lat)*110990)):marks[n.ref] for n in w.nodes if n.ref in marks and n.location.valid()}
        name=w.tags.get('name:ko',w.tags.get('name',''))
        latin=w.tags.get('name:en',w.tags.get('name:ko-Latn',''))
        speed=w.tags.get('maxspeed','')
        speed=int(speed) if speed.isdigit() and 20<=int(speed)<=110 else 0
        turn=turn_mask(w.tags.get('turn:lanes:forward') or w.tags.get('turn:lanes'))
        bus=int(w.tags.get('busway') in ('lane','opposite_lane'))
        if reverse:pts.reverse()
        a=pts[0]
        for p in pts[1:]:
            if abs(a-p)<11 and p!=pts[-1] and (round(p.real),round(p.imag)) not in marked:continue
            if abs(a-p)<2:continue
            n=math.ceil(abs(p-a)/48)
            for i in range(n):
                u=a+(p-a)*i/n
                v=a+(p-a)*(i+1)/n
                c=(u+v)/2
                edge=[round(u.real),round(u.imag),round(v.real),round(v.imag),width,bridge,forward,reverse_lanes,freeway]
                roads['%d,%d'%tile(c.real,c.imag)].append(edge)
                x,z,end_x,end_z=edge[:4]
                dx,dz=end_x-x,end_z-z
                junctions[x,z].append((dx,dz,width))
                junctions[end_x,end_z].append((-dx,-dz,width))
                if width>=6:
                    labels[id(edge)]=(name,latin,speed,turn,bus,marked.get((x,z),0),marked.get((end_x,end_z),0))
                    degree[x,z]+=1
                    degree[end_x,end_z]+=1
                    starts[x,z,forward,reverse_lanes,freeway].append(len(edges))
                    ends[end_x,end_z,forward,reverse_lanes,freeway].append(len(edges))
                    edges.append(edge)
            a=p
    elif building and cell not in near and len(w.nodes)>=4:
        level=w.tags.get('building:levels')
        try:h=float(w.tags.get('height','0').strip('m ')) or float(level or 0)*3.1
        except ValueError:h=0
        if h<18 and building not in ('apartments','residential','commercial','office','hotel'):continue
        pts=[complex((n.lon-126.978)*88400,(37.566-n.lat)*110990) for n in w.nodes if n.location.valid()]
        edge=max([b-a for a,b in zip(pts,pts[1:])],key=abs,default=0)
        if abs(edge)<12:continue
        d=edge/abs(edge)
        a=[(p/d).real for p in pts]
        b=[(p/d).imag for p in pts]
        x,z=max(a)-min(a),max(b)-min(b)
        if x*z<250 or max(x,z)>165:continue
        c=complex((max(a)+min(a))/2,(max(b)+min(b))/2)*d
        towers['%d,%d'%cell].append([round(c.real),round(c.imag),round(x),round(z),round(math.atan2(d.imag,d.real)*1000),round(h or (48 if building=='apartments' else 22))])
# OSM frequently places two one-way centrelines close to either side of
# the median. Expanding each by its whole tagged lane count would overlap
# traffic in opposing directions. Offset both to the right on shared links.
bins=defaultdict(list)
for edge in edges:
    x,z,u,v,w,bridge,_,back,express=edge[:9]
    if back:continue
    mid=complex((x+u)*.5,(z+v)*.5)
    delta=complex(u-x,v-z)
    bins[int(mid.real//64),int(mid.imag//64)].append((mid,delta/abs(delta),abs(delta),edge))
offsets={}
for (i,j),parts in bins.items():
    neighbors=[elem for a in range(i-1,i+2) for b in range(j-1,j+2) for elem in bins.get((a,b),())]
    for mid,axis,length,row in parts:
        name=labels[id(row)][0]
        best=1e9
        for other,heading,extent,candidate in neighbors:
            if candidate[5]!=row[5] or candidate[8]!=row[8]:continue
            if (axis*heading.conjugate()).real>-.93:continue
            if name and name!=labels[id(candidate)][0]:continue
            relative=(other-mid)*axis.conjugate()
            span=(candidate[4]+row[4])*.5
            setback=-relative.imag
            if not 1<setback<span+3:continue
            delta=abs(relative.real)
            if delta>(length+extent)*.5-1:continue
            score=delta+setback
            if score>=best:continue
            best=score
            offsets[id(row)]=min(row[4]*.4,max(0,(span+.65-setback)*.5))

def divide(ordered):
    if not any(id(r) in offsets for r in ordered):return
    points=[complex(*r[:2]) for r in ordered]+[complex(*ordered[-1][2:4])]
    shifts=[0j]*len(points)
    for j,r in enumerate(ordered):
        if id(r) not in offsets:continue
        delta=points[j+1]-points[j]
        off=delta/abs(delta)*1j*offsets[id(r)]
        shifts[j]+=off
        shifts[j+1]+=off
        r.extend([0]*max(0,22-len(r)))
        if len(r)==22:r.extend(['',''])
        r.append(1)
    adjusted=[p+off*(.5 if 0<i<len(points)-1 else 1) for i,(p,off) in enumerate(zip(points,shifts))]
    # Falling back to the mapped centreline is safer than reversing a
    # very short connector at an abrupt flare.
    if any(((b-a)/(d-c)).real<.6 for a,b,c,d in zip(adjusted,adjusted[1:],points,points[1:])):return
    adjusted=[complex(round(p.real,1),round(p.imag,1)) for p in adjusted]
    distance=0
    for j,(r,a,b) in enumerate(zip(ordered,adjusted,adjusted[1:])):
        r[:4]=[a.real,a.imag,b.real,b.imag]
        r[10]=round(10*distance)
        if len(r)>18 and r[18]:r[18]=max(0,r[18]+round(10*(abs(b-a)-abs(points[j+1]-points[j]))))
        if j:
            change=(b-a)/(a-adjusted[j-1])
            r[12]=ordered[j-1][13]=round(math.atan2(change.imag,change.real)*100)
        distance+=abs(b-a)

def heading(index):
    x,z,u,v=edges[index][:4]
    return math.atan2(v-z,u-x)
next_edge={}
previous=set()
for junction,exits in starts.items():
    entries=ends.get(junction,())
    matches=sorted((math.cos(heading(i)-heading(j)),i,j) for i in entries for j in exits)
    for dot,i,j in reversed(matches):
        if dot>.54 and i not in next_edge and j not in previous:
            next_edge[i]=j
            previous.add(j)
def clearance(x,z,dx,dz,road_width):
    # Project the outer sidewalk corner as well as the crossing carriageway.
    # The curb tapers away on the obtuse side, so include only positive dots.
    # Keep paving widths and lip in sync with seoul-roads.ts.
    points=junctions[x,z]
    if len(points)<3:return 0
    span=0
    reach=road_width*.5+.1+(2.56 if road_width>=10 else 1.64)
    for u,v,width in points:
        length=max(.1,math.hypot(u,v)*math.hypot(dx,dz))
        sin=abs(dx*v-dz*u)/length
        cos=max(0,(dx*u+dz*v)/length)
        if sin>.54:span=max(span,(width*.5+reach*cos)/sin)
    return math.ceil(span*10)*.1
def details(r):
    x,z,u,v,w,bridge,forward,back,freeway,salt,offset=r[:11]
    if bridge or freeway:
        r[11]=0
        return
    name,latin,speed,turn,bus,start,end=labels[id(r)]
    dx,dz=u-x,v-z
    length=math.hypot(dx,dz)
    a=clearance(x,z,dx,dz,w)
    b=clearance(u,v,-dx,-dz,w)
    # Mapped crossings take priority. At an unmarked intersection estimate a
    # near-side crossing only if the approach has space beyond the stop bar.
    actual=end==1
    crossing=length-.12 if actual else length-b-2.5 if b and not start and w>=9 and length>a+b+17 else 0
    r[11]=2 if actual else int(bool(crossing))
    if start==1:a=max(a,2.7)
    if end==1:b=max(b,2.7)
    sign=bool(name and w>=7 and (end or b or (offset<80 and length>=21)) and length>a+max(6,b)+6)
    if not(a or b or speed or turn or bus or sign or crossing):return
    if len(r)==14:r.extend([0,0])
    r.extend([round(a*10),round(b*10),round(crossing*10),speed,turn,bus])
    if sign:r.extend([name,latin])
def chain(i):
    x,z,u,v=edges[i][:4]
    salt=(x*1297+z*3643+u*47+v*17)%8191
    offset=0
    previous_turn=0
    ordered=[]
    while len(edges[i])==9:
        row=edges[i]
        x,z,u,v=row[:4]
        crossing=int(not row[5] and not row[8] and degree[u,v]>2 and math.hypot(u-x,v-z)>17)
        turn=0
        if i in next_edge:
            angle=heading(next_edge[i])-heading(i)
            turn=round(100*math.atan2(math.sin(angle),math.cos(angle)))
        row.extend([salt,round(offset*10),crossing,previous_turn,turn])
        previous_turn=turn
        ordered.append(row)
        offset+=math.hypot(u-x,v-z)
        if i not in next_edge:break
        i=next_edge[i]
    # Share the same endpoint height across the deck/approach transition.
    lift=[0]*(len(ordered)+1)
    for n,r in enumerate(ordered):
        if r[5]:lift[n]=lift[n+1]=38
    for n in range(len(ordered)):
        size=math.hypot(ordered[n][2]-ordered[n][0],ordered[n][3]-ordered[n][1])
        lift[n+1]=max(lift[n+1],lift[n]-round(size*.8))
    for n in reversed(range(len(ordered))):
        r=ordered[n]
        lift[n]=max(lift[n],lift[n+1]-round(math.hypot(r[2]-r[0],r[3]-r[1])*.8))
        if lift[n] or lift[n+1]:r.extend(lift[n:n+2])
        details(r)
    divide(ordered)
for index in range(len(edges)):
    if index not in previous:chain(index)
for index in range(len(edges)):
    if len(edges[index])==9:chain(index)
print(sum(map(len,roads.values())),sum(map(len,towers.values())))
payload=json.dumps([roads,towers],separators=(',',':')).encode()
dest=Path('native/assets/data/seoul-streets.bin')
tmp=dest.with_suffix('.part')
tmp.write_bytes(gzip.compress(payload,mtime=0))
tmp.replace(dest)
