"""고층 건물의 높이가 땅으로 섞인 자리를 둘레의 땅으로 낮춘다. native/assets/data/seoul-dem.bin

python scripts/seoul/towers.py [show]
satellite.py dem과 streams.py dem을 다시 돌린 뒤에 한 번 한다. show를 붙이면 재기만 한다. 두 번 돌려도 결과가 같다.

64 m 표고는 지붕을 땅으로 읽은 것이다. 역삼역 옆이 123 m인데 서울교통공사가 공표한 역의 땅은 42.7 m다.
자리마다 원의 둘레에 있는 표고와, 원 안에 있는 역의 공표 높이(height.json)를 매끄럽게 잇고, 그보다 높은 점만
그 면으로 낮춘다. 높이는 올리지 않는다. 진짜 언덕이 든 자리는 표에 넣지 않는다. 원의 크기는 표고에서 솟은 데를 보고
정한 어림이다. 근거 사진은 docs/metal-parity/tower-ground.md에 있다.
"""
import gzip,json,math,sys
from pathlib import Path
DATA=Path('native/assets/data')
DEM=DATA/'seoul-dem.bin'
HEIGHTS=Path('native/metal/src/port/data/height.json')
# 이름, 원들(가운데의 64 m 격자 칸과 반지름), 공표 높이를 쓰는 역(노선의 둘째 글자와 이름)
SITES=[
 ('강변',[(161.5,53,5.5)],['2강변']),
 ('여의도',[(-75.5,74,6)],['5여의도']),
 ('잠실',[(167,94.5,5.5)],['2잠실']),
 # 솟은 데가 서로 이어져 있어 함께 고른다. 서쪽의 정동 언덕은 넣지 않았고, 명동은 북쪽 가장자리만 든다.
 ('시청·종각·을지로입구',[(2,-5,6.2),(7.5,-7,4.5),(3,1.5,6),(10.5,2,5),(-2.5,7.5,5)],['1시청','2시청','1종각','2을지로입구','5광화문']),
 ('역삼',[(82.5,112,6.5)],['2역삼']),
 # 터미널의 지붕들. 서로 겹쳐 함께 고른다.
 ('김포공항',[(-246.5,9.5,7),(-252,13,5),(-242,12,4),(-244,1,4.5)],['5김포공항']),
]
def spots():
    out={}
    for key,line in json.loads((DATA/'seoul.json').read_text()).items():
        legs=line['forward']
        for i,stop in enumerate(line['stops']):
            out[key[1]+stop[1]]=legs[i][0] if i<len(legs) else legs[-1][-1]
    return out
def surface(level,site,at,heights):
    '''원 안의 땅. 둘레의 점과 역 둘레의 네 점을 붙들고 나머지를 이웃 넷의 평균으로 둔다.'''
    _,circles,stations=site
    square=lambda c,r:range(math.floor(c-r),math.ceil(c+r)+1)
    inside={(i,j) for x,z,r in circles for i in square(x,r) for j in square(z,r) if math.hypot(i-x,j-z)<r}
    held={}
    for name in stations:
        u,v=(c/64 for c in at[name])
        for k in [(math.floor(u)+a,math.floor(v)+b) for a in (0,1) for b in (0,1)]:
            if k in inside: held.setdefault(k,[]).append(heights[name][0])
    held={k:sum(v)/len(v) for k,v in held.items()}
    near=lambda k:[(k[0]+a,k[1]+b) for a,b in ((1,0),(-1,0),(0,1),(0,-1))]
    g={k:held.get(k,float(level[k])) for k in inside|{n for k in inside for n in near(k)}}
    free=sorted(inside-held.keys())
    # 솟은 값에서 시작하면 다시 돌릴 때 반올림이 달라진다.
    rim=[h for k,h in g.items() if k not in inside]
    for k in free: g[k]=sum(rim)/len(rim)
    for _ in range(9000):
        most=0
        for k in free:
            new=sum(g[n] for n in near(k))/4
            most=max(most,abs(new-g[k])); g[k]=new
        if most<1e-7: break
    return {k:g[k] for k in inside}
def main():
    tiles=json.loads(gzip.decompress(DEM.read_bytes()))
    level={}
    for key,t in tiles.items():
        a,b=map(int,key.split(','))
        for n,h in enumerate(t): level[a*64+n%65,b*64+n//65]=h
    at,heights=spots(),json.loads(HEIGHTS.read_text())
    steep=lambda k:max((abs(level[k]-level[n]) for n in ((k[0]+1,k[1]),(k[0],k[1]+1)) if n in level),default=0)
    for site in SITES:
        want=surface(level,site,at,heights)
        before=dict(level); worst=max(steep(k) for k in want)
        for k,h in want.items(): level[k]=min(level[k],round(h))
        low=[(before[k]-level[k],k) for k in want if level[k]<before[k]]
        most,k=max(low,default=(0,None))
        print(f'{site[0]}: {len(low)}점, 가장 크게 {most} m'+(f' (칸 {k[0]},{k[1]}: {before[k]} → {level[k]})' if k else '')+f', 이웃 점과의 차이 {worst} → {max(steep(k) for k in want)} m')
        for s in site[2]: print(f'  {s}: 공표 {heights[s][0]} m, 고치기 전 {near_level(before,at[s]):.1f} → {near_level(level,at[s]):.1f} m')
    if 'show' in sys.argv: return
    for key,t in tiles.items():
        a,b=map(int,key.split(','))
        for n in range(len(t)): t[n]=level[a*64+n%65,b*64+n//65]
    DEM.write_bytes(gzip.compress(json.dumps(tiles,separators=(',',':')).encode(),mtime=0))
def near_level(level,p):
    x,z=p[0]/64,p[1]/64; i,j=math.floor(x),math.floor(z); u,v=x-i,z-j
    return (level[i,j]*(1-u)+level[i+1,j]*u)*(1-v)+(level[i,j+1]*(1-u)+level[i+1,j+1]*u)*v
if __name__=='__main__': main()
