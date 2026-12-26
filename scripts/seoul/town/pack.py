"""gen/*.pkl → data/town/{i}_{j}.bin 과 index.bin. 층수는 파일 끝에 따로 둔다.
pack.py [-- i,j …]   칸을 적으면 그 칸만 새로 담고 색인의 나머지는 둔다"""
import sys,pickle,struct,glob,os,gzip; from lib import *
from shapely import clip_by_rect
OUT=W+'native/assets/data/town/'; TILE=176; S=20
i16=lambda v:struct.pack('<h',max(-32768,min(32767,int(round(v)))))
u16=lambda v:struct.pack('<H',int(round(v)))
def tight(g):
    # 구멍이 바깥 고리에 닿으면 GEOS가 실패한다. 그때는 다듬지 않고 둔다(5 cm 반올림은 쓰면서 한다)
    try: return geo.set_precision(geo.make_valid(geo.buffer(g,-.01)),.05)
    except geo.errors.GEOSException: return geo.simplify(geo.buffer(g,-.06),.05)
MIX=(0,0,0,0,1,1,1,2,2,3,3,4,4,5,6,7) # 마당 색의 비율. 색은 town/ground.rs
def shade(cls,p):
    c=p.centroid; r=(int(c.x*7)*73856093^int(c.y*7)*19349663)&0xffffffff; r=(r*2654435761>>13)&0xffff
    return MIX[r%16] if cls==0 else 3 if cls==1 else r%8      # 골목은 칸마다 잘려 있어 색을 하나로 둔다
def clip(p,x,z):
    """한 칸에 든 부분. 모서리에 살짝 걸친 다각형은 빠른 자르기가 못 해서 느린 것으로 자른다."""
    try: return clip_by_rect(p,x,z,x+TILE,z+TILE)
    except geo.errors.GEOSException: return geo.intersection(geo.make_valid(p),geo.box(x,z,x+TILE,z+TILE))
