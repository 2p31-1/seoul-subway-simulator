"""python3 scripts/seoul/yard-roads.py
지도의 측선과 나란한 도로를 그 노반에서 떼어 놓는다. 도로 자료에는 중심선과 차로 수만 있어서, 폭을
입히면 옆의 선로 위로 넘어간다. 폭을 먼저 줄이고(차로마다 2.5 m까지) 모자라면 중심을 옮긴다.
선로를 가로지르는 도로(다리, 건널목)와 군용선 건널목 둘레의 서빙고로, 문산에서 비스듬히 건너는 통일로의 두 차도,
송탄역 북쪽에서 측선이 15도로 건너는 길은 건드리지 않는다.
native/metal/src/port/data/yard-roads.json: [지도의 양 끝 x, z, u, v, 옮긴 양 끝, 폭, 누적 거리]"""
import gzip,json,math,sys
from collections import defaultdict
DATA='native/assets/data/'
OUT='native/metal/src/port/data/yard-roads.json'
SIZE=24
BED=2.44+.2          # 노반 폭의 반과 틈
roads=json.loads(gzip.open(DATA+'seoul-streets.bin').read())[0]
yards=json.loads(gzip.open(DATA+'seoul-yards.bin').read())
bins=defaultdict(list)
for rows in yards.values():
    for r in rows:bins[math.floor((r[0]+r[2])/2/SIZE),math.floor((r[1]+r[3])/2/SIZE)].append(r)
def pavement(w):return 2.66 if w>=10 else 1.74
def nearest(px,pz,dx,dz,reach):
    """나란한 측선까지 오른쪽을 +로 잰 거리들."""
    n=math.ceil((reach+9)/SIZE);i,j=math.floor(px/SIZE),math.floor(pz/SIZE)
    for a in range(i-n,i+n+1):
        for b in range(j-n,j+n+1):
            for x,z,u,v in bins.get((a,b),()):
                l=math.hypot(u-x,v-z);ex,ez=(u-x)/l,(v-z)/l
                if abs(ex*dx+ez*dz)<.8:continue
                t=(px-x)*ex+(pz-z)*ez
                if not -1.5<=t<=l+1.5:continue
                q=(z+ez*t-pz)*dx-(x+ex*t-px)*dz
                if abs(q)<reach:yield q
def crosses(r):
    x,z,u,v=r[:4]
    if math.hypot((x+u)/2-783,(z+v)/2-5095)<90:return True   # base_crossing.rs의 near
    # 건널목의 앞뒤 토막. 건너는 그 선로를 나란한 선로로 보고 밀면 road_rail.rs의 APPROACH와 자리가 어긋난다.
    if len(r)>9 and r[9] in(7492,6740) and math.hypot((x+u)/2+16722,(z+v)/2+32985)<60:return True
    if len(r)>9 and r[9]==3676 and math.hypot((x+u)/2-6698,(z+v)/2-54050)<90:return True
    side=lambda a,p,q:(a[2]-a[0])*(q-a[1])-(a[3]-a[1])*(p-a[0])
    n=3;i,j=math.floor((x+u)/2/SIZE),math.floor((z+v)/2/SIZE)
    for a in range(i-n,i+n+1):
        for b in range(j-n,j+n+1):
            for y in bins.get((a,b),()):
                if side(r,y[0],y[1])*side(r,y[2],y[3])<0 and side(y,x,z)*side(y,u,v)<0:return True
    return False
rows=[r for l in roads.values() for r in l if not r[5]]
joined=defaultdict(list)
for r in rows:
    for p in (tuple(r[:2]),tuple(r[2:4])):joined[p].append(r)
fixed={p for l in roads.values() for r in l if r[5] for p in(tuple(r[:2]),tuple(r[2:4]))}
for r in rows:
    if crosses(r):fixed|={tuple(r[:2]),tuple(r[2:4])}
