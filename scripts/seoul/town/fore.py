"""역 정면 모델이 제 바닥까지 까는 앞마당. 이 안은 비워 둔다.

native/metal/src/port/scene/stations/*_front.rs의 pave 범위를 옮겨 적은 것이라
그 파일의 숫자가 바뀌면 여기도 바꾼다. 선로 방향은 자료의 첫째 방향이다."""
import json,pathlib,re,numpy as np,shapely as geo
# 노선, 역, 정차 위치에서 정면 가운데까지, 오른쪽 1 왼쪽 -1, 선로에서 벽까지, 반폭, 벽에서 가까운 끝과 먼 끝
YARDS=[('K1S','135',-13.3,-1,80,116,-14,72),('K1S','P165',-152.5,-1,69,44.5,-3.4,30),('K1S','P164',19.6,-1,34.4,33,0,33),
 ('K1','150',-77.5,1,20.6,80.5,0,42),('K1','150',-8.1,-1,43.6,37,0,24),('K1','148',-2.7,1,27.6,56,0,92),
 ('K1S','P147',5.4,1,39.3,56,0,17),('K1S','P155',-109,1,34.8,52,0,20),('K1S','P155',-109,-1,71.4,52,-9,20),('K1S','P152',-79.2,-1,60.5,38,-1.6,9),('K1S','P159',1.3,-1,12.6,34,0,72),
 ('Kj',None,-245,-1,17,43,0,26)]      # scene/uline_towers.rs: 의정부시청에서 의정부 쪽 204~286 m
# 절대 좌표로 놓은 정면: 광장에서 본 왼쪽 끝, 오른쪽 끝, 벽에서 가까운 끝과 먼 끝
WALLS=[('세류',(3210.5,35731.8),(3190.8,35684.9),0,7.6),('신창',(-2448.8,88385.8),(-2507.4,88411.2),-.4,16),('광운대',(7343.4,-6462.9),(7379.3,-6361.9),0,9.6)]
# 3·4호선 출구 앞의 광장과 못(stations/line34_squares.rs)
SQUARES=pathlib.Path(__file__).parents[3]/'native/metal/src/port/data/line34-squares.json'
# 칸을 넓힐 때 더할 것: 서동탄(OSM 476321278 북동쪽 9 m), 망월사 서쪽, 광운대 남쪽 상가 앞, scripts/seoul/plazas.py의 SITES(경강선)
def courts(courses):
    """경의중앙·경춘선 역사 앞의 마당(stations/houses.rs의 court). 선로 반대쪽으로 편다. 반폭 26 m는 어림이다."""
    text=(SQUARES.parents[2]/'port/scene/stations/houses.rs').read_text(); out=[]; seen=set()
    a=np.array([p[:2] for k,v in courses['lines'].items() if k[:2] in('Kc','Kf') for p in v])
    for more,code,x,z,court in re.findall(r'(?:House \{ ([^{}]*?)\.\.)?house\("(\w+)", (-?[\d.]+), (-?[\d.]+), ([\d.]+),',text):
        p=np.array([float(x),float(z)]); court=float(court); front=re.search(r'front: ([\d.]+)',more)
        if not court or tuple(p) in seen: continue
        seen.add(tuple(p)); d=np.hypot(*(a-p).T); i=int(d.argmin()); n=(p-a[i])/d[i]; u=np.array([-n[1],n[0]]); f=float(front[1]) if front else 6.
        out.append(geo.Polygon([p+u*26+n*f,p-u*26+n*f,p-u*26+n*(f+court),p+u*26+n*(f+court)]))
    return out
def yards(courses):
    out=[]
    for key,code,off,side,edge,half,v0,v1 in YARDS:
        a=np.array([p[:2] for p in courses['lines'][key+'/1']]); s=next(q for q in courses['stations'][key] if (q[1]==code if code else q[0]=='의정부시청'))
        i=int(np.argmin(np.hypot(*(a-s[2:4]).T)))+round(off/10); u=a[i+1]-a[i-1]; u=u/np.hypot(*u); n=np.array([-u[1],u[0]])*side
        # 앞마당은 선로를 따라 굽는다
        rim=[]
        for v,way in((v0,1),(v1,-1)):
            for t in range(-round(half/10),round(half/10)+1)[::way]:
                j=i+t; w=a[j+1]-a[j-1]; w=w/np.hypot(*w); w=np.array([-w[1],w[0]])*side if code not in('135',) else n
                b=a[i]+u*t*10 if code=='135' else a[j]
                rim.append(b+w*(edge+v))
        out.append(geo.make_valid(geo.Polygon(rim)))
    for _,left,right,v0,v1 in WALLS:
        a,b=np.array(left),np.array(right); u=(b-a)/np.hypot(*(b-a)); n=np.array([-u[1],u[0]])      # 광장 쪽
        out.append(geo.Polygon([a+n*v0,b+n*v0,b+n*v1,a+n*v1]))
    return out+courts(courses)+[geo.make_valid(geo.Polygon(q['area'])) for q in json.load(open(SQUARES))]
if __name__=='__main__':
    from lib import *
    c=json.load(open(T+'courses.json'))
    for r,p in zip(YARDS,yards(c)): print(r[1],r[3],[round(q) for q in p.centroid.coords[0]],round(p.area),'너비',2*r[5]*(r[7]-r[6]),[round(q) for q in p.bounds])
    p=yards(c)[0]; print('용산 원통에서',p.distance(geo.Point(-1112,4077)),p.contains(geo.Point(-1112,4077)))
