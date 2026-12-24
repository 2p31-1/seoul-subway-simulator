"""Sample Copernicus Sentinel-2 L2A TCI and Terrain Tiles at route coordinates.
Downloads only COG blocks intersecting the rail corridors. Run from repo root.
"""
from pathlib import Path
import gzip,json,math,requests,concurrent.futures,time,io,sys
import rasterio as rio
import rasterio.warp
import numpy as np
from PIL import Image
import tifffile
cache=Path('.cache/geo')
cache.mkdir(parents=True,exist_ok=True)
db=json.load(open('native/assets/data/seoul.json'))
size=4096
tiles=set()
for r in db.values():
    for leg in r['forward']:
        for x,y in leg:
            # Each tile is loaded at most 1.8 km from the active camera.
            for a in range(math.floor((x-2220)/size),math.floor((x+2220)/size)+1):
                for b in range(math.floor((y-2220)/size),math.floor((y+2220)/size)+1):
                    tiles.add((a,b))

def fetch(url,path,start=None,count=None):
    if path.exists() and (not count or path.stat().st_size==count):return
    for n in range(5):
        try:
            resp=requests.get(url,headers={'Range':f'bytes={start}-{start+count-1}'} if count else {},timeout=35)
            resp.raise_for_status()
            if count and len(resp.content)!=count:raise ValueError('COG length')
            path.write_bytes(resp.content)
            return
        except Exception:
            if n==4:raise
            time.sleep(n+1)

def terrain():
    def coord(x,y):
        return ((x/88400+126.978+180)/360*2048,(1-math.asinh(math.tan(math.radians(37.566-y/110990)))/math.pi)*1024)
    def download(uv):
        u,v=uv
        path=cache/f'{u}-{v}.png'
        fetch(f'https://s3.amazonaws.com/elevation-tiles-prod/terrarium/11/{u}/{v}.png',path)
        return uv,np.asarray(Image.open(path).convert('RGB'),dtype=float)
    points={(a*64+x,b*64+y) for a,b in tiles for x in range(65) for y in range(65)}
    uv={p:coord(p[0]*64,p[1]*64) for p in points}
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        data=dict(pool.map(download,{(int(u),int(v))for u,v in uv.values()}))
    result={}
    for p,(u,v) in uv.items():
        a=data[int(u),int(v)][int(v%1*256),int(u%1*256)]
        result[p]=round(a[0]*256+a[1]-32768+a[2]/256)
    out={f'{a},{b}':[result[a*64+x,b*64+y] for y in range(65) for x in range(65)] for a,b in tiles}
    Path('native/assets/data/seoul-dem.bin').write_bytes(gzip.compress(json.dumps(out,separators=(',',':')).encode(),mtime=0))
    print(len(data),'terrain sources',len(tiles),'tiles')