def pack(d):
    fi,fj=d['at']; body=[]; floors=bytearray(); mask=bytearray(32); total=dict(homes=0,covers=0,fences=0,trees=0,cars=0,stalls=0,poles=0,spans=0,things=0)
    # 5 cm로 반올림한 뒤에 고른다. 경계 바로 앞의 점이 옆 칸의 좌표로 읽히지 않게
    cell=lambda x,z:(round(float(x)*S)//(TILE*S)-fi*16,round(float(z)*S)//(TILE*S)-fj*16)
    bins={k:{} for k in total}
    def drop(k,x,z,v):
        c=cell(x,z)
        if 0<=c[0]<16 and 0<=c[1]<16: bins[k].setdefault(c[1]*16+c[0],[]).append(v)
    for o in d['out']: drop('homes',o['r'][0],o['r'][1],o)
    for q in d['walls']: drop('fences',(q[0]+q[2])/2,(q[1]+q[3])/2,q)
    for q in d['trees']: drop('trees',q[0],q[1],q)
    for q in d['cars']: drop('cars',q[0],q[1],q)
    for q in d['stalls']: drop('stalls',q[0],q[1],q)
    for q in d['poles']: drop('poles',q[0],q[1],q)
    for q in d['things']: drop('things',q[0],q[1],q)
    for q in d['spans']: drop('spans',(q[0]+q[2])/2,(q[1]+q[3])/2,q)
    for cls,p,_ in d['ground']:
        a,b,c,e=geo.bounds(p); cls=cls|shade(cls,p)<<4
        for i in range(max(0,int(a//TILE)-fi*16),min(15,int(c//TILE)-fi*16)+1):
            for j in range(max(0,int(b//TILE)-fj*16),min(15,int(e//TILE)-fj*16)+1):
                x,z=(fi*16+i)*TILE,(fj*16+j)*TILE; q=clip(p,x,z)
                for g in geo.get_parts(q):
                    if g.geom_type!='Polygon' or g.area<3: continue
                    g=tight(g)
                    for g in geo.get_parts(g):
                        if g.geom_type=='Polygon' and g.area>3: bins['covers'].setdefault(j*16+i,[]).append((cls,g))
    for n in range(256):
        x0,z0=(fi*16+n%16)*TILE,(fj*16+n//16)*TILE; pt=lambda x,z:i16((x-x0)*S)+i16((z-z0)*S)
        t={k:v.get(n,[]) for k,v in bins.items()}
        if any(t.values()): mask[n>>3]|=1<<(n&7)
        t['covers'].sort(key=lambda c:c[0]&15)
        body.append(b''.join(u16(len(t[k])) for k in total))
        for o in t['homes']:
            r=o['r']; ring=[] if o['ring'] is None else [tuple(p) for p in np.asarray(o['ring'])]
            yaw=(r[4]+np.pi)%(2*np.pi)-np.pi
            if len(ring)>255: ring=[]
            body.append(pt(r[0],r[1])+u16(r[2]*S)+u16(r[3]*S)+i16(yaw*1000)+bytes([o['kind'],o['src']-1,len(ring)])+b''.join(i16(a*S)+i16(b*S) for a,b in ring)); floors.append(min(255,o['floors']))
        for cls,g in t['covers']:
            rings=[g.exterior,*g.interiors]; body.append(bytes([cls])+u16(len(rings)))
            for r in rings:
                c=geo.get_coordinates(r)[:-1]; body.append(u16(len(c))+b''.join(pt(*p) for p in c))
        for q in t['fences']: body.append(pt(q[0],q[1])+pt(q[2],q[3])+bytes([q[4]]))
        for q in t['trees']: body.append(pt(q[0],q[1])+bytes([min(255,int(q[2]*10))]))
        for q in t['cars']: body.append(pt(q[0],q[1])+i16(((q[2]+np.pi)%(2*np.pi)-np.pi)*1000)+bytes([q[3]]))
        for q in t['stalls']: body.append(pt(q[0],q[1])+i16(((q[2]+np.pi)%(2*np.pi)-np.pi)*1000))
        for q in t['poles']: body.append(pt(q[0],q[1])+i16(((q[2]+np.pi)%(2*np.pi)-np.pi)*1000))
        for q in t['spans']: body.append(pt(q[0],q[1])+pt(q[2],q[3]))
        for q in t['things']: body.append(pt(q[0],q[1])+i16(((q[2]+np.pi)%(2*np.pi)-np.pi)*1000)+bytes([q[3]]))
        for k in total: total[k]+=len(t[k])
    return b'TOWN3'+b''.join(body)+bytes(floors),struct.pack('<hh',fi,fj)+bytes(mask),total
def save(name,b):
    with open(OUT+name,'wb') as f:
        with gzip.GzipFile(filename='',mode='wb',fileobj=f,compresslevel=9,mtime=0) as g: g.write(b)
if __name__=='__main__':
    os.makedirs(OUT,exist_ok=True); index={}; want=sys.argv[1:]
    if want and os.path.exists(OUT+'index.bin'):
        b=gzip.open(OUT+'index.bin').read(); index={struct.unpack('<hh',b[i:i+4]):b[i:i+36] for i in range(0,len(b),36)}
    for f in [T+'gen/{}_{}.pkl'.format(*a.split(',')) for a in want if a!='--'] or glob.glob(T+'gen/*.pkl'):
        d=pickle.load(open(f,'rb')); b,m,t=pack(d); n='{}_{}.bin'.format(*d['at'])
        if not any(m[4:]):
            index.pop(tuple(d['at']),None)
            if os.path.exists(OUT+n): os.remove(OUT+n)
            continue
        save(n,b); index[tuple(d['at'])]=m; print(n,len(b),os.path.getsize(OUT+n),t,flush=True)
    save('index.bin',b''.join(index[k] for k in sorted(index)))
