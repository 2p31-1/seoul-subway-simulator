"""앱의 자료와 좌표. 큰 원본은 .cache 아래에 두고 저장소에는 넣지 않는다."""
import gzip,json,os,numpy as np,shapely as geo
from pathlib import Path
ROOT=Path(__file__).resolve().parents[3]
W=str(ROOT)+'/'; D=W+'native/assets/data/'
C=os.environ.get('SEOUL_CACHE',W+'.cache')+'/'      # geo/GBM_v1_e125_n40_e130_n35.tif, korea.osm.pbf
T=os.environ.get('TOWN_WORK',C+'town')+'/'          # courses.json, ov.npz, osm.pkl, gen/
def read(n): return json.loads(gzip.open(D+f'seoul-{n}.bin').read())
def footprints(rows):
    """[x,z,폭,길이,각(천분의 1 rad),…,윤곽] 행을 다각형으로."""
    a=np.array([r[:5] for r in rows],float).T; x,z,w,l,yaw=a
    mid=x+1j*z; e=np.exp(.001j*yaw)*.5; u,v=e*w,e*l*1j
    p=mid[:,None]+np.stack((-u-v,u-v,u+v,-u+v),1); g=geo.polygons(np.stack((p.real,p.imag),2))
    for i,r in enumerate(rows):
        if len(r)>9: g[i]=geo.Polygon(np.reshape(r[9],(-1,2))+r[:2])
    bad=~geo.is_valid(g); g[bad]=geo.make_valid(g[bad])      # 꼬인 윤곽이 몇 있다
    return g
def lonlat(x0,z0,x1,z1): return 126.978+x0/88400,37.566-z1/110990,126.978+x1/88400,37.566-z0/110990
def proj(c): return (c-[126.978,37.566])*[88400,-110990]
def valleys(buf=0.):
    """앱이 땅을 오려 내고 그리는 냇물과 둔치(seoul-streams.bin)를 네모 조각으로."""
    out=[]
    for s in read('streams'):
        r=np.array(s['rows'],float); t=np.gradient(r[:,:2],axis=0); t/=np.hypot(*t.T)[:,None]; m=np.stack((t[:,1],-t[:,0]),1)
        a=r[:,:2]+m*(r[:,3:4]+buf); b=r[:,:2]-m*(r[:,4:5]+buf); out+=list(geo.convex_hull(geo.multipoints(np.stack((a[:-1],a[1:],b[1:],b[:-1]),1))))
    return out
