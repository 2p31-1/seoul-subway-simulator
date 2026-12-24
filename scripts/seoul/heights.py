"""Combine Seoul Metro OA-13305 with estimates using Mapzen Terrain Tiles."""
import csv,sys,json,math,statistics,requests,concurrent.futures
from PIL import Image
from pathlib import Path
Path('.cache').mkdir(exist_ok=True)
db=json.load(open('native/assets/data/seoul.json'))
rows=list(csv.reader(open(sys.argv[1],encoding='cp949')))[1:]
aliases={'서울':'서울역','을지3가':'을지로3가','을지4가':'을지로4가','구로디지털':'구로디지털단지',
         '당고개':'불암산','미아삼거리':'미아사거리','애오게':'애오개','둔촌':'둔촌동',
         '동대문운동장':'동대문역사문화공원','DMC':'디지털미디어시티',
         '숭실대':'숭실대입구','뚝섬유원지':'자양','광명':'광명사거리'}
data={}
for row in rows:
    _,k,name,level,shape,ground,rail,depth,*_=row
    name=name.strip()
    if k=='7' and name=='신대방':name='신대방삼거리'
    data[k,aliases.get(name,name)]=row
def coords(x,y):
    lng=x/88400+126.978
    lat=math.radians(37.566-y/110990)
    scale=2**12
    u=scale*(lng+180)/360
    v=scale*(1-math.asinh(math.tan(lat))/math.pi)/2
    return (int(u),int(v)),(int(u%1*256),int(v%1*256))
def load(xy):
    x,y=xy
    file=Path(f'.cache/terrain-{x}-{y}.png')
    if not file.exists():
        res=requests.get(f'https://s3.amazonaws.com/elevation-tiles-prod/terrarium/12/{x}/{y}.png',timeout=30)
        res.raise_for_status()
        file.write_bytes(res.content)
    return xy,Image.open(file).convert('RGB')
tiles=set()
points={}
for k,r in db.items():
    for (_,name,_),p in zip(r['stops'],[l[0] for l in r['forward']]+[r['forward'][-1][-1]]):
        tile,pixel=coords(*p)
        tiles.add(tile)
        points[k[1],name]=tile,pixel
with concurrent.futures.ThreadPoolExecutor(5) as pool:
    images=dict(pool.map(load,tiles))
def height(tile,pixel):
    u,v=pixel
    def sample(x,y):
        r,g,b=images[tile].getpixel((x,y))
        return r*256+g+b/256-32768
    return round(statistics.median(sample(i,j) for i in range(max(u-2,0),min(u+3,256)) for j in range(max(v-2,0),min(v+3,256))),1)
out={}
for key,pos in points.items():
    k,name=key
    row=data.get(key)
    h=height(*pos)
    value=[h]
    if row:
        try:
            g=float(row[5])-100.3
            r=float(row[6])-100.3
            value=[round(g,2),round(r,2),int(row[4].startswith('섬식'))]
        except ValueError:
            value=[h,round(h-float(row[7]),2),int(row[4].startswith('섬식'))]
    out[k+name]=value
print(len(out),len(data),set(data)-set(points))
json.dump(out,open('native/metal/src/port/data/height.json','w'),ensure_ascii=False,separators=(',',':'))