width={};shift={}
def ask(r,w):
    """이 폭일 때 양 끝을 오른쪽으로 옮길 거리."""
    x,z,u,v=r[:4];l=math.hypot(u-x,v-z);dx,dz=(u-x)/l,(v-z)/l;need=w/2+pavement(w)*(not r[8])+BED;out=[]
    for px,pz in((x,z),((x+u)/2,(z+v)/2),(u,v)):
        near=list(nearest(px,pz,dx,dz,need));right=[q for q in near if q>=0];left=[q for q in near if q<0]
        a=min((q-need for q in right),default=None);b=max((q+need for q in left),default=None)
        out.append((a,b))
    return dx,dz,out
stuck=0
for r in rows:
    if math.hypot(r[2]-r[0],r[3]-r[1])<1 or crosses(r):continue
    w=r[4];lanes=max(1,r[6]+r[7]);least=min(w,max(4,2.5*lanes+.62)) if w>=6 else 4
    _,_,now=ask(r,w)
    if all(a is None and b is None for a,b in now):continue
    # 선로가 한쪽에만 있을 때 줄인 폭의 반은 중심을 옮긴 것과 같다
    dx,dz,now=ask(r,least)
    width[id(r)]=round(least,2)
    for p,k in((tuple(r[:2]),(0,1)),(tuple(r[2:4]),(1,2))):
        a=min((now[i][0] for i in k if now[i][0] is not None),default=None);b=max((now[i][1] for i in k if now[i][1] is not None),default=None)
        if a is None and b is None:continue
        if a is not None and b is not None:stuck+=1;s=(a+b)/2
        else:s=a if b is None else b
        q=(-dz*s,dx*s)
        old=shift.get(p,(0,0))
        if math.hypot(*q)>math.hypot(*old):shift[p]=q
for p in fixed:shift.pop(p,None)
moved={}
every=[r for l in roads.values() for r in l]
for r in rows:
    p,q=tuple(r[:2]),tuple(r[2:4])
    if id(r) not in width and p not in shift and q not in shift:continue
    a,b=shift.get(p,(0,0)),shift.get(q,(0,0))
    m=[round(r[0]+a[0],1),round(r[1]+a[1],1),round(r[2]+b[0],1),round(r[3]+b[1],1)]
    was,now=complex(r[2]-r[0],r[3]-r[1]),complex(m[2]-m[0],m[3]-m[1])
    if (now*was.conjugate()).real<.5*abs(was)**2:sys.exit(f'토막이 접힘 {r[:4]} {m}')
    moved[id(r)]=m
# 옮긴 토막은 길이가 조금 달라진다. 차가 이어 달리도록 그 뒤의 누적 거리(0.1 m)를 다시 센다.
starts=defaultdict(list)
for r in every:
    if len(r)>10:starts[tuple(r[:2]),r[9]].append(r)
chain={}
follows=set()
def after(r):
    end=r[10]+10*math.hypot(r[2]-r[0],r[3]-r[1])
    return next((n for n in starts.get((tuple(r[2:4]),r[9]),()) if abs(n[10]-end)<4),None)
for r in every:
    if len(r)>10 and (n:=after(r)):follows.add(id(n))
for r in every:
    if len(r)<=10 or id(r) in follows:continue
    at=r[10];drift=False
    while r:
        chain[id(r)]=round(at) if drift else r[10]
        m=moved.get(id(r),r[:4]);n=after(r)
        drift|=id(r) in moved
        at=(at if drift else r[10])+10*math.hypot(m[2]-m[0],m[3]-m[1]);r=n
        if r and not drift:at=r[10]
out=[]
for r in every:
    if id(r) not in moved and (len(r)<=10 or chain.get(id(r),r[10])==r[10]):continue
    out.append([*r[:4],*moved.get(id(r),r[:4]),width.get(id(r),r[4]),chain.get(id(r),r[10] if len(r)>10 else 0)])
json.dump(out,open(OUT,'w'),separators=(',',':'))
print('토막',len(out),'그 가운데 옮긴 것',len(moved),'옮긴 마디',len(shift),'양쪽이 선로',stuck,'가장 멀리',round(max((math.hypot(*s) for s in shift.values()),default=0),1))
