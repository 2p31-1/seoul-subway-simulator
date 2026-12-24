"""앱의 위성 색(Sentinel-2, 2025년 7월)을 x,z에서 읽는다."""
import os; from lib import *; from PIL import Image
_t={}
def _tile(i,j):
    if (i,j) not in _t:
        f=D+f'satellite/{i}_{j}.webp'; _t[i,j]=np.asarray(Image.open(f).convert('RGB')) if os.path.exists(f) else None
    return _t[i,j]
def colour(x0,z0,n,res):
    """n×n칸(칸은 res m)의 색 0~255. 자료가 없으면 0."""
    q=(np.arange(n)+.5)*res; xs,zs=x0+q,z0+q; out=np.zeros((n,n,3),np.float32); S=4096/384
    ci,cj=(xs//4096).astype(int),(zs//4096).astype(int)
    for i in np.unique(ci):
        for j in np.unique(cj):
            t=_tile(int(i),int(j))
            if t is None: continue
            a,b=np.flatnonzero(cj==j),np.flatnonzero(ci==i)
            u=np.clip((xs[b]-i*4096)/S+.5,0,384.99); v=np.clip((zs[a]-j*4096)/S+.5,0,384.99); u0,v0=u.astype(int),v.astype(int); fu,fv=(u-u0)[None,:,None],(v-v0)[:,None,None]
            g=lambda p,q:t[np.ix_(v0+p,u0+q)].astype(np.float32)
            out[np.ix_(a,b)]=(g(0,0)*(1-fu)+g(0,1)*fu)*(1-fv)+(g(1,0)*(1-fu)+g(1,1)*fu)*fv
    return out
def leaf(c): return (2*c[...,1]-c[...,0]-c[...,2])/(c.sum(-1)+1e-3)
