"""열린 광장 위에 선 채움 집을 seoul-infill에서 뺀다. 두 번 돌려도 결과가 같다.

채움 집은 지도에 없어 어림으로 놓은 것이다. OpenStreetMap의 보행 광장
(highway=pedestrian 또는 place=square인 400 m² 넘는 면)에 바닥의 80% 넘게
걸치면 뺀다. 지도에 있는 건물은 건드리지 않는다."""
import pickle
from lib import *
squares=[]
for kind,number,tags,shape in pickle.load(open(T+'osm.pkl','rb')):
    if tags.get('highway')=='pedestrian' or tags.get('place')=='square':
        g=geo.from_wkb(shape)
        if g.geom_type!='LineString' and g.area>400: squares.append(g)
rows=read('infill'); fp=footprints(rows); tree=geo.STRtree(fp)
drop={int(k) for g in squares for k in tree.query(g,'intersects') if fp[k].intersection(g).area>.8*fp[k].area}
for k in sorted(drop): print('뺌',*rows[k][:2])
if drop:
    body=json.dumps([r for k,r in enumerate(rows) if k not in drop],separators=(',',':'),ensure_ascii=False).encode()
    with open(D+'seoul-infill.bin','wb') as f, gzip.GzipFile(filename='',mode='wb',compresslevel=9,mtime=0,fileobj=f) as z: z.write(body)
print(len(rows),'→',len(rows)-len(drop))