def imagery():
    sources=[]
    pending=[]
    for code in ('CG','BG','CF','CH','BF','BH'):
        url=f'https://sentinel-cogs.s3.us-west-2.amazonaws.com/sentinel-s2-l2a-cogs/52/S/{code}/2025/7/S2C_52S{code}_20250710_0_L2A/TCI.tif'
        header=cache/(code+'.tif')
        fetch(url,header,0,65536)
        with tifffile.TiffFile(header) as tif:
            p=tif.pages[0]
            offsets=p.dataoffsets
            counts=p.databytecounts
        with rio.open(header) as src:
            transform=src.transform
        blocks=set()
        for a,b in tiles:
            corners=[(a*size+x,b*size+y) for x in (-20,size+20) for y in (-20,size+20)]
            east,north=rio.warp.transform('EPSG:4326','EPSG:32652',[126.978+x/88400 for x,y in corners],[37.566-y/110990 for x,y in corners])
            x,y=~transform*(min(east),max(north))
            u,v=~transform*(max(east),min(north))
            for i in range(max(0,int(x//1024)),min(11,int(u//1024)+1)):
                for j in range(max(0,int(y//1024)),min(11,int(v//1024)+1)):
                    blocks.add(j*11+i)
        if not blocks:continue
        path=cache/(code+'-sparse.tif')
        with path.open('wb') as f:
            f.write(header.read_bytes())
            f.truncate(offsets[-1]+counts[-1])
        for i in sorted(blocks):
            pending.append((url,cache/f'{code}-{i}.block',offsets[i],counts[i],path))
        sources.append(path)
    print(len(pending),'blocks',sum(p[3] for p in pending)//1000000,'MB',flush=True)
    def copy(row):
        url,part,start,n,path=row
        fetch(url,part,start,n)
        with path.open('r+b') as f:
            f.seek(start)
            f.write(part.read_bytes())
    with concurrent.futures.ThreadPoolExecutor(12) as pool:
        list(pool.map(copy,pending))
    output=Path('native/assets/data/satellite')
    output.mkdir(exist_ok=True)
    datasets=[rio.open(p) for p in sources]
    for a,b in sorted(tiles):
        # A one-texel apron avoids edge artefacts between adjacent tiles.
        dim=384
        xy=(np.arange(dim+2)-.5)*(size/dim)
        lng=126.978+(a*size+xy)/88400
        lat=37.566-(b*size+xy)/110990
        xx,yy=np.meshgrid(lng,lat)
        x,y=rio.warp.transform('EPSG:4326','EPSG:32652',xx.ravel(),yy.ravel())
        rgb=np.zeros((xx.size,3),dtype=np.uint8)
        for src in datasets:
            i,j=~src.transform*(np.array(x),np.array(y))
            mask=(i>=0)&(j>=0)&(i<src.width)&(j<src.height)&(rgb[:,0]==0)
            if not mask.any():continue
            u,v=i[mask].astype(int),j[mask].astype(int)
            p,q=u.min(),v.min()
            block=src.read(window=rio.windows.Window(p,q,u.max()-p+1,v.max()-q+1))
            rgb[mask]=block[:,v-q,u-p].T
        if np.mean(rgb[:,0]==0)>.01:print('partial coverage',a,b,flush=True)
        Image.fromarray(rgb.reshape(dim+2,dim+2,3)).save(output/f'{a}_{b}.webp',quality=77)
    print(len(tiles),'satellite tiles')

def cover():
    # 16 m cells. ESA WorldCover 2021 v200 uses 10 m pixels in WGS84.
    # Sample the modal class of nine subpoints to avoid isolated tree rows
    # turning a whole field into a forest. See native/assets/licenses/seoul.md.
    source=cache/'worldcover.tif'
    if not source.exists() or source.stat().st_size!=87371384:
        fetch('https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/ESA_WorldCover_10m_2021_v200_N36E126_Map.tif',source)
    out={}
    with rio.open(source) as src:
        # One byte per cell in the browser, no JSON number arrays.
        for i,j in sorted(tiles):
            offset=(np.arange(768)+.5)*size/768
            u=((126.978+(i*size+offset)/88400-src.bounds.left)/src.res[0]).astype(int)
            v=((src.bounds.top-37.566+(j*size+offset)/110990)/src.res[1]).astype(int)
            if u.min()<0 or v.min()<0 or u.max()>=src.width or v.max()>=src.height:
                raise ValueError((i,j))
            p,q=u.min(),v.min()
            cell=src.read(1,window=rio.windows.Window(p,q,u.max()-p+1,v.max()-q+1))
            cell=cell[np.ix_(v-q,u-p)].reshape(256,3,256,3)
            votes=np.stack([np.isin(cell,ids).sum(axis=(1,3)) for ids in
                            ([0,50,60,70,95,100],[80],[10],[40],[20,30,90])])
            out[f'{i},{j}']=np.argmax(votes,axis=0).astype('uint8').tobytes()
    names=json.dumps(list(out),separators=(',',':')).encode()
    payload=len(names).to_bytes(4,'little')+names+b''.join(out.values())
    Path('native/assets/data/seoul-cover.bin').write_bytes(gzip.compress(payload,mtime=0))
    print(len(out),'land cover tiles')

if __name__=='__main__':
    if 'dem' in sys.argv:terrain()
    elif 'cover' in sys.argv:cover()
    else:imagery();cover()
