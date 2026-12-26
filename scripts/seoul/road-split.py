"""충의로(의정부 송산)의 한 줄을 두 차도로 가른다. native/assets/data/seoul-streets.bin

python scripts/seoul/road-split.py
OSM은 왕복 2+2, 14 m 한 줄로 적었지만 사진(44719, 44723)과 표준노드링크는 방향마다 세 차로이고 가운데 띠에
경전철의 기둥이 선다. 차도의 폭 9 m와 띠의 4 m는 사진에서 어림했다. roads.py를 다시 돌린 뒤에 한 번 한다.
courses.json이 먼저 있어야 한다(scripts/seoul/town/README.md).
"""
import math,sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parent/'town'))
from lib import *
SALT,FROM,TO=411,(9744,-18738),(9549,-19361)       # 줄기 번호와 양 끝
WIDE,LANES,SIDE=9,3,6.5                            # 차도의 폭과 차로, 가운데에서 차도의 가운데까지
NAME='충의로','Chungui-ro'
tile=lambda r:'%d,%d'%(math.floor((r[0]+r[2])/500),math.floor((r[1]+r[3])/500))
full=lambda r:r+[0]*max(0,22-len(r))
long=lambda r:math.hypot(r[2]-r[0],r[3]-r[1])
def turn(a,b): t=math.atan2(b[3]-b[1],b[2]-b[0])-math.atan2(a[3]-a[1],a[2]-a[0]); return round(100*math.atan2(math.sin(t),math.cos(t)))
def carriageway(nodes,salt,marks):
    rows=[]; at=0
    for a,b,(crossing,start,stop,back) in zip(nodes,nodes[1:],marks):
        r=[*a,*b]; n=long(r); centre=round(n*10)-back if crossing else 0
        r+=[WIDE,0,LANES,0,0,salt,round(at*10),crossing if centre>0 else 0,0,0,0,0,start,stop,max(0,centre),0,0,0]
        r+=[*(NAME if stop and n>(start+max(60,stop))/10+6 else ('','')),1]; rows.append(r); at+=n
    for a,b in zip(rows,rows[1:]): a[13]=b[12]=turn(a,b)
    return rows
def split():
    data=read('streets'); streets=data[0]; every=[r for c in streets.values() for r in c]
    after={tuple(r[:2]):r for r in every if len(r)>9 and r[9]==SALT}
    old=[]; at=FROM
    while at!=TO: old.append(after[at]); at=tuple(old[-1][2:4])
    node=np.array([FROM]+[r[2:4] for r in old],float)
    d=np.gradient(node,axis=0); d/=np.hypot(*d.T)[:,None]; right=np.stack((-d[:,1],d[:,0]),1)
    # 선로가 길 위로 지나는 곳에서는 띠의 가운데를 선로에 맞춘다. 역 쪽으로 빠져나가는 곳에서는 길의 가운데로 돌아온다.
    rail=np.array([p[:2] for p in json.load(open(T+'courses.json'))['lines']['Kj/1']])
    away=np.array([(rail[np.hypot(*(rail-p).T).argmin()]-p)@n for p,n in zip(node,right)])
    middle=np.where(abs(away)<=4,away,0.); middle=np.convolve(np.pad(middle,1,'edge'),[.25,.5,.25],'valid')
    ways=[node+right*(middle+s*SIDE)[:,None] for s in (1,-1)]
    for w in ways: w[0],w[-1]=node[0],node[-1]          # 양 끝의 한 토막에서 모인다
    ways=[[tuple(round(float(v),1) for v in p) for p in w] for w in ways]
    used={r[9] for r in every if len(r)>9}; salts=[k for k in range(1,8192) if k not in used][:2]
    marks=[(r[11],r[16],r[17],round(long(r)*10)-r[18]) for r in map(full,old)]
    # 반대 차도에서는 같은 교차로로 드는 토막에 정지선과 횡단보도가 온다.
    ahead=marks[1:]+[(0,0,0,0)]
    other=[(marks[i-1][0] if i else 0,ahead[i][1] if i+1<len(old) else 0,marks[i][1],marks[i-1][3] if i else 0) for i in range(len(old))]
    new=carriageway(ways[0],salts[0],marks)+carriageway(ways[1][::-1],salts[1],other[::-1])
    # 드는 길은 가까운 차도의 가운데에서 끝난다. 차로가 여럿인 길은 먼 차도까지 잇는다.
    at={tuple(int(v) for v in p):i for i,p in enumerate(node)}; gone={id(r) for r in old}
    for r in every:
        if id(r) in gone or len(r)>9 and r[9]==SALT: continue
        for k,o in ((0,2),(2,0)):
            i=at.get(tuple(r[k:k+2]))
            if i in (None,0,len(old)): continue
            s=0 if (np.array(r[o:o+2],float)-node[i])@right[i]>0 else 1
            r[k:k+2]=ways[s][i]
            if len(r)>9:
                assert k==0 and r[10]==0
                link=[*ways[1-s][i],*ways[s][i],*r[4:10],0,0,0,0,0,0,52,52,0,0,0,0]; link[13]=r[12]=turn(link,r); r[16]=52; add=round(long(link)*10); new.append(link)
                follow={tuple(q[:2]):q for q in every if len(q)>9 and q[9]==r[9]}; q=r
                while q: q[10]+=add; q=follow.get(tuple(q[2:4]))
            print('드는 길',r[:4])
    for k in list(streets): streets[k]=[r for r in streets[k] if id(r) not in gone]
    moved=[(k,r) for k in streets for r in streets[k] if k!=tile(r) and any(tuple(r[j:j+2]) in w for w in ways for j in (0,2))]
    for k,r in moved: streets[k].remove(r); streets.setdefault(tile(r),[]).append(r)
    for r in new: streets.setdefault(tile(r),[]).append(r)
    print('토막',len(old),'→',len(new),'줄기',salts,'띠의 가운데',middle.round(1)); return data
data=split()
Path(D+'seoul-streets.bin').write_bytes(gzip.compress(json.dumps(data,separators=(',',':')).encode(),mtime=0))
